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


def crop(o, X, keep):
    import bmesh
    bm = bmesh.new(); bm.from_mesh(o.data); bm.verts.ensure_lookup_table(); bmesh.ops.delete(bm, geom=[v for v in bm.verts if not keep[v.index]], context='VERTS'); bm.to_mesh(o.data); bm.free(); return X[keep]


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
o, X = load(G + '26_gymnastic_rings.glb'); print('#  rings', np.round(np.ptp(X, axis=0), 2)); X *= .235 / (np.ptp(X[X[:, 2] < 0][:, 2]) + 1e-9) * 1.0; k = X[:, 0] < 0; X = crop(o, X, k); lo = X[X[:, 2] < X[:, 2].min() + .03]; X -= [mid(lo)[0], mid(lo)[1], X[:, 2].min() + .014]; save('rings', o, X, 1200)
# stations
for nm, f, yaw, S, tris in (('bench', '05_gym_bench', 90, (None, 1.22, .44), 1800),):
    o, X = load(G + f + '.glb', yaw); s = np.ptp(X, axis=0); base = next(a / b for a, b in zip(S, s) if a); X *= [a / b if a else base for a, b in zip(S, s)]; X[:, 2] -= X[:, 2].min(); save(nm, o, X, tris)
# ---- whole stations that take the place of drawn shapes
def dim(o, k):
    ca = o.data.color_attributes[0]; c = np.empty(len(ca.data) * 4, 'f'); ca.data.foreach_get('color', c); c = c.reshape(-1, 4); c[:, :3] = np.minimum(c[:, :3], .55) * k; ca.data.foreach_set('color', c.ravel())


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
# ---- one shape per item, made to unit size; the app stretches it to the size it needs
F = root + '/../equipment_final/'


def fresh(f, swap=None, yaw=0):
    """Model f; swap = order and signs of the axes."""
    o, X = load(F + f + '.glb', yaw)
    if swap: X = X[:, swap[0]] * swap[1]
    return o, X


def paint(o, X, f):
    """Colours from f(points) -> n x 3, or the model's own ones lifted so that black parts show on a dark page."""
    ca = o.data.color_attributes
    if callable(f):
        for a in list(ca): ca.remove(a)
        c = np.c_[f(X) / 1.75, np.ones(len(X))]; a = ca.new('c', 'BYTE_COLOR', 'POINT'); a.data.foreach_set('color_srgb', c.ravel().astype('f')); return
    a = ca[0]; c = np.empty(len(a.data) * 4, 'f'); a.data.foreach_get('color_srgb', c); c = c.reshape(-1, 4); c[:, :3] = (f * .5 + .62 * c[:, :3]).clip(0, .52);   # the app shows equipment 1.9 times brighter
    a.data.foreach_set('color_srgb', c.ravel())


def unit(X, size, about=None):
    X = X - mid(X); return X * (np.array(size, float) / np.ptp(X, axis=0))


o, X = fresh('04_weight_plate', ([1, 0, 2], [1, -1, 1])); X = unit(X, (1, 2, 2)); r = lambda X: np.linalg.norm(X[:, 1:], axis=1)
paint(o, X, lambda X: np.where(r(X)[:, None] < .17, [[.66, .67, .70]], np.where((r(X)[:, None] > .62) & (r(X)[:, None] < .70), [[.40, .41, .45]], [[.27, .28, .31]]))); save('plate', o, X, 1500)
o, X = fresh('61_stability_ball'); X = unit(X, (2, 2, 2)); paint(o, X, .10); save('stability_ball', o, X, 1500)
o, X = fresh('62_medicine_ball'); X = unit(X, (2, 2, 2)); paint(o, X, lambda X: np.where((np.floor(np.arctan2(X[:, 2], X[:, 0]) / np.pi * 4).astype(int) % 2 == 0)[:, None] & (np.abs(X[:, 1:2]) < .96), [[.93, .72, .12]], [[.20, .20, .22]])); save('medicine_ball', o, X, 3000)
o, X = fresh('63_balance_dome'); X = unit(X, (2, 2, 1)) + [0, 0, .5]; paint(o, X, .12); save('dome', o, X, 1600)
o, X = fresh('64_foam_roller'); ax = int(np.argmax(np.ptp(X, axis=0)))
if ax: X = X[:, [1, 0, 2] if ax == 1 else [2, 1, 0]] * [1, -1, 1]
X = unit(X, (2, 2, 2)); paint(o, X, .10); save('foam', o, X, 1600)
o, X = fresh('69_sandbag'); ax = int(np.argmax(np.ptp(X, axis=0)))
if ax: X = X[:, [1, 0, 2] if ax == 1 else [2, 1, 0]] * [1, -1, 1]
X -= mid(X); X /= np.ptp(X[:, 0]); paint(o, X, .15); save('sandbag', o, X, 1600)
o, X = fresh('81_step_platform'); X = unit(X, (1, 1, 1)); paint(o, X, .22); save('step', o, X, 1100)
o, X = fresh('85_hangboard'); X -= mid(X); X /= np.ptp(X[:, 0]); paint(o, X, .05); save('hangboard', o, X, 2600)
o, X = fresh('84_dip_belt', None, -90); X -= mid(X); X /= np.ptp(X[:, 0]); paint(o, X, .20); save('dip_belt', o, X, 2600)
o, X = fresh('82_jump_rope', ([2, 1, 0], [1, 1, -1])); X -= mid(X); X *= .17 / np.ptp(X[:, 0]); paint(o, X, .20); save('rope_grip', o, X, 700)
o, X = fresh('86_flexbar'); X -= mid(X); X[:, 1:] -= np.stack([np.interp(X[:, 0], np.linspace(X[:, 0].min(), X[:, 0].max(), 25), [mid(X[np.abs(X[:, 0] - q) < np.ptp(X[:, 0]) / 24])[k] for q in np.linspace(X[:, 0].min(), X[:, 0].max(), 25)]) for k in (1, 2)], 1)
X[:, 0] /= np.ptp(X[:, 0]); X[:, 1:] /= np.percentile(np.linalg.norm(X[np.abs(X[:, 0]) < .3][:, 1:], axis=1), 90); paint(o, X, .22); save('flexbar', o, X, 900)
o, X = fresh('87_hand_gripper'); X -= mid(X); X /= np.ptp(X[:, 1]); paint(o, X, .20); save('gripper', o, X, 1500)
o, X = fresh('88_floor_sliders'); X = unit(X, (2, 2, 1)); paint(o, X, .25); save('slider', o, X, 500)
o, X = fresh('83_barbell_pad'); top = X[X[:, 2] > np.percentile(X[:, 2], 99.9) - .02 * np.ptp(X[:, 0])]; cy = mid(top)[1]; zt = X[:, 2].max()
near = X[(np.abs(X[:, 1] - cy) < .12 * np.ptp(X[:, 0]))]; slab = np.median(X[np.abs(X[:, 1] - cy) > .35 * np.ptp(X[:, 1])][:, 2]); rad = (zt - slab) / 2 * .98; keep = np.linalg.norm(X[:, 1:] - [cy, zt - rad], axis=1) < rad * 1.12
print('#  pad radius', rad, 'kept', keep.mean()); X = crop(o, X, keep); X -= [mid(X)[0], cy, zt - rad]; L = np.abs(X[np.linalg.norm(X[:, 1:], axis=1) > rad * .8][:, 0]).max(); X = np.c_[X[:, 0] / L, X[:, 1:] / rad]; keep = np.abs(X[:, 0]) < 1.02; X = crop(o, X, keep); paint(o, X, .24); save('bar_pad', o, X, 900)
# ---- machines: the frame stands on the floor in metres with the seat in the middle (x = 0); moving arms are items of
# their own with the axle at the origin, cut out along outlines drawn in the side view (y, z)
def within(X, poly):
    y, z = X[:, 1], X[:, 2]; r = np.zeros(len(X), bool); P = np.array(poly, float)
    for a, b in zip(P, np.roll(P, -1, 0)): r ^= ((a[1] > z) != (b[1] > z)) & (y < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1] + 1e-12) + a[0])
    return r


def machine(name, f, height, x0, arm=None, pivot=None, drop=None, move=0., tris=6500, arm_tris=2200, lift=.20, sx=1., yaw=0):
    def get():
        o, X = fresh(f, None, yaw); X = X - mid(X); X *= height / np.ptp(X[:, 2]); X[:, 2] -= X[:, 2].min(); X[:, 0] -= x0; paint(o, X, lift); return o, X
    o, X = get(); sel = arm(X) if arm else np.zeros(len(X), bool); gone = drop(X) if drop else np.zeros(len(X), bool)
    if arm: A = X[sel]; print('#  ', name, 'arm', A.min(0).round(3), A.max(0).round(3), sel.sum())
    keep = ~sel & ~gone
    if not keep.all(): X = crop(o, X, keep)
    X[:, 0] *= sx; save(name, o, X, tris)
    if arm:
        o, X = get(); X = crop(o, X, sel); X = X - [0, *pivot] + [move, 0, 0]; X[:, 0] *= sx; save(name + '_arm', o, X, arm_tris)


ab = lambda X: np.abs(X[:, 0])
machine('dip_seat', '71_seated_dip_machine', 1.95, 0, lambda X: within(X, [(-.52, .80), (-.42, 1.12), (.42, 1.42), (.60, 1.44), (.60, 1.18), (.30, .94), (-.30, .93), (-.39, .79)]) & (ab(X) > .245), (.27, 1.21))
machine('incline_press', '79_incline_chest_press_machine', 1.85, 0, lambda X: within(X, [(-.50, 1.155), (-.375, 1.02), (-.12, 1.25), (.094, 1.505), (.206, 1.64), (.15, 1.80), (-.15, 1.45)]) & (ab(X) > .25), (.289, 1.755))
machine('high_row', '75_high_row_machine', 2.0, 0, lambda X: within(X, [(-.47, 1.23), (-.43, .85), (-.27, .85), (-.285, 1.155), (-.1425, 1.342), (.0187, 1.511), (.187, 1.654), (.15, 1.86), (-.15, 1.56)]) & (ab(X) > .20), (.225, 1.89))
machine('leg_ext', '34_leg_extension', 1.75, -.33, lambda X: within(X, [(-.05, .90), (-.18, .84), (-.375, .30), (-.32, .13), (-.10, .16), (-.1415, .33), (-.225, .47), (-.04, .72)]) & (X[:, 0] < .46), (-.09, .805))
machine('leg_curl', '35_lying_leg_curl', 1.65, .375, lambda X: within(X, [(.95, .12), (.95, .48), (.70, .54), (.66, .40), (.60, .12)]) & (X[:, 0] < -.05), (.585, .626), move=.375)
machine('back_seat', '74_seated_back_extension_machine', 1.75, .30, lambda X: (X[:, 2] > .93) & (X[:, 2] < 1.32) & (X[:, 1] > .24) & (X[:, 1] < .66) & (X[:, 0] > -.47), (.476, .836))
machine('reverse_hyper', '73_reverse_hyper_machine', 1.3, 0, lambda X: (ab(X) < .37) & (X[:, 2] > .15) & (X[:, 2] < 1.0) & (X[:, 1] < -.30), (-.40, .99))
machine('shrug', '76_shrug_machine', 1.9, 0, lambda X: (ab(X) < .47) & within(X, [(-.78, 1.5), (-.78, 1.9), (-.12, 1.9), (-.05, 1.70), (.36, 1.55), (.36, 1.42), (.10, 1.40), (.06, 1.27), (-.10, 1.27), (-.15, 1.5)]), (.375, 1.49), sx=.62)
machine('seat_press', '77_horizontal_leg_press', 1.75, -.06, lambda X: (X[:, 1] > .20) & (X[:, 2] > .425) & (X[:, 0] < .27), (0, 0), arm_tris=5000)
machine('landmine', '67_landmine', .24, 0, lambda X: X[:, 2] > .24 * .46, (-.033, .24 * .40), tris=700, arm_tris=500)
# hack squat: the sled with back rest, shoulder pads and handles slides along the rails
machine('hack', '32_leg_press', 1.5, 0, lambda X: np.where(ab(X) < .285, within(X, [(-.36, .34), (-.36, .48), (.15, .95), (.45, 1.45), (.85, 1.45), (.78, 1.04), (.45, .82), (-.20, .38)]), within(X, [(-.36, .46), (.15, .95), (.45, 1.45), (.85, 1.45), (.78, 1.12), (.45, .905), (.10, .675), (-.33, .385)])), (0, 0), arm_tris=3200, tris=4000)
# chest fly: the app draws the two arms, they swing on axles above the shoulders
machine('pec_deck', '38_pec_deck', 1.68, -.073, drop=lambda X: ((X[:, 0] < -.40 + .073) & (X[:, 2] > .70) & (X[:, 2] < 1.42) & (X[:, 1] < .16)) | (X[:, 0] < -.46 + .073) | (X[:, 0] > .46 + .073), tris=5000)
# hip thrust: roller arms, and the back rest that turns with the trunk
pad72 = lambda X: (ab(X) < .22) & within(X, [(.28, .60), (.24, .70), (.72, 1.25), (.90, 1.25), (.86, 1.02)])
arm72 = lambda X: ~pad72(X) & within(X, [(-.32, .30), (-.32, .80), (.00, .80), (.05, .69), (.42, .88), (.62, .92), (.62, .745), (.46, .72), (.13, .60), (.13, .30)]) & ((ab(X) > .43) | (ab(X) < .27) | (X[:, 2] > .575 + .34 * X[:, 1]))
drop72 = lambda X: (pad72(X) | ((ab(X) < .29) & (X[:, 1] < .40) & (X[:, 1] > .02) & (X[:, 2] > .60)) | ((ab(X) < .27) & (X[:, 1] > .69) & (X[:, 2] > .44))) & ~arm72(X)
machine('hip_thrust', '72_hip_thrust_machine', 1.2, 0, arm72, (.51, .82), drop72, tris=4200, arm_tris=3600)
o, X = fresh('72_hip_thrust_machine'); X -= mid(X); X *= 1.2 / np.ptp(X[:, 2]); X[:, 2] -= X[:, 2].min(); paint(o, X, .20); X = crop(o, X, pad72(X)); print('#   pad', X.min(0), X.max(0)); X -= [0, .42, .775]; save('hip_thrust_pad', o, X, 900)
# ---- cardio machines, the user facing -y
def part(name, f, height, yaw, sel, at, tris=700, sx=1., lift=.20, x0=0):
    """A moving piece cut out of a machine, with the point 'at' as its origin."""
    o, X = fresh(f, None, yaw); X -= mid(X); X *= height / np.ptp(X[:, 2]); X[:, 2] -= X[:, 2].min(); X[:, 0] -= x0; paint(o, X, lift); k = sel(X); Y = X[k]; print('#  part', name, Y.min(0).round(3), Y.max(0).round(3), k.sum())
    X = crop(o, X, k) - np.array(at); X[:, 0] *= sx; save(name, o, X, tris)


box = lambda X, x, y, z: (X[:, 0] > x[0]) & (X[:, 0] < x[1]) & (X[:, 1] > y[0]) & (X[:, 1] < y[1]) & (X[:, 2] > z[0]) & (X[:, 2] < z[1])
machine('treadmill', '54_treadmill', 1.45, 0, yaw=180, tris=4500)
machine('stairs', '59_stair_machine', 2.0, 0, yaw=180, tris=5500)
seat58 = lambda X: box(X, (-.3, .3), (-.11, .03), (.318, .5))
machine('rower', '58_rowing_machine', .95, 0, yaw=180, drop=seat58, tris=5500)
part('rower_seat', '58_rowing_machine', .95, 180, seat58, (0, -.035, .318))
machine('recumbent', '78_recumbent_bike', 1.25, 0, yaw=90, tris=5500)
machine('spin_bike', '56_spin_bike', 1.2, 0, yaw=180, tris=5500)
arms55 = lambda X: (np.abs(X[:, 0] - .02) > .115) & (X[:, 2] > .66) & (X[:, 1] < .45)
crank55 = lambda X: box(X, (-.4, .4), (-.10, .10), (.44, .70)) & (np.abs(X[:, 0] - .02) > .05)
machine('air_bike', '55_air_bike', 1.25, 0, yaw=270, drop=lambda X: arms55(X) | crank55(X), tris=6000)
part('air_bike_arm_a', '55_air_bike', 1.25, 270, lambda X: arms55(X) & (X[:, 0] < 0), (0, -.20, .55), 1200)
part('air_bike_arm_b', '55_air_bike', 1.25, 270, lambda X: arms55(X) & (X[:, 0] > 0), (0, -.20, .55), 1200)
part('crank', '55_air_bike', 1.25, 270, crank55, (0, 0, 0), 500)
hand57 = lambda X: (ab(X) > .17) & (X[:, 1] < -.45) & (X[:, 2] > .97)
ped57 = lambda X: box(X, (-.4, .4), (-.62, .10), (.17, .40)) & (ab(X) > .05) & ~((X[:, 1] < -.50) & (X[:, 2] > .33))
machine('elliptical', '57_elliptical', 1.6, 0, yaw=90, drop=lambda X: hand57(X) | ped57(X), tris=5000)
for q, c in (('a', lambda X: X[:, 0] < 0), ('b', lambda X: X[:, 0] > 0)):
    part('elliptical_arm_' + q, '57_elliptical', 1.6, 90, lambda X: hand57(X) & c(X), (0, -.67, .98), 900); part('elliptical_step_' + q, '57_elliptical', 1.6, 90, lambda X: ped57(X) & c(X), (0, 0, 0), 900)
machine('ski', '60_ski_machine', 2.1, 0, yaw=180, drop=lambda X: (X[:, 2] > 1.94) & (ab(X) > .375), tris=4500)
machine('sled', '68_sled', 1.0, 0, yaw=180, sx=.72, tris=4500)
machine('belt_squat', '53_belt_squat', 1.3, 0, yaw=90, tris=4500)
lev47 = lambda X: box(X, (-.22, .22), (.03, .165), (.86, 1.03))
machine('assist', '47_assisted_pullup_dip', 2.2, 0, drop=lev47, sx=.70, tris=6000)
part('assist_pad', '47_assisted_pullup_dip', 2.2, 0, lev47, (0, .097, .94), 700)
machine('preacher_pad', '13_preacher_bench', .98, 0, yaw=180, tris=3500)
machine('glute_ham', '28_glute_ham_bench', 1.08, 0, yaw=270, tris=4500)
machine('knee_raise', '29_captains_chair', 2.1, 0, yaw=90, tris=4500, sx=.86)
# ---- the sixteen machines of the last set
fly_a = lambda X: ((X[:, 0] < -.327) & (X[:, 2] > .70) & (X[:, 2] < 1.42) & (X[:, 1] < .16)) | (X[:, 0] < -.387)
part('fly_arm_a', '38_pec_deck', 1.68, 0, fly_a, (-.36, .20, 1.28), 1100, x0=-.073)
part('fly_arm_b', '38_pec_deck', 1.68, 0, lambda X: X[:, 0] > .50, (.50, .20, 1.28), 1100, x0=-.073)
machine('lat_seat', '17_lat_pulldown', 2.15, 0, lambda X: (ab(X) > .17) & box(X, (-.7, .7), (-.2, .2), (.535, .78)), (0., .55), yaw=180, drop=lambda X: box(X, (-.7, .7), (.20, .50), (1.45, 1.92)), tris=5500)
machine('row_seat', '18_seated_cable_row', 2.0, 0, yaw=180, drop=lambda X: box(X, (-.2, .2), (-.28, .36), (.458, .78)) | box(X, (-.7, .7), (-.07, .27), (.37, .5)), tris=5500)
def smith():
    """The rails lean a little; they are set upright so that the bar moves straight, and stand at y = 0."""
    o, X = fresh('31_smith_machine'); X -= mid(X); X *= 2.15 / np.ptp(X[:, 2]); X[:, 2] -= X[:, 2].min(); paint(o, X, .20)
    q = (ab(X) > .55) & (ab(X) < .70) & (X[:, 1] < -.20); lo, hi = [np.median(X[q & (np.abs(X[:, 2] - z) < .06) & (X[:, 1] < -.18)][:, 1]) for z in (.9, 1.75)]; k = (hi - lo) / .85; print('#  smith rail', lo, hi)
    Y = X.copy(); Y[:, 1] -= lo + k * (X[:, 2] - .9); bar = (np.abs(X[:, 2] - 1.28) < .055) & ((ab(X) < .52) | (ab(X) > .74)) & (np.abs(Y[:, 1]) < .12); Y = crop(o, Y, ~bar); save('smith', o, Y, 6000)
smith()
machine('sit_curl', '36_seated_leg_curl', 1.75, -.25, lambda X: ((X[:, 1] < -.50) & (X[:, 2] < .48) & (X[:, 2] > .12)) | box(X, (.31, .49), (-.80, -.40), (.12, .82)), (-.50, .80), tris=6000)
machine('chest_press', '37_chest_press', 1.95, 0, lambda X: (X[:, 1] < -.22) & (X[:, 1] > -.62) & (X[:, 2] > .90) & (X[:, 2] < 1.80) & ((ab(X) > .20) | ((X[:, 2] > 1.50) & (ab(X) > .12))), (-.24, 1.90), yaw=270, tris=6000)
machine('shoulder_press', '39_shoulder_press', 1.95, 0, lambda X: (X[:, 1] < -.17) & (X[:, 2] > .90) & (X[:, 2] < 1.80) & ((ab(X) > .22) | ((X[:, 2] > 1.55) & (ab(X) > .12))), (-.20, 1.90), tris=6000)
side40 = lambda X: (ab(X) > .17) & (X[:, 0] < .60) & (X[:, 2] > .86) & (X[:, 2] < 1.56) & (X[:, 1] < .345) & ((ab(X) > .34) | (X[:, 2] > 1.28))
machine('side_raise', '40_lateral_raise', 1.8, -.15, drop=side40, tris=6000)
part('side_raise_arm_a', '40_lateral_raise', 1.8, 0, lambda X: side40(X) & (X[:, 0] < 0), (-.23, 0, 1.45), 1500, x0=-.15)
part('side_raise_arm_b', '40_lateral_raise', 1.8, 0, lambda X: side40(X) & (X[:, 0] > 0), (.23, 0, 1.45), 1500, x0=-.15)
machine('sit_row', '41_seated_row', 1.85, .045, lambda X: (ab(X) > .17) & (X[:, 2] > .82) & (X[:, 2] < 1.31) & (X[:, 1] > -.06), (0, 0), yaw=180, tris=6000)
leg43 = lambda X: box(X, (-.42, .42), (-.70, -.08), (.09, .90)) & (ab(X) > .13) & ~((X[:, 2] > .46) & (X[:, 2] < .60) & (X[:, 1] > -.14) & (ab(X) < .24))
machine('hip_sit', '43_hip_abductor_adductor', 1.65, -.26, drop=leg43, tris=6000)
part('hip_sit_arm_a', '43_hip_abductor_adductor', 1.65, 0, lambda X: leg43(X) & (X[:, 0] < 0), (-.13, .10, 0), 1500, x0=-.26)
part('hip_sit_arm_b', '43_hip_abductor_adductor', 1.65, 0, lambda X: leg43(X) & (X[:, 0] > 0), (.13, .10, 0), 1500, x0=-.26)
machine('kickback', '44_glute_kickback', 1.75, .27, lambda X: ((X[:, 1] < -.36) & (X[:, 2] < .55) & (X[:, 2] > .28) & (X[:, 0] > -.52)) | box(X, (-.53, -.40), (-.52, -.22), (.30, 1.02)) | box(X, (-.86, -.40), (-.44, -.20), (.85, 1.0)), (-.33, .92), tris=6000)
machine('sit_calf', '46_seated_calf', .90, 0, lambda X: (X[:, 1] < .10) & (X[:, 2] > .455) | box(X, (-.2, .2), (-.40, -.02), (.28, .5)), (.05, .515), tris=4000)
arm48 = lambda X: (ab(X) < .46) & (((X[:, 2] > 1.12) & (X[:, 1] > .36)) | (X[:, 2] > 1.32))
machine('ab_crunch', '48_ab_crunch', 1.85, -.35, drop=lambda X: arm48(X - [.25, 0, 0]), tris=5000)
part('ab_crunch_arm', '48_ab_crunch', 1.85, 0, arm48, (0, .33, 1.08), 2600, x0=-.10)
machine('torso_turn', '49_torso_rotation', 1.8, -.29, lambda X: (ab(X) < .34) & (X[:, 2] > .50) & (X[:, 2] < .90) & (X[:, 1] < .31), (.03, 0), tris=6000)
machine('arm_curl', '50_biceps_curl', 1.55, -.02, lambda X: box(X, (-.55, .55), (-.90, -.485), (.50, .83)) | box(X, (-.60, -.41), (-.75, -.20), (.66, 1.2)), (-.36, .99), tris=6000)
arm51 = lambda X: (ab(X) < .46) & (X[:, 1] > -.12) & (X[:, 1] < .32) & (((X[:, 2] > .97) & (ab(X) > .19)) | (X[:, 2] > 1.66))
machine('arm_press', '51_triceps_extension', 1.75, -.29, drop=lambda X: arm51(X - [.09, 0, 0]), tris=5000)
part('arm_press_arm', '51_triceps_extension', 1.75, 0, arm51, (0, 0, 0), 2400, x0=-.20)
machine('pull_over', '52_pullover', 1.67, 0, lambda X: (X[:, 1] < .20) & (X[:, 2] > 1.05) & ((ab(X) > .30) | (X[:, 2] > 1.19)), (.07, 1.06), sx=.76, tris=6000)
# grip of the wrist roller, unit width, its middle at the origin
o, X = fresh('70_wrist_roller'); X -= mid(X); X *= .5 / np.ptp(X[:, 2]); X[:, 2] -= X[:, 2].min(); X = crop(o, X, X[:, 2] > .435); X -= mid(X); X *= .52 / np.ptp(X[:, 0]); paint(o, X, .20); save('roller_grip', o, X, 700)
# a piece of the pole of the cable station, 1 high
o, X = fresh('16_cable_station'); X -= mid(X); X *= 2.3 / np.ptp(X[:, 2]); X[:, 2] -= X[:, 2].min(); paint(o, X, .20); q = (X[:, 0] > 1) & (X[:, 2] > .4) & (X[:, 2] < .9) & (X[:, 1] < -.33) & (X[:, 1] > -.45); X = crop(o, X, q); X -= mid(X); X[:, 2] = (X[:, 2] - X[:, 2].min()) / np.ptp(X[:, 2]); save('pole', o, X, 300)
# the flat part of the mat, 1 x 1 with its top at 0
o, X = fresh('10_gym_mat'); X -= mid(X); X *= .1 / np.ptp(X[:, 2]); X[:, 2] -= X[:, 2].min(); X = crop(o, X, (X[:, 0] > -.09) & (X[:, 2] < .03)); X = X[:, [1, 0, 2]] * [1, -1, 1]; X = unit(X, (1, 1, 1)) - [0, 0, .5]; paint(o, X, .26); save('mat', o, X, 400)
# one column of the cable station, its pole on the z axis, the user on the -y side; the pulley block slides on the pole
o, X = fresh('16_cable_station'); X -= mid(X); X *= 2.3 / np.ptp(X[:, 2]); X[:, 2] -= X[:, 2].min(); paint(o, X, .20)
pole = X[(X[:, 0] > 1) & (X[:, 2] > .4) & (X[:, 2] < .9) & (X[:, 1] < -.33) & (X[:, 1] > -.45)]; c = mid(pole); print('#   pole', c, np.ptp(pole, axis=0)); X -= [c[0], c[1], 0]
right = (X[:, 0] > -.30); block = right & (X[:, 1] < .075) & (X[:, 2] > 1.05) & (X[:, 2] < 1.64); X0 = X.copy(); Y = crop(o, X, right & ~block); save('column', o, Y, 4200)
o, X = fresh('16_cable_station'); X -= mid(X); X *= 2.3 / np.ptp(X[:, 2]); X[:, 2] -= X[:, 2].min(); paint(o, X, .20); X -= [c[0], c[1], 0]; X = crop(o, X, block & (X[:, 2] > 1.30) & (X[:, 1] > -.205)); print('#   block', X.min(0), X.max(0)); X[:, 2] -= 1.45; save('pulley', o, X, 900)
w[4:4] = struct.pack('<I', len(items)); open(out, 'wb').write(w); print('#', len(items), 'items', len(w) // 1024, 'KB, packed', len(zlib.compress(bytes(w), 9)) // 1024, 'KB')
