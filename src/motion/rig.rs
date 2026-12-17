//! Poses a figure by anatomy: trunk angles, limbs by joint angle or by contact point, hands closed on handles.
//! World axes: +x is the figure's left, -y its front, +z up. Side index 0 = left, 1 = right. Lengths in metres.
use min_engine::render_3d::{v3, Figure, Mesh, Xf, M3, V3};

pub const L: usize = 0;
pub const R: usize = 1;
pub const LR: [usize; 2] = [L, R];

pub fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
/// Smooth 0..1 ramp with zero speed at both ends.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (6.0 * t - 15.0) + 10.0)
}
pub fn sg(x: usize) -> f32 {
    if x == L {
        1.0
    } else {
        -1.0
    }
}
fn deg_between(a: V3, b: V3) -> f32 {
    a.unit().dot(b.unit()).clamp(-1.0, 1.0).acos().to_degrees()
}

struct ArmIx {
    clav: usize,
    shoulder: usize,
    up: [usize; 2],
    fore: [usize; 3],
    wrist: usize,
    fingers: [usize; 15],
}
struct LegIx {
    thigh: [usize; 2],
    shank: [usize; 2],
    foot: usize,
    toe: usize,
    toes: [usize; 3],
}
struct Ix {
    spine: [usize; 5],
    neck: [usize; 3],
    head: usize,
    arm: [ArmIx; 2],
    leg: [LegIx; 2],
}

/// How the hand is turned.
#[derive(Clone, Copy)]
pub enum Hand {
    /// Forearm rotation: 90 palm up, 0 thumb up, -90 palm down.
    Sup(f32),
    /// Direction the thumb side of the handle points to.
    Axis(V3),
    /// Full hand rotation, for flat hands on a surface.
    Flat(M3),
}

pub struct Rig<'f> {
    pub fig: &'f Figure,
    pub female: bool,
    ix: Ix,
    rot: Vec<Option<M3>>,
    pub root: V3,
    pub xf: Vec<Xf>,
    pub trunk: M3,
    pub pelvis: M3,
    /// Hip joint height, thigh, shank, upper arm, forearm, shoulder half width, hip half width.
    pub hip_z: f32,
    pub thigh: f32,
    pub shank: f32,
    pub uarm: f32,
    pub farm: f32,
    pub sh_w: f32,
    pub hip_w: f32,
    pub torso: f32,
    /// Distance from the hip joint to the back of the body and to the front.
    pub back: f32,
    pub front: f32,
    pub ankle: f32,
    /// Hip height when lying on the back so that the shoulder blades touch the surface too.
    pub lie: f32,
    /// Extra forward shift of the hips found by balancing.
    pub shift: f32,
    pub balance: bool,
    pub load: Vec<(V3, f32)>,
    /// Coloured props made for this frame and ready-made ones by name.
    pub prop: Mesh,
    pub gear: Vec<(&'static str, Xf)>,
    /// Closed hands with a short handle: place and direction of the grip. A cable or strap that starts there gets a real handle.
    pub grips: Vec<(V3, V3)>,
    pub flex: [f32; 2],
    /// Height of the surface each foot was planted on.
    pub sole_z: [f32; 2],
    /// Simple shapes of the equipment; hands, feet and head stay out of them.
    pub solid: Vec<super::settle::Solid>,
    /// Hands closed on a handle stay where they are.
    pub held: [bool; 2],
    pub held_r: [f32; 2],
    /// Open hands that lie around something round.
    pub wrap: [bool; 2],
    pub carry: Vec<super::settle::Carry>,
    pub neck_now: (f32, f32, f32),
    /// Round bars drawn for this frame that skin lies against.
    pub bars: Vec<(V3, V3, f32)>,
}

impl<'f> Rig<'f> {
    pub fn new(fig: &'f Figure, female: bool) -> Option<Rig<'f>> {
        let b = |n: &str| fig.bone(n);
        let arm = |x: &str| -> Option<ArmIx> {
            let n = |s: &str| b(&format!("{s}.{x}"));
            let mut fingers = [0; 15];
            for (k, f) in fingers.iter_mut().enumerate() {
                *f = n(&format!("finger{}-{}", k / 3 + 1, k % 3 + 1))?;
            }
            Some(ArmIx { clav: n("clavicle")?, shoulder: n("shoulder01")?, up: [n("upperarm01")?, n("upperarm02")?], fore: [n("lowerarm01")?, n("lowerarm02")?, n("lowerarm03")?], wrist: n("wrist")?, fingers })
        };
        let leg = |x: &str| -> Option<LegIx> {
            let n = |s: &str| b(&format!("{s}.{x}"));
            Some(LegIx { thigh: [n("upperleg01")?, n("upperleg02")?], shank: [n("lowerleg01")?, n("lowerleg02")?], foot: n("foot")?, toe: n("toe3-1")?, toes: [n("toe3-1")?, n("toe3-2")?, n("toe3-3")?] })
        };
        let ix = Ix {
            spine: [b("spine05")?, b("spine04")?, b("spine03")?, b("spine02")?, b("spine01")?],
            neck: [b("neck01")?, b("neck02")?, b("neck03")?],
            head: b("head")?,
            arm: [arm("L")?, arm("R")?],
            leg: [leg("L")?, leg("R")?],
        };
        let h = |i: usize| fig.bones[i].head;
        let (hip, knee, ank) = (h(ix.leg[0].thigh[0]), h(ix.leg[0].shank[0]), h(ix.leg[0].foot));
        let (sh, el, wr) = (h(ix.arm[0].up[0]), h(ix.arm[0].fore[0]), h(ix.arm[0].wrist));
        let body = &fig.parts[0].lod[1].pos;
        let near = || body.iter().filter(|p| (p.z - hip.z).abs() < 0.06 && p.x.abs() < 0.12);
        let (lo, hi) = near().fold((0.0f32, 0.0f32), |a, p| (a.0.min(p.y - hip.y), a.1.max(p.y - hip.y)));
        Some(Rig {
            female,
            rot: vec![None; fig.bones.len()],
            root: V3::ZERO,
            xf: Vec::new(),
            trunk: M3::ID,
            pelvis: M3::ID,
            hip_z: hip.z,
            thigh: (knee - hip).len(),
            shank: (ank - knee).len(),
            uarm: (el - sh).len(),
            farm: (wr - el).len(),
            sh_w: sh.x,
            hip_w: hip.x,
            torso: sh.z - hip.z,
            back: hi,
            front: -lo,
            ankle: ank.z,
            lie: hi.max(0.105 + (sh.y - hip.y).max(0.0)),
            shift: 0.0,
            balance: false,
            load: Vec::new(),
            prop: Mesh::default(),
            gear: Vec::new(),
            grips: Vec::new(),
            flex: [0.0; 2],
            sole_z: [0.0; 2],
            solid: Vec::new(),
            held: [false; 2],
            held_r: [0.0145; 2],
            wrap: [false; 2],
            carry: Vec::new(),
            neck_now: (0.0, 0.0, 0.0),
            bars: Vec::new(),
            ix,
            fig,
        })
    }

    pub fn begin(&mut self) {
        self.rot.fill(None);
        self.root = V3::ZERO;
        self.balance = false;
        self.load.clear();
        self.prop = Mesh::default();
        self.gear.clear();
        self.grips.clear();
        self.sole_z = [0.0; 2];
        self.solid.clear();
        self.bars.clear();
        self.held = [false; 2];
        self.wrap = [false; 2];
        self.carry.clear();
        self.neck_now = (0.0, 0.0, 0.0);
        (self.trunk, self.pelvis) = (M3::ID, M3::ID);
    }

    pub fn solve(&mut self) {
        let mut xf = std::mem::take(&mut self.xf);
        self.fig.solve(self.root, &self.rot, &mut xf);
        self.xf = xf;
    }
    fn rest(&self, i: usize) -> V3 {
        self.fig.bones[i].head
    }
    fn pos(&self, i: usize) -> V3 {
        self.xf[i].at(self.rest(i))
    }
    fn set(&mut self, i: &[usize], r: M3) {
        for &i in i {
            self.rot[i] = Some(r);
        }
    }

    // ---- landmarks (after solve)
    pub fn shoulder(&self, x: usize) -> V3 {
        self.pos(self.ix.arm[x].up[0])
    }
    pub fn elbow(&self, x: usize) -> V3 {
        self.pos(self.ix.arm[x].fore[0])
    }
    pub fn wrist(&self, x: usize) -> V3 {
        self.pos(self.ix.arm[x].wrist)
    }
    pub fn hip(&self, x: usize) -> V3 {
        self.pos(self.ix.leg[x].thigh[0])
    }
    pub fn knee(&self, x: usize) -> V3 {
        self.pos(self.ix.leg[x].shank[0])
    }
    pub fn foot(&self, x: usize) -> V3 {
        self.pos(self.ix.leg[x].foot)
    }
    pub fn toe(&self, x: usize) -> V3 {
        self.pos(self.ix.leg[x].toe)
    }
    pub fn head(&self) -> V3 {
        let b = &self.fig.bones[self.ix.head];
        self.xf[self.ix.head].at(b.head.lerp(b.tail, 0.55))
    }
    pub fn head_bone(&self) -> u8 {
        self.ix.head as u8
    }
    pub fn head_rot(&self) -> M3 {
        self.xf[self.ix.head].r
    }
    pub fn hips(&self) -> V3 {
        self.hip(L).lerp(self.hip(R), 0.5)
    }
    pub fn chest(&self) -> V3 {
        self.shoulder(L).lerp(self.shoulder(R), 0.5)
    }
    /// Centre, axis and palm normal of whatever the hand is closed on.
    pub fn handle(&self, x: usize, radius: f32) -> (V3, V3, V3) {
        let g = &self.fig.grips[self.grip_ix(radius)][x];
        let w = self.xf[self.ix.arm[x].wrist];
        (w.at(g.centre), w.r * g.axis, w.r * g.palm)
    }
    fn grip_ix(&self, r: f32) -> usize {
        let d = |i: &usize| (self.fig.grips[*i][0].radius - r).abs();
        (0..self.fig.grips.len()).min_by(|a, b| d(a).total_cmp(&d(b))).unwrap_or(0)
    }

    // ---- trunk
    /// `pitch` leans the whole body forward (90 = face down, -90 = face up), `flex` curls the spine forward,
    /// `side` bends to the left, `twist` turns the chest to the left, `neck` nods.
    pub fn body(&mut self, pitch: f32, flex: f32, side: f32, twist: f32, neck: f32) {
        self.body_m(M3::rot(V3::X, pitch), flex, side, twist, neck);
    }
    pub fn body_m(&mut self, pelvis: M3, flex: f32, side: f32, twist: f32, neck: f32) {
        self.pelvis = pelvis;
        self.rot[0] = Some(pelvis);
        let spine = self.ix.spine;
        for (i, &b) in spine.iter().enumerate() {
            let k = (i + 1) as f32 / 5.0;
            self.trunk = pelvis * M3::rot(V3::X, flex * k) * M3::rot(V3::Y, side * k) * M3::rot(V3::Z, twist * k);
            self.rot[b] = Some(self.trunk);
        }
        self.neck(neck, 0.0, 0.0);
    }
    /// Head relative to the chest: nod, tilt to the left, turn to the left.
    pub fn neck(&mut self, nod: f32, tilt: f32, turn: f32) {
        self.neck_now = (nod, tilt, turn);
        let n = self.ix.neck;
        for (i, b) in n.into_iter().chain([self.ix.head]).enumerate() {
            let k = (i + 1) as f32 / 4.0;
            self.rot[b] = Some(self.trunk * M3::rot(V3::X, nod * k) * M3::rot(V3::Y, tilt * k) * M3::rot(V3::Z, turn * k));
        }
    }
    /// Moves the whole body so the hip centre is at `p`.
    pub fn hips_at(&mut self, p: V3) {
        self.solve();
        self.root += p - self.hips();
        self.solve();
    }
    pub fn shift_by(&mut self, d: V3) {
        self.root += d;
        self.solve();
    }

    // ---- legs
    fn leg(&mut self, x: usize, u: V3, d: V3, hinge: V3, foot: Option<M3>) {
        let g = &self.ix.leg[x];
        let (a, k, f) = (self.rest(g.thigh[0]), self.rest(g.shank[0]), self.rest(g.foot));
        let (thigh, shank, fi) = (g.thigh, g.shank, g.foot);
        self.flex[x] = deg_between(u, d);
        self.set(&thigh, M3::frame(u, hinge) * M3::frame(k - a, V3::X).t());
        let s = M3::frame(d, hinge) * M3::frame(f - k, V3::X).t();
        self.set(&shank, s);
        self.rot[fi] = Some(foot.unwrap_or(s));
        self.solve();
    }
    /// Joint angles relative to the pelvis. `turn` rotates the thigh outward, `point` points the toes.
    pub fn leg_fk(&mut self, x: usize, flex: f32, abd: f32, turn: f32, knee: f32, point: f32) {
        let s = sg(x);
        let hinge = M3::rot(V3::Z, s * turn) * V3::X;
        let m = M3::rot(V3::X, -flex) * M3::rot(V3::Y, -s * abd);
        let u = m * (-V3::Z);
        let h = m * hinge;
        let d = M3::rot(h, knee) * u;
        let p = self.pelvis;
        let (u, d, h) = (p * u, p * d, p * h);
        let g = &self.ix.leg[x];
        let rest = M3::frame(self.rest(g.foot) - self.rest(g.shank[0]), V3::X);
        let shank = M3::frame(d, h) * rest.t();
        self.leg(x, u, d, h, Some(M3::rot(h, point) * shank));
    }
    /// Ankle at `w`, knee towards `pole`, foot turned as given (or following the shank).
    pub fn leg_ik(&mut self, x: usize, w: V3, pole: V3, foot: Option<M3>) {
        self.solve();
        let (u, d, _) = two_bone(self.hip(x), w, self.thigh, self.shank, pole, 148.0);
        let axis = (w - self.hip(x)).unit();
        let hinge = pole.off(axis).unit().cross(axis);
        self.leg(x, u, d, hinge, foot);
    }
    /// Foot on a surface: ball of the foot at (lateral, forward) from the midline, at height `z`.
    /// `out` turns the toes outward, `heel` lifts the heel in degrees.
    pub fn plant(&mut self, x: usize, lat: f32, fwd: f32, z: f32, out: f32, heel: f32) {
        let s = sg(x);
        let r = M3::rot(V3::Z, s * out) * M3::rot(V3::X, heel);
        self.plant_r(x, v3(s * lat, -fwd, z), r, M3::rot(V3::Z, s * (out + 2.0)) * (-V3::Y));
    }
    pub fn plant_r(&mut self, x: usize, ball: V3, r: M3, pole: V3) {
        self.sole_z[x] = ball.z;
        let g = &self.ix.leg[x];
        let t = self.rest(g.toe);
        let off = self.rest(g.foot) - v3(t.x, t.y, 0.0);
        let w = ball + r * off;
        // with the foot far in front of the hip (lying or sitting) the knee points up, never through the floor
        self.solve();
        let ahead = (w - self.hip(x)).unit().dot(pole.unit()).max(0.0);
        self.leg_ik(x, w, pole.unit() + V3::Z * ahead, Some(r));
    }
    // ---- small moves used when something is in the way
    /// Heel, ankle and calf with the thickness around them.
    pub fn calf_points(&self, x: usize) -> [(V3, f32); 3] {
        let g = &self.ix.leg[x];
        let a = self.rest(g.foot);
        let (k, f) = (self.knee(x), self.foot(x));
        [(self.xf[g.foot].at(v3(a.x, a.y + 0.03, 0.045)), 0.034), (k.lerp(f, 0.85), 0.040), (k.lerp(f, 0.6), 0.050)]
    }
    pub fn sole_points(&self, x: usize) -> [V3; 4] {
        let g = &self.ix.leg[x];
        let (a, t) = (self.rest(g.foot), self.rest(g.toe));
        let xf = self.xf[g.foot];
        [v3(a.x, a.y + 0.045, 0.0), v3(a.x, a.y, 0.0), v3(t.x - 0.025, t.y, 0.0), v3(t.x + 0.025, t.y, 0.0)].map(|p| xf.at(p))
    }
    pub fn toe_tip(&self, x: usize) -> V3 {
        let g = &self.ix.leg[x];
        let t = self.fig.bones[g.toes[2]].tail;
        self.xf[g.foot].at(v3(t.x, t.y, 0.004))
    }
    /// Turns the foot at the ankle about a world axis.
    pub fn turn_foot(&mut self, x: usize, axis: V3, deg: f32) {
        let g = &self.ix.leg[x];
        let (f, t) = (g.foot, g.toes);
        let r = M3::rot(axis, deg) * self.xf[f].r;
        self.rot[f] = Some(r);
        self.set(&t, r);
        self.solve();
    }
    pub fn move_foot(&mut self, x: usize, d: V3) {
        let g = &self.ix.leg[x];
        let r = self.xf[g.foot].r;
        let (h, k, f) = (self.hip(x), self.knee(x), self.foot(x));
        let mut pole = (k - h.lerp(f, 0.5)).off((f - h).unit());
        if pole.len() < 0.01 {
            pole = self.pelvis * -V3::Y;
        }
        self.sole_z[x] += d.z;
        self.leg_ik(x, f + d, pole, Some(r));
    }
    pub fn palm_points(&self, x: usize) -> [V3; 4] {
        let a = &self.ix.arm[x];
        let k = |i: usize| self.pos(a.fingers[i]);
        let w = self.pos(a.wrist);
        [w, w.lerp(k(6), 0.5), k(3), k(12)]
    }
    pub fn move_hand(&mut self, x: usize, d: V3) {
        let Some(r) = self.rot[self.ix.arm[x].wrist] else { return };
        let was: Vec<Option<M3>> = self.ix.arm[x].fingers.iter().map(|&i| self.rot[i]).collect();
        let (s, e, w) = (self.shoulder(x), self.elbow(x), self.wrist(x));
        let mut pole = (e - s.lerp(w, 0.5)).off((w - s).unit());
        if pole.len() < 0.01 {
            pole = self.trunk * v3(sg(x) * 0.4, 1.0, -0.4);
        }
        let (u, f, p) = two_bone(s, w + d, self.uarm, self.farm, pole, 150.0);
        self.limb(x, u, f, Hand::Flat(r), -p, 0.0);
        for (i, m) in self.ix.arm[x].fingers.into_iter().zip(was) {
            self.rot[i] = m;
        }
        self.solve();
    }
    pub fn finger(&self, x: usize, k: usize) -> [M3; 3] {
        let f = self.ix.arm[x].fingers;
        std::array::from_fn(|i| self.xf[f[k * 3 + i]].r)
    }
    pub fn finger_points(&self, x: usize, k: usize) -> [V3; 3] {
        let f = self.ix.arm[x].fingers;
        let t = f[k * 3 + 2];
        [self.pos(f[k * 3 + 1]), self.pos(t), self.xf[t].at(self.fig.bones[t].tail)]
    }
    /// Opens a finger from `was`: straight at 1, bent back a little beyond.
    pub fn open_finger(&mut self, x: usize, k: usize, was: &[M3; 3], by: f32) {
        let a = &self.ix.arm[x];
        let f: [usize; 3] = std::array::from_fn(|i| a.fingers[k * 3 + i]);
        let Some(w) = self.rot[a.wrist] else { return };
        let palm = self.fig.grips[0][x].palm.unit();
        for (i, j) in f.into_iter().enumerate() {
            let b = &self.fig.bones[j];
            let t = (b.tail - b.head).unit();
            let flat = if k == 0 { t } else { t.off(palm).unit() };
            let ax = t.cross(flat);
            let m = if ax.len() > 1e-7 { M3::rot(ax, deg_between(t, flat)) } else { M3::ID };
            let back = M3::rot(flat.cross(palm), -36.0 * (by - 1.0).max(0.0));
            let to = w * back * m;
            let q = by.min(1.0);
            let (c0, c1) = (was[i].0.lerp(to.0, q).unit(), was[i].1.lerp(to.1, q));
            let y = c1.off(c0).unit();
            self.rot[j] = Some(M3(c0, y, c0.cross(y)));
        }
        self.solve();
    }
    /// Closes a finger from `was` towards a fist.
    pub fn curl_finger(&mut self, x: usize, k: usize, was: &[M3; 3], by: f32) {
        let a = &self.ix.arm[x];
        let f: [usize; 3] = std::array::from_fn(|i| a.fingers[k * 3 + i]);
        let Some(w) = self.rot[a.wrist] else { return };
        let fist = self.grip_ix(0.009);
        for (i, j) in f.into_iter().enumerate() {
            let to = w * self.fig.grips[fist][x].fingers[k * 3 + i];
            let c0 = was[i].0.lerp(to.0, by).unit();
            let y = was[i].1.lerp(to.1, by).off(c0).unit();
            self.rot[j] = Some(M3(c0, y, c0.cross(y)));
        }
        self.solve();
    }
    /// Balls that fill the legs and the trunk, for things carried close to them.
    pub fn body_balls(&self) -> Vec<(V3, f32)> {
        let mut v = Vec::with_capacity(24);
        let k = if self.female { 0.92 } else { 1.0 };
        for x in LR {
            let (h, n, f) = (self.hip(x), self.knee(x), self.foot(x));
            for (t, r) in [(0.08, 0.098), (0.3, 0.088), (0.5, 0.080), (0.7, 0.070), (0.9, 0.060)] {
                v.push((h.lerp(n, t), r * k));
            }
            for (t, r) in [(0.1, 0.058), (0.3, 0.060), (0.55, 0.050), (0.8, 0.040)] {
                v.push((n.lerp(f, t), r * k));
            }
        }
        let (h, c) = (self.hips(), self.chest());
        for t in [0.1, 0.35, 0.6, 0.82] {
            for s in [-1.0, 1.0] {
                v.push((h.lerp(c, t) + self.trunk * v3(s * 0.065, (self.back - self.front) * 0.5 - 0.01, 0.0), (self.front + self.back) * 0.5));
            }
        }
        v
    }
    /// Back, crown, forehead and sides of the head with the thickness around them.
    pub fn skull_points(&self) -> [(V3, f32); 3] {
        let (c, r) = (self.head(), self.head_rot());
        [(c + r * v3(0.0, 0.015, 0.02), 0.088), (c + r * v3(0.0, -0.02, 0.03), 0.085), (c + r * v3(0.0, 0.0, 0.05), 0.085)]
    }
    /// Bends the toes where the ground is in their way, as they do under a lifted heel.
    pub fn bend_toes(&mut self) {
        for x in LR {
            let (foot, toes) = (self.ix.leg[x].foot, self.ix.leg[x].toes);
            let f = self.xf[foot].r;
            let j = self.toe(x);
            let tip = self.fig.bones[toes[2]].tail - self.rest(toes[0]);
            let tip = v3(tip.x, tip.y, -self.rest(toes[0]).z + 0.004);
            let z = self.sole_z[x];
            if j.z - z > 0.14 || j.z < z - 0.03 {
                continue;
            }
            let mut deg = 0.0;
            while deg < 80.0 && (j + f * (M3::rot(V3::X, -deg) * tip)).z < z - 0.002 {
                deg += 2.0;
            }
            if deg > 0.0 {
                let r = f * M3::rot(V3::X, -deg);
                self.set(&toes, r);
            }
        }
        self.solve();
    }
    /// Forward position of the ball of the foot when standing at rest.
    pub fn ball_fwd(&self) -> f32 {
        -(self.rest(self.ix.leg[0].toe).y)
    }
    pub fn rest_hip_fwd(&self) -> f32 {
        -self.rest(self.ix.leg[0].thigh[0]).y
    }

    // ---- arms
    /// Shoulder blade: raised with the arm (`up` adds shrug), `fwd` reaches forward.
    pub fn girdle(&mut self, x: usize, elev: f32, up: f32, fwd: f32) {
        let s = sg(x);
        let r = self.trunk * M3::rot(V3::Y, -s * (-4.0 + (elev - 25.0).max(0.0) * 0.20 + up)) * M3::rot(V3::Z, -s * fwd);
        let (c, h) = (self.ix.arm[x].clav, self.ix.arm[x].shoulder);
        self.set(&[c, h], r);
    }

    fn limb(&mut self, x: usize, u: V3, f: V3, hand: Hand, pole: V3, curl: f32) -> M3 {
        let s = sg(x);
        let a = &self.ix.arm[x];
        let (up, fore, wrist, fingers) = (a.up, a.fore, a.wrist, a.fingers);
        let (sr, er, wr) = (self.rest(up[0]), self.rest(fore[0]), self.rest(wrist));
        let h0 = self.fig.hinge[x];
        let (u, f) = (u.unit(), f.unit());
        let c = u.cross(f);
        let by_pole = u.cross(pole).unit();
        let k = ((c.len() - 0.12) / 0.2).clamp(0.0, 1.0);
        let h = if c.len() > 1e-5 { (c.unit() * k + by_pole * (1.0 - k)).unit() } else { by_pole };
        let hf = h.off(f).unit();
        self.set(&up, M3::frame(u, h) * M3::frame(er - sr, h0).t());
        let base = M3::frame(f, hf) * M3::frame(wr - er, h0).t();
        self.rot[fore[0]] = Some(base);
        let (kn0, d0) = (self.rest(fingers[3]) - self.rest(fingers[12]), self.rest(fingers[6]).lerp(self.rest(fingers[9]), 0.5) - wr);
        let (lat, neu) = (hf * -s, hf.cross(f));
        let rad = match hand {
            Hand::Sup(d) => {
                let (sn, cs) = d.to_radians().sin_cos();
                neu * cs + lat * sn
            }
            Hand::Axis(a) => a.off(f).unit(),
            Hand::Flat(m) => (m * kn0).off(f).unit(),
        };
        let sup = rad.dot(lat).atan2(rad.dot(neu)).to_degrees();
        let w = match hand {
            Hand::Sup(_) => M3::frame(M3::rot(rad, curl * s) * f, rad) * M3::frame(d0, kn0).t(),
            Hand::Axis(a) => {
                let mut dir = f.off(a.unit());
                let bend = deg_between(dir, f);
                let a = if bend > 32.0 { a.unit().lerp(rad, 1.0 - 32.0 / bend).unit() } else { a.unit() };
                dir = f.off(a).unit();
                M3::frame(M3::rot(a, curl * s) * dir, a) * M3::frame(d0, kn0).t()
            }
            Hand::Flat(m) => m,
        };
        self.rot[wrist] = Some(w);
        // forearm rotation is shared by its three bones, like the radius turning over the ulna
        let k0 = base * kn0.off((wr - er).unit()).unit();
        let rel = k0.dot(lat).atan2(k0.dot(neu)).to_degrees();
        let d = (sup - rel + 180.0).rem_euclid(360.0) - 180.0;
        let t = if f.cross(neu).dot(lat) > 0.0 { 1.0 } else { -1.0 };
        self.rot[fore[1]] = Some(M3::rot(f, t * d * 0.5) * base);
        self.rot[fore[2]] = Some(M3::rot(f, t * d) * base);
        self.solve();
        w
    }

    /// Free arm by angles. `elev` from hanging down, `az` 0 = out to the side, 90 = forward, 180 = across;
    /// the forearm bends by `elbow` towards `pole`. All directions are in `frame`.
    pub fn arm(&mut self, frame: M3, x: usize, elev: f32, az: f32, elbow: f32, pole: V3, hand: Hand) {
        let (se, ce) = elev.to_radians().sin_cos();
        let (sa, ca) = az.to_radians().sin_cos();
        let s = sg(x);
        let u = frame * v3(s * se * ca, -se * sa, -ce);
        let rel = deg_between(u, self.trunk * (-V3::Z));
        self.girdle(x, rel, 0.0, 0.0);
        let p = (frame * v3(s * pole.x, pole.y, pole.z)).off(u).unit();
        let (sn, cs) = elbow.to_radians().sin_cos();
        self.limb(x, u, u * cs + p * sn, hand, p, 0.0);
    }
    /// Wrist at `w`, elbow towards `pole` (world).
    pub fn reach(&mut self, x: usize, w: V3, pole: V3, hand: Hand, up: f32, fwd: f32, curl: f32) -> M3 {
        self.held[x] = false;
        self.wrap[x] = false;
        self.solve();
        let e = deg_between(w - self.shoulder(x), self.trunk * (-V3::Z));
        self.girdle(x, e, up, fwd);
        self.solve();
        let (u, f, p) = two_bone(self.shoulder(x), w, self.uarm, self.farm, pole, 150.0);
        self.limb(x, u, f, hand, -p, curl)
    }
    /// Hand closed round a handle centred at `h` whose thumb side points along `axis`.
    pub fn hold(&mut self, x: usize, h: V3, axis: V3, radius: f32, pole: V3, up: f32, fwd: f32) {
        self.hold_c(x, h, axis, radius, pole, up, fwd, 0.0);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn hold_c(&mut self, x: usize, h: V3, axis: V3, radius: f32, pole: V3, up: f32, fwd: f32, curl: f32) {
        let off = self.fig.grips[self.grip_ix(radius)][x].centre - self.rest(self.ix.arm[x].wrist);
        self.solve();
        let mut w = h - (h - self.shoulder(x)).unit() * off.len();
        for _ in 0..5 {
            let r = self.reach(x, w, pole, Hand::Axis(axis), up, fwd, curl);
            w = h - r * off;
        }
        self.held[x] = true;
        self.held_r[x] = radius;
        self.close(x, radius);
    }
    /// Palm flat on a surface at `p` with the fingers pointing along `dir`; `n` points out of the surface.
    pub fn palm(&mut self, x: usize, p: V3, dir: V3, n: V3, pole: V3) {
        let a = &self.ix.arm[x];
        let (wr, mid) = (self.rest(a.wrist), self.rest(a.fingers[6]).lerp(self.rest(a.fingers[9]), 0.5));
        let g = &self.fig.grips[0][x];
        let d0 = (mid - wr).off(g.palm.unit()).unit();
        let m = M3::frame(dir.off(n.unit()).unit(), -n.unit()) * M3::frame(d0, g.palm).t();
        let w = p + n.unit() * 0.030 - m * d0 * 0.055;
        self.reach(x, w, pole, Hand::Flat(m), 0.0, 0.0, 0.0);
        // straight fingers along the surface
        let (fi, r0) = (self.ix.arm[x].fingers, m);
        for k in 1..5 {
            let i = [fi[k * 3], fi[k * 3 + 1], fi[k * 3 + 2]];
            // a relaxed hand: the fingers fan out a little and bend slightly at each joint
            let fan = [-9.0, -3.0, 4.0, 11.0][k - 1] * sg(x);
            for (n, j) in i.into_iter().enumerate() {
                let b = &self.fig.bones[j];
                let t = b.tail - b.head;
                let flat = t.off(g.palm.unit());
                let ax = t.cross(flat);
                let q = if ax.len() > 1e-7 { M3::rot(ax, deg_between(t, flat)) } else { M3::ID };
                let spread = if n == 0 { M3::rot(g.palm.unit(), fan) } else { M3::ID };
                let arch = M3::rot(t.cross(g.palm.unit()), 7.0 * (n as f32 + 1.0) * 0.5);
                self.rot[j] = Some(r0 * spread * q * arch);
            }
        }
    }
    /// Closes the fingers to fit a handle; a tiny radius makes a fist.
    pub fn close(&mut self, x: usize, radius: f32) {
        let g = self.grip_ix(radius);
        let Some(w) = self.rot[self.ix.arm[x].wrist] else { return };
        let fi = self.ix.arm[x].fingers;
        for (k, i) in fi.into_iter().enumerate() {
            self.rot[i] = Some(w * self.fig.grips[g][x].fingers[k]);
        }
    }
    /// Arm hanging loosely at the side.
    pub fn rest_arm(&mut self, x: usize) {
        let w = if self.female { 12.0 } else { 14.0 };
        self.arm(M3::ID, x, w, 10.0, 14.0, v3(0.1, -1.0, 0.0), Hand::Sup(0.0));
        self.close(x, 0.034);
    }

    /// Centre of mass ahead of the middle of the feet, in metres (positive = forward).
    pub fn lean_error(&self) -> f32 {
        let m = |a: V3, b: V3, w: f32| (a.lerp(b, 0.45), w);
        let mut parts = vec![(self.hips().lerp(self.chest(), 0.55), 0.46), (self.head(), 0.08)];
        for x in LR {
            parts.push(m(self.hip(x), self.knee(x), 0.10));
            parts.push(m(self.knee(x), self.foot(x), 0.06));
            parts.push(m(self.shoulder(x), self.wrist(x), 0.05));
        }
        parts.extend(self.load.iter().copied());
        let (c, w) = parts.iter().fold((V3::ZERO, 0.0), |a, p| (a.0 + p.0 * p.1, a.1 + p.1));
        let feet = (self.foot(L) + self.foot(R) + self.toe(L) + self.toe(R)) * 0.25;
        feet.y - (c * (1.0 / w)).y
    }

    /// Joints used to frame the camera.
    pub fn landmarks(&self) -> Vec<V3> {
        let mut v = vec![self.head() + self.head_rot() * v3(0.0, 0.0, 0.12)];
        for x in LR {
            v.extend([self.shoulder(x), self.elbow(x), self.wrist(x), self.hip(x), self.knee(x), self.toe(x), self.sole(x)]);
        }
        v
    }
    /// Point of the sole under the ankle.
    pub fn sole(&self, x: usize) -> V3 {
        let f = self.ix.leg[x].foot;
        self.xf[f].at(self.rest(f) - v3(0.0, 0.0, self.ankle))
    }
    /// Crown of the head.
    pub fn crown(&self) -> V3 {
        self.head() + self.head_rot() * v3(0.0, 0.0, 0.12)
    }
    /// Rotations and root of the current pose.
    pub fn snapshot(&self) -> (V3, Vec<M3>) {
        (self.root, self.xf.iter().map(|x| x.r).collect())
    }
    /// Replaces the pose by the average of several, so that stages of a long movement flow into each other.
    pub fn blend(&mut self, all: &[(V3, Vec<M3>)]) {
        let k = 1.0 / all.len() as f32;
        self.root = all.iter().fold(V3::ZERO, |a, p| a + p.0 * k);
        for i in 0..self.rot.len() {
            let sum = all.iter().fold((V3::ZERO, V3::ZERO), |a, p| (a.0 + p.1[i].0, a.1 + p.1[i].1));
            let x = sum.0.unit();
            let y = sum.1.off(x).unit();
            self.rot[i] = Some(M3(x, y, x.cross(y)));
        }
        self.solve();
    }
    /// Uses finished world rotations (hand-tuned motions) instead of a solved pose.
    pub fn set_raw(&mut self, bone: usize, r: M3) {
        self.rot[bone] = Some(r);
    }
}

/// Upper and lower segment directions that reach from `s` to `w`; the joint bends towards `pole`.
fn two_bone(s: V3, w: V3, a: f32, b: f32, pole: V3, most: f32) -> (V3, V3, V3) {
    let d = w - s;
    // the joint never folds further than `most` degrees
    let least = (a * a + b * b + 2.0 * a * b * most.to_radians().cos()).max(0.0).sqrt();
    let l = d.len().clamp(least, (a + b) * 0.998);
    let d = d.unit();
    let p = pole.off(d).unit();
    let c = ((a * a + l * l - b * b) / (2.0 * a * l)).clamp(-1.0, 1.0);
    let u = d * c + p * (1.0 - c * c).max(0.0).sqrt();
    (u, (d * l - u * a).unit(), p)
}
