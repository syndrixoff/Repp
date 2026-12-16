"""Makes a .voice file from a recording of up to eight seconds. Only use a voice whose speaker agreed to it.
usage: python make_voice.py <recording> <out.voice>; run it beside the unpacked pack of Pocket-TTS-LiteRT-FP16
needs: numpy scipy soundfile ai-edge-litert"""
import math, struct, sys
import numpy as np, soundfile as sf
from scipy.signal import resample_poly
from ai_edge_litert.interpreter import Interpreter

x, sr = sf.read(sys.argv[1], dtype='float32', always_2d=True); x = x.mean(1)
g = math.gcd(sr, 24000); x = resample_poly(x, 24000 // g, sr // g).astype('f4')[:192000]
run = Interpreter(model_path='pack/packs/indic-multilingual-fp16/speaker_encoder.tflite').get_signature_runner('serving_default')
c = run(audio=np.pad(x, (0, 192000 - len(x))).reshape(1, 1, -1))['conditioning'][0][:min(100, math.ceil(len(x) / 1920))]
head = b'RVM1' + struct.pack('<BBBB', 4, 1, 2, 0) + struct.pack('<2I', *c.shape) + b'cond'
open(sys.argv[2], 'wb').write(head + c.astype('<f2').tobytes())
