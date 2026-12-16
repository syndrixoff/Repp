"""usage: python export_weights.py <out folder>; run it beside the unpacked pack of Pocket-TTS-LiteRT-FP16 (pack/packs/indic-multilingual-fp16)"""
import sys, struct, numpy as np
from ai_edge_litert.interpreter import Interpreter
P = 'pack/packs/indic-multilingual-fp16/'; OUT = sys.argv[1]


class G:
    def __init__(s, name):
        s.it = Interpreter(model_path=P + name + '.tflite'); s.T = {t['index']: t for t in s.it.get_tensor_details()}; s.ops = s.it._get_ops_details()
        s.made = {o for p in s.ops for o in p['outputs']} | {i['index'] for i in s.it.get_input_details()}; s.deq = {p['outputs'][0]: p['inputs'][0] for p in s.ops if p['op_name'] == 'DEQUANTIZE'}
    def const(s, i): return i >= 0 and (i in s.deq or i not in s.made)
    def get(s, i): i = s.deq.get(i, i); return np.array(s.it.get_tensor(i))
    def all(s, *names): return [p for p in s.ops if p['op_name'] in names]


class W:
    def __init__(s, path): s.f = open(path, 'wb'); s.f.write(b'RVM1'); s.n = []
    def add(s, name, a, kind):   # kind: 0 f32, 1 f16, 2 i8 rows with one f32 scale each
        a = np.asarray(a, 'f4'); s.n.append((name, a.shape)); e = name.encode()
        while s.f.tell() % 4: s.f.write(b'\0')
        s.f.write(struct.pack('<BBBB', len(e), kind, a.ndim, 0) + struct.pack('<%dI' % a.ndim, *a.shape) + e)
        while s.f.tell() % 4: s.f.write(b'\0')
        if kind == 0: s.f.write(a.astype('<f4').tobytes())
        if kind == 1: s.f.write(a.astype('<f2').tobytes())
        if kind == 2:
            b = a.reshape(a.shape[0], -1); k = np.maximum(np.abs(b).max(1), 1e-9) / 127; s.f.write(k.astype('<f4').tobytes()); s.f.write(np.round(b / k[:, None]).astype('i1').tobytes())


g = G('generation_step'); w = W(OUT + '/voice_gen.bin'); fc = g.all('FULLY_CONNECTED'); names = [f'l{i}.{k}' for i in range(6) for k in ('qkv', 'out', 'up', 'down')] + ['eos', 'cond', 'noise']
blocks = (len(fc) - len(names) - 2) // 3; names += [f'b{i}.{k}' for i in range(blocks) for k in ('ada', 'a', 'b')] + ['fin.ada', 'fin.out']; assert len(names) == len(fc), (len(names), len(fc)); print('flow blocks', blocks)
for n, p in zip(names, fc):
    w.add(n, g.get(p['inputs'][1]), 2)
    if len(p['inputs']) > 2 and p['inputs'][2] >= 0: w.add(n + '.bias', g.get(p['inputs'][2]), 0)
v = [g.get(i).ravel() for p in g.all('MUL', 'ADD') for i in p['inputs'] if g.const(i)]
big = [x for x in v if x.size == 1024]; small = [x for x in v if x.size == 512]; print('norms', len(big), len(small))
for i in range(0, 24, 2): w.add(f'l{i // 4}.n{i % 4 // 2}.g', big[i], 0); w.add(f'l{i // 4}.n{i % 4 // 2}.b', big[i + 1], 0)
w.add('n.g', big[24], 0); w.add('n.b', big[25], 0)
for i in range(blocks): w.add(f'b{i}.n.g', small[2 * i], 0); w.add(f'b{i}.n.b', small[2 * i + 1], 0)
print('scalars', sorted({(p['op_name'], float(g.get(i).ravel()[0])) for p in g.all('MUL', 'ADD', 'SUB') for i in p['inputs'] if g.const(i) and g.get(i).size == 1}))
f32 = lambda n: np.fromfile(P + n, '<f4')
w.add('emb', np.fromfile(P + 'text_embeddings.f16', '<f2').reshape(-1, 1024), 2); w.add('proj', f32('latent_projection.f32').reshape(1024, 32), 0)
for n in ('bos_embedding', 'neutral_latent', 'voice_bos'): w.add(n, f32(n + '.f32'), 0)
print('gen MB', w.f.tell() / 1e6)

d = G('decoder_transformer'); w = W(OUT + '/voice_dec.bin')
C = lambda g, op, k: g.get(g.ops[op]['inputs'][k])
w.add('up.mul', C(d, 0, 1), 0); w.add('up.add', C(d, 1, 1), 0); w.add('up.conv', C(d, 6, 1).reshape(512, 32), 1); w.add('up.dw', C(d, 15, 1).reshape(32, 512), 1)
fc = d.all('FULLY_CONNECTED')
for i in range(2):
    for k, p in zip(('qkv', 'out', 'up', 'down'), fc[4 * i:]): w.add(f'd{i}.{k}', d.get(p['inputs'][1]), 1)
con = lambda kinds, n: [d.get(i) for p in d.all(*kinds) for i in p['inputs'] if d.const(i) and d.get(i).size == n]
nb = [x.ravel() for x in con(('MUL', 'ADD'), 512)]; print('dec norms', len(nb))
for j in range(0, 8, 2): w.add(f'd{j // 4}.n{j % 4 // 2}.g', nb[j], 0); w.add(f'd{j // 4}.n{j % 4 // 2}.b', nb[j + 1], 0)
m = con(('ADD',), 1024 * 1024)[0][0, 0]; z = np.where(m[600] == 0)[0]; print('context', len(z), z[0], z[-1])
co = [x.reshape(1024, 64) for x in con(('MUL',), 65536)]; a = 1 / 10000. ** (np.arange(32) / 32.); t = np.arange(1024)[:, None] * a
print('rope', abs(co[0] - np.cos(np.c_[t, t])).max(), abs(co[1] - np.sin(np.c_[t, t])).max())
v = G('wave_decoder')
for i, p in enumerate(v.all('CONV_2D')):
    k = v.get(p['inputs'][1]); print('conv', i, k.shape, end=' '); w.add(f'w{i}', k.reshape(k.shape[0], -1), 1); w.add(f'w{i}.bias', v.get(p['inputs'][2]), 0)
print('\ndec MB', w.f.tell() / 1e6)
import sentencepiece as spm, sentencepiece.sentencepiece_model_pb2 as pb
from huggingface_hub import hf_hub_download
raw = open(hf_hub_download('Thanushttk/pocket-tts-multilingual', 'tokenizer.model'), 'rb').read(); m = pb.ModelProto(); m.ParseFromString(raw); n = m.normalizer_spec
print('tok', len(m.pieces), 'type', m.trainer_spec.model_type, 'norm', n.name, len(n.precompiled_charsmap), n.add_dummy_prefix, n.remove_extra_whitespaces, 'unk', m.trainer_spec.unk_id, [(p.piece, p.score, p.type) for p in m.pieces[:6]])
f = open(OUT + '/voice_tok.bin', 'wb'); f.write(struct.pack('<I', len(m.pieces)))
for p in m.pieces: e = p.piece.encode(); f.write(struct.pack('<fBB', p.score, p.type, len(e)) + e)
t = spm.SentencePieceProcessor(); t.LoadFromSerializedProto(raw)
for s in ('Rest up for ninety seconds.', 'அடுத்தது பெஞ்ச் பிரஸ். மூன்று செட், பத்து முறை.', 'T-Bar Row, 3 x 8!'): print(s, t.encode(s))
