"""Cleans a body file. Clothes get smooth edges that are kept on the mesh (distance to the edge in tenths of a
millimetre, so stretched parts of the texture do not matter), trunks end above the thigh muscles, muscle borders are
smoothed on the body itself, muscles are shaded so that each one stands out, and torn ridges of the old clothes are
evened out.
usage: python refine_body.py <in.fig> <out.fig>     needs: numpy scipy; the input is an unrefined file"""
import sys, struct
import numpy as np
from scipy import ndimage as ND, sparse as SP
from scipy.spatial import cKDTree

src, dst = sys.argv[1:3]
b = bytearray(open(src, 'rb').read()); at = 4
assert b[:4] == b'MFG1'


def u32():
    global at
    v = struct.unpack_from('<I', b, at)[0]; at += 4
    return v


bones = {}
for _ in range(u32()):
    l = b[at]; name = b[at + 1:at + 1 + l].decode(); at += 2 + l
    bones[name] = np.frombuffer(b, '<f4', 6, at).copy(); at += 24
at += 24
for _ in range(u32()): at += 4 + 2 * (36 + 15 * 16)
pick = lambda *keys: np.array([any(k in n.lower() for k in keys) for n in bones] + [False] * 256, float)
ARM, HAND = pick('arm', 'wrist', 'finger', 'metacarpal'), pick('wrist', 'finger', 'metacarpal', 'lowerarm')
HEAD, FOOT = pick('head', 'neck02', 'neck03'), pick('foot', 'toe')
unit = lambda v: v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)


class Mesh:
    def __init__(s):
        global at
        s.n, s.t = u32(), u32(); s.at = at
        s.pos = np.frombuffer(b, '<i2', s.n * 3, at).reshape(-1, 3) / 15000.; at += s.n * 6
        s.nrm = unit(np.frombuffer(b, 'i1', s.n * 3, at).reshape(-1, 3).astype(float)); at += s.n * 3
        s.uv = np.frombuffer(b, '<u2', s.n * 2, at).reshape(-1, 2) / 65536.; at += s.n * 4
        s.wat = at; J = np.frombuffer(b, 'u1', s.n * 4, at).reshape(-1, 4); W = np.frombuffer(b, 'u1', s.n * 4, at + s.n * 4).reshape(-1, 4) / 255.; at += s.n * 8
        s.J, s.W = J.copy(), W.copy(); s.part = {k: (W * m[J]).sum(1) for k, m in (('arm', ARM), ('hand', HAND), ('head', HEAD), ('foot', FOOT))}
        s.tri = np.frombuffer(b, '<u2', s.t, at).reshape(-1, 3).astype(int); at += s.t * 2

        s.grp = np.where(s.part['head'] > .4, 2, np.where(s.part['arm'] > .5, 1, 0))

    def save(s):
        a = s.at; b[a:a + s.n * 6] = np.round(s.pos * 15000).clip(-32767, 32767).astype('<i2').tobytes()
        b[a + s.n * 6:a + s.n * 9] = np.round(s.nrm * 127).clip(-127, 127).astype('i1').tobytes()


def raster(m, w, h):
    """Triangle and place in it of every texel of the fine mesh, with a margin of a texel."""
    T = np.full((h, w), -1); K = np.zeros((h, w, 3)); D = np.full((h, w), -9.); q = m.uv * [w, h] - .5
    for i, t in enumerate(m.tri):
        a, c, d = q[t]; lo = np.floor(np.minimum(np.minimum(a, c), d) - 1).astype(int).clip(0); hi = np.ceil(np.maximum(np.maximum(a, c), d) + 1).astype(int) + 1
        x, y = np.meshgrid(np.arange(lo[0], min(hi[0], w)), np.arange(lo[1], min(hi[1], h)))
        den = (c[0] - a[0]) * (d[1] - a[1]) - (c[1] - a[1]) * (d[0] - a[0])
        if abs(den) < 1e-9 or x.size == 0: continue
        k = ((x - a[0]) * (d[1] - a[1]) - (y - a[1]) * (d[0] - a[0])) / den; l = ((y - a[1]) * (c[0] - a[0]) - (x - a[0]) * (c[1] - a[1])) / den
        # how far inside, in texels: the triangle that holds a texel best gets it
        inside = np.minimum(np.minimum(np.minimum(k, l), 1 - k - l) * np.sqrt(abs(den)), 0); ok = (inside > -1.2) & (inside > D[y, x]); yy, xx = y[ok], x[ok]
        D[yy, xx] = inside[ok]; T[yy, xx] = i; K[yy, xx] = np.stack([1 - k[ok] - l[ok], k[ok], l[ok]], 1)
    return T, K


def spread(v, mask):
    i = ND.distance_transform_edt(~mask, return_distances=False, return_indices=True)
    return v[tuple(i)]


def votes(points, normals, grp, S, sigma, values, k):
    """Weighted mean of sample values around each point; the other side of a fold and arm against body do not mix."""
    out = np.zeros((len(points), values.shape[1]), 'f4')
    for c in range(0, len(points), 40000):
        s = slice(c, c + 40000); d, i = S['tree'].query(points[s], k=k, workers=-1)
        sg = sigma if np.isscalar(sigma) else sigma[s][:, None]
        w = np.exp(-.5 * (d / sg) ** 2) * ((normals[s][:, None] * S['nrm'][i]).sum(2) > .1) * (S['grp'][i] == grp[s][:, None]) + 1e-12 * (d == d.min(1, keepdims=True))
        for j in range(values.shape[1]): out[s, j] = (values[i, j] * w).sum(1) / w.sum(1)
    return out


rng = np.random.default_rng(5)
parts = [[Mesh(), Mesh()] for _ in range(u32())]
hip, knee = bones['upperleg01.L'][:3], bones['lowerleg01.L'][:3]
fields = []
for pi, meshes in enumerate(parts):
    w, h = u32(), u32(); lay = at; at += 5 * w * h
    L = np.frombuffer(b, 'u1', 5 * w * h, lay).reshape(5, h, w).copy(); fine = meshes[0]
    look = lambda layer, uv: L[layer][(uv[:, 1] * h).astype(int).clip(0, h - 1), (uv[:, 0] * w).astype(int).clip(0, w - 1)]
    if pi:   # the hair part stays as it is
        for m in meshes:
            f = np.where(look(2, m.uv) > 127, 60., -60.); z = m.pos[:, 2]; m.f = f
            if under: f = np.where(m.grp != 2, np.where(z > hip[2] + .30, np.where(z < 1.42, top_shape(m.pos), -60.), f), f); m.f = f
            fields.append(np.round(f * 2).clip(-127, 127).astype('i1'))
        T, K = raster(fine, w, h); on = T >= 0; tv = fine.tri[T[on]]; skin = np.zeros((h, w), bool); skin[on] = (fine.grp[tv] != 2).all(1)
        f = np.zeros((h, w)); f[on] = (fine.f[tv] * K[on]).sum(1); plain = skin & (f < 0) & (L[2] < 60); tone = np.median(L[3][plain]) if plain.any() else 150
        L[3] = np.where(skin & (f > 0), 76, np.where(skin & (f <= 0) & (L[2] >= 60), tone, L[3])); b[lay:lay + 5 * w * h] = L.astype('u1').tobytes()
        continue
    # ---- samples spread evenly over the skin
    tri = fine.pos[fine.tri]; area = np.linalg.norm(np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]), axis=1) / 2
    N = 260000; ti = rng.choice(len(tri), N, p=area / area.sum()); r = rng.random((N, 2)); flip = r.sum(1) > 1; r[flip] = 1 - r[flip]; K = np.c_[1 - r.sum(1), r]
    of = lambda v: (v[fine.tri[ti]] * (K[..., None] if v.ndim > 1 else K)).sum(1)
    S = {'pos': of(fine.pos), 'nrm': unit(of(fine.nrm))}; S['grp'] = np.where(of(fine.part['head']) > .4, 2, np.where(of(fine.part['arm']) > .5, 1, 0)); S['tree'] = cKDTree(S['pos']); suv = of(fine.uv)
    old = (look(2, suv) / 255. > .5).astype(float); print('area %.2f m2, cloth %.0f %%' % (area.sum(), old.mean() * 100))
    # ---- geometry: take out the ridges along the old edges of the clothes
    sw = votes(S['pos'], S['nrm'], S['grp'], S, .006, old[:, None], 60)[:, 0]
    rim = cKDTree(S['pos'][(np.minimum(sw, 1 - sw) > .2) & (of(fine.part['head']) < .3) & (of(fine.part['foot']) < .2) & (of(fine.part['hand']) < .5)])
    for m in meshes:
        big = m is fine; key, inv = np.unique(np.round(m.pos * 15000).astype(int), axis=0, return_inverse=True); inv = inv.ravel(); n = len(key)
        V = key / 15000.; t = inv[m.tri]; e = np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]])
        A = SP.coo_matrix((np.ones(len(e) * 2), (np.r_[e[:, 0], e[:, 1]], np.r_[e[:, 1], e[:, 0]])), (n, n)).tocsr(); A.data[:] = 1
        deg = np.maximum(np.asarray(A.sum(1)).ravel(), 1); k = np.exp(-(rim.query(V)[0] / .012) ** 2)
        for _ in range(30 if big else 8):
            for f in (.55, -.50): V = V + (k * f)[:, None] * (A @ V / deg[:, None] - V)
        for _ in range(9 if big else 3): V = V + (k * .30)[:, None] * (A @ V / deg[:, None] - V)
        fn = np.cross(V[t[:, 1]] - V[t[:, 0]], V[t[:, 2]] - V[t[:, 0]]); NN = np.zeros((n, 3))
        for c in range(3): np.add.at(NN, t[:, c], fn)
        NN = unit(NN)
        for _ in range(2): NN = unit(NN + (k * .6)[:, None] * (A @ NN / deg[:, None] - NN))
        mk = k[inv][:, None]; m.pos = V[inv]; m.nrm = unit(m.nrm * (1 - mk) + NN[inv] * mk); m.save()
    # ---- skinning: the pull of a raised arm is shared by a wide patch of skin around the armpit and shoulder
    near_arm = cKDTree(S['pos'][S['grp'] == 1]); near_body = cKDTree(S['pos'][(S['grp'] == 0) & (S['pos'][:, 2] > hip[2] + .28)])
    sh = np.array([bones['upperarm01.L'][:3], bones['upperarm01.R'][:3]])
    for m in meshes:
        big = m is fine; key, inv = np.unique(np.round(m.pos * 15000).astype(int), axis=0, return_inverse=True); inv = inv.ravel(); n = len(key); V = key / 15000.
        t = inv[m.tri]; e = np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]]); A = SP.coo_matrix((np.ones(len(e) * 2), (np.r_[e[:, 0], e[:, 1]], np.r_[e[:, 1], e[:, 0]])), (n, n)).tocsr(); A.data[:] = 1
        D = np.zeros((n, len(bones))); D[inv[np.repeat(np.arange(m.n), 4)], m.J.ravel()] = 0; np.maximum.at(D, (np.repeat(inv, 4), m.J.ravel()), m.W.ravel()); D /= np.maximum(D.sum(1, keepdims=True), 1e-9)
        seam_d = np.maximum(near_arm.query(V)[0], near_body.query(V)[0]); low = np.min(np.linalg.norm(V[:, None] - (sh - [0, 0, .045]), axis=2), 1)
        k = (np.exp(-(seam_d / .05) ** 2) * np.exp(-(low / .13) ** 4)).clip(0, 1)[:, None]; deg = np.maximum(np.asarray(A.sum(1)).ravel(), 1)[:, None]
        for _ in range(60 if big else 14): D = D + .8 * k * (A @ D / deg - D)
        o = np.argsort(-D, 1)[:, :4]; w4 = np.take_along_axis(D, o, 1); w4 /= w4.sum(1, keepdims=True); q = np.floor(w4 * 255 + .5).astype(int); q[:, 0] += 255 - q.sum(1)
        ch = (k[inv, 0] > .02); m.J[ch] = o[inv][ch]; W8 = np.round(m.W * 255).astype(int); W8[ch] = q[inv][ch]
        b[m.wat:m.wat + m.n * 4] = m.J.astype('u1').tobytes(); b[m.wat + m.n * 4:m.wat + m.n * 8] = W8.astype('u1').tobytes()
    # the points moved, so everything below starts from where they are now
    S['pos'], S['nrm'] = of(fine.pos), unit(of(fine.nrm)); S['tree'] = cKDTree(S['pos'])
    # ---- clothes: signed distance to the edge at every vertex
    P, G = S['pos'], S['grp']; body = G == 0
    crotch = P[body & (np.abs(P[:, 0]) < .008) & (P[:, 2] < hip[2])][:, 2]; crotch = np.percentile(crotch, 1)
    label = np.where(of(fine.part['hand']) > .5, 0., old)
    # both sides count for the body, so the cut is the same left and right
    flip = [-1, 1, 1]; mirror = cKDTree(P * flip).query(P, workers=-1)[1]; label = np.where(body, (label + label[mirror]) / 2, label)
    fs = votes(P, S['nrm'], G, S, np.where(G == 2, .0045, .010), label[:, None], 220)[:, 0]
    for _ in range(2): fs = votes(P, S['nrm'], G, S, np.where(G == 2, .003, .009), np.clip((fs - .5) * 3 + .5, 0, 1)[:, None], 200)[:, 0]
    rimpts = P[np.abs(fs - .5) < .10]; rimgrp = G[np.abs(fs - .5) < .10]

    def seam(lo, hi):   # waist or lower edge of the top as one even curve around the body
        q = rimpts[(rimgrp == 0) & (rimpts[:, 2] > hip[2] + lo) & (rimpts[:, 2] < hip[2] + hi)]
        if len(q) < 150: return None
        basis = lambda q: np.stack([np.ones(len(q)), q[:, 0] ** 2, q[:, 1], q[:, 1] ** 2, q[:, 1] ** 3], 1); w = np.ones(len(q))
        for _ in range(8): c = np.linalg.lstsq(basis(q) * w[:, None], q[:, 2] * w, rcond=None)[0]; w = 1 / (1 + (np.abs(basis(q) @ c - q[:, 2]) / .004) ** 2)
        print('seam', len(q), 'spread %.1f mm' % (np.median(np.abs(basis(q) @ c - q[:, 2])) * 1000)); return lambda q: basis(q) @ c
    waist, under = seam(.075, .19), seam(.20, .30)
    def top_shape(p):   # neckline, straps and armholes, the same left and right, in millimetres
        x, y, z = np.abs(p[:, 0]), p[:, 1], p[:, 2]; back = 1 / (1 + np.exp(-(y - .010) / .012)); mix = lambda a, b: a * (1 - back) + b * back
        ease = lambda t: np.clip(t, 0, 1) ** 2 * (3 - 2 * np.clip(t, 0, 1)); zt = 1.385
        wn, dn = mix(.080, .066), mix(.112, .075); r = ((x / wn) ** 2.5 + (np.maximum(zt - z, 0) / dn) ** 2.5) ** .4
        outer = mix(.112 + .060 * ease((1.300 - z) / .085), .106 + .070 * ease((1.285 - z) / .085))
        return np.minimum(np.minimum((r - 1) * np.minimum(wn, dn), outer - x), z - under(p)) * 1000
    hem = lambda p: crotch - .030 + .018 * (np.abs(p[:, 0]) / .20).clip(0, 1) ** 1.5
    for m in meshes:
        f = votes(m.pos, m.nrm, m.grp, S, np.where(m.grp == 2, .003, .009), np.clip((fs - .5) * 3 + .5, 0, 1)[:, None], 260)[:, 0]; mm = np.zeros(m.n)
        for g in range(3):
            me = m.grp == g; c = rimpts[rimgrp == g]
            if me.any(): mm[me] = np.where(f[me] > .5, 1, -1) * (cKDTree(c).query(m.pos[me])[0] * 1000 if len(c) else 99.)
        near = (f - .5) * np.where(m.grp == 2, .0035, .0115) * 2507 / 1.6; mm = np.where(np.abs(near) < 5, near, mm)
        z, own = m.pos[:, 2], m.grp == 0; low = own & (z < hip[2] + .195)
        mm = np.where(low & (z > knee[2] - .10), np.minimum(waist(m.pos) - z, z - hem(m.pos)) * 1000, mm)
        if under: mm = np.where(own & ~low & (z < hip[2] + .32), np.minimum(np.where(z < hip[2] + .30, 99., mm), (z - under(m.pos)) * 1000), mm)
        if under:   # neckline, straps and armholes of the top, the same left and right
            shape = top_shape(m.pos); off = cKDTree(m.pos[own]).query(m.pos)[0] * 1400
            # the cloth ends a little before the arm begins
            seam_arm = cKDTree(m.pos[m.grp == 1]).query(m.pos)[0] * 1000 - 11; shape = np.where(own, np.minimum(shape, seam_arm), shape)
            mm = np.where(own & (z > hip[2] + .26), shape, np.where((m.grp == 1) & (off < 90) & (z > hip[2] + .26), np.minimum(shape, 4) - off * 1.5, mm))
        m.mm = np.where(m.part['hand'] > .5, -60, mm); fields.append(np.round(m.mm * 2).clip(-127, 127).astype('i1'))
    # ---- per texel
    T, K2 = raster(fine, w, h); on = T >= 0; tv, tk = fine.tri[T[on]], K2[on]
    tex = lambda v: (v[tv] * (tk[..., None] if v.ndim > 1 else tk)).sum(1)
    Q, QN, QA = tex(fine.pos), unit(tex(fine.nrm)), np.where(tex(fine.part['head']) > .4, 2, np.where(tex(fine.part['arm']) > .5, 1, 0)); Z = Q[:, 2]; head = tex(fine.part['head']) > .4

    def put(v):
        o = np.zeros((h, w)); o[on] = v
        return o
    # muscle borders: the region that weighs most nearby wins
    # front of the pelvis, above the crease of the hip: lower abs in the middle, hip flexors (40) beside them, left and right alike
    HIP = 40; ax = np.abs(P[:, 0]); out_x = abs(hip[0]) + .030; low, top = crotch + .012, hip[2] + .085
    crease = low + (top - low) * ((ax - .012) / (out_x - .012)).clip(0, None) ** .85
    pelvis = body & (fs > .4) & (P[:, 2] > crease) & (ax < out_x) & (S['nrm'][:, 1] < .05) & (P[:, 1] < hip[1] + .02) & (P[:, 2] < waist(P) + .03)
    middle = pelvis & (ax < .014 + .042 * ((P[:, 2] - low) / (top - low)).clip(0, 1.2)); print('pelvis', pelvis.mean().round(4), 'hip', hip.round(3), 'crotch', round(float(crotch), 3))
    right = np.median(P[look(0, suv) >= 64][:, 0]) > 0; side = 64 * ((P[:, 0] > 0) == right)
    for k in (0, 1):
        now = look(k, suv).copy(); now[pelvis] = (HIP + side)[pelvis] if k == 0 else side[pelvis]   # the deep layer stays empty where nothing lies below
        if k == 0: now[middle] = (21 + side)[middle]
        # the side of the belly ends at the waist; a strip of it further down would shine alone on the shorts
        strip = (now % 64 == 22) & body & (P[:, 2] < waist(P) - .006); now[strip] = (26 + side)[strip] if k == 0 else side[strip]; print('strip', strip.mean().round(5))
        ids, inv = np.unique(now, return_inverse=True); inv = inv.ravel(); one = np.eye(len(ids), dtype='f4')[inv]
        thigh = (P[:, 2] < hip[2] + np.where((np.abs(P[:, 0]) > .09) & (P[:, 1] > -.06), .12, .02)) & (P[:, 2] > knee[2] + .05) & body; one[np.ix_(thigh, ids % 64 == 0)] *= .0; one[pelvis] = np.eye(len(ids), dtype='f4')[inv[pelvis]]
        knees = (P[:, 2] < knee[2] + .035 - .02 * np.clip(P[:, 1] / .05, -1, 1)) & (P[:, 2] > knee[2] - .12) & body; legs = np.isin(ids % 64, range(25, 35)); gone = one[:, legs].sum(1) * knees
        one[np.ix_(knees, legs)] = 0; one[:, np.argmax(ids % 64 == 0)] += gone
        # under the clothes the map has holes: each takes the muscle nearest to it, so nothing black sits over a yellow muscle
        was_id = now; hole = (was_id % 64 == 0) & (fs > .5) & body & (P[:, 2] > knee[2] + .05) & (P[:, 2] < 1.5)
        have = body & (was_id % 64 != 0) & (P[:, 2] > knee[2] + .05)
        if k == 0 and hole.any() and have.any(): one[hole] = one[have][cKDTree(P[have]).query(P[hole], workers=-1)[1]]
        won = ids[votes(Q, QN, QA, S, .0115, one, 200).argmax(1)]; new = np.where(head, L[k][on], won)
        L[k] = spread(put(new).astype('u1'), on)
        if k == 0: first = new
    # light: even where the old clothes ended, then darker towards the edges of each muscle
    was = votes(Q, QN, QA, S, .006, old[:, None], 80)[:, 0]; calm = votes(Q, QN, QA, S, .011, look(3, suv)[:, None] / 255., 200)[:, 0]
    skin = (tex(fine.mm) < 0) & ~head; foot = tex(fine.part['foot']) > .4; lum = L[3][on] / 255.
    torn = (np.minimum(was, 1 - was) * 6).clip(0, 1) * ~head * ~foot; bare = ((was - .3) * 5).clip(0, 1) * skin * ~foot
    ring = (Z < crotch) & (Z > knee[2]) & (QA == 0) & (was < .1); lum = lum + (calm - lum) * torn
    lum = np.where(Z < hip[2] + .1, lum + (np.median(lum[ring]) - lum) * np.maximum(bare, torn), lum + (np.median(lum[skin]) - lum) * bare * .8)
    # stretched spots in the armpit
    fold = cKDTree(P[G == 1]).query(Q, workers=-1)[0]; fold2 = cKDTree(P[G == 0]).query(Q, workers=-1)[0]; fold = np.exp(-(np.where(QA == 1, fold2, fold) / .035) ** 2) * (QA < 2) * (Z > hip[2] + .3)
    broad = votes(Q, QN, QA, S, .02, look(3, suv)[:, None] / 255., 260)[:, 0]; lum = lum + (np.maximum(broad, np.median(lum[skin]) * .92) - lum) * fold * .9
    # cloth is one even fabric
    lum = np.where((tex(fine.mm) > 0) & ~head & ~foot, .30, lum)
    # borders between muscles as points, so that distances run over the body
    lab = first[cKDTree(Q).query(S['pos'], workers=-1)[1]]; nb = S['tree'].query(S['pos'], k=7, workers=-1)[1]
    edge = ((lab[nb] != lab[:, None]) & (lab[nb] % 64 > 0)).any(1) & (lab % 64 > 0); d = cKDTree(S['pos'][edge]).query(Q, workers=-1)[0]
    shade = .70 + .40 * np.where(first % 64 > 0, 1 - np.exp(-(d / .013) ** 1.3), .62)
    shade = np.where(head | (tex(fine.part['foot']) > .4) | (tex(fine.part['hand']) > .7), 1., shade)
    lum = ND.gaussian_filter(put(lum * shade), .9) / np.maximum(ND.gaussian_filter(on.astype(float), .9), 1e-6)
    L[3] = np.round(spread(np.where(on, lum, 0), on).clip(0, 1) * 255)
    b[lay:lay + 5 * w * h] = L.astype('u1').tobytes()
b += b'CLTH' + b''.join(f.tobytes() for f in fields)
open(dst, 'wb').write(b); print(dst, len(b))
