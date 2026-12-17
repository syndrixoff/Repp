//! Cardio machines made from real models: the body sits or stands where the model is made for it, and the moving
//! pieces (cranks, arms, steps, seats) are cut out of the models. Metres, floor at 0, the user facing -y.
use super::{base::*, gear::*, rig::*, settle::Solid};
use min_engine::render_3d::{v3, Xf, M3, V3};
use std::f32::consts::PI;

fn yz(y: f32, z: f32) -> V3 {
    v3(0.0, y, z)
}
fn ang(v: V3) -> f32 {
    v.z.atan2(v.y).to_degrees()
}

impl Rig<'_> {
    pub fn part(&mut self, name: &'static str, m: M3, at: V3) {
        self.gear.push((name, Xf::new(m, at)));
    }
    /// Notes that the hand is closed around a bar that is part of a model.
    pub fn on_bar(&mut self, x: usize, r: f32) {
        self.solve();
        let (c, a, _) = self.handle(x, r);
        self.bars.push((c - a * 0.065, c + a * 0.065, r));
        self.grips.push((c, a));
    }
    /// Feet on the pedals of a bike: `c` the axle, `k` the size of the bike, `p` the angle.
    fn pedal(&mut self, c: V3, k: f32, p: f32, flat: f32, pole: V3) {
        let rad = 0.155 * k;
        for x in LR {
            let q = p + if x == L { 0.0 } else { PI };
            let a = v3(sg(x) * 0.105, c.y - q.sin() * rad, c.z + q.cos() * rad);
            let m = M3::rot(V3::X, flat + 9.0 * q.sin());
            self.plant_r(x, a + m * V3::Z * 0.028, m, pole);
            // the crank of the model points up and back, from its axle to the pedal
            let turn = M3::rot(V3::X, ang(a - c) - ang(yz(-0.085, 0.145)));
            let turn = M3(turn.0 * k, turn.1 * k, turn.2 * k);
            let m = if x == L { turn } else { turn * M3(V3::X, V3::Y, V3::Z) };
            self.part("crank", m, v3(a.x, c.y, c.z) - m * v3(0.095, 0.065, 0.485));
        }
    }
    fn scaled(&mut self, name: &'static str, k: f32, at: V3) {
        self.part(name, M3(V3::X * k, V3::Y * k, V3::Z * k), at);
    }
    /// Bikes. kind: 0 spin bike, 1 recumbent, 2 air bike; `up` standing on the pedals.
    pub fn bike(&mut self, kind: u8, up: bool, p: f32) {
        match kind {
            1 => {
                let k = 0.84 * self.s();
                self.scaled("recumbent", k, V3::ZERO);
                self.body(-20.0, 0.0, 0.0, 0.0, 10.0);
                self.hips_at(yz(0.325 * k, 0.65 * k + 0.092));
                self.pedal(yz(-0.46, 0.35) * k, k, p, -58.0, v3(0.0, -0.3, 1.0));
                for x in LR {
                    self.hold(x, v3(sg(x) * 0.215, 0.10, 0.672) * k, v3(0.0, -1.0, 0.05), 0.0145, v3(sg(x) * 0.5, 1.0, 0.0), 0.0, 0.0);
                    self.on_bar(x, 0.0145);
                }
            }
            2 => {
                let k = 0.86 * self.s();
                self.scaled("air_bike", k, V3::ZERO);
                self.body(12.0, 4.0, 0.0, 0.0, -6.0);
                self.hips_at(yz(0.665 * k, 0.985 * k + 0.088));
                self.pedal(yz(0.02, 0.37) * k, k, p, 12.0, FW + V3::Z * 0.3);
                let piv = yz(-0.20, 0.55) * k;
                for (x, name, g, ax) in [(L, "", v3(0.395, 0.42, 0.472), yz(-0.96, 0.27)), (R, "", v3(-0.42, 0.46, 0.545), yz(-1.0, 0.03))] {
                    let _ = name;
                    let name = if (sg(x) > 0.0) == (g.x > 0.0) { if g.x > 0.0 { "air_bike_arm_b" } else { "air_bike_arm_a" } } else if g.x > 0.0 { "air_bike_arm_a" } else { "air_bike_arm_b" };
                    let g = if name == "air_bike_arm_b" { v3(0.395, 0.42, 0.472) } else { v3(-0.42, 0.46, 0.545) };
                    let ax = if name == "air_bike_arm_b" { yz(-0.96, 0.27) } else { ax };
                    let m = M3::rot(V3::X, 7.0 * (p + if x == L { 0.0 } else { PI }).sin());
                    self.part(name, M3(m.0 * k, m.1 * k, m.2 * k), piv);
                    self.hold(x, piv + m * g * k, m * ax, 0.0175, v3(sg(x) * 0.5, 0.6, -1.0), 0.0, 4.0);
                    self.on_bar(x, 0.0175);
                }
            }
            _ => {
                let k = 0.90 * self.s();
                self.scaled("spin_bike", k, V3::ZERO);
                let lean = if up { 30.0 } else { 40.0 };
                self.body(lean, 8.0, 0.0, 0.0, -lean * 0.45);
                self.hips_at(if up { yz(0.20, 1.07) * k } else { yz(0.47 * k, 0.925 * k + 0.088) });
                self.pedal(yz(0.04, 0.30) * k, k, p, 12.0, FW + V3::Z * 0.3);
                for x in LR {
                    self.hold(x, v3(sg(x) * 0.165, -0.13, 1.095) * k, v3(sg(x) * 0.35, -1.0, 0.0), 0.0145, v3(sg(x) * 0.6, 0.5, -1.0), 0.0, 6.0);
                    self.on_bar(x, 0.0145);
                }
            }
        }
    }
    /// Rowing machine: legs, then back, then arms; return in reverse.
    pub fn rower(&mut self, t: f32) {
        let q = if t < 0.42 { t / 0.42 } else { 1.0 - (t - 0.42) / 0.58 };
        let leg = ease(q / 0.62);
        let back = ease((q - 0.40) / 0.40);
        let arm = ease((q - 0.62) / 0.38);
        let pit = mix(28.0, -18.0, back);
        self.part("rower", M3::ID, V3::ZERO);
        self.body(pit, 8.0, 0.0, 0.0, -pit * 0.5);
        let (z, foot) = (0.369 + 0.090, yz(-0.21, 0.44));
        let d = mix(self.leg_at(112.0), self.leg_at(12.0), leg);
        let y = foot.y + (d * d - (z - foot.z).powi(2)).max(0.0).sqrt();
        self.hips_at(yz(y, z));
        for x in LR {
            self.leg_ik(x, foot + V3::X * (sg(x) * 0.10), V3::Z, Some(M3::rot(V3::X, -42.0)));
        }
        self.part("rower_seat", M3::ID, yz(y - 0.02, 0.318));
        self.solid.push(Solid::Slab(M3::ID, yz(y - 0.02, 0.345), v3(0.2, 0.055, 0.024), true));
        for x in LR {
            let far = self.at_chest(x, 0.17, self.arm_len() * 0.95, -0.12);
            let near = self.at_chest(x, 0.19, self.front + 0.06, -0.24);
            self.hold(x, far.lerp(near, arm), V3::X * -sg(x), 0.015, self.dir(x, 0.7, -0.8, -0.4), 0.0, 10.0 - 18.0 * arm);
        }
        let h = self.both("short_bar", 0.015, yz(-1.0, 0.0));
        self.prop.tube(&[(h, 0.005), (yz(-0.86, 0.52), 0.005)], 6, STEEL);
    }
    /// Elliptical trainer; steps and arms move in opposite phase.
    pub fn elliptical(&mut self, p: f32) {
        self.part("elliptical", M3::ID, V3::ZERO);
        self.body(6.0, 0.0, 0.0, 4.0 * p.sin(), -4.0);
        self.hips_at(yz(-0.22, self.hip_z + 0.24));
        for x in LR {
            let q = p + if x == L { 0.0 } else { PI };
            let step = yz(-q.sin() * 0.15, q.cos() * 0.05 + 0.01);
            let a = sg(x) > 0.0;
            self.part(if a { "elliptical_step_b" } else { "elliptical_step_a" }, M3::ID, step);
            let m = M3::rot(V3::X, 6.0 + 8.0 * q.cos());
            self.plant_r(x, v3(sg(x) * 0.16, -0.43, 0.285) + step, m, FW);
            let piv = yz(-0.67, 0.98);
            let turn = M3::rot(V3::X, -11.0 * q.sin());
            self.part(if a { "elliptical_arm_b" } else { "elliptical_arm_a" }, turn, piv);
            self.hold(x, piv + turn * v3(sg(x) * 0.44, 0.012, 0.40), turn * yz(-0.27, 0.96), 0.0175, v3(sg(x) * 0.6, 0.7, -1.0), 0.0, 6.0);
            self.on_bar(x, 0.0175);
        }
    }
    /// The ski machine in front of a standing figure, cables to both hands.
    pub fn ski_machine(&mut self) {
        let y = self.hips().y - 0.95;
        self.part("ski", M3::ID, yz(y, 0.0));
        for x in LR {
            self.solve();
            let (c, a, _) = self.handle(x, 0.0145);
            self.grips.push((c, a));
            self.cable(c, v3(sg(x) * 0.34, y - 0.10, 2.07));
        }
    }
    /// Treadmill under a moving figure, its belt at 0.205.
    pub fn treadmill(&mut self) {
        self.part("treadmill", M3::ID, yz(-0.25, 0.0));
    }
    /// Climbing on the steps of a stair machine.
    pub fn stair_machine(&mut self, p: f32) {
        self.part("stairs", M3::ID, V3::ZERO);
        self.body(9.0, 0.0, 0.0, 0.0, -5.0);
        let (low, high) = (yz(0.33, 0.615), yz(0.12, 0.83));
        self.hips_at(yz(0.25, 0.615 + self.hip_z - 0.035 + 0.012 * (2.0 * p).cos()));
        for x in LR {
            let s = (p + if x == L { 0.0 } else { PI }).sin().max(0.0);
            let k = ease(s * 1.15);
            let (up, go) = (ease(k * 1.8), ease((k - 0.45) / 0.55));
            let q = v3(sg(x) * 0.11, mix(low.y, high.y, go) - 0.03, mix(low.z, high.z, up) + 0.05 * (k * PI).sin());
            self.plant_r(x, q, M3::rot(V3::X, 12.0 * (k * PI).sin()), v3(sg(x) * 0.1, -1.0, 0.25));
        }
        for x in LR {
            // the hand rails rise towards the front
            let y = self.chest().y - 0.22;
            let z = 1.15 + (0.62 - y) * 0.92;
            self.hold(x, v3(sg(x) * 0.445, y, z), yz(-0.735, 0.677), 0.0175, v3(sg(x) * 0.5, 1.0, -0.4), 0.0, 0.0);
            self.on_bar(x, 0.0175);
        }
    }
    /// Weight sled in front of the hands; returns where the two poles stand.
    pub fn sled(&mut self, pole: V3) {
        let k = pole.x.abs() / 0.30;
        self.part("sled", M3(V3::X * k, V3::Y, V3::Z * 1.12), v3(0.0, pole.y - 0.43, 0.0));
    }
    /// Belt squat machine: standing on its platform, a belt around the hips pulls down.
    pub fn belt_machine(&mut self, d: f32) {
        self.part("belt_squat", M3::ID, V3::ZERO);
        self.squat(d, 26.0, 0.20, 18.0, 0.02, 0.0);
        let f = self.foot(L).lerp(self.foot(R), 0.5);
        self.shift_by(v3(0.0, 0.36 - f.y, 0.212));
        self.solid.push(Solid::Slab(M3::ID, yz(0.39, 0.106), v3(0.36, 0.39, 0.106), true));
        for x in LR {
            self.hold(x, v3(sg(x) * 0.30, -0.43, 1.255), V3::X * -sg(x), 0.0175, v3(sg(x) * 0.6, 0.4, -1.0), 0.0, 0.0);
            self.on_bar(x, 0.0175);
        }
        let h = self.hips();
        self.part("dip_belt", self.pelvis * M3(V3::X * 0.36, V3::Y * 0.28, V3::Z * 0.36), h + self.pelvis * v3(0.0, (self.back - self.front) * 0.5 - 0.02, 0.06));
        self.strap(h + v3(0.0, -0.15, -0.02), yz(h.y - 0.17, 0.212));
    }
    /// Knee pad of the assisted pull-up and dip machine, with the machine around it. `hands`: where its handles must be.
    pub fn assist(&mut self, hands: V3, top: bool) {
        // handles of the model: dip bars at 1.165, pull-up grips at 2.17
        let (mx, my, mz) = if top { (0.355, -0.20, 2.17) } else { (0.27, -0.42, 1.165) };
        let (kx, kz) = (hands.x.abs() / mx, hands.z / mz);
        let at = yz(hands.y - my, 0.0);
        self.part("assist", M3(V3::X * kx, V3::Y, V3::Z * kz), at);
        for x in LR {
            self.leg_fk(x, 4.0, 1.0, 0.0, 88.0, 30.0);
        }
        self.solve();
        let (k, f) = (self.knee(L).lerp(self.knee(R), 0.5), self.foot(L).lerp(self.foot(R), 0.5));
        // the pad rides on the two sloping rails of the frame
        let z = k.lerp(f, 0.35).z - 0.065;
        let y = at.y - 0.07 + (z / kz - 0.15) * 0.20;
        self.part("assist_pad", M3(V3::X, V3::Y * 1.6, V3::Z), yz(y, z - 0.055));
        self.solid.push(Solid::Slab(M3::ID, yz(y, z - 0.055), v3(0.21, 0.085, 0.055), true));
    }
    /// Glute-ham bench: its dome ends at `y`, the ankles go between the rollers behind it.
    pub fn ghd(&mut self, y: f32) {
        self.part("glute_ham", M3::ID, yz(y, 0.0));
        self.solid.push(Solid::Rod(v3(-0.28, y - 0.25, 0.60), v3(0.28, y - 0.25, 0.60), 0.235));
    }
    /// Preacher bench under upper arms that slope down by `deg` from the shoulders, hips at height `z`.
    pub fn preacher(&mut self, deg: f32, z: f32) {
        self.solve();
        let k = (z - 0.092) / 0.535;
        let s = self.shoulder(L);
        // a point near the elbow, on the under side of the arm
        let e = s + yz(-deg.to_radians().sin(), -deg.to_radians().cos()) * (self.uarm * 0.85);
        let top = e.z - 0.05;
        let at = -(0.20 + (0.93 - (top / k).clamp(0.74, 0.96)) * 0.53);
        self.part("preacher_pad", M3(V3::X, V3::Y, V3::Z * k), yz(e.y - at, 0.0));
    }
}
