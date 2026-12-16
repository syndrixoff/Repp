//! Bilingual internationalization (English + Colloquial Chennai Tamil) and contextual Tooltip copy
//! for Repp-Min, rendered natively with Min SDK's AnbuFonts Latin + Tamil shaper.

use crate::models::{Gender, Language, SetType, TrackingType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TooltipId {
    HunterRank,
    WeeklyStats,
    EmptyWorkout,
    ExerciseLibrary,
    RoutineFilters,
    RoutineEditor,
    GuidedVsSheet,
    RestTimer,
    SetTypes,
    TrackingMode,
    HistoryVolume,
    NutritionMacros,
    QuestsXp,
    OneRmCalc,
    LanguageSetting,
    PhysiqueSetting,
    ThemeSetting,
    UnitSetting,
}

impl TooltipId {
    pub fn content(self, lang: Language, exercise_count: usize) -> (String, String) {
        let (t, b): (String, String) = match (self, lang) {
            (TooltipId::EmptyWorkout, Language::English) => (
                "Quick Empty Workout".to_string(),
                format!("Start a freestyle session right away and add any of the {exercise_count} exercises on the fly without a preset routine."),
            ),
            (TooltipId::EmptyWorkout, Language::Tamil) => (
                "புது ஒர்க்அவுட்".to_string(),
                format!("பிளான் எதுவும் இல்லாம உடனே ஆரம்பிச்சு, {exercise_count} எக்சர்சைஸ்ல எதை வேணும்னாலும் சேர்த்துக்கலாம்."),
            ),
            (TooltipId::ExerciseLibrary, Language::English) => (
                format!("{exercise_count} Exercise Library"),
                format!("Browse all {exercise_count} movements by muscle or equipment, view form demos, and read step-by-step instructions."),
            ),
            (TooltipId::ExerciseLibrary, Language::Tamil) => (
                format!("{exercise_count} எக்சர்சைஸ் லிஸ்ட்"),
                format!("தசை, கருவி வாரியா {exercise_count} எக்சர்சைஸ் தேடி, செய்முறை & ஃபார்ம் டிப்ஸ் பார்க்கலாம்."),
            ),
            (other, l) => {
                let (st, sb) = match (other, l) {
            (TooltipId::HunterRank, Language::English) => (
                "Hunter Rank & XP",
                "Complete workouts and claim quests to earn XP. Every 500 XP levels you up and upgrades your Hunter Rank.",
            ),
            (TooltipId::HunterRank, Language::Tamil) => (
                "ஹண்டர் ரேங்க் & XP",
                "ஒர்க்அவுட், மிஷன் முடிச்சா XP கிடைக்கும். ஒவ்வொரு 500 XP-க்கும் உங்க லெவல் & ரேங்க் ஏறும்.",
            ),
            (TooltipId::WeeklyStats, Language::English) => (
                "Training Overview",
                "Tracks your weekly sessions, total lifted tonnage, personal records (PRs), and active daily workout streak.",
            ),
            (TooltipId::WeeklyStats, Language::Tamil) => (
                "வாராந்திர ஸ்டாட்ஸ்",
                "இந்த வார ஒர்க்அவுட், தூக்குன மொத்த எடை, PR ரெக்கார்டு, தொடர் ஸ்ட்ரீக் எல்லாம் இங்க தெரியும்.",
            ),
            (TooltipId::RoutineFilters, Language::English) => (
                "Routine Splits & Muscle Atlas",
                "Filter saved routines by Push, Pull, Legs, or Custom. Thumbnails highlight your targeted muscles automatically.",
            ),
            (TooltipId::RoutineFilters, Language::Tamil) => (
                "பிளான் & தசை படம்",
                "புஷ், புல், லெக்ஸ், கஸ்டம்னு பிரிச்சு பார்க்கலாம். படம் எந்த தசைக்கு ஒர்க்அவுட்னு காட்டும்.",
            ),

            (TooltipId::RoutineEditor, Language::English) => (
                "Routine Builder",
                "Customize sets, reps, weight, duration, or distance for every exercise. Tap + Add Exercise to build your split.",
            ),
            (TooltipId::RoutineEditor, Language::Tamil) => (
                "பிளான் எடிட்டர்",
                "ஒவ்வொரு எக்சர்சைஸ்க்கும் செட், ரெப், எடை, நேரம் மாத்திக்கலாம். + எக்சர்சைஸ் அழுத்தி சேருங்க.",
            ),

            (TooltipId::GuidedVsSheet, Language::English) => (
                "Guided vs Sheet Mode",
                "Guided Mode shows large form videos one set at a time. Sheet Mode lists every set together for rapid logging.",
            ),
            (TooltipId::GuidedVsSheet, Language::Tamil) => (
                "கைடட் vs ஷீட் மோட்",
                "கைடட் மோட் பெரிய வீடியோவோட ஒரு செட்டா காட்டும். ஷீட் மோட் எல்லா செட்டையும் ஒண்ணா வேகமா போட உதவும்.",
            ),

            (TooltipId::RestTimer, Language::English) => (
                "Auto Rest Timer",
                "Automatically counts down between sets with haptic alerts. Adjust by -15s / +15s or skip anytime.",
            ),
            (TooltipId::RestTimer, Language::Tamil) => (
                "ரெஸ்ட் டைமர்",
                "செட் முடிஞ்சதும் தானா டைமர் ஓடும். -15s / +15s மாத்திக்கலாம் இல்ல ஸ்கிப் பண்ணலாம்.",
            ),

            (TooltipId::SetTypes, Language::English) => (
                "Set Types (N / W / D / F)",
                "Normal (N), Warmup (W, excluded from volume), Drop Set (D), and Failure (F). Tap a set badge to switch.",
            ),
            (TooltipId::SetTypes, Language::Tamil) => (
                "செட் வகை (N / W / D / F)",
                "நார்மல் (N), வார்ம்அப் (W), டிராப் (D), ஃபெயிலியர் (F). செட் பேட்ஜை அழுத்தி மாத்திக்கலாம்.",
            ),

            (TooltipId::TrackingMode, Language::English) => (
                "Smart Exercise Tracking",
                "Inputs adapt automatically: Weight & Reps for lifts, Reps for bodyweight, Seconds for holds, and km + min for cardio.",
            ),
            (TooltipId::TrackingMode, Language::Tamil) => (
                "ஸ்மார்ட் டிராக்கிங்",
                "எக்சர்சைஸ்க்கு ஏத்த மாதிரி எடை/ரெப், பாடிவெயிட், செகண்ட்ஸ், கி.மீ + நிமிஷம் தானா மாறும்.",
            ),

            (TooltipId::HistoryVolume, Language::English) => (
                "Weekly Volume & Logs",
                "Visualizes your 7-day lifted tonnage. Tap any completed workout card below to expand every exercise and best set.",
            ),
            (TooltipId::HistoryVolume, Language::Tamil) => (
                "வாராந்திர எடை & ஹிஸ்டரி",
                "7 நாள் தூக்குன மொத்த எடை இங்க தெரியும். கீழ இருக்க கார்டை அழுத்துனா முழு விவரம் ஓபன் ஆகும்.",
            ),

            (TooltipId::NutritionMacros, Language::English) => (
                "Daily Calories & Macros",
                "Track kcal, protein, carbs, and fat against your daily goal. Hitting your protein target also advances your XP quest.",
            ),
            (TooltipId::NutritionMacros, Language::Tamil) => (
                "தினசரி கலோரி & டயட்",
                "கலோரி, புரோட்டீன், கார்ப்ஸ், ஃபேட் கணக்கு பார்க்கலாம். புரோட்டீன் டார்கெட் முடிச்சா XP மிஷன் ஏறும்.",
            ),

            (TooltipId::QuestsXp, Language::English) => (
                "Hunter Quests",
                "Complete Daily, Weekly, and Boss challenges to claim bonus XP and climb from E-Rank toward Titan Legend.",
            ),
            (TooltipId::QuestsXp, Language::Tamil) => (
                "ஹண்டர் மிஷன்",
                "தினசரி, வாராந்திரம், பாஸ் மிஷன்களை முடிச்சு போனஸ் XP எடுங்க. E-ரேங்க்ல இருந்து மேல போலாம்.",
            ),

            (TooltipId::OneRmCalc, Language::English) => (
                "1-Rep Max Calculator",
                "Estimates your maximum single-rep lift using both Epley and Brzycki formulas from any weight and rep count.",
            ),
            (TooltipId::OneRmCalc, Language::Tamil) => (
                "1RM கணக்கு",
                "நீங்க போடுற எடை & ரெப் வச்சு அதிகபட்சம் 1 ரெப் எவ்வளவு தூக்கலாம்னு கணக்கு போடும்.",
            ),

            (TooltipId::LanguageSetting, Language::English) => (
                "App Language",
                "Switch instantly between English and Tamil across all screens, menus, onboarding, and tooltips.",
            ),
            (TooltipId::LanguageSetting, Language::Tamil) => (
                "ஆப் மொழி",
                "எல்லா பக்கம், மெனு, டிப்ஸ் எல்லாத்தையும் உடனே தமிழ் இல்ல இங்கிலீஷ்க்கு மாத்திக்கலாம்.",
            ),

            (TooltipId::PhysiqueSetting, Language::English) => (
                "Physique Muscle Atlas",
                "Switches your Hunter dashboard portrait and all 21 routine muscle-group atlas illustrations between Male and Female.",
            ),
            (TooltipId::PhysiqueSetting, Language::Tamil) => (
                "பாடி ஸ்டைல் படம்",
                "ஹண்டர் கார்டு படமும் 21 தசை படங்களும் ஆண் இல்ல பெண் ஸ்டைலுக்கு மாறும்.",
            ),

            (TooltipId::ThemeSetting, Language::English) => (
                "Obsidian Volt & Light Theme",
                "Toggle between deep Obsidian dark mode and crisp Alabaster light mode with a smooth circular iris reveal.",
            ),
            (TooltipId::ThemeSetting, Language::Tamil) => (
                "டார்க் & லைட் தீம்",
                "டார்க் மோட், லைட் மோட் ரெண்டையும் ஸ்மூத் அனிமேஷனோட உடனே மாத்திக்கலாம்.",
            ),

            (TooltipId::UnitSetting, Language::English) => (
                "Weight Units (kg / lbs)",
                "Converts all routine weights, active set inputs, lifted volume, PRs, and 1RM calculations between kg and lbs.",
            ),
            (TooltipId::UnitSetting, Language::Tamil) => (
                "எடை அளவு (kg / lbs)",
                "ஆப்ல இருக்க எல்லா எடை, PR, 1RM கணக்குகளையும் கிலோ இல்ல பவுண்ட்ஸ்க்கு மாத்தும்.",
            ),
            _ => unreachable!(),
                };
                (st.to_string(), sb.to_string())
            }
        };
        (t, b)
    }
}

/// Core bilingual UI string lookup (`English` / Colloquial Chennai `தமிழ்`).
pub fn tr(lang: Language, en: &'static str) -> &'static str {
    if lang == Language::English {
        return en;
    }
    match en {
        // Navigation & AppBar titles
        "Home" => "ஹோம்",
        "History" => "ஹிஸ்டரி",
        "Nutrition" => "டயட்",
        "Quests" => "மிஷன்",
        "Profile" => "ப்ரொபைல்",
        "Workout" => "ஒர்க்அவுட்",
        "Track · Train · Progress" => "பதிவு · பயிற்சி · வளர்ச்சி",
        "Start Workout" => "ஒர்க்அவுட் ஆரம்பி",
        "All muscles" => "எல்லா தசையும்",
        "Steps" => "ஸ்டெப்ஸ்",
        "Save" => "சேவ்",
        "Sets" => "செட்",
        "min" => "நிமி",
        "Figure" => "உருவம்",
        "Weight unit" => "எடை அளவு",
        "App tour" => "ஆப் டூர்",
        "Credits" => "நன்றிகள்",
        "Search exercises or muscles" => "பயிற்சி அல்லது தசையை தேடுங்கள்",
        "By letter" => "எழுத்து வரிசை",
        "By muscle" => "தசை வாரியாக",
        "By muscle and combination" => "தசை மற்றும் கூட்டு வாரியாக",
        "By letter, A to Z" => "எழுத்து வரிசை, A முதல் Z",
        "Kind of set" => "செட் வகை",
        "Step" => "படி",
        "Tip" => "குறிப்பு",
        "Coach voice" => "பயிற்சியாளர் குரல்",
        "Speaker" => "பேசுபவர்",
        "Also called" => "வேறு பெயர்கள்",
        "Camera is not allowed" => "கேமராவுக்கு அனுமதி இல்லை",
        "Camera is not available" => "கேமரா கிடைக்கவில்லை",
        "The picture stays on this phone" => "படம் இந்த போனிலேயே இருக்கும்",
        "Allow" => "அனுமதி",
        "Try again" => "மீண்டும் முயற்சி",
        "Voice" => "குரல்",
        "Mirror only on this phone" => "இந்த போனில் கண்ணாடி மட்டும்",
        "Getting ready…" => "தயாராகிறது…",
        "Stand in the picture" => "படத்தில் நில்லுங்கள்",
        "Step back: show your legs" => "பின்னால் செல்லுங்கள்: கால்கள் தெரியட்டும்",
        "Step back: show your arms" => "பின்னால் செல்லுங்கள்: கைகள் தெரியட்டும்",
        "Go a little further" => "இன்னும் கொஞ்சம்",
        "Add your first exercise" => "முதல் எக்சர்சைஸ் சேருங்க",
        "Exercises" => "எக்சர்சைஸ்",
        "Pick Exercise" => "எக்சர்சைஸ் தேடு",
        "Exercise" => "எக்சர்சைஸ்",
        "New Routine" => "புது பிளான்",
        "Edit Routine" => "பிளான் எடிட்",
        "Routine" => "பிளான்",
        "Hunter Profile" => "ஹண்டர் ப்ரொபைல்",
        "Workout Complete" => "ஒர்க்அவுட் முடிஞ்சு!",

        // Startup Setup Overlay (Language + Physique)
        "Welcome to Repp" => "Repp-க்கு வாங்க!",
        "Choose Language & Physique" => "மொழி & பாடி ஸ்டைல்",
        "Select your language and Male or Female muscle atlas. You can change both anytime in Profile." =>
            "மொழியும் ஆண்/பெண் தசை படமும் தேர்ந்தெடுங்க. அப்புறம் ப்ரொபைல்ல மாத்திக்கலாம்.",
        "LANGUAGE" => "மொழி",
        "PHYSIQUE" => "பாடி ஸ்டைல்",
        "Male" => "ஆண்",
        "Female" => "பெண்",
        "Male Atlas" => "ஆண் தசை படம்",
        "Female Atlas" => "பெண் தசை படம்",
        "Continue" => "தொடரலாம்",
        "Got it" | "Got It" => "ஓகே",

        // Workout Home
        "Hunter" => "ஹண்டர்",
        "E-RANK" => "E-ரேங்க்",
        "Workouts" => "ஒர்க்அவுட்",
        "This week" => "இந்த வாரம்",
        "Volume" => "எடை",
        "Total lifted" => "மொத்தம்",
        "PRs" => "PR",
        "Records" => "ரெக்கார்டு",
        "Streak" => "ஸ்ட்ரீக்",
        "Keep going!" => "விடாதீங்க!",
        "Start Empty Workout" => "புது ஒர்க்அவுட் ஆரம்பி",
        "Exercise Library" => "எக்சர்சைஸ்",
        "Create a plan" => "பிளான் போடு",
        "Progress" => "ப்ராக்ரஸ்",
        "Stats & PRs" => "ஸ்டாட்ஸ் & PR",
        "Goals" => "மிஷன்",
        "Set targets" => "டார்கெட் வை",
        "My Routines" => "என் பிளான்கள்",
        "+ New Routine" => "+ புது பிளான்",
        "All" => "எல்லாம்",
        "Push" => "புஷ்",
        "Pull" => "புல்",
        "Legs" => "லெக்ஸ்",
        "Custom" => "கஸ்டம்",
        "Start" => "ஆரம்பி",
        "Edit" => "எடிட்",
        "Details" => "விவரம்",
        "Delete" => "டெலீட்",
        "No routines in this filter yet" => "இந்த பிரிவுல பிளான் இல்ல",
        "Tap + New Routine to build a custom split" => "+ புது பிளான் அழுத்தி ஒண்ணு போடுங்க",

        // Rank titles
        "Novice Lifter" => "புது ஆள்",
        "Iron Contender" => "இரும்பு கை",
        "Bronze Grinder" => "ஹார்ட் ஒர்க்கர்",
        "Silver Barbell" => "பார்பெல் கிங்",
        "Gold Vanguard" => "கோல்ட் லெவல்",
        "Platinum Beast" => "பீஸ்ட் மோட்",
        "Titan Legend" => "டைட்டன் லெஜண்ட்",

        // Active & Guided Workout
        "Guided" => "கைடட்",
        "Sheet" => "ஷீட்",
        "Standard Log" => "ஷீட் மோட்",
        "Guided Mode" => "கைடட் மோட்",
        "Finish" => "முடி",
        "Finish Workout" => "ஒர்க்அவுட் முடி",
        "Cancel" => "கேன்சல்",
        "Tips" => "டிப்ஸ்",
        "Tips & Rules" => "டிப்ஸ் & ரூல்ஸ்",
        "Rest" => "ரெஸ்ட்",
        "Ring" => "டைமர்",
        "REST TIMER" => "ரெஸ்ட் டைமர்",
        "REST COMPLETE" => "ரெஸ்ட் முடிஞ்சு!",
        "REST PAUSED" => "ரெஸ்ட் பாஸ்",
        "Skip Rest" => "ஸ்கிப் பண்ணு",
        "Pause" => "பாஸ்",
        "Play" => "ப்ளே",
        "Resume" => "தொடர்",
        "Hide" => "மறை",
        "Start Next Set" => "அடுத்த செட் போ",
        "Complete Set" => "செட் முடிஞ்சு",
        "Complete Workout" => "ஒர்க்அவுட் முடி",
        "+ Add Set" | "Add Set" => "+ செட்",
        "− Set" => "− செட்",
        "+ Add Exercise" | "Add Exercise" => "+ எக்சர்சைஸ்",
        "Remove" => "நீக்கு",
        "Remove Set" => "செட் நீக்கு",
        "Add" => "சேர்",
        "Save Routine" => "பிளான் சேவ்",
        "Save Changes" => "மாற்றம் சேவ்",
        "Delete Routine" => "பிளான் டெலீட்",
        "Back" => "பின்",
        "Prev" | "‹ Prev" => "‹ முன்",
        "Next" => "அடுத்து",
        "Next ›" => "அடுத்து ›",
        "Skip" => "ஸ்கிப்",
        "Done" | "DONE" => "ஓகே",
        "DURATION" => "நேரம்",
        "VOLUME" => "எடை",
        "SETS" => "செட்",
        "SET" => "செட்",
        "REPS" => "ரெப்",
        "TIME" => "நேரம்",
        "KM" => "கி.மீ",
        "MIN" => "நிமி",
        "SEC" => "செக்",
        "BW" => "பாடி",
        "UP NEXT" | "NEXT UP" => "அடுத்தது",
        "0.5× Slow" => "0.5× ஸ்லோ",
        "1.0× Speed" => "1.0× நார்மல்",
        "No exercises added yet" => "இன்னும் எக்சர்சைஸ் சேர்க்கல",
        "Add your first movement to start logging sets live." =>
            "முதல் எக்சர்சைஸ் சேர்த்து லைவ்வா செட் போட ஆரம்பிங்க.",
        "Select Set Type" => "செட் வகை தேர்ந்தெடு",
        "Lighter weight to prepare joints and muscles" => "முதல் செட், லைட் எடை போடுங்க",
        "Standard working set" => "வழக்கமான மெயின் செட்",
        "Immediate weight drop with minimal rest" => "உடனே எடை குறைச்சு போடுங்க",
        "Taken to muscular failure" => "முடியுற வரைக்கும் ஃபுல் எஃபர்ட்",
        "Cancel Workout?" | "Discard Workout?" => "ஒர்க்அவுட் கேன்சல்?",
        "Your logged sets and live timer progress will not be saved." =>
            "இப்போ பதிவு செஞ்ச செட்கள் சேவ் ஆகாது.",
        "Discard" => "கேன்சல் செய்",
        "Keep Training" | "Keep Going" => "தொடர்ந்து செய்",
        "Start Guided" => "கைடட் ஆரம்பி",
        "Sheet Mode" => "ஷீட் மோட்",
        "Exercises in Routine" | "EXERCISES" => "எக்சர்சைஸ்கள்",
        "Form Tips & Instructions" | "Workout Tips & Rules" => "ஒர்க்அவுட் டிப்ஸ்",
        "Full-body technique & progressive overload" => "சரியான ஃபார்ம் & எடை ஏத்துற வழி",
        "TIPS & ROUTINE RULES" => "டிப்ஸ் & ரூல்ஸ்",
        "ROUTINE RULES" => "பிளான் ரூல்ஸ்",
        "FORM CUES & EXECUTION" => "ஃபார்ம் டிப்ஸ்",
        "Brace your core and keep a neutral spine throughout every rep." =>
            "வயித்தை டைட்டா வச்சு முதுகை நேரா வச்சு போடுங்க.",
        "Use full range of motion before increasing working weight." =>
            "எடை ஏத்துறதுக்கு முன்னாடி ஃபுல் ரேஞ்ச்ல கரெக்டா போடுங்க.",
        "Warm up with 1–2 lighter sets before your top working sets." =>
            "மெயின் செட் முன்னாடி 1–2 லைட் வார்ம்அப் செட் போடுங்க.",
        "Close" => "மூடு",

        // Workout Complete
        "[ SYSTEM ]" => "[ சிஸ்டம் ]",
        "Rank Up · Dungeon Cleared" => "ரேங்க் அப் · முடிச்சாச்சு!",
        "Dungeon Cleared" => "ஒர்க்அவுட் முடிச்சாச்சு!",
        "EXPERIENCE" => "XP அளவு",
        "XP PROGRESS" => "XP வளர்ச்சி",
        "STREAK" => "ஸ்ட்ரீக்",
        "SESSION BREAKDOWN" => "செஷன் விவரம்",
        "Personal Records Logged" => "புது PR ரெக்கார்டு!",

        // Routine Editor & Exercises Library & Detail
        "ROUTINE NAME" => "பிளான் பெயர்",
        "Cycle" => "மாத்து",
        "Default Rest Timer" => "ரெஸ்ட் டைமர்",
        "Applied between working sets" => "செட் நடுவுல ஓடுற ரெஸ்ட்",
        "No exercises yet — tap Add Exercise to build your routine." =>
            "இன்னும் எக்சர்சைஸ் இல்ல — கீழ சேர் அழுத்துங்க.",
        "MUSCLE GROUP" => "தசை பிரிவு",
        "EQUIPMENT" => "கருவி",
        "No Matching Exercises" => "எக்சர்சைஸ் கிடைக்கல",
        "Try selecting All for muscle group or equipment." =>
            "தசை இல்ல கருவில 'எல்லாம்' போட்டு பாருங்க.",
        "Add to Workout" => "ஒர்க்அவுட்ல சேர்",
        "TARGET MUSCLES" => "இலக்கு தசைகள்",
        "PERSONAL RECORDS" => "PR ரெக்கார்டுகள்",
        "MAX WEIGHT" => "அதிக எடை",
        "EST. 1RM" | "EST 1RM" => "கணிப்பு 1RM",
        "BEST SET" => "பெஸ்ட் செட்",
        "FORM TIPS" => "ஃபார்ம் டிப்ஸ்",
        "HOW TO PERFORM" => "எப்படி செய்யறது",
        "Reps" => "ரெப்",

        // History & Nutrition
        "Recent" => "சமீபத்திய",
        "AVG TIME" => "சராசரி",
        "WORKOUTS" => "ஒர்க்அவுட்",
        "Weekly Volume" => "வாராந்திர எடை",
        "Workout Logs" => "ஒர்க்அவுட் ஹிஸ்டரி",
        "No activity yet" => "இன்னும் ஒண்ணும் இல்ல",
        "No workouts logged yet" => "இன்னும் ஒர்க்அவுட் பண்ணல",
        "Complete a session to track your training volume and personal records." =>
            "ஒரு ஒர்க்அவுட் முடிச்சா உங்க எடை & PR இங்க காட்டும்.",
        "No exercises recorded" => "எக்சர்சைஸ் பதிவு இல்ல",
        "Daily Calories" | "DAILY CALORIES" => "தினசரி கலோரி",
        "Protein" | "PROTEIN" => "புரோட்டீன்",
        "Carbs" | "CARBS" => "கார்ப்ஸ்",
        "Fat" | "FAT" => "ஃபேட்",
        "Quick Add Meals" | "Quick Log" => "விரைவு உணவு",
        "+ Chicken & Rice" => "+ சிக்கன் & சாதம்",
        "+ Whey & Oats" => "+ வே & ஓட்ஸ்",
        "+ Greek Yogurt" => "+ தயிர் & பழம்",
        "+ Eggs & Toast" => "+ முட்டை & டோஸ்ட்",
        "Custom Meal" | "CUSTOM MEAL" => "கஸ்டம் உணவு",
        "KCAL" => "கலோரி",
        "Log Meal" => "உணவு சேர்",
        "Today's Food Log" | "TODAY'S LOG" => "இன்றைய உணவு",
        "No meals logged today" => "இன்னைக்கு உணவு சேர்க்கல",
        "Tap a quick preset or log a custom meal above to track your macros." =>
            "மேல இருக்க உணவுகளை அழுத்தி இன்னைக்கு டயட் சேருங்க.",

        // Quests & Profile & Player Profile
        "HUNTER XP" => "ஹண்டர் XP",
        "DAILY RESET" => "தினசரி ரீசெட்",
        "WEEKLY RESET" => "வாராந்திர ரீசெட்",
        "Daily" => "தினசரி",
        "Weekly" => "வாரம்",
        "Boss" => "பாஸ்",
        "DAILY QUESTS" => "தினசரி மிஷன்",
        "WEEKLY QUESTS" => "வாராந்திர மிஷன்",
        "BOSS QUESTS" => "பாஸ் மிஷன்",
        "Claim" | "Claim Reward" => "எடுத்துக்கோ",
        "Claimed" => "எடுத்தாச்சு",
        "In Progress" => "நடக்குது",
        "Completed · XP added to Hunter profile" => "முடிஞ்சு · XP சேர்த்தாச்சு",
        "Objective reached · Tap Claim to collect XP" => "முடிச்சாச்சு · XP எடுத்துக்கோங்க",
        "No quests available in this category." => "இந்த பிரிவுல மிஷன் இல்ல.",
        "TOTAL XP" => "மொத்த XP",
        "PREFERENCES" => "செட்டிங்ஸ்",
        "Dark Mode" => "டார்க் மோட்",
        "Obsidian Volt dark appearance" => "கருப்பு நியான் தீம்",
        "Imperial Units (lbs)" => "பவுண்ட்ஸ் (lbs)",
        "Displaying weights in pounds" => "எடை பவுண்ட்ஸ்ல காட்டும்",
        "Displaying weights in kilograms" => "எடை கிலோவுல காட்டும்",
        "1RM Calculator" => "1RM கணக்கு",
        "ESTIMATED 1RM (EPLEY)" => "கணிக்கப்பட்ட 1RM (EPLEY)",
        "Personal Records" => "PR ரெக்கார்டுகள்",
        "Settings" => "செட்டிங்ஸ்",
        "Language" => "மொழி",
        "Physique Atlas" => "பாடி ஸ்டைல்",
        "Routine & Hunter illustrations" => "பிளான் & ஹண்டர் படங்கள்",
        "Weight Unit" => "எடை அளவு",
        "Default Rest" => "ரெஸ்ட் டைமர்",
        "Theme" => "தீம்",
        "Dark" => "டார்க்",
        "Light" => "லைட்",
        "Interactive Tour" => "ஆப் டூர் திரும்ப பார்",
        "Replay" => "திரும்ப பார்",
        "HUNTER STATUS WINDOW" => "ஹண்டர் ஸ்டேட்டஸ்",
        "HUNTER TELEMETRY" => "ஹண்டர் ஸ்டாட்ஸ்",
        "TOTAL SETS" => "மொத்த செட்",
        "TOTAL VOLUME" => "மொத்த எடை",
        "MILESTONES" => "மைல்கற்கள்",
        "Iron Consistency" => "தொடர் வெறி",
        "Complete 10 logged workouts" => "10 ஒர்க்அவுட் முடிங்க",
        "Volume Vanguard" => "எடை வீரன்",
        "Lift 50,000 kg cumulative volume" => "மொத்தம் 50,000 கிலோ தூக்குங்க",
        "Quest Hunter" => "மிஷன் ஹண்டர்",
        "Claim all active hunter quests" => "எல்லா மிஷனும் முடிங்க",

        // Tracking types & Set types
        "Weight & Reps" => "எடை & ரெப்",
        "Bodyweight" => "பாடிவெயிட்",
        "Duration" => "நேரம்",
        "Distance & Time" => "தூரம் & நேரம்",
        "Normal" => "நார்மல்",
        "Warmup" => "வார்ம்அப்",
        "Drop Set" | "Drop" => "டிராப்",
        "Failure" => "ஃபெயிலியர்",
        "Get Started" => "ஆரம்பிக்கலாம்!",

        // Muscles & Equipment
        "Chest" => "நெஞ்சு",
        "Shoulders" => "தோள்",
        "Arms" => "கை",
        "Biceps" => "பைசெப்ஸ்",
        "Triceps" => "டிரைசெப்ஸ்",
        "Forearms" => "முன்கை",
        "Core" | "Abs" => "வயிறு",
        "Cardio" => "கார்டியோ",
        "Quads" => "தொடை",
        "Hamstrings" => "பின் தொடை",
        "Glutes" => "இடுப்பு",
        "Calves" => "கெண்டைக்கால்",
        "Full Body" => "முழு உடல்",
        "Barbell" => "பார்பெல்",
        "Dumbbell" => "டம்பெல்",
        "Cable" => "கேபிள்",
        "Machine" => "மெஷின்",
        "Kettlebell" => "கெட்டில்பெல்",
        "Bands" | "Band" => "பேண்ட்",
        "Other" => "மற்றவை",

        _ => en,
    }
}

pub fn muscle_or_equip<'a>(lang: Language, s: &'a str) -> &'a str {
    if lang == Language::English {
        return s;
    }
    match s {
        "All" => "எல்லாம்",
        "Chest" => "நெஞ்சு",
        "Shoulders" => "தோள்",
        "Arms" => "கை",
        "Biceps" => "பைசெப்ஸ்",
        "Triceps" => "டிரைசெப்ஸ்",
        "Forearms" => "முன்கை",
        "Legs" => "லெக்ஸ்",
        "Quads" => "தொடை",
        "Hamstrings" => "பின் தொடை",
        "Glutes" => "இடுப்பு",
        "Calves" => "கெண்டைக்கால்",
        "Core" | "Abs" => "வயிறு",
        "Cardio" => "கார்டியோ",
        "Full Body" => "முழு உடல்",
        "Barbell" => "பார்பெல்",
        "Dumbbell" => "டம்பெல்",
        "Cable" => "கேபிள்",
        "Machine" => "மெஷின்",
        "Bodyweight" => "பாடிவெயிட்",
        "Kettlebell" => "கெட்டில்பெல்",
        "Bands" | "Band" => "பேண்ட்",
        "Other" => "மற்றவை",
        _ => s,
    }
}

pub fn rank_title(lang: Language, en: &'static str) -> &'static str {
    tr(lang, en)
}

pub fn quest_text<'a>(lang: Language, quest_id: u64, title: &'a str, desc: &'a str) -> (&'a str, &'a str) {
    if lang == Language::English {
        return (title, desc);
    }
    match quest_id {
        1 => ("தினசரி ஒர்க்அவுட்", "இன்னைக்கு 1 ஒர்க்அவுட் முடிங்க"),
        2 => ("செட் மெஷின்", "ஒர்க்அவுட்ல 12 செட் போடுங்க"),
        3 => ("புரோட்டீன் டார்கெட்", "இன்னைக்கு 120g புரோட்டீன் சாப்பிடுங்க"),
        4 => ("வாராந்திர எடை", "இந்த வாரம் 10,000 கிலோ தூக்குங்க"),
        5 => ("PR உடைங்க", "புதுசா 2 PR ரெக்கார்டு போடுங்க"),
        6 => ("பாஸ் சவால்", "மொத்தம் 20 ஒர்க்அவுட் முடிங்க"),
        _ => (title, desc),
    }
}

pub fn routine_display_name<'a>(lang: Language, name: &'a str) -> &'a str {
    if lang == Language::English {
        return name;
    }
    match name {
        "Push Day (Chest / Shoulders / Tri)" => "புஷ் டே (நெஞ்சு / தோள் / டிரை)",
        "Pull Day (Back / Biceps)" => "புல் டே (முதுகு / பைசெப்ஸ்)",
        "Leg Day (Quads / Hams / Glutes)" => "லெக் டே (தொடை / கால் / இடுப்பு)",
        "Upper Body Power" => "அப்பர் பாடி பவர்",
        "Lower Body Strength" => "லோவர் பாடி ஸ்ட்ரென்த்",
        "Push / Pull / Core" => "புஷ் / புல் / வயிறு",
        "Full Body Express" => "ஃபுல் பாடி எக்ஸ்பிரஸ்",
        "Arm & Shoulder Hypertrophy" => "கை & தோள் ஒர்க்அவுட்",
        "Quick Workout" => "குயிக் ஒர்க்அவுட்",
        _ => name,
    }
}

pub fn meal_display_name<'a>(lang: Language, name: &'a str) -> &'a str {
    if lang == Language::English {
        return name;
    }
    match name {
        "Chicken & Rice Bowl" => "சிக்கன் & சாதம்",
        "Whey Protein Shake + Oats" => "வே புரோட்டீன் & ஓட்ஸ்",
        "Greek Yogurt & Berries" => "தயிர் & பழம்",
        "3 Eggs & Avocado Toast" => "3 முட்டை & டோஸ்ட்",
        _ => name,
    }
}

pub fn gender_label(lang: Language, g: Gender) -> &'static str {
    match g {
        Gender::Male => tr(lang, "Male"),
        Gender::Female => tr(lang, "Female"),
    }
}

pub fn tracking_label(lang: Language, t: TrackingType) -> &'static str {
    tr(lang, t.label())
}

pub fn set_type_label(lang: Language, s: SetType) -> &'static str {
    tr(lang, s.name())
}

pub fn routine_cat_label(lang: Language, cat: &'static str) -> &'static str {
    tr(lang, cat)
}
