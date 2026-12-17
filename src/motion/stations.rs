//! The second set of real machines, most with a weight stack. Numbers are measured on the models, in metres,
//! floor at 0, the user facing -y.
use super::{base::*, rig::*, settle::Solid};
use min_engine::render_3d::{v3, Xf, M3, V3};

fn yz(y: f32, z: f32) -> V3 {
    v3(0.0, y, z)
}
fn rx(deg: f32) -> M3 {
    M3::rot(V3::X, deg)
}
fn size(m: M3, x: f32, y: f32, z: f32) -> M3 {
    M3(m.0 * x, m.1 * y, m.2 * z)
}

impl Rig<'_> {
    /// Hands on two handles of a moving arm: `at` the grip of the left hand measured from the axle.
    fn grip_pair(&mut self, piv: V3, m: M3, at: [V3; 2], ax: V3, pole: V3, up: f32) {
        for x in LR {
            let g = at.into_iter().find(|g| (g.x > 0.0) == (sg(x) > 0.0)).unwrap_or(at[0]);
            self.hold(x, piv + m * g, m * ax, 0.0155, v3(sg(x) * pole.x, pole.y, pole.z), up, 0.0);
            self.on_bar(x, 0.0155);
        }
    }
    /// Lat pulldown station around a seated figure; returns where its cable leaves the top pulley.
    pub fn lat_station(&mut self) -> V3 {
        self.solve();
        let h = self.hips();
        let k = (h.z - 0.09) / 0.44;
        let y = h.y - 0.42 + (0.03);
        self.part("lat_seat", M3(V3::X, V3::Y, V3::Z * k), yz(y, -0.065));
        self.part("lat_seat_arm", M3(V3::X, V3::Y, V3::Z * k), yz(y, 0.55 * k - 0.08));
        yz(y + 0.335, 1.99 * k)
    }
    /// Seated cable row: sits on the long seat, feet on the plates; returns where the cable comes out.
    pub fn row_station(&mut self, lean: f32) -> V3 {
        self.part("row_seat", M3::ID, V3::ZERO);
        self.body(lean, 0.0, 0.0, 0.0, -lean * 0.6);
        let z = 0.44 + 0.090;
        let ankle = yz(-0.115, 0.375);
        let d = self.leg_at(34.0);
        self.hips_at(yz(ankle.y + (d * d - (z - ankle.z).powi(2)).sqrt(), z));
        for x in LR {
            self.leg_ik(x, ankle + V3::X * (sg(x) * 0.19), v3(sg(x) * 0.15, 0.0, 1.0), Some(rx(-54.0)));
        }
        yz(-0.30, 0.66)
    }
    /// Seated leg curl; `k` is the bend of the knees.
    pub fn sit_curl_machine(&mut self, k: f32) {
        self.part("sit_curl", M3::ID, V3::ZERO);
        let lean = 22.0;
        self.body(-lean, 0.0, 0.0, 0.0, lean * 0.5);
        self.hips_at(yz(-0.04, 0.655 + 0.095));
        for x in LR {
            self.leg_fk(x, 92.0 - lean, 3.0, 2.0, k, 2.0);
        }
        let (kn, f) = (self.knee(L).lerp(self.knee(R), 0.5), self.foot(L).lerp(self.foot(R), 0.5));
        let d = (f - kn).unit();
        let n = d.cross(V3::X).unit();
        let n = if n.dot(yz(0.5, -1.0)) > 0.0 { n } else { -n };
        let piv = yz(-0.50, 0.80);
        let c = self.roll(piv, 0.480, yz(kn.y, kn.z), d, n, 0.122);
        self.arm_to("sit_curl_arm", false, piv, yz(-0.125, -0.463), c);
        self.solid.push(Solid::Rod(c - V3::X * 0.2, c + V3::X * 0.2, 0.078));
        for x in LR {
            self.hold(x, v3(sg(x) * 0.125, -0.47, 1.17), yz(-0.30, -0.95), 0.0155, v3(sg(x) * 0.6, 0.5, -0.6), 0.0, 0.0);
            self.on_bar(x, 0.0155);
        }
    }
    /// Chest press with arms that hang from the top of the frame.
    pub fn chest_press_machine(&mut self, a: f32) {
        self.part("chest_press", M3::ID, V3::ZERO);
        self.sit_back(yz(-0.245, 0.70), 12.0, 0.555, 0.02);
        let m = rx(mix(1.0, -27.0, a));
        let piv = yz(-0.24, 1.90);
        self.part("chest_press_arm", m, piv);
        self.grip_pair(piv, m, [v3(0.378, -0.228, -0.91), v3(-0.378, -0.228, -0.91)], yz(-0.24, -0.97), v3(1.0, 0.35, -0.55), 0.0);
    }
    /// Shoulder press: the arms turn on an axle at the tower behind the back.
    pub fn shoulder_press_machine(&mut self, a: f32) {
        self.part("shoulder_press", M3::ID, V3::ZERO);
        self.sit_back(yz(-0.235, 0.70), 10.0, 0.545, 0.0);
        let s = self.chest();
        let piv = yz(0.63, 1.30);
        let k = 1.09;
        let g = yz(-0.30, -0.90) * k;
        let r = g.len();
        // height of the hands from beside the shoulders to long arms
        let hi = s.z + self.arm_len() * 0.93;
        let z = mix(s.z + 0.03, hi.min(piv.z + r * 0.80), a);
        let e = ((z - piv.z) / r).clamp(-0.9, 0.9).asin();
        let to = yz(-e.cos(), e.sin());
        let deg = to.z.atan2(to.y).to_degrees() - g.z.atan2(g.y).to_degrees();
        let m = rx(deg);
        self.part("shoulder_press_arm", size(m, 1.0, k, k), piv);
        self.grip_pair(piv, m, [v3(0.357, g.y, g.z), v3(-0.357, g.y, g.z)], yz(-0.32, -0.95), v3(1.0, 0.1, -1.0), 4.0 * a);
    }
    /// Side raise with rollers on the outside of the arms.
    pub fn side_raise_machine(&mut self, a: f32) {
        self.part("side_raise", M3::ID, V3::ZERO);
        self.sit_back(yz(-0.145, 0.70), 11.0, 0.545, 0.0);
        let k = 0.74;
        for x in LR {
            let s = self.shoulder(x);
            let el = mix(10.0, 84.0, a);
            self.arm(M3::ID, x, el, 4.0, 84.0, v3(0.0, -1.0, 0.0), Hand::Sup(0.0));
            let d = (self.elbow(x) - s).unit();
            let up = M3::rot(V3::Y, -sg(x) * 90.0) * d;
            // the roller lies on the outer side of the arm just above the elbow
            let c = s + d * (self.uarm * 0.86) + up * 0.118;
            let piv = v3(sg(x) * 0.23, 0.0, s.z + 0.02);
            let rest = v3(sg(x) * 0.20, 0.0, -0.45);
            let to = v3(c.x - piv.x, 0.0, c.z - piv.z);
            let turn = (rest.x.atan2(rest.z) - to.x.atan2(to.z)).to_degrees();
            let m = M3::rot(V3::Y, -turn);
            let k = (to.len() / rest.len()).clamp(0.6, 1.1) * k / k;
            self.part(if sg(x) < 0.0 { "side_raise_arm_a" } else { "side_raise_arm_b" }, size(m, k, 1.0, k), yz(s.y - self.elbow(x).y * 0.0 + 0.10 - s.y, 0.0) + v3(piv.x, 0.0, piv.z));
            self.solid.push(Solid::Rod(v3(c.x, -0.10, c.z), v3(c.x, 0.25, c.z), 0.07));
            self.hold(x, v3(c.x, -0.235, c.z), yz(-1.0, 0.0), 0.0175, v3(sg(x) * 1.0, 1.0, 0.0), 0.0, 0.0);
            self.on_bar(x, 0.0175);
        }
    }
    /// Seated row with the chest on a pad; the arms glide back.
    pub fn sit_row_machine(&mut self, a: f32) {
        self.part("sit_row", M3::ID, V3::ZERO);
        self.body(2.0, 0.0, 0.0, 0.0, 0.0);
        self.hips_at(yz(0.455 + self.front + 0.02, 0.645 + 0.092));
        let h = self.hips();
        for x in LR {
            self.plant(x, 0.20, -h.y + self.thigh + 0.06, 0.12, 8.0, -24.0);
        }
        self.cushions(yz(h.y, 0.645), v3(0.14, 0.2, 0.04), None);
        // how far the hands reach at the start
        let far = self.shoulder(L).y - self.arm_len() * 0.93;
        let slide = mix(far - 0.42, 0.10, a);
        self.part("sit_row_arm", M3::ID, yz(slide, 0.0));
        self.grip_pair(yz(slide, 0.0), M3::ID, [v3(-0.385, 0.435, 1.14), v3(0.325, 0.435, 1.14)], yz(0.16, 0.98), v3(0.5, 1.0, -0.4), 0.0);
    }
    /// Hip machine; the knee pads push from outside (`inner` false) or from between the knees. `open` in degrees.
    pub fn hip_machine(&mut self, inner: bool, open: f32) {
        self.part("hip_sit", M3::ID, V3::ZERO);
        let lean = 17.0;
        self.body(-lean, 0.0, 0.0, 0.0, lean * 0.5);
        self.hips_at(yz(0.16, 0.575 + 0.095));
        for x in LR {
            self.leg_fk(x, 88.0 - lean, open, 0.0, 84.0, 4.0);
        }
        for x in LR {
            let (h, k) = (self.hip(x), self.knee(x));
            let d = v3(k.x - h.x, k.y - h.y, 0.0).unit();
            let side = v3(sg(x), 0.0, 0.0).off(d).unit() * if inner { -1.0 } else { 1.0 };
            let c = h.lerp(k, 0.84) + side * 0.135;
            let piv = v3(sg(x) * 0.13, 0.10, 0.0);
            let rest = v3(sg(x) * 0.10, -0.36, 0.0);
            let to = v3(c.x - piv.x, c.y - piv.y, 0.0);
            let turn = (to.y.atan2(to.x) - rest.y.atan2(rest.x)).to_degrees();
            self.part(if sg(x) < 0.0 { "hip_sit_arm_a" } else { "hip_sit_arm_b" }, M3::rot(V3::Z, turn), piv);
            self.hold(x, v3(sg(x) * 0.345, 0.12, 0.625), yz(-1.0, 0.1), 0.0175, v3(sg(x), 0.6, 0.0), 0.0, 0.0);
            self.on_bar(x, 0.0175);
        }
        self.cushions(yz(0.10, 0.575), v3(0.22, 0.2, 0.04), None);
    }
    /// Standing kickback: chest on the pad, the roller behind the leg `x`.
    pub fn kickback_machine(&mut self, x: usize, a: f32) {
        let deck = 0.115;
        self.part("kickback", M3::ID, V3::ZERO);
        let lean = 21.0;
        self.body(lean, 0.0, 0.0, 0.0, -lean * 0.6);
        self.hips_at(v3(-sg(x) * 0.02, 0.10, self.hip_z - 0.03 + deck));
        let st = 1 - x;
        let b = self.ball_fwd() - self.rest_hip_fwd();
        self.plant_r(st, v3(sg(st) * 0.15, 0.12 - b, deck), M3::rot(V3::Z, sg(st) * 6.0), FW);
        self.leg_fk(x, mix(lean + 44.0, lean - 33.0, a), 4.0, 2.0, mix(56.0, 14.0, a), 4.0);
        for s in LR {
            self.hold(s, v3(sg(s) * 0.315, -0.13, 1.275), yz(-1.0, 0.0), 0.0155, v3(sg(s) * 0.8, 0.6, -0.8), 0.0, 0.0);
            self.on_bar(s, 0.0155);
        }
        let (hp, f) = (self.hip(x), self.foot(x));
        let kn = self.knee(x);
        let d = (f - kn).unit();
        let n = d.cross(V3::X).unit();
        let n = if n.dot(yz(1.0, 0.25)) > 0.0 { n } else { -n };
        let piv = yz(hp.y - 0.02, 0.92);
        let q = self.roll(piv, 0.535, yz(kn.y, kn.z), d, n, 0.128);
        self.arm_to("kickback_arm", false, piv, yz(-0.12, -0.52), q);
        self.solid.push(Solid::Rod(q - V3::X * 0.36, q + V3::X * 0.34, 0.072));
    }
    /// Seated calf raise: pads on the knees, balls of the feet on the plate.
    pub fn sit_calf_machine(&mut self, rise: f32) {
        self.part("sit_calf", M3::ID, V3::ZERO);
        self.body(4.0, 0.0, 0.0, 0.0, -2.0);
        self.hips_at(yz(0.245, 0.635 + 0.092));
        let heel = mix(-14.0, 30.0, rise);
        for x in LR {
            self.plant(x, 0.125, 0.385, 0.185, 3.0, heel);
        }
        self.solve();
        let k = self.knee(L).lerp(self.knee(R), 0.5);
        let t = k + yz(0.06, 0.135);
        let piv = yz(0.05, 0.515);
        let m = rx((t - piv).z.atan2((t - piv).y).to_degrees() - 0.325f32.atan2(-0.21).to_degrees());
        self.part("sit_calf_arm", m, piv);
        let c = piv + m * yz(-0.21, 0.325);
        self.solid.push(Solid::Rod(c - V3::X * 0.25, c + V3::X * 0.25, 0.058));
        for x in LR {
            // hands rest on the knee pads
            self.palm(x, c + v3(sg(x) * 0.14, 0.02, 0.062), FW, V3::Z, v3(sg(x) * 0.8, 0.8, -0.2));
            self.wrap[x] = true;
        }
    }
    /// Crunch machine: hands on the handles over the head, the trunk rolls forward.
    pub fn crunch_machine(&mut self, a: f32) {
        self.part("ab_crunch", M3::ID, V3::ZERO);
        self.body(mix(-5.0, 8.0, a), mix(0.0, 42.0, a), 0.0, 0.0, 10.0 * a);
        self.hips_at(yz(-0.155, 0.615 + 0.092));
        for x in LR {
            self.plant(x, 0.17, 0.155 + self.thigh + 0.05, 0.0, 8.0, 0.0);
        }
        self.cushions(yz(-0.24, 0.615), v3(0.15, 0.2, 0.04), None);
        let piv = yz(0.33, 1.08);
        let m = rx(mix(-3.0, 30.0, a));
        self.part("ab_crunch_arm", m, piv);
        self.grip_pair(piv, m, [v3(0.20, -0.335, 0.735), v3(-0.20, -0.335, 0.735)], v3(1.0, 0.0, 0.0), v3(0.9, -0.4, -0.4), 8.0 * (1.0 - a));
    }
    /// Trunk rotation: the upper body stays with the frame, seat and knees turn by `turn` degrees.
    pub fn torso_machine(&mut self, turn: f32) {
        self.part("torso_turn", M3::ID, V3::ZERO);
        let axle = yz(0.03, 0.0);
        let m = M3::rot(V3::Z, turn);
        self.part("torso_turn_arm", m, axle);
        self.body_m(m, 0.0, 0.0, -turn, 0.0);
        self.hips_at(yz(0.085, 0.705 + 0.092));
        for x in LR {
            // knees between the two pads, feet in the air
            self.leg_fk(x, 84.0, -5.0, 0.0, 92.0, 8.0);
        }
        self.cushions(yz(0.06, 0.705), v3(0.16, 0.2, 0.04), None);
        for x in LR {
            self.hold(x, v3(sg(x) * 0.325, -0.01, 1.235), v3(-sg(x) * 0.25, 0.35, 0.90), 0.0155, v3(sg(x), 0.5, 0.1), 0.0, 0.0);
            self.on_bar(x, 0.0155);
        }
    }
    /// Curl machine: upper arms on the sloping pad, elbows at the axle.
    pub fn curl_machine(&mut self, a: f32) {
        self.part("arm_curl", M3::ID, V3::ZERO);
        let lean = 12.0;
        self.body(lean, 0.0, 0.0, 0.0, -4.0);
        let piv = yz(-0.36, 1.00);
        let el = 52.0f32.to_radians();
        // shoulders up the slope from the elbows
        let s = piv + yz(0.0, 0.045) + yz(el.sin(), el.cos()) * self.uarm;
        self.hips_at(V3::ZERO);
        let c = self.chest();
        self.hips_at(yz(s.y - c.y, (s.z - c.z).clamp(0.655, 0.74)));
        let h = self.hips();
        for x in LR {
            self.plant(x, 0.20, -h.y + self.thigh + 0.03, 0.0, 10.0, 0.0);
        }
        self.cushions(yz(h.y - 0.02, h.z - 0.092), v3(0.15, 0.17, 0.04), None);
        let r = (self.farm + 0.075) * 0.985;
        let g = yz(-0.355, -0.352);
        let k = r / g.len();
        // the fore arm from nearly long to fully bent
        let e = mix(-40.0f32, 72.0, a).to_radians();
        let to = yz(-e.cos(), e.sin());
        let m = rx(to.z.atan2(to.y).to_degrees() - g.z.atan2(g.y).to_degrees());
        self.part("arm_curl_arm", size(m, 1.0, k, k), piv);
        for x in LR {
            let g = v3(if sg(x) < 0.0 { -0.245 } else { 0.265 }, g.y * k, g.z * k);
            self.hold(x, piv + m * g, v3(sg(x), 0.0, 0.12), 0.0165, v3(sg(x) * 0.1, -0.5, -1.0), 0.0, 0.0);
            self.on_bar(x, 0.0165);
        }
    }
    /// Triceps press: the handles beside the body are pushed down.
    pub fn triceps_machine(&mut self, a: f32) {
        self.part("arm_press", M3::ID, V3::ZERO);
        self.sit_back(yz(-0.075, 0.70), 11.0, 0.535, 0.0);
        let s = self.shoulder(L);
        let hi = s.z - self.arm_len() * 0.36;
        let lo = s.z - self.arm_len() * 0.95;
        let z = mix(hi, lo, a) - 1.09;
        self.part("arm_press_arm", M3::ID, yz(-0.17, z));
        self.grip_pair(yz(-0.17, z), M3::ID, [v3(0.285, 0.10, 1.09), v3(-0.285, 0.10, 1.09)], v3(0.0, -0.22, -0.97), v3(0.25, 1.0, 0.0), 0.0);
    }
    /// Pullover machine: the yoke swings from over the head down to the belly.
    pub fn pullover_machine(&mut self, a: f32) {
        self.part("pull_over", M3::ID, V3::ZERO);
        self.sit_back(yz(-0.115, 0.66), 12.0, 0.455, 0.0);
        let s = self.shoulder(L);
        let piv = yz(s.y + 0.01, s.z + 0.01);
        let g = yz(-0.33, 0.41);
        let k = self.arm_len() * 0.90 / g.len();
        let e = mix(116.0f32, 2.0, a).to_radians();
        let to = yz(-e.cos(), e.sin());
        let m = rx(to.z.atan2(to.y).to_degrees() - g.z.atan2(g.y).to_degrees());
        self.part("pull_over_arm", size(m, 0.86, k, k), piv);
        for x in LR {
            let g = v3(sg(x) * 0.28, g.y * k, g.z * k);
            self.hold(x, piv + m * g, m * yz(-1.0, 0.0), 0.0165, v3(sg(x) * 0.8, -0.3, 0.4), 0.0, 0.0);
            self.on_bar(x, 0.0165);
        }
    }
    /// A Smith machine whose bar is at height `z` over `y`.
    pub fn smith(&mut self, y: f32) {
        self.part("smith", M3::ID, yz(y, -0.065));
    }
    /// Something to hold on to: the bar of a Smith machine set at the height of the hands.
    pub fn rail(&mut self, h: V3) {
        self.smith(h.y);
        self.gear.push(("bar", Xf::new(M3(V3::X * 2.1, V3::Y, V3::Z), yz(h.y, h.z))));
        self.bars.push((h - V3::X * 0.5, h + V3::X * 0.5, 0.0145));
    }
}
