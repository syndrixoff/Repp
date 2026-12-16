//! Runs the pose finder over PNG pictures and prints joints and time: posecheck <exercise number> <png ...>
use repp_min::{exercise_db::rep_signal, pose::{Counter, Finder, Picture}};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let d = std::env::var("POSE_MODELS").unwrap_or("android/app/src/main/assets/models/".into());
    let t = std::time::Instant::now();
    let mut f = Finder::new(&std::fs::read(format!("{d}pose_detect.onnx")).unwrap(), &std::fs::read(format!("{d}pose_marks.onnx")).unwrap()).expect("models");
    println!("loaded in {:.2} s", t.elapsed().as_secs_f32());
    let sig = rep_signal(a[0].parse().unwrap());
    let mut k = Counter::default();
    for (i, p) in a[1..].iter().enumerate() {
        let mut r = png::Decoder::new(std::fs::File::open(p).unwrap()).read_info().unwrap();
        let mut b = vec![0; r.output_buffer_size()];
        let n = r.next_frame(&mut b).unwrap();
        let s = n.color_type.samples();
        let pic = Picture { w: n.width as usize, h: n.height as usize, rgb: b[..n.buffer_size()].chunks(s).flat_map(|c| [c[0], c[1], c[2]]).collect() };
        let t = std::time::Instant::now();
        let q = f.find(&pic);
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        let Some(q) = q else { println!("{i} nobody {ms:.0} ms"); continue };
        let go = sig.map(|s| s.progress(&q)).unwrap_or_default();
        let step = if let [Some(l), Some(r)] = go { Some(k.add((l + r) * 0.5, i as f32 * 0.1)) } else { None };
        let show: Vec<String> = [0usize, 11, 12, 23, 24, 25, 26, 27, 28].iter().map(|&j| format!("{:.3},{:.3}", q[j].x, q[j].y)).collect();
        println!("{i} {ms:.0} ms {go:.2?} {step:?} reps {} | {}", k.reps, show.join(" "));
    }
}
