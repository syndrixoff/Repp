//! Equipment drawn around the pose: bars, benches, cables, bands and machines with moving parts.
use super::rig::*;
use min_engine::render_3d::{v3, Xf, M3, V3};

pub const STEEL: [u8; 3] = [168, 171, 178];
pub const IRON: [u8; 3] = [72, 75, 83];
pub const FRAME: [u8; 3] = [92, 96, 106];
pub const PAD: [u8; 3] = [56, 59, 68];
pub const WOOD: [u8; 3] = [176, 138, 96];
pub const BAND: [u8; 3] = [196, 66, 62];
pub const ROPE: [u8; 3] = [60, 62, 68];
pub const MAT: [u8; 3] = [46, 52, 64];
pub const BALL: [u8; 3] = [92, 112, 140];

/// Slope of the pad of the decline bench model and its height under the hips.
const DECLINE: f32 = 14.1;
const DECLINE_TOP: f32 = 0.536;
/// Height of the seat of the adjustable bench model.
const INCLINE_SEAT: f32 = 0.47;

impl Rig<'_> {
    /// Barbell through `c` along `dir`; `plate` is the plate radius (0 = empty).
    pub fn barbell(&mut self, c: V3, dir: V3, len: f32, plate: f32) {
        let d = dir.unit();
        let h = len * 0.5;
        let in_ = h - 0.42f32.min(len * 0.19);
        let p = &mut self.prop;
        let up = hang(d, -V3::Z);
        if (1.2..1.3).contains(&len) {
            self.gear.push(("ez_bar", Xf::new(M3(d * (len / 1.22), up.1, up.2), c)));
        } else {
            self.gear.push(("bar", Xf::new(M3(d * len, up.1, up.2), c)));
        }
        for s in [-1.0, 1.0] {
            if plate > 0.0 {
                let a = in_ + 0.02;
                p.tube(&[(c + d * (s * a), plate - 0.008), (c + d * (s * (a + 0.006)), plate), (c + d * (s * (a + 0.034)), plate), (c + d * (s * (a + 0.040)), plate - 0.008)], 28, IRON);
                p.tube(&[(c + d * (s * (a + 0.0405)), plate * 0.62), (c + d * (s * (a + 0.0425)), plate * 0.62)], 24, FRAME);
                p.tube(&[(c + d * (s * (a + 0.042)), 0.045), (c + d * (s * (a + 0.052)), 0.042)], 14, STEEL);
            }
        }
    }
    /// Bar held in both hands: uses the real hand positions so it always sits in the grip.
    pub fn bar_in_hands(&mut self, r: f32, len: f32, plate: f32) -> V3 {
        self.solve();
        let (a, b) = (self.handle(L, r).0, self.handle(R, r).0);
        let c = a.lerp(b, 0.5);
        self.barbell(c, a - b, len, plate);
        self.load.push((c, 0.35));
        c
    }
    /// Ready-made item in one hand: handle along the grip, weight hanging away from the fingers' side given by `down`.
    pub fn in_hand(&mut self, x: usize, name: &'static str, r: f32, down: V3) {
        self.solve();
        let (c, a, _) = self.handle(x, r);
        self.gear.push((name, Xf::new(hang(a, down), c)));
        self.load.push((c, 0.10));
    }
    pub fn dumbbell(&mut self, x: usize) {
        self.solve();
        let n = self.handle(x, 0.0175).2;
        self.in_hand(x, "dumbbell", 0.0175, n);
    }
    pub fn kettlebell(&mut self, x: usize) {
        self.in_hand(x, "kettlebell", 0.0175, -V3::Z);
    }
    /// Ready-made item between both hands.
    pub fn both(&mut self, name: &'static str, r: f32, up: V3) -> V3 {
        self.solve();
        let (a, b) = (self.handle(L, r).0, self.handle(R, r).0);
        let c = a.lerp(b, 0.5);
        self.gear.push((name, Xf::new(hang(a - b, -up), c)));
        self.load.push((c, 0.25));
        c
    }
    pub fn plate(&mut self, c: V3, axis: V3, r: f32) {
        let a = axis.unit();
        self.prop.tube(&[(c - a * 0.02, r - 0.008), (c - a * 0.014, r), (c + a * 0.014, r), (c + a * 0.02, r - 0.008)], 28, IRON);
        self.prop.tube(&[(c - a * 0.023, r * 0.3), (c + a * 0.023, r * 0.3)], 16, STEEL);
        self.load.push((c, 0.12));
    }
    pub fn ball_at(&mut self, c: V3, r: f32, col: [u8; 3]) {
        self.prop.ball(Xf::new(M3::ID, c), v3(r, r, r), -1.0, if r > 0.2 { 28 } else { 20 }, col);
    }

    // ---- benches and supports
    pub fn pad(&mut self, c: V3, r: M3, half: V3) {
        self.prop.cuboid(Xf::new(r, c), half, 0.016, PAD);
    }
    pub fn post(&mut self, a: V3, b: V3) {
        self.prop.rod(a, b, 0.026, FRAME);
    }
    /// Bench whose back rest is inclined by `deg`; the body lies with its hips at `hip` (joint centre), head to +y.
    pub fn bench(&mut self, hip: V3, deg: f32) {
        let t = if deg.abs() < 1.0 { self.lie } else { self.back } + 0.035;
        if deg.abs() < 1.0 {
            let z = hip.z - t + 0.005;
            self.gear.push(("bench", Xf::new(M3(V3::X, V3::Y, v3(0.0, 0.0, (z + 0.03).max(0.1) / 0.44)), v3(hip.x, hip.y + 0.30, 0.0))));
            return;
        }
        let m = M3::rot(V3::X, deg);
        if deg > 0.0 {
            let name = match deg {
                d if d < 33.0 => ("inc25", 25.0),
                d if d < 50.0 => ("inc42", 42.0),
                d if d < 66.0 => ("inc58", 58.0),
                _ => ("inc75", 75.0),
            };
            // the crease of the pads, where the plane under the thighs meets the plane behind the back
            let (n, d) = (m * V3::Z, m * V3::Y);
            let seat = (hip.z - t).max(0.15);
            let k = (seat - (hip - n * t).z) / d.z;
            let crease = hip - n * t + d * k;
            let lean = M3::rot(V3::X, (deg - name.1) * 0.5);
            self.gear.push((name.0, Xf::new(lean * M3(V3::X, V3::Y, V3::Z * (seat / INCLINE_SEAT)), v3(hip.x, crease.y, 0.0))));
            return;
        }
        if deg > -32.0 {
            let top = hip + m * v3(0.0, 0.0, -t);
            self.gear.push(("decline", Xf::new(M3::rot(V3::X, deg + DECLINE) * M3(V3::X, V3::Y, v3(0.0, 0.0, top.z / DECLINE_TOP)), v3(top.x, top.y, 0.0))));
            return;
        }
        let c = hip + m * v3(0.0, 0.36, -t);
        self.pad(c, m, v3(0.145, 0.44, 0.032));
        if deg > 0.0 {
            self.pad(hip + v3(0.0, -0.16, -t - 0.01), M3::rot(V3::X, -6.0), v3(0.15, 0.15, 0.032));
        } else {
            let k = hip + m * v3(0.0, -0.40, -t);
            self.pad(hip + m * v3(0.0, -0.16, -t), m, v3(0.145, 0.16, 0.032));
            self.prop.rod(k + v3(-0.2, -0.03, 0.06), k + v3(0.2, -0.03, 0.06), 0.05, PAD);
            self.post(v3(0.0, k.y - 0.04, 0.0), k + v3(0.0, -0.03, 0.05));
        }
        self.post(v3(0.0, hip.y - 0.22, 0.03), v3(0.0, c.y + 0.30, 0.03));
        self.post(v3(0.0, hip.y - 0.12, 0.03), hip + v3(0.0, -0.12, -t - 0.03));
        self.post(v3(0.0, c.y + 0.20, 0.03), c - m * v3(0.0, -0.05, 0.04));
        for y in [hip.y - 0.22, c.y + 0.30] {
            self.prop.rod(v3(-0.24, y, 0.03), v3(0.24, y, 0.03), 0.028, FRAME);
        }
    }
    /// Box or step with its top at `z`.
    pub fn step_box(&mut self, c: V3, half: V3) {
        self.gear.push(("plyo", Xf::new(M3(V3::X * (half.x * 2.0), V3::Y * (half.y * 2.0), V3::Z * (half.z * 2.0)), c)));
    }
    /// Stool under a seated figure.
    pub fn stool(&mut self, z: f32) {
        self.solve();
        let h = self.hips();
        self.pad(v3(h.x, h.y - 0.05, z - 0.035), M3::ID, v3(0.18, 0.18, 0.035));
        self.post(v3(h.x, h.y - 0.05, 0.02), v3(h.x, h.y - 0.05, z - 0.06));
        self.prop.rod(v3(h.x - 0.2, h.y - 0.05, 0.025), v3(h.x + 0.2, h.y - 0.05, 0.025), 0.025, FRAME);
        self.prop.rod(v3(h.x, h.y - 0.27, 0.025), v3(h.x, h.y + 0.17, 0.025), 0.025, FRAME);
    }
    /// Machine seat with an upright back rest leaning back by `lean` degrees and a weight stack behind it.
    pub fn machine_seat(&mut self, lean: f32, stack: bool) {
        self.solve();
        let h = self.hips();
        let m = M3::rot(V3::X, -lean);
        let z = h.z - 0.115;
        self.pad(v3(0.0, h.y - 0.11, z), M3::ID, v3(0.19, 0.21, 0.035));
        self.pad(h + m * v3(0.0, self.back + 0.04, 0.34), m, v3(0.15, 0.036, 0.32));
        self.post(v3(0.0, h.y - 0.10, 0.02), v3(0.0, h.y - 0.10, z));
        self.post(v3(0.0, h.y + self.back + 0.14, 0.02), h + m * v3(0.0, self.back + 0.10, 0.55));
        self.prop.rod(v3(0.0, h.y - 0.35, 0.03), v3(0.0, h.y + 0.62, 0.03), 0.032, FRAME);
        self.prop.rod(v3(-0.28, h.y - 0.1, 0.03), v3(0.28, h.y - 0.1, 0.03), 0.028, FRAME);
        if stack {
            self.stack(h.y + self.back + 0.46);
        }
    }
    pub fn stack(&mut self, y: f32) {
        self.gear.push(("tower", Xf::new(M3::ID, v3(0.0, y, 0.0))));
    }
    /// Lever from a pivot to a hand or pad, the moving arm of plate and stack machines.
    pub fn lever(&mut self, pivot: V3, to: V3) {
        self.prop.rod(pivot, to, 0.022, STEEL);
        self.prop.ball(Xf::new(M3::ID, pivot), v3(0.04, 0.04, 0.04), -1.0, 12, FRAME);
    }
    /// Short handle through a closed hand.
    pub fn stub(&mut self, x: usize, r: f32) -> V3 {
        self.solve();
        let (c, a, _) = self.handle(x, r);
        self.prop.rod(c - a * 0.065, c + a * 0.065, r, ROPE);
        c
    }
    /// Round foam roller pressed against a limb.
    pub fn roller(&mut self, c: V3, dir: V3, half: f32, r: f32) {
        let d = dir.unit();
        self.prop.tube(&[(c - d * half, r), (c + d * half, r)], 16, PAD);
    }

    // ---- cables, bands, straps
    pub fn cable(&mut self, from: V3, to: V3) {
        self.prop.tube(&[(from, 0.005), (to, 0.005)], 6, STEEL);
    }
    /// Cable to a pulley on an upright column at `to`.
    pub fn pulley(&mut self, from: V3, to: V3) {
        self.cable(from, to);
        let side = (to - from).cross(V3::Z).unit();
        self.prop.tube(&[(to - side * 0.014, 0.045), (to + side * 0.014, 0.045)], 18, IRON);
        let out = v3(to.x - from.x, to.y - from.y, 0.0);
        let out = if out.len() < 0.30 { -V3::Y } else { out.unit() };
        let c = to + out * 0.07;
        self.prop.rod(to, c, 0.018, STEEL);
        // a steel post with the weight stack behind it
        self.prop.rod(v3(c.x, c.y, 0.0), v3(c.x, c.y, 2.3), 0.03, STEEL);
        let b = c + out * 0.17;
        self.gear.push(("tower", Xf::new(M3(V3::Z.cross(out) * -1.0, out, V3::Z), v3(b.x, b.y, 0.0))));
    }
    /// Stretchy band; thinner the longer it gets.
    pub fn band(&mut self, pts: &[V3]) {
        let len: f32 = pts.windows(2).map(|p| (p[1] - p[0]).len()).sum();
        let r = (0.013 - 0.003 * len).clamp(0.006, 0.013);
        let p: Vec<(V3, f32)> = pts.iter().map(|&p| (p, r)).collect();
        self.prop.tube(&p, 8, BAND);
    }
    /// Mini band around both legs at fraction `k` from knee to ankle (negative = above the knee).
    pub fn loop_band(&mut self, k: f32) {
        self.solve();
        let at = |s: &Self, x: usize| if k >= 0.0 { s.knee(x).lerp(s.foot(x), k) } else { s.knee(x).lerp(s.hip(x), -k) };
        let (a, b) = (at(self, L), at(self, R));
        let ax = (self.knee(L) - self.hip(L)).unit();
        let o = (a - b).unit();
        let f = o.cross(ax).unit();
        let r = if k >= 0.0 { 0.06 } else { 0.085 };
        let mut pts = Vec::new();
        for i in 0..=8 {
            let t = (i as f32 / 8.0 * 180.0 - 90.0).to_radians();
            pts.push(a + o * (t.cos() * r) + f * (t.sin() * r));
        }
        for i in 0..=8 {
            let t = (i as f32 / 8.0 * 180.0 + 90.0).to_radians();
            pts.push(b + o * (t.cos() * r) + f * (t.sin() * r));
        }
        pts.push(pts[0]);
        let p: Vec<(V3, f32)> = pts.into_iter().map(|p| (p, 0.011)).collect();
        self.prop.tube(&p, 8, BAND);
    }
    pub fn strap(&mut self, from: V3, to: V3) {
        self.prop.tube(&[(from, 0.010), (to, 0.010)], 6, ROPE);
    }
    /// Overhead bar with two uprights.
    pub fn high_bar(&mut self, c: V3, half: f32) {
        // the hands hold a straight bar; the rack stands behind it
        self.prop.rod(c - V3::X * half, c + V3::X * half, 0.0155, STEEL);
        self.gear.push(("pull_rack", Xf::new(M3(V3::X * (half * 2.06), V3::Y, V3::Z * (c.z + 0.03)), c + v3(0.0, 0.03, 0.03))));
    }
    /// Two parallel bars along y at height `z`, `half` apart from the midline.
    pub fn parallel_bars(&mut self, y: f32, z: f32, half: f32) {
        self.gear.push(("dips", Xf::new(M3(V3::X * half, V3::Y, V3::Z * z), v3(0.0, y, 0.0))));
        for s in [-1.0, 1.0] {
            let x = s * half;
            self.prop.rod(v3(x, y - 0.32, z), v3(x, y + 0.32, z), 0.0175, STEEL);
        }
    }
    pub fn mat(&mut self, y0: f32, y1: f32) {
        self.prop.cuboid(Xf::new(M3::ID, v3(0.0, (y0 + y1) * 0.5, -0.008)), v3(0.34, (y1 - y0) * 0.5, 0.008), 0.004, MAT);
    }
    pub fn wall(&mut self, y: f32) {
        self.prop.cuboid(Xf::new(M3::ID, v3(0.0, y + 0.03, 1.05)), v3(0.62, 0.03, 1.05), 0.006, FRAME);
    }
}

/// Orientation for an item whose handle is along its X and whose weight hangs along its -Z.
fn hang(axis: V3, down: V3) -> M3 {
    let x = axis.unit();
    let z = (-down).off(x).unit();
    M3(x, z.cross(x), z)
}
