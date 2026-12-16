"""Kaggle equipment models -> one small pack for min-render-3d.
blender -b --factory-startup -P export_eq.py -- <root> <out.eqp>
Hand-held items: grip centre at the origin, handle along X, weight hanging to -Z (or cable going to +Z). Stations: floor at z=0, centred, user faces -Y."""
import bpy, sys, struct, zlib
import numpy as np
root, out = sys.argv[sys.argv.index('--') + 1:]; G = root + '/kaggle/out_v3/glb/'
w = bytearray(b'MEQ1'); items = []


def load(f, yaw=0):
    bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.gltf(filepath=f); o = [q for q in bpy.data.objects if q.type == 'MESH'][0]
    M = np.array(o.matrix_world); X = np.array([v.co[:] for v in o.data.vertices]) @ M[:3, :3].T + M[:3, 3]; a = np.radians(yaw); X = X @ np.array([[np.cos(a), np.sin(a), 0], [-np.sin(a), np.cos(a), 0], [0, 0, 1]])
    return o, X - (X.min(0) + X.max(0)) / 2


def save(name, o, X, tris, vox=0):
    """vox: size of the cells for models made of many loose pieces; they become one closed surface first."""
    me = o.data; o.parent = None; o.matrix_world.identity(); me.vertices.foreach_set('co', X.ravel().astype('f')); me.update()
    if vox:
        from mathutils.kdtree import KDTree
        ca = me.color_attributes[0]; n = len(me.vertices); col = np.zeros((n, 4)); c = np.empty(len(ca.data) * 4, 'f'); ca.data.foreach_get('color', c); c = c.reshape(-1, 4)
        if ca.domain == 'CORNER': li = np.empty(len(me.loops), int); me.loops.foreach_get('vertex_index', li); cnt = np.bincount(li, minlength=n); [np.add.at(col[:, q], li, c[:, q]) for q in range(4)]; col /= np.maximum(cnt, 1)[:, None]
        else: col = c.astype(float)
        kd = KDTree(n); [kd.insert(v, q) for q, v in enumerate(X)]; kd.balance()
        with bpy.context.temp_override(active_object=o, object=o, selected_objects=[o]):
            m = o.modifiers.new('r', 'REMESH'); m.mode = 'VOXEL'; m.voxel_size = vox; bpy.ops.object.modifier_apply(modifier='r')
        me = o.data
        for a in list(me.color_attributes): me.color_attributes.remove(a)
        new = np.zeros((len(me.vertices), 4), 'f')
        for q, v in enumerate(me.vertices): near = [z[1] for z in kd.find_n(v.co, 5)]; new[q] = np.median(col[near], axis=0)
        new[:, 3] = 1; me.color_attributes.new('c', 'FLOAT_COLOR', 'POINT').data.foreach_set('color', new.ravel()); print('#    one surface:', name, len(me.vertices))
    with bpy.context.temp_override(active_object=o, object=o, selected_objects=[o]):
        m = o.modifiers.new('d', 'DECIMATE'); m.ratio = min(1, tris / len(me.polygons)); bpy.ops.object.modifier_apply(modifier='d')
    me = o.data; me.polygons.foreach_set('use_smooth', [True] * len(me.polygons)); me.set_sharp_from_angle(angle=.7); me.calc_loop_triangles(); ca = me.color_attributes[0]; corner = ca.domain == 'CORNER'; key = {}; V, N, C, T = [], [], [], []
    for t in me.loop_triangles:
        for l, n in zip(t.loops, t.split_normals):
            vi = me.loops[l].vertex_index; k = (vi, *(round(c * 5) for c in n))
            if k not in key:
                key[k] = len(V); V.append(me.vertices[vi].co[:]); N.append(n[:]); c = ca.data[l if corner else vi].color_srgb; C.append([c[0], c[1], c[2]])
            T.append(key[k])
    V, N, C = np.array(V), np.array(N), np.array(C); b = name.encode(); w.extend(struct.pack('<B', len(b)) + b + struct.pack('<II', len(V), len(T)))
    for a, t in ((np.round(V * 10000), '<i2'), (np.round(N * 127), 'i1'), (np.round(C.clip(0, 1) * 255 / 5) * 5, 'u1'), (np.array(T), '<u2')):
        w.extend(np.ascontiguousarray(a).astype(t).tobytes())
    items.append(name); print('#', name, 'size', np.round(np.ptp(V, axis=0), 2), 'lo', np.round(V.min(0), 2), 'verts', len(V), 'tris', len(T) // 3)


mid = lambda q: (q.min(0) + q.max(0)) / 2
# dumbbell, handle along X
o, X = load(root + '/kaggle/out_v2/01_dumbbell_s42.glb'); ax = int(np.argmax(np.ptp(X, axis=0)))
if ax == 1: X = X[:, [1, 0, 2]] * [1, -1, 1]
X *= .27 / np.ptp(X[:, 0]); X[:, 1:] -= mid(X[np.abs(X[:, 0]) < .03])[1:]; save('dumbbell', o, X, 1500)
# kettlebell: the handle's top bar at the origin
o, X = load(G + '03_kettlebell.glb'); X *= .275 / np.ptp(X[:, 2]); top = X[(X[:, 2] > X[:, 2].max() - .035)]
if np.ptp(top[:, 1]) > np.ptp(top[:, 0]): X = X[:, [1, 0, 2]] * [1, -1, 1]
c = X[(X[:, 2] > X[:, 2].max() - .032) & (np.abs(X[:, 0]) < .02)]; X -= [0, mid(c)[1], X[:, 2].max() - .017]; save('kettlebell', o, X, 1500)
for nm, f, L, rad in (('ez_bar', '14_ez_bar', 1.22, .025), ('lat_bar', '21_lat_bar', 1.18, .014), ('short_bar', '20_straight_bar_attachment', .52, .015)):
    o, X = load(G + f + '.glb'); X *= L / np.ptp(X[:, 0]); e = X[(np.abs(X[:, 0]) > L * .40) & (np.abs(X[:, 0]) < L * .46)]; r = [np.ptp(X[(X[:, 0] * s > L * .42) & (X[:, 0] * s < L * .44)][:, 1:], axis=0).mean() / 2 for s in (1, -1)]; k = rad / np.mean(r); print('#  thickness scale', round(float(k), 2))
    if nm == 'ez_bar': X[:, 1:] *= k; X[:, 1:] -= mid(X[np.abs(X[:, 0]) > L * .40])[1:]
    else: X -= [0, *mid(X[(np.abs(X[:, 0]) > L * .15) & (np.abs(X[:, 0]) < L * .2)])[1:]]
    save(nm, o, X, 1400)
o, X = load(G + '15_trap_bar.glb'); X *= 1.5 / np.ptp(X[:, 0]); save('trap_bar', o, X, 1800)
o, X = load(G + '07_cable_handle.glb'); X *= .215 / np.ptp(X[:, 2]); g = X[(X[:, 2] < X[:, 2].min() + .03) & (np.abs(X[:, 0]) < .03)]; X -= [0, *mid(g)[1:]]; save('handle', o, X, 1100)
o, X = load(G + '19_triceps_rope.glb'); X *= .40 / np.ptp(X[:, 2])
if np.ptp(X[:, 1]) > np.ptp(X[:, 0]): X = X[:, [1, 0, 2]] * [1, -1, 1]
X -= [0, 0, X[:, 2].max()]; save('rope', o, X, 1400)
o, X = load(G + '22_v_grip_handle.glb'); X *= .20 / np.ptp(X[:, 1]); lo = X[X[:, 2] < X[:, 2].min() + .03]; X -= [0, 0, mid(lo)[2]]; save('v_grip', o, X, 1200)
o, X = load(G + '30_ab_wheel.glb'); X *= .40 / np.ptp(X[:, 0]); save('ab_wheel', o, X, 1400)
# one ring of the pair: origin at the bottom of the ring, strap going up
o, X = load(G + '26_gymnastic_rings.glb'); print('#  rings', np.round(np.ptp(X, axis=0), 2)); X *= .235 / (np.ptp(X[X[:, 2] < 0][:, 2]) + 1e-9) * 1.0; save('rings', o, X, 1600)
# stations
for nm, f, yaw, S, tris in (('bench', '05_gym_bench', 90, (None, 1.22, .44), 1800), ('rack', '06_pullup_rack', 0, (1.22, 1.2, 2.35), 2600), ('dip', '24_dip_station', 0, (None, None, 1.42), 1800), ('captain', '29_captains_chair', 0, (None, None, 2.1), 2600),
                            ('cable_station', '16_cable_station', 0, (None, None, 2.25), 3000), ('preacher', '13_preacher_bench', 0, (None, None, .98), 2400), ('back_ext', '27_back_extension_bench', 0, (None, None, .86), 2200), ('ghd', '28_glute_ham_bench', 0, (None, None, 1.08), 2400), ('smith', '31_smith_machine', 0, (1.95, 1.2, 2.2), 2600)):
    o, X = load(G + f + '.glb', yaw); s = np.ptp(X, axis=0); base = next(a / b for a, b in zip(S, s) if a); X *= [a / b if a else base for a, b in zip(S, s)]; X[:, 2] -= X[:, 2].min(); save(nm, o, X, tris)
# ---- whole stations that take the place of drawn shapes
def dim(o, k):
    ca = o.data.color_attributes[0]; c = np.empty(len(ca.data) * 4, 'f'); ca.data.foreach_get('color', c); c = c.reshape(-1, 4); c[:, :3] = np.minimum(c[:, :3], .55) * k; ca.data.foreach_set('color', c.ravel())


def crop(o, X, keep):
    import bmesh
    bm = bmesh.new(); bm.from_mesh(o.data); bm.verts.ensure_lookup_table(); bmesh.ops.delete(bm, geom=[v for v in bm.verts if not keep[v.index]], context='VERTS'); bm.to_mesh(o.data); bm.free(); return X[keep]
# bar of length 1 along X, shaft radius 14 mm, collars at 31 % from the middle
o, X = load(G + '02_barbell.glb'); X /= np.ptp(X[:, 0]); r = np.linalg.norm(X[:, 1:] - mid(X[np.abs(X[:, 0]) < .1])[1:], axis=1); X[:, 1:] -= mid(X[np.abs(X[:, 0]) < .1])[1:]
h = np.histogram(np.abs(X[:, 0])[r > np.median(r[np.abs(X[:, 0]) < .1]) * 2.6], 50, (0, .5)); col = h[1][np.argmax(h[0][:40])]; shaft = np.percentile(r[np.abs(X[:, 0]) < .1], 90); print('#  collar', col, 'shaft', shaft)
ax = np.abs(X[:, 0]); X[:, 0] = np.sign(X[:, 0]) * np.where(ax < col, ax * .31 / col, .31 + (ax - col) * .19 / (.5 - col)); X[:, 1:] *= .014 / shaft; save('bar', o, X, 1300)
# adjustable bench, bent in one piece to four angles of the back rest; the crease is at the origin's y, seat at its real height
for target in (25, 42, 58, 75):
    o, X = load(G + '11_adjustable_bench.glb'); X *= 1.25 / np.ptp(X[:, 1]); X[:, 2] -= X[:, 2].min(); a = np.radians(42); d = np.array([0, np.cos(a), np.sin(a)]); n = np.array([0, -np.sin(a), np.cos(a)])
    t = mid(X[X[:, 2] > X[:, 2].max() - .05]); front = np.percentile(((X - t) @ n)[((X - t) @ d > -.5) & (np.abs(X[:, 0]) < .1) & (np.abs((X - t) @ n) < .1)], 97)
    seat = np.percentile(X[(X[:, 1] < X[:, 1].min() + .25) & (np.abs(X[:, 0]) < .1)][:, 2], 98); top = t + n * front; k = (top[2] - seat) / d[2]; piv = top - d * k   # where pad and seat planes meet
    L = (X - piv) @ d; N = (X - piv) @ n; sm = lambda v, a, b: (lambda q: q * q * (3 - 2 * q))(((v - a) / (b - a)).clip(0, 1)); w_ = sm(N, -.42, -.12) * sm(L, -.02, .10); r = np.radians(target - 42) * w_
    R = X - piv; X = np.c_[R[:, 0], R[:, 1] * np.cos(r) - R[:, 2] * np.sin(r), R[:, 1] * np.sin(r) + R[:, 2] * np.cos(r)] + [0, 0, seat]; X[:, 0] += piv[0]
    X[:, 2] = np.maximum(X[:, 2], 0); print('#  incline', target, 'seat', round(float(seat), 3), 'pad', round(float(k), 2)); save('inc%d' % target, o, X, 1900, .009)
o, X = load(G + '12_decline_bench.glb'); X *= 1.45 / np.ptp(X[:, 1]); X[:, 2] -= X[:, 2].min(); X *= [-1, -1, 1]
q = X[np.abs(X[:, 0]) < .1]; zt = [np.percentile(q[np.abs(q[:, 1] - y) < .04][:, 2], 99) for y in (-.12, .10, .35)]; print('#  decline pad tops', np.round(zt, 3)); X -= [0, -.12, 0]; save('decline', o, X, 2000)
# rack: the front cross bar at the origin, 1 high, 1 wide
o, X = load(G + '06_pullup_rack.glb'); X /= np.ptp(X, axis=0) * [1, 1 / .75, 1]; X[:, 2] -= X[:, 2].max(); f = X[(X[:, 2] > -.06) & (np.abs(X[:, 0]) < .2)]; print('#  rack bars at y', np.round(np.percentile(f[:, 1], [2, 25, 50, 75, 98]), 2)); X[:, 1] -= f[:, 1].min() + .012; save('pull_rack', o, X, 2600, .011)
# dip station: bar tops 1 high, bars at x +-1
o, X = load(G + '24_dip_station.glb'); X[:, 2] -= X[:, 2].min(); X[:, 2] /= X[:, 2].max(); g = X[(X[:, 2] > .93) & (X[:, 1] < X[:, 1].min() + .2)]; bx = np.median(np.abs(g[:, 0])); gz = np.median(g[:, 2]); print('#  dip bars at x', bx, 'z', gz, 'y', X[:, 1].min()); X[:, 0] /= bx; X[:, 2] /= gz; X[:, 1] -= X[:, 1].min() + .30; save('dips', o, X, 2000, .012)
# the user's plyo box, 1 x 1 x 1 around the origin
bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.gltf(filepath=root + '/../equipment_for_models/put_glb_here/25_plyo_box.glb'); o = [q for q in bpy.data.objects if q.type == 'MESH'][0]
M = np.array(o.matrix_world); X = np.array([v.co[:] for v in o.data.vertices]) @ M[:3, :3].T + M[:3, 3]; X = (X - mid(X)) / np.ptp(X, axis=0); ca = o.data.color_attributes.new('c', 'FLOAT_COLOR', 'POINT'); lum = np.tile([.62, .47, .31, 1.], (len(X), 1)); ca.data.foreach_set('color', lum.ravel().astype('f')); save('plyo', o, X, 900)
# weight stack tower of the cable row: floor at 0, 1.5 high, its back at y 0
o, X = load(G + '18_seated_cable_row.glb'); keep = X[:, 1] < X[:, 1].min() + .135; X = crop(o, X, keep); X = (X - mid(X)) / np.ptp(X, axis=0) * [.46, .24, 1.55]; X[:, 2] -= X[:, 2].min(); X[:, 1] *= -1; X[:, 0] *= -1; dim(o, .13); save('tower', o, X, 900, .010)
w[4:4] = struct.pack('<I', len(items)); open(out, 'wb').write(w); print('#', len(items), 'items', len(w) // 1024, 'KB, packed', len(zlib.compress(bytes(w), 9)) // 1024, 'KB')
