//! Contact sheets of the 3D demonstrations: sheet <out.png> <m|f> <cols> <cell> <phase,phase> <id id ...|from-to>
use repp_min::{exercise_db::load_exercises, motion::{spec_for, Studio, View}};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut st = Studio::new(|n| std::fs::read(format!("android/app/src/main/assets/figure/{n}")).ok());
    let ex = load_exercises();
    if a[0] == "audit" {
        let mut bad = 0;
        for e in &ex {
            let s = spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle);
            for f in [false, true] {
                let q = st.audit(e.id, f, &s).expect("figure");
                let cyc = matches!(s.time, repp_min::motion::catalog::Time::Cycle(_));
                if !q.finite || q.low < -0.06 || q.low > 2.0 || q.speed > if cyc { 9.0 } else { 5.0 } || q.knee > 150.0 || q.elbow > 156.0 {
                    bad += 1;
                    println!("{} {} f={f} low {:.2}@{:?} knee {:.0} elbow {:.0} speed {:.1} m/s@{:?}", e.id, e.name, q.low, q.low_at, q.knee, q.elbow, q.speed, q.at);
                }
            }
        }
        println!("checked {} x2, flagged {bad}, fallback {}", ex.len(), repp_min::motion::catalog::FALLBACK.load(std::sync::atomic::Ordering::Relaxed));
        return;
    }
    if a[0] == "touch" {
        // sheet touch [id ...]: depth in millimetres of every part of the body inside the equipment, and hand distance
        let mut grids = Default::default();
        for e in ex.iter().filter(|e| a.len() == 1 || a[1..].iter().any(|i| i.parse() == Ok(e.id))) {
            let s = spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle);
            for f in [false, true] {
                let Some(q) = st.touch(&mut grids, e.id, f, &s) else { continue };
                let d: Vec<String> = q.deep.iter().zip(repp_min::motion::PARTS).filter(|d| d.0 .0 > 0.004).map(|(d, n)| format!("{n}:{:.0}:{}@{:.2}", d.0 * 1000.0, d.1, d.2)).collect();
                println!("{}\t{}\t{}\t{:.0}\t{:.0}\t{:.0}:{}\t{}", e.id, e.name, if f { "f" } else { "m" }, q.hand[0] * 1000.0, q.hand[1] * 1000.0, q.floor.0 * 1000.0, repp_min::motion::PARTS[q.floor.1], d.join(" "));
            }
        }
        return;
    }
    if a[0] == "loose" || a[0] == "drawn" {
        // sheet loose [id ...]: equipment parts that hang in the air
        for e in ex.iter().filter(|e| a.len() == 1 || a[1..].iter().any(|i| i.parse() == Ok(e.id))) {
            let s = spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle);
            let Some(q) = st.loose(e.id, false, &s, a[0] == "drawn") else { continue };
            if !q.is_empty() { println!("{}\t{}\t{:?}\t{}", e.id, e.name, s.o, q.join("  ")); }
        }
        return;
    }
    if a[0] == "spots" {
        // sheet spots <dir>: grey holes inside working muscles, stray yellow specks and frayed clothes, in test colours
        spots(&mut st, &ex, &a[1]);
        return;
    }
    if a[0] == "names" {
        for e in &ex {
            let s = spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle);
            println!("{}\t{}\t{}\t{}", e.id, e.name, e.equipment, repp_min::motion::muscle_names(s.main).join(", "));
        }
        return;
    }
    if a[0] == "signals" {
        use repp_min::{models::TrackingType as T, motion::catalog::Time};
        for e in &ex {
            let s = spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle);
            if !matches!(e.tracking, T::WeightReps | T::BodyweightReps) || matches!(s.time, Time::Stretch | Time::Hold) { continue }
            if let Some((j, a, b, apart)) = st.rep_signal(e.id, &s) { println!("{},{j},{a:.0},{b:.0},{apart}", e.id); }
        }
        return;
    }
    if a[0] == "keys" {
        for e in &ex {
            let s = spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle);
            let act = match s.act { repp_min::motion::catalog::Act::Move(_) => "move".into(), repp_min::motion::catalog::Act::Pose(p) => format!("{p:?}"), repp_min::motion::catalog::Act::Tuned(t) => format!("T{t}") };
            println!("{}\t{act} {:?} {:?} {:.0} {}|{}", e.id, s.o, s.time, s.yaw, s.main, s.helps);
        }
        return;
    }
    if a[0] == "unique" {
        let mut seen = std::collections::HashMap::<String, Vec<usize>>::new();
        let mut order = Vec::new();
        for e in &ex {
            let s = spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle);
            let k = match s.act { repp_min::motion::catalog::Act::Move(f) => format!("{:?}{:?}{:?}", f as *const (), s.o, s.time), repp_min::motion::catalog::Act::Pose(p) => format!("{p:?}{:?}{:?}", s.o, s.time), repp_min::motion::catalog::Act::Tuned(t) => format!("T{t}") };
            let v = seen.entry(k.clone()).or_default();
            if v.is_empty() { order.push(k); }
            v.push(e.id);
        }
        if a.len() > 1 { for (g, k) in order.iter().enumerate() { for i in &seen[k] { println!("{g}\t{i}"); } } return; }
        for k in &order { let v = &seen[k]; let e = ex.iter().find(|e| e.id == v[0]).unwrap(); println!("{}\t{}\t{}\t{:.0}\t{}", v[0], v.len(), e.name, spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle).yaw, spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle).main); }
        return;
    }
    if a[0] == "kit" {
        // sheet kit <dir> <cell> <list.txt>; list lines: exercise number | label
        let cell: usize = a[2].parse().unwrap();
        for (k, l) in std::fs::read_to_string(&a[3]).unwrap().lines().enumerate() {
            let mut f = l.split('|').map(str::trim);
            let id: usize = f.next().unwrap().parse().unwrap();
            let e = ex.iter().find(|e| e.id == id).unwrap();
            let s = spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle);
            println!("{k}|{}|{}|{}", f.next().unwrap(), st.gear_names(id, &s).join(","), e.name);
            for solo in [true, false] {
                st.gear_only = solo;
                let px = st.draw(id, false, &s, 0.45 * st.len(&s), View { yaw: 20.0, pitch: 12.0, zoom: 1.0 }, cell, cell, 2, 0).unwrap();
                let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(format!("{}/{k}_{}.png", a[1], usize::from(solo))).unwrap()), cell as u32, cell as u32);
                e.set_color(png::ColorType::Rgba); e.set_depth(png::BitDepth::Eight);
                e.write_header().unwrap().write_image_data(&px).unwrap();
            }
        }
        return;
    }
    let (female, cols, cell) = (a[1] == "f", a[2].parse::<usize>().unwrap(), a[3].parse::<usize>().unwrap());
    let ph: Vec<f32> = a[4].split(',').map(|x| x.parse().unwrap()).collect();
    let mut ids = Vec::new();
    for x in &a[5..] {
        if let Some((p, q)) = x.split_once('-') { ids.extend(p.parse::<usize>().unwrap()..=q.parse().unwrap()); } else { ids.push(x.parse().unwrap()); }
    }
    let n = ids.len() * ph.len();
    let (w, h) = (cols * cell, n.div_ceil(cols) * cell);
    let mut out = vec![18u8; w * h * 3];
    let t0 = std::time::Instant::now();
    let dyaw: f32 = std::env::var("YAW").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let zoom: f32 = std::env::var("ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
    for (k, (&id, &p)) in ids.iter().flat_map(|i| ph.iter().map(move |p| (i, p))).enumerate() {
        let e = ex.iter().find(|e| e.id == id).unwrap();
        let s = spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle);
        let clock = p * st.len(&s);
        let Some(px) = st.draw(id, female, &s, clock, View { yaw: dyaw, pitch: 8.0, zoom }, cell, cell, 2, usize::from(cell < 150)) else { continue };
        let (x0, y0) = (k % cols * cell, k / cols * cell);
        for y in 0..cell { for x in 0..cell { let o = ((y0 + y) * w + x0 + x) * 3; let i = (y * cell + x) * 4; let al = px[i + 3] as u32;
            for c in 0..3 { let bg = if x == 0 || y == 0 { 60 } else { 26 }; out[o + c] = ((px[i + c] as u32 * al + bg * (255 - al)) / 255) as u8; } } }
    }
    eprintln!("{n} pictures, {:.1} ms each", t0.elapsed().as_secs_f32() * 1000.0 / n as f32);
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&a[0]).unwrap()), w as u32, h as u32);
    e.set_color(png::ColorType::Rgb); e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&out).unwrap();
}

/// Class of a pixel in test colours: 0 nothing, 1 skin, 2 clothes, 3 working muscle.
fn class(p: &[u8]) -> u8 {
    let (r, g, b) = (p[0], p[1], p[2]);
    if p[3] < 200 || r.max(g).max(b) < 12 { 0 } else if r >= g && r >= b { 3 } else if b > g { 2 } else { 1 }
}
/// Connected areas: class, size, classes next to it (bits), a point of it.
fn areas(m: &[u8], n: usize) -> Vec<(u8, usize, u8, usize)> {
    let (mut seen, mut out, mut q) = (vec![false; m.len()], Vec::new(), Vec::new());
    for i in 0..m.len() {
        if seen[i] || m[i] == 0 { continue }
        let (mut size, mut near) = (0, 0u8);
        seen[i] = true;
        q.push(i);
        while let Some(j) = q.pop() {
            size += 1;
            let (x, y) = (j % n, j / n);
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (x, y) = (x as i32 + dx, y as i32 + dy);
                if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 { near |= 1; continue }
                let k = y as usize * n + x as usize;
                if m[k] != m[i] { near |= 1 << m[k]; } else if !seen[k] { seen[k] = true; q.push(k); }
            }
        }
        out.push((m[i], size, near, i));
    }
    out
}
fn spots(st: &mut Studio, ex: &[repp_min::models::Exercise], dir: &str) {
    use repp_min::motion::catalog::Act;
    const N: usize = 640;
    st.probe = true;
    let specs: Vec<_> = ex.iter().map(|e| (e, spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle))).collect();
    // a pose with the arms away from the body, so that nothing hides anything
    let (pid, pose) = specs.iter().find(|(e, s)| e.name.contains("Lateral Raise") && matches!(s.act, Act::Move(_)) && s.o.side == 0 && !s.o.seated).map(|(e, s)| (e.id, s)).expect("pose");
    println!("pose {pid}");
    let mut seen = std::collections::HashSet::new();
    let save = |name: String, px: &[u8]| {
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(format!("{dir}/{name}.png")).unwrap()), N as u32, N as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(px).unwrap();
    };
    for (e, s) in &specs {
        if !seen.insert((s.main, s.helps, s.o.side)) { continue }
        let mut q = spec_for(pid, "", "", "");
        q.act = pose.act; q.o = pose.o; q.o.side = s.o.side; q.time = pose.time; q.yaw = 0.0; q.main = s.main; q.helps = s.helps;
        for f in [false, true] {
            for v in 0..8 {
                let yaw = v as f32 * 45.0;
                let Some(px) = st.draw(pid, f, &q, 0.45 * st.len(&q), View { yaw, pitch: 4.0, zoom: 1.0 }, N, N, 1, 0) else { continue };
                let m: Vec<u8> = px.chunks_exact(4).map(class).collect();
                let mut bad = false;
                for (c, size, near, at) in areas(&m, N) {
                    let kind = if c == 3 && size < 90 && near & 1 == 0 { "speck" } else if c != 3 && near == 8 && size < 1500 { "hole" } else { continue };
                    if size < 4 { continue }
                    bad = true;
                    println!("{kind}\t{}\t{}\t{}\tyaw {yaw}\t{size}\t{},{}\t{}|{}", e.id, e.name, if f { "f" } else { "m" }, at % N, at / N, s.main, s.helps);
                }
                if bad { save(format!("{}_{}_{yaw}", e.id, if f { "f" } else { "m" }), &px); }
            }
        }
    }
    // clothes in every movement, without any working muscle
    for (e, s) in &specs {
        let mut q = spec_for(e.id, &e.name, &e.equipment, &e.primary_muscle);
        (q.main, q.helps) = ("", "");
        let _ = s;
        for f in [false, true] {
            for (p, yaw) in [(0.02, 0.0), (0.25, 120.0), (0.45, 0.0), (0.45, 240.0)] {
                let Some(px) = st.draw(e.id, f, &q, p * st.len(&q), View { yaw, pitch: 8.0, zoom: 1.0 }, N, N, 1, 0) else { continue };
                let m: Vec<u8> = px.chunks_exact(4).map(class).collect();
                for (c, size, near, at) in areas(&m, N) {
                    if size < 4 || size > 60 || near & 1 != 0 { continue }
                    println!("{}\t{}\t{}\t{}\tp {p} yaw {yaw}\t{size}\t{},{}", if c == 1 { "tear" } else { "scrap" }, e.id, e.name, if f { "f" } else { "m" }, at % N, at / N);
                }
            }
        }
    }
}
