use crate::i18n::{self, TooltipId};
use crate::models::{Gender, Language};
use min_engine::scene::{Transition, TransitionKind};
use std::path::PathBuf;

use min_engine::anim::Spring1D;
use min_engine::input::{InputAction, InteractionEngine};
use min_engine::scene::{GlassMaterial, 
    Background, Color, ElementId, LiquidGlassSpec, Primitive, Rect, Scene, SurfaceMaterial,
    TextAlign, VerticalAlign, WidgetTag,
};
use min_ui_ux::motion;
use min_ui_ux::widgets::{
    blur_backdrop, countdown_ring, draw_nav_icon, glass_panel, label_weighted, media_thumbnail,
    search_bar, section_at, section_index, show_pressed, tab_bar, toggle, wrapped_text, NavIcon, SectionIndexState, SheetState, SyndrixNavAnim, TabBarKind, TabBarState,
};
use min_ui_ux::{ScrollViewState, StyleId, StyleTokens, ThemeMode};

use crate::exercise_db::{load_exercises, EQUIPMENT_FILTERS, MUSCLE_FILTERS};
use crate::images::{AssetLoader, ImageCache};
use crate::models::{
    format_duration_precise, Exercise, FoodLog, OneRepMaxCalculator,
    PersonalRecord, QuestCadence, Routine, RoutineExercise, SetType, TrackingType, Workout,
    WorkoutExercise, WorkoutSet,
};
use crate::storage::{load_or_init, save, AppData};
use crate::theme::{self, TopBarAction};

#[path = "screens/mod.rs"]
mod screens;

// ============================================================
// Repp Brand Palette (exact match to lib/theme/app_colors.dart)
// ============================================================
const REPP_YELLOW: Color = Color::rgb(250, 204, 21); // #FACC15
const REPP_ON_YELLOW: Color = Color::rgb(26, 26, 26); // #1A1A1A
const REPP_DARK_BG: Color = Color::rgb(2, 6, 23); // #020617
const REPP_DARK_SURFACE: Color = Color::rgb(15, 23, 42); // #0F172A
const REPP_DARK_VARIANT: Color = Color::rgb(30, 41, 59); // #1E293B
const REPP_LIGHT_BG: Color = Color::rgb(248, 250, 252); // #F8FAFC
const REPP_LIGHT_SURFACE: Color = Color::rgb(255, 255, 255); // #FFFFFF
const REPP_LIGHT_VARIANT: Color = Color::rgb(241, 245, 249); // #F1F5F9
const REPP_TEXT_LIGHT: Color = Color::rgb(248, 250, 252); // #F8FAFC
const REPP_TEXT_MUTED_DARK: Color = Color::rgb(148, 163, 184); // #94A3B8
const REPP_TEXT_DARK: Color = Color::rgb(15, 23, 42); // #0F172A
const REPP_TEXT_MUTED_LIGHT: Color = Color::rgb(100, 116, 139); // #64748B
const REPP_HUNTER_BG: Color = Color::rgb(10, 14, 33); // #0A0E21

#[inline]
fn alpha(c: Color, a: u8) -> Color {
    Color::rgba(c.r, c.g, c.b, a)
}

pub fn repp_tokens(dark: bool) -> StyleTokens {
    if dark {
        StyleTokens {
            style_id: StyleId::LiquidGlass,
            mode: ThemeMode::Dark,
            canvas_bg: Background::Solid(REPP_DARK_BG),
            surface_material: SurfaceMaterial::Flat { fill: alpha(REPP_DARK_SURFACE, 232) },
            elevated_material: SurfaceMaterial::Flat { fill: alpha(REPP_DARK_VARIANT, 242) },
            accent_material: SurfaceMaterial::Flat { fill: REPP_YELLOW },
            accent: REPP_YELLOW,
            accent_text: REPP_ON_YELLOW,
            secondary_fill: Color::rgba(255, 255, 255, 16),
            text_primary: REPP_TEXT_LIGHT,
            text_muted: REPP_TEXT_MUTED_DARK,
            border: Color::rgba(255, 255, 255, 28),
            border_width: 1.0,
            radius_sm: 8.0,
            radius_md: 12.0,
            radius_lg: 16.0,
            space_sm: 8.0,
            space_md: 14.0,
            space_lg: 20.0,
            font_body: 14.0,
            font_title: 17.0,
            font_hero: 22.0,
            glass_spec: LiquidGlassSpec::default(),
        }
    } else {
        StyleTokens {
            style_id: StyleId::LiquidGlass,
            mode: ThemeMode::Light,
            canvas_bg: Background::Solid(REPP_LIGHT_BG),
            surface_material: SurfaceMaterial::Flat { fill: REPP_LIGHT_SURFACE },
            elevated_material: SurfaceMaterial::Flat { fill: REPP_LIGHT_VARIANT },
            accent_material: SurfaceMaterial::Flat { fill: REPP_YELLOW },
            accent: REPP_YELLOW,
            accent_text: REPP_ON_YELLOW,
            secondary_fill: Color::rgba(15, 23, 42, 12),
            text_primary: REPP_TEXT_DARK,
            text_muted: REPP_TEXT_MUTED_LIGHT,
            border: Color::rgba(15, 23, 42, 24),
            border_width: 1.0,
            radius_sm: 8.0,
            radius_md: 12.0,
            radius_lg: 16.0,
            space_sm: 8.0,
            space_md: 14.0,
            space_lg: 20.0,
            font_body: 14.0,
            font_title: 17.0,
            font_hero: 22.0,
            glass_spec: LiquidGlassSpec::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainTab {
    Workout = 0,
    History = 1,
    Nutrition = 2,
    Quests = 3,
    Profile = 4,
}

#[derive(Debug, Clone)]
pub enum ActiveModal {
    None,
    ExercisesLibrary,
    ExercisePicker { for_routine: bool },
    ExerciseDetail { exercise_id: usize },
    CreateRoutine,
    ViewRoutine { routine_idx: usize, stat_tab: usize },
    PlayerProfile,
    WorkoutComplete { workout_idx: usize, earned_xp: u32, leveled_up: bool },
}

#[derive(Debug, Clone)]
pub struct ActiveWorkoutState {
    pub name: String,
    pub elapsed_sec: f32,
    pub set_elapsed_sec: f32,
    pub exercises: Vec<WorkoutExercise>,
    pub rest_total_sec: f32,
    pub rest_remaining_sec: f32,
    pub rest_running: bool,
    pub rest_overlay_visible: bool,
    pub rest_waiting_start: bool,
    pub guided_mode: bool,
    pub guided_ex_idx: usize,
    pub guided_set_idx: usize,
    pub cancel_confirm_open: bool,
    pub minimized: bool,
}

#[derive(Debug, Clone)]
pub struct DraftRoutineState {
    pub name_idx: usize,
    pub custom_name: Option<String>,
    pub editing_routine_idx: Option<usize>,
    pub exercises: Vec<RoutineExercise>,
}

const ROUTINE_NAME_PRESETS: &[&str] = &[
    "Upper Body Power",
    "Lower Body Strength",
    "Push / Pull / Core",
    "Full Body Express",
    "Arm & Shoulder Hypertrophy",
];

#[derive(Debug, Clone, Copy)]
pub struct ThemeRevealAnim {
    pub from_dark: bool,
    pub to_dark: bool,
    pub origin: (f32, f32),
    pub elapsed: f32,
    pub duration: f32,
}

#[derive(Debug, Clone)]
pub struct NavEntry {
    pub tab: MainTab,
    pub modal: ActiveModal,
    pub scroll_y: f32,
}

#[derive(Debug, Clone)]
pub enum PendingRoute {
    Tab(MainTab),
    Modal(ActiveModal),
    Back,
}

#[derive(Debug, Clone)]
pub enum PageAnimPhase {
    Idle,
    Exiting {
        elapsed: f32,
        duration: f32,
        pending: PendingRoute,
    },
    Entering {
        elapsed: f32,
        duration: f32,
    },
}

#[derive(Debug, Clone)]
pub enum AppAction {
    SelectTab(usize),
    ToggleTheme,
    ToggleThemeAt(f32, f32),
    ToggleUnit,
    CycleStyle,
    StartEmptyWorkout,
    StartRoutine(usize),
    ResumeActiveWorkout,
    MinimizeActiveWorkout,
    DeleteRoutine(usize),
    OpenCreateRoutine,
    CycleDraftRoutineName,
    SaveDraftRoutine,
    CancelModal,
    OpenExercisesLibrary,
    OpenExercisePicker { for_routine: bool },
    OpenExerciseDetail(usize),
    PickExercise(usize),
    SelectMuscleFilter(usize),
    SelectEquipmentFilter(usize),
    FocusSearch,
    ClearSearch,
    ToggleSort,
    SetSort(bool),
    /// The index at the side is read by its position, not as a button.
    Index,
    Nothing,
    CloseSheet,
    SetRestTimer(f32),
    ToggleRestTimer,
    FinishWorkout,
    DiscardWorkout,
    AddSet(usize),
    RemoveSet(usize, usize),
    RemoveWorkoutExercise(usize),
    CycleSetType(usize, usize),
    DecWeight(usize, usize),
    IncWeight(usize, usize),
    DecReps(usize, usize),
    IncReps(usize, usize),
    ToggleSetDone(usize, usize),
    ToggleHistoryExpand(usize),
    AddPresetMeal(usize),
    DeleteFoodLog(usize),
    DecCustomKcal,
    IncCustomKcal,
    DecCustomProtein,
    IncCustomProtein,
    LogCustomMeal,
    SelectQuestSubTab(usize),
    ClaimQuest(usize),
    Dec1RmWeight,
    Inc1RmWeight,
    Dec1RmReps,
    Inc1RmReps,
    OpenPlayerProfile,
    OpenViewRoutine(usize),
    SelectViewRoutineStat(usize),
    StartRoutineSheet(usize),
    ToggleGuidedMode,
    GuidedPrevStep,
    GuidedNextStep,
    CompleteGuidedSet,
    OpenRestOverlay,
    CloseRestOverlay,
    AdjustRestTimer(f32),
    SkipRestTimer,
    OpenSetTypeSheet(usize, usize),
    SelectSetType(usize, usize, SetType),
    CloseSetTypeSheet,
    OpenCancelConfirm,
    CloseCancelConfirm,
    SetDefaultRestSec(u32),
    OpenTipsPopup,
    ToggleVideoPlay,
    ToggleVideoSpeed,
    ViewerTurn,
    ToggleDetailTab(usize),
    ToggleMuscleFilter,
    /// 0 = animation card, 1 = live camera card
    GuidedPage(u8),
    CameraFlip,
    CameraVoice,
    SetVoice(Gender),
    CameraAllow,
    ToggleCredits,
    OnboardingNext,
    OnboardingPrev,
    OnboardingComplete,
    OpenOnboarding,
    OpenEditRoutine(usize),
    DraftIncSets(usize),
    DraftDecSets(usize),
    DraftIncReps(usize),
    DraftDecReps(usize),
    DraftIncWeight(usize),
    DraftDecWeight(usize),
    DraftRemoveExercise(usize),
    SelectRoutineFilter(usize),
    SelectGender(Gender),
    PreviewGender(Gender),
    SetLanguage(Language),
    ShowTooltip(TooltipId),
    DismissTooltip,
}

pub struct ReppApp {
    pub exercises: Vec<Exercise>,
    pub data: AppData,
    pub storage_path: Option<PathBuf>,
    pub images: ImageCache,
    pub tab: MainTab,
    pub quest_sub_tab: usize,
    pub modal: ActiveModal,
    pub active_workout: Option<ActiveWorkoutState>,
    pub draft_routine: DraftRoutineState,
    pub muscle_filter_idx: usize,
    pub equipment_filter_idx: usize,
    /// Sections of the library and what they were made for.
    lib_key: String,
    pub(crate) lib: Vec<crate::search::Section>,
    /// Where each section starts, from the top of the page.
    pub(crate) lib_tops: Vec<f32>,
    pub(crate) sort_open: bool,
    pub(crate) index: SectionIndexState,
    pub index_tag: Option<WidgetTag>,
    pub(crate) index_rect: Rect,
    pub(crate) caret: f32,
    tabs: TabBarState,
    pressed: (Option<WidgetTag>, String, f32),
    pub sheet: SheetState,
    pub(crate) sheet_kind: Option<crate::app::screens::sheets::SheetKind>,
    pub(crate) sheet_rows: Vec<f32>,
    pub(crate) sheet_size: (f32, f32, f32),
    pub(crate) sheet_handle: Option<WidgetTag>,
    pub(crate) sheet_speed: f32,
    pub(crate) grab: Option<crate::app::screens::sheets::Grab>,
    pub expanded_workout_idx: Option<usize>,
    pub custom_kcal: u32,
    pub custom_protein: u32,
    pub calc_weight_kg: f32,
    pub calc_reps: u32,
    pub scroll: ScrollViewState,
    pub scroll_velocity: f32,
    pub last_content_h: f32,
    pub last_viewport_h: f32,
    pub video_playing: bool,
    pub video_speed: f32,
    /// Live 3D view: which exercise, how far it is turned, where in the movement.
    pub viewer_id: usize,
    pub viewer_yaw: f32,
    pub viewer_pitch: f32,
    pub viewer_clock: f32,
    pub viewer_tag: Option<WidgetTag>,
    pub viewer_turn_to: Option<f32>,
    /// Opened part of the exercise page: 0 none, 1 steps, 2 tips.
    pub muscles_open: bool,
    pub live_pose_enabled: bool,
    pub live: crate::live::Live,
    /// The live card is in view, so the camera should run.
    pub cam_wanted: bool,
    /// Counting for the current set, and which set that is.
    pub cam_set: crate::live::Set,
    cam_key: (usize, usize, usize),
    cam_clock: f32,
    cam_retry: bool,
    voice: crate::voice::Voice,
    /// What is typed into the search field; kept when the page is left.
    pub query: String,
    pub typing: bool,
    keyboard: Option<bool>,
    /// The user changed the number by hand, so the camera count is not used for this set.
    pub cam_manual: bool,
    pub cam_back: bool,
    /// What the coach saw last: exercise, set, resting, rest over.
    coach: (usize, usize, bool, bool, bool),
    coach_idle: f32,
    /// Which card of the set is in view (0 animation, 1 live), and where it is heading.
    pub guided_page: f32,
    pub guided_page_to: f32,
    guided_dragging: bool,
    pub pager_step: f32,
    pub pager_tag: Option<WidgetTag>,
    cam_refused: u32,
    pub pending_open_settings: bool,
    pub credits_open: bool,
    pub onboarding_step: usize,
    pub show_onboarding: bool,
    pub show_gender_picker: bool,
    pub active_tooltip: Option<TooltipId>,
    pub nav_stack: Vec<NavEntry>,
    pub routine_filter_idx: usize,
    pub pending_haptic_ms: Option<u32>,
    pub safe_top: f32,
    pub safe_bottom: f32,
    // Animations
    pub nav_anim: SyndrixNavAnim,
    pub view_anim: Spring1D,
    pub rest_progress: Spring1D,
    pub cal_progress: Spring1D,
    pub xp_progress: Spring1D,
    pub rest_fade: Spring1D,
    pub pulse_phase: f32,
    pub bg_phase: f32,
    pub ui_anim_sec: f32,
    pub theme_reveal: Option<ThemeRevealAnim>,
    pub page_anim: PageAnimPhase,
    pub last_screen_w: f32,
    pub last_screen_h: f32,
    tag_actions: Vec<(u32, AppAction)>,
    next_tag: u32,
}

impl ReppApp {
    pub fn new(data_dir: Option<&std::path::Path>, asset_loader: Box<dyn AssetLoader>) -> Self {
        let exercises = load_exercises();
        let (data, storage_path) = load_or_init(data_dir, &exercises);
        let show_onboarding = !data.onboarding_completed;
        let show_gender_picker = !data.gender_chosen;
        let init_xp = data.player.level_progress();
        let images = ImageCache::new(asset_loader, &exercises);
        Self {
            exercises,
            data,
            storage_path,
            images,
            tab: MainTab::Workout,
            quest_sub_tab: 0,
            modal: ActiveModal::None,
            active_workout: None,
            draft_routine: DraftRoutineState {
                name_idx: 0,
                custom_name: None,
                editing_routine_idx: None,
                exercises: Vec::new(),
            },
            muscle_filter_idx: 0,
            equipment_filter_idx: 0,
            lib_key: String::from("-"),
            lib: Vec::new(),
            lib_tops: Vec::new(),
            sort_open: false,
            index: Default::default(),
            index_tag: None,
            index_rect: Rect::new(0.0, 0.0, 1.0, 1.0),
            caret: 0.0,
            tabs: TabBarState::new(0),
            pressed: (None, String::new(), 0.0),
            sheet: Default::default(),
            sheet_kind: None,
            sheet_rows: Vec::new(),
            sheet_size: (300.0, 300.0, 200.0),
            sheet_handle: None,
            sheet_speed: 0.0,
            grab: None,
            expanded_workout_idx: None,
            custom_kcal: 450,
            custom_protein: 35,
            calc_weight_kg: 80.0,
            calc_reps: 5,
            scroll: ScrollViewState::default(),
            scroll_velocity: 0.0,
            last_content_h: 800.0,
            last_viewport_h: 700.0,
            video_playing: true,
            video_speed: 1.0,
            viewer_id: 0,
            viewer_yaw: 0.0,
            viewer_pitch: 8.0,
            viewer_clock: 0.0,
            viewer_tag: None,
            viewer_turn_to: None,
            muscles_open: false,
            live_pose_enabled: false,
            live: Default::default(),
            cam_wanted: false,
            cam_set: Default::default(),
            cam_key: (usize::MAX, 0, 0),
            cam_clock: 0.0,
            cam_retry: false,
            voice: Default::default(),
            query: String::new(),
            typing: false,
            keyboard: None,
            cam_manual: false,
            cam_back: false,
            coach: Default::default(),
            coach_idle: 0.0,
            guided_page: 0.0,
            guided_page_to: 0.0,
            guided_dragging: false,
            pager_step: 0.0,
            pager_tag: None,
            cam_refused: 0,
            pending_open_settings: false,
            credits_open: false,
            onboarding_step: 0,
            show_onboarding,
            show_gender_picker,
            active_tooltip: None,
            nav_stack: Vec::with_capacity(32),
            routine_filter_idx: 0,
            pending_haptic_ms: None,
            safe_top: 34.0,
            safe_bottom: 16.0,
            nav_anim: SyndrixNavAnim::new(0),
            view_anim: Spring1D::new(1.0, 16.0),
            rest_progress: Spring1D::new(1.0, 14.0),
            cal_progress: Spring1D::new(0.0, 12.0),
            xp_progress: Spring1D::new(init_xp, 12.0),
            rest_fade: Spring1D::new(0.0, 14.0),
            pulse_phase: 0.0,
            bg_phase: 0.0,
            ui_anim_sec: 0.0,
            theme_reveal: None,
            page_anim: PageAnimPhase::Idle,
            last_screen_w: 412.0,
            last_screen_h: 915.0,
            tag_actions: Vec::with_capacity(256),
            next_tag: 100,
        }
    }

    fn alloc_tag(&mut self, action: AppAction) -> WidgetTag {
        let id = self.next_tag;
        self.next_tag += 1;
        self.tag_actions.push((id, action));
        WidgetTag(id)
    }

    fn trigger_view_entrance(&mut self) {
        self.view_anim.current = 0.0;
        self.view_anim.set_target(1.0);
        self.scroll.offset_y = 0.0;
        self.scroll_velocity = 0.0;
        self.page_anim = PageAnimPhase::Entering {
            elapsed: 0.0,
            duration: 0.38,
        };
    }

    fn transition_to_route(&mut self, pending: PendingRoute) {
        self.scroll_velocity = 0.0;
        match &mut self.page_anim {
            PageAnimPhase::Exiting {
                pending: existing, ..
            } => {
                *existing = pending;
            }
            _ => {
                self.page_anim = PageAnimPhase::Exiting {
                    elapsed: 0.0,
                    duration: 0.10,
                    pending,
                };
            }
        }
    }

    fn push_nav_history(&mut self) {
        self.set_typing(false);
        if matches!(self.modal, ActiveModal::WorkoutComplete { .. }) {
            return;
        }
        if let Some(last) = self.nav_stack.last() {
            if last.tab == self.tab
                && std::mem::discriminant(&last.modal) == std::mem::discriminant(&self.modal)
            {
                let same = match (&last.modal, &self.modal) {
                    (
                        ActiveModal::ExerciseDetail { exercise_id: a },
                        ActiveModal::ExerciseDetail { exercise_id: b },
                    ) => a == b,
                    (
                        ActiveModal::ViewRoutine { routine_idx: a, .. },
                        ActiveModal::ViewRoutine { routine_idx: b, .. },
                    ) => a == b,
                    _ => true,
                };
                if same {
                    return;
                }
            }
        }
        if self.nav_stack.len() >= 32 {
            self.nav_stack.remove(0);
        }
        self.nav_stack.push(NavEntry {
            tab: self.tab,
            modal: self.modal.clone(),
            scroll_y: self.scroll.offset_y,
        });
    }

    fn pop_nav_history(&mut self) -> bool {
        if let Some(prev) = self.nav_stack.pop() {
            self.tab = prev.tab;
            self.modal = prev.modal;
            self.nav_anim.set_target(self.tab as usize);
            self.trigger_view_entrance();
            self.scroll.offset_y = prev.scroll_y;
            return true;
        }
        if !matches!(self.modal, ActiveModal::None) {
            self.modal = ActiveModal::None;
            self.trigger_view_entrance();
            return true;
        }
        if self.tab != MainTab::Workout {
            self.tab = MainTab::Workout;
            self.nav_anim.set_target(0);
            self.trigger_view_entrance();
            return true;
        }
        false
    }

    fn commit_pending_route(&mut self, pending: PendingRoute) {
        match pending {
            PendingRoute::Back => {
                let _ = self.pop_nav_history();
                return;
            }
            PendingRoute::Tab(next_tab) => {
                if self.tab != next_tab || !matches!(self.modal, ActiveModal::None) {
                    self.push_nav_history();
                }
                self.modal = ActiveModal::None;
                if let Some(ref mut w) = self.active_workout {
                    if next_tab != MainTab::Workout {
                        w.minimized = true;
                    }
                }
                self.tab = next_tab;
            }
            PendingRoute::Modal(next_modal) => {
                if !matches!(next_modal, ActiveModal::None) {
                    self.push_nav_history();
                }
                self.modal = next_modal;
            }
        }
        self.trigger_view_entrance();
    }

    pub fn trigger_theme_toggle(&mut self, ox: f32, oy: f32) {
        let from_dark = self.data.dark_mode;
        let to_dark = !from_dark;
        self.data.dark_mode = to_dark;
        self.save();
        self.theme_reveal = Some(ThemeRevealAnim {
            from_dark,
            to_dark,
            origin: (ox.clamp(0.04, 0.96), oy.clamp(0.02, 0.98)),
            elapsed: 0.0,
            duration: 0.36,
        });
        self.pending_haptic_ms = Some(14);
    }

    pub fn tick(&mut self, dt_sec: f32, input: &InteractionEngine) -> bool {
        let dt = dt_sec.clamp(0.001, 0.05);
        // clocks follow real time, also after slow frames or a while in the background
        let real = dt_sec.clamp(0.0, 4.0 * 3600.0);
        self.bg_phase = (self.bg_phase + dt * 0.45) % std::f32::consts::TAU;
        self.ui_anim_sec += dt;
        if self.video_playing {
            self.viewer_clock += dt_sec.clamp(0.0, 0.5) * self.video_speed;
        }
        if self.active_workout.is_none() {
            self.guided_page = 0.0;
            self.guided_page_to = 0.0;
            self.live_pose_enabled = false;
        } else if !self.guided_dragging && self.guided_page != self.guided_page_to {
            let d = self.guided_page_to - self.guided_page;
            self.guided_page += d * (1.0 - (-14.0 * dt_sec.clamp(0.0, 0.05)).exp());
            if d.abs() < 0.004 {
                self.guided_page = self.guided_page_to;
            }
        }
        if let Some(to) = self.viewer_turn_to {
            let d = to - self.viewer_yaw;
            self.viewer_yaw += d * (1.0 - (-9.0 * dt).exp());
            if d.abs() < 0.4 {
                self.viewer_yaw = to % 360.0;
                self.viewer_turn_to = None;
            }
        }
        self.follow_camera(real);
        let mut moving = true;
        let _ = motion::sync(input.hovered, input.captured, dt, false);
        self.coach(real);
        self.tabs.select(match self.tab as usize { 0 => 0, 1 => 1, 2 => 2, _ => 3 });
        moving |= self.tabs.step(dt, false);
        moving |= self.step_sheet(dt);
        if self.typing {
            self.caret = (self.caret + dt) % 1.06;
            moving = true;
        }
        // pressed at the touch, eased back when it ends
        match input.captured {
            Some(t) => {
                if self.pressed.0 != Some(t) {
                    self.pressed = (Some(t), self.action_name(t), 1.0);
                }
            }
            None if self.pressed.2 > 0.0 => {
                self.pressed.2 = if self.pressed.2 > 0.02 { self.pressed.2 * (-11.0 * dt).exp() } else { 0.0 };
                moving = true;
            }
            _ => {}
        }
        if self.index_tag.is_some() {
            let top = self.scroll.offset_y + 40.0;
            let at = self.lib_tops.iter().rposition(|t| *t <= top).unwrap_or(0);
            if self.scroll_velocity.abs() > 40.0 || self.grab.is_some() {
                self.index.wake();
            }
            moving |= self.index.step(at, dt, false);
        }

        let mut rest_vis = false;
        if let Some(ref mut w) = self.active_workout {
            if !w.rest_waiting_start {
                w.elapsed_sec += real;
                if !w.rest_overlay_visible {
                    w.set_elapsed_sec += real;
                }
            }
            moving = true;
            if w.rest_running && w.rest_remaining_sec > 0.0 {
                w.rest_remaining_sec = (w.rest_remaining_sec - real).max(0.0);
                if w.rest_remaining_sec <= 0.0 {
                    w.rest_running = false;
                    if w.rest_overlay_visible {
                        w.rest_waiting_start = true;
                    }
                    self.pending_haptic_ms = Some(60);
                }
            }
            rest_vis = w.rest_overlay_visible;
            let frac = if w.rest_total_sec > 0.0 {
                (w.rest_remaining_sec / w.rest_total_sec).clamp(0.0, 1.0)
            } else {
                0.0
            };
            self.rest_progress.set_target(frac);
        }
        self.rest_fade.set_target(if rest_vis { 1.0 } else { 0.0 });
        if rest_vis {
            self.pulse_phase = (self.pulse_phase + dt * std::f32::consts::TAU) % std::f32::consts::TAU;
            moving = true;
        }

        let tot_cal: u32 = self.data.food_logs.iter().map(|f| f.calories).sum();
        let cal_frac =
            (tot_cal as f32 / self.data.nutrition_target.calories.max(1) as f32).clamp(0.0, 1.0);
        self.cal_progress.set_target(cal_frac);
        self.xp_progress.set_target(self.data.player.level_progress());
        let target_tab_idx = match &self.page_anim {
            PageAnimPhase::Exiting { pending: PendingRoute::Tab(t), .. } => *t as usize,
            _ => self.tab as usize,
        };
        self.nav_anim.set_target(target_tab_idx);

        moving |= self.nav_anim.step(dt);
        moving |= self.view_anim.step(dt, false);
        moving |= self.rest_progress.step(dt, false);
        moving |= self.cal_progress.step(dt, false);
        moving |= self.xp_progress.step(dt, false);
        moving |= self.rest_fade.step(dt, false);

        if let Some(ref mut tr) = self.theme_reveal {
            tr.elapsed += dt;
            if tr.elapsed >= tr.duration {
                self.theme_reveal = None;
            } else {
                moving = true;
            }
        }

        let mut commit_route: Option<PendingRoute> = None;
        match &mut self.page_anim {
            PageAnimPhase::Idle => {}
            PageAnimPhase::Exiting {
                elapsed,
                duration,
                pending,
            } => {
                *elapsed += dt;
                if *elapsed >= *duration {
                    commit_route = Some(pending.clone());
                }
                moving = true;
            }
            PageAnimPhase::Entering { elapsed, duration } => {
                *elapsed += dt;
                if *elapsed >= *duration {
                    self.page_anim = PageAnimPhase::Idle;
                } else {
                    moving = true;
                }
            }
        }
        if let Some(pending) = commit_route {
            self.commit_pending_route(pending);
            moving = true;
        }

        if self.scroll_velocity.abs() > 1.5 {
            self.scroll_by(self.scroll_velocity * dt);
            self.scroll_velocity *= (-5.2 * dt).exp();
            moving = true;
        } else {
            self.scroll_velocity = 0.0;
        }

        moving
    }

    pub fn has_blocking_overlay(&self) -> bool {
        if self.active_tooltip.is_some() || self.show_gender_picker || self.show_onboarding || self.sheet.visible() {
            return true;
        }
        if let Some(ref aw) = self.active_workout {
            if !aw.minimized
                && (aw.rest_overlay_visible
                    || aw.cancel_confirm_open)
            {
                return true;
            }
        }
        false
    }

    pub fn scroll_by(&mut self, dy: f32) {
        if self.has_blocking_overlay() {
            self.scroll_velocity = 0.0;
            return;
        }
        self.scroll
            .scroll_by(dy, self.last_content_h, self.last_viewport_h);
    }

    fn save(&self) {
        save(&self.data, self.storage_path.as_ref());
    }

    #[inline]
    /// Opens the camera; permission is already there.
    pub fn start_camera(&mut self) {
        self.cam_refused = 0;
        let images = &self.images;
        self.live.load_models(|p| images.bytes(p));
        self.live.start(self.cam_back);
    }
    pub fn camera_refused(&mut self) {
        if self.live.state() != crate::live::CamState::Refused {
            self.cam_refused += 1;
            self.live.shared.set_state(crate::live::CamState::Refused);
        }
    }
    pub fn take_camera_retry(&mut self) -> bool {
        std::mem::take(&mut self.cam_retry)
    }
    /// Feeds the newest answer of the pose finder to the counter.
    fn follow_camera(&mut self, dt: f32) {
        self.cam_clock += dt;
        if !self.cam_wanted {
            return;
        }
        let Some(aw) = &self.active_workout else { return };
        let (ei, si) = (aw.guided_ex_idx, aw.guided_set_idx);
        let Some((id, set, counts)) = aw.exercises.get(ei).and_then(|e| Some((e.exercise_id, e.sets.get(si)?, matches!(e.tracking, TrackingType::BodyweightReps | TrackingType::WeightReps)))) else { return };
        let target = set.reps;
        if self.cam_key != (id, ei, si) {
            self.cam_key = (id, ei, si);
            self.cam_set = crate::live::Set::new(if counts { crate::exercise_db::rep_signal(id) } else { None });
        }
        if let Some(p) = self.live.take_pose() {
            if let Some(say) = self.cam_set.update(p, target, self.cam_clock) {
                if matches!(say, crate::live::Say::Count(_) | crate::live::Say::Done) {
                    self.pending_haptic_ms = Some(18);
                }
                if self.data.voice_on {
                    self.voice.say(&[say.into()], self.data.language, true);
                }
            }
        }
    }

    fn action_name(&self, t: WidgetTag) -> String {
        self.tag_actions.iter().find(|a| a.0 == t.0).map(|a| format!("{:?}", a.1)).unwrap_or_default()
    }
    /// Shows the touched control pressed, as long as it is still the same one.
    fn draw_pressed(&self, scene: &mut Scene) {
        let (Some(t), name, k) = (&self.pressed.0, &self.pressed.1, self.pressed.2) else { return };
        if k > 0.01 && !name.is_empty() && !matches!(name.as_str(), "Index" | "Nothing" | "CloseSheet") && Some(*t) != self.viewer_tag && Some(*t) != self.pager_tag && self.action_name(*t) == *name {
            show_pressed(scene, *t, k, theme::palette(self.data.dark_mode).accent);
        }
    }
    /// Sections of the library for the present filters, made anew only when something changed.
    pub(crate) fn library(&mut self) {
        let (muscle, equip) = (MUSCLE_FILTERS[self.muscle_filter_idx], EQUIPMENT_FILTERS[self.equipment_filter_idx]);
        let key = format!("{}|{muscle}|{equip}|{}", self.query.trim(), self.data.library_az);
        if key == self.lib_key {
            return;
        }
        let list: Vec<&Exercise> = self.exercises.iter().filter(|e| (muscle == "All" || e.primary_muscle.eq_ignore_ascii_case(muscle)) && (equip == "All" || e.equipment.eq_ignore_ascii_case(equip))).collect();
        self.lib = if !self.query.trim().is_empty() {
            vec![crate::search::Section { title: String::new(), ids: crate::search::search(&list, &self.query) }]
        } else if self.data.library_az {
            crate::search::by_letter(&list)
        } else {
            crate::search::by_muscle(&list)
        };
        self.lib_key = key;
    }
    /// Jumps to the section under the finger.
    pub(crate) fn index_to(&mut self, y: f32) {
        let i = section_at(self.index_rect, self.lib_tops.len(), y);
        if let Some(t) = self.lib_tops.get(i) {
            let to = if i == 0 { 0.0 } else { (t - 8.0).clamp(0.0, (self.last_content_h - self.last_viewport_h).max(0.0)) };
            if (to - self.scroll.offset_y).abs() > 1.0 {
                self.scroll.offset_y = to;
                self.pending_haptic_ms = Some(4);
            }
            self.scroll_velocity = 0.0;
            self.index.wake();
        }
    }

    // ---- the coach's voice
    /// Follows the workout and says what comes next. Runs every frame and only looks for changes.
    fn coach(&mut self, dt: f32) {
        use crate::voice::{speaker, Line};
        self.coach_idle += dt;
        let Some(w) = self.active_workout.as_ref().filter(|_| self.data.voice_on) else {
            if self.coach.4 {
                self.coach = Default::default();
                self.coach_idle = 0.0;
                if !self.data.voice_on {
                    self.voice.stop();
                }
            }
            // the model stays a moment longer, so that the last words are said
            if self.coach_idle > 14.0 {
                self.voice.close();
                self.coach_idle = 0.0;
            }
            return;
        };
        let at = if w.guided_mode {
            Some((w.guided_ex_idx, w.guided_set_idx))
        } else {
            w.exercises.iter().enumerate().find_map(|(e, x)| x.sets.iter().position(|s| !s.completed).map(|s| (e, s)))
        };
        let resting = w.rest_running && w.rest_overlay_visible;
        let now = (at.map_or(usize::MAX, |a| a.0), at.map_or(0, |a| a.1), resting, w.rest_waiting_start, true);
        if now == self.coach {
            return;
        }
        let was = std::mem::replace(&mut self.coach, now);
        let next = at.and_then(|(e, s)| {
            let x = w.exercises.get(e)?;
            let set = x.sets.get(s)?;
            let (reps, secs) = if matches!(x.tracking, TrackingType::WeightReps | TrackingType::BodyweightReps) { (set.reps, 0) } else { (0, set.duration_sec) };
            Some(if s == 0 {
                Line::Next { name: x.exercise_name.clone(), sets: x.sets.len() as u32, reps, secs }
            } else {
                Line::SetNext { at: s as u32 + 1, of: x.sets.len() as u32, reps, secs }
            })
        });
        let rest = w.rest_total_sec.round() as u32;
        let target = at.and_then(|(e, s)| w.exercises.get(e)?.sets.get(s)).map_or(0, |s| s.reps);
        let guided = w.guided_mode;
        // what follows this set, to have it ready
        let after = at.and_then(|(e, s)| {
            let x = w.exercises.get(e)?;
            let of = x.sets.len();
            let (x, s) = if s + 1 < of { (x, s + 1) } else { (w.exercises.get(e + 1)?, 0) };
            let set = x.sets.get(s)?;
            let (reps, secs) = if matches!(x.tracking, TrackingType::WeightReps | TrackingType::BodyweightReps) { (set.reps, 0) } else { (0, set.duration_sec) };
            Some(if s == 0 { Line::Next { name: x.exercise_name.clone(), sets: x.sets.len() as u32, reps, secs } } else { Line::SetNext { at: s as u32 + 1, of: of as u32, reps, secs } })
        });
        let lang = self.data.language;
        let images = &self.images;
        self.voice.open(speaker(self.data.gender, self.data.voice), || images.share());
        if resting && !was.2 {
            let mut l = vec![Line::Rest(rest)];
            l.extend(next);
            self.voice.say(&l, lang, was.4 && !self.live_pose_enabled);
        } else if now.3 && !was.3 {
            self.voice.say(&[Line::GoOn], lang, true);
        } else if guided && !resting && !was.2 && !was.3 && (now.0, now.1) != (was.0, was.1) || (guided && !was.4) {
            if let Some(n) = next {
                self.voice.say(&[n], lang, true);
            }
        } else if was.2 && !resting {
            self.voice.stop();
        }
        if (now.0, now.1) != (was.0, was.1) || !was.4 {
            let mut l: Vec<Line> = after.into_iter().collect();
            l.insert(0, Line::Rest(self.data.default_rest_sec.max(15)));
            l.push(Line::GoOn);
            if self.live_pose_enabled {
                l.extend((1..=target.min(30)).map(Line::Count));
                l.push(Line::SetDone);
            }
            self.voice.prepare(&l, lang);
        }
    }

    // ---- typing
    pub fn type_text(&mut self, t: &str) {
        if self.typing && self.query.chars().count() < 40 {
            self.query.extend(t.chars().filter(|c| !c.is_control()));
            self.query_changed();
        }
    }
    pub fn type_back(&mut self) {
        if self.typing && self.query.pop().is_some() {
            self.query_changed();
        }
    }
    pub fn type_done(&mut self) {
        self.set_typing(false);
    }
    pub(crate) fn set_typing(&mut self, on: bool) {
        if self.typing != on {
            self.typing = on;
            self.keyboard = Some(on);
        }
    }
    pub(crate) fn query_changed(&mut self) {
        self.scroll.offset_y = 0.0;
        self.scroll_velocity = 0.0;
    }
    /// Show (true) or hide (false) the phone's keyboard, once.
    pub fn take_keyboard(&mut self) -> Option<bool> {
        self.keyboard.take()
    }

    fn new_camera_set(&mut self) {
        self.cam_key = (usize::MAX, 0, 0);
        self.cam_set = Default::default();
        self.cam_manual = false;
    }
    /// What the camera counted, when it should be used for the current set.
    pub(crate) fn camera_count(&self) -> Option<u32> {
        (self.live_pose_enabled && !self.cam_manual && self.cam_set.reps() > 0).then(|| self.cam_set.reps())
    }

    pub(crate) fn tr(&self, en: &'static str) -> &'static str {
        i18n::tr(self.data.language, en)
    }

    pub(crate) fn draw_tooltip_btn(
        &mut self,
        scene: &mut Scene,
        parent: Option<ElementId>,
        x: f32,
        y: f32,
        tip: TooltipId,
        pal: &theme::ReppPalette,
    ) {
        let sz = 22.0;
        let tag = self.alloc_tag(AppAction::ShowTooltip(tip));
        let btn = scene.insert(
            parent,
            Rect::new(x, y, sz, sz),
            Primitive::Circle {
                cx: sz * 0.5,
                cy: sz * 0.5,
                radius: sz * 0.5,
                fill: if pal.dark {
                    Color::rgba(250, 204, 21, 24)
                } else {
                    Color::rgba(15, 23, 42, 16)
                },
                stroke: Some((
                    if pal.dark {
                        Color::rgba(250, 204, 21, 110)
                    } else {
                        Color::rgba(15, 23, 42, 65)
                    },
                    1.0,
                )),
            },
        );
        scene.set_interactive(btn, tag, true);
        label_weighted(
            scene,
            Some(btn),
            Rect::new(0.0, 0.0, sz, sz),
            "?",
            3,
            12.0,
            if pal.dark { pal.accent } else { pal.text_primary },
            TextAlign::Center,
            VerticalAlign::Center,
        );
    }

    pub(crate) fn build_tooltip_overlay(
        &mut self,
        scene: &mut Scene,
        root: ElementId,
        w: f32,
        h: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
        tip: TooltipId,
    ) {
        let pal = theme::palette(self.data.dark_mode);
        let dismiss_tag = self.alloc_tag(AppAction::DismissTooltip);
        let bd = blur_backdrop(
            scene,
            Some(root),
            Rect::new(0.0, 0.0, w, h),
            1.0,
            if pal.dark {
                Color::rgba(2, 6, 23, 195)
            } else {
                Color::rgba(15, 23, 42, 155)
            },
            18.0,
            1.0,
        );
        scene.set_interactive(bd, dismiss_tag, true);

        let (title, body) = tip.content(self.data.language, self.exercises.len());
        let card_w = (w - 40.0).min(364.0);
        let inner_w = card_w - 40.0;
        let char_div = if self.data.language == Language::Tamil { 8.8 } else { 7.5 };
        let approx_chars_per_line = (inner_w / char_div).max(18.0);
        let est_lines = ((body.chars().count() as f32) / approx_chars_per_line).ceil().max(2.0) + 0.5;
        let body_h = (est_lines * 21.0 + 18.0).clamp(64.0, 190.0);
        let card_h = 138.0 + body_h;
        let card_x = (w - card_w) * 0.5;
        let card_y = ((h - card_h) * 0.5).max(self.safe_top + 32.0);

        let mut glass_mat = GlassMaterial::frosted()
            .blur(26.0)
            .clarity(0.28)
            .edge_glow(0.48);
        glass_mat.tint = if pal.dark {
            Color::rgba(15, 23, 42, 230)
        } else {
            Color::rgba(255, 255, 255, 238)
        };
        glass_mat.tint_opacity = if pal.dark { 0.86 } else { 0.92 };
        let modal = glass_panel(
            scene,
            Some(root),
            Rect::new(card_x, card_y, card_w, card_h),
            24.0,
            glass_mat,
            Some(theme::with_alpha(pal.accent, 140)),
        );
        scene.set_interactive(modal, WidgetTag(999_992), false);

        // Emblem + Title row
        let badge = scene.insert(
            Some(modal),
            Rect::new(20.0, 20.0, 32.0, 32.0),
            Primitive::Circle {
                cx: 16.0,
                cy: 16.0,
                radius: 16.0,
                fill: theme::with_alpha(pal.accent, 34),
                stroke: Some((theme::with_alpha(pal.accent, 140), 1.2)),
            },
        );
        label_weighted(
            scene,
            Some(badge),
            Rect::new(0.0, 0.0, 32.0, 32.0),
            "?",
            3,
            16.0,
            pal.accent,
            TextAlign::Center,
            VerticalAlign::Center,
        );
        label_weighted(
            scene,
            Some(modal),
            Rect::new(62.0, 20.0, inner_w - 42.0, 32.0),
            &title,
            3,
            16.0,
            pal.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );

        wrapped_text(
            scene,
            Some(modal),
            20.0,
            66.0,
            inner_w,
            &body,
            0,
            13.5,
            20.0,
            pal.text_muted,
        );

        let ok_tag = self.alloc_tag(AppAction::DismissTooltip);
        let ok_lbl = self.tr("Got it");
        theme::primary_cta(
            scene,
            Some(modal),
            Rect::new(20.0, card_h - 60.0, inner_w, 42.0),
            ok_lbl,
            Some(NavIcon::Check),
            ok_tag,
            &pal,
            input,
        );
    }

    fn weight_unit(&self) -> &'static str {
        if self.data.use_lbs {
            "lbs"
        } else {
            "kg"
        }
    }

    fn display_weight(&self, kg: f32) -> f32 {
        if self.data.use_lbs {
            kg * 2.20462
        } else {
            kg
        }
    }

    fn weight_step(&self) -> f32 {
        if self.data.use_lbs {
            5.0 / 2.20462
        } else {
            2.5
        }
    }

    fn rank_letter(&self) -> &'static str {
        match self.data.player.level() {
            1..=2 => "E",
            3..=5 => "D",
            6..=9 => "C",
            10..=14 => "B",
            15..=20 => "A",
            _ => "S",
        }
    }

    fn format_mmss(secs: u64) -> String {
        let m = secs / 60;
        let s = secs % 60;
        format!("{m:02}:{s:02}")
    }

    /// Settles on the animation (0) or the live camera (1).
    fn go_to_card(&mut self, to: f32) {
        if to != self.guided_page_to {
            self.new_camera_set();
        }
        self.guided_page_to = to;
        self.live_pose_enabled = to > 0.5;
    }
    /// A sideways finger movement that began on a card: changes the card during a set,
    /// turns the figure everywhere else.
    pub fn drag_card(&mut self, dx: f32, dy: f32) {
        if self.pager_step > 0.0 {
            self.guided_dragging = true;
            self.guided_page = (self.guided_page - dx / self.pager_step).clamp(-0.06, 1.06);
        } else {
            self.turn_viewer(dx, dy);
        }
    }
    /// `dx` is the whole way the finger went.
    pub fn drag_card_end(&mut self, dx: f32) {
        if !std::mem::take(&mut self.guided_dragging) {
            return;
        }
        let to = if dx < -40.0 { 1.0 } else if dx > 40.0 { 0.0 } else { self.guided_page_to };
        self.go_to_card(to);
    }

    /// Turns the live figure with the finger.
    pub fn turn_viewer(&mut self, dx: f32, dy: f32) {
        self.viewer_turn_to = None;
        self.viewer_yaw -= dx * 0.55;
        self.viewer_pitch = (self.viewer_pitch + dy * 0.22).clamp(-8.0, 55.0);
    }

    pub fn handle_action(
        &mut self,
        action: InputAction,
        _input: &InteractionEngine,
        redraw: &mut bool,
    ) {
        match action {
            InputAction::Scroll { dy, .. } => {
                self.scroll_by(dy as f32 * 24.0);
                *redraw = true;
            }
            InputAction::Click { tag } => {
                if let Some((_, app_action)) = self
                    .tag_actions
                    .iter()
                    .find(|(id, _)| *id == tag.0)
                    .cloned()
                {
                    self.apply_action(app_action);
                    *redraw = true;
                }
            }
            _ => {}
        }
    }

    pub fn apply_action(&mut self, action: AppAction) {
        match action {
            AppAction::SelectTab(idx) => {
                let next_tab = match idx {
                    0 => MainTab::Workout,
                    1 => MainTab::History,
                    2 => MainTab::Nutrition,
                    3 => MainTab::Quests,
                    _ => MainTab::Profile,
                };
                if self.tab != next_tab || !matches!(self.modal, ActiveModal::None) {
                    self.nav_anim.set_target(next_tab as usize);
                    self.transition_to_route(PendingRoute::Tab(next_tab));
                } else {
                    self.scroll.offset_y = 0.0;
                }
            }
            AppAction::ToggleTheme => {
                self.trigger_theme_toggle(0.91, 0.048);
            }
            AppAction::ToggleThemeAt(ox, oy) => {
                self.trigger_theme_toggle(ox, oy);
            }
            AppAction::ToggleUnit => {
                self.data.use_lbs = !self.data.use_lbs;
                self.save();
            }
            AppAction::CycleStyle => {
                self.data.style_index = (self.data.style_index + 1) % 8;
                self.save();
            }
            AppAction::StartEmptyWorkout => {
                let def_rest = self.data.default_rest_sec.max(15) as f32;
                self.active_workout = Some(ActiveWorkoutState {
                    name: "Quick Workout".to_string(),
                    elapsed_sec: 0.0,
                    set_elapsed_sec: 0.0,
                    exercises: Vec::new(),
                    rest_total_sec: def_rest,
                    rest_remaining_sec: def_rest,
                    rest_running: false,
                    rest_overlay_visible: false,
                    rest_waiting_start: false,
                    guided_mode: false,
                    guided_ex_idx: 0,
                    guided_set_idx: 0,
                    cancel_confirm_open: false,
                    minimized: false,
                });
                self.modal = ActiveModal::None;
                self.tab = MainTab::Workout;
                self.trigger_view_entrance();
            }
            AppAction::StartRoutine(idx) => {
                self.start_routine_with_mode(idx, true);
            }
            AppAction::StartRoutineSheet(idx) => {
                self.start_routine_with_mode(idx, false);
            }
            AppAction::ResumeActiveWorkout => {
                if let Some(ref mut w) = self.active_workout {
                    w.minimized = false;
                }
                self.modal = ActiveModal::None;
                self.tab = MainTab::Workout;
                self.trigger_view_entrance();
            }
            AppAction::MinimizeActiveWorkout => {
                if let Some(ref mut w) = self.active_workout {
                    w.minimized = true;
                }
                self.trigger_view_entrance();
            }
            AppAction::DeleteRoutine(idx) => {
                if idx < self.data.routines.len() {
                    self.data.routines.remove(idx);
                    self.save();
                }
                if matches!(self.modal, ActiveModal::CreateRoutine | ActiveModal::ViewRoutine { .. }) {
                    self.modal = ActiveModal::None;
                    self.trigger_view_entrance();
                }
            }
            AppAction::OpenCreateRoutine => {
                self.push_nav_history();
                self.draft_routine = DraftRoutineState {
                    name_idx: self.data.routines.len() % ROUTINE_NAME_PRESETS.len(),
                    custom_name: None,
                    editing_routine_idx: None,
                    exercises: Vec::new(),
                };
                self.modal = ActiveModal::CreateRoutine;
                self.trigger_view_entrance();
            }
            AppAction::OpenEditRoutine(idx) => {
                if let Some(r) = self.data.routines.get(idx).cloned() {
                    self.push_nav_history();
                    self.draft_routine = DraftRoutineState {
                        name_idx: idx % ROUTINE_NAME_PRESETS.len(),
                        custom_name: Some(r.name),
                        editing_routine_idx: Some(idx),
                        exercises: r.exercises,
                    };
                    self.modal = ActiveModal::CreateRoutine;
                    self.trigger_view_entrance();
                }
            }
            AppAction::CycleDraftRoutineName => {
                self.draft_routine.custom_name = None;
                self.draft_routine.name_idx =
                    (self.draft_routine.name_idx + 1) % ROUTINE_NAME_PRESETS.len();
            }
            AppAction::DraftIncSets(ei) => {
                if let Some(ex) = self.draft_routine.exercises.get_mut(ei) {
                    ex.default_sets = (ex.default_sets + 1).min(12);
                }
            }
            AppAction::DraftDecSets(ei) => {
                if let Some(ex) = self.draft_routine.exercises.get_mut(ei) {
                    ex.default_sets = ex.default_sets.saturating_sub(1).max(1);
                }
            }
            AppAction::DraftIncReps(ei) => {
                if let Some(ex) = self.draft_routine.exercises.get_mut(ei) {
                    match ex.tracking {
                        TrackingType::DistanceDuration => {
                            ex.default_duration_sec = (ex.default_duration_sec + 60).min(14400);
                        }
                        TrackingType::Duration => {
                            ex.default_duration_sec = (ex.default_duration_sec + 15).min(3600);
                        }
                        TrackingType::BodyweightReps | TrackingType::WeightReps => {
                            ex.default_reps = (ex.default_reps + 1).min(100);
                        }
                    }
                }
            }
            AppAction::DraftDecReps(ei) => {
                if let Some(ex) = self.draft_routine.exercises.get_mut(ei) {
                    match ex.tracking {
                        TrackingType::DistanceDuration => {
                            ex.default_duration_sec =
                                ex.default_duration_sec.saturating_sub(60).max(60);
                        }
                        TrackingType::Duration => {
                            ex.default_duration_sec =
                                ex.default_duration_sec.saturating_sub(15).max(15);
                        }
                        TrackingType::BodyweightReps | TrackingType::WeightReps => {
                            ex.default_reps = ex.default_reps.saturating_sub(1).max(1);
                        }
                    }
                }
            }
            AppAction::DraftIncWeight(ei) => {
                if let Some(ex) = self.draft_routine.exercises.get_mut(ei) {
                    match ex.tracking {
                        TrackingType::DistanceDuration => {
                            ex.default_distance_km = (ex.default_distance_km + 0.5).min(100.0);
                        }
                        TrackingType::Duration => {}
                        TrackingType::BodyweightReps | TrackingType::WeightReps => {
                            let step = if self.data.use_lbs { 5.0 / 2.20462 } else { 2.5 };
                            ex.default_weight_kg = (ex.default_weight_kg + step).min(500.0);
                        }
                    }
                }
            }
            AppAction::DraftDecWeight(ei) => {
                if let Some(ex) = self.draft_routine.exercises.get_mut(ei) {
                    match ex.tracking {
                        TrackingType::DistanceDuration => {
                            ex.default_distance_km = (ex.default_distance_km - 0.5).max(0.0);
                        }
                        TrackingType::Duration => {}
                        TrackingType::BodyweightReps | TrackingType::WeightReps => {
                            let step = if self.data.use_lbs { 5.0 / 2.20462 } else { 2.5 };
                            ex.default_weight_kg = (ex.default_weight_kg - step).max(0.0);
                        }
                    }
                }
            }
            AppAction::SelectRoutineFilter(idx) => {
                self.routine_filter_idx = idx;
            }
            AppAction::SelectGender(g) => {
                self.data.gender = g;
                self.data.gender_chosen = true;
                self.show_gender_picker = false;
                self.pending_haptic_ms = Some(16);
                self.save();
            }
            AppAction::PreviewGender(g) => {
                self.data.gender = g;
                self.pending_haptic_ms = Some(10);
            }
            AppAction::SetLanguage(lang) => {
                self.data.language = lang;
                self.save();
                self.pending_haptic_ms = Some(10);
            }
            AppAction::ShowTooltip(tip) => {
                self.active_tooltip = Some(tip);
                self.pending_haptic_ms = Some(8);
            }
            AppAction::DismissTooltip => {
                self.active_tooltip = None;
            }
            AppAction::DraftRemoveExercise(ei) => {
                if ei < self.draft_routine.exercises.len() {
                    self.draft_routine.exercises.remove(ei);
                }
            }
            AppAction::SaveDraftRoutine => {
                if !self.draft_routine.exercises.is_empty() {
                    let name = self
                        .draft_routine
                        .custom_name
                        .clone()
                        .unwrap_or_else(|| ROUTINE_NAME_PRESETS[self.draft_routine.name_idx].to_string());
                    if let Some(edit_idx) = self.draft_routine.editing_routine_idx {
                        if let Some(existing) = self.data.routines.get_mut(edit_idx) {
                            existing.name = name;
                            existing.exercises = self.draft_routine.exercises.clone();
                        }
                    } else {
                        let id = self.data.alloc_id();
                        self.data.routines.push(Routine {
                            id,
                            name,
                            exercises: self.draft_routine.exercises.clone(),
                        });
                    }
                    self.save();
                }
                if !self.pop_nav_history() {
                    self.modal = ActiveModal::None;
                    self.trigger_view_entrance();
                }
            }
            AppAction::CancelModal => {
                self.transition_to_route(PendingRoute::Back);
            }
            AppAction::OpenExercisesLibrary => {
                self.transition_to_route(PendingRoute::Modal(ActiveModal::ExercisesLibrary));
            }
            AppAction::OpenExercisePicker { for_routine } => {
                self.push_nav_history();
                self.modal = ActiveModal::ExercisePicker { for_routine };
                self.trigger_view_entrance();
            }
            AppAction::OpenExerciseDetail(ex_id) => {
                self.push_nav_history();
                self.modal = ActiveModal::ExerciseDetail { exercise_id: ex_id };
                self.trigger_view_entrance();
            }
            AppAction::PickExercise(ex_id) => {
                if let Some(ex) = self.exercises.iter().find(|e| e.id == ex_id).cloned() {
                    let (def_sets, def_reps, def_wt, def_dur, def_dist) = match ex.tracking {
                        TrackingType::DistanceDuration => (1u32, 0u32, 0.0f32, 1200u32, 2.0f32),
                        TrackingType::Duration => (3, 0, 0.0, 60, 0.0),
                        TrackingType::BodyweightReps => (3, 15, 0.0, 0, 0.0),
                        TrackingType::WeightReps => (3, 10, 20.0, 0, 0.0),
                    };
                    match self.modal {
                        ActiveModal::ExercisePicker { for_routine: true } => {
                            self.draft_routine.exercises.push(RoutineExercise {
                                exercise_id: ex.id,
                                exercise_name: ex.name,
                                primary_muscle: ex.primary_muscle,
                                default_sets: def_sets,
                                default_reps: def_reps,
                                default_weight_kg: def_wt,
                                tracking: ex.tracking,
                                default_duration_sec: def_dur,
                                default_distance_km: def_dist,
                            });
                            if matches!(self.nav_stack.last().map(|n| &n.modal), Some(ActiveModal::CreateRoutine)) {
                                self.nav_stack.pop();
                            }
                            self.modal = ActiveModal::CreateRoutine;
                            self.trigger_view_entrance();
                        }
                        _ => {
                            if self.active_workout.is_none() {
                                let def_rest = self.data.default_rest_sec.max(15) as f32;
                                self.active_workout = Some(ActiveWorkoutState {
                                    name: "Quick Workout".to_string(),
                                    elapsed_sec: 0.0,
                                    set_elapsed_sec: 0.0,
                                    exercises: Vec::new(),
                                    rest_total_sec: def_rest,
                                    rest_remaining_sec: def_rest,
                                    rest_running: false,
                                    rest_overlay_visible: false,
                                    rest_waiting_start: false,
                                    guided_mode: false,
                                    guided_ex_idx: 0,
                                    guided_set_idx: 0,
                                                    cancel_confirm_open: false,
                                    minimized: false,
                                });
                            }
                            if let Some(ref mut w) = self.active_workout {
                                w.minimized = false;
                                w.exercises.push(WorkoutExercise {
                                    exercise_id: ex.id,
                                    exercise_name: ex.name,
                                    primary_muscle: ex.primary_muscle,
                                    tracking: ex.tracking,
                                    sets: vec![WorkoutSet {
                                        set_type: SetType::Normal,
                                        weight_kg: def_wt,
                                        reps: def_reps,
                                        completed: false,
                                        duration_sec: def_dur,
                                        distance_km: def_dist,
                                    }],
                                });
                            }
                            self.modal = ActiveModal::None;
                            self.tab = MainTab::Workout;
                            self.trigger_view_entrance();
                        }
                    }
                }
            }
            AppAction::SelectMuscleFilter(idx) => {
                self.muscle_filter_idx = idx;
                self.muscles_open = false;
                self.scroll.offset_y = 0.0;
            }
            AppAction::SelectEquipmentFilter(idx) => {
                self.equipment_filter_idx = idx;
                self.scroll.offset_y = 0.0;
            }
            AppAction::FocusSearch => self.set_typing(true),
            AppAction::ClearSearch => {
                self.query.clear();
                self.query_changed();
            }
            AppAction::ToggleSort => {
                self.sort_open = !self.sort_open;
                self.muscles_open = false;
            }
            AppAction::SetSort(az) => {
                self.data.library_az = az;
                self.sort_open = false;
                self.index.wake();
                self.save();
            }
            AppAction::Index | AppAction::Nothing => {}
            AppAction::CloseSheet => self.sheet.close(),
            AppAction::SetRestTimer(secs) => {
                if let Some(ref mut w) = self.active_workout {
                    w.rest_total_sec = secs;
                    w.rest_remaining_sec = secs;
                    w.rest_running = true;
                }
            }
            AppAction::ToggleRestTimer => {
                if let Some(ref mut w) = self.active_workout {
                    w.rest_running = !w.rest_running;
                }
            }
            AppAction::AddSet(ex_idx) => {
                if let Some(ref mut w) = self.active_workout {
                    if let Some(ex) = w.exercises.get_mut(ex_idx) {
                        let fallback = match ex.tracking {
                            TrackingType::DistanceDuration => WorkoutSet {
                                set_type: SetType::Normal,
                                weight_kg: 0.0,
                                reps: 0,
                                completed: false,
                                duration_sec: 1200,
                                distance_km: 2.0,
                            },
                            TrackingType::Duration => WorkoutSet {
                                set_type: SetType::Normal,
                                weight_kg: 0.0,
                                reps: 0,
                                completed: false,
                                duration_sec: 60,
                                distance_km: 0.0,
                            },
                            TrackingType::BodyweightReps => WorkoutSet {
                                set_type: SetType::Normal,
                                weight_kg: 0.0,
                                reps: 15,
                                completed: false,
                                duration_sec: 0,
                                distance_km: 0.0,
                            },
                            TrackingType::WeightReps => WorkoutSet {
                                set_type: SetType::Normal,
                                weight_kg: 20.0,
                                reps: 10,
                                completed: false,
                                duration_sec: 0,
                                distance_km: 0.0,
                            },
                        };
                        let last = ex.sets.last().cloned().unwrap_or(fallback);
                        ex.sets.push(WorkoutSet {
                            set_type: SetType::Normal,
                            weight_kg: last.weight_kg,
                            reps: last.reps,
                            completed: false,
                            duration_sec: last.duration_sec,
                            distance_km: last.distance_km,
                        });
                    }
                }
            }
            AppAction::RemoveSet(ex_idx, set_idx) => {
                self.sheet.close();
                if let Some(ref mut w) = self.active_workout {
                    if let Some(ex) = w.exercises.get_mut(ex_idx) {
                        if set_idx < ex.sets.len() && ex.sets.len() > 1 {
                            ex.sets.remove(set_idx);
                        }
                    }
                }
            }
            AppAction::RemoveWorkoutExercise(ex_idx) => {
                if let Some(ref mut w) = self.active_workout {
                    if ex_idx < w.exercises.len() {
                        w.exercises.remove(ex_idx);
                    }
                }
            }
            AppAction::CycleSetType(ex_idx, set_idx) => {
                if let Some(ref mut w) = self.active_workout {
                    if let Some(s) = w
                        .exercises
                        .get_mut(ex_idx)
                        .and_then(|e| e.sets.get_mut(set_idx))
                    {
                        s.set_type = s.set_type.next();
                    }
                }
            }
            AppAction::DecWeight(ex_idx, set_idx) => {
                let step = self.weight_step();
                if let Some(ref mut w) = self.active_workout {
                    if let Some(ex) = w.exercises.get_mut(ex_idx) {
                        let tr = ex.tracking;
                        if let Some(s) = ex.sets.get_mut(set_idx) {
                            match tr {
                                TrackingType::DistanceDuration => {
                                    s.distance_km = (s.distance_km - 0.5).max(0.0);
                                }
                                TrackingType::Duration => {}
                                TrackingType::BodyweightReps | TrackingType::WeightReps => {
                                    s.weight_kg = (s.weight_kg - step).max(0.0);
                                }
                            }
                        }
                    }
                }
            }
            AppAction::IncWeight(ex_idx, set_idx) => {
                let step = self.weight_step();
                if let Some(ref mut w) = self.active_workout {
                    if let Some(ex) = w.exercises.get_mut(ex_idx) {
                        let tr = ex.tracking;
                        if let Some(s) = ex.sets.get_mut(set_idx) {
                            match tr {
                                TrackingType::DistanceDuration => {
                                    s.distance_km = (s.distance_km + 0.5).min(100.0);
                                }
                                TrackingType::Duration => {}
                                TrackingType::BodyweightReps | TrackingType::WeightReps => {
                                    s.weight_kg += step;
                                }
                            }
                        }
                    }
                }
            }
            AppAction::DecReps(ex_idx, set_idx) => {
                let counted = self.camera_count();
                self.cam_manual = self.live_pose_enabled;
                if let Some(ref mut w) = self.active_workout {
                    if let Some(ex) = w.exercises.get_mut(ex_idx) {
                        let tr = ex.tracking;
                        if let Some(s) = ex.sets.get_mut(set_idx) {
                            match tr {
                                TrackingType::DistanceDuration => {
                                    s.duration_sec = s.duration_sec.saturating_sub(60).max(60);
                                }
                                TrackingType::Duration => {
                                    s.duration_sec = s.duration_sec.saturating_sub(15).max(15);
                                }
                                TrackingType::BodyweightReps | TrackingType::WeightReps => {
                                    s.reps = counted.unwrap_or(s.reps);
                                    s.reps = s.reps.saturating_sub(1).max(1);
                                }
                            }
                        }
                    }
                }
            }
            AppAction::IncReps(ex_idx, set_idx) => {
                let counted = self.camera_count();
                self.cam_manual = self.live_pose_enabled;
                if let Some(ref mut w) = self.active_workout {
                    if let Some(ex) = w.exercises.get_mut(ex_idx) {
                        let tr = ex.tracking;
                        if let Some(s) = ex.sets.get_mut(set_idx) {
                            match tr {
                                TrackingType::DistanceDuration => {
                                    s.duration_sec = (s.duration_sec + 60).min(14400);
                                }
                                TrackingType::Duration => {
                                    s.duration_sec = (s.duration_sec + 15).min(3600);
                                }
                                TrackingType::BodyweightReps | TrackingType::WeightReps => {
                                    s.reps = counted.unwrap_or(s.reps);
                                    s.reps += 1;
                                }
                            }
                        }
                    }
                }
            }
            AppAction::ToggleSetDone(ex_idx, set_idx) => {
                let def_rest = self.data.default_rest_sec.max(15) as f32;
                if let Some(ref mut w) = self.active_workout {
                    if let Some(s) = w
                        .exercises
                        .get_mut(ex_idx)
                        .and_then(|e| e.sets.get_mut(set_idx))
                    {
                        s.completed = !s.completed;
                        if s.completed {
                            w.rest_total_sec = def_rest;
                            w.rest_remaining_sec = def_rest;
                            w.rest_running = true;
                            w.rest_waiting_start = false;
                            w.rest_overlay_visible = true;
                            w.set_elapsed_sec = 0.0;
                        }
                    }
                }
            }
            AppAction::FinishWorkout => {
                self.pending_haptic_ms = Some(55);
                if self.data.voice_on {
                    self.voice.say(&[crate::voice::Line::AllDone], self.data.language, true);
                    self.coach = Default::default();
                    self.coach_idle = 0.0;
                }
                if let Some(w) = self.active_workout.take() {
                    let mut total_vol = 0.0;
                    let mut total_sets = 0u32;
                    let mut prs_achieved = 0u32;
                    let mut cardio_bonus_xp = 0u32;

                    for ex in &w.exercises {
                        for s in &ex.sets {
                            if s.completed {
                                total_sets += 1;
                                match ex.tracking {
                                    TrackingType::DistanceDuration => {
                                        cardio_bonus_xp +=
                                            (s.duration_sec / 60) * 2 + (s.distance_km * 10.0) as u32;
                                    }
                                    TrackingType::Duration => {
                                        cardio_bonus_xp += (s.duration_sec / 30).max(1) * 5;
                                    }
                                    TrackingType::BodyweightReps | TrackingType::WeightReps => {
                                        total_vol += s.volume();
                                        let est_1rm = s.est_1rm();
                                        if let Some(pr) = self
                                            .data
                                            .prs
                                            .iter_mut()
                                            .find(|p| p.exercise_id == ex.exercise_id)
                                        {
                                            let mut beat = false;
                                            if s.weight_kg > pr.max_weight_kg {
                                                pr.max_weight_kg = s.weight_kg;
                                                beat = true;
                                            }
                                            if s.volume() > pr.max_volume_set_kg {
                                                pr.max_volume_set_kg = s.volume();
                                            }
                                            if est_1rm > pr.best_est_1rm_kg {
                                                pr.best_est_1rm_kg = est_1rm;
                                                beat = true;
                                            }
                                            if beat {
                                                prs_achieved += 1;
                                            }
                                        } else if s.weight_kg > 0.0 {
                                            self.data.prs.push(PersonalRecord {
                                                exercise_id: ex.exercise_id,
                                                exercise_name: ex.exercise_name.clone(),
                                                max_weight_kg: s.weight_kg,
                                                max_volume_set_kg: s.volume(),
                                                best_est_1rm_kg: est_1rm,
                                            });
                                            prs_achieved += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }

                    let wid = self.data.alloc_id();
                    let workout = Workout {
                        id: wid,
                        name: w.name,
                        timestamp_sec: 1_765_000_000 + wid * 86400,
                        duration_sec: w.elapsed_sec.round() as u64,
                        exercises: w.exercises,
                        total_volume_kg: total_vol,
                        total_sets,
                        prs_achieved,
                    };

                    self.data.player.total_workouts += 1;
                    self.data.player.total_volume_kg += total_vol;
                    self.data.player.total_sets += total_sets;
                    self.data.player.streak_days = self.data.player.streak_days.max(1);
                    let old_level = self.data.player.level();
                    let earned_xp = 80 + total_sets * 15 + cardio_bonus_xp + prs_achieved * 50;
                    self.data.player.xp += earned_xp;
                    let leveled_up = self.data.player.level() > old_level;

                    for q in &mut self.data.quests {
                        match q.id {
                            1 => q.current = (q.current + 1).min(q.target),
                            2 => q.current = (q.current + total_sets).min(q.target),
                            4 => q.current = (q.current + total_vol as u32).min(q.target),
                            5 => q.current = (q.current + prs_achieved).min(q.target),
                            _ => {}
                        }
                    }

                    self.data.workouts.insert(0, workout);
                    self.modal = ActiveModal::WorkoutComplete {
                        workout_idx: 0,
                        earned_xp,
                        leveled_up,
                    };
                    self.save();
                    self.trigger_view_entrance();
                }
            }
            AppAction::DiscardWorkout => {
                self.active_workout = None;
                self.trigger_view_entrance();
            }
            AppAction::ToggleHistoryExpand(idx) => {
                if self.expanded_workout_idx == Some(idx) {
                    self.expanded_workout_idx = None;
                } else {
                    self.expanded_workout_idx = Some(idx);
                }
            }
            AppAction::AddPresetMeal(idx) => {
                let (name, kcal, p, c, f) = match idx {
                    0 => ("Chicken & Rice Bowl", 620, 48, 68, 14),
                    1 => ("Whey Protein Shake + Oats", 410, 42, 40, 8),
                    2 => ("Greek Yogurt & Berries", 260, 22, 28, 5),
                    _ => ("3 Eggs & Avocado Toast", 490, 26, 34, 26),
                };
                let id = self.data.alloc_id();
                self.data.food_logs.insert(
                    0,
                    FoodLog {
                        id,
                        name: name.to_string(),
                        calories: kcal,
                        protein_g: p,
                        carbs_g: c,
                        fat_g: f,
                    },
                );
                self.update_protein_quest();
                self.save();
            }
            AppAction::DeleteFoodLog(idx) => {
                if idx < self.data.food_logs.len() {
                    self.data.food_logs.remove(idx);
                    self.update_protein_quest();
                    self.save();
                }
            }
            AppAction::DecCustomKcal => {
                self.custom_kcal = self.custom_kcal.saturating_sub(50).max(50);
            }
            AppAction::IncCustomKcal => {
                self.custom_kcal = (self.custom_kcal + 50).min(2500);
            }
            AppAction::DecCustomProtein => {
                self.custom_protein = self.custom_protein.saturating_sub(5);
            }
            AppAction::IncCustomProtein => {
                self.custom_protein = (self.custom_protein + 5).min(250);
            }
            AppAction::LogCustomMeal => {
                let id = self.data.alloc_id();
                let carbs = (self.custom_kcal.saturating_sub(self.custom_protein * 4) / 8).max(5);
                let fat = (self.custom_kcal.saturating_sub(self.custom_protein * 4) / 18).max(2);
                self.data.food_logs.insert(
                    0,
                    FoodLog {
                        id,
                        name: format!("Custom Meal ({}g P)", self.custom_protein),
                        calories: self.custom_kcal,
                        protein_g: self.custom_protein,
                        carbs_g: carbs,
                        fat_g: fat,
                    },
                );
                self.update_protein_quest();
                self.save();
            }
            AppAction::SelectQuestSubTab(idx) => {
                self.quest_sub_tab = idx;
                self.scroll.offset_y = 0.0;
            }
            AppAction::ClaimQuest(idx) => {
                if let Some(q) = self.data.quests.get_mut(idx) {
                    if q.current >= q.target && !q.claimed {
                        q.claimed = true;
                        self.data.player.xp += q.xp_reward;
                        self.save();
                    }
                }
            }
            AppAction::Dec1RmWeight => {
                self.calc_weight_kg = (self.calc_weight_kg - 2.5).max(5.0);
            }
            AppAction::Inc1RmWeight => {
                self.calc_weight_kg = (self.calc_weight_kg + 2.5).min(400.0);
            }
            AppAction::Dec1RmReps => {
                self.calc_reps = self.calc_reps.saturating_sub(1).max(1);
            }
            AppAction::Inc1RmReps => {
                self.calc_reps = (self.calc_reps + 1).min(20);
            }
            AppAction::OpenPlayerProfile => {
                self.transition_to_route(PendingRoute::Modal(ActiveModal::PlayerProfile));
            }
            AppAction::OpenViewRoutine(idx) => {
                if idx < self.data.routines.len() {
                    self.transition_to_route(PendingRoute::Modal(ActiveModal::ViewRoutine {
                        routine_idx: idx,
                        stat_tab: 0,
                    }));
                }
            }
            AppAction::SelectViewRoutineStat(tab) => {
                if let ActiveModal::ViewRoutine { stat_tab, .. } = &mut self.modal {
                    *stat_tab = tab;
                }
            }
            AppAction::ToggleGuidedMode => {
                if let Some(ref mut w) = self.active_workout {
                    w.guided_mode = !w.guided_mode;
                    if w.guided_mode && !w.exercises.is_empty() {
                        'outer: for (ei, ex) in w.exercises.iter().enumerate() {
                            for (si, s) in ex.sets.iter().enumerate() {
                                if !s.completed {
                                    w.guided_ex_idx = ei;
                                    w.guided_set_idx = si;
                                    break 'outer;
                                }
                            }
                        }
                    }
                    self.scroll.offset_y = 0.0;
                }
            }
            AppAction::GuidedPrevStep => {
                if let Some(ref mut w) = self.active_workout {
                    if w.guided_set_idx > 0 {
                        w.guided_set_idx -= 1;
                    } else if w.guided_ex_idx > 0 {
                        w.guided_ex_idx -= 1;
                        w.guided_set_idx = w
                            .exercises
                            .get(w.guided_ex_idx)
                            .map(|e| e.sets.len().saturating_sub(1))
                            .unwrap_or(0);
                    }
                    w.set_elapsed_sec = 0.0;
                }
            }
            AppAction::GuidedNextStep => {
                if let Some(ref mut w) = self.active_workout {
                    let cur_sets = w
                        .exercises
                        .get(w.guided_ex_idx)
                        .map(|e| e.sets.len())
                        .unwrap_or(0);
                    if w.guided_set_idx + 1 < cur_sets {
                        w.guided_set_idx += 1;
                    } else if w.guided_ex_idx + 1 < w.exercises.len() {
                        w.guided_ex_idx += 1;
                        w.guided_set_idx = 0;
                    }
                    w.set_elapsed_sec = 0.0;
                }
            }
            AppAction::CompleteGuidedSet => {
                self.pending_haptic_ms = Some(28);
                let def_rest = self.data.default_rest_sec.max(15) as f32;
                let mut should_finish = false;
                let counted = self.camera_count();
                if let Some(ref mut w) = self.active_workout {
                    let ei = w.guided_ex_idx;
                    let si = w.guided_set_idx;
                    if let Some(s) = w.exercises.get_mut(ei).and_then(|e| e.sets.get_mut(si)) {
                        if let Some(n) = counted {
                            s.reps = n;
                        }
                        s.completed = true;
                    }
                    let cur_sets = w.exercises.get(ei).map(|e| e.sets.len()).unwrap_or(0);
                    if si + 1 < cur_sets {
                        w.guided_set_idx += 1;
                        w.rest_total_sec = def_rest;
                        w.rest_remaining_sec = def_rest;
                        w.rest_running = true;
                        w.rest_waiting_start = false;
                        w.rest_overlay_visible = true;
                        w.set_elapsed_sec = 0.0;
                    } else if ei + 1 < w.exercises.len() {
                        w.guided_ex_idx += 1;
                        w.guided_set_idx = 0;
                        w.rest_total_sec = def_rest;
                        w.rest_remaining_sec = def_rest;
                        w.rest_running = true;
                        w.rest_waiting_start = false;
                        w.rest_overlay_visible = true;
                        w.set_elapsed_sec = 0.0;
                    } else {
                        should_finish = true;
                    }
                }
                self.new_camera_set();
                if should_finish {
                    self.apply_action(AppAction::FinishWorkout);
                }
            }
            AppAction::OpenRestOverlay => {
                if let Some(ref mut w) = self.active_workout {
                    if w.rest_remaining_sec <= 0.0 {
                        let def_rest = self.data.default_rest_sec.max(15) as f32;
                        w.rest_total_sec = def_rest;
                        w.rest_remaining_sec = def_rest;
                    }
                    w.rest_running = true;
                    w.rest_waiting_start = false;
                    w.rest_overlay_visible = true;
                }
            }
            AppAction::CloseRestOverlay => {
                if let Some(ref mut w) = self.active_workout {
                    w.rest_overlay_visible = false;
                    w.rest_waiting_start = false;
                }
            }
            AppAction::AdjustRestTimer(delta) => {
                if let Some(ref mut w) = self.active_workout {
                    w.rest_remaining_sec = (w.rest_remaining_sec + delta).clamp(0.0, 600.0);
                    if w.rest_remaining_sec > w.rest_total_sec {
                        w.rest_total_sec = w.rest_remaining_sec;
                    }
                    if w.rest_remaining_sec > 0.0 {
                        w.rest_waiting_start = false;
                        w.rest_running = true;
                    }
                }
            }
            AppAction::SkipRestTimer => {
                if let Some(ref mut w) = self.active_workout {
                    w.rest_running = false;
                    w.rest_remaining_sec = 0.0;
                    w.rest_overlay_visible = false;
                    w.rest_waiting_start = false;
                    w.set_elapsed_sec = 0.0;
                }
            }
            AppAction::OpenSetTypeSheet(ei, si) => self.open_sheet(crate::app::screens::sheets::SheetKind::SetType(ei, si)),
            AppAction::SelectSetType(ei, si, st) => {
                self.sheet.close();
                if let Some(ref mut w) = self.active_workout {
                    if let Some(s) = w.exercises.get_mut(ei).and_then(|e| e.sets.get_mut(si)) {
                        s.set_type = st;
                    }
                    w.cancel_confirm_open = false;
                }
            }
            AppAction::CloseSetTypeSheet => {
                self.sheet.close();
                if let Some(ref mut w) = self.active_workout {
                    w.cancel_confirm_open = false;
                }
            }
            AppAction::OpenCancelConfirm => {
                if let Some(ref mut w) = self.active_workout {
                    w.cancel_confirm_open = true;
                }
            }
            AppAction::CloseCancelConfirm => {
                if let Some(ref mut w) = self.active_workout {
                    w.cancel_confirm_open = false;
                }
            }
            AppAction::OpenTipsPopup => {
                use crate::app::screens::sheets::SheetKind;
                let kind = match (&self.active_workout, &self.modal) {
                    (Some(w), _) if !w.minimized => w.exercises.get(w.guided_ex_idx).map(|e| SheetKind::Tips(e.exercise_id)),
                    (_, ActiveModal::ViewRoutine { routine_idx, .. }) => Some(SheetKind::Routine(*routine_idx)),
                    _ => None,
                };
                if let Some(k) = kind {
                    self.open_sheet(k);
                }
            }
            AppAction::ViewerTurn => {
                // quarter turns: front, side, back, side
                let from = self.viewer_turn_to.unwrap_or(self.viewer_yaw);
                self.viewer_turn_to = Some(((from / 90.0).round() + 1.0) * 90.0);
                self.pending_haptic_ms = Some(10);
            }
            AppAction::ToggleDetailTab(k) => {
                if let ActiveModal::ExerciseDetail { exercise_id } = self.modal {
                    use crate::app::screens::sheets::SheetKind;
                    self.open_sheet(if k == 1 { SheetKind::Steps(exercise_id) } else { SheetKind::Tips(exercise_id) });
                }
            }
            AppAction::ToggleMuscleFilter => {
                self.muscles_open = !self.muscles_open;
                self.sort_open = false;
            }
            AppAction::ToggleVideoPlay => {
                self.video_playing = !self.video_playing;
            }
            AppAction::GuidedPage(p) => {
                self.go_to_card(f32::from(p.min(1)));
                self.pending_haptic_ms = Some(14);
            }
            AppAction::CameraFlip => {
                self.cam_back = !self.cam_back;
                if self.live.running() {
                    self.start_camera();
                }
                self.pending_haptic_ms = Some(14);
            }
            AppAction::CameraVoice => {
                self.data.voice_on = !self.data.voice_on;
                self.save();
                self.pending_haptic_ms = Some(14);
            }
            AppAction::SetVoice(g) => {
                self.data.voice = Some(g);
                self.save();
                // hear it at once
                let images = &self.images;
                self.voice.open(crate::voice::speaker(self.data.gender, self.data.voice), || images.share());
                self.voice.say(&[crate::voice::Line::SetDone], self.data.language, true);
                self.coach_idle = 0.0;
            }
            AppAction::CameraAllow => {
                // Android stops asking after two refusals; then only the phone settings help
                if self.live.state() == crate::live::CamState::Refused && self.cam_refused >= 2 {
                    self.pending_open_settings = true;
                } else {
                    self.live.shared.set_state(crate::live::CamState::Starting);
                    self.live.stop();
                    self.cam_retry = true;
                }
            }
            AppAction::ToggleCredits => self.credits_open = !self.credits_open,
            AppAction::ToggleVideoSpeed => {
                self.video_speed = if self.video_speed > 0.75 { 0.5 } else { 1.0 };
            }
            AppAction::OnboardingNext => {
                if self.onboarding_step < 3 {
                    self.onboarding_step += 1;
                } else {
                    self.show_onboarding = false;
                    self.data.onboarding_completed = true;
                    self.save();
                }
            }
            AppAction::OnboardingPrev => {
                self.onboarding_step = self.onboarding_step.saturating_sub(1);
            }
            AppAction::OnboardingComplete => {
                self.show_onboarding = false;
                self.data.onboarding_completed = true;
                self.save();
            }
            AppAction::OpenOnboarding => {
                self.onboarding_step = 0;
                self.show_onboarding = true;
            }
            AppAction::SetDefaultRestSec(sec) => {
                self.data.default_rest_sec = sec.clamp(15, 300);
                self.save();
            }
        }
    }

    fn start_routine_with_mode(&mut self, idx: usize, guided: bool) {
        if let Some(r) = self.data.routines.get(idx).cloned() {
            let def_rest = self.data.default_rest_sec.max(15) as f32;
            let exercises: Vec<WorkoutExercise> = r
                .exercises
                .into_iter()
                .map(|re| WorkoutExercise {
                    exercise_id: re.exercise_id,
                    exercise_name: re.exercise_name,
                    primary_muscle: re.primary_muscle,
                    tracking: re.tracking,
                    sets: (0..re.default_sets.max(1))
                        .map(|_| WorkoutSet {
                            set_type: SetType::Normal,
                            weight_kg: re.default_weight_kg,
                            reps: re.default_reps,
                            completed: false,
                            duration_sec: re.default_duration_sec,
                            distance_km: re.default_distance_km,
                        })
                        .collect(),
                })
                .collect();
            let has_ex = !exercises.is_empty();
            self.active_workout = Some(ActiveWorkoutState {
                name: r.name,
                elapsed_sec: 0.0,
                set_elapsed_sec: 0.0,
                exercises,
                rest_total_sec: def_rest,
                rest_remaining_sec: def_rest,
                rest_running: false,
                rest_overlay_visible: false,
                rest_waiting_start: false,
                guided_mode: guided && has_ex,
                guided_ex_idx: 0,
                guided_set_idx: 0,
                cancel_confirm_open: false,
                minimized: false,
            });
            self.modal = ActiveModal::None;
            self.tab = MainTab::Workout;
            self.trigger_view_entrance();
        }
    }

    fn update_protein_quest(&mut self) {
        let total_p: u32 = self.data.food_logs.iter().map(|f| f.protein_g).sum();
        if let Some(q) = self.data.quests.iter_mut().find(|q| q.id == 3) {
            q.current = total_p.min(q.target);
        }
    }

    fn is_active_workout_fullscreen(&self) -> bool {
        matches!(self.modal, ActiveModal::None)
            && self.tab == MainTab::Workout
            && self
                .active_workout
                .as_ref()
                .map(|w| !w.minimized)
                .unwrap_or(false)
    }

    pub fn take_pending_haptic(&mut self) -> Option<u32> {
        self.pending_haptic_ms.take()
    }

    pub fn can_go_back(&self) -> bool {
        if self.active_tooltip.is_some()
            || self.show_onboarding
            || self.sheet.is_open()
            || self.typing
            || !self.nav_stack.is_empty()
            || !matches!(self.modal, ActiveModal::None)
            || self.is_active_workout_fullscreen()
            || self.tab != MainTab::Workout
        {
            return true;
        }
        false
    }

    /// Handles Android system Back button / gesture navigation.
    /// Returns `true` if the back press was consumed internally, `false` if already at root.
    pub fn handle_back(&mut self) -> bool {
        if self.active_tooltip.is_some() {
            self.active_tooltip = None;
            return true;
        }
        if self.show_onboarding {
            self.show_onboarding = false;
            self.data.onboarding_completed = true;
            self.save();
            return true;
        }
        if self.sheet.is_open() {
            self.sheet.close();
            return true;
        }
        // the first step back closes the keyboard; what was typed stays
        if self.typing {
            self.set_typing(false);
            return true;
        }
        if let Some(ref mut aw) = self.active_workout {
            if !aw.minimized {
                if aw.cancel_confirm_open {
                    aw.cancel_confirm_open = false;
                    return true;
                }
                if aw.rest_overlay_visible {
                    aw.rest_overlay_visible = false;
                    return true;
                }
                // Minimize active workout so user returns to previous screen without losing progress
                aw.minimized = true;
                self.scroll.offset_y = 0.0;
                return true;
            }
        }
        self.pop_nav_history()
    }

    pub fn build_scene(
        &mut self,
        scene: &mut Scene,
        w: f32,
        h: f32,
        input: &InteractionEngine,
    ) {
        self.last_screen_w = w.max(1.0);
        self.last_screen_h = h.max(1.0);
        self.viewer_tag = None;
        self.cam_wanted = false;
        self.pager_tag = None;
        self.pager_step = 0.0;
        self.index_tag = None;
        self.sheet_handle = None;

        if let Some(tr) = self.theme_reveal {
            let p = (tr.elapsed / tr.duration.max(0.001)).clamp(0.001, 0.999);
            let saved_dark = self.data.dark_mode;

            // Base pass: outgoing theme
            self.tag_actions.clear();
            self.next_tag = 100;
            self.data.dark_mode = tr.from_dark;
            self.build_scene_pass(scene, None, w, h, input);

            // Reveal pass: incoming theme clipped through Min SDK's native Liquid lens spreading from button
            self.tag_actions.clear();
            self.next_tag = 100;
            scene.clear_media_slots();
            self.data.dark_mode = tr.to_dark;
            let reveal_root = scene.insert(None, Rect::new(0.0, 0.0, w, h), Primitive::None);
            self.build_scene_pass(scene, Some(reveal_root), w, h, input);
            scene.set_transition(
                reveal_root,
                Transition::new(TransitionKind::Iris, p)
                    .origin(tr.origin.0, tr.origin.1)
                    .softness(0.055),
            );

            self.draw_pressed(scene);
            theme::squircle_buttons(scene);
            self.data.dark_mode = saved_dark;
            return;
        }

        self.tag_actions.clear();
        self.next_tag = 100;
        self.build_scene_pass(scene, None, w, h, input);
        self.draw_pressed(scene);
        theme::squircle_buttons(scene);
    }

    fn build_scene_pass(
        &mut self,
        scene: &mut Scene,
        parent: Option<ElementId>,
        w: f32,
        h: f32,
        input: &InteractionEngine,
    ) {
        let dark = self.data.dark_mode;
        let pal = theme::palette(dark);
        let tokens = theme::style_tokens(dark);

        // 1. Solid #020617 (or #F8FAFC light) canvas + exact ambient circles + subtle architectural lines
        let root = scene.insert(parent, Rect::new(0.0, 0.0, w, h), Primitive::None);
        scene.insert(
            Some(root),
            Rect::new(0.0, 0.0, w, h),
            Primitive::Rect {
                fill: pal.canvas,
                radius: 0.0,
                border_color: None,
                border_width: 0.0,
            },
        );

        // Live animated ambient circle & subtle orbital aura background
        let p1 = self.bg_phase;
        let p2 = self.bg_phase * 0.72 + 1.8;
        let orb1_cx = (w - 48.0) + p1.sin() * 24.0;
        let orb1_cy = 34.0 + (p1 * 1.3).cos() * 18.0;
        let orb1_r = 210.0 + (p1 * 2.0).sin() * 14.0;
        scene.insert(
            Some(root),
            Rect::new(orb1_cx - orb1_r, orb1_cy - orb1_r, orb1_r * 2.0, orb1_r * 2.0),
            Primitive::Background {
                background: min_engine::scene::Background::Radial(
                    min_engine::scene::RadialGradient::new(
                        0.5,
                        0.5,
                        0.5,
                        vec![
                            min_engine::scene::GradientStop::new(
                                0.0,
                                theme::with_alpha(pal.accent, if dark { 62 } else { 40 }),
                            ),
                            min_engine::scene::GradientStop::new(
                                0.55,
                                theme::with_alpha(pal.accent, if dark { 24 } else { 16 }),
                            ),
                            min_engine::scene::GradientStop::new(1.0, theme::with_alpha(pal.accent, 0)),
                        ],
                    ),
                ),
                radius: 0.0,
            },
        );
        // Subtle live rotating orbital ring around top-right aura
        scene.insert(
            Some(root),
            Rect::new(orb1_cx - 118.0, orb1_cy - 118.0, 236.0, 236.0),
            Primitive::OrbitRings {
                color: theme::with_alpha(pal.accent, if dark { 18 } else { 14 }),
                rings: 2,
                thickness: 1.0,
                phase: p1,
            },
        );

        let orb2_cx = 12.0 + p2.cos() * 22.0;
        let orb2_cy = 240.0 + (p2 * 1.15).sin() * 28.0;
        let orb2_r = 230.0 + (p2 * 1.7).cos() * 12.0;
        scene.insert(
            Some(root),
            Rect::new(orb2_cx - orb2_r, orb2_cy - orb2_r, orb2_r * 2.0, orb2_r * 2.0),
            Primitive::Background {
                background: min_engine::scene::Background::Radial(
                    min_engine::scene::RadialGradient::new(
                        0.5,
                        0.5,
                        0.5,
                        vec![
                            min_engine::scene::GradientStop::new(
                                0.0,
                                theme::with_alpha(pal.telemetry, if dark { 66 } else { 38 }),
                            ),
                            min_engine::scene::GradientStop::new(
                                0.58,
                                theme::with_alpha(pal.telemetry, if dark { 26 } else { 14 }),
                            ),
                            min_engine::scene::GradientStop::new(1.0, theme::with_alpha(pal.telemetry, 0)),
                        ],
                    ),
                ),
                radius: 0.0,
            },
        );

        let orb3_cx = w * 0.78 + (p1 * 0.85).cos() * 20.0;
        let orb3_cy = h * 0.76 + (p2 * 0.9).sin() * 24.0;
        let orb3_r = 240.0 + (p1 * 1.4).sin() * 10.0;
        scene.insert(
            Some(root),
            Rect::new(orb3_cx - orb3_r, orb3_cy - orb3_r, orb3_r * 2.0, orb3_r * 2.0),
            Primitive::Background {
                background: min_engine::scene::Background::Radial(
                    min_engine::scene::RadialGradient::new(
                        0.5,
                        0.5,
                        0.5,
                        vec![
                            min_engine::scene::GradientStop::new(
                                0.0,
                                theme::with_alpha(Color::rgb(99, 102, 241), if dark { 70 } else { 36 }),
                            ),
                            min_engine::scene::GradientStop::new(1.0, theme::with_alpha(Color::rgb(99, 102, 241), 0)),
                        ],
                    ),
                ),
                radius: 0.0,
            },
        );
        // Clean background (no solid center dividing line)

        let is_hunter_bg = matches!(
            self.modal,
            ActiveModal::PlayerProfile | ActiveModal::WorkoutComplete { .. }
        );
        if is_hunter_bg {
            scene.insert(
                Some(root),
                Rect::new(0.0, 0.0, w, h),
                Primitive::Rect {
                    fill: REPP_HUNTER_BG,
                    radius: 0.0,
                    border_color: None,
                    border_width: 0.0,
                },
            );
        }

        let is_active_fs = self.is_active_workout_fullscreen();
        let is_guided_fs = is_active_fs
            && self
                .active_workout
                .as_ref()
                .map(|aw| aw.guided_mode && !aw.exercises.is_empty())
                .unwrap_or(false);
        let has_modal = !matches!(self.modal, ActiveModal::None);
        let nav_h = 60.0;
        let nav_margin_bottom = 10.0 + self.safe_bottom;
        let header_h = if is_active_fs {
            56.0
        } else if matches!(self.modal, ActiveModal::WorkoutComplete { .. }) {
            0.0
        } else if has_modal {
            54.0
        } else {
            54.0
        };

        let content_top = if matches!(self.modal, ActiveModal::WorkoutComplete { .. }) {
            0.0
        } else {
            self.safe_top + header_h
        };
        let content_bottom = if is_guided_fs {
            h - (84.0 + self.safe_bottom)
        } else if is_active_fs {
            h - (68.0 + self.safe_bottom)
        } else if has_modal {
            h - self.safe_bottom
        } else {
            h - (nav_h + nav_margin_bottom + 8.0)
        };
        let viewport_h = (content_bottom - content_top).max(160.0);
        self.last_viewport_h = viewport_h;

        let scroll_view = scene.insert(
            Some(root),
            Rect::new(0.0, 0.0, w, h),
            Primitive::None,
        );
        scene.set_clip(scroll_view, true);
        let inner = scene.insert(
            Some(scroll_view),
            Rect::new(0.0, content_top - self.scroll.offset_y, w, 4000.0),
            Primitive::None,
        );

        let total_h = match self.modal.clone() {
            ActiveModal::None => {
                if is_guided_fs {
                    self.build_guided_workout_body(scene, inner, w, &tokens, input)
                } else if is_active_fs {
                    self.build_active_workout_body(scene, inner, w, &tokens, input)
                } else {
                    match self.tab {
                        MainTab::Workout => self.build_workout_home(scene, inner, w, &tokens, input),
                        MainTab::History => self.build_history_tab(scene, inner, w, &tokens, input),
                        MainTab::Nutrition => {
                            self.build_nutrition_tab(scene, inner, w, &tokens, input)
                        }
                        MainTab::Quests => self.build_quests_tab(scene, inner, w, &tokens, input),
                        MainTab::Profile => self.build_profile_tab(scene, inner, w, &tokens, input),
                    }
                }
            }
            ActiveModal::ExercisesLibrary => {
                self.build_exercises_screen(scene, inner, w, &tokens, input, false)
            }
            ActiveModal::ExercisePicker { .. } => {
                self.build_exercises_screen(scene, inner, w, &tokens, input, true)
            }
            ActiveModal::ExerciseDetail { exercise_id } => {
                self.build_exercise_detail(scene, inner, w, &tokens, input, exercise_id)
            }
            ActiveModal::CreateRoutine => {
                self.build_create_routine(scene, inner, w, &tokens, input)
            }
            ActiveModal::ViewRoutine { routine_idx, stat_tab } => {
                self.build_view_routine(scene, inner, w, &tokens, input, routine_idx, stat_tab)
            }
            ActiveModal::PlayerProfile => {
                self.build_player_profile(scene, inner, w, &tokens, input)
            }
            ActiveModal::WorkoutComplete { workout_idx, earned_xp, leveled_up } => {
                self.build_workout_complete(
                    scene,
                    inner,
                    w,
                    &tokens,
                    input,
                    workout_idx,
                    earned_xp,
                    leveled_up,
                )
            }
        };

        // Apply Min SDK staggered widget-level page transition (cascades each visual row with delay)
        match &self.page_anim {
            PageAnimPhase::Entering { elapsed, .. } => {
                motion::apply_staggered_enter(
                    scene,
                    inner,
                    *elapsed,
                    motion::StaggerSpec::page_enter(),
                );
            }
            PageAnimPhase::Exiting { elapsed, .. } => {
                motion::apply_staggered_exit(
                    scene,
                    inner,
                    *elapsed,
                    motion::StaggerSpec::page_exit(),
                );
            }
            PageAnimPhase::Idle => {}
        }

        self.last_content_h = total_h.max(viewport_h);
        self.scroll.scroll_by(0.0, self.last_content_h, self.last_viewport_h);

        // Top & Bottom Silky Dissolve Scrims (layered OVER scrolling content, UNDER top bar & bottom navbar)
        let fade_base = if is_hunter_bg { REPP_HUNTER_BG } else { pal.canvas };
        if header_h > 0.0 {
            let top_fade_h = content_top + 16.0;
            scene.insert(
                Some(root),
                Rect::new(0.0, 0.0, w, top_fade_h),
                Primitive::Background {
                    background: min_engine::scene::Background::Linear(
                        min_engine::scene::LinearGradient::new(
                            0.0,
                            vec![
                                min_engine::scene::GradientStop::new(0.0, theme::with_alpha(fade_base, 252)),
                                min_engine::scene::GradientStop::new(0.55, theme::with_alpha(fade_base, 232)),
                                min_engine::scene::GradientStop::new(0.78, theme::with_alpha(fade_base, 145)),
                                min_engine::scene::GradientStop::new(0.92, theme::with_alpha(fade_base, 40)),
                                min_engine::scene::GradientStop::new(1.0, theme::with_alpha(fade_base, 0)),
                            ],
                        ),
                    ),
                    radius: 0.0,
                },
            );
        }
        let bottom_fade_top = if !is_active_fs && !has_modal {
            (h - nav_margin_bottom - nav_h - 86.0).max(content_top)
        } else {
            (content_bottom - 56.0).max(content_top)
        };
        let bottom_fade_h = (h - bottom_fade_top).max(40.0);
        scene.insert(
            Some(root),
            Rect::new(0.0, bottom_fade_top, w, bottom_fade_h),
            Primitive::Background {
                background: min_engine::scene::Background::Linear(
                    min_engine::scene::LinearGradient::new(
                        0.0,
                        vec![
                            min_engine::scene::GradientStop::new(0.0, theme::with_alpha(fade_base, 0)),
                            min_engine::scene::GradientStop::new(0.24, theme::with_alpha(fade_base, 44)),
                            min_engine::scene::GradientStop::new(0.48, theme::with_alpha(fade_base, 145)),
                            min_engine::scene::GradientStop::new(0.70, theme::with_alpha(fade_base, 224)),
                            min_engine::scene::GradientStop::new(0.86, theme::with_alpha(fade_base, 248)),
                            min_engine::scene::GradientStop::new(1.0, theme::with_alpha(fade_base, 255)),
                        ],
                    ),
                ),
                radius: 0.0,
            },
        );

        // Top AppBar (drawn above scroll view)
        if header_h > 0.0 {
            let bar_rect = Rect::new(0.0, self.safe_top, w, header_h);
            if is_active_fs {
                self.build_active_workout_appbar(scene, root, bar_rect, &tokens, input);
            } else {
                self.build_tab_or_modal_appbar(scene, root, bar_rect, &tokens, input);
            }
        }

        // Bottom Bar
        if is_guided_fs {
            self.build_guided_workout_bottom_bar(scene, root, w, h, &tokens, input);
        } else if is_active_fs {
            self.build_active_workout_bottom_bar(scene, root, w, h, &tokens, input);
        } else if !has_modal {
            // Floating Active Workout Pill if workout is active & minimized
            if let Some(ref aw) = self.active_workout {
                let dur = Self::format_mmss(aw.elapsed_sec.round() as u64);
                let pill_w = 112.0;
                let pill_h = 38.0;
                let pill_x = w - pill_w - 16.0;
                let pill_y = h - nav_margin_bottom - nav_h - pill_h - 12.0;
                let ptag = self.alloc_tag(AppAction::ResumeActiveWorkout);
                let pid = scene.insert(
                    Some(root),
                    Rect::new(pill_x, pill_y, pill_w, pill_h),
                    Primitive::Rect {
                        fill: REPP_YELLOW,
                        radius: 19.0,
                        border_color: Some(Color::rgba(255, 255, 255, 60)),
                        border_width: 1.0,
                    },
                );
                scene.set_interactive(pid, ptag, true);
                draw_nav_icon(
                    scene,
                    Some(pid),
                    Rect::new(12.0, 10.0, 18.0, 18.0),
                    NavIcon::Play,
                    REPP_ON_YELLOW,
                    2.0,
                );
                label_weighted(
                    scene,
                    Some(pid),
                    Rect::new(34.0, 0.0, pill_w - 42.0, pill_h),
                    &dur,
                    2,
                    14.0,
                    REPP_ON_YELLOW,
                    TextAlign::Left,
                    VerticalAlign::Center,
                );
            }

            // Bottom bar of Min: the open tab is a filled pill with its name; the plus stands beside it
            let nav_rect = Rect::new(12.0, h - nav_margin_bottom - nav_h, w - 24.0 - nav_h - 10.0, nav_h);
            let nav_items = [NavIcon::Home, NavIcon::Chart, NavIcon::Nutrition, NavIcon::Profile];
            let names = ["Home", "History", "Nutrition", "Profile"].map(|n| self.tr(n));
            let items: Vec<(NavIcon, &str)> = nav_items.into_iter().zip(names).collect();
            let base = self.alloc_tag(AppAction::SelectTab(0));
            for t in [1, 2, 4] {
                self.alloc_tag(AppAction::SelectTab(t));
            }
            let mut glass = tokens.clone();
            glass.elevated_material = min_engine::scene::SurfaceMaterial::LiquidGlass(theme::glass_spec(dark).blur(18.0).clarity(0.4).tint_opacity(if dark { 0.66 } else { 0.72 }));
            glass.border = pal.border_strong;
            let nav_bar = tab_bar(scene, Some(root), nav_rect, TabBarKind::ExpandPill, &items, &self.tabs, &glass, base.0, input);
            // a tap between the tabs does not reach the cards below
            scene.set_interactive(nav_bar, WidgetTag(999_991), false);
            // Prominent central circular '+' button
            let fab_sz = nav_h;
            let fab_x = w - 12.0 - fab_sz;
            let fab_y = nav_rect.y;
            let add_tag = self.alloc_tag(AppAction::OpenCreateRoutine);
            let fab_glow = scene.insert(
                Some(root),
                Rect::new(fab_x, fab_y, fab_sz, fab_sz),
                Primitive::Rect {
                    fill: Color::TRANSPARENT,
                    radius: theme::button_radius(fab_sz, fab_sz),
                    border_color: None,
                    border_width: 0.0,
                },
            );
            let fab_btn = scene.insert(
                Some(fab_glow),
                Rect::new(0.0, 0.0, fab_sz, fab_sz),
                Primitive::Circle {
                    cx: fab_sz * 0.5,
                    cy: fab_sz * 0.5,
                    radius: fab_sz * 0.5,
                    fill: REPP_YELLOW,
                    stroke: Some((Color::rgba(255, 255, 255, 110), 1.4)),
                },
            );
            scene.set_interactive(fab_btn, add_tag, true);
            draw_nav_icon(
                scene,
                Some(fab_btn),
                Rect::new((fab_sz - 22.0) * 0.5, (fab_sz - 22.0) * 0.5, 22.0, 22.0),
                NavIcon::Plus,
                REPP_ON_YELLOW,
                2.5,
            );
        }

        // Fullscreen Animated Blur Overlays (Rest Timer, Set Type Bottom Sheet, Cancel Confirm)
        if is_active_fs {
            let show_rest = self.rest_fade.current > 0.02
                || self
                    .active_workout
                    .as_ref()
                    .map(|aw| aw.rest_overlay_visible)
                    .unwrap_or(false);
            if show_rest {
                self.build_rest_timer_overlay(scene, root, w, h, &tokens, input);
            }
            if self
                .active_workout
                .as_ref()
                .map(|aw| aw.cancel_confirm_open)
                .unwrap_or(false)
            {
                self.build_cancel_confirm_overlay(scene, root, w, h, &tokens, input);
            }
        }

        // Floating Minimized Active Workout pill bar right above the bottom nav
        if !is_active_fs && !has_modal {
            let mini_info = self
                .active_workout
                .as_ref()
                .filter(|aw| aw.minimized)
                .map(|aw| (aw.name.clone(), aw.elapsed_sec));
            if let Some((aw_name, aw_elapsed)) = mini_info {
                {
                    let bar_h = 46.0;
                    let bar_y = h - (nav_h + nav_margin_bottom + bar_h + 10.0);
                    let rtag = self.alloc_tag(AppAction::ResumeActiveWorkout);
                    let pill = scene.insert(
                        Some(root),
                        Rect::new(16.0, bar_y, w - 32.0, bar_h),
                        Primitive::Rect {
                            fill: Color::rgba(18, 22, 31, 240),
                            radius: 23.0,
                            border_color: Some(theme::with_alpha(pal.accent, 140)),
                            border_width: 1.2,
                        },
                    );
                    scene.set_interactive(pill, rtag, true);
                    scene.insert(
                        Some(pill),
                        Rect::new(16.0, 19.0, 8.0, 8.0),
                        Primitive::Circle {
                            cx: 4.0,
                            cy: 4.0,
                            radius: 4.0,
                            fill: pal.accent,
                            stroke: None,
                        },
                    );
                    let elapsed = Self::format_mmss(aw_elapsed.round() as u64);
                    label_weighted(
                        scene,
                        Some(pill),
                        Rect::new(32.0, 0.0, w - 150.0, bar_h),
                        &format!("{}  ·  {}", aw_name, elapsed),
                        3,
                        13.0,
                        pal.text_primary,
                        TextAlign::Left,
                        VerticalAlign::Center,
                    );
                    label_weighted(
                        scene,
                        Some(pill),
                        Rect::new(w - 122.0, 0.0, 76.0, bar_h),
                        &format!("{} ›", self.tr("Resume")),
                        3,
                        12.5,
                        pal.accent,
                        TextAlign::Right,
                        VerticalAlign::Center,
                    );
                }
            }
        }

        if self.sheet.visible() {
            self.build_sheet(scene, root, w, h, &tokens, input);
        }

        if self.show_onboarding && !self.show_gender_picker {
            self.build_onboarding_overlay(scene, root, w, h, &tokens, input);
        }

        if self.show_gender_picker {
            self.build_gender_picker_overlay(scene, root, w, h, &tokens, input);
        }

        if let Some(tip) = self.active_tooltip {
            self.build_tooltip_overlay(scene, root, w, h, &tokens, input, tip);
        }
    }

    fn build_tab_or_modal_appbar(
        &mut self,
        scene: &mut Scene,
        root: ElementId,
        rect: Rect,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) {
        let dark = self.data.dark_mode;
        let pal = theme::palette(dark);
        let is_modal = !matches!(self.modal, ActiveModal::None);
        let back_tag = if is_modal {
            Some(self.alloc_tag(AppAction::CancelModal))
        } else {
            None
        };

        let lang = self.data.language;
        let title = match &self.modal {
            ActiveModal::None => match self.tab {
                MainTab::Workout => i18n::tr(lang, "Workout"),
                MainTab::History => i18n::tr(lang, "History"),
                MainTab::Nutrition => i18n::tr(lang, "Nutrition"),
                MainTab::Quests => i18n::tr(lang, "Quests"),
                MainTab::Profile => i18n::tr(lang, "Profile"),
            },
            ActiveModal::ExercisesLibrary => i18n::tr(lang, "Exercises"),
            ActiveModal::ExercisePicker { .. } => i18n::tr(lang, "Pick Exercise"),
            ActiveModal::ExerciseDetail { exercise_id } => self
                .exercises
                .iter()
                .find(|e| e.id == *exercise_id)
                .map(|e| screens::library::short_name(&e.name))
                .unwrap_or_else(|| i18n::tr(lang, "Exercise")),
            ActiveModal::CreateRoutine => if self.draft_routine.editing_routine_idx.is_some() {
                i18n::tr(lang, "Edit Routine")
            } else {
                i18n::tr(lang, "New Routine")
            },
            ActiveModal::ViewRoutine { routine_idx, .. } => self
                .data
                .routines
                .get(*routine_idx)
                .map(|r| screens::library::short_name(i18n::routine_display_name(lang, r.name.as_str())))
                .unwrap_or_else(|| i18n::tr(lang, "Routine")),
            ActiveModal::PlayerProfile => i18n::tr(lang, "Hunter Profile"),
            ActiveModal::WorkoutComplete { .. } => i18n::tr(lang, "Workout Complete"),
        }
        .to_string();

        let mut actions = Vec::new();
        if matches!(self.modal, ActiveModal::None) {
            if self.tab == MainTab::Workout {
                let htag = self.alloc_tag(AppAction::SelectTab(1));
                actions.push(TopBarAction::Icon {
                    icon: NavIcon::History,
                    tag: htag,
                    tint: None,
                });
            }
            let ox = ((rect.w - 34.0) / self.last_screen_w.max(1.0)).clamp(0.05, 0.95);
            let oy = ((rect.y + rect.h * 0.5) / self.last_screen_h.max(1.0)).clamp(0.02, 0.95);
            let ttag = self.alloc_tag(AppAction::ToggleThemeAt(ox, oy));
            actions.push(TopBarAction::Icon {
                icon: if dark { NavIcon::Sun } else { NavIcon::Moon },
                tag: ttag,
                tint: Some(if dark { pal.accent } else { pal.telemetry }),
            });
        } else if matches!(self.modal, ActiveModal::ViewRoutine { .. }) {
            let tips_tag = self.alloc_tag(AppAction::OpenTipsPopup);
            actions.push(TopBarAction::Icon {
                icon: NavIcon::Bulb,
                tag: tips_tag,
                tint: Some(pal.telemetry),
            });
        }

        theme::top_bar(
            scene,
            Some(root),
            rect,
            &title,
            None,
            back_tag,
            &actions,
            &pal,
            input,
        );
    }
}
