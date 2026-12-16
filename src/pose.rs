//! Finds the joints of one person in a picture: BlazePose (MediaPipe pose landmarker) run with `tract`.
//!
//! A small detector finds the person once; after that each picture is cropped around the joints of
//! the one before, so only the landmark model runs while somebody is in view.
use std::sync::Arc;
use tract_onnx::prelude::*;

/// Upright RGB picture, 3 bytes a pixel.
#[derive(Clone, Default)]
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub rgb: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mark {
    /// Position in the picture, 0 to 1.
    pub x: f32,
    pub y: f32,
    /// Position in metres from the middle of the hips, for angles.
    pub world: [f32; 3],
    pub visible: f32,
}
impl Mark {
    /// Certain enough, and inside the picture.
    pub fn seen(&self) -> bool {
        self.visible > 0.5 && (-0.02..1.02).contains(&self.x) && (-0.02..1.02).contains(&self.y)
    }
}
pub type Pose = [Mark; 33];

/// Square to look at, in pixels: centre, side, and the turn that puts the body upright.
#[derive(Clone, Copy, Debug)]
struct Crop {
    cx: f32,
    cy: f32,
    side: f32,
    turn: f32,
}
impl Crop {
    /// From the middle of the hips and the point that marks size and direction of the body.
    fn of(hip: (f32, f32), tip: (f32, f32)) -> Crop {
        let (dx, dy) = (tip.0 - hip.0, tip.1 - hip.1);
        Crop { cx: hip.0, cy: hip.1, side: 2.5 * dx.hypot(dy), turn: std::f32::consts::FRAC_PI_2 - (-dy).atan2(dx) }
    }
    fn at(&self, u: f32, v: f32) -> (f32, f32) {
        let (s, c) = self.turn.sin_cos();
        let (x, y) = ((u - 0.5) * self.side, (v - 0.5) * self.side);
        (self.cx + x * c - y * s, self.cy + x * s + y * c)
    }
}

type Plan = Arc<TypedRunnableModel>;

pub struct Finder {
    detect: Plan,
    marks: Plan,
    anchors: Vec<(f32, f32)>,
    crop: Option<Crop>,
}

const DET: usize = 224;
const MRK: usize = 256;

fn plan(bytes: &[u8]) -> TractResult<Plan> {
    tract_onnx::onnx().model_for_read(&mut std::io::Cursor::new(bytes))?.into_optimized()?.into_runnable()
}

impl Finder {
    pub fn new(detect: &[u8], marks: &[u8]) -> Option<Finder> {
        // a few cores, so that drawing keeps some for itself
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        tract_linalg::multithread::set_default_executor(tract_linalg::multithread::Executor::multithread((cores / 2).clamp(1, 4)));
        let mut anchors = Vec::with_capacity(2254);
        for (cells, per) in [(28usize, 2), (14, 2), (7, 6)] {
            for y in 0..cells {
                for x in 0..cells {
                    for _ in 0..per {
                        anchors.push(((x as f32 + 0.5) / cells as f32, (y as f32 + 0.5) / cells as f32));
                    }
                }
            }
        }
        Some(Finder { detect: plan(detect).ok()?, marks: plan(marks).ok()?, anchors, crop: None })
    }

    /// Starts again with a fresh look at the whole picture.
    pub fn reset(&mut self) {
        self.crop = None;
    }

    pub fn find(&mut self, p: &Picture) -> Option<Pose> {
        if p.w < 8 || p.h < 8 || p.rgb.len() < p.w * p.h * 3 {
            return None;
        }
        let crop = match self.crop.take() {
            Some(c) => c,
            None => self.person(p)?,
        };
        let (pose, next) = self.read(p, crop)?;
        self.crop = Some(next);
        Some(pose)
    }

    fn person(&self, p: &Picture) -> Option<Crop> {
        let side = p.w.max(p.h) as f32;
        let whole = Crop { cx: p.w as f32 * 0.5, cy: p.h as f32 * 0.5, side, turn: 0.0 };
        let out = self.detect.run(tvec!(sample(p, whole, DET, 2.0, -1.0).into())).ok()?;
        let boxes = out[0].to_plain_array_view::<f32>().ok()?;
        let score = out[1].to_plain_array_view::<f32>().ok()?;
        let (i, s) = score.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1))?;
        // the score is a logit: above 0 means more likely than not
        if *s < 0.0 {
            return None;
        }
        let (ax, ay) = self.anchors[i];
        let kp = |k: usize| whole.at(boxes[[0, i, 4 + k * 2]] / DET as f32 + ax, boxes[[0, i, 5 + k * 2]] / DET as f32 + ay);
        Some(Crop::of(kp(0), kp(1)))
    }

    fn read(&self, p: &Picture, c: Crop) -> Option<(Pose, Crop)> {
        if !(c.side > 8.0 && c.side < 8.0 * p.w.max(p.h) as f32) {
            return None;
        }
        let out = self.marks.run(tvec!(sample(p, c, MRK, 1.0, 0.0).into())).ok()?;
        let m = out[0].to_plain_array_view::<f32>().ok()?;
        let sure = *out[1].to_plain_array_view::<f32>().ok()?.first()?;
        let w = out[2].to_plain_array_view::<f32>().ok()?;
        if sure < 0.5 {
            return None;
        }
        let logit = |x: f32| 1.0 / (1.0 + (-x).exp());
        let at = |i: usize| c.at(m[[0, i * 5]] / MRK as f32, m[[0, i * 5 + 1]] / MRK as f32);
        let mut pose = [Mark::default(); 33];
        for (i, k) in pose.iter_mut().enumerate() {
            let (x, y) = at(i);
            *k = Mark {
                x: x / p.w as f32,
                y: y / p.h as f32,
                world: std::array::from_fn(|j| w[[0, i * 3 + j]]),
                visible: logit(m[[0, i * 5 + 3]]).min(logit(m[[0, i * 5 + 4]])),
            };
        }
        // two extra points say where to look in the next picture
        Some((pose, Crop::of(at(33), at(34))))
    }
}

/// The crop as a `n` x `n` picture for a model, with values `pixel * mul + add` (pixel 0 to 1) and black outside.
fn sample(p: &Picture, c: Crop, n: usize, mul: f32, add: f32) -> Tensor {
    let mut out = vec![0.0f32; 3 * n * n];
    let (a, b) = out.split_at_mut(n * n);
    let (b, d) = b.split_at_mut(n * n);
    let step = c.side / n as f32;
    let (s, k) = c.turn.sin_cos();
    let (x0, y0) = c.at(0.5 / n as f32, 0.5 / n as f32);
    let px = |x: i32, y: i32| -> [f32; 3] {
        if x < 0 || y < 0 || x >= p.w as i32 || y >= p.h as i32 {
            return [0.0; 3];
        }
        let o = (y as usize * p.w + x as usize) * 3;
        [p.rgb[o] as f32, p.rgb[o + 1] as f32, p.rgb[o + 2] as f32]
    };
    for v in 0..n {
        for u in 0..n {
            let (du, dv) = (u as f32 * step, v as f32 * step);
            let (x, y) = (x0 + du * k - dv * s - 0.5, y0 + du * s + dv * k - 0.5);
            let (fx, fy) = (x.floor(), y.floor());
            let (tx, ty) = (x - fx, y - fy);
            let (ix, iy) = (fx as i32, fy as i32);
            let (q00, q10, q01, q11) = (px(ix, iy), px(ix + 1, iy), px(ix, iy + 1), px(ix + 1, iy + 1));
            let o = v * n + u;
            let mix = |j: usize| {
                let t = q00[j] + (q10[j] - q00[j]) * tx;
                let l = q01[j] + (q11[j] - q01[j]) * tx;
                (t + (l - t) * ty) / 255.0 * mul + add
            };
            (a[o], b[o], d[o]) = (mix(0), mix(1), mix(2));
        }
    }
    tract_ndarray::Array4::from_shape_vec((1, 3, n, n), out).expect("sizes match").into()
}

// ---------------------------------------------------------------- repetitions

/// What a new measurement meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    Nothing,
    /// Turned back before the movement was complete.
    Short,
    Rep,
}

/// Counts repetitions from how far into the movement the body is: 0 at the start, 1 at the far end.
#[derive(Clone, Debug)]
pub struct Counter {
    smooth: Option<f32>,
    best: f32,
    reached: bool,
    last: f32,
    pub reps: u32,
}
impl Default for Counter {
    fn default() -> Self {
        Counter { smooth: None, best: 0.0, reached: false, last: -10.0, reps: 0 }
    }
}
pub const FAR: f32 = 0.62;
impl Counter {
    pub fn progress(&self) -> f32 {
        self.smooth.unwrap_or(0.0).clamp(0.0, 1.0)
    }
    /// `now` in seconds.
    pub fn add(&mut self, p: f32, now: f32) -> Step {
        let p = p.clamp(-0.3, 1.3);
        let s = self.smooth.map_or(p, |s| s + (p - s) * 0.55);
        self.smooth = Some(s);
        self.best = self.best.max(s);
        self.reached |= s >= FAR;
        if s > 0.32 {
            return Step::Nothing;
        }
        let mut out = Step::Nothing;
        if self.reached {
            if now - self.last >= 0.55 {
                self.reps += 1;
                self.last = now;
                out = Step::Rep;
            }
        } else if self.best >= 0.42 {
            out = Step::Short;
        }
        self.reached = false;
        self.best = s;
        out
    }
}

/// The joint that shows a repetition of an exercise, from `assets/rep_signals.csv`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Signal {
    /// 1 elbow, 2 knee, 3 hip, 4 shoulder
    pub joint: u8,
    pub start: f32,
    pub end: f32,
    /// The two sides are counted on their own.
    pub apart: bool,
}
impl Signal {
    /// How far each side is into the movement, if its three joints are in view.
    pub fn progress(&self, p: &Pose) -> [Option<f32>; 2] {
        // shoulder, elbow, wrist, hip, knee, ankle of both sides
        const SIDE: [[usize; 6]; 2] = [[11, 13, 15, 23, 25, 27], [12, 14, 16, 24, 26, 28]];
        let three = match self.joint {
            1 => [0, 1, 2],
            2 => [3, 4, 5],
            3 => [0, 3, 4],
            _ => [3, 0, 1],
        };
        std::array::from_fn(|s| {
            let [a, b, c] = three.map(|j| p[SIDE[s][j]]);
            (a.seen() && b.seen() && c.seen()).then(|| (angle(a.world, b.world, c.world) - self.start) / (self.end - self.start))
        })
    }
}

/// Angle at `b` in degrees.
fn angle(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
    let d = |p: [f32; 3]| [p[0] - b[0], p[1] - b[1], p[2] - b[2]];
    let dot = |p: [f32; 3], q: [f32; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    let (u, v) = (d(a), d(c));
    let m = (dot(u, u) * dot(v, v)).sqrt();
    if m < 1e-6 {
        180.0
    } else {
        (dot(u, v) / m).clamp(-1.0, 1.0).acos().to_degrees()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Made-up movement of `n` repetitions; returns (counted, turned back too early).
    fn run(depth: f32, n: u32, sec: f32, fps: f32, noise: f32) -> (u32, u32) {
        let (mut k, mut short, mut seed) = (Counter::default(), 0, 7u32);
        let end = n as f32 * sec;
        let mut t = 0.0;
        while t < end + 0.6 {
            let a = if t < end { 0.5 - 0.5 * (t / sec * std::f32::consts::TAU).cos() } else { 0.0 };
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let r = (seed >> 16) as f32 / 65535.0 * 2.0 - 1.0;
            short += u32::from(k.add(a * depth + r * noise, t) == Step::Short);
            t += 1.0 / fps;
        }
        (k.reps, short)
    }
    #[test]
    fn counts_full_repetitions() {
        assert_eq!(run(1.0, 10, 3.0, 15.0, 0.06), (10, 0));
        assert_eq!(run(1.0, 10, 3.0, 5.0, 0.10), (10, 0));
        assert_eq!(run(1.0, 12, 1.2, 12.0, 0.06), (12, 0));
        assert_eq!(run(0.8, 8, 2.5, 12.0, 0.05), (8, 0));
    }
    #[test]
    fn half_repetitions_are_not_counted() {
        let (reps, short) = run(0.52, 6, 2.5, 12.0, 0.02);
        assert!(reps == 0 && short >= 5, "{reps} {short}");
        assert_eq!(run(0.0, 20, 2.0, 15.0, 0.10), (0, 0));
    }
}
