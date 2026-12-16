//! The coach's voice. Lines are written here in two or three ways each and spoken live by
//! [`crate::tts`] on a thread of its own; lines that will be needed soon are prepared ahead.
use crate::live::Say;
use crate::models::{Gender, Language};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex};

/// What can be said.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Count(u32),
    Further,
    StepBack,
    /// Rest of so many seconds.
    Rest(u32),
    Next { name: String, sets: u32, reps: u32, secs: u32 },
    /// The same exercise goes on: set `at` of `of`.
    SetNext { at: u32, of: u32, reps: u32, secs: u32 },
    SetDone,
    GoOn,
    AllDone,
}
impl From<Say> for Line {
    fn from(s: Say) -> Line {
        match s {
            Say::Count(n) => Line::Count(n),
            Say::Done => Line::SetDone,
            Say::Further => Line::Further,
            Say::StepBack => Line::StepBack,
        }
    }
}

/// Whose voice, as a file in `assets/voice`: the chosen one, else the one of the other gender.
pub fn speaker(user: Gender, chosen: Option<Gender>) -> &'static str {
    match (chosen, user) {
        (Some(Gender::Female), _) | (None, Gender::Male) => "siren",
        _ => "archer",
    }
}

const ONES: [&str; 20] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
pub fn english(n: u32) -> String {
    match n {
        0..20 => ONES[n as usize].into(),
        20..100 => format!("{}{}", TENS[n as usize / 10], if n % 10 > 0 { format!(" {}", ONES[n as usize % 10]) } else { String::new() }),
        100..1000 => format!("{} hundred{}", ONES[n as usize / 100], if n % 100 > 0 { format!(" {}", english(n % 100)) } else { String::new() }),
        _ => n.to_string(),
    }
}
const TA: [&str; 20] = ["பூஜ்ஜியம்", "ஒன்று", "இரண்டு", "மூன்று", "நான்கு", "ஐந்து", "ஆறு", "ஏழு", "எட்டு", "ஒன்பது", "பத்து", "பதினொன்று", "பன்னிரண்டு", "பதின்மூன்று", "பதினான்கு", "பதினைந்து", "பதினாறு", "பதினேழு", "பதினெட்டு", "பத்தொன்பது"];
const TA_TENS: [(&str, &str); 10] = [("", ""), ("", ""), ("இருபது", "இருபத்தி"), ("முப்பது", "முப்பத்தி"), ("நாற்பது", "நாற்பத்தி"), ("ஐம்பது", "ஐம்பத்தி"), ("அறுபது", "அறுபத்தி"), ("எழுபது", "எழுபத்தி"), ("எண்பது", "எண்பத்தி"), ("தொண்ணூறு", "தொண்ணூற்றி")];
pub fn tamil(n: u32) -> String {
    match n {
        0..20 => TA[n as usize].into(),
        20..100 if n % 10 == 0 => TA_TENS[n as usize / 10].0.into(),
        20..100 => format!("{} {}", TA_TENS[n as usize / 10].1, TA[n as usize % 10]),
        100 => "நூறு".into(),
        101..200 => format!("நூற்றி {}", tamil(n - 100)),
        _ => n.to_string(),
    }
}
/// Seconds as they are spoken: "ninety seconds", "two minutes", "two and a half minutes".
fn time(s: u32, ta: bool) -> String {
    let (m, r) = (s / 60, s % 60);
    if ta {
        return match (m, r) {
            (0, _) | (1, 1..) => format!("{} வினாடிகள்", tamil(s)),
            (1, 0) => "ஒரு நிமிடம்".into(),
            (_, 0) => format!("{} நிமிடங்கள்", tamil(m)),
            _ => format!("{} நிமிடம் {} வினாடிகள்", tamil(m), tamil(r)),
        };
    }
    match (m, r) {
        (0, 1) => "one second".into(),
        (0, _) | (1, 1..) => format!("{} seconds", english(s)),
        (1, 0) => "one minute".into(),
        (_, 0) => format!("{} minutes", english(m)),
        (_, 30) => format!("{} and a half minutes", english(m)),
        _ => format!("{} minutes and {} seconds", english(m), english(r)),
    }
}
/// "Bench Press (Barbell)" is said as "Barbell Bench Press".
fn plain_name(n: &str) -> String {
    let n = match n.rfind(" (") {
        Some(i) if n.ends_with(')') => {
            let (a, b) = (&n[..i], &n[i + 2..n.len() - 1]);
            if b.len() < 22 && !b.contains(',') { format!("{b} {a}") } else { a.to_string() }
        }
        _ => n.to_string(),
    };
    n.replace(['-', '/', '&'], " ").split_whitespace().collect::<Vec<_>>().join(" ")
}
/// Every way to say a line.
pub fn variants(line: &Line, ta: bool) -> Vec<String> {
    let work = |reps: u32, secs: u32| match (reps, ta) {
        (0, _) => time(secs, ta),
        (1, true) => "ஒரு முறை".into(),
        (r, true) => format!("{} முறை", tamil(r)),
        (1, false) => "one rep".into(),
        (r, false) => format!("{} reps", english(r)),
    };
    let sets = |n: u32| match (n, ta) {
        (1, true) => "ஒரு செட்".into(),
        (1, false) => "One set".into(),
        (n, true) => format!("{} செட்", tamil(n)),
        (n, false) => format!("{} sets", english(n)),
    };
    let v: Vec<String> = match (line, ta) {
        (Line::Count(n), false) => return vec![format!("{}.", english(*n))],
        (Line::Count(n), true) => return vec![format!("{}.", tamil(*n))],
        (Line::Further, false) => vec!["Go a little further.".into(), "A bit deeper.".into(), "Use the full range.".into()],
        (Line::Further, true) => vec!["இன்னும் கொஞ்சம்.".into(), "இன்னும் கொஞ்சம் கீழே.".into(), "முழுமையாக செய்யுங்கள்.".into()],
        (Line::StepBack, false) => vec!["Please step back.".into(), "Step back so I can see you.".into()],
        (Line::StepBack, true) => vec!["கொஞ்சம் பின்னால் செல்லுங்கள்.".into(), "நீங்கள் தெரியவில்லை. பின்னால் செல்லுங்கள்.".into()],
        (Line::Rest(s), false) => {
            let t = time(*s, false);
            vec![format!("Rest up for {t}."), format!("Take a breather. {t}."), format!("Good work. Rest for {t}.")]
        }
        (Line::Rest(s), true) => {
            let t = time(*s, true);
            vec![format!("{t} ஓய்வு எடுங்கள்."), format!("நல்லது. {t} ஓய்வு."), format!("இப்போது ஓய்வு. {t}.")]
        }
        (Line::Next { name, sets: n, reps, secs }, ta) => {
            let (name, w, s) = (plain_name(name), work(*reps, *secs), sets(*n));
            if ta {
                vec![format!("அடுத்தது {name}. {s}, {w}."), format!("அடுத்த பயிற்சி {name}. {w}."), format!("தயாராகுங்கள். {name}, {s}.")]
            } else {
                vec![format!("Next up is {name}. {s} of {w}."), format!("Coming up, {name}. {w}."), format!("Get ready for {name}. {s}, {w}.")]
            }
        }
        (Line::SetNext { at, of, reps, secs }, ta) => {
            let w = work(*reps, *secs);
            match (at == of, ta) {
                (true, false) => vec![format!("Last set. {w}."), format!("Final set now. {w}. Finish strong."), format!("One more set. {w}.")],
                (true, true) => vec![format!("கடைசி செட். {w}."), format!("இன்னும் ஒரு செட். {w}."), format!("இது கடைசி. {w}.")],
                (false, false) => vec![format!("Set {} is next. {w}.", english(*at)), format!("Next, set {} of {}. {w}.", english(*at), english(*of)), format!("Get ready. Set {}, {w}.", english(*at))],
                (false, true) => vec![format!("அடுத்தது செட் {}. {w}.", tamil(*at)), format!("செட் {}. {w}.", tamil(*at)), format!("தயாராகுங்கள். செட் {}, {w}.", tamil(*at))],
            }
        }
        (Line::SetDone, false) => vec!["Set done. Well done!".into(), "That's it. Nice work!".into(), "Great set!".into()],
        (Line::SetDone, true) => vec!["செட் முடிந்தது. நல்லது!".into(), "அருமை! செட் முடிந்தது.".into(), "சூப்பர்! முடிந்தது.".into()],
        (Line::GoOn, false) => vec!["Rest is over. Let's go!".into(), "Time to lift.".into(), "Ready? Let's go!".into()],
        (Line::GoOn, true) => vec!["ஓய்வு முடிந்தது. தொடங்குங்கள்!".into(), "நேரம் ஆகிவிட்டது. தொடங்கலாம்!".into(), "தயாரா? தொடங்குங்கள்!".into()],
        (Line::AllDone, false) => vec!["Workout complete. Well done today!".into(), "You're done. Great job!".into(), "That's the whole workout. Be proud!".into()],
        (Line::AllDone, true) => vec!["இன்றைய பயிற்சி முடிந்தது. அருமை!".into(), "முடிந்தது! நன்றாக செய்தீர்கள்.".into()],
    };
    // sentences start with a capital letter
    v.into_iter()
        .map(|s| {
            let mut up = true;
            s.chars()
                .map(|c| {
                    let o = if up && c.is_ascii_lowercase() { c.to_ascii_uppercase() } else { c };
                    up = matches!(c, '.' | '!' | '?') || (up && c == ' ');
                    o
                })
                .collect()
        })
        .collect()
}

type Clip = Arc<[i16]>;
#[derive(Default)]
struct Desk {
    /// Lines to say now, in order, then lines to prepare.
    now: VecDeque<String>,
    soon: VecDeque<String>,
    ready: HashMap<String, Clip>,
    speaker: &'static str,
    /// Moves on when the talk is cut short.
    turn: u64,
    quit: bool,
}
struct Shared {
    desk: Mutex<Desk>,
    bell: Condvar,
}
pub type Load = Arc<dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync>;

#[derive(Default)]
pub struct Voice {
    shared: Option<Arc<Shared>>,
    last: HashMap<std::mem::Discriminant<Line>, usize>,
    seed: usize,
}

impl Voice {
    /// Starts the voice, or changes who speaks. Loading happens in the background.
    pub fn open(&mut self, who: &'static str, load: impl FnOnce() -> Load) {
        if let Some(s) = &self.shared {
            let mut d = s.desk.lock().unwrap_or_else(|e| e.into_inner());
            if d.speaker != who {
                d.speaker = who;
                d.ready.clear();
                d.now.clear();
                d.soon.clear();
                s.bell.notify_all();
            }
            return;
        }
        let s = Arc::new(Shared { desk: Mutex::new(Desk { speaker: who, ..Default::default() }), bell: Condvar::new() });
        self.shared = Some(s.clone());
        let load = load();
        let _ = std::thread::Builder::new().name("voice".into()).stack_size(2 << 20).spawn(move || work(&s, &load));
    }
    /// Frees the model.
    pub fn close(&mut self) {
        if let Some(s) = self.shared.take() {
            let mut d = s.desk.lock().unwrap_or_else(|e| e.into_inner());
            d.quit = true;
            d.turn += 1;
            s.bell.notify_all();
        }
    }
    fn pick(&mut self, line: &Line, lang: Language) -> Option<String> {
        let mut v = variants(line, lang == Language::Tamil);
        let key = std::mem::discriminant(line);
        // never the same wording twice in a row
        self.seed = self.seed.wrapping_mul(1103515245).wrapping_add(12345 + v.len());
        let mut i = (self.seed >> 8) % v.len().max(1);
        if v.len() > 1 && self.last.get(&key) == Some(&i) {
            i = (i + 1) % v.len();
        }
        self.last.insert(key, i);
        (i < v.len()).then(|| v.swap_remove(i))
    }
    /// Says lines one after the other. `cut` stops what is being said.
    pub fn say(&mut self, lines: &[Line], lang: Language, cut: bool) {
        let t: Vec<String> = lines.iter().filter_map(|l| self.pick(l, lang)).collect();
        if let Some(s) = &self.shared {
            let mut d = s.desk.lock().unwrap_or_else(|e| e.into_inner());
            if cut {
                d.now.clear();
                d.turn += 1;
            }
            d.now.extend(t);
            s.bell.notify_all();
        }
    }
    /// Prepares lines that will be needed soon, such as the counts of this set.
    pub fn prepare(&mut self, lines: &[Line], lang: Language) {
        if let Some(s) = &self.shared {
            let mut d = s.desk.lock().unwrap_or_else(|e| e.into_inner());
            for t in lines.iter().flat_map(|l| variants(l, lang == Language::Tamil)) {
                if !d.ready.contains_key(&t) && !d.soon.contains(&t) {
                    d.soon.push_back(t);
                }
            }
            s.bell.notify_all();
        }
    }
    pub fn stop(&mut self) {
        if let Some(s) = &self.shared {
            let mut d = s.desk.lock().unwrap_or_else(|e| e.into_inner());
            d.now.clear();
            d.turn += 1;
        }
    }
}
impl Drop for Voice {
    fn drop(&mut self) {
        self.close();
    }
}

fn work(s: &Shared, load: &Load) {
    let part = |n: &str| load(&format!("voice/{n}"));
    let (Some(gen), Some(dec), Some(words)) = (part("voice_gen.bin"), part("voice_dec.bin"), part("voice_tok.bin")) else { return };
    let Some(mut tts) = crate::tts::Tts::new(gen, dec, &words) else { return };
    let mut who = "";
    let mut out = Player::default();
    loop {
        let (text, aloud, turn, speaker) = {
            let mut d = s.desk.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if d.quit {
                    return;
                }
                if let Some(t) = d.now.pop_front() {
                    break (t, true, d.turn, d.speaker);
                }
                if let Some(t) = d.soon.pop_front() {
                    break (t, false, d.turn, d.speaker);
                }
                d = s.bell.wait(d).unwrap_or_else(|e| e.into_inner());
            }
        };
        if who != speaker {
            if part(&format!("{speaker}.voice")).and_then(|f| tts.set_voice(f)).is_none() {
                return;
            }
            who = speaker;
        }
        tts.hurry(aloud);
        // something said aloud is dropped when it is cut short; preparing waits for nobody
        let gone = || {
            let d = s.desk.lock().unwrap_or_else(|e| e.into_inner());
            d.quit || d.speaker != speaker || if aloud { d.turn != turn } else { !d.now.is_empty() }
        };
        let had = s.desk.lock().unwrap_or_else(|e| e.into_inner()).ready.get(&text).cloned();
        let clip = match had {
            Some(c) => c,
            None => {
                let c: Clip = tts.say(&text, text.len() as u64, &gone).into();
                let mut d = s.desk.lock().unwrap_or_else(|e| e.into_inner());
                if c.is_empty() {
                    if !aloud && d.speaker == speaker && !d.quit {
                        d.soon.push_front(text);
                    }
                    continue;
                }
                if d.ready.len() > 90 {
                    d.ready.clear();
                }
                d.ready.insert(text, c.clone());
                c
            }
        };
        if aloud {
            out.play(clip.clone());
            let end = std::time::Instant::now() + std::time::Duration::from_millis(clip.len() as u64 / 24 + 60);
            while std::time::Instant::now() < end {
                if gone() {
                    out.stop();
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
        }
    }
}

#[derive(Default)]
struct Player {
    #[cfg(target_os = "android")]
    playing: Option<ndk::audio::AudioStream>,
}
impl Player {
    fn stop(&mut self) {
        #[cfg(target_os = "android")]
        {
            self.playing = None;
        }
    }
    #[cfg(not(target_os = "android"))]
    fn play(&mut self, _clip: Clip) {}
    #[cfg(target_os = "android")]
    fn play(&mut self, clip: Clip) {
        use ndk::audio::*;
        let mut at = 0usize;
        let open = || -> Result<AudioStream> {
            let s = AudioStreamBuilder::new()?
                .direction(AudioDirection::Output)
                .format(AudioFormat::PCM_I16)
                .channel_count(1)
                .sample_rate(crate::tts::RATE)
                .data_callback(Box::new(move |_, data, frames| {
                    let out = unsafe { std::slice::from_raw_parts_mut(data as *mut i16, frames as usize) };
                    let n = out.len().min(clip.len() - at);
                    out[..n].copy_from_slice(&clip[at..at + n]);
                    out[n..].fill(0);
                    at += n;
                    if at >= clip.len() {
                        AudioCallbackResult::Stop
                    } else {
                        AudioCallbackResult::Continue
                    }
                }))
                .open_stream()?;
            s.request_start()?;
            Ok(s)
        };
        self.playing = None;
        self.playing = open().ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lines_read_naturally_and_change() {
        assert_eq!(variants(&Line::Rest(90), false)[0], "Rest up for ninety seconds.");
        assert_eq!(variants(&Line::Rest(120), false)[0], "Rest up for two minutes.");
        assert_eq!(variants(&Line::Rest(150), false)[1], "Take a breather. Two and a half minutes.");
        let n = Line::Next { name: "Bench Press (Barbell)".into(), sets: 3, reps: 10, secs: 0 };
        assert_eq!(variants(&n, false)[0], "Next up is Barbell Bench Press. Three sets of ten reps.");
        assert_eq!(variants(&n, true)[0], "அடுத்தது Barbell Bench Press. மூன்று செட், பத்து முறை.");
        assert_eq!(tamil(25), "இருபத்தி ஐந்து");
        let mut v = Voice::default();
        let mut last = String::new();
        for _ in 0..30 {
            let t = v.pick(&Line::Rest(60), Language::English).unwrap();
            assert_ne!(t, last);
            last = t;
        }
    }
}
