//! Live speech on the device: runs the Pocket TTS network (multilingual Indic weights) in plain
//! Rust. Text goes in, 24 kHz samples come out; the voice comes from a few seconds of reference.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::*};

pub const RATE: i32 = 24000;
const H: usize = 1024;
const LAYERS: usize = 6;
const HEADS: usize = 16;
const HD: usize = 64;
const CAP: usize = 512;

// ---- a small crew of threads that shares the rows of a matrix ---------------------------------
type Job<'a> = &'a (dyn Fn(usize) + Sync);
struct Crew {
    round: AtomicUsize,
    left: AtomicUsize,
    quit: AtomicBool,
    job: std::cell::UnsafeCell<Option<Job<'static>>>,
}
// The job is only written while every helper waits for the next round.
unsafe impl Sync for Crew {}
impl Crew {
    /// Runs `f` with helpers that stay awake until it returns.
    fn with<R>(n: usize, f: impl FnOnce(&dyn Fn(Job)) -> R) -> R {
        let c = Crew { round: AtomicUsize::new(0), left: AtomicUsize::new(0), quit: AtomicBool::new(false), job: std::cell::UnsafeCell::new(None) };
        struct Quit<'a>(&'a Crew);
        impl Drop for Quit<'_> {
            fn drop(&mut self) {
                self.0.quit.store(true, Release);
            }
        }
        std::thread::scope(|s| {
            let _quit = Quit(&c);
            for me in 1..n {
                let c = &c;
                s.spawn(move || {
                    let mut seen = 0;
                    loop {
                        let mut spins = 0u32;
                        while c.round.load(Acquire) == seen {
                            if c.quit.load(Acquire) {
                                return;
                            }
                            spins += 1;
                            if spins < 3000 {
                                std::hint::spin_loop();
                            } else {
                                std::thread::yield_now();
                            }
                        }
                        seen += 1;
                        // SAFETY: written before `round` moved on, not touched until `left` is zero
                        if let Some(j) = unsafe { *c.job.get() } {
                            j(me);
                        }
                        c.left.fetch_sub(1, AcqRel);
                    }
                });
            }
            f(&|job: Job| {
                if n > 1 {
                    // SAFETY: the job outlives this call, which waits for all helpers
                    unsafe { *c.job.get() = Some(std::mem::transmute::<Job<'_>, Job<'static>>(job)) };
                    c.left.store(n - 1, Release);
                    c.round.fetch_add(1, AcqRel);
                }
                job(0);
                let mut spins = 0u32;
                while c.left.load(Acquire) > 0 {
                    spins += 1;
                    if spins < 20000 {
                        std::hint::spin_loop();
                    } else {
                        std::thread::yield_now();
                    }
                }
            })
        })
    }
}
/// Splits `out` into rows of `w` and fills them with several threads.
fn rows(run: &dyn Fn(Job), n: usize, out: &mut [f32], w: usize, f: impl Fn(usize, &mut [f32]) + Sync) {
    let count = out.len() / w;
    let at = out.as_mut_ptr() as usize;
    run(&|me| {
        let (a, b) = (count * me / n, count * (me + 1) / n);
        for i in a..b {
            // SAFETY: every row belongs to exactly one thread
            f(i, unsafe { std::slice::from_raw_parts_mut((at as *mut f32).add(i * w), w) });
        }
    });
}

// ---- weights ----------------------------------------------------------------------------------
enum Mat {
    Byte { rows: usize, cols: usize, scale: Vec<f32>, at: usize },
    Full { v: Vec<f32> },
}
struct Pack {
    bytes: Vec<u8>,
    m: HashMap<String, Mat>,
}
fn half(b: u16) -> f32 {
    let (s, e, m) = ((b >> 15) as u32, (b >> 10 & 31) as u32, (b & 1023) as u32);
    if e == 0 {
        return (if s == 1 { -1.0 } else { 1.0 }) * m as f32 * 2f32.powi(-24);
    }
    f32::from_bits(s << 31 | (e + 112) << 23 | m << 13)
}
impl Pack {
    fn read(bytes: Vec<u8>) -> Option<Pack> {
        let mut m = HashMap::new();
        // only the byte matrices are kept; the file itself is let go
        let mut kept: Vec<u8> = Vec::with_capacity(bytes.len() * 8 / 5);
        if bytes.get(..4)? != b"RVM1" {
            return None;
        }
        let up = |x: usize| x.div_ceil(4) * 4;
        let f = |b: &[u8]| f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        let mut at = 4;
        while at + 4 <= bytes.len() {
            let (l, kind, dims) = (bytes[at] as usize, bytes[at + 1], bytes[at + 2] as usize);
            let d: Vec<usize> = bytes.get(at + 4..at + 4 + dims * 4)?.chunks(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).collect();
            at += 4 + dims * 4;
            let name = String::from_utf8(bytes.get(at..at + l)?.to_vec()).ok()?;
            at = up(at + l);
            let (r, c) = (d[0], d[1..].iter().product::<usize>());
            let mat = match kind {
                0 => Mat::Full { v: bytes.get(at..at + r * c * 4)?.chunks(4).map(f).collect() },
                1 => Mat::Full { v: bytes.get(at..at + r * c * 2)?.chunks(2).map(|b| half(u16::from_le_bytes([b[0], b[1]]))).collect() },
                3 => {
                    // 4 bits per weight, every 32 of a row share a scale; opened into bytes once so that speaking stays fast
                    let g = c / 32;
                    let (sc, nib) = bytes.get(at..at + r * g * 2 + r * c / 2)?.split_at(r * g * 2);
                    let (start, mut scale) = (kept.len(), Vec::with_capacity(r));
                    for i in 0..r {
                        let k: Vec<f32> = sc[i * g * 2..(i + 1) * g * 2].chunks(2).map(|b| half(u16::from_le_bytes([b[0], b[1]]))).collect();
                        let row = &nib[i * c / 2..(i + 1) * c / 2];
                        let top = row.chunks(16).zip(&k).map(|(b, k)| b.iter().map(|b| ((b & 15) as i32 - 8).abs().max(((b >> 4) as i32 - 8).abs())).max().unwrap_or(0) as f32 * k).fold(1e-9f32, f32::max) / 127.0;
                        for (b, k) in row.chunks(16).zip(&k) {
                            let open: [u8; 16] = std::array::from_fn(|q| ((q as f32 - 8.0) * k / top).round() as i8 as u8);
                            kept.extend(b.iter().flat_map(|b| [open[(b & 15) as usize], open[(b >> 4) as usize]]));
                        }
                        scale.push(top);
                    }
                    Mat::Byte { rows: r, cols: c, scale, at: start }
                }
                4 => {
                    // rows of bytes with one scale each, opened into floats once
                    let body = bytes.get(at + r * 4..at + r * 4 + r * c)?;
                    let k: Vec<f32> = bytes[at..at + r * 4].chunks(4).map(f).collect();
                    Mat::Full { v: body.iter().enumerate().map(|(i, b)| *b as i8 as f32 * k[i / c]).collect() }
                }
                _ => {
                    let start = kept.len();
                    kept.extend_from_slice(bytes.get(at + r * 4..at + r * 4 + r * c)?);
                    Mat::Byte { rows: r, cols: c, scale: bytes[at..at + r * 4].chunks(4).map(f).collect(), at: start }
                }
            };
            at = up(at + match kind {
                0 => r * c * 4,
                1 => r * c * 2,
                3 => r * c / 32 * 2 + r * c / 2,
                _ => r * 4 + r * c,
            });
            m.insert(name, mat);
        }
        Some(Pack { bytes: kept, m })
    }
    fn v(&self, n: &str) -> &[f32] {
        match self.m.get(n) {
            Some(Mat::Full { v, .. }) => v,
            _ => &[],
        }
    }
    fn byte_row(&self, n: &str, i: usize, out: &mut [f32]) {
        if let Some(Mat::Byte { cols, scale, at, rows }) = self.m.get(n) {
            let i = i.min(rows - 1);
            for (o, b) in out.iter_mut().zip(&self.bytes[at + i * cols..]) {
                *o = *b as i8 as f32 * scale[i];
            }
        }
    }
}
/// Product of byte weights with a vector in 12 bits; sums of up to 4096 terms fit.
fn dot_i(a: &[u8], x: &[i16]) -> i32 {
    let mut s = [0i32; 16];
    let (ac, xc) = (a.chunks_exact(16), x.chunks_exact(16));
    for (a, x) in ac.zip(xc) {
        for k in 0..16 {
            s[k] += (a[k] as i8 as i16 as i32) * x[k] as i32;
        }
    }
    s.iter().sum()
}
fn dot_f(a: &[f32], x: &[f32]) -> f32 {
    let mut s = [0f32; 16];
    let n = a.len() / 16 * 16;
    for (a, x) in a.chunks_exact(16).zip(x.chunks_exact(16)) {
        for k in 0..16 {
            s[k] += a[k] * x[k];
        }
    }
    s.iter().sum::<f32>() + a[n..].iter().zip(&x[n..]).map(|(a, b)| a * b).sum::<f32>()
}
struct Cpu<'a> {
    run: &'a dyn Fn(Job),
    n: usize,
}
impl Cpu<'_> {
    fn full(&self, p: &Pack, name: &str, x: &[f32], out: &mut Vec<f32>) {
        let Some(Mat::Byte { rows: r, cols, scale, at }) = p.m.get(name) else { return };
        let top = x.iter().fold(1e-9f32, |m, v| m.max(v.abs()));
        let k = 2047.0 / top;
        let q: Vec<i16> = x.iter().map(|v| (v * k).round() as i16).collect();
        out.clear();
        out.resize(*r, 0.0);
        let bias = p.v(&format!("{name}.bias"));
        let body = |i: usize, o: &mut [f32]| o[0] = dot_i(&p.bytes[at + i * cols..at + (i + 1) * cols], &q) as f32 * scale[i] / k + bias.get(i).copied().unwrap_or(0.0);
        if r * cols < 40_000 {
            for (i, o) in out.iter_mut().enumerate() {
                body(i, std::slice::from_mut(o));
            }
        } else {
            rows(self.run, self.n, out, 1, body);
        }
    }
}
fn norm(x: &[f32], g: &[f32], b: &[f32], eps: f32, out: &mut Vec<f32>) {
    let n = x.len() as f32;
    let m = x.iter().sum::<f32>() / n;
    let k = 1.0 / (x.iter().map(|v| (v - m) * (v - m)).sum::<f32>() / n + eps).sqrt();
    out.clear();
    out.extend(x.iter().enumerate().map(|(i, v)| (v - m) * k * g.get(i).copied().unwrap_or(1.0) + b.get(i).copied().unwrap_or(0.0)));
}
fn gelu(v: &mut [f32]) {
    for x in v {
        let y = (*x * std::f32::consts::FRAC_1_SQRT_2).clamp(-5.5, 5.5);
        let s = y * y;
        let e = y * (((s * 4.571_751e-5 - 0.001_999_602) * s + 0.104_342_22) * s + 1.128_082_8);
        *x *= 0.5 * (e.tanh() + 1.0);
    }
}
fn silu(v: &mut [f32]) {
    v.iter_mut().for_each(|x| *x /= 1.0 + (-*x).exp());
}
fn turn(v: &mut [f32], c: &[f32], s: &[f32]) {
    for i in 0..HD / 2 {
        let (a, b) = (v[i], v[i + HD / 2]);
        v[i] = a * c[i] - b * s[i];
        v[i + HD / 2] = b * c[i] + a * s[i];
    }
}
fn angles(pos: usize) -> (Vec<f32>, Vec<f32>) {
    (0..HD / 2).map(|i| (pos as f64 / 10000f64.powf(i as f64 / 32.0)).sin_cos()).map(|(s, c)| (c as f32, s as f32)).unzip()
}
fn softmax(v: &mut [f32]) {
    let m = v.iter().copied().fold(f32::MIN, f32::max);
    let mut s = 0.0;
    for x in v.iter_mut() {
        *x = (*x - m).exp();
        s += *x;
    }
    v.iter_mut().for_each(|x| *x /= s);
}

// ---- text to tokens ---------------------------------------------------------------------------
struct Words {
    ids: HashMap<String, (u32, f32)>,
}
impl Words {
    fn read(b: &[u8]) -> Option<Words> {
        let n = u32::from_le_bytes(b.get(..4)?.try_into().ok()?);
        let (mut at, mut ids) = (4, HashMap::new());
        for i in 0..n {
            let score = f32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?);
            let (kind, l) = (b[at + 4], b[at + 5] as usize);
            let s = String::from_utf8(b.get(at + 6..at + 6 + l)?.to_vec()).ok()?;
            at += 6 + l;
            if kind == 1 {
                ids.insert(s, (i, score));
            }
        }
        Some(Words { ids })
    }
    fn split(&self, text: &str) -> Vec<usize> {
        let t = format!("\u{2581}{}", text.split_whitespace().collect::<Vec<_>>().join("\u{2581}"));
        let mut p: Vec<String> = t.chars().map(String::from).collect();
        loop {
            let mut best: Option<(f32, usize)> = None;
            for i in 0..p.len().saturating_sub(1) {
                if let Some((_, s)) = self.ids.get(&format!("{}{}", p[i], p[i + 1])) {
                    if best.is_none_or(|b| *s > b.0) {
                        best = Some((*s, i));
                    }
                }
            }
            let Some((_, i)) = best else { break };
            let b = p.remove(i + 1);
            p[i].push_str(&b);
        }
        p.iter().map(|s| self.ids.get(s).map_or(0, |v| v.0 as usize)).collect()
    }
}

// ---- the speaker ------------------------------------------------------------------------------
pub struct Tts {
    gen: Pack,
    dec: Pack,
    words: Words,
    blocks: usize,
    /// keys and values per layer, head and position
    k: Vec<f32>,
    v: Vec<f32>,
    pos: usize,
    /// length of the voice at the start of the cache
    voice: usize,
    seed: u64,
    threads: usize,
}

impl Tts {
    pub fn new(gen: Vec<u8>, dec: Vec<u8>, words: &[u8]) -> Option<Tts> {
        let gen = Pack::read(gen)?;
        let blocks = (0..).take_while(|i| gen.m.contains_key(&format!("b{i}.ada"))).count();
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 8).div_ceil(2);
        let size = LAYERS * HEADS * CAP * HD;
        Some(Tts { gen, dec: Pack::read(dec)?, words: Words::read(words)?, blocks, k: vec![0.0; size], v: vec![0.0; size], pos: 0, voice: 0, seed: 0x9E37_79B9_7F4A_7C15, threads })
    }
    /// Fewer threads while nobody waits for the words: the camera needs the processor then.
    pub fn hurry(&mut self, yes: bool) {
        let n = std::thread::available_parallelism().map_or(2, |n| n.get());
        self.threads = if yes { n.clamp(1, 8).div_ceil(2) } else { n.clamp(1, 2) };
    }
    /// Takes on the voice of a `.voice` file.
    pub fn set_voice(&mut self, file: Vec<u8>) -> Option<()> {
        let p = Pack::read(file)?;
        let c = p.v("cond");
        (c.len() >= H).then_some(())?;
        self.pos = 0;
        let start = self.gen.v("voice_bos").to_vec();
        self.crew(|me, cpu| {
            me.step(cpu, &start, None);
            for f in c.chunks_exact(H).take(CAP / 4) {
                me.step(cpu, f, None);
            }
        });
        self.voice = self.pos;
        Some(())
    }
    fn crew<R>(&mut self, f: impl FnOnce(&mut Tts, &Cpu) -> R) -> R {
        let n = self.threads;
        Crew::with(n, |run| f(self, &Cpu { run, n }))
    }
    /// One token or one frame. With noise it returns the end mark and the next latent.
    fn step(&mut self, cpu: &Cpu, e: &[f32], noise: Option<&[f32]>) -> Option<(f32, Vec<f32>)> {
        let g = &self.gen;
        let (c, s) = angles(self.pos);
        let (mut x, mut n, mut a, mut b) = (e.to_vec(), Vec::new(), Vec::new(), Vec::new());
        for l in 0..LAYERS {
            norm(&x, g.v(&format!("l{l}.n0.g")), g.v(&format!("l{l}.n0.b")), 1e-5, &mut n);
            cpu.full(g, &format!("l{l}.qkv"), &n, &mut a);
            let (q, kv) = a.split_at_mut(H);
            let (k, v) = kv.split_at_mut(H);
            let mut out = vec![0.0; H];
            for h in 0..HEADS {
                let (q, k, v) = (&mut q[h * HD..][..HD], &mut k[h * HD..][..HD], &v[h * HD..][..HD]);
                turn(q, &c, &s);
                turn(k, &c, &s);
                let at = (l * HEADS + h) * CAP * HD;
                self.k[at + self.pos * HD..][..HD].copy_from_slice(k);
                self.v[at + self.pos * HD..][..HD].copy_from_slice(v);
                let mut w: Vec<f32> = self.k[at..at + (self.pos + 1) * HD].chunks_exact(HD).map(|k| dot_f(q, k) * 0.125).collect();
                softmax(&mut w);
                let o = &mut out[h * HD..][..HD];
                for (w, v) in w.iter().zip(self.v[at..].chunks_exact(HD)) {
                    o.iter_mut().zip(v).for_each(|(o, v)| *o += w * v);
                }
            }
            cpu.full(g, &format!("l{l}.out"), &out, &mut b);
            x.iter_mut().zip(&b).for_each(|(x, b)| *x += b);
            norm(&x, g.v(&format!("l{l}.n1.g")), g.v(&format!("l{l}.n1.b")), 1e-5, &mut n);
            cpu.full(g, &format!("l{l}.up"), &n, &mut a);
            gelu(&mut a);
            cpu.full(g, &format!("l{l}.down"), &a, &mut b);
            x.iter_mut().zip(&b).for_each(|(x, b)| *x += b);
        }
        self.pos = (self.pos + 1).min(CAP - 1);
        let noise = noise?;
        norm(&x, g.v("n.g"), g.v("n.b"), 1e-5, &mut n);
        cpu.full(g, "eos", &n, &mut a);
        let end = a[0];
        let (mut c, mut z) = (Vec::new(), Vec::new());
        cpu.full(g, "cond", &n, &mut c);
        silu(&mut c);
        cpu.full(g, "noise", noise, &mut z);
        let w = z.len();
        for i in 0..self.blocks {
            cpu.full(g, &format!("b{i}.ada"), &c, &mut a);
            norm(&z, g.v(&format!("b{i}.n.g")), g.v(&format!("b{i}.n.b")), 1e-6, &mut n);
            n.iter_mut().enumerate().for_each(|(j, v)| *v = *v * (a[w + j] + 1.0) + a[j]);
            cpu.full(g, &format!("b{i}.a"), &n, &mut b);
            silu(&mut b);
            cpu.full(g, &format!("b{i}.b"), &b, &mut n);
            z.iter_mut().enumerate().for_each(|(j, v)| *v += a[2 * w + j] * n[j]);
        }
        cpu.full(g, "fin.ada", &c, &mut a);
        norm(&z, &[], &[], 1e-6, &mut n);
        n.iter_mut().enumerate().for_each(|(j, v)| *v = *v * (a[w + j] + 1.0) + a[j]);
        cpu.full(g, "fin.out", &n, &mut b);
        Some((end, b.iter().zip(noise).map(|(a, b)| a + b).collect()))
    }
    fn noise(&mut self) -> Vec<f32> {
        let mut u = || {
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 7;
            self.seed ^= self.seed << 17;
            (self.seed >> 11) as f32 / (1u64 << 53) as f32
        };
        (0..32).map(|_| (-2.0 * u().max(1e-9).ln()).sqrt() * (u() * std::f32::consts::TAU).cos() * 0.3f32.sqrt()).collect()
    }
    /// Speaks a sentence. `stop` is asked once per frame.
    pub fn say(&mut self, text: &str, seed: u64, stop: &dyn Fn() -> bool) -> Vec<i16> {
        self.seed = 0x9E37_79B9_7F4A_7C15 ^ (seed + 1).wrapping_mul(0xD134_2543_DE82_EF95);
        let mut t = text.trim().to_string();
        if !t.ends_with(['.', '!', '?']) {
            t.push('.');
        }
        if let Some(f) = t.chars().next() {
            t = f.to_uppercase().chain(t.chars().skip(1)).collect();
        }
        let ids = self.words.split(&t);
        let tail = if t.split_whitespace().count() <= 4 { 5 } else { 3 };
        let lat = self.crew(|me, cpu| {
            me.pos = me.voice;
            let mut e = vec![0.0; H];
            for i in ids {
                me.gen.byte_row("emb", i, &mut e);
                me.step(cpu, &e, None);
            }
            let (mut lat, mut end) = (Vec::<f32>::new(), None);
            e.copy_from_slice(me.gen.v("bos_embedding"));
            for f in 0..130 {
                if stop() {
                    return Vec::new();
                }
                let z = me.noise();
                let Some((l, z)) = me.step(cpu, &e, Some(&z)) else { break };
                if end.is_none() && f >= 6 && l > -4.0 {
                    end = Some(f);
                }
                if end.is_some_and(|x| f >= x + tail) {
                    break;
                }
                let p = me.gen.v("proj");
                e.iter_mut().zip(p.chunks_exact(32)).for_each(|(e, p)| *e = dot_f(p, &z));
                lat.extend(z);
            }
            lat
        });
        if lat.is_empty() {
            return Vec::new();
        }
        trim(&self.sound(&lat))
    }
    /// Latents (32 values per 80 ms) to samples.
    fn sound(&mut self, lat: &[f32]) -> Vec<f32> {
        let f = self.crew(|me, cpu| me.features(cpu, lat));
        self.crew(|me, cpu| me.wave(cpu, f))
    }
    fn features(&self, cpu: &Cpu, lat: &[f32]) -> Vec<f32> {
        const C: usize = 512;
        let d = &self.dec;
        // the window starts with one quiet frame, as the network was trained
        let all: Vec<f32> = self.gen.v("neutral_latent").iter().chain(lat).copied().collect();
        let (mu, ad, cv, dw) = (d.v("up.mul"), d.v("up.add"), d.v("up.conv"), d.v("up.dw"));
        let wide: Vec<Vec<f32>> = all.chunks_exact(32).map(|z| { let z: Vec<f32> = (0..32).map(|i| z[i] * mu[i] + ad[i]).collect(); (0..C).map(|c| dot_f(&cv[c * 32..][..32], &z)).collect() }).collect();
        let t = lat.len() / 32 * 16;
        let mut x = vec![0.0; t * C];
        for (i, o) in x.chunks_exact_mut(C).enumerate() {
            // kernel of 32 over frames that stand 16 apart
            let at = i + 16;
            for k in 0..32 {
                let src = at as isize - 31 + k as isize;
                if src >= 0 && src % 16 == 0 {
                    let w = &wide[src as usize / 16];
                    (0..C).for_each(|c| o[c] += w[c] * dw[k * C + c]);
                }
            }
        }
        let turns: Vec<_> = (0..t).map(angles).collect();
        for l in 0..2 {
            let p = |s: &str| d.v(&format!("d{l}.{s}"));
            let (n0g, n0b, n1g, n1b, qkv, fo, up, dn) = (p("n0.g"), p("n0.b"), p("n1.g"), p("n1.b"), p("qkv"), p("out"), p("up"), p("down"));
            let mut a = vec![0.0; t * C * 3];
            rows(cpu.run, cpu.n, &mut a, C * 3, |i, o| {
                let mut n = Vec::new();
                norm(&x[i * C..][..C], n0g, n0b, 1e-5, &mut n);
                o.iter_mut().zip(qkv.chunks_exact(C)).for_each(|(o, r)| *o = dot_f(r, &n));
                for h in 0..16 {
                    turn(&mut o[h * HD..][..HD], &turns[i].0, &turns[i].1);
                }
            });
            let mut y = vec![0.0; t * C];
            rows(cpu.run, cpu.n, &mut y, C, |i, o| {
                let mut m = vec![0.0; C];
                let from = (i + 1).saturating_sub(250);
                for h in 0..8 {
                    let q = &a[i * C * 3 + h * HD..][..HD];
                    let mut w: Vec<f32> = (from..=i).map(|j| dot_f(q, &a[j * C * 3 + C + h * HD..][..HD]) * 0.125).collect();
                    softmax(&mut w);
                    for (w, j) in w.iter().zip(from..=i) {
                        let v = &a[j * C * 3 + 2 * C + h * HD..][..HD];
                        m[h * HD..][..HD].iter_mut().zip(v).for_each(|(m, v)| *m += w * v);
                    }
                }
                let x0 = &x[i * C..][..C];
                o.iter_mut().enumerate().for_each(|(c, o)| *o = x0[c] + dot_f(&fo[c * C..][..C], &m));
                let mut n = Vec::new();
                norm(o, n1g, n1b, 1e-5, &mut n);
                let mut u: Vec<f32> = up.chunks_exact(C).map(|r| dot_f(r, &n)).collect();
                gelu(&mut u);
                o.iter_mut().zip(dn.chunks_exact(C * 4)).for_each(|(o, r)| *o += dot_f(r, &u));
            });
            x = y;
        }
        x
    }
    fn wave(&self, cpu: &Cpu, x: Vec<f32>) -> Vec<f32> {
        let elu = |v: &mut [f32]| v.iter_mut().for_each(|x| if *x < 0.0 { *x = x.exp() - 1.0 });
        // causal convolution; time comes first, so a window is one piece of memory
        let conv = |x: &[f32], i: usize, cin: usize, k: usize| {
            let (w, b) = (self.dec.v(&format!("w{i}")), self.dec.v(&format!("w{i}.bias")));
            let t = x.len() / cin;
            let mut p = vec![0.0; (k - 1) * cin];
            p.extend_from_slice(x);
            let mut o = vec![0.0; t * b.len()];
            rows(cpu.run, cpu.n, &mut o, b.len(), |i, o| {
                let z = &p[i * cin..][..k * cin];
                o.iter_mut().enumerate().for_each(|(c, o)| *o = dot_f(&w[c * k * cin..][..k * cin], z) + b[c]);
            });
            o
        };
        let grow = |x: &[f32], i: usize, cin: usize, s: usize| {
            let (w, b, k) = (self.dec.v(&format!("w{i}")), self.dec.v(&format!("w{i}.bias")), 2 * s);
            let t = x.len() / cin * s;
            let mut o = vec![0.0; t * b.len()];
            rows(cpu.run, cpu.n, &mut o, b.len(), |i, o| {
                o.copy_from_slice(b);
                for j in 0..k {
                    let src = i as isize - (k as isize - 1) + j as isize;
                    if src >= 0 && src as usize % s == 0 {
                        let z = &x[src as usize / s * cin..][..cin];
                        o.iter_mut().enumerate().for_each(|(c, o)| *o += dot_f(&w[(c * k + j) * cin..][..cin], z));
                    }
                }
            });
            o
        };
        let mut x = conv(&x, 0, 512, 7);
        let (mut c, mut i) = (512, 1);
        for s in [6, 5, 4] {
            elu(&mut x);
            x = grow(&x, i, c, s);
            c /= 2;
            let mut y = x.clone();
            elu(&mut y);
            y = conv(&y, i + 1, c, 3);
            elu(&mut y);
            y = conv(&y, i + 2, c / 2, 1);
            x.iter_mut().zip(&y).for_each(|(x, y)| *x += y);
            i += 3;
        }
        elu(&mut x);
        conv(&x, i, c, 3)
    }
}
/// Cuts the silence, softens both ends and sets one loudness for everything that is said.
fn trim(x: &[f32]) -> Vec<i16> {
    let top = x.iter().fold(0f32, |m, v| m.max(v.abs()));
    let loud: Vec<bool> = x.chunks(240).map(|c| (c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).sqrt() > (top * 0.035).max(0.004)).collect();
    let (Some(a), Some(b)) = (loud.iter().position(|l| *l), loud.iter().rposition(|l| *l)) else { return Vec::new() };
    let s = &x[(a * 240).saturating_sub(480)..((b + 1) * 240 + 1400).min(x.len())];
    let n = s.len();
    s.iter().enumerate().map(|(i, v)| (v / top * 0.89 * (i as f32 / 120.0).min(1.0) * ((n - i) as f32 / 900.0).min(1.0) * 32767.0) as i16).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Compares with the original network: set `VOICE_MODEL` to the folder of the exported files.
    #[test]
    fn matches_the_original_network() {
        let Ok(dir) = std::env::var("VOICE_MODEL") else { return };
        let read = |n: &str| std::fs::read(format!("{dir}/{n}")).unwrap();
        let mut t = Tts::new(read("voice_gen.bin"), read("voice_dec.bin"), &read("voice_tok.bin")).unwrap();
        assert_eq!(t.words.split("Rest up for ninety seconds."), [1720, 1046, 922, 462, 210, 22, 397, 3671, 645, 2631, 55, 3587, 3578]);
        assert_eq!(t.words.split("அடுத்தது பெஞ்ச் பிரஸ். மூன்று செட், பத்து முறை."), [78, 1318, 121, 831, 822, 3563, 1098, 509, 3578, 1470, 1433, 475, 541, 3596, 21, 296, 373, 1412, 3578]);
        let c: Vec<f32> = read("check.f32").chunks(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        let far = |a: &[f32], b: &[f32]| (a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>() / b.iter().map(|b| b * b).sum::<f32>()).sqrt();
        let voice = Pack::read(read("siren_en.voice")).unwrap();
        let start = t.gen.v("voice_bos").to_vec();
        let z = vec![0.0; 32];
        let out = t.crew(|t, cpu| [start.as_slice(), &voice.v("cond")[..H], &voice.v("cond")[H..2 * H]].map(|e| t.step(cpu, e, Some(&z)).unwrap()));
        for (i, o) in out.iter().enumerate() {
            let want = &c[i * 33..][..33];
            println!("step {i}: end {:.3} / {:.3}, latent off by {:.4}", o.0, want[0], far(&o.1, &want[1..]));
            assert!((o.0 - want[0]).abs() < 0.5 && far(&o.1, &want[1..]) < 0.08);
        }
        let (lat, rest) = c[99..].split_at(160);
        let (feat, wave) = rest.split_at(80 * 512);
        let f = t.crew(|t, cpu| t.features(cpu, lat));
        println!("features off by {:.5}", far(&f, feat));
        assert!(far(&f, feat) < 0.01);
        let w = t.crew(|t, cpu| t.wave(cpu, f));
        println!("sound off by {:.5}", far(&w, wave));
        assert!(far(&w, wave) < 0.01);
    }
}
