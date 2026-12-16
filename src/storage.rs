use std::path::{Path, PathBuf};

use min_ui_ux::{StyleId, ThemeMode};
use serde::{Deserialize, Serialize};

use crate::models::{
    DailyNutritionTarget, DailyQuest, Exercise, FoodLog, Gender, Language, PersonalRecord, PlayerStats,
    QuestCadence, Routine, RoutineExercise, TrackingType, Workout,
};

fn default_rest_sec() -> u32 { 90 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppData {
    pub routines: Vec<Routine>,
    pub workouts: Vec<Workout>,
    pub prs: Vec<PersonalRecord>,
    pub food_logs: Vec<FoodLog>,
    pub nutrition_target: DailyNutritionTarget,
    pub quests: Vec<DailyQuest>,
    pub player: PlayerStats,
    pub use_lbs: bool,
    pub dark_mode: bool,
    pub style_index: usize,
    pub next_id: u64,
    #[serde(default = "default_rest_sec")]
    pub default_rest_sec: u32,
    #[serde(default)]
    pub onboarding_completed: bool,
    #[serde(default)]
    pub gender: Gender,
    #[serde(default)]
    pub gender_chosen: bool,
    #[serde(default)]
    pub language: Language,
}

impl AppData {
    pub fn with_defaults(exercises: &[Exercise]) -> Self {
        let find_ex = |needle: &str| -> (usize, String, String, TrackingType) {
            exercises
                .iter()
                .find(|e| e.name.to_lowercase().contains(&needle.to_lowercase()))
                .map(|e| (e.id, e.name.clone(), e.primary_muscle.clone(), e.tracking))
                .unwrap_or((1, needle.to_string(), "Chest".to_string(), TrackingType::WeightReps))
        };

        let bench = find_ex("Bench Press (Barbell)");
        let ohp = find_ex("Overhead Press (Barbell)");
        let tri = find_ex("Triceps Pushdown");
        let row = find_ex("Bent Over Row (Barbell)");
        let lat = find_ex("Lat Pulldown");
        let curl = find_ex("Bicep Curl (Dumbbell)");
        let squat = find_ex("Squat (Barbell)");
        let rdl = find_ex("Romanian Deadlift (Barbell)");
        let calf = find_ex("Calf Raise");

        let routines = vec![
            Routine {
                id: 1,
                name: "Push Day (Chest / Shoulders / Tri)".to_string(),
                exercises: vec![
                    RoutineExercise {
                        exercise_id: bench.0,
                        exercise_name: bench.1.clone(),
                        primary_muscle: bench.2.clone(),
                        default_sets: 4,
                        default_reps: 8,
                        default_weight_kg: 60.0,
                        tracking: bench.3,
                        default_duration_sec: 0,
                        default_distance_km: 0.0,
                    },
                    RoutineExercise {
                        exercise_id: ohp.0,
                        exercise_name: ohp.1,
                        primary_muscle: ohp.2,
                        default_sets: 3,
                        default_reps: 10,
                        default_weight_kg: 40.0,
                        tracking: ohp.3,
                        default_duration_sec: 0,
                        default_distance_km: 0.0,
                    },
                    RoutineExercise {
                        exercise_id: tri.0,
                        exercise_name: tri.1,
                        primary_muscle: tri.2,
                        default_sets: 3,
                        default_reps: 12,
                        default_weight_kg: 25.0,
                        tracking: tri.3,
                        default_duration_sec: 0,
                        default_distance_km: 0.0,
                    },
                ],
            },
            Routine {
                id: 2,
                name: "Pull Day (Back / Biceps)".to_string(),
                exercises: vec![
                    RoutineExercise {
                        exercise_id: row.0,
                        exercise_name: row.1,
                        primary_muscle: row.2,
                        default_sets: 4,
                        default_reps: 8,
                        default_weight_kg: 60.0,
                        tracking: row.3,
                        default_duration_sec: 0,
                        default_distance_km: 0.0,
                    },
                    RoutineExercise {
                        exercise_id: lat.0,
                        exercise_name: lat.1,
                        primary_muscle: lat.2,
                        default_sets: 3,
                        default_reps: 10,
                        default_weight_kg: 50.0,
                        tracking: lat.3,
                        default_duration_sec: 0,
                        default_distance_km: 0.0,
                    },
                    RoutineExercise {
                        exercise_id: curl.0,
                        exercise_name: curl.1,
                        primary_muscle: curl.2,
                        default_sets: 3,
                        default_reps: 12,
                        default_weight_kg: 14.0,
                        tracking: curl.3,
                        default_duration_sec: 0,
                        default_distance_km: 0.0,
                    },
                ],
            },
            Routine {
                id: 3,
                name: "Leg Day (Quads / Hams / Calves)".to_string(),
                exercises: vec![
                    RoutineExercise {
                        exercise_id: squat.0,
                        exercise_name: squat.1,
                        primary_muscle: squat.2,
                        default_sets: 4,
                        default_reps: 6,
                        default_weight_kg: 80.0,
                        tracking: squat.3,
                        default_duration_sec: 0,
                        default_distance_km: 0.0,
                    },
                    RoutineExercise {
                        exercise_id: rdl.0,
                        exercise_name: rdl.1,
                        primary_muscle: rdl.2,
                        default_sets: 3,
                        default_reps: 10,
                        default_weight_kg: 70.0,
                        tracking: rdl.3,
                        default_duration_sec: 0,
                        default_distance_km: 0.0,
                    },
                    RoutineExercise {
                        exercise_id: calf.0,
                        exercise_name: calf.1,
                        primary_muscle: calf.2,
                        default_sets: 4,
                        default_reps: 15,
                        default_weight_kg: 40.0,
                        tracking: calf.3,
                        default_duration_sec: 0,
                        default_distance_km: 0.0,
                    },
                ],
            },
        ];

        let quests = vec![
            DailyQuest {
                id: 1,
                title: "Complete 1 Workout Session".to_string(),
                cadence: QuestCadence::Daily,
                current: 0,
                target: 1,
                xp_reward: 150,
                claimed: false,
            },
            DailyQuest {
                id: 2,
                title: "Log 10 Working Sets".to_string(),
                cadence: QuestCadence::Daily,
                current: 0,
                target: 10,
                xp_reward: 120,
                claimed: false,
            },
            DailyQuest {
                id: 3,
                title: "Hit Protein Goal (150g+)".to_string(),
                cadence: QuestCadence::Daily,
                current: 0,
                target: 150,
                xp_reward: 100,
                claimed: false,
            },
            DailyQuest {
                id: 4,
                title: "Lift 5,000 kg Weekly Volume".to_string(),
                cadence: QuestCadence::Weekly,
                current: 0,
                target: 5000,
                xp_reward: 400,
                claimed: false,
            },
            DailyQuest {
                id: 5,
                title: "Boss: Set 3 Personal Records".to_string(),
                cadence: QuestCadence::Boss,
                current: 0,
                target: 3,
                xp_reward: 750,
                claimed: false,
            },
        ];

        Self {
            routines,
            workouts: Vec::new(),
            prs: Vec::new(),
            food_logs: Vec::new(),
            nutrition_target: DailyNutritionTarget::default(),
            quests,
            player: PlayerStats::default(),
            use_lbs: false,
            dark_mode: true,
            style_index: 0,
            next_id: 100,
            default_rest_sec: 90,
            onboarding_completed: false,
            gender: Gender::Male,
            gender_chosen: false,
            language: Language::English,
        }
    }

    pub fn alloc_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    pub fn theme_mode(&self) -> ThemeMode {
        if self.dark_mode {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        }
    }

    pub fn style_id(&self) -> StyleId {
        const STYLES: &[StyleId] = &[
            StyleId::LiquidGlass,
            StyleId::PlasmaGlow,
            StyleId::Neumorphism,
            StyleId::NeoBrutalism,
            StyleId::Claymorphism,
            StyleId::SwissEditorial,
            StyleId::Bauhaus,
            StyleId::CrtTerminal,
        ];
        STYLES[self.style_index % STYLES.len()]
    }

    pub fn style_name(&self) -> &'static str {
        const NAMES: &[&str] = &[
            "Liquid Glass",
            "Plasma Glow",
            "Neumorphism",
            "Neo Brutalism",
            "Claymorphism",
            "Swiss Editorial",
            "Bauhaus",
            "CRT Terminal",
        ];
        NAMES[self.style_index % NAMES.len()]
    }
}

pub fn load_or_init(dir: Option<&Path>, exercises: &[Exercise]) -> (AppData, Option<PathBuf>) {
    let file_path = dir.map(|d| d.join("repp_data.json"));
    if let Some(ref p) = file_path {
        if let Ok(raw) = std::fs::read_to_string(p) {
            if let Ok(data) = serde_json::from_str::<AppData>(&raw) {
                return (data, file_path);
            }
        }
    }
    (AppData::with_defaults(exercises), file_path)
}

pub fn save(data: &AppData, path: Option<&PathBuf>) {
    if let Some(p) = path {
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string(data) {
            let _ = std::fs::write(p, json);
        }
    }
}
