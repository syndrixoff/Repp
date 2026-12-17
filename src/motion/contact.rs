//! Contact check for the `sheet touch` tool: how deep the body goes into the equipment, and how far closed
//! hands and standing feet stay away from what they should touch.
use super::{beat, Studio};
use crate::motion::catalog::Spec;
use std::collections::HashMap;
use min_engine::render_3d::{v3, Figure, Mesh, Xf, M3, V3};

const N: usize = 44;

/// Cells of a mesh, each knowing the way to the nearest surface.
pub struct Grid {
    lo: V3,
    step: V3,
    inside: Vec<bool>,
    near: Vec<V3>,
    /// Direction of the surface at that point.
    face: Vec<V3>,
}
fn inverse(m: M3) -> M3 {
    let (a, b, c) = (m.1.cross(m.2), m.2.cross(m.0), m.0.cross(m.1));
    let d = 1.0 / m.0.dot(a);
    M3(a * d, b * d, c * d).t()
}
impl Grid {
    pub fn new(m: &Mesh) -> Grid {
        let (mut lo, mut hi) = (v3(9.0, 9.0, 9.0), v3(-9.0, -9.0, -9.0));
        for p in &m.pos {
            lo = v3(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = v3(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        let d = (hi - lo) * 0.04 + v3(1e-4, 1e-4, 1e-4);
        (lo, hi) = (lo - d, hi + d);
        let step = (hi - lo) * (1.0 / N as f32);
        let g = |v: V3| [v.x, v.y, v.z];
        let (l, s) = (g(lo), g(step));
        let mut votes = vec![0u8; N * N * N];
        for ax in 0..3 {
            let (u, v) = ((ax + 1) % 3, (ax + 2) % 3);
            let mut hits: Vec<Vec<f32>> = vec![Vec::new(); N * N];
            for t in m.tris.chunks_exact(3) {
                let p = [g(m.pos[t[0] as usize]), g(m.pos[t[1] as usize]), g(m.pos[t[2] as usize])];
                let range = |k: usize| {
                    let (a, b) = p.iter().fold((f32::MAX, f32::MIN), |q, x| (q.0.min(x[k]), q.1.max(x[k])));
                    (((a - l[k]) / s[k] - 0.5).floor().max(0.0) as usize, ((b - l[k]) / s[k] + 0.5).ceil().min(N as f32 - 1.0) as usize)
                };
                let (ru, rv) = (range(u), range(v));
                let den = (p[1][u] - p[0][u]) * (p[2][v] - p[0][v]) - (p[2][u] - p[0][u]) * (p[1][v] - p[0][v]);
                if den.abs() < 1e-14 {
                    continue;
                }
                for i in ru.0..=ru.1 {
                    for j in rv.0..=rv.1 {
                        let (x, y) = (l[u] + (i as f32 + 0.5013) * s[u], l[v] + (j as f32 + 0.4987) * s[v]);
                        let b = ((x - p[0][u]) * (p[2][v] - p[0][v]) - (p[2][u] - p[0][u]) * (y - p[0][v])) / den;
                        let c = ((p[1][u] - p[0][u]) * (y - p[0][v]) - (x - p[0][u]) * (p[1][v] - p[0][v])) / den;
                        if b >= 0.0 && c >= 0.0 && b + c <= 1.0 {
                            hits[i * N + j].push(p[0][ax] + b * (p[1][ax] - p[0][ax]) + c * (p[2][ax] - p[0][ax]));
                        }
                    }
                }
            }
            for i in 0..N {
                for j in 0..N {
                    let h = &hits[i * N + j];
                    for k in 0..N {
                        let z = l[ax] + (k as f32 + 0.5) * s[ax];
                        if h.iter().filter(|q| **q > z).count() % 2 == 1 {
                            let mut c = [0; 3];
                            (c[ax], c[u], c[v]) = (k, i, j);
                            votes[(c[2] * N + c[1]) * N + c[0]] += 1;
                        }
                    }
                }
            }
        }
        let inside: Vec<bool> = votes.iter().map(|v| *v >= 2).collect();
        // nearest point of the surface, spread from cell to cell
        let at = |i: usize| v3(lo.x + (i % N) as f32 * step.x + step.x * 0.5, lo.y + (i / N % N) as f32 * step.y + step.y * 0.5, lo.z + (i / N / N) as f32 * step.z + step.z * 0.5);
        let mut near = vec![v3(1e3, 1e3, 1e3); N * N * N];
        let mut face = vec![V3::Z; N * N * N];
        for t in m.tris.chunks_exact(3) {
            let (a, b, c) = (m.pos[t[0] as usize], m.pos[t[1] as usize], m.pos[t[2] as usize]);
            let flat = (b - a).cross(c - a).unit();
            let n = (((b - a).len().max((c - a).len()) / step.x.min(step.y).min(step.z)).ceil() as usize).clamp(1, 40);
            for i in 0..=n {
                for j in 0..=n - i {
                    let p = a + (b - a) * (i as f32 / n as f32) + (c - a) * (j as f32 / n as f32);
                    let k = |q: f32, o: f32, s: f32| (((q - o) / s) as usize).min(N - 1);
                    let i = (k(p.z, lo.z, step.z) * N + k(p.y, lo.y, step.y)) * N + k(p.x, lo.x, step.x);
                    if (p - at(i)).len() < (near[i] - at(i)).len() {
                        near[i] = p;
                        face[i] = flat;
                    }
                }
            }
        }
        for back in [false, true, false, true] {
            for q in 0..N * N * N {
                let i = if back { N * N * N - 1 - q } else { q };
                let c = [i % N, i / N % N, i / N / N];
                for dz in -1i32..=1 {
                    for dy in -1i32..=1 {
                        for dx in -1i32..=1 {
                            let n = [c[0] as i32 + dx, c[1] as i32 + dy, c[2] as i32 + dz];
                            if n.iter().all(|k| (0..N as i32).contains(k)) {
                                let j = (n[2] as usize * N + n[1] as usize) * N + n[0] as usize;
                                if (near[j] - at(i)).len() < (near[i] - at(i)).len() {
                                    near[i] = near[j];
                                    face[i] = face[j];
                                }
                            }
                        }
                    }
                }
            }
        }
        Grid { lo, step, inside, near, face }
    }
    /// Signed distance from the world point `p` (negative inside) for the mesh placed at `x`.
    fn depth(&self, x: &Xf, inv: &M3, p: V3) -> Option<f32> {
        let q = *inv * (p - x.t);
        let c = v3((q.x - self.lo.x) / self.step.x, (q.y - self.lo.y) / self.step.y, (q.z - self.lo.z) / self.step.z);
        let far = |v: f32| v < 0.0 || v >= N as f32;
        if far(c.x) || far(c.y) || far(c.z) {
            return None;
        }
        let i = (c.z as usize * N + c.y as usize) * N + c.x as usize;
        // a point is as deep as the surface plane next to it says; cells may be long and thin
        let d = if self.inside[i] { (self.near[i] - q).dot(self.face[i]).abs() } else { (self.near[i] - q).len() };
        Some(if self.inside[i] { -d } else { d })
    }
}

/// Convex pieces of the shapes drawn for a frame: planes as normal and offset.
fn pieces(m: &Mesh) -> Vec<(V3, V3, Vec<(V3, f32)>)> {
    let mut up: Vec<usize> = (0..m.pos.len()).collect();
    fn root(u: &mut [usize], mut i: usize) -> usize {
        while u[i] != i {
            u[i] = u[u[i]];
            i = u[i];
        }
        i
    }
    let mut seen = std::collections::HashMap::new();
    for (i, p) in m.pos.iter().enumerate() {
        let k = ((p.x * 2e4).round() as i32, (p.y * 2e4).round() as i32, (p.z * 2e4).round() as i32);
        if let Some(&j) = seen.get(&k) {
            let (a, b) = (root(&mut up, i), root(&mut up, j));
            // only neighbours in the list belong together; two shapes that touch stay apart
            if i - j < 1200 {
                up[a] = b;
            }
        }
        seen.insert(k, i);
    }
    for t in m.tris.chunks_exact(3) {
        let a = root(&mut up, t[0] as usize);
        for k in 1..3 {
            let b = root(&mut up, t[k] as usize);
            up[b] = a;
        }
    }
    let mut all: std::collections::BTreeMap<usize, (Vec<V3>, Vec<(V3, f32)>)> = Default::default();
    for i in 0..m.pos.len() {
        let r = root(&mut up, i);
        all.entry(r).or_default().0.push(m.pos[i]);
    }
    for t in m.tris.chunks_exact(3) {
        let (a, b, c) = (m.pos[t[0] as usize], m.pos[t[1] as usize], m.pos[t[2] as usize]);
        let n = (b - a).cross(c - a);
        if n.len() > 1e-10 {
            let r = root(&mut up, t[0] as usize);
            all.entry(r).or_default().1.push((n.unit(), n.unit().dot(a)));
        }
    }
    let mut out = Vec::new();
    for (pts, planes) in all.into_values() {
        if planes.len() < 4 || pts.iter().any(|p| planes.iter().any(|(n, d)| n.dot(*p) - d > 0.004)) {
            continue;
        }
        let (mut lo, mut hi) = (pts[0], pts[0]);
        for p in &pts {
            lo = v3(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = v3(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        out.push((lo, hi, planes));
    }
    out
}

pub const PARTS: [&str; 9] = ["hand.L", "hand.R", "forearm", "upperarm", "foot", "shin", "thigh", "trunk", "head"];
fn part(name: &str) -> usize {
    let left = name.ends_with(".L");
    if name.starts_with("finger") || name.starts_with("metacarpal") || name.starts_with("wrist") {
        return usize::from(!left);
    }
    let is = |k: &str| name.starts_with(k);
    if is("lowerarm") { 2 } else if is("upperarm") || is("shoulder") { 3 } else if is("foot") || is("toe") { 4 } else if is("lowerleg") { 5 } else if is("upperleg") { 6 } else if is("neck") || is("head") { 8 } else { 7 }
}

#[derive(Clone, Debug, Default)]
pub struct Touch {
    /// Deepest point in metres, the item and the moment, for every part of the body.
    pub deep: [(f32, String, f32); 9],
    /// Nearest distance of each hand to any item, over the whole movement.
    pub hand: [f32; 2],
    /// Largest distance from the sole to the floor or an item in the moment it is nearest, left and right.
    pub foot: [f32; 2],
    /// Lowest point of the body.
    pub floor: (f32, usize, f32),
}

fn skin(fig: &Figure, bones: &[Xf]) -> Vec<V3> {
    let m = &fig.parts[0].lod[1];
    (0..m.pos.len())
        .map(|i| {
            let mut p = V3::ZERO;
            for k in 0..4 {
                let w = m.weights[i][k];
                if w > 0 {
                    p += bones[m.joints[i][k] as usize].at(m.pos[i]) * (w as f32 / 255.0);
                }
            }
            p
        })
        .collect()
}

impl Studio {
    /// Cells of every item at every size it is used in, filled on demand.
    pub fn touch(&mut self, grids: &mut HashMap<(String, [i32; 3]), Grid>, id: usize, female: bool, s: &Spec) -> Option<Touch> {
        self.prepare(id, female, s);
        let fig = if female { self.female.as_ref()? } else { self.male.as_ref()? };
        let m = &fig.parts[0].lod[1];
        let own: Vec<usize> = (0..m.pos.len())
            .map(|i| {
                let k = (0..4).max_by_key(|&k| m.weights[i][k]).unwrap_or(0);
                part(&fig.bones[m.joints[i][k] as usize].name)
            })
            .collect();
        // hair may lie on things
        let maps = &fig.parts[0].maps;
        let hair: Vec<bool> = m.uv.iter().map(|uv| maps.layers[4][((uv[1] * maps.h as f32) as usize).min(maps.h - 1) * maps.w + ((uv[0] * maps.w as f32) as usize).min(maps.w - 1)] > 60).collect();
        let len = self.len(s);
        let mut out = Touch { hand: [9.0; 2], foot: [9.0; 2], floor: (9.0, 0, 0.0), ..Default::default() };
        for f in 0..8 {
            let t = f as f32 / 8.0;
            let r = self.posed(fig, (id, female), s, &beat(s, t * len, len))?;
            let press = super::settle::Press::new(&r);
            let skin: Vec<V3> = skin(fig, &r.xf).into_iter().map(|p| press.at(p)).collect();
            let size = |x: &Xf| v3(x.r.0.len(), x.r.1.len(), x.r.2.len());
            let key = |n: &str, x: &Xf| {
                let s = size(x);
                (n.to_string(), [s.x, s.y, s.z].map(|v| (v * 200.0).round() as i32))
            };
            for (n, x) in &r.gear {
                if let Some((_, m)) = self.gear.iter().find(|g| g.0 == *n) {
                    grids.entry(key(n, x)).or_insert_with(|| {
                        let s = size(x);
                        let mut m = m.clone();
                        m.pos.iter_mut().for_each(|p| *p = v3(p.x * s.x, p.y * s.y, p.z * s.z));
                        Grid::new(&m)
                    });
                }
            }
            let solids: Vec<_> = r
                .gear
                .iter()
                .filter_map(|(n, x)| {
                    let y = Xf::new(M3(x.r.0.unit(), x.r.1.unit(), x.r.2.unit()), x.t);
                    grids.get(&key(n, x)).map(|g| (*n, g, y, inverse(y.r)))
                })
                .collect();
            let props = pieces(&r.prop);
            for ((p, &k), _) in skin.iter().zip(&own).zip(&hair).filter(|h| !h.1) {
                if p.z < out.floor.0 {
                    out.floor = (p.z, k, t);
                }
                let mut best = (9.0f32, "");
                for (n, g, x, inv) in &solids {
                    if let Some(d) = g.depth(x, inv, *p) {
                        if d < best.0 {
                            best = (d, n);
                        }
                    }
                }
                for (lo, hi, planes) in &props {
                    const M: f32 = 0.12;
                    if p.x < lo.x - M || p.y < lo.y - M || p.z < lo.z - M || p.x > hi.x + M || p.y > hi.y + M || p.z > hi.z + M {
                        continue;
                    }
                    let d = planes.iter().fold(f32::MIN, |a, (n, d)| a.max(n.dot(*p) - d));
                    if d < best.0 {
                        best = (d, "shape");
                    }
                }
                if -best.0 > out.deep[k].0 {
                    out.deep[k] = (-best.0, best.1.to_string(), t);
                }
                if k < 2 {
                    out.hand[k] = out.hand[k].min(best.0);
                }
            }
        }
        Some(out)
    }
}

/// Points on a mesh, close enough together to find what touches it.
fn surface(pos: &[V3], tris: &[[usize; 3]], out: &mut Vec<V3>) {
    for t in tris {
        let (a, b, c) = (pos[t[0]], pos[t[1]], pos[t[2]]);
        let n = ((b - a).len().max((c - a).len()).max((c - b).len()) / 0.02).ceil().clamp(1.0, 120.0) as usize;
        for i in 0..=n {
            for j in 0..=n - i {
                out.push(a + (b - a) * (i as f32 / n as f32) + (c - a) * (j as f32 / n as f32));
            }
        }
    }
}
impl Studio {
    /// Parts of the equipment that hang in the air: not joined to anything that stands on the floor, and
    /// (except on machines) not held or worn either.
    pub fn loose(&mut self, id: usize, female: bool, s: &Spec, drawn: bool) -> Option<Vec<String>> {
        self.prepare(id, female, s);
        let fig = if female { self.female.as_ref()? } else { self.male.as_ref()? };
        let len = self.len(s);
        let r = self.posed(fig, (id, female), s, &beat(s, 0.3 * len, len))?;
        let mut parts: Vec<(String, Vec<V3>)> = Vec::new();
        // drawn shapes: one part per connected piece
        let m = &r.prop;
        let mut up: Vec<usize> = (0..m.pos.len()).collect();
        fn root(up: &mut [usize], mut i: usize) -> usize {
            while up[i] != i {
                up[i] = up[up[i]];
                i = up[i];
            }
            i
        }
        // corners with their own normals share a place
        let mut same: HashMap<[i32; 3], usize> = HashMap::new();
        for (i, p) in m.pos.iter().enumerate() {
            let k = [p.x, p.y, p.z].map(|v| (v * 1e4).round() as i32);
            let j = *same.entry(k).or_insert(i);
            let (a, b) = (root(&mut up, i), root(&mut up, j));
            up[a] = b;
        }
        for t in m.tris.chunks_exact(3) {
            let a = root(&mut up, t[0] as usize);
            for k in 1..3 {
                let b = root(&mut up, t[k] as usize);
                up[b] = a;
            }
        }
        let mut piece: std::collections::BTreeMap<usize, Vec<[usize; 3]>> = Default::default();
        for t in m.tris.chunks_exact(3) {
            let a = root(&mut up, t[0] as usize);
            piece.entry(a).or_default().push([t[0] as usize, t[1] as usize, t[2] as usize]);
        }
        for t in piece.values() {
            let mut v = Vec::new();
            surface(&m.pos, t, &mut v);
            parts.push(("drawn".into(), v));
        }
        for (n, x) in &r.gear {
            if let Some((_, m)) = self.gear.iter().find(|g| g.0 == *n) {
                let pos: Vec<V3> = m.pos.iter().map(|p| x.at(*p)).collect();
                let t: Vec<[usize; 3]> = m.tris.chunks_exact(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).collect();
                let mut v = Vec::new();
                surface(&pos, &t, &mut v);
                parts.push((n.to_string(), v));
            }
        }
        if drawn {
            // shapes made in code instead of models: middle and size; cables, bands and straps are thin and do not count
            return Some(parts.iter().filter(|p| p.0 == "drawn").filter_map(|(_, v)| {
                let (mut lo, mut hi) = (v3(9.0, 9.0, 9.0), v3(-9.0, -9.0, -9.0));
                for p in v {
                    lo = v3(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
                    hi = v3(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
                }
                // thickness from the spread across the longest direction
                let c = v.iter().fold(V3::ZERO, |a, b| a + *b) * (1.0 / v.len().max(1) as f32);
                let far = v.iter().copied().max_by(|a, b| (*a - c).len().total_cmp(&(*b - c).len()))?;
                let ax = (far - c).unit();
                let thick = v.iter().map(|p| { let d = *p - c; (d - ax * d.dot(ax)).len() }).fold(0.0f32, f32::max);
                let (m, q) = ((lo + hi) * 0.5, hi - lo);
                (thick > 0.0135).then(|| format!("{:.2},{:.2},{:.2}/{:.2}x{:.2}x{:.2}", m.x, m.y, m.z, q.x, q.y, q.z))
            }).collect());
        }
        const CELL: f32 = 0.03;
        let key = |p: &V3| [p.x, p.y, p.z].map(|v| (v / CELL).floor() as i32);
        let mut cells: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
        for (i, p) in parts.iter().enumerate() {
            for q in &p.1 {
                let c = cells.entry(key(q)).or_default();
                if c.last() != Some(&i) {
                    c.push(i);
                }
            }
        }
        let machine = format!("{:?}", s.o.g) == "Machine";
        let body = r.body_balls();
        let held = |p: &[V3]| p.iter().any(|q| body.iter().any(|(c, rad)| (*q - *c).len() < rad + 0.05) || (0..2).any(|x| (*q - r.handle(x, 0.0145).0).len() < 0.06));
        let mut ok: Vec<bool> = parts.iter().map(|p| p.1.iter().any(|q| q.z < 0.035) || (!machine && held(&p.1))).collect();
        loop {
            let mut more = false;
            for i in 0..parts.len() {
                if ok[i] {
                    continue;
                }
                let near = parts[i].1.iter().any(|q| {
                    let k = key(q);
                    (-1..=1).any(|a| (-1..=1).any(|b| (-1..=1).any(|c| cells.get(&[k[0] + a, k[1] + b, k[2] + c]).is_some_and(|v| v.iter().any(|&j| ok[j])))))
                });
                if near {
                    ok[i] = true;
                    more = true;
                }
            }
            if !more {
                break;
            }
        }
        Some(parts.iter().zip(&ok).filter(|p| !p.1).map(|((n, v), _)| {
            let c = v.iter().fold(V3::ZERO, |a, b| a + *b) * (1.0 / v.len().max(1) as f32);
            format!("{n}@{:.2},{:.2},{:.2}", c.x, c.y, c.z)
        }).collect())
    }
}
