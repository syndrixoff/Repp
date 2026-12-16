//! Live camera for a set: pictures come in on one thread, joints are found on another, and the
//! screen only reads the newest of both. Pictures stay in memory; nothing is stored or sent.
use crate::pose::{Counter, Finder, Picture, Pose, Signal, Step, FAR};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CamState {
    Starting = 0,
    Live = 1,
    /// The user did not allow the camera.
    Refused = 2,
    Missing = 3,
}

/// Part of the picture that is shown, as fractions of the whole: left, top, width, height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
/// The largest middle part of a `w` x `h` picture with the given shape (width / height).
pub fn cut(w: usize, h: usize, shape: f32) -> Cut {
    let have = w as f32 / h as f32;
    if have > shape {
        let k = shape / have;
        Cut { x: (1.0 - k) * 0.5, y: 0.0, w: k, h: 1.0 }
    } else {
        let k = have / shape;
        Cut { x: 0.0, y: (1.0 - k) * 0.5, w: 1.0, h: k }
    }
}

#[derive(Clone)]
pub struct Shot {
    pub w: u32,
    pub h: u32,
    pub rgba: Arc<[u8]>,
    pub cut: Cut,
}

/// Pictures kept, a quarter of a second at 30 a second.
const KEEP: usize = 9;

#[derive(Default)]
pub struct Shared {
    pub on: AtomicBool,
    pub back: AtomicBool,
    /// Wanted shape of the shown part, in thousandths.
    shape: AtomicU32,
    state: AtomicI32,
    /// The last pictures with their numbers. The one that is shown is as old as the joints are, so
    /// that the lines lie on the body.
    shots: Mutex<std::collections::VecDeque<(u64, Shot)>>,
    /// How many pictures the joints are behind, in hundredths.
    behind: AtomicU64,
    next: Mutex<Option<(u64, Arc<Picture>)>>,
    wake: Condvar,
    /// Newest answer: `Some(None)` means nobody was seen.
    found: Mutex<Option<Option<Pose>>>,
    /// 0 loading, 1 ready, 2 not possible on this phone
    model: AtomicI32,
    count: AtomicU64,
}

impl Shared {
    pub fn set_state(&self, s: CamState) {
        self.state.store(s as i32, SeqCst);
        crate::wake();
    }
    /// A new upright picture from the camera.
    pub fn push(&self, p: Picture) {
        let c = cut(p.w, p.h, self.shape.load(SeqCst).max(300) as f32 / 1000.0);
        let (x0, y0) = ((c.x * p.w as f32) as usize, (c.y * p.h as f32) as usize);
        let (w, h) = (((c.w * p.w as f32) as usize).clamp(1, p.w - x0), ((c.h * p.h as f32) as usize).clamp(1, p.h - y0));
        let mut rgba = Vec::with_capacity(w * h * 4);
        for y in y0..y0 + h {
            for q in p.rgb[(y * p.w + x0) * 3..(y * p.w + x0 + w) * 3].chunks_exact(3) {
                rgba.extend_from_slice(&[q[0], q[1], q[2], 255]);
            }
        }
        let n = self.count.fetch_add(1, SeqCst) + 1;
        {
            let mut g = self.shots.lock().unwrap();
            g.push_back((n, Shot { w: w as u32, h: h as u32, rgba: rgba.into(), cut: c }));
            while g.len() > KEEP {
                g.pop_front();
            }
        }
        self.state.store(CamState::Live as i32, SeqCst);
        *self.next.lock().unwrap() = Some((n, Arc::new(p)));
        self.wake.notify_one();
        crate::wake();
    }
}

#[derive(Default)]
pub struct Live {
    pub shared: Arc<Shared>,
    finder: bool,
    #[cfg(target_os = "android")]
    camera: Option<std::thread::JoinHandle<()>>,
}

impl Live {
    pub fn state(&self) -> CamState {
        match self.shared.state.load(SeqCst) {
            1 => CamState::Live,
            2 => CamState::Refused,
            3 => CamState::Missing,
            _ => CamState::Starting,
        }
    }
    pub fn running(&self) -> bool {
        self.shared.on.load(SeqCst)
    }
    pub fn model_failed(&self) -> bool {
        self.shared.model.load(SeqCst) == 2
    }
    pub fn model_ready(&self) -> bool {
        self.shared.model.load(SeqCst) == 1
    }
    pub fn shape(&self, width_by_height: f32) {
        self.shared.shape.store((width_by_height * 1000.0) as u32, SeqCst);
    }
    pub fn shot(&self) -> Option<Shot> {
        let g = self.shared.shots.lock().unwrap();
        let behind = (self.shared.behind.load(SeqCst) as usize + 50) / 100;
        g.get(g.len().saturating_sub(1 + behind)).map(|s| s.1.clone())
    }
    /// The newest answer of the pose finder, once.
    pub fn take_pose(&self) -> Option<Option<Pose>> {
        self.shared.found.lock().unwrap().take()
    }

    /// Loads the models on a thread of their own, so the picture shows at once.
    pub fn load_models(&mut self, load: impl Fn(&str) -> Option<Vec<u8>>) {
        if self.finder {
            return;
        }
        self.finder = true;
        let (a, b) = (load("models/pose_detect.onnx"), load("models/pose_marks.onnx"));
        let s = self.shared.clone();
        let _ = std::thread::Builder::new().name("pose".into()).stack_size(8 << 20).spawn(move || {
            let f = match (a, b) {
                (Some(a), Some(b)) => Finder::new(&a, &b),
                _ => None,
            };
            let Some(mut f) = f else {
                s.model.store(2, SeqCst);
                return;
            };
            s.model.store(1, SeqCst);
            let (mut took, mut done) = (0.0f32, 0u32);
            loop {
                let pic = {
                    let mut g = s.next.lock().unwrap();
                    while g.is_none() {
                        g = s.wake.wait(g).unwrap();
                    }
                    g.take()
                };
                let Some((n, pic)) = pic else { continue };
                if !s.on.load(SeqCst) {
                    f.reset();
                    continue;
                }
                let t = std::time::Instant::now();
                let r = f.find(&pic);
                took = took * 0.8 + t.elapsed().as_secs_f32() * 200.0;
                done += 1;
                if done % 20 == 0 {
                    println!("pose: {took:.0} ms, {} pictures behind", s.behind.load(SeqCst) / 100);
                }
                let late = (s.count.load(SeqCst).saturating_sub(n)).min(KEEP as u64 - 1) * 100;
                s.behind.store((s.behind.load(SeqCst) * 3 + late) / 4, SeqCst);
                *s.found.lock().unwrap() = Some(r);
                crate::wake();
            }
        });
    }

    pub fn start(&mut self, back: bool) {
        if self.running() && self.shared.back.load(SeqCst) == back {
            return;
        }
        self.stop();
        self.shared.back.store(back, SeqCst);
        self.shared.on.store(true, SeqCst);
        self.shared.state.store(CamState::Starting as i32, SeqCst);
        #[cfg(target_os = "android")]
        {
            let s = self.shared.clone();
            self.camera = std::thread::Builder::new().name("camera".into()).spawn(move || camera::run(&s)).ok();
        }
    }
    pub fn stop(&mut self) {
        if !self.shared.on.swap(false, SeqCst) {
            return;
        }
        #[cfg(target_os = "android")]
        if let Some(t) = self.camera.take() {
            let _ = t.join();
        }
        self.shared.shots.lock().unwrap().clear();
        self.shared.behind.store(0, SeqCst);
        *self.shared.found.lock().unwrap() = None;
    }
}
impl Drop for Live {
    fn drop(&mut self) {
        self.stop();
    }
}

// ---------------------------------------------------------------- one set

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Say {
    Count(u32),
    Done,
    Further,
    StepBack,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    GetIn,
    ShowLegs,
    ShowArms,
    Further,
}

/// Counting for one set of one exercise.
#[derive(Clone, Default)]
pub struct Set {
    pub signal: Option<Signal>,
    sides: [Counter; 2],
    pub pose: Option<Pose>,
    lost: Option<f32>,
    asked: bool,
    short_at: f32,
    cue_at: f32,
    pub hint: Option<Hint>,
    /// When the last repetition was counted.
    pub rep_at: f32,
}
impl Set {
    pub fn new(signal: Option<Signal>) -> Set {
        Set { signal, short_at: -99.0, cue_at: -99.0, rep_at: -99.0, ..Default::default() }
    }
    pub fn reps(&self) -> u32 {
        self.sides[0].reps + self.sides[1].reps
    }
    pub fn progress(&self) -> f32 {
        self.sides[0].progress().max(self.sides[1].progress())
    }
    pub fn deep(&self) -> bool {
        self.signal.is_some() && self.progress() >= FAR
    }
    /// Takes the newest answer; `now` in seconds. Returns what to say.
    pub fn update(&mut self, pose: Option<Pose>, target: u32, now: f32) -> Option<Say> {
        self.pose = pose;
        let Some(sig) = self.signal else {
            self.hint = None;
            if pose.is_none() {
                return self.missing(now, Hint::GetIn);
            }
            self.lost = None;
            return None;
        };
        let Some(p) = pose else { return self.missing(now, Hint::GetIn) };
        let side = sig.progress(&p);
        let step = match (side, sig.apart) {
            ([None, None], _) => return self.missing(now, if matches!(sig.joint, 2 | 3) { Hint::ShowLegs } else { Hint::ShowArms }),
            ([a, b], true) => {
                let x = a.map_or(Step::Nothing, |a| self.sides[0].add(a, now));
                x.max(b.map_or(Step::Nothing, |b| self.sides[1].add(b, now)))
            }
            ([Some(a), Some(b)], false) => self.sides[0].add((a + b) * 0.5, now),
            ([a, b], false) => self.sides[0].add(a.or(b).unwrap_or(0.0), now),
        };
        self.lost = None;
        self.asked = false;
        if step == Step::Short {
            self.short_at = now;
        }
        self.hint = (now - self.short_at < 1.8 && step != Step::Rep).then_some(Hint::Further);
        match step {
            Step::Rep => {
                self.short_at = -99.0;
                self.rep_at = now;
                let n = self.reps();
                Some(if n == target { Say::Done } else { Say::Count(n) })
            }
            Step::Short if now - self.cue_at > 6.0 => {
                self.cue_at = now;
                Some(Say::Further)
            }
            _ => None,
        }
    }
    fn missing(&mut self, now: f32, hint: Hint) -> Option<Say> {
        let since = *self.lost.get_or_insert(now);
        if now - since > 0.9 {
            self.hint = Some(hint);
        }
        if now - since > 2.5 && !self.asked && self.signal.is_some() {
            self.asked = true;
            return Some(Say::StepBack);
        }
        None
    }
}

/// Camera picture (YUV, as it leaves the sensor) to an upright RGB picture; `mirror` as in a mirror.
#[allow(clippy::too_many_arguments)]
pub fn upright(y: &[u8], u: &[u8], v: &[u8], w: usize, h: usize, ys: usize, cs: usize, cp: usize, turn: i32, mirror: bool) -> Picture {
    let side = turn.rem_euclid(180) == 90;
    let (ow, oh) = if side { (h, w) } else { (w, h) };
    let mut rgb = vec![0u8; ow * oh * 3];
    for oy in 0..oh {
        for ox in 0..ow {
            let x = if mirror { ow - 1 - ox } else { ox };
            let (sx, sy) = match turn.rem_euclid(360) {
                90 => (oy, h - 1 - x),
                180 => (w - 1 - x, h - 1 - oy),
                270 => (w - 1 - oy, x),
                _ => (x, oy),
            };
            let c = (sy >> 1) * cs + (sx >> 1) * cp;
            let (l, b, r) = (y[sy * ys + sx] as i32, u[c] as i32 - 128, v[c] as i32 - 128);
            let o = (oy * ow + ox) * 3;
            rgb[o] = (l + ((1436 * r) >> 10)).clamp(0, 255) as u8;
            rgb[o + 1] = (l - ((352 * b + 731 * r) >> 10)).clamp(0, 255) as u8;
            rgb[o + 2] = (l + ((1814 * b) >> 10)).clamp(0, 255) as u8;
        }
    }
    Picture { w: ow, h: oh, rgb }
}

/// Android's camera, straight from Rust (NDK camera2).
#[cfg(target_os = "android")]
mod camera {
    use super::{upright, CamState, Shared};
    use std::ffi::{c_char, c_int, c_void};
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use std::time::{Duration, Instant};

    type P = *mut c_void;
    #[repr(C)]
    struct IdList {
        n: c_int,
        ids: *const *const c_char,
    }
    #[repr(C)]
    struct Entry {
        tag: u32,
        kind: u8,
        count: u32,
        data: *const c_void,
    }
    #[repr(C)]
    struct DeviceCalls {
        ctx: P,
        lost: extern "C" fn(P, P),
        error: extern "C" fn(P, P, c_int),
    }
    #[repr(C)]
    struct SessionCalls {
        ctx: P,
        closed: extern "C" fn(P, P),
        ready: extern "C" fn(P, P),
        active: extern "C" fn(P, P),
    }
    #[link(name = "camera2ndk")]
    extern "C" {
        fn ACameraManager_create() -> P;
        fn ACameraManager_delete(m: P);
        fn ACameraManager_getCameraIdList(m: P, l: *mut *mut IdList) -> c_int;
        fn ACameraManager_deleteCameraIdList(l: *mut IdList);
        fn ACameraManager_getCameraCharacteristics(m: P, id: *const c_char, c: *mut P) -> c_int;
        fn ACameraMetadata_getConstEntry(c: P, tag: u32, e: *mut Entry) -> c_int;
        fn ACameraMetadata_free(c: P);
        fn ACameraManager_openCamera(m: P, id: *const c_char, calls: *const DeviceCalls, d: *mut P) -> c_int;
        fn ACameraDevice_close(d: P) -> c_int;
        fn ACameraDevice_createCaptureRequest(d: P, template: c_int, r: *mut P) -> c_int;
        fn ACaptureRequest_setEntry_u8(r: P, tag: u32, n: u32, v: *const u8) -> c_int;
        fn ACaptureRequest_addTarget(r: P, t: P) -> c_int;
        fn ACaptureRequest_free(r: P);
        fn ACameraOutputTarget_create(win: P, t: *mut P) -> c_int;
        fn ACameraOutputTarget_free(t: P);
        fn ACaptureSessionOutput_create(win: P, o: *mut P) -> c_int;
        fn ACaptureSessionOutput_free(o: P);
        fn ACaptureSessionOutputContainer_create(c: *mut P) -> c_int;
        fn ACaptureSessionOutputContainer_free(c: P);
        fn ACaptureSessionOutputContainer_add(c: P, o: P) -> c_int;
        fn ACameraDevice_createCaptureSession(d: P, c: P, calls: *const SessionCalls, s: *mut P) -> c_int;
        fn ACameraCaptureSession_setRepeatingRequest(s: P, calls: P, n: c_int, r: *mut P, seq: *mut c_int) -> c_int;
        fn ACameraCaptureSession_stopRepeating(s: P) -> c_int;
        fn ACameraCaptureSession_close(s: P);
    }
    #[link(name = "mediandk")]
    extern "C" {
        fn AImageReader_new(w: i32, h: i32, format: i32, max: i32, r: *mut P) -> c_int;
        fn AImageReader_delete(r: P);
        fn AImageReader_getWindow(r: P, w: *mut P) -> c_int;
        fn AImageReader_acquireLatestImage(r: P, i: *mut P) -> c_int;
        fn AImage_delete(i: P);
        fn AImage_getWidth(i: P, v: *mut i32) -> c_int;
        fn AImage_getHeight(i: P, v: *mut i32) -> c_int;
        fn AImage_getPlaneRowStride(i: P, p: c_int, v: *mut i32) -> c_int;
        fn AImage_getPlanePixelStride(i: P, p: c_int, v: *mut i32) -> c_int;
        fn AImage_getPlaneData(i: P, p: c_int, d: *mut *mut u8, n: *mut c_int) -> c_int;
    }
    const FACING: u32 = (8 << 16) + 5;
    const TURN: u32 = (14 << 16) + 14;
    const SIZES: u32 = (13 << 16) + 10;
    const FOCUS: u32 = (1 << 16) + 7;
    const YUV: i32 = 35;

    extern "C" fn lost(ctx: P, _: P) {
        unsafe { (*(ctx as *const AtomicBool)).store(true, SeqCst) };
    }
    extern "C" fn error(ctx: P, _: P, _: c_int) {
        unsafe { (*(ctx as *const AtomicBool)).store(true, SeqCst) };
    }
    extern "C" fn nothing(_: P, _: P) {}

    /// Runs until the camera is switched off. Another app may hold the camera for a moment, so it tries a few times.
    pub fn run(s: &Shared) {
        let mut tries = 0;
        while s.on.load(SeqCst) {
            let t = Instant::now();
            let worked = unsafe { session(s) };
            if !s.on.load(SeqCst) {
                return;
            }
            tries = if worked && t.elapsed() > Duration::from_secs(5) { 0 } else { tries + 1 };
            if tries > 4 {
                s.set_state(CamState::Missing);
                return;
            }
            for _ in 0..9 {
                if !s.on.load(SeqCst) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }

    unsafe fn number(c: P, tag: u32) -> Option<i64> {
        let mut e = Entry { tag: 0, kind: 0, count: 0, data: null() };
        if ACameraMetadata_getConstEntry(c, tag, &mut e) != 0 || e.count == 0 {
            return None;
        }
        Some(if e.kind == 0 { *(e.data as *const u8) as i64 } else { *(e.data as *const i32) as i64 })
    }
    /// Smallest 4:3 size at least 480 high; 640 x 480 exists on every phone.
    unsafe fn size(c: P) -> (i32, i32) {
        let mut e = Entry { tag: 0, kind: 0, count: 0, data: null() };
        let mut best = (640, 480);
        if ACameraMetadata_getConstEntry(c, SIZES, &mut e) == 0 && !e.data.is_null() {
            let all = std::slice::from_raw_parts(e.data as *const i32, e.count as usize);
            if let Some(q) = all.chunks_exact(4).filter(|q| q[0] == YUV && q[3] == 0 && q[2] >= 480 && q[1] * 3 == q[2] * 4).min_by_key(|q| q[1]) {
                best = (q[1], q[2]);
            }
        }
        best
    }

    unsafe fn session(s: &Shared) -> bool {
        let m = ACameraManager_create();
        let mut list: *mut IdList = null_mut();
        if m.is_null() || ACameraManager_getCameraIdList(m, &mut list) != 0 || list.is_null() {
            return false;
        }
        let want = if s.back.load(SeqCst) { 1 } else { 0 };
        let mut pick: Option<(*const c_char, bool, i32, (i32, i32))> = None;
        for i in 0..(*list).n as usize {
            let id = *(*list).ids.add(i);
            let mut c: P = null_mut();
            if ACameraManager_getCameraCharacteristics(m, id, &mut c) != 0 {
                continue;
            }
            let face = number(c, FACING).unwrap_or(1);
            if pick.is_none() || face == want {
                pick = Some((id, face == 0, number(c, TURN).unwrap_or(90) as i32, size(c)));
            }
            ACameraMetadata_free(c);
            if face == want {
                break;
            }
        }
        let mut worked = false;
        if let Some((id, front, turn, (w, h))) = pick {
            let gone = AtomicBool::new(false);
            let calls = DeviceCalls { ctx: &gone as *const _ as P, lost, error };
            let quiet = SessionCalls { ctx: null_mut(), closed: nothing, ready: nothing, active: nothing };
            let (mut dev, mut reader, mut win): (P, P, P) = (null_mut(), null_mut(), null_mut());
            if AImageReader_new(w, h, YUV, 3, &mut reader) == 0 && AImageReader_getWindow(reader, &mut win) == 0 && ACameraManager_openCamera(m, id, &calls, &mut dev) == 0 {
                let (mut req, mut tgt, mut out, mut set, mut ses): (P, P, P, P, P) = (null_mut(), null_mut(), null_mut(), null_mut(), null_mut());
                let ok = ACameraDevice_createCaptureRequest(dev, 1, &mut req) == 0
                    && ACameraOutputTarget_create(win, &mut tgt) == 0
                    && ACaptureRequest_addTarget(req, tgt) == 0
                    && ACaptureSessionOutput_create(win, &mut out) == 0
                    && ACaptureSessionOutputContainer_create(&mut set) == 0
                    && ACaptureSessionOutputContainer_add(set, out) == 0
                    && ACameraDevice_createCaptureSession(dev, set, &quiet, &mut ses) == 0;
                if ok {
                    // keep the person sharp while they move
                    ACaptureRequest_setEntry_u8(req, FOCUS, 1, &3);
                    if ACameraCaptureSession_setRepeatingRequest(ses, null_mut(), 1, &mut req, null_mut()) == 0 {
                        while s.on.load(SeqCst) && !gone.load(SeqCst) {
                            let mut img: P = null_mut();
                            if AImageReader_acquireLatestImage(reader, &mut img) == 0 && !img.is_null() {
                                if let Some(p) = picture(img, turn, front) {
                                    s.push(p);
                                    worked = true;
                                }
                                AImage_delete(img);
                            } else {
                                std::thread::sleep(Duration::from_millis(6));
                            }
                        }
                        if !gone.load(SeqCst) {
                            ACameraCaptureSession_stopRepeating(ses);
                        }
                    }
                }
                if !ses.is_null() {
                    ACameraCaptureSession_close(ses);
                }
                ACameraDevice_close(dev);
                for (p, f) in [(req, ACaptureRequest_free as unsafe extern "C" fn(P)), (tgt, ACameraOutputTarget_free), (set, ACaptureSessionOutputContainer_free), (out, ACaptureSessionOutput_free)] {
                    if !p.is_null() {
                        f(p);
                    }
                }
            }
            if !reader.is_null() {
                AImageReader_delete(reader);
            }
        }
        ACameraManager_deleteCameraIdList(list);
        ACameraManager_delete(m);
        worked
    }

    unsafe fn picture(img: P, turn: i32, front: bool) -> Option<crate::pose::Picture> {
        let (mut w, mut h) = (0, 0);
        AImage_getWidth(img, &mut w);
        AImage_getHeight(img, &mut h);
        let plane = |p: c_int| -> Option<(&[u8], usize, usize)> {
            let (mut row, mut px, mut n, mut d) = (0, 1, 0, null_mut());
            if AImage_getPlaneRowStride(img, p, &mut row) != 0 || AImage_getPlanePixelStride(img, p, &mut px) != 0 || AImage_getPlaneData(img, p, &mut d, &mut n) != 0 || d.is_null() {
                return None;
            }
            Some((std::slice::from_raw_parts(d, n as usize), row as usize, px as usize))
        };
        let ((y, ys, _), (u, cs, cp), (v, _, _)) = (plane(0)?, plane(1)?, plane(2)?);
        let (w, h) = (w as usize, h as usize);
        if w == 0 || h == 0 || y.len() < (h - 1) * ys + w || u.len().min(v.len()) < (h / 2 - 1) * cs + (w / 2 - 1) * cp + 1 {
            return None;
        }
        Some(upright(y, u, v, w, h, ys, cs, cp, turn, front))
    }
}
