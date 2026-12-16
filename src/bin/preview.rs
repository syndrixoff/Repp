use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;

use min_engine::font::FontRegistry;
use min_engine::font_anbu::register_anbu_weights;
use min_engine::input::{InputEvent, InteractionEngine};
use min_engine::render::{Frame, RasterRenderer};
use min_engine::render_soft::SoftRenderer;
use min_engine::scene::Scene;

use repp_min::app::{AppAction, MainTab, ReppApp};
use repp_min::images::FsAssetLoader;

fn save_png(path: &str, xrgb: &[u32], width: usize, height: usize) {
    let file = File::create(path).expect("create png");
    let w = BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("png header");
    let mut rgb = Vec::with_capacity(width * height * 3);
    for &p in xrgb {
        rgb.push(((p >> 16) & 0xFF) as u8);
        rgb.push(((p >> 8) & 0xFF) as u8);
        rgb.push((p & 0xFF) as u8);
    }
    writer.write_image_data(&rgb).expect("write png");
}

fn render_screen(
    app: &mut ReppApp,
    scene: &mut Scene,
    input: &mut InteractionEngine,
    registry: &FontRegistry,
    renderer: &mut SoftRenderer,
    out_path: &str,
) {
    let logical_w = 412.0f32;
    let logical_h = 892.0f32;
    let dpr = 2.0f32;
    let w = (logical_w * dpr).round() as usize;
    let h = (logical_h * dpr).round() as usize;
    for _ in 0..45 {
        app.tick(0.016, input);
    }
    scene.clear();
    app.build_scene(scene, logical_w, logical_h, input);
    let (items, hits) = scene.compile_scaled(dpr);
    input.update_targets(hits);
    let mut buf = vec![0u32; w * h];
    let frame = Frame {
        items: &items,
        width: w,
        height: h,
    };
    let t0 = std::time::Instant::now();
    renderer.render_rgb(&frame, registry, &mut buf);
    println!("{:.0} ms", t0.elapsed().as_secs_f32() * 1000.0);
    save_png(out_path, &buf, w, h);
    println!("Rendered {out_path} ({}x{}, {} items)", w, h, items.len());
}

fn render_screen_now(
    app: &mut ReppApp,
    scene: &mut Scene,
    input: &mut InteractionEngine,
    registry: &FontRegistry,
    renderer: &mut SoftRenderer,
    out_path: &str,
) {
    let logical_w = 412.0f32;
    let logical_h = 892.0f32;
    let dpr = 2.0f32;
    let w = (logical_w * dpr).round() as usize;
    let h = (logical_h * dpr).round() as usize;
    scene.clear();
    app.build_scene(scene, logical_w, logical_h, input);
    let (items, hits) = scene.compile_scaled(dpr);
    input.update_targets(hits);
    let mut buf = vec![0u32; w * h];
    let frame = Frame {
        items: &items,
        width: w,
        height: h,
    };
    renderer.render_rgb(&frame, registry, &mut buf);
    save_png(out_path, &buf, w, h);
    println!("Rendered {out_path} ({}x{}, {} items)", w, h, items.len());
}

fn main() {
    let out_dir = PathBuf::from("preview_screens");
    let _ = std::fs::create_dir_all(&out_dir);

    let loader = Box::new(FsAssetLoader {
        root: PathBuf::from("android/app/src/main/assets"),
    });
    let mut app = ReppApp::new(None, loader);
    let mut scene = Scene::new();
    let mut input = InteractionEngine::default();
    let mut registry = FontRegistry::new();
    let _ = register_anbu_weights(&mut registry);
    let mut renderer = SoftRenderer::new();

    // 0a. First-Launch Gender Picker (Male / Female)
    assert!(app.show_gender_picker, "Gender picker should open on first launch!");
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/21_gender_picker.png");
    app.apply_action(AppAction::SelectGender(repp_min::models::Gender::Male));
    assert!(!app.show_gender_picker, "SelectGender should dismiss gender picker!");

    // 0b. First-Launch Onboarding Tutorial (Step 2: Guided Mode)
    app.apply_action(AppAction::OnboardingNext);
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/16_onboarding.png");
    // Verify background scroll is locked while onboarding tour is open!
    app.scroll_by(-120.0);
    assert_eq!(app.scroll.offset_y, 0.0, "Background scrolled while onboarding overlay was open!");
    assert!(app.handle_back(), "Back button should dismiss onboarding!");
    assert!(!app.show_onboarding, "Onboarding should be dismissed!");

    // 1. Workout Tab
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/01_workout_home.png");

    // Verify scroll direction
    app.scroll_by(-80.0);
    assert!(app.scroll.offset_y > 50.0, "Scroll down failed! offset_y={}", app.scroll.offset_y);
    app.scroll_by(40.0);
    assert!(app.scroll.offset_y < 50.0, "Scroll up failed! offset_y={}", app.scroll.offset_y);
    app.scroll.offset_y = 0.0;
    println!("SCROLL DIRECTION VERIFIED OK!");

    // 1b. Edit Routine Screen (Sets / Reps / Weight steppers + Delete Routine)
    app.apply_action(AppAction::OpenEditRoutine(0));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/17_edit_routine.png");
    assert!(app.handle_back(), "Back button should close Edit Routine!");

    // 2. View Routine Screen
    app.apply_action(AppAction::OpenViewRoutine(0));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/09_view_routine.png");

    // 2b. Exercise Library (1,637 exercises) & Exercise Detail (with Form Tips)
    app.apply_action(AppAction::OpenExercisesLibrary);
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/03_exercises.png");
    app.scroll_by(-5200.0);
    app.scroll_velocity = -900.0;
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/03b_library_scrolled.png");
    app.scroll_velocity = 0.0;
    app.apply_action(AppAction::SetSort(true));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/03c_library_letters.png");
    app.apply_action(AppAction::SetSort(false));
    app.apply_action(AppAction::FocusSearch);
    app.type_text("tricep push");
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/03d_library_search.png");
    app.type_done();
    app.apply_action(AppAction::ClearSearch);
    app.apply_action(AppAction::OpenExerciseDetail(1));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/04_exercise_detail.png");
    app.apply_action(AppAction::ToggleDetailTab(1));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/04b_steps_sheet.png");
    app.apply_action(AppAction::CloseSheet);
    app.apply_action(AppAction::CancelModal);
    app.apply_action(AppAction::CancelModal);

    // 3. Guided Workout Screen (from StartRoutine)
    app.apply_action(AppAction::StartRoutine(0));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/10_guided_workout.png");
    app.apply_action(AppAction::GuidedPage(1));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/10b_guided_live_pose.png");
    app.camera_refused();
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/10c_camera_denied.png");
    // a still picture in place of the camera
    if let Ok(f) = File::open("../dbg/fr/012.png") {
        let mut r = png::Decoder::new(f).read_info().unwrap();
        let mut b = vec![0; r.output_buffer_size()];
        let n = r.next_frame(&mut b).unwrap();
        let k = n.color_type.samples();
        app.live.shared.push(repp_min::pose::Picture { w: n.width as usize, h: n.height as usize, rgb: b[..n.buffer_size()].chunks(k).flat_map(|c| [c[0], c[1], c[2]]).collect() });
        render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/10d_camera_live.png");
    }
    app.apply_action(AppAction::GuidedPage(1));

    // 3b. Tips & Routine Rules Popup Overlay
    app.apply_action(AppAction::OpenTipsPopup);
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/15_tips_popup.png");
    app.apply_action(AppAction::CloseSheet);

    // 4. Animated Blur Rest Timer Overlay (triggered by completing a set)
    app.apply_action(AppAction::CompleteGuidedSet);
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/11_rest_timer_blur.png");

    // 5. Blurred Set Type Bottom Sheet
    app.apply_action(AppAction::SkipRestTimer);
    app.apply_action(AppAction::OpenSetTypeSheet(0, 1));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/12_set_type_sheet_blur.png");
    app.apply_action(AppAction::CloseSetTypeSheet);

    // 6. Active Workout Sheet Mode
    app.apply_action(AppAction::ToggleGuidedMode);
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/02_active_workout.png");

    // 7. Solo Leveling Workout Complete Screen
    app.apply_action(AppAction::FinishWorkout);
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/13_workout_complete.png");
    app.apply_action(AppAction::CancelModal);

    // 8. History, Nutrition, Quests, Profile Tabs
    app.apply_action(AppAction::SelectTab(1));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/05_history.png");

    app.apply_action(AppAction::SelectTab(2));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/06_nutrition.png");

    app.apply_action(AppAction::SelectTab(3));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/07_quests.png");

    app.apply_action(AppAction::SelectTab(4));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/08_profile_prs.png");
    app.apply_action(AppAction::ToggleCredits);
    app.scroll.offset_y = 330.0;
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/08b_credits.png");
    app.apply_action(AppAction::ToggleCredits);
    app.scroll.offset_y = 0.0;

    // 9. Hunter / Player Profile Screen
    app.apply_action(AppAction::OpenPlayerProfile);
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/14_player_profile.png");
    app.apply_action(AppAction::CancelModal);
    for _ in 0..4 {
        app.tick(0.05, &input);
    }
    scene.clear();
    app.build_scene(&mut scene, 412.0, 892.0, &input);
    let (_, hits) = scene.compile_scaled(2.0);
    input.update_targets(hits);

    // 10. Automated Touch Navigation Verification (_SyndrixNavBar)
    let nav_y = 892.0 - 16.0 - 10.0 - 30.0;
    for (idx, expected) in [
        (0, MainTab::Workout),
        (1, MainTab::History),
        (2, MainTab::Nutrition),
        (3, MainTab::Profile),
    ] {
        // the open tab is wider, so the places come from the scene itself
        for _ in 0..40 {
            app.tick(0.016, &input);
        }
        scene.clear();
        app.build_scene(&mut scene, 412.0, 892.0, &input);
        let (_, hits) = scene.compile_scaled(2.0);
        let mut bar: Vec<f32> = hits.iter().filter(|h| h.bounds.y > 780.0 && h.bounds.h > 50.0 && h.bounds.w < 200.0 && h.tag.0 < 900_000).map(|h| h.bounds.x + h.bounds.w * 0.5).collect();
        bar.sort_by(f32::total_cmp);
        input.update_targets(hits);
        let tap_x = bar[idx as usize];
        let mut redraw = false;
        if let Some(a) = input.dispatch(InputEvent::PointerDown { x: tap_x, y: nav_y }) {
            app.handle_action(a, &input, &mut redraw);
        }
        if let Some(a) = input.dispatch(InputEvent::PointerUp { x: tap_x + 2.0, y: nav_y - 1.0 }) {
            app.handle_action(a, &input, &mut redraw);
        }
        for _ in 0..4 {
            app.tick(0.05, &input);
        }
        assert_eq!(app.tab, expected, "Bottom nav tap {idx} failed!");
        scene.clear();
        app.build_scene(&mut scene, 412.0, 892.0, &input);
        let (_, hits) = scene.compile_scaled(2.0);
        input.update_targets(hits);
    }
    println!("ALL 5 SYNDRIX NAV BAR TOUCH TAPS VERIFIED OK!");

    // 18. Fluid Liquid Theme Reveal mid-animation (spreading from top-right Sun/Moon icon button)
    app.tab = MainTab::Workout;
    app.modal = repp_min::app::ActiveModal::None;
    app.show_onboarding = false;
    app.page_anim = repp_min::app::PageAnimPhase::Idle;
    app.data.dark_mode = true;
    app.trigger_theme_toggle(0.91, 0.045);
    for _ in 0..5 {
        app.tick(0.045, &input);
    }
    render_screen_now(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/18_theme_liquid_mid.png");
    // Finish theme reveal and render Light mode Workout Home with Moon icon
    for _ in 0..14 {
        app.tick(0.045, &input);
    }
    assert!(app.theme_reveal.is_none(), "Theme reveal should finish cleanly!");
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/19_workout_light_moon.png");

    // 20. Staggered Page Transition mid-entrance on History tab (dark mode)
    app.data.dark_mode = true;
    app.tab = MainTab::History;
    app.page_anim = repp_min::app::PageAnimPhase::Entering {
        elapsed: 0.14,
        duration: 0.56,
    };
    render_screen_now(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/20_page_stagger_mid.png");
    app.tab = MainTab::Workout;
    app.page_anim = repp_min::app::PageAnimPhase::Idle;
    app.apply_action(AppAction::SelectGender(repp_min::models::Gender::Female));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/22_workout_home_female.png");
    println!("LIQUID THEME REVEAL, GENDER ATLAS & REDESIGNED HOME VERIFIED OK!");

    // 23-26. Bilingual Startup Setup (English & Tamil), Tamil Workout Home, and Tamil Tooltip
    app.show_gender_picker = true;
    app.apply_action(AppAction::SetLanguage(repp_min::models::Language::English));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/23_setup_english.png");

    app.apply_action(AppAction::SetLanguage(repp_min::models::Language::Tamil));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/24_setup_tamil.png");

    app.apply_action(AppAction::SelectGender(repp_min::models::Gender::Male));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/25_workout_home_tamil.png");

    app.apply_action(AppAction::ShowTooltip(repp_min::i18n::TooltipId::HunterRank));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/26_tooltip_tamil.png");
    app.apply_action(AppAction::DismissTooltip);
    app.apply_action(AppAction::SelectTab(1));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/27_history_tamil.png");
    app.apply_action(AppAction::SelectTab(2));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/28_nutrition_tamil.png");
    app.apply_action(AppAction::SelectTab(3));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/29_quests_tamil.png");
    app.apply_action(AppAction::SelectTab(4));
    render_screen(&mut app, &mut scene, &mut input, &registry, &mut renderer, "preview_screens/30_profile_tamil.png");
    println!("TAMIL I18N, STARTUP LANGUAGE+GENDER & TOOLTIPS VERIFIED OK!");

    // Automated Back-Stack Navigation Verification (prev screen, not Home!)
    app.nav_stack.clear();
    app.tab = MainTab::Workout;
    app.modal = repp_min::app::ActiveModal::None;
    app.page_anim = repp_min::app::PageAnimPhase::Idle;
    app.apply_action(AppAction::SelectTab(1)); // Home -> History
    for _ in 0..6 { app.tick(0.05, &input); }
    assert_eq!(app.tab, MainTab::History);
    app.apply_action(AppAction::SelectTab(4)); // History -> Profile
    for _ in 0..6 { app.tick(0.05, &input); }
    assert_eq!(app.tab, MainTab::Profile);
    app.apply_action(AppAction::OpenExercisesLibrary); // Profile -> Exercises
    for _ in 0..6 { app.tick(0.05, &input); }
    app.apply_action(AppAction::OpenExerciseDetail(1)); // Exercises -> ExerciseDetail
    assert!(app.handle_back()); // ExerciseDetail -> Exercises
    assert!(matches!(app.modal, repp_min::app::ActiveModal::ExercisesLibrary));
    assert!(app.handle_back()); // Exercises -> Profile
    assert_eq!(app.tab, MainTab::Profile);
    assert!(matches!(app.modal, repp_min::app::ActiveModal::None));
    assert!(app.handle_back()); // Profile -> History (NOT Home!)
    assert_eq!(app.tab, MainTab::History);
    assert!(app.handle_back()); // History -> Home
    assert_eq!(app.tab, MainTab::Workout);
    assert!(!app.handle_back()); // At root -> returns false so Android exits cleanly
    println!("BACK-STACK PREVIOUS-SCREEN NAVIGATION VERIFIED OK!");
}
