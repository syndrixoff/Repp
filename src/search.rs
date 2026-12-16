//! Finding exercises: ranked search and the sections of the library.
use crate::models::Exercise;

/// Muscle groups in the order the library shows them.
pub const GROUPS: [&str; 18] = [
    "Chest", "Upper Back", "Lats", "Shoulders", "Biceps", "Triceps", "Forearms", "Traps", "Abdominals", "Lower Back", "Glutes", "Quadriceps", "Hamstrings", "Adductors", "Calves", "Neck", "Full Body", "Cardio",
];
/// Short names for section titles such as "Chest + Triceps".
pub fn short(group: &str) -> &'static str {
    match group {
        "Chest" => "Chest",
        "Upper Back" => "Back",
        "Lats" => "Lats",
        "Shoulders" => "Shoulders",
        "Biceps" => "Biceps",
        "Triceps" => "Triceps",
        "Forearms" => "Forearms",
        "Traps" => "Traps",
        "Abdominals" => "Abs",
        "Lower Back" => "Lower back",
        "Glutes" => "Glutes",
        "Quadriceps" => "Quads",
        "Hamstrings" => "Hamstrings",
        "Adductors" => "Inner thigh",
        "Calves" => "Calves",
        "Neck" => "Neck",
        "Cardio" => "Cardio",
        _ => "Full body",
    }
}
/// The group a muscle of the exercise list belongs to.
fn group_of(muscle: &str) -> usize {
    let m = match muscle.trim() {
        "Abs" | "Core" | "Obliques" => "Abdominals",
        "Abductors" => "Glutes",
        "Quads" => "Quadriceps",
        "Back" | "Middle Back" | "Rhomboids" => "Upper Back",
        "Trapezius" => "Traps",
        "Rear Delts" | "Front Delts" | "Rotator Cuff" | "Infraspinatus Teres Minor" => "Shoulders",
        m => m,
    };
    GROUPS.iter().position(|g| g.eq_ignore_ascii_case(m)).unwrap_or(16)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: String,
    pub ids: Vec<usize>,
}

/// Sections by target muscle, then by the muscle that helps most: "Chest", "Chest + Triceps" and so on.
/// A pair with only a few exercises goes into the plain section of its target.
pub fn by_muscle(list: &[&Exercise]) -> Vec<Section> {
    const FEW: usize = 5;
    let key = |e: &Exercise| {
        let t = group_of(&e.primary_muscle);
        let with = e.secondary_muscles.iter().map(|m| group_of(m)).find(|g| *g != t && *g < 16);
        (t, with)
    };
    let mut out = Vec::new();
    for t in 0..GROUPS.len() {
        let mine: Vec<(&Exercise, Option<usize>)> = list.iter().map(|e| (*e, key(e))).filter(|(_, k)| k.0 == t).map(|(e, k)| (e, k.1)).collect();
        let pairs: Vec<usize> = (0..16).filter(|w| mine.iter().filter(|m| m.1 == Some(*w)).count() >= FEW).collect();
        let plain: Vec<usize> = mine.iter().filter(|m| m.1.is_none_or(|w| !pairs.contains(&w))).map(|m| m.0.id).collect();
        if !plain.is_empty() {
            out.push(Section { title: short(GROUPS[t]).to_string(), ids: plain });
        }
        for w in pairs {
            let ids = mine.iter().filter(|m| m.1 == Some(w)).map(|m| m.0.id).collect();
            out.push(Section { title: format!("{} + {}", short(GROUPS[t]), short(GROUPS[w])), ids });
        }
    }
    out
}

/// Sections by first letter, names in order.
pub fn by_letter(list: &[&Exercise]) -> Vec<Section> {
    let mut all: Vec<(char, &Exercise)> = list.iter().map(|e| (e.name.chars().next().filter(|c| c.is_alphabetic()).map_or('#', |c| c.to_ascii_uppercase()), *e)).collect();
    all.sort_by(|a, b| (a.0, a.1.name.to_lowercase()).cmp(&(b.0, b.1.name.to_lowercase())));
    let mut out: Vec<Section> = Vec::new();
    for (c, e) in all {
        match out.last_mut() {
            Some(s) if s.title.starts_with(c) => s.ids.push(e.id),
            _ => out.push(Section { title: c.to_string(), ids: vec![e.id] }),
        }
    }
    out
}

/// Everyday and short words for what the exercise list calls differently.
fn plain_word(w: &str) -> &str {
    match w {
        "abs" | "ab" | "core" | "stomach" => "abdominals",
        "quads" | "quad" | "thigh" | "thighs" => "quadriceps",
        "hams" | "hammies" => "hamstrings",
        "delts" | "delt" => "shoulders",
        "pecs" | "pec" => "chest",
        "glute" | "butt" | "bum" => "glutes",
        "calf" => "calves",
        "bi" | "bis" | "bicep" => "biceps",
        "tri" | "tris" | "tricep" => "triceps",
        "db" | "dumbell" => "dumbbell",
        "bb" => "barbell",
        "kb" => "kettlebell",
        "bw" => "bodyweight",
        "rdl" => "romanian",
        "ohp" => "overhead",
        "pushup" | "pushups" => "push",
        "pullup" | "pullups" => "pull",
        "chinup" | "chinups" => "chin",
        "situp" | "situps" => "sit",
        w => w,
    }
}
fn words(s: &str) -> Vec<String> {
    s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect()
}
/// One letter wrong, missing, extra or two swapped.
fn nearly(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let i = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let j = a[i..].iter().rev().zip(b[i..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (x, y) = (&a[i..a.len() - j], &b[i..b.len() - j]);
    x.len().max(y.len()) <= 1 || (x.len() == 2 && y.len() == 2 && x[0] == y[1] && x[1] == y[0])
}

/// How well `word` fits a list of words: whole word, beginning, inside, or nearly.
fn fit(word: &str, list: &[String]) -> f32 {
    let mut best = 0.0f32;
    for (i, w) in list.iter().enumerate() {
        let s = if w == word {
            1.0
        } else if w.starts_with(word) {
            0.85
        } else if word.len() >= 4 && w.len() >= 3 && word.starts_with(w.as_str()) && word.len() - w.len() <= 2 {
            0.8 // "curls" finds "curl"
        } else if word.len() >= 3 && w.contains(word) {
            0.55
        } else if word.len() >= 5 && nearly(word, w) {
            0.5
        } else {
            0.0
        };
        // earlier words say more about an exercise
        best = best.max(s - if s > 0.0 { (i as f32 * 0.02).min(0.1) } else { 0.0 });
    }
    best
}

/// Exercises for a typed text, best first. Every typed word must fit somewhere. What counts most:
/// the name, then other names, then the target muscle, then helping muscles, then equipment.
pub fn search(all: &[&Exercise], typed: &str) -> Vec<usize> {
    let asked = words(typed);
    if asked.is_empty() {
        return all.iter().map(|e| e.id).collect();
    }
    let joined = asked.join(" ");
    let mut out: Vec<(f32, usize, usize)> = Vec::new();
    'next: for e in all {
        let name = words(&e.name);
        let also: Vec<String> = e.also.iter().flat_map(|a| words(a)).collect();
        let target: Vec<String> = words(&e.primary_muscle).into_iter().chain(words(short(GROUPS[group_of(&e.primary_muscle)]))).collect();
        let helps: Vec<String> = e.secondary_muscles.iter().flat_map(|m| words(m)).collect();
        let gear = words(&e.equipment);
        let mut sum = 0.0;
        for w in &asked {
            let p = plain_word(w).to_string();
            let at = |list: &[String]| fit(w, list).max(if p != *w { fit(&p, list) } else { 0.0 });
            let s = [100.0 * at(&name), 62.0 * at(&also), 56.0 * at(&target), 30.0 * at(&helps), 38.0 * at(&gear)].into_iter().fold(0.0, f32::max);
            if s <= 0.0 {
                continue 'next;
            }
            sum += s;
        }
        sum /= asked.len() as f32;
        let flat = name.join(" ");
        if flat == joined {
            sum += 60.0;
        } else if flat.starts_with(&joined) {
            sum += 40.0;
        } else if flat.contains(&joined) {
            sum += 22.0;
        }
        // of two equally good names the shorter one is the plainer exercise
        sum -= name.len() as f32 * 1.5;
        out.push((sum, e.id, name.len()));
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    out.into_iter().map(|o| o.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exercise_db::load_exercises;

    fn top(typed: &str, n: usize) -> Vec<String> {
        let ex = load_exercises();
        let all: Vec<&Exercise> = ex.iter().collect();
        search(&all, typed).into_iter().take(n).map(|id| ex.iter().find(|e| e.id == id).unwrap().name.clone()).collect()
    }
    #[test]
    fn names_come_before_muscles() {
        assert!(top("bench press", 3).iter().all(|n| n.starts_with("Bench Press")), "{:?}", top("bench press", 3));
        assert!(top("squat", 4).iter().all(|n| n.contains("Squat")));
        assert!(top("dumbbell curl", 1)[0].contains("Curl"), "{:?}", top("dumbbell curl", 4));
    }
    #[test]
    fn muscles_old_names_and_slips_are_understood() {
        let ex = load_exercises();
        let muscle = |n: &str| ex.iter().find(|e| e.name == n).unwrap().primary_muscle.clone();
        assert!(top("quads", 6).iter().all(|n| muscle(n) == "Quadriceps"), "{:?}", top("quads", 6));
        assert!(top("triceps", 12).iter().filter(|n| muscle(n) == "Triceps").count() >= 9, "{:?}", top("triceps", 12));
        assert!(top("spoto", 1)[0].starts_with("Bench Press"));
        assert!(top("dedlift", 3).iter().all(|n| n.contains("Deadlift")), "{:?}", top("dedlift", 3));
        assert!(top("qqqq", 3).is_empty());
    }
    #[test]
    fn every_exercise_is_in_exactly_one_section() {
        let ex = load_exercises();
        let all: Vec<&Exercise> = ex.iter().collect();
        for s in [by_muscle(&all), by_letter(&all)] {
            let mut ids: Vec<usize> = s.iter().flat_map(|s| s.ids.clone()).collect();
            ids.sort_unstable();
            let mut want: Vec<usize> = ex.iter().map(|e| e.id).collect();
            want.sort_unstable();
            assert_eq!(ids, want);
            println!("{}", s.iter().map(|s| format!("{} {}", s.title, s.ids.len())).collect::<Vec<_>>().join(", "));
        }
    }
}
