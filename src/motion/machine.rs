//! Real machines: the body sits where the seat is, and the moving arm turns on its axle so that its handles or roller
//! stay with the hands or legs. Numbers are measured on the models, in metres, floor at 0, the user facing -y.
use super::{base::*, rig::*, settle::Solid};
use min_engine::render_3d::{v3, Xf, M3, V3};

const BACKWARDS: M3 = M3(v3(-1.0, 0.0, 0.0), v3(0.0, -1.0, 0.0), V3::Z);
fn ang(v: V3) -> f32 {
    v.z.atan2(v.y).to_degrees()
}
fn yz(y: f32, z: f32) -> V3 {
    v3(0.0, y, z)
}

impl Rig<'_> {
    /// Frame of a machine; `turned` when the user sits the other way round.
    fn frame(&mut self, name: &'static str, turned: bool) {
        self.gear.push((name, Xf::new(if turned { BACKWARDS } else { M3::ID }, V3::ZERO)));
    }
    /// Moving arm on the axle `piv`, turned so that its point `rest` (from the axle) faces `to`. Returns that point.
    pub(super) fn arm_to(&mut self, name: &'static str, turned: bool, piv: V3, rest: V3, to: V3) -> f32 {
        let b = if turned { BACKWARDS } else { M3::ID };
        let deg = ang(to - piv) - ang(b * rest);
        self.gear.push((name, Xf::new(M3::rot(V3::X, deg) * b, piv)));
        deg
    }
    /// Cushion under the hips and behind the back, for the skin to rest on.
    pub(super) fn cushions(&mut self, seat: V3, half: V3, back: Option<(V3, f32)>) {
        self.solid.push(Solid::Slab(M3::ID, seat - V3::Z * half.z, half, true));
        if let Some((p, lean)) = back {
            let m = M3::rot(V3::X, -lean);
            self.solid.push(Solid::Slab(m, p + m * v3(0.0, 0.03, 0.34), v3(0.16, 0.03, 0.34), false));
        }
    }
    /// Sits with the back against the point `back` of a rest that leans by `lean`, hips over a seat of height `seat`.
    pub(super) fn sit_back(&mut self, back: V3, lean: f32, seat: f32, feet: f32) {
        self.body(-lean, 0.0, 0.0, 0.0, lean * 0.5);
        let h = back + self.pelvis * v3(0.0, -self.back - 0.004, 0.0);
        self.hips_at(v3(0.0, h.y, seat + 0.092));
        for x in LR {
            self.plant(x, self.hip_w + 0.08, -h.y + self.thigh + feet, 0.0, 10.0, 0.0);
        }
        self.cushions(yz(h.y - 0.12, seat), v3(0.19, 0.20, 0.04), Some((back, lean)));
    }
    /// Roller on an arm of length `r` around `piv` that rolls along a limb starting at `from` in direction `d`;
    /// `n` is the side it touches and `off` the distance of its middle from the bone.
    pub(super) fn roll(&self, piv: V3, r: f32, from: V3, d: V3, n: V3, off: f32) -> V3 {
        let flat = |v: V3| yz(v.y, v.z);
        let (d, n) = (flat(d).unit(), flat(n).unit());
        let q = flat(from) + n * off - piv;
        let b = q.dot(d);
        let s = -b + (b * b - q.dot(q) + r * r).max(0.0).sqrt();
        piv + q + d * s
    }

    /// Seated dip machine.
    pub fn dip_machine(&mut self, a: f32) {
        self.frame("dip_seat", false);
        self.sit_back(yz(-0.165, 0.74), 12.0, 0.63, -0.15);
        let (piv, rest) = (yz(0.27, 1.21), yz(-0.664, -0.273));
        let deg = mix(-6.0, 21.0, a);
        let m = M3::rot(V3::X, deg);
        self.gear.push(("dip_seat_arm", Xf::new(m, piv)));
        for x in LR {
            let h = piv + m * (rest + V3::X * (sg(x) * 0.29));
            self.hold(x, h, m * v3(0.0, -0.68, -0.73), 0.0145, v3(sg(x) * 0.35, 1.0, 0.2), 4.0 * (1.0 - a), 0.0);
        }
    }
    /// Plate loaded incline press.
    pub fn incline_machine(&mut self, a: f32) {
        self.frame("incline_press", false);
        self.sit_back(yz(-0.215, 0.655), 25.5, 0.585, 0.06);
        let (piv, rest) = (yz(0.289, 1.755), yz(-0.70, -0.585));
        let m = M3::rot(V3::X, mix(0.0, -20.0, a));
        self.gear.push(("incline_press_arm", Xf::new(m, piv)));
        for x in LR {
            let h = piv + m * (rest + V3::X * (sg(x) * 0.43));
            let ax = m * v3(-sg(x) * 0.95, 0.0, 0.30);
            self.hold(x, h, ax, 0.0145, self.dir(x, 1.0, 0.25, -0.75), 0.0, 10.0 * a);
        }
    }
    /// Row on a machine whose arms hang from above; the chest rests on the pad.
    pub fn row_machine(&mut self, pull: [f32; 2]) {
        self.frame("high_row", true);
        let seat = 0.575;
        self.body(3.0, 0.0, 0.0, 0.0, 0.0);
        self.hips_at(v3(0.0, 0.295 + self.front + 0.035, seat + 0.092));
        let h = self.hips();
        for x in LR {
            self.plant(x, 0.27, -h.y + self.thigh + 0.02, 0.0, 14.0, 0.0);
        }
        self.cushions(yz(h.y, seat), v3(0.17, 0.2, 0.04), None);
        let (piv, rest) = (yz(-0.225, 1.89), yz(-0.575, -0.89));
        let both = (pull[0] + pull[1]) * 0.5;
        // the two arms are one model; they move together here
        let m = M3::rot(V3::X, mix(-25.0, 4.0, both));
        self.gear.push(("high_row_arm", Xf::new(m * BACKWARDS, piv)));
        for x in LR {
            let h = piv + m * (BACKWARDS * rest + V3::X * (sg(x) * 0.385));
            self.hold(x, h, m * v3(0.0, 0.18, 0.98), 0.0145, v3(sg(x) * 0.45, 1.0, -0.5), 0.0, 16.0 - 26.0 * both);
        }
    }
    /// Leg extension; `k` is the bend of the knees.
    pub fn leg_extension(&mut self, o: &O, k: [f32; 2]) {
        self.frame("leg_ext", false);
        self.sit_back(yz(0.18, 0.70), 16.0, 0.64, 0.0);
        for x in LR {
            self.leg_fk(x, 88.0 - 16.0, 3.0, 2.0, k[x], -6.0);
        }
        let x = o.sides()[0];
        let (kn, f) = (self.knee(x), self.foot(x));
        let d = (f - kn).unit();
        let n = d.cross(V3::X).unit();
        let n = if n.dot(v3(0.0, -1.0, 0.35)) > 0.0 { n } else { -n };
        let (piv, rest) = (yz(-0.09, 0.805), yz(-0.135, -0.559));
        let c = self.roll(piv, 0.575, kn, d, n, 0.128);
        self.arm_to("leg_ext_arm", false, piv, rest, c);
        self.solid.push(Solid::Rod(c - V3::X * 0.25, c + V3::X * 0.25, 0.072));
    }
    /// Lying leg curl on a bent bench.
    pub fn leg_curl(&mut self, o: &O, k: [f32; 2]) {
        self.frame("leg_curl", false);
        self.body(102.0, -2.0, 0.0, 0.0, -18.0);
        self.hips_at(yz(0.10, 0.715 + self.front));
        for x in LR {
            self.leg_fk(x, 27.0, 4.0, 2.0, k[x], 10.0);
        }
        self.solid.push(Solid::Slab(M3::rot(V3::X, 14.0), yz(-0.38, 0.585), v3(0.19, 0.46, 0.035), true));
        self.solid.push(Solid::Slab(M3::rot(V3::X, -15.5), yz(0.36, 0.605), v3(0.19, 0.29, 0.035), true));
        let x = o.sides()[0];
        let (kn, f) = (self.knee(x), self.foot(x));
        let d = (f - kn).unit();
        let n = d.cross(V3::X).unit();
        let n = if n.dot(self.pelvis * V3::Y) > 0.0 || k[x] > 80.0 && n.y < 0.0 { n } else { -n };
        let (piv, rest) = (yz(0.585, 0.626), yz(0.151, -0.380));
        let c = self.roll(piv, 0.409, kn, d, n, 0.112);
        self.arm_to("leg_curl_arm", false, piv, rest, c);
        self.solid.push(Solid::Rod(c - V3::X * 0.2, c + V3::X * 0.2, 0.066));
        for x in LR {
            self.hold(x, v3(sg(x) * 0.19, -0.66, 0.36), v3(0.0, -0.95, 0.3), 0.0145, v3(sg(x), 0.3, -0.2), 0.0, 4.0);
        }
    }
    /// Seated leg press: the seat slides, the plate stays.
    pub fn seat_press(&mut self, o: &O, a: f32) {
        self.frame("seat_press", false);
        let lean = 15.0;
        self.body(-lean, 0.0, 0.0, 0.0, lean * 0.5);
        let up = 15.0f32.to_radians();
        // middle of the plate and the way out of it
        let (p, n) = (yz(-0.795, 0.78), yz(up.cos(), up.sin()));
        let reach = mix(self.leg_at(100.0), self.leg_at(12.0), a);
        let hz = 0.565 + 0.092;
        let ankle = p + n * (self.ankle + 0.004) - yz(-n.z, n.y) * 0.04;
        let hy = ankle.y + (reach * reach - (ankle.z - hz).powi(2)).max(0.04).sqrt();
        self.hips_at(yz(hy, hz));
        for x in LR {
            if o.side != 0 && !o.sides().contains(&x) {
                self.leg_fk(x, 80.0, 4.0, 0.0, 96.0, 0.0);
                continue;
            }
            self.leg_ik(x, ankle + V3::X * (sg(x) * 0.12), v3(sg(x) * 0.15, 0.1, 1.0), Some(M3::rot(V3::X, -90.0 - 15.0)));
        }
        let back = yz(hy, hz) - self.pelvis * v3(0.0, -self.back - 0.004, 0.0);
        let slide = back.y - 0.645;
        self.gear.push(("seat_press_arm", Xf::new(M3::ID, yz(slide, 0.0))));
        self.cushions(yz(hy - 0.1, 0.565), v3(0.19, 0.2, 0.04), Some((back, lean)));
        for x in LR {
            let h = v3(sg(x) * 0.27, hy - 0.10, 0.63);
            self.hold(x, h, v3(0.0, -1.0, 0.1), 0.0145, v3(sg(x), 0.6, 0.0), 0.0, 0.0);
        }
    }
    /// Seated back extension; the trunk leans from `pitch` against the roller.
    pub fn back_machine(&mut self, pitch: f32, flex: f32) {
        self.frame("back_seat", false);
        let seat = 0.53;
        self.body(pitch, flex, 0.0, 0.0, -4.0);
        self.hips_at(yz(0.355 - self.back, seat + 0.092));
        let h = self.hips();
        for x in LR {
            self.plant(x, 0.15, -h.y + self.thigh + 0.10, 0.0, 6.0, 0.0);
        }
        self.cushions(yz(h.y - 0.12, seat), v3(0.18, 0.22, 0.04), None);
        self.arms_crossed();
        let d = (self.chest() - h).unit();
        let n = self.trunk * V3::Y;
        let piv = yz(0.476, 0.836);
        let c = self.roll(piv, 0.32, h, d, n, self.back + 0.105);
        self.arm_to("back_seat_arm", false, piv, yz(0.019, 0.319), c);
        self.solid.push(Solid::Rod(c - V3::X * 0.3, c + V3::X * 0.3, 0.105));
    }
    /// Reverse hyperextension: the trunk lies on the pad, the legs swing the pendulum.
    pub fn reverse_hyper(&mut self, a: f32) {
        self.frame("reverse_hyper", true);
        self.body(90.0, 0.0, 0.0, 0.0, -14.0);
        self.hips_at(yz(0.50, 1.225 + self.front));
        for x in LR {
            self.leg_fk(x, mix(78.0, -4.0, a), 3.0, 2.0, mix(16.0, 3.0, a), 20.0);
        }
        self.solid.push(Solid::Slab(M3::ID, yz(0.12, 1.19), v3(0.46, 0.355, 0.035), true));
        for x in LR {
            self.hold(x, v3(sg(x) * 0.35, -0.55, 1.18), v3(0.0, -0.62, 0.78), 0.0155, v3(sg(x) * 0.8, 0.2, -0.6), 0.0, 6.0);
        }
        let f = self.foot(L).lerp(self.foot(R), 0.5);
        let piv = yz(0.40, 0.99);
        let k = 0.80;
        let rest = BACKWARDS * yz(-0.20, -0.665);
        let aim = yz(f.y, f.z) + self.pelvis * V3::Y * 0.05;
        let deg = (ang(aim - piv) - ang(rest)).clamp(-30.0, 62.0);
        let m = M3::rot(V3::X, deg);
        self.gear.push(("reverse_hyper_arm", Xf::new(M3(m * BACKWARDS.0 * 0.8, m * BACKWARDS.1 * k, m * BACKWARDS.2 * k), piv)));
        let c = piv + m * (rest * k);
        for x in LR {
            let q = self.foot(x);
            self.strap(v3(c.x + sg(x) * 0.09, c.y, c.z), q + self.pelvis * V3::Y * 0.045);
        }
    }
    /// Standing shrug under shoulder pads.
    pub fn shrug_machine(&mut self, a: f32) {
        self.frame("shrug", false);
        let z = 0.14;
        self.body(0.0, 0.0, 0.0, 0.0, 0.0);
        self.hips_at(yz(-0.40, self.hip_z - 0.01 + z));
        let s = self.chest();
        self.shift_by(v3(0.0, -0.40 - s.y, 0.0));
        let y = self.hips().y;
        for x in LR {
            self.plant(x, 0.14, -y + 0.10, z, 8.0, 0.0);
        }
        let l = self.arm_len() * 0.975;
        for x in LR {
            let q = self.shoulder(x);
            let w = q.x.abs() + 0.07;
            let dz = (l * l - 0.0049f32).sqrt();
            self.hold(x, v3(sg(x) * w, q.y, q.z - dz + a * 0.060 * self.s()), FW, 0.0145, v3(sg(x) * 0.4, 1.0, 0.0), 22.0 * a, 0.0);
            self.held[x] = false;
        }
        let top = self.shoulder(L).lerp(self.shoulder(R), 0.5) + V3::Z * 0.062;
        let piv = yz(0.375, 1.49);
        self.arm_to("shrug_arm", false, piv, yz(-0.785, 0.115), yz(-0.41, top.z));
        self.solid.push(Solid::Slab(M3::ID, yz(y, z * 0.5), v3(0.4, 0.35, z * 0.5), true));
    }
    /// Arm of the fly machine on its axle `piv`, stretched a little so that its handle is in the hand.
    fn fly_arm(&mut self, x: usize, piv: V3) {
        let h = self.stub(x, 0.0145);
        let left = sg(x) < 0.0;
        // handle of the model, seen from the axle
        let rest = v3(if left { -0.385 } else { 0.39 }, -0.20, -0.41);
        let to = v3(h.x - piv.x, h.y - piv.y, 0.0);
        let flat = v3(rest.x, rest.y, 0.0);
        let k = to.len() / flat.len();
        let m = M3::rot(V3::Z, (to.y.atan2(to.x) - flat.y.atan2(flat.x)).to_degrees());
        // longer only along its own direction, so that the handle keeps its thickness
        let d = flat.unit();
        let long = |v: V3| m * (v + d * (v.dot(d) * (k - 1.0)));
        let up = ((piv.z - h.z) / -rest.z).clamp(0.8, 1.5);
        self.gear.push((if left { "fly_arm_a" } else { "fly_arm_b" }, Xf::new(M3(long(V3::X), long(V3::Y), V3::Z * up), piv)));
    }
    /// Chest fly, sitting with the back on the rest.
    pub fn fly_machine(&mut self, a: f32) {
        self.frame("pec_deck", false);
        self.sit_back(yz(-0.085, 0.70), 13.0, 0.615, 0.0);
        for x in LR {
            let f = self.trunk;
            self.arm(f, x, 82.0, mix(-2.0, 72.0, a), 38.0, v3(-0.6, -1.0, 0.0), Hand::Sup(0.0));
            self.close(x, 0.0145);
            let s = self.shoulder(x);
            self.fly_arm(x, v3(s.x * 1.2, 0.10, 1.60));
        }
    }
    /// Rear shoulder fly: the same machine, chest against the rest.
    pub fn rear_machine(&mut self, a: f32) {
        self.frame("pec_deck", true);
        self.body(12.0, 0.0, 0.0, 0.0, -4.0);
        self.hips_at(v3(0.0, 0.085 + self.front + 0.05, 0.615 + 0.092));
        let h = self.hips();
        for x in LR {
            self.plant(x, 0.30, -h.y + self.thigh * 0.85, 0.0, 22.0, 0.0);
        }
        self.cushions(yz(h.y, 0.615), v3(0.18, 0.2, 0.04), None);
        for x in LR {
            let f = self.trunk;
            self.arm(f, x, 84.0, mix(84.0, -4.0, a), 16.0, v3(-0.8, -1.0, 0.0), Hand::Sup(0.0));
            self.close(x, 0.0145);
            let s = self.shoulder(x);
            self.fly_arm(x, v3(s.x * 1.2, -0.10, 1.60));
        }
    }
    /// Hack squat: the sled slides on the rails, the feet stay on the plate. `a` is the depth.
    pub fn hack_machine(&mut self, a: f32) {
        self.frame("hack", false);
        let rail = yz(0.788, 0.616);
        self.body(-55.0, 0.0, 0.0, 0.0, 8.0);
        self.hips_at(V3::ZERO);
        // shoulders under the pads while the sled is at its lowest place in the model
        let low = yz(0.315, 0.935) - self.chest();
        let (edge, n) = (yz(-0.40, 0.36), yz(0.75, 0.66));
        let gap = (low - edge).dot(n) - self.ankle - 0.01;
        let top = ((self.leg_at(9.0) - gap) / rail.dot(n)).clamp(0.1, 0.7);
        let s = mix(top, (self.leg_at(112.0) - gap) / rail.dot(n), a).max(0.0);
        self.hips_at(low + rail * s);
        let q = low + rail * top;
        let foot = q - n * ((q - edge).dot(n) - self.ankle - 0.006);
        for x in LR {
            self.leg_ik(x, foot + V3::X * (sg(x) * 0.15), v3(sg(x) * 0.35, 0.0, 1.0), Some(M3::rot(V3::Z, sg(x) * 8.0) * M3::rot(V3::X, -48.6)));
        }
        self.gear.push(("hack_arm", Xf::new(M3::ID, rail * s)));
        let m = M3::rot(V3::X, -55.0);
        let b = self.chest() + m * v3(0.0, self.back + 0.035, -0.25);
        self.solid.push(Solid::Slab(m, b, v3(0.26, 0.03, 0.36), false));
        for x in LR {
            self.hold(x, yz(0.245, 0.885) + rail * s + V3::X * (sg(x) * 0.45), v3(0.0, -0.25, 0.97), 0.0155, v3(sg(x) * 0.8, 0.6, -0.4), 0.0, 0.0);
        }
    }
    /// Hip thrust under a padded roller; the back rest turns with the trunk.
    pub fn thrust_machine(&mut self, a: f32) {
        self.frame("hip_thrust", false);
        let el = mix(40.0, -1.0, a);
        self.body(el - 90.0, 0.0, 0.0, 0.0, mix(16.0, 24.0, a));
        self.hips_at(V3::ZERO);
        let c = self.chest();
        self.hips_at(yz(0.43, 0.90) - c);
        for x in LR {
            let y = -0.60;
            self.plant_r(x, v3(sg(x) * 0.16, y, 0.215 + (-0.25 - y) * 0.2), M3::rot(V3::Z, sg(x) * 8.0) * M3::rot(V3::X, -11.0), v3(sg(x) * 0.12, -0.2, 1.0));
        }
        let t = self.trunk;
        let rest = self.chest() + t * v3(0.0, self.back + 0.012, 0.0);
        self.gear.push(("hip_thrust_pad", Xf::new(M3::rot(V3::X, el - 46.0), yz(rest.y, rest.z))));
        let h = self.hips();
        let piv = yz(0.51, 0.82);
        let q = self.roll(piv, 0.632, yz(h.y, h.z) + t * v3(0.0, 0.0, 0.02), -(t * V3::Z), -(t * V3::Y), self.front + 0.075);
        self.arm_to("hip_thrust_arm", false, piv, yz(-0.566, -0.275), q);
        self.solid.push(Solid::Rod(q - V3::X * 0.24, q + V3::X * 0.24, 0.072));
        for x in LR {
            self.hold(x, q + V3::X * (sg(x) * 0.30), V3::X * -sg(x), 0.0175, v3(sg(x), 0.6, 0.2), 0.0, 0.0);
        }
    }
    /// Standing calf raise under shoulder pads, the balls of the feet on a step.
    pub fn calf_machine(&mut self, rise: f32) {
        self.frame("shrug", false);
        let (deck, step) = (0.14, 0.09);
        let heel = mix(-18.0, 38.0, rise);
        let lift = heel.to_radians().sin() * 0.135;
        self.body(0.0, 0.0, 0.0, 0.0, 0.0);
        self.hips_at(yz(-0.40, self.hip_z + deck + step + lift - 0.014));
        let c = self.chest();
        self.shift_by(v3(0.0, -0.40 - c.y, 0.0));
        let y = -self.hips().y + self.ball_fwd() - self.rest_hip_fwd();
        for x in LR {
            self.plant(x, 0.10, y, deck + step, 4.0, heel);
        }
        self.step_box(v3(0.0, -y - 0.04, deck + step * 0.5), v3(0.26, 0.10, step * 0.5));
        let top = self.shoulder(L).lerp(self.shoulder(R), 0.5) + V3::Z * 0.062;
        self.arm_to("shrug_arm", false, yz(0.375, 1.49), yz(-0.785, 0.115), yz(-0.41, top.z));
        for x in LR {
            let s = self.shoulder(x);
            self.hold(x, v3(sg(x) * 0.24, s.y - 0.20, s.z + 0.02), v3(0.0, -1.0, 0.0), 0.0145, v3(sg(x) * 0.5, 0.2, -1.0), 0.0, 0.0);
            self.stub(x, 0.0145);
        }
    }
    /// Calf press on the seated leg press: legs almost straight, the balls of the feet on the lower edge of the plate.
    pub fn calf_press(&mut self, a: f32) {
        self.frame("seat_press", false);
        let lean = 15.0;
        self.body(-lean, 0.0, 0.0, 0.0, lean * 0.5);
        let up = 15.0f32.to_radians();
        let (p, n) = (yz(-0.795, 0.78), yz(up.cos(), up.sin()));
        let down = yz(n.z, -n.y);
        let point = mix(-14.0, 34.0, a);
        let hz = 0.565 + 0.092;
        let ball = p + down * 0.14 + n * 0.004;
        let heel = ball + down * (0.125 * point.to_radians().cos()) + n * (self.ankle + 0.125 * point.to_radians().sin());
        let reach = self.leg_at(10.0);
        let hy = heel.y + (reach * reach - (heel.z - hz).powi(2)).max(0.04).sqrt();
        self.hips_at(yz(hy, hz));
        for x in LR {
            self.plant_r(x, ball + V3::X * (sg(x) * 0.10), M3::rot(V3::X, -105.0 + point), v3(sg(x) * 0.1, 0.1, 1.0));
        }
        let back = yz(hy, hz) - self.pelvis * v3(0.0, -self.back - 0.004, 0.0);
        self.gear.push(("seat_press_arm", Xf::new(M3::ID, yz(back.y - 0.645, 0.0))));
        self.cushions(yz(hy - 0.1, 0.565), v3(0.19, 0.2, 0.04), Some((back, lean)));
        for x in LR {
            self.hold(x, v3(sg(x) * 0.27, hy - 0.10, 0.63), v3(0.0, -1.0, 0.1), 0.0145, v3(sg(x), 0.6, 0.0), 0.0, 0.0);
        }
    }
}
