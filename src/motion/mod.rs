//! Live 3D exercise demonstrations: both bodies, every exercise, drawn on the device.
mod base;
pub mod catalog;
mod floor;
mod gear;
mod lower;
mod rig;
mod upper;

use std::collections::HashMap;
use std::sync::Arc;

use catalog::{spec, Act, Spec, Time};
use min_engine::render_3d::{v3, Camera, Canvas3, Figure, Mesh, SkinStyle, Xf, M3, V3};
use rig::{ease, Rig, L, LR, R};

pub type Rgba = (u32, u32, Arc<[u8]>);

const GROUPS: [&str; 40] = [
    "none", "pec_upper", "pec_mid", "delt_front", "delt_side", "delt_rear", "trap_upper", "trap_mid", "trap_lower", "lats", "teres", "infraspinatus", "rhomboids", "biceps", "brachialis", "brachioradialis", "triceps_long", "triceps_lateral",
    "triceps_medial", "forearm_flexors", "forearm_extensors", "abs", "obliques", "serratus", "erectors", "glute_max", "glute_med", "tfl", "rectus_femoris", "vastus_lateralis", "vastus_medialis", "sartorius", "adductors", "biceps_femoris",
    "semitendinosus", "calf_gastroc", "calf_soleus", "tibialis", "peroneals", "neck",
];

/// Plain names of the working muscles, main ones first.
pub fn muscle_names(list: &str) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for m in list.split_whitespace() {
        let n = match m.split(':').next().unwrap_or("") {
            "pec_upper" | "pec_mid" => "Chest",
            "delt_front" => "Front shoulder",
            "delt_side" => "Side shoulder",
            "delt_rear" => "Rear shoulder",
            "trap_upper" => "Upper traps",
            "trap_mid" | "trap_lower" | "rhomboids" => "Mid back",
            "lats" | "teres" => "Lats",
            "infraspinatus" => "Rotator cuff",
            "biceps" => "Biceps",
            "brachialis" | "brachioradialis" | "forearm_flexors" | "forearm_extensors" => "Forearms",
            "triceps_long" | "triceps_lateral" | "triceps_medial" => "Triceps",
            "abs" => "Abs",
            "obliques" => "Obliques",
            "serratus" => "Serratus",
            "erectors" => "Lower back",
            "glute_max" => "Glutes",
            "glute_med" | "tfl" => "Outer hip",
            "rectus_femoris" | "vastus_lateralis" | "vastus_medialis" | "sartorius" => "Quads",
            "adductors" => "Inner thigh",
            "biceps_femoris" | "semitendinosus" => "Hamstrings",
            "calf_gastroc" | "calf_soleus" => "Calves",
            "tibialis" | "peroneals" => "Shins",
            "neck" => "Neck",
            _ => continue,
        };
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

struct Tuned {
    bones: Vec<String>,
    /// exercise number -> [male, female] frames: root position, then one quaternion per bone
    clips: HashMap<u32, [Vec<(V3, Vec<[f32; 4]>)>; 2]>,
}
const TUNED_FPS: f32 = 10.0;

fn parse_tuned(b: &[u8]) -> Option<Tuned> {
    let mut at = 4usize;
    let mut take = |n: usize| {
        let s = b.get(at..at + n)?;
        at += n;
        Some(s)
    };
    if b.get(..4)? != b"MOT1" {
        return None;
    }
    let u32_ = |s: &[u8]| u32::from_le_bytes([s[0], s[1], s[2], s[3]]);
    let nb = u32_(take(4)?) as usize;
    let mut bones = Vec::new();
    for _ in 0..nb {
        let l = take(1)?[0] as usize;
        bones.push(String::from_utf8(take(l)?.to_vec()).ok()?);
    }
    let n = u32_(take(4)?);
    let mut clips = HashMap::new();
    for _ in 0..n {
        let id = u32_(take(4)?);
        let mut one = || -> Option<Vec<(V3, Vec<[f32; 4]>)>> {
            let f = u32_(take(4)?) as usize;
            let mut v = Vec::with_capacity(f);
            for _ in 0..f {
                let r = take(12)?;
                let fl = |i: usize| f32::from_le_bytes([r[i], r[i + 1], r[i + 2], r[i + 3]]);
                let root = v3(fl(0), fl(4), fl(8));
                let q = take(nb * 8)?;
                v.push((root, q.chunks(8).map(|c| std::array::from_fn(|k| i16::from_le_bytes([c[k * 2], c[k * 2 + 1]]) as f32 / 32767.0)).collect()));
            }
            Some(v)
        };
        clips.insert(id, [one()?, one()?]);
    }
    Some(Tuned { bones, clips })
}

/// The view of one exercise; changes when the user turns the figure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
}

pub struct Studio {
    male: Option<Figure>,
    female: Option<Figure>,
    gear: Vec<(String, Mesh)>,
    tuned: Option<Tuned>,
    frames: HashMap<(usize, bool), (V3, f32)>,
    shifts: HashMap<(usize, bool), Vec<f32>>,
}

/// Where in the cycle an exercise is.
pub struct Beat {
    pub a: f32,
    pub t: f32,
    /// True while the hard part is being done.
    pub work: bool,
}

pub fn cycle_len(s: &Spec, tuned_len: f32) -> f32 {
    match s.time {
        Time::Cycle(c) if c > 0.0 => c,
        Time::Cycle(_) => tuned_len,
        Time::Up => 4.2,
        Time::Down => 4.2,
        Time::Stretch => 6.8,
        Time::Hold => 4.0,
    }
}
fn beat(s: &Spec, clock: f32, len: f32) -> Beat {
    let c = clock.rem_euclid(len);
    let ramp = |up: f32, hold: f32, down: f32| {
        if c < up {
            (ease(c / up), true)
        } else if c < up + hold {
            (1.0, true)
        } else if c < up + hold + down {
            (1.0 - ease((c - up - hold) / down), false)
        } else {
            (0.0, false)
        }
    };
    let (a, work) = match s.time {
        Time::Up => ramp(1.2, 0.4, 2.2),
        Time::Down => {
            let (a, w) = ramp(2.0, 0.35, 1.35);
            (a, !w)
        }
        Time::Stretch => ramp(2.1, 2.4, 1.9),
        Time::Hold => (0.5 + 0.5 * (c / len * std::f32::consts::TAU).sin(), true),
        Time::Cycle(_) => {
            let t = c / len;
            (if t < 0.5 { ease(t * 2.0) } else { 1.0 - ease(t * 2.0 - 1.0) }, t < 0.5)
        }
    };
    Beat { a, t: c / len, work }
}

impl Studio {
    /// `load` returns the bytes of a packed file by name.
    pub fn new(load: impl Fn(&str) -> Option<Vec<u8>>) -> Studio {
        Studio {
            male: load("male.fig").and_then(|b| Figure::parse(&b)),
            female: load("female.fig").and_then(|b| Figure::parse(&b)),
            gear: load("gear.eqp").and_then(|b| Mesh::parse_pack(&b)).unwrap_or_default(),
            tuned: load("tuned.mot").and_then(|b| parse_tuned(&b)),
            frames: HashMap::new(),
            shifts: HashMap::new(),
        }
    }
    pub fn ready(&self) -> bool {
        self.male.is_some() && self.female.is_some()
    }

    fn clip_len(&self, s: &Spec) -> f32 {
        match (s.act, &self.tuned) {
            (Act::Tuned(k), Some(t)) => t.clips.get(&k).map_or(4.2, |c| c[0].len() as f32 / TUNED_FPS),
            _ => 4.2,
        }
    }
    pub fn len(&self, s: &Spec) -> f32 {
        cycle_len(s, self.clip_len(s))
    }
    /// Cycle position for a running clock in seconds.
    pub fn beat(&self, s: &Spec, clock: f32) -> Beat {
        beat(s, clock, self.len(s))
    }

    fn pose(&self, r: &mut Rig, s: &Spec, b: &Beat) {
        r.begin();
        match s.act {
            Act::Move(f) => f(r, &s.o, b.a, b.t),
            Act::Pose(p) => floor::pose(r, p, &s.o, b.a, b.t),
            Act::Tuned(k) => {
                let Some(t) = &self.tuned else { return };
                let Some(c) = t.clips.get(&k) else { return };
                let c = &c[usize::from(r.female)];
                let x = b.t * c.len() as f32;
                let (i, j, k) = (x as usize % c.len(), (x as usize + 1) % c.len(), x.fract());
                r.root = c[i].0.lerp(c[j].0, k);
                for (n, name) in t.bones.iter().enumerate() {
                    let (p, q) = (c[i].1[n], c[j].1[n]);
                    let d: f32 = (0..4).map(|m| p[m] * q[m]).sum();
                    let sg = if d < 0.0 { -1.0 } else { 1.0 };
                    let m = M3::from_quat(std::array::from_fn(|m| p[m] + (q[m] * sg - p[m]) * k));
                    if let Some(b) = r.fig.bone(name) {
                        if n == 0 {
                            // stored as the offset of the rotated root bone
                            let h = r.fig.bones[b].head;
                            r.root = r.root + m * h - h;
                        }
                        r.set_raw(b, m);
                    }
                }
                let one = if s.main.contains(":R") && s.main.contains("delt") { [false, true] } else { [true, true] };
                let side_bend = s.main.starts_with("obliques");
                for x in LR {
                    if one[x] && !(side_bend && x == L) {
                        r.close(x, 0.0175);
                        r.dumbbell(x);
                    } else {
                        r.close(x, 0.034);
                    }
                }
            }
        }
        r.solve();
    }

    /// Solves the pose at `clock`, with the hips shifted so the body stays balanced over its feet.
    fn posed<'f>(&'f self, fig: &'f Figure, key: (usize, bool), s: &Spec, b: &Beat) -> Option<Rig<'f>> {
        let mut r = Rig::new(fig, key.1)?;
        if let Some(v) = self.shifts.get(&key) {
            let x = b.t * v.len() as f32;
            let (i, j) = (x as usize % v.len(), (x as usize + 1) % v.len());
            r.shift = v[i] + (v[j] - v[i]) * x.fract();
        }
        if s.staged() {
            // long movements made of stages: average a short stretch of time around this moment
            let mut all = Vec::with_capacity(7);
            let mut items: Vec<V3> = Vec::new();
            for i in 0..7 {
                let t = (b.t + (i as f32 - 3.0) * 0.016).clamp(0.0, 0.9999);
                let a = if t < 0.5 { ease(t * 2.0) } else { 1.0 - ease(t * 2.0 - 1.0) };
                self.pose(&mut r, s, &Beat { a, t, work: b.work });
                all.push(r.snapshot());
                items.resize(r.gear.len(), V3::ZERO);
                for (p, g) in items.iter_mut().zip(&r.gear) {
                    *p += g.1.t * (1.0 / 7.0);
                }
            }
            self.pose(&mut r, s, b);
            r.blend(&all);
            for (p, g) in items.into_iter().zip(&mut r.gear) {
                g.1.t = p;
            }
            return Some(r);
        }
        self.pose(&mut r, s, b);
        Some(r)
    }

    /// Finds camera framing and balance for an exercise once.
    fn prepare(&mut self, id: usize, female: bool, s: &Spec) {
        let key = (id, female);
        if self.frames.contains_key(&key) {
            return;
        }
        let n = 12;
        let len = self.len(s);
        let mut shifts = Vec::new();
        let (mut lo, mut hi) = (v3(9.0, 9.0, 9.0), v3(-9.0, -9.0, -9.0));
        {
            let Some(fig) = (if female { &self.female } else { &self.male }) else { return };
            let Some(mut r) = Rig::new(fig, female) else { return };
            for i in 0..n {
                let b = beat(s, (i as f32 + 0.5) / n as f32 * len, len);
                r.shift = 0.0;
                self.pose(&mut r, s, &b);
                if r.balance {
                    for _ in 0..5 {
                        // keep the weight over the middle of the foot
                        let e = r.lean_error();
                        r.shift = (r.shift - e * 0.8).clamp(-0.30, 0.30);
                        self.pose(&mut r, s, &b);
                    }
                }
                shifts.push(r.shift);
                for p in r.landmarks() {
                    lo = v3(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
                    hi = v3(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
                }
            }
        }
        if lo.z < 0.6 {
            lo.z = lo.z.min(0.0);
        }
        // the samples sit at half steps; resample to whole ones
        let v: Vec<f32> = (0..n).map(|i| (shifts[i] + shifts[(i + n - 1) % n]) * 0.5).collect();
        if v.iter().any(|x| x.abs() > 1e-4) {
            self.shifts.insert(key, v);
        }
        let c = lo.lerp(hi, 0.5);
        let d = hi - lo;
        let size = (d.x * d.x + d.y * d.y).sqrt().max(d.z).max(1.05);
        self.frames.insert(key, (c, size));
    }

    /// Draws one exercise. `lod` 0 is for the large view, 1 for small pictures.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, id: usize, female: bool, s: &Spec, clock: f32, view: View, w: usize, h: usize, ss: usize, lod: usize) -> Option<Vec<u8>> {
        self.prepare(id, female, s);
        let (target, size) = *self.frames.get(&(id, female))?;
        let fig = if female { self.female.as_ref()? } else { self.male.as_ref()? };
        let b = self.beat(s, clock);
        let r = self.posed(fig, (id, female), s, &b)?;
        let fov = 24.0f32;
        let aspect = (w as f32 / h as f32).min(1.0);
        let yaw = view.yaw + s.yaw;
        let dist = size * 0.54 / (fov.to_radians() * 0.5).tan() / aspect.max(0.5) / view.zoom.max(0.2) + 0.25;
        let cam = Camera { target, yaw, pitch: view.pitch, dist, fov };
        let mut c = Canvas3::new(w, h, ss, cam);
        c.floor(0.0);
        let mut style = style(s, female, yaw);
        style.lift = Some((r.head_bone(), 0.8));
        for p in &fig.parts {
            c.skinned(p, lod, &r.xf, &style);
        }
        c.mesh(&r.prop, Xf::ID, 1.15);
        for (n, x) in &r.gear {
            if let Some((_, m)) = self.gear.iter().find(|g| g.0 == *n) {
                c.mesh(m, *x, 1.9);
            }
        }
        Some(c.finish())
    }

    /// Numbers used by the checks: (lowest point of the feet or body, hand-to-handle error, joints finite).
    pub fn audit(&mut self, id: usize, female: bool, s: &Spec) -> Option<Audit> {
        self.prepare(id, female, s);
        let fig = if female { self.female.as_ref()? } else { self.male.as_ref()? };
        let len = self.len(s);
        let mut out = Audit { low: 9.0, knee: 0.0, elbow: 0.0, jump: 0.0, finite: true };
        let mut last: Option<Vec<V3>> = None;
        let n = 40;
        for i in 0..=n {
            let b = beat(s, i as f32 / n as f32 * len * 0.9999, len);
            let r = self.posed(fig, (id, female), s, &b)?;
            let p = r.landmarks();
            for q in &p {
                out.finite &= q.x.is_finite() && q.y.is_finite() && q.z.is_finite();
                out.low = out.low.min(q.z);
            }
            out.knee = out.knee.max(r.flex[L]).max(r.flex[R]);
            for x in LR {
                let (u, f) = (r.elbow(x) - r.shoulder(x), r.wrist(x) - r.elbow(x));
                out.elbow = out.elbow.max(u.unit().dot(f.unit()).clamp(-1.0, 1.0).acos().to_degrees());
            }
            if let Some(l) = &last {
                for (a, b) in l.iter().zip(&p) {
                    out.jump = out.jump.max((*a - *b).len());
                }
            }
            last = Some(p);
        }
        Some(out)
    }
}

pub struct Audit {
    pub low: f32,
    pub knee: f32,
    pub elbow: f32,
    /// Largest joint movement between two neighbouring samples.
    pub jump: f32,
    pub finite: bool,
}

fn style(s: &Spec, female: bool, yaw: f32) -> SkinStyle {
    let mut st = SkinStyle::default();
    let mut on = |list: &str, t: bool| {
        for m in list.split_whitespace() {
            let (n, side) = m.split_once(':').map_or((m, ""), |p| p);
            if let Some(g) = GROUPS.iter().position(|x| *x == n) {
                // the right half of the body is stored as id + 64
                for (k, skip) in [(0, "R"), (64, "L")] {
                    if side != skip {
                        (if t { &mut st.primary } else { &mut st.secondary })[g + k] = 1.0;
                    }
                }
            }
        }
    };
    on(s.main, true);
    on(s.helps, false);
    // one-armed and one-legged work lights the working side only
    let one = match s.act {
        Act::Move(_) if s.o.side == 1 || s.o.side == 2 => s.o.side,
        _ => 0,
    };
    if one != 0 {
        let off = if one == 1 { 64 } else { 0 };
        for g in 1..40 {
            let limb = !matches!(GROUPS[g], "abs" | "erectors" | "obliques" | "neck");
            if limb {
                st.primary[g + off] = 0.0;
                st.secondary[g + off] = 0.0;
            }
        }
    }
    let from_back = (yaw.rem_euclid(360.0) - 180.0).abs() < 75.0;
    let back = ["trap", "lats", "rhomboids", "teres", "infraspinatus", "erectors", "delt_rear"];
    st.hide_hair = female && from_back && back.iter().any(|b| s.main.contains(b) || s.helps.contains(b));
    st
}

/// Everything the app needs to show one exercise.
/// Muscles that only show from behind.
const BEHIND: [&str; 16] = [
    "lats", "teres", "trap_mid", "trap_lower", "rhomboids", "infraspinatus", "delt_rear", "erectors", "glute_max", "biceps_femoris", "semitendinosus", "calf_gastroc", "calf_soleus",
    "triceps_long", "triceps_lateral", "triceps_medial",
];

/// Opens on the side where the main muscle can be seen.
fn face_main_muscle(mut s: catalog::Spec) -> catalog::Spec {
    let first = s.main.split_whitespace().next().unwrap_or("");
    if BEHIND.contains(&first.split(':').next().unwrap_or("")) && s.yaw.abs() < 85.0 {
        s.yaw = if s.yaw < 0.0 { -180.0 - s.yaw } else { 180.0 - s.yaw };
    }
    s
}

pub fn spec_for(id: usize, name: &str, equipment: &str, muscle: &str) -> Spec {
    face_main_muscle({
    spec(id, name, equipment, muscle)
    })
}
