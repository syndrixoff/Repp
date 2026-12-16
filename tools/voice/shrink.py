"""usage: python shrink.py <in folder> <out folder>
Makes the voice files smaller: the six transformer layers go from 8 bits to 4 bits (groups of 32 weights share
one scale, picked to keep the error low), the decoder from 16 bits to 8 bits (one scale per row)."""
import re, struct, sys, numpy as np

src, dst = sys.argv[1:3]


def read(path):
    b = open(path, 'rb').read(); assert b[:4] == b'RVM1'; p = 4; out = []
    up = lambda x: (x + 3) // 4 * 4
    while p + 4 <= len(b):
        ln, kind, nd, _ = struct.unpack('<BBBB', b[p:p + 4]); p += 4
        sh = struct.unpack('<%dI' % nd, b[p:p + 4 * nd]); p += 4 * nd; name = b[p:p + ln].decode(); p = up(p + ln)
        n = int(np.prod(sh)); r = sh[0]
        if kind == 0: a = np.frombuffer(b, '<f4', n, p).reshape(sh); p += 4 * n
        elif kind == 1: a = np.frombuffer(b, '<f2', n, p).astype('f4').reshape(sh); p += 2 * n
        else:
            k = np.frombuffer(b, '<f4', r, p); p += 4 * r; q = np.frombuffer(b, 'i1', n, p).reshape(r, -1); p += n; a = (q * k[:, None]).reshape(sh).astype('f4')
        p = up(p); out.append((name, kind, sh, a))
    return out


def head(f, name, kind, sh):
    e = name.encode()
    while f.tell() % 4: f.write(b'\0')
    f.write(struct.pack('<BBBB', len(e), kind, len(sh), 0) + struct.pack('<%dI' % len(sh), *sh) + e)
    while f.tell() % 4: f.write(b'\0')


def nibbles(a, group=32):
    r, c = a.shape; g = a.reshape(r, c // group, group); best = None
    for clip in (1.0, .93, .86, .8, .74):
        s = np.maximum(np.abs(g).max(2, keepdims=True) * clip / 7, 1e-4).astype('f2').astype('f4'); q = np.clip(np.round(g / s), -8, 7); err = ((q * s - g) ** 2).sum(2)
        if best is None: best = (err, s, q)
        else:
            better = err < best[0]; best = (np.where(better, err, best[0]), np.where(better[..., None], s, best[1]), np.where(better[..., None], q, best[2]))
    _, s, q = best; u = (q + 8).astype('u1').reshape(r, c); packed = (u[:, 0::2] | (u[:, 1::2] << 4)).astype('u1')
    return s[..., 0].astype('<f2'), packed


def rows8(a):
    b = a.reshape(a.shape[0], -1); k = np.maximum(np.abs(b).max(1), 1e-9) / 127; return k.astype('<f4'), np.round(b / k[:, None]).astype('i1')


for name_in, name_out, mode in (('voice_gen.bin', 'voice_gen.bin', 'gen'), ('voice_dec.bin', 'voice_dec.bin', 'dec')):
    f = open(f'{dst}/{name_out}', 'wb'); f.write(b'RVM1'); err = []
    for name, kind, sh, a in read(f'{src}/{name_in}'):
        if mode == 'gen' and kind == 2 and re.fullmatch(r'l\d+\.(qkv|out|up|down)', name):
            head(f, name, 3, sh); s, p = nibbles(a); f.write(s.tobytes()); f.write(p.tobytes())
        elif mode == 'dec' and kind == 1 and a.size >= 65536:
            head(f, name, 4, sh); k, q = rows8(a); f.write(k.tobytes()); f.write(q.tobytes())
        else:
            head(f, name, kind, sh)
            if kind == 0: f.write(a.astype('<f4').tobytes())
            elif kind == 1: f.write(a.astype('<f2').tobytes())
            else: k, q = rows8(a); f.write(k.tobytes()); f.write(q.tobytes())
    print(name_out, round(f.tell() / 1e6, 1), 'MB')
