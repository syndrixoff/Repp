//! Speaks one line on the computer: speak <model folder> <voice> <out.wav> <seed> <text...>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let read = |n: String| std::fs::read(format!("{}/{n}", a[1])).expect("model file");
    let t0 = std::time::Instant::now();
    let mut t = repp_min::tts::Tts::new(read("voice_gen.bin".into()), read("voice_dec.bin".into()), &read("voice_tok.bin".into())).expect("model");
    let t1 = std::time::Instant::now();
    t.set_voice(read(format!("{}.voice", a[2]))).expect("voice");
    println!("loaded in {:?}, voice in {:?}", t1 - t0, t1.elapsed());
    let mut all: Vec<i16> = Vec::new();
    for line in a[5..].join(" ").split('|') {
        let t2 = std::time::Instant::now();
        let s = t.say(line, a[4].parse().unwrap_or(0), &|| false);
        println!("{:.2} s of sound in {:.2} s  {line}", s.len() as f32 / 24000.0, t2.elapsed().as_secs_f32());
        all.extend(s);
        all.extend([0i16; 14400]);
    }
    let n = all.len() as u32 * 2;
    let mut w: Vec<u8> = [&b"RIFF"[..], &(n + 36).to_le_bytes(), b"WAVEfmt ", &16u32.to_le_bytes(), &1u16.to_le_bytes(), &1u16.to_le_bytes(), &24000u32.to_le_bytes(), &48000u32.to_le_bytes(), &2u16.to_le_bytes(), &16u16.to_le_bytes(), b"data", &n.to_le_bytes()].concat();
    w.extend(all.iter().flat_map(|s| s.to_le_bytes()));
    std::fs::write(&a[3], w).expect("write");
}
