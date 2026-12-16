use crate::models::{Exercise, TrackingType};

const EXERCISES_CSV: &str = include_str!("../assets/exercises.csv");
/// "old number,kept number" for every exercise that was joined with another one.
const MERGED_CSV: &str = include_str!("../assets/merged.csv");

const REP_SIGNALS_CSV: &str = include_str!("../assets/rep_signals.csv");

/// How to count repetitions of an exercise with the camera; `None` when there is nothing to count.
pub fn rep_signal(id: usize) -> Option<crate::pose::Signal> {
    REP_SIGNALS_CSV.lines().find_map(|l| {
        let mut f = l.trim().split(',');
        if f.next()?.parse() != Ok(id) {
            return None;
        }
        Some(crate::pose::Signal { joint: f.next()?.parse().ok()?, start: f.next()?.parse().ok()?, end: f.next()?.parse().ok()?, apart: f.next()? == "1" })
    })
}

/// The exercise that now stands for `id`, if it was joined with another one.
pub fn merged_into(id: usize) -> Option<usize> {
    MERGED_CSV.lines().find_map(|l| {
        let (a, b) = l.split_once(',')?;
        (a.trim().parse() == Ok(id)).then(|| b.trim().parse().ok()).flatten()
    })
}

/// Deterministically classifies each exercise into its appropriate `TrackingType`
/// based on exercise name, equipment, and primary muscle group.
pub fn classify_tracking_type(name: &str, equipment: &str, primary_muscle: &str) -> TrackingType {
    let n = name.trim().to_lowercase();
    let eq_raw = equipment.trim().to_lowercase();
    let eq = if eq_raw.is_empty() || eq_raw == "none" {
        "bodyweight"
    } else {
        eq_raw.as_str()
    };
    let _pm = primary_muscle.trim().to_lowercase();

    // 1. DistanceDuration: locomotion cardio, cardio distance machines, sleds & carries
    if matches!(
        n.as_str(),
        "walking"
            | "running"
            | "cycling"
            | "spinning"
            | "swimming"
            | "hiking"
            | "skating"
            | "skiing"
            | "snowboarding"
            | "sprints"
            | "treadmill"
            | "air bike"
    ) || n.contains("treadmill")
        || n.contains("elliptical")
        || n.contains("stair machine")
        || n.contains("stairmaster")
        || n.contains("rowing machine")
        || n.contains("sled push")
        || n.contains("sled pull")
        || n.contains("farmers walk")
    {
        return TrackingType::DistanceDuration;
    }

    // 2. Duration: isometric holds, planks (not plank pushup), stretches, mobility & timed cardio
    if (n.contains("plank") && !n.contains("pushup") && !n.contains("push up"))
        || n.contains("wall sit")
        || n.contains("dead hang")
        || n.contains("hollow hold")
        || n.contains("l-sit")
        || n.contains("bridge hold")
        || n.ends_with(" hold")
        || n.contains("stretch")
        || n.contains("isometric")
        || matches!(
            n.as_str(),
            "downward dog"
                | "yoga"
                | "pilates"
                | "warm up"
                | "aerobics"
                | "battle ropes"
                | "boxing"
                | "climbing"
                | "hiit"
                | "jump rope"
        )
    {
        return TrackingType::Duration;
    }

    // 3. Explicitly weighted or counterweight-assisted exercises use WeightReps
    if n.contains("(weighted)") || n.contains("(assisted)") {
        return TrackingType::WeightReps;
    }

    // 4. BodyweightReps: bodyweight, suspension, calisthenics stations & bodyweight bars
    if eq == "bodyweight" || eq == "suspension" {
        return TrackingType::BodyweightReps;
    }
    if eq == "other" && !matches!(n.as_str(), "ball slams" | "wall ball") {
        return TrackingType::BodyweightReps;
    }
    if eq == "machine"
        && !n.contains("machine")
        && !n.contains("cable")
        && (n.contains("pull up")
            || n.contains("chin up")
            || n.contains("chest dip")
            || n.contains("triceps dip")
            || n.contains("muscle up")
            || n.contains("inverted row"))
    {
        return TrackingType::BodyweightReps;
    }

    // 5. All barbell, dumbbell, machine, cable, kettlebell, plate, and band lifts
    TrackingType::WeightReps
}

pub fn load_exercises() -> Vec<Exercise> {
    let mut list = Vec::with_capacity(720);
    for (idx, line) in EXERCISES_CSV.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols = parse_csv_line(line);
        if cols.len() < 7 {
            continue;
        }
        let Ok(id) = cols[0].trim().parse::<usize>() else { continue };
        let name = cols[1].trim().to_string();
        let equipment = normalize_equipment(cols[2].trim());
        let primary_muscle = cols[3].trim().to_string();
        let secondary_muscles =
            if cols[4].trim().eq_ignore_ascii_case("None") || cols[4].trim().is_empty() {
                Vec::new()
            } else {
                cols[4]
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            };
        let how_to = cols[5]
            .split('|')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let form_tips = cols[6]
                .split('|')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        let also = cols.get(7).map(|c| c.split('|').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
        let tracking = classify_tracking_type(&name, &equipment, &primary_muscle);

        list.push(Exercise {
            id,
            name,
            equipment,
            primary_muscle,
            secondary_muscles,
            how_to,
            form_tips,
            also,
            tracking,
        });
    }
    list
}

fn normalize_equipment(raw: &str) -> String {
    if raw.is_empty() || raw.eq_ignore_ascii_case("None") {
        "Bodyweight".to_string()
    } else {
        raw.to_string()
    }
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    cur.push('"');
                    let _ = chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            }
            ',' if !in_quotes => {
                fields.push(std::mem::take(&mut cur));
            }
            _ => cur.push(c),
        }
    }
    fields.push(cur);
    fields
}

pub const MUSCLE_FILTERS: &[&str] = &[
    "All",
    "Chest",
    "Upper Back",
    "Lats",
    "Shoulders",
    "Biceps",
    "Triceps",
    "Quadriceps",
    "Hamstrings",
    "Glutes",
    "Calves",
    "Abdominals",
    "Lower Back",
    "Forearms",
    "Adductors",
    "Traps",
    "Neck",
    "Full Body",
    "Cardio",
];

pub const EQUIPMENT_FILTERS: &[&str] = &[
    "All",
    "Barbell",
    "Dumbbell",
    "Machine",
    "Cable",
    "Bodyweight",
    "Kettlebell",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_all_exercises_tracking_types() {
        let exercises = load_exercises();
        assert!(exercises.len() >= 700, "got {}", exercises.len());
        let mut names: Vec<String> = exercises.iter().map(|e| e.name.to_lowercase()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), exercises.len(), "exercise names must be unique");
        // every old number still leads to an exercise
        for id in 1..=1637 {
            let to = merged_into(id).unwrap_or(id);
            assert!(exercises.iter().any(|e| e.id == to), "exercise {id} leads nowhere");
        }
        let missing_howto = exercises.iter().filter(|e| e.how_to.is_empty()).count();
        let missing_tips = exercises.iter().filter(|e| e.form_tips.is_empty()).count();
        assert_eq!(missing_howto, 0, "Every exercise must have how_to steps");
        assert_eq!(missing_tips, 0, "Every exercise must have form_tips");

        let mut weight_reps = 0usize;
        let mut bodyweight_reps = 0usize;
        let mut duration = 0usize;
        let mut distance_duration = 0usize;

        for ex in &exercises {
            match ex.tracking {
                TrackingType::WeightReps => weight_reps += 1,
                TrackingType::BodyweightReps => bodyweight_reps += 1,
                TrackingType::Duration => duration += 1,
                TrackingType::DistanceDuration => distance_duration += 1,
            }
        }

        println!(
            "TRACKING_COUNTS: WeightReps={weight_reps}, BodyweightReps={bodyweight_reps}, Duration={duration}, DistanceDuration={distance_duration}, Total={}",
            exercises.len()
        );

        let by_name = |name: &str| {
            exercises
                .iter()
                .find(|e| e.name.eq_ignore_ascii_case(name))
                .unwrap_or_else(|| panic!("Missing exercise: {name}"))
                .tracking
        };
        assert_eq!(by_name("Walking"), TrackingType::DistanceDuration);
        assert_eq!(by_name("Running"), TrackingType::DistanceDuration);
        assert_eq!(by_name("Treadmill"), TrackingType::DistanceDuration);
        assert_eq!(by_name("Cycling"), TrackingType::DistanceDuration);
        assert_eq!(by_name("Spinning"), TrackingType::DistanceDuration);
        assert_eq!(by_name("Rowing Machine"), TrackingType::DistanceDuration);
        assert_eq!(by_name("Elliptical Trainer"), TrackingType::DistanceDuration);
        assert_eq!(by_name("Swimming"), TrackingType::DistanceDuration);
        assert_eq!(by_name("Sled Push"), TrackingType::DistanceDuration);

        assert_eq!(by_name("Plank"), TrackingType::Duration);
        assert_eq!(by_name("Side Plank"), TrackingType::Duration);
        assert_eq!(by_name("Wall Sit"), TrackingType::Duration);
        assert_eq!(by_name("Dead Hang"), TrackingType::Duration);
        assert_eq!(by_name("L-Sit Hold"), TrackingType::Duration);
        assert_eq!(by_name("Stretching"), TrackingType::Duration);

        assert_eq!(by_name("Push Up"), TrackingType::BodyweightReps);
        assert_eq!(by_name("Pull Up"), TrackingType::BodyweightReps);
        assert_eq!(by_name("Burpee"), TrackingType::BodyweightReps);
        assert_eq!(by_name("Jumping Jack"), TrackingType::BodyweightReps);
        assert_eq!(by_name("Crunch"), TrackingType::BodyweightReps);
        assert_eq!(by_name("Lunge"), TrackingType::BodyweightReps);
        assert_eq!(by_name("Walking Lunge"), TrackingType::BodyweightReps);

        assert_eq!(by_name("Bench Press (Barbell)"), TrackingType::WeightReps);
        assert_eq!(by_name("Squat (Barbell)"), TrackingType::WeightReps);
        assert_eq!(by_name("Lat Pulldown (Cable)"), TrackingType::WeightReps);
    }
}


/// 3D model demos are disabled globally in v30 (media-only mode until custom 3D animations are ready).
pub fn classify_3d_archetype(_name: &str, _equipment: &str) -> Option<&'static str> {
    None
}
