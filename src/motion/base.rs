//! Starting positions and arm patterns shared by many movements.
use super::gear::*;
use super::rig::*;
use min_engine::render_3d::{v3, M3, V3};

/// What is being lifted.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum G {
    None,
    Db,
    Bb,
    Ez,
    Kb,
    Plate,
    Cable,
    Band,
    Machine,
    Smith,
    Trx,
    Landmine,
    Trap,
}

/// Variation of a movement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct O {
    pub g: G,
    /// 0 both sides, 1 left, 2 right, 3 alternating.
    pub side: u8,
    pub seated: bool,
    /// Bench incline in degrees.
    pub inc: f32,
    /// Grip or stance width, 1 = normal.
    pub w: f32,
    /// Forearm rotation: 90 palm up, 0 neutral, -90 palm down.
    pub sup: f32,
    /// Variant number, meaning depends on the movement.
    pub k: u8,
    /// Hold instead of moving.
    pub iso: bool,
    /// Extra weight carried (plate, vest).
    pub heavy: bool,
}
pub const O0: O = O { g: G::None, side: 0, seated: false, inc: 0.0, w: 1.0, sup: 90.0, k: 0, iso: false, heavy: false };

pub const DN: V3 = v3(0.0, 0.0, -1.0);
pub const FW: V3 = v3(0.0, -1.0, 0.0);
pub const BK: V3 = v3(0.0, 1.0, 0.0);
pub const PLATE: f32 = 0.20;

/// Two-sided cycle: which half is running (true = left first) and its effort 0..1..0.
pub fn twin(t: f32) -> (bool, f32) {
    let p = t * 2.0 % 1.0;
    (t < 0.5, if p < 0.5 { ease(p * 2.0) } else { 1.0 - ease(p * 2.0 - 1.0) })
}

impl O {
    pub fn sides(&self) -> &'static [usize] {
        match self.side {
            1 => &[L],
            2 => &[R],
            _ => &LR,
        }
    }
    /// Effort of one side: alternating movements use one half of the cycle each.
    pub fn eff(&self, x: usize, a: f32, t: f32) -> f32 {
        if self.side == 3 {
            let p = (t * 2.0 + if x == L { 0.0 } else { 1.0 }) % 2.0;
            if p < 1.0 {
                ease((p * 2.6).min(1.0)) * (1.0 - ease(((p - 0.45) * 1.9).max(0.0)))
            } else {
                0.0
            }
        } else {
            a
        }
    }
}

impl Rig<'_> {
    pub fn arm_len(&self) -> f32 {
        self.uarm + self.farm + 0.075
    }
    /// Body-size factor for distances that should look alike on both bodies.
    pub fn s(&self) -> f32 {
        self.hip_z / 0.94
    }
    pub fn out(x: usize, lat: f32, fwd: f32, up: f32) -> V3 {
        v3(sg(x) * lat, -fwd, up)
    }
    /// Point in front of the chest, in trunk axes from the middle of the shoulders.
    pub fn at_chest(&self, x: usize, lat: f32, fwd: f32, up: f32) -> V3 {
        self.chest() + self.trunk * Self::out(x, lat, fwd, up)
    }
    pub fn dir(&self, x: usize, lat: f32, fwd: f32, up: f32) -> V3 {
        self.trunk * Self::out(x, lat, fwd, up)
    }

    // ---- positions of the body
    pub fn stand(&mut self, w: f32, out: f32) {
        self.body(0.0, 0.0, 0.0, 0.0, 0.0);
        self.legs_under(w, out, 6.0);
    }
    /// Puts the hips over planted feet with the given knee bend, keeping the trunk as it is.
    pub fn legs_under(&mut self, w: f32, out: f32, knee: f32) {
        let ball = self.ball_fwd();
        let l = self.leg_at(knee);
        let y = self.rest_hip_fwd() + self.shift;
        let ank = v3(0.0, -(ball - 0.125), self.ankle);
        let (dy, dx) = (-y - ank.y, w - self.hip_w);
        let z = self.ankle + (l * l - dy * dy - dx * dx).max(0.04).sqrt();
        self.hips_at(v3(0.0, -y, z));
        for x in LR {
            self.plant(x, w, ball, 0.0, out, 0.0);
        }
    }
    /// Hip to ankle distance for a knee bend in degrees.
    pub fn leg_at(&self, knee: f32) -> f32 {
        let (a, b) = (self.thigh, self.shank);
        (a * a + b * b + 2.0 * a * b * knee.to_radians().cos()).sqrt()
    }
    /// Squat to `d` (0 standing, 1 thighs level or lower by `deep` metres) with the trunk leaning `lean` at the bottom.
    pub fn squat(&mut self, d: f32, lean: f32, w: f32, out: f32, deep: f32, heel: f32) {
        self.balance = true;
        self.body(lean * d, -3.0 * d, 0.0, 0.0, -lean * d * 0.55);
        let top = self.hip_z - 0.015;
        let low = self.shank + self.ankle - deep + 0.03;
        let y = self.rest_hip_fwd() + self.shift - 0.14 * d;
        self.hips_at(v3(0.0, -y, mix(top, low, d)));
        let ball = self.ball_fwd();
        let lift = heel.to_radians().sin() * 0.12;
        for x in LR {
            self.plant(x, w, ball, 0.0, out, heel);
        }
        if heel > 0.0 {
            self.step_box(v3(0.0, -ball + 0.17, lift * 0.5), v3(0.24, 0.07, lift * 0.5));
        }
    }
    /// Hip hinge: trunk forward by `ang`, soft knees.
    pub fn hinge(&mut self, ang: f32, knee: f32, w: f32) {
        self.balance = true;
        self.body(ang, -3.0, 0.0, 0.0, -ang * 0.35);
        self.legs_under(w, 8.0, knee);
    }
    /// Split stance, front foot on side `x`; `d` is the depth, `len` the stride, `rear` the height of the rear foot.
    pub fn split(&mut self, x: usize, d: f32, len: f32, lean: f32, rear: f32) {
        self.body(lean, 0.0, 0.0, 0.0, -lean * 0.5);
        let low = self.shank + self.ankle - 0.015 + if rear > 0.1 { 0.02 } else { 0.0 };
        let l = self.leg_at(4.0);
        let top = self.ankle + (l * l - (len * 0.5) * (len * 0.5)).sqrt() - 0.01;
        self.hips_at(v3(0.0, 0.0, mix(top.min(self.hip_z - 0.02), low, d)));
        let w = self.hip_w + 0.015;
        self.plant(x, w, len * 0.5 + 0.13 + 0.06 * d, 0.0, 4.0, 0.0);
        if rear > 0.1 {
            let b = Self::out(1 - x, w, -len * 0.5 - 0.10, rear);
            self.plant_r(1 - x, b, M3::rot(V3::X, 170.0), DN + FW * 0.6);
        } else {
            self.plant(1 - x, w, -len * 0.5 + 0.02, 0.0, 2.0, mix(38.0, 58.0, d));
        }
    }
    /// Sitting with the hip joints at `z`, feet flat in front.
    pub fn sit(&mut self, z: f32, pitch: f32) {
        self.body(pitch, 0.0, 0.0, 0.0, -pitch * 0.5);
        self.hips_at(v3(0.0, 0.0, z));
        let f = self.thigh + 0.08;
        for x in LR {
            self.plant(x, self.hip_w + 0.07, f, 0.0, 10.0, 0.0);
        }
    }
    pub fn seat_z(&self) -> f32 {
        self.shank + self.ankle + 0.02
    }
    /// Lying on the back; `inc` raises the head end. Feet flat on the floor, `near` metres from the hips.
    pub fn supine(&mut self, z: f32, inc: f32, near: f32) {
        self.body(inc - 90.0, 0.0, 0.0, 0.0, 0.0);
        self.hips_at(v3(0.0, 0.0, z));
        for x in LR {
            self.plant(x, if z > 0.3 { 0.31 } else { 0.15 }, if z > 0.3 { near + 0.08 } else { near }, 0.0, 8.0, 0.0);
        }
    }
    pub fn on_floor(&mut self, near: f32) {
        self.supine(self.lie, 0.0, near);
        self.mat(-0.95, 0.95);
    }
    /// On the back with straight or lifted legs.
    pub fn on_back(&mut self, hip: f32, knee: f32, curl: f32) {
        self.body(-90.0, curl, 0.0, 0.0, curl * 0.35);
        self.hips_at(v3(0.0, 0.0, self.lie));
        for x in LR {
            self.leg_fk(x, hip, 2.0, 4.0, knee, 25.0);
        }
        self.mat(-0.95, 0.95);
    }
    /// Face down.
    pub fn prone(&mut self, z: f32, arch: f32) {
        self.body(90.0, -arch, 0.0, 0.0, -arch * 0.6);
        self.hips_at(v3(0.0, 0.0, z));
        for x in LR {
            self.leg_fk(x, 0.0, 3.0, 4.0, 2.0, 60.0);
        }
    }
    /// Hands and knees.
    pub fn all_fours(&mut self, flex: f32, neck: f32) {
        self.body(84.0, flex, 0.0, 0.0, neck);
        self.hips_at(v3(0.0, 0.0, self.thigh + 0.055));
        for x in LR {
            self.kneel_leg(x, 0.0);
        }
        self.mat(-0.95, 0.65);
    }
    /// Shin flat on the floor with the knee under the hip, moved forward by `fwd`.
    pub fn kneel_leg(&mut self, x: usize, fwd: f32) {
        self.solve();
        let k = v3(sg(x) * (self.hip_w + 0.02), self.hip(x).y - fwd, 0.055);
        let w = k + v3(0.0, self.shank, 0.015);
        self.leg_ik(x, w, FW + DN * 0.35, Some(M3::rot(V3::X, 165.0)));
    }
    /// Tall kneeling; `half` puts that side's foot in front.
    pub fn kneel(&mut self, half: Option<usize>, pitch: f32) {
        self.body(pitch, 0.0, 0.0, 0.0, -pitch * 0.4);
        self.hips_at(v3(0.0, 0.0, self.thigh + 0.05));
        for x in LR {
            if half == Some(x) {
                self.plant(x, self.hip_w + 0.03, self.thigh + 0.10, 0.0, 4.0, 0.0);
            } else {
                self.kneel_leg(x, 0.0);
            }
        }
    }
    /// Straight body supported on the toes, shoulders at height `sh` above the hand level `hz`.
    /// Returns nothing; the hands still have to be placed.
    pub fn plank(&mut self, sh: f32, hz: f32, toes: f32, pike: f32) {
        let toe_h = toes + 0.075;
        let len = self.torso + self.leg_at(2.0) * 0.995 + 0.03;
        let rise = ((hz + sh - toe_h) / len).clamp(-0.9, 0.95);
        let tilt = rise.asin().to_degrees();
        self.body(90.0 - tilt + pike, 0.0, 0.0, 0.0, -12.0);
        self.hips_at(v3(0.0, 0.0, 1.0));
        for x in LR {
            self.leg_fk(x, pike * 2.0, 3.0, 2.0, 2.0, -8.0);
        }
        self.solve();
        let d = toe_h - self.toe(L).z + 0.005;
        self.shift_by(v3(0.0, 0.0, d));
        let c = self.chest();
        self.shift_by(v3(0.0, -c.y, 0.0));
    }
    pub fn plank_hands(&mut self, w: f32, hz: f32, fwd: f32, turn: f32, tuck: f32) {
        for x in LR {
            let p = v3(sg(x) * w, self.chest().y - fwd, hz);
            let d = M3::rot(V3::Z, sg(x) * -turn) * FW;
            self.palm(x, p, d, V3::Z, v3(sg(x) * mix(1.0, 0.25, tuck), 0.9, 0.25));
        }
    }
    /// Resting on the forearms.
    pub fn forearms(&mut self, w: f32, hz: f32) {
        for x in LR {
            self.solve();
            let s = self.shoulder(x);
            let e = v3(sg(x) * w, s.y, hz + 0.05);
            let w = e + v3(sg(x) * -0.06, -self.farm, 0.0);
            self.reach(x, w, v3(0.0, 0.2, -1.0), Hand::Sup(-10.0), 0.0, 0.0, 0.0);
            self.close(x, 0.009);
        }
    }
    /// Lying on one side (`down` is the lower side), legs stacked.
    pub fn side_lying(&mut self, down: usize) {
        // head towards +y
        let m = if down == R { M3(V3::Z, V3::X, V3::Y) } else { M3(-V3::Z, -V3::X, V3::Y) };
        let z = self.hip_w + 0.095;
        // the shoulder is wider than the hip: the trunk rises slightly towards the head
        let up = ((self.sh_w - 0.01 - z) / self.torso).clamp(0.0, 0.4).asin().to_degrees();
        self.body_m(M3::rot(V3::X, up) * m, 0.0, 0.0, 0.0, 0.0);
        self.hips_at(v3(0.0, 0.0, z));
        for x in LR {
            self.leg_fk(x, 8.0, 0.0, 0.0, 12.0, 15.0);
        }
        self.mat(-0.95, 0.95);
    }
    /// Hanging from a bar at height `z` with hands `w` apart; `pull` 0 = straight arms, 1 = chin over the bar.
    pub fn hang(&mut self, z: f32, pull: f32, pitch: f32) {
        self.body(pitch, 0.0, 0.0, 0.0, -pitch * 0.5);
        self.hips_at(v3(0.0, 0.0, 1.0));
        for x in LR {
            self.leg_fk(x, 6.0, 1.0, 0.0, 14.0, 35.0);
        }
        self.solve();
        let reach = self.uarm + self.farm + 0.03;
        let t = v3(0.0, mix(0.03, 0.17, pull), z - mix(reach * 0.985, 0.14 * self.s(), pull));
        self.shift_by(t - self.chest());
    }

    // ---- arm patterns
    /// Both or one arm resting; the other side is used by the movement.
    pub fn idle(&mut self, o: &O, on_hip: bool) {
        for x in LR {
            if !o.sides().contains(&x) {
                if on_hip {
                    self.hand_on_hip(x);
                } else {
                    self.rest_arm(x);
                }
            }
        }
    }
    pub fn hand_on_hip(&mut self, x: usize) {
        self.solve();
        let w = self.hip(x) + self.pelvis * Self::out(x, 0.105, 0.01, 0.10);
        self.reach(x, w, self.dir(x, 1.0, -0.6, 0.0), Hand::Sup(-35.0), 0.0, 0.0, 0.0);
        self.close(x, 0.025);
    }
    /// Arms folded in front of the chest.
    pub fn arms_crossed(&mut self) {
        self.solve();
        for x in LR {
            let w = self.at_chest(x, -0.06, self.front + 0.05 + if x == L { 0.035 } else { 0.0 }, -0.10);
            self.reach(x, w, self.dir(x, 0.9, 0.5, -0.8), Hand::Sup(-60.0), 0.0, 8.0, 0.0);
        }
    }
    /// Hands by the ears, elbows wide.
    pub fn hands_at_head(&mut self) {
        self.solve();
        for x in LR {
            let h = self.head() + self.head_rot() * Self::out(x, 0.115, -0.01, 0.0);
            self.reach(x, h, self.dir(x, 1.0, 0.25, 0.25), Hand::Sup(20.0), 4.0, 0.0, 0.0);
        }
    }
    pub fn hands_together(&mut self, fwd: f32, up: f32) {
        self.solve();
        for x in LR {
            let w = self.at_chest(x, 0.035, fwd, up);
            self.reach(x, w, self.dir(x, 0.8, 0.0, -1.0), Hand::Sup(0.0), 0.0, 8.0, 0.0);
            self.close(x, 0.025);
        }
    }
    /// Weight hanging straight down from the shoulders at thigh height.
    pub fn hang_load(&mut self, o: &O) {
        self.solve();
        let l = self.arm_len() * 0.985;
        match o.g {
            G::Bb | G::Ez | G::Smith => {
                let f = self.front + 0.035;
                for x in LR {
                    let s = self.shoulder(x);
                    let y = (self.hips().y - f).min(s.y + 0.02);
                    let w = 0.235 * o.w + 0.02;
                    let dz = (l * l - (w - s.x.abs()).powi(2) - (y - s.y).powi(2)).max(0.01).sqrt();
                    self.hold(x, v3(sg(x) * w, y, s.z - dz), V3::X * -sg(x), 0.0145, v3(sg(x), 0.4, 0.0), 0.0, 0.0);
                }
                self.bar_in_hands(0.0145, if o.g == G::Ez { 1.25 } else { 2.0 }, PLATE);
            }
            _ => {
                for &x in o.sides() {
                    let s = self.shoulder(x);
                    let lat = (s.x.abs() + 0.07).max(0.25);
                    let dz = (l * l - (lat - s.x.abs()).powi(2)).sqrt();
                    self.hold(x, v3(sg(x) * lat, s.y + 0.01, s.z - dz), FW, 0.0175, v3(sg(x) * 0.5, 1.0, 0.0), 0.0, 0.0);
                    self.item(x, o);
                }
                self.idle(o, false);
            }
        }
    }
    /// The implement for one hand.
    pub fn item(&mut self, x: usize, o: &O) {
        match o.g {
            G::Db => self.dumbbell(x),
            G::Kb => self.kettlebell(x),
            G::Plate => {
                self.solve();
                let (c, a, _) = self.handle(x, 0.0175);
                let n = a.cross(V3::Z).unit();
                self.plate(c + DN * 0.10, n, 0.14);
            }
            _ => {}
        }
    }
    /// Bar across the upper back (or the machine pads of a squat machine).
    pub fn bar_on_back(&mut self, g: G) {
        self.solve();
        let c = self.chest() + self.trunk * v3(0.0, self.back * 0.55 + 0.02, 0.045);
        for x in LR {
            let h = c + self.trunk * (V3::X * (sg(x) * (self.sh_w + 0.17)));
            self.hold(x, h, self.trunk * (V3::X * -sg(x)), 0.0145, self.dir(x, 0.30, -0.08, -1.0), 0.0, -8.0);
        }
        let d = self.trunk * V3::X;
        if g == G::Machine {
            for x in LR {
                let p = self.shoulder(x) + self.trunk * v3(0.0, 0.0, 0.075);
                self.pad(p, self.trunk, v3(0.055, 0.12, 0.03));
                self.stub(x, 0.0145);
            }
        } else {
            self.barbell(c, d, 2.1, 0.225);
            self.load.push((c, 0.5));
        }
    }
    pub fn bar_in_front(&mut self) {
        self.solve();
        let c = self.chest() + self.trunk * v3(0.0, -self.front * 0.55 - 0.05, 0.035);
        for x in LR {
            let h = c + self.trunk * (V3::X * (sg(x) * (self.sh_w + 0.08)));
            self.hold(x, h, self.trunk * (V3::X * -sg(x)), 0.0145, self.dir(x, 0.15, 1.0, 0.1), 4.0, 12.0);
        }
        self.barbell(c, self.trunk * V3::X, 2.1, 0.225);
        self.load.push((c, 0.5));
    }
    /// One weight held at the chest in both hands.
    pub fn goblet(&mut self, g: G) {
        self.solve();
        let c = self.chest() + self.trunk * v3(0.0, -self.front - 0.095, -0.12);
        for x in LR {
            let h = c + self.trunk * Self::out(x, 0.045, 0.0, 0.0);
            self.hold(x, h, self.dir(x, 0.2, 0.1, 1.0), 0.0175, self.dir(x, 0.55, 0.1, -1.0), 0.0, 10.0);
        }
        let up = self.trunk * V3::Z;
        if g == G::Kb {
            self.carried("kettlebell", [true; 2], c + up * 0.02, self.trunk);
            self.gear.push(("kettlebell", min_engine::render_3d::Xf::new(self.trunk, c + up * 0.02)));
        } else if g == G::Plate {
            self.plate(c, self.trunk * V3::Y, 0.17);
        } else {
            self.carried("dumbbell", [true; 2], c, self.trunk * M3::rot(V3::Y, 90.0));
            self.gear.push(("dumbbell", min_engine::render_3d::Xf::new(self.trunk * M3::rot(V3::Y, 90.0), c)));
        }
        self.load.push((c, 0.2));
    }
    /// Weights at the shoulders in the rack position.
    pub fn rack(&mut self, x: usize, o: &O) {
        self.solve();
        let h = self.at_chest(x, self.sh_w + 0.03, self.front * 0.5 + 0.10, 0.03);
        self.hold(x, h, self.dir(x, -0.35, 1.0, 0.0), 0.0175, self.dir(x, 0.3, 0.5, -1.0), 0.0, 4.0);
        if o.g == G::Kb {
            let d = self.dir(x, 0.6, 0.1, -0.5);
            self.in_hand(x, "kettlebell", 0.0175, d);
        } else {
            self.item(x, o);
        }
    }
    /// Straight arm overhead with the weight.
    pub fn overhead(&mut self, x: usize, o: &O, k: f32) {
        self.solve();
        let s = self.shoulder(x);
        let up = v3(s.x + sg(x) * 0.02, s.y + 0.015, s.z + self.arm_len() * 0.985);
        let lo = self.at_chest(x, self.sh_w + 0.08, self.front * 0.5 + 0.08, 0.07);
        self.hold(x, lo.lerp(up, k), v3(-sg(x), -0.25, 0.0), 0.0175, self.dir(x, 0.6, 0.6, -1.0), 6.0 * k, 0.0);
        if o.g == G::Kb {
            self.in_hand(x, "kettlebell", 0.0175, v3(sg(x) * 0.2, 1.0, -0.4));
        } else {
            self.item(x, o);
        }
    }
    /// Barbell from the shoulders to overhead.
    pub fn bar_press(&mut self, o: &O, k: f32, behind: bool, w: f32) {
        self.solve();
        let s = self.chest();
        let y0 = if behind { s.y + self.back * 0.6 + 0.03 } else { s.y - self.front - 0.02 };
        let lo = v3(0.0, y0, s.z + if behind { 0.07 } else { 0.015 });
        let half = (self.sh_w + 0.085) * w;
        let hi = v3(0.0, s.y + 0.01, s.z + (self.arm_len().powi(2) - (half - self.sh_w).powi(2)).sqrt() * 0.985);
        let mut c = lo.lerp(hi, k);
        let face = (k * std::f32::consts::PI).sin() * if behind { 0.04 } else { -0.05 };
        c.y += face;
        for x in LR {
            self.hold(x, c + V3::X * (sg(x) * half), V3::X * -sg(x), 0.0145, self.dir(x, 0.45, if behind { 0.0 } else { 0.5 }, -1.0), 7.0 * k, 0.0);
        }
        self.bar_in_hands(0.0145, if o.g == G::Ez { 1.25 } else { 2.0 }, PLATE);
    }
    /// Rack frame of a Smith machine around the bar.
    pub fn smith_rails(&mut self, y: f32) {
        for s in [-1.0, 1.0] {
            self.prop.rod(v3(s * 0.74, y, 0.0), v3(s * 0.74, y, 2.15), 0.019, STEEL);
            self.prop.rod(v3(s * 0.74, y - 0.5, 0.03), v3(s * 0.74, y + 0.5, 0.03), 0.032, FRAME);
        }
        self.prop.rod(v3(-0.74, y, 2.15), v3(0.74, y, 2.15), 0.03, FRAME);
    }
}
