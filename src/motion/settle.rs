//! Last step of every pose: whatever a hand, a foot or the head went into pushes it out again, and the fingers
//! fit the surface below them.
use super::rig::*;
use min_engine::render_3d::{v3, M3, V3};

/// Simple solid that stands for an item.
#[derive(Clone, Copy, Debug)]
pub enum Solid {
    Ball(V3, f32),
    /// Round bar or roller between two points.
    Rod(V3, V3, f32),
    /// Box with its axes, centre and half sizes; `true` lets things out through the top only.
    Slab(M3, V3, V3, bool),
}

impl Solid {
    /// Distance from `p` (negative inside) and the way out.
    pub fn gap(&self, p: V3) -> (f32, V3) {
        match *self {
            Solid::Ball(c, r) => ((p - c).len() - r, (p - c).unit()),
            Solid::Rod(a, b, r) => {
                let d = b - a;
                let l = d.dot(d).max(1e-9);
                let k = (p - a).dot(d) / l;
                if !(0.0..=1.0).contains(&k) {
                    let e = if k < 0.0 { a } else { b };
                    let side = (p - e).off(d.unit()).len();
                    let along = ((p - e).dot(d.unit())).abs();
                    return ((side - r).max(0.0).hypot(along), d.unit() * if k < 0.0 { -1.0 } else { 1.0 });
                }
                let q = p - (a + d * k);
                (q.len() - r, q.unit())
            }
            Solid::Slab(m, c, h, top) => {
                let q = m.t() * (p - c);
                let e = [q.x.abs() - h.x, q.y.abs() - h.y, q.z.abs() - h.z];
                if e.iter().all(|v| *v <= 0.0) {
                    if top {
                        return (q.z - h.z, m.2);
                    }
                    let k = (0..3).max_by(|a, b| e[*a].total_cmp(&e[*b])).unwrap_or(2);
                    let s = [q.x, q.y, q.z][k].signum();
                    return (e[k], [m.0, m.1, m.2][k] * s);
                }
                let o = v3(e[0].max(0.0) * q.x.signum(), e[1].max(0.0) * q.y.signum(), e[2].max(0.0) * q.z.signum());
                (o.len(), (m * o).unit())
            }
        }
    }
}

/// A weight in one hand or both: which item it is and the balls that fill it, from the middle of the grip.
pub struct Carry {
    pub hands: [bool; 2],
    pub item: usize,
    pub at: V3,
    pub fill: Vec<(V3, f32)>,
}

/// Presses the skin against the floor, pads, bars and weights it would otherwise go into.
pub struct Press(Vec<(Solid, V3, f32)>);
impl Press {
    pub fn new(r: &Rig) -> Press {
        let mut v = r.solid.clone();
        for (n, x) in &r.gear {
            let (a, b, c) = (x.r.0.unit(), x.r.1.unit(), x.r.2.unit());
            let rod = |v: &mut Vec<Solid>, d: V3, from: f32, to: f32, r: f32| v.push(Solid::Rod(x.t + d * from, x.t + d * to, r));
            match *n {
                "bar" | "ez_bar" => {
                    let l = x.r.0.len() * if *n == "bar" { 0.5 } else { 0.61 };
                    if *n == "bar" {
                        rod(&mut v, a, -l, l, 0.0140);
                    }
                }
                "dumbbell" => {
                    rod(&mut v, a, -0.06, 0.06, 0.0140);
                    rod(&mut v, a, 0.060, 0.132, 0.046);
                    rod(&mut v, a, -0.132, -0.060, 0.046);
                }
                "kettlebell" => {
                    rod(&mut v, a, -0.045, 0.045, 0.0155);
                    v.push(Solid::Ball(x.t - c * 0.168, 0.088));
                }
                "bar_pad" => v.push(Solid::Rod(x.t - a * 0.20, x.t + a * 0.20, 0.040)),
                "pull_rack" => {
                    for s in [-1.0, 1.0] {
                        let p = x.t + a * (s * x.r.0.len() * 0.47);
                        v.push(Solid::Rod(v3(p.x, p.y, 0.0), p, 0.03));
                    }
                }
                _ => {}
            }
            let _ = b;
        }
        for &(p, q, r) in &r.bars {
            v.push(Solid::Rod(p, q, r));
        }
        // a ball around each shape rejects most points at once
        Press(
            v.into_iter()
                .map(|s| {
                    let (c, r) = match s {
                        Solid::Ball(c, r) => (c, r),
                        Solid::Rod(a, b, r) => (a.lerp(b, 0.5), (b - a).len() * 0.5 + r),
                        Solid::Slab(_, c, h, _) => (c, h.len()),
                    };
                    (s, c, r * r)
                })
                .collect(),
        )
    }
    pub fn at(&self, mut p: V3) -> V3 {
        for (s, c, r) in &self.0 {
            let d = p - *c;
            if d.dot(d) < *r {
                let (g, n) = s.gap(p);
                // things that went far in are a wrong pose, not a soft touch
                if g < 0.0005 && g > -0.07 {
                    p += n * (0.0005 - g);
                }
            }
        }
        if p.z < 0.002 {
            p.z = 0.002;
        }
        p
    }
}

impl Rig<'_> {
    /// Nearest surface to `p`: the floor or a solid.
    fn gap(&self, p: V3) -> (f32, V3) {
        self.solid.iter().map(|s| s.gap(p)).fold((p.z, V3::Z), |a, b| if b.0 < a.0 { b } else { a })
    }
    /// How far `pts` (point, thickness) must move to be free.
    fn push(&self, pts: &[(V3, f32)]) -> V3 {
        let mut d = V3::ZERO;
        for _ in 0..4 {
            let worst = pts.iter().map(|(p, r)| { let (g, n) = self.gap(*p + d); (g - r, n) }).fold((0.0f32, V3::Z), |a, b| if b.0 < a.0 { b } else { a });
            if worst.0 > -0.0015 {
                break;
            }
            d += worst.1 * (0.0005 - worst.0);
        }
        if d.len() > 0.16 { V3::ZERO } else { d }
    }
    pub fn settle(&mut self) {
        self.solve();
        for i in 0..self.gear.len() {
            let (n, x) = self.gear[i];
            if n == "bench" {
                let h = x.r.2.z.max(0.1) * 0.44 - 0.012;
                self.solid.push(Solid::Slab(M3(x.r.0.unit(), x.r.1.unit(), V3::Z), v3(x.t.x, x.t.y, h * 0.5), v3(0.14, 0.60, h * 0.5), true));
            }
        }
        for x in LR {
            if self.held[x] {
                let (c, a, _) = self.handle(x, self.held_r[x]);
                self.bars.push((c - a * 0.055, c + a * 0.055, self.held_r[x] - 0.0005));
            }
        }
        for x in LR {
            self.settle_foot(x);
        }
        self.bend_toes();
        self.settle_weights();
        for x in LR {
            if !self.held[x] {
                self.settle_hand(x);
            }
        }
        self.settle_head();
    }
    /// Weights stay outside the legs and the trunk.
    fn settle_weights(&mut self) {
        let body = self.body_balls();
        for i in 0..self.carry.len() {
            let c = &self.carry[i];
            let mut d = V3::ZERO;
            for _ in 0..6 {
                let mut worst = (0.006f32, V3::ZERO);
                for (o, r) in &c.fill {
                    for (b, q) in &body {
                        let v = c.at + *o + d - *b;
                        let deep = r + q - v.len();
                        if deep > worst.0 {
                            worst = (deep, v3(v.x, v.y, v.z * 0.25).unit());
                        }
                    }
                }
                if worst.0 <= 0.006 {
                    break;
                }
                d += worst.1 * worst.0;
            }
            if d.len() < 0.003 {
                continue;
            }
            let d = d * (0.16 / d.len()).min(1.0);
            let (hands, item) = (c.hands, c.item);
            let mut moved = V3::ZERO;
            let mut n = 0.0;
            for x in LR {
                if hands[x] {
                    let was = self.wrist(x);
                    self.move_hand(x, d);
                    moved += self.wrist(x) - was;
                    n += 1.0;
                }
            }
            if n > 0.0 {
                self.gear[item].1.t += moved * (1.0 / n);
            }
        }
    }
    /// A foot behind a kneeling or lying leg turns at the ankle until it lies on the floor.
    fn lay_foot(&mut self, x: usize) {
        let (k, f) = (self.knee(x), self.foot(x));
        let low = |s: &Self| s.sole_points(x).iter().chain([&s.toe_tip(x)]).map(|p| p.z).fold(9.0, f32::min);
        if low(self) > -0.012 || (f - k).unit().z.abs() > 0.72 || self.sole_z[x] != 0.0 {
            return;
        }
        let ax = (f - k).cross(V3::Z).unit();
        let mut best = (low(self), 0.0f32);
        for i in 1..=22 {
            for s in [-1.0, 1.0] {
                let a = s * 4.0 * i as f32;
                self.turn_foot(x, ax, a);
                let l = low(self);
                self.turn_foot(x, ax, -a);
                if l > best.0 + 0.002 {
                    best = (l, a);
                }
            }
            if best.0 > -0.006 {
                break;
            }
        }
        self.turn_foot(x, ax, best.1);
    }
    fn settle_foot(&mut self, x: usize) {
        self.lay_foot(x);
        for _ in 0..2 {
            let mut pts = self.sole_points(x).map(|p| (p, 0.0)).to_vec();
            pts.extend(self.calf_points(x));
            let d = self.push(&pts);
            if d.len() < 0.002 {
                break;
            }
            self.move_foot(x, d);
        }
    }
    fn settle_hand(&mut self, x: usize) {
        for _ in 0..3 {
            let d = self.push(&self.palm_points(x).map(|p| (p, 0.013)));
            if d.len() < 0.002 {
                break;
            }
            self.move_hand(x, d);
        }
        let near = self.palm_points(x).iter().any(|p| self.gap(*p).0 < 0.13);
        if !near {
            return;
        }
        if self.wrap[x] {
            for k in 0..5 {
                let was = self.finger(x, k);
                for i in 1..=14 {
                    self.curl_finger(x, k, &was, i as f32 / 14.0);
                    if self.finger_points(x, k).iter().any(|p| self.gap(*p).0 < 0.007) {
                        break;
                    }
                }
            }
        }
        for k in 0..5 {
            let was = self.finger(x, k);
            let free = |s: &Self| s.finger_points(x, k).iter().all(|p| s.gap(*p).0 > 0.0065);
            if free(self) {
                continue;
            }
            for i in 1..=14 {
                self.open_finger(x, k, &was, i as f32 / 8.0);
                if free(self) {
                    break;
                }
            }
        }
    }
    fn settle_head(&mut self) {
        let (nod, tilt, turn) = self.neck_now;
        for i in 1..=16 {
            let d = self.push(&self.skull_points().map(|p| (p.0, p.1)));
            if d.len() < 0.004 {
                return;
            }
            // nod away from the surface: forward when it is behind the head, back when it is in front
            let s = if d.dot(self.trunk * -V3::Y) > 0.0 { 1.0 } else { -1.0 };
            self.neck(nod + s * 2.5 * i as f32, tilt, turn);
            self.neck_now = (nod, tilt, turn);
            self.solve();
        }
    }
}
