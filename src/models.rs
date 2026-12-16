use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TrackingType {
    #[default]
    WeightReps,
    BodyweightReps,
    Duration,
    DistanceDuration,
}

impl TrackingType {
    pub fn label(self) -> &'static str {
        match self {
            TrackingType::WeightReps => "Weight & Reps",
            TrackingType::BodyweightReps => "Bodyweight",
            TrackingType::Duration => "Duration",
            TrackingType::DistanceDuration => "Distance & Time",
        }
    }
}

/// Formats a duration in seconds as `45s` or `1m 00s` (for steppers & detailed views).
pub fn format_duration_precise(sec: u32) -> String {
    if sec < 60 {
        format!("{sec}s")
    } else {
        format!("{}m {:02}s", sec / 60, sec % 60)
    }
}

/// Formats a duration in seconds compactly for routine badges (e.g. `60s`, `45s`, `2m 30s`).
pub fn format_duration_compact(sec: u32) -> String {
    if sec <= 90 {
        format!("{sec}s")
    } else if sec % 60 == 0 {
        format!("{}m", sec / 60)
    } else {
        format!("{}m {:02}s", sec / 60, sec % 60)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exercise {
    pub id: usize,
    pub name: String,
    pub equipment: String,
    pub primary_muscle: String,
    pub secondary_muscles: Vec<String>,
    pub how_to: Vec<String>,
    #[serde(default)]
    pub form_tips: Vec<String>,
    /// Other names of the same exercise.
    #[serde(default)]
    pub also: Vec<String>,
    #[serde(default)]
    pub tracking: TrackingType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SetType {
    Normal,
    Warmup,
    Drop,
    Failure,
}

impl SetType {
    pub fn short_label(self) -> &'static str {
        match self {
            SetType::Normal => "N",
            SetType::Warmup => "W",
            SetType::Drop => "D",
            SetType::Failure => "F",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            SetType::Normal => "Normal",
            SetType::Warmup => "Warmup",
            SetType::Drop => "Drop Set",
            SetType::Failure => "Failure",
        }
    }

    pub fn next(self) -> Self {
        match self {
            SetType::Normal => SetType::Warmup,
            SetType::Warmup => SetType::Drop,
            SetType::Drop => SetType::Failure,
            SetType::Failure => SetType::Normal,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkoutSet {
    pub set_type: SetType,
    pub weight_kg: f32,
    pub reps: u32,
    pub completed: bool,
    #[serde(default)]
    pub duration_sec: u32,
    #[serde(default)]
    pub distance_km: f32,
}

impl WorkoutSet {
    pub fn volume(&self) -> f32 {
        if self.completed && self.set_type != SetType::Warmup {
            self.weight_kg * self.reps as f32
        } else {
            0.0
        }
    }

    pub fn est_1rm(&self) -> f32 {
        OneRepMaxCalculator::epley(self.weight_kg, self.reps)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkoutExercise {
    pub exercise_id: usize,
    pub exercise_name: String,
    pub primary_muscle: String,
    pub sets: Vec<WorkoutSet>,
    #[serde(default)]
    pub tracking: TrackingType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workout {
    pub id: u64,
    pub name: String,
    pub timestamp_sec: u64,
    pub duration_sec: u64,
    pub exercises: Vec<WorkoutExercise>,
    pub total_volume_kg: f32,
    pub total_sets: u32,
    pub prs_achieved: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    English,
    Tamil,
}

impl Language {
    pub fn native_label(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Tamil => "தமிழ்",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Gender {
    #[default]
    Male,
    Female,
}

impl Gender {
    pub fn prefix(self) -> &'static str {
        match self {
            Gender::Male => "male",
            Gender::Female => "female",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Gender::Male => "Male",
            Gender::Female => "Female",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutineExercise {
    pub exercise_id: usize,
    pub exercise_name: String,
    pub primary_muscle: String,
    pub default_sets: u32,
    pub default_reps: u32,
    pub default_weight_kg: f32,
    #[serde(default)]
    pub tracking: TrackingType,
    #[serde(default)]
    pub default_duration_sec: u32,
    #[serde(default)]
    pub default_distance_km: f32,
}

impl RoutineExercise {
    /// Formats a compact prescription badge for Routine cards (e.g. `4×8`, `3×15 reps`, `3×60s`, `2.0 km · 20 min`).
    pub fn preview_badge(&self) -> String {
        match self.tracking {
            TrackingType::DistanceDuration => {
                let mins = (self.default_duration_sec / 60).max(1);
                format!("{:.1} km · {} min", self.default_distance_km, mins)
            }
            TrackingType::Duration => {
                let sec = self.default_duration_sec.max(15);
                format!("{}×{}", self.default_sets, format_duration_compact(sec))
            }
            TrackingType::BodyweightReps => {
                format!("{}×{} reps", self.default_sets, self.default_reps)
            }
            TrackingType::WeightReps => {
                format!("{}×{}", self.default_sets, self.default_reps)
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Routine {
    pub id: u64,
    pub name: String,
    pub exercises: Vec<RoutineExercise>,
}

pub const MUSCLE_CHEST: u8 = 1 << 0;
pub const MUSCLE_BACK: u8 = 1 << 1;
pub const MUSCLE_SHOULDERS: u8 = 1 << 2;
pub const MUSCLE_BICEPS: u8 = 1 << 3;
pub const MUSCLE_TRICEPS: u8 = 1 << 4;
pub const MUSCLE_LEGS: u8 = 1 << 5;
pub const MUSCLE_CORE: u8 = 1 << 6;

pub fn muscle_bit_for_name(name: &str) -> u8 {
    let l = name.to_lowercase();
    if l.contains("chest") || l.contains("pec") {
        MUSCLE_CHEST
    } else if l.contains("back") || l.contains("lat") || l.contains("trap") || l.contains("row") {
        MUSCLE_BACK
    } else if l.contains("shoulder") || l.contains("delt") || l.contains("neck") {
        MUSCLE_SHOULDERS
    } else if l.contains("bicep") || l.contains("forearm") {
        MUSCLE_BICEPS
    } else if l.contains("tricep") {
        MUSCLE_TRICEPS
    } else if l.contains("leg")
        || l.contains("quad")
        || l.contains("ham")
        || l.contains("glute")
        || l.contains("calf")
        || l.contains("calv")
        || l.contains("abductor")
        || l.contains("adductor")
    {
        MUSCLE_LEGS
    } else if l.contains("core") || l.contains("abs") || l.contains("abdom") || l.contains("oblique") {
        MUSCLE_CORE
    } else {
        0
    }
}

/// Maps any of the 127 non-empty 7-muscle combinations (or 0 -> full_body) to the closest of the 21 atlas plates.
pub fn atlas_key_for_mask(mask: u8) -> &'static str {
    if mask == 0 {
        return "full_body";
    }
    const PLATES: &[(u8, &str)] = &[
        (MUSCLE_CHEST, "chest"),
        (MUSCLE_BACK, "back"),
        (MUSCLE_SHOULDERS, "shoulders"),
        (MUSCLE_BICEPS, "biceps"),
        (MUSCLE_TRICEPS, "triceps"),
        (MUSCLE_LEGS, "legs"),
        (MUSCLE_CORE, "core"),
        (MUSCLE_CHEST | MUSCLE_SHOULDERS | MUSCLE_TRICEPS, "push"),
        (MUSCLE_BACK | MUSCLE_BICEPS, "pull"),
        (MUSCLE_LEGS | MUSCLE_CORE, "legs_core"),
        (MUSCLE_CHEST | MUSCLE_BACK | MUSCLE_SHOULDERS | MUSCLE_BICEPS | MUSCLE_TRICEPS, "upper"),
        (MUSCLE_LEGS | MUSCLE_CORE, "lower_core"),
        (MUSCLE_CHEST | MUSCLE_BACK | MUSCLE_SHOULDERS | MUSCLE_BICEPS | MUSCLE_TRICEPS | MUSCLE_LEGS | MUSCLE_CORE, "full_body"),
        (MUSCLE_BICEPS | MUSCLE_TRICEPS, "arms"),
        (MUSCLE_CHEST | MUSCLE_BACK, "chest_back"),
        (MUSCLE_CHEST | MUSCLE_SHOULDERS, "chest_shoulders"),
        (MUSCLE_BACK | MUSCLE_SHOULDERS, "back_shoulders"),
        (MUSCLE_CHEST | MUSCLE_BICEPS | MUSCLE_TRICEPS, "chest_arms"),
        (MUSCLE_SHOULDERS | MUSCLE_BICEPS | MUSCLE_TRICEPS, "shoulders_arms"),
        (MUSCLE_CHEST | MUSCLE_BACK | MUSCLE_SHOULDERS | MUSCLE_CORE, "upper_core"),
    ];
    let mut best_key = "full_body";
    let mut best_score = i32::MIN;
    for &(pmask, key) in PLATES {
        if pmask == mask {
            return key;
        }
        let overlap = (mask & pmask).count_ones() as i32;
        let extra = (pmask & !mask).count_ones() as i32;
        let missing = (mask & !pmask).count_ones() as i32;
        let score = overlap * 10 - extra * 3 - missing * 4;
        if score > best_score {
            best_score = score;
            best_key = key;
        }
    }
    best_key
}

/// Computes the closest muscle atlas plate key for a single exercise using a 7-muscle bitmask.
pub fn atlas_key_for_exercise(primary_muscle: &str, secondary_muscles: &[String]) -> &'static str {
    let mut mask = muscle_bit_for_name(primary_muscle);
    for sm in secondary_muscles {
        mask |= muscle_bit_for_name(sm);
    }
    atlas_key_for_mask(mask)
}

impl Routine {
    /// Returns a 7-bit mask of targeted muscle groups (2^7 - 1 = 127 combinations).
    pub fn muscle_mask(&self) -> u8 {
        let mut mask = 0u8;
        for ex in &self.exercises {
            mask |= muscle_bit_for_name(&ex.primary_muscle);
        }
        if mask == 0 {
            let n = self.name.to_lowercase();
            if n.contains("push") {
                mask = MUSCLE_CHEST | MUSCLE_SHOULDERS | MUSCLE_TRICEPS;
            } else if n.contains("pull") {
                mask = MUSCLE_BACK | MUSCLE_BICEPS;
            } else if n.contains("leg") || n.contains("lower") {
                mask = MUSCLE_LEGS;
            } else if n.contains("arm") {
                mask = MUSCLE_BICEPS | MUSCLE_TRICEPS;
            } else if n.contains("upper") {
                mask = MUSCLE_CHEST | MUSCLE_BACK | MUSCLE_SHOULDERS | MUSCLE_BICEPS | MUSCLE_TRICEPS;
            } else {
                mask = MUSCLE_CHEST | MUSCLE_BACK | MUSCLE_LEGS;
            }
        }
        mask
    }

    /// Maps any of the 127 non-empty 7-muscle combinations to the closest of the 21 atlas plates.
    pub fn atlas_key(&self) -> &'static str {
        atlas_key_for_mask(self.muscle_mask())
    }

    pub fn estimated_minutes(&self) -> u32 {
        let mut mins = 0u32;
        for e in &self.exercises {
            match e.tracking {
                TrackingType::DistanceDuration => {
                    mins += ((e.default_duration_sec * e.default_sets.max(1)) / 60).max(5);
                }
                TrackingType::Duration => {
                    mins += ((e.default_sets * (e.default_duration_sec.max(30) + 60)) / 60).max(3);
                }
                TrackingType::WeightReps | TrackingType::BodyweightReps => {
                    mins += e.default_sets * 3 + 2;
                }
            }
        }
        mins.max(10)
    }

    pub fn category_tag(&self) -> &'static str {
        let n = self.name.to_lowercase();
        let m = self.muscle_mask();
        if n.contains("push") || (m & (MUSCLE_CHEST | MUSCLE_TRICEPS) == (MUSCLE_CHEST | MUSCLE_TRICEPS) && (m & MUSCLE_BACK) == 0 && (m & MUSCLE_LEGS) == 0) {
            "Push"
        } else if n.contains("pull") || ((m & MUSCLE_BACK) != 0 && (m & MUSCLE_CHEST) == 0 && (m & MUSCLE_LEGS) == 0) {
            "Pull"
        } else if n.contains("leg") || n.contains("lower") || ((m & MUSCLE_LEGS) != 0 && (m & (MUSCLE_CHEST | MUSCLE_BACK)) == 0) {
            "Legs"
        } else {
            "Custom"
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonalRecord {
    pub exercise_id: usize,
    pub exercise_name: String,
    pub max_weight_kg: f32,
    pub max_volume_set_kg: f32,
    pub best_est_1rm_kg: f32,
}

pub struct OneRepMaxCalculator;

impl OneRepMaxCalculator {
    pub fn epley(weight: f32, reps: u32) -> f32 {
        if reps == 0 || weight <= 0.0 {
            return 0.0;
        }
        if reps == 1 {
            return weight;
        }
        weight * (1.0 + reps as f32 / 30.0)
    }

    pub fn brzycki(weight: f32, reps: u32) -> f32 {
        if reps == 0 || weight <= 0.0 {
            return 0.0;
        }
        if reps == 1 {
            return weight;
        }
        let denom = (37.0 - reps as f32).max(1.0);
        weight * (36.0 / denom)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoodLog {
    pub id: u64,
    pub name: String,
    pub calories: u32,
    pub protein_g: u32,
    pub carbs_g: u32,
    pub fat_g: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyNutritionTarget {
    pub calories: u32,
    pub protein_g: u32,
    pub carbs_g: u32,
    pub fat_g: u32,
}

impl Default for DailyNutritionTarget {
    fn default() -> Self {
        Self {
            calories: 2400,
            protein_g: 170,
            carbs_g: 250,
            fat_g: 75,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestCadence {
    Daily,
    Weekly,
    Boss,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyQuest {
    pub id: u64,
    pub title: String,
    pub cadence: QuestCadence,
    pub current: u32,
    pub target: u32,
    pub xp_reward: u32,
    pub claimed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerStats {
    pub xp: u32,
    pub total_workouts: u32,
    pub total_volume_kg: f32,
    pub total_sets: u32,
    pub streak_days: u32,
}

impl Default for PlayerStats {
    fn default() -> Self {
        Self {
            xp: 120,
            total_workouts: 0,
            total_volume_kg: 0.0,
            total_sets: 0,
            streak_days: 0,
        }
    }
}

impl PlayerStats {
    pub fn level(&self) -> u32 {
        1 + (self.xp / 500)
    }

    pub fn level_progress(&self) -> f32 {
        (self.xp % 500) as f32 / 500.0
    }

    pub fn rank_title(&self) -> &'static str {
        match self.level() {
            1..=2 => "Novice Lifter",
            3..=5 => "Iron Contender",
            6..=9 => "Bronze Grinder",
            10..=14 => "Silver Barbell",
            15..=20 => "Gold Vanguard",
            21..=30 => "Platinum Beast",
            _ => "Titan Legend",
        }
    }
}
