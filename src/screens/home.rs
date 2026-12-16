//! Home tab and the routine page.
use std::sync::Arc;

use super::super::*;
use super::library::{gear_icon, short_name};
use crate::figures::Size;
use crate::theme::CardTone;

const PURPLE: Color = Color::hex(0xA855F7);
const ORANGE: Color = Color::hex(0xF97316);

impl ReppApp {
    /// Small figure picture, used wherever an exercise is listed.
    pub(crate) fn draw_figure(&mut self, scene: &mut Scene, parent: ElementId, r: Rect, id: usize, pal: &theme::ReppPalette) {
        let box_ = scene.insert(Some(parent), r, Primitive::Rect { fill: pal.surface_nested, radius: 12.0, border_color: Some(pal.border), border_width: 1.0 });
        let female = self.data.gender == crate::models::Gender::Female;
        if let Some((w, h, pixels)) = self.images.figures.still(id, female, Size::Small) {
            scene.insert(Some(box_), Rect::new(1.0, 1.0, r.w - 2.0, r.h - 2.0), Primitive::ImageRgba { width: w, height: h, pixels, radius: 11.0 });
        } else {
            let icon = self.exercises.iter().find(|e| e.id == id).map_or(NavIcon::Dumbbell, |e| gear_icon(&e.equipment));
            draw_nav_icon(scene, Some(box_), Rect::new(r.w * 0.5 - 9.0, r.h * 0.5 - 9.0, 18.0, 18.0), icon, pal.border_strong, 1.8);
        }
    }

    /// Icon + short value pairs in a row, e.g. "3 exercises, 10 sets, 36 minutes".
    fn facts(scene: &mut Scene, parent: ElementId, x: f32, y: f32, items: &[(NavIcon, String)], pal: &theme::ReppPalette) {
        let mut cx = x;
        for (icon, text) in items {
            draw_nav_icon(scene, Some(parent), Rect::new(cx, y + 2.0, 14.0, 14.0), *icon, pal.text_muted, 1.7);
            let tw = text.chars().count() as f32 * 7.6 + 6.0;
            label_weighted(scene, Some(parent), Rect::new(cx + 19.0, y, tw, 18.0), text, 2, 12.5, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
            cx += 19.0 + tw + 10.0;
        }
    }

    pub(crate) fn build_workout_home(&mut self, scene: &mut Scene, parent: ElementId, w: f32, tokens: &StyleTokens, input: &InteractionEngine) -> f32 {
        let pal = theme::palette(self.data.dark_mode);
        let lang = self.data.language;
        let pad = 16.0;
        let cw = w - pad * 2.0;
        let mut y = 8.0;

        // player card
        let dash_h = 92.0;
        let dash = theme::card(scene, Some(parent), Rect::new(pad, y, cw, dash_h), CardTone::Surface, 18.0, &pal);
        scene.set_clip(dash, true);
        let ptag = self.alloc_tag(AppAction::OpenPlayerProfile);
        scene.set_interactive(dash, ptag, true);
        if let Some((iw, ih, px)) = self.images.get_hunter_banner(self.data.gender) {
            let dw = dash_h * iw as f32 / ih.max(1) as f32;
            let x = cw - dw;
            scene.insert(Some(dash), Rect::new(x, 0.0, dw, dash_h), Primitive::ImageRgba { width: iw, height: ih, pixels: px, radius: 17.0 });
            let stop = |p: f32, a: u8| min_engine::scene::GradientStop::new(p, theme::with_alpha(pal.surface, a));
            scene.insert(
                Some(dash),
                Rect::new(x, 0.0, 44.0, dash_h),
                Primitive::Background { background: min_engine::scene::Background::Linear(min_engine::scene::LinearGradient::new(90.0, vec![stop(0.0, 255), stop(0.45, 140), stop(1.0, 0)])), radius: 0.0 },
            );
        }
        let e = 52.0;
        scene.insert(
            Some(dash),
            Rect::new(14.0, 20.0, e, e),
            Primitive::Circle { cx: e * 0.5, cy: e * 0.5, radius: e * 0.5 - 1.0, fill: theme::with_alpha(pal.accent, if pal.dark { 24 } else { 36 }), stroke: Some((theme::with_alpha(pal.accent, 175), 1.6)) },
        );
        label_weighted(scene, Some(dash), Rect::new(14.0, 20.0, e, e), self.rank_letter(), 3, 22.0, if pal.dark { pal.accent } else { pal.on_accent }, TextAlign::Center, VerticalAlign::Center);
        let level = format!("{} {}", if lang == Language::Tamil { "லெவல்" } else { "Level" }, self.data.player.level());
        label_weighted(scene, Some(dash), Rect::new(80.0, 20.0, 150.0, 24.0), &level, 3, 18.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
        let bar_w = (cw - 80.0 - 150.0).max(80.0);
        scene.insert(Some(dash), Rect::new(80.0, 54.0, bar_w, 8.0), Primitive::Rect { fill: pal.surface_elevated, radius: 4.0, border_color: None, border_width: 0.0 });
        let fill = bar_w * self.xp_progress.current.clamp(0.0, 1.0);
        if fill > 0.5 {
            scene.insert(Some(dash), Rect::new(80.0, 54.0, fill.max(8.0), 8.0), Primitive::Rect { fill: pal.accent, radius: 4.0, border_color: None, border_width: 0.0 });
        }
        y += dash_h + 12.0;

        // four numbers
        let p = &self.data.player;
        let vol = self.display_weight(p.total_volume_kg);
        let vol = if vol >= 10_000.0 { format!("{:.0}k", vol / 1000.0) } else { format!("{vol:.0}") };
        let stats: [(NavIcon, Color, String, &str); 4] = [
            (NavIcon::Dumbbell, pal.accent, p.total_workouts.to_string(), i18n::tr(lang, "Workouts")),
            (NavIcon::Trend, pal.telemetry, vol, self.weight_unit()),
            (NavIcon::Trophy, PURPLE, self.data.prs.len().to_string(), i18n::tr(lang, "PRs")),
            (NavIcon::Flame, ORANGE, p.streak_days.to_string(), i18n::tr(lang, "Streak")),
        ];
        let g = 8.0;
        let sw = (cw - g * 3.0) / 4.0;
        for (i, (icon, color, value, label)) in stats.into_iter().enumerate() {
            let c = theme::card(scene, Some(parent), Rect::new(pad + i as f32 * (sw + g), y, sw, 82.0), CardTone::Surface, 14.0, &pal);
            draw_nav_icon(scene, Some(c), Rect::new(sw * 0.5 - 9.0, 11.0, 18.0, 18.0), icon, color, 2.0);
            label_weighted(scene, Some(c), Rect::new(4.0, 32.0, sw - 8.0, 24.0), &value, 3, 18.0, pal.text_primary, TextAlign::Center, VerticalAlign::Center);
            label_weighted(scene, Some(c), Rect::new(4.0, 57.0, sw - 8.0, 16.0), label, 1, if lang == Language::Tamil { 9.0 } else { 11.0 }, pal.text_muted, TextAlign::Center, VerticalAlign::Center);
        }
        y += 94.0;

        let start = self.alloc_tag(AppAction::StartEmptyWorkout);
        theme::primary_cta(scene, Some(parent), Rect::new(pad, y, cw, 52.0), i18n::tr(lang, "Start Workout"), Some(NavIcon::Play), start, &pal, input);
        y += 64.0;

        // shortcuts
        let tiles = [
            (NavIcon::Grid, pal.accent, i18n::tr(lang, "Exercises"), AppAction::OpenExercisesLibrary),
            (NavIcon::Chart, pal.telemetry, i18n::tr(lang, "Progress"), AppAction::SelectTab(1)),
            (NavIcon::Quest, ORANGE, i18n::tr(lang, "Goals"), AppAction::SelectTab(3)),
        ];
        let tw = (cw - 20.0) / 3.0;
        for (i, (icon, color, label, act)) in tiles.into_iter().enumerate() {
            let tag = self.alloc_tag(act);
            let c = theme::card(scene, Some(parent), Rect::new(pad + i as f32 * (tw + 10.0), y, tw, 78.0), CardTone::Surface, 16.0, &pal);
            scene.set_interactive(c, tag, true);
            let s = 36.0;
            let d = scene.insert(Some(c), Rect::new((tw - s) * 0.5, 10.0, s, s), Primitive::Circle { cx: s * 0.5, cy: s * 0.5, radius: s * 0.5, fill: theme::with_alpha(color, if pal.dark { 30 } else { 40 }), stroke: None });
            draw_nav_icon(scene, Some(d), Rect::new(9.0, 9.0, 18.0, 18.0), icon, color, 2.0);
            label_weighted(scene, Some(c), Rect::new(4.0, 51.0, tw - 8.0, 20.0), label, 2, if lang == Language::Tamil { 11.0 } else { 13.0 }, pal.text_primary, TextAlign::Center, VerticalAlign::Center);
        }
        y += 96.0;

        // routines
        label_weighted(scene, Some(parent), Rect::new(pad, y, cw - 60.0, 36.0), i18n::tr(lang, "My Routines"), 3, 18.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
        let new = self.alloc_tag(AppAction::OpenCreateRoutine);
        theme::icon_btn(scene, Some(parent), Rect::new(pad + cw - 40.0, y - 2.0, 40.0, 40.0), NavIcon::Plus, theme::Tone::Plain, new, &pal, input);
        y += 46.0;
        const TAGS: [&str; 5] = ["All", "Push", "Pull", "Legs", "Custom"];
        if self.data.routines.len() > 1 {
            let cg = 6.0;
            let chip = (cw - cg * 4.0) / 5.0;
            for (i, t) in TAGS.iter().enumerate() {
                let tag = self.alloc_tag(AppAction::SelectRoutineFilter(i));
                theme::pill_chip(scene, Some(parent), Rect::new(pad + i as f32 * (chip + cg), y, chip, 34.0), i18n::tr(lang, t), self.routine_filter_idx == i, tag, &pal, input);
            }
            y += 46.0;
        }
        let want = self.routine_filter_idx;
        let list: Vec<usize> = self.data.routines.iter().enumerate().filter(|(_, r)| want == 0 || want >= TAGS.len() || r.category_tag() == TAGS[want]).map(|(i, _)| i).collect();
        if list.is_empty() {
            let tag = self.alloc_tag(AppAction::OpenCreateRoutine);
            let c = theme::card(scene, Some(parent), Rect::new(pad, y, cw, 96.0), CardTone::Surface, 16.0, &pal);
            scene.set_interactive(c, tag, true);
            draw_nav_icon(scene, Some(c), Rect::new(cw * 0.5 - 13.0, 20.0, 26.0, 26.0), NavIcon::Plus, pal.accent, 2.2);
            label_weighted(scene, Some(c), Rect::new(16.0, 56.0, cw - 32.0, 22.0), i18n::tr(lang, "New Routine"), 2, 14.0, pal.text_primary, TextAlign::Center, VerticalAlign::Center);
            return y + 130.0;
        }
        for ridx in list {
            let r = self.data.routines[ridx].clone();
            let sets: u32 = r.exercises.iter().map(|e| e.default_sets).sum();
            let n = r.exercises.len().min(4);
            let strip = if n > 0 { 84.0 } else { 0.0 };
            let h = 94.0 + strip + 60.0;
            let open = self.alloc_tag(AppAction::OpenViewRoutine(ridx));
            let c = theme::card(scene, Some(parent), Rect::new(pad, y, cw, h), CardTone::Surface, 18.0, &pal);
            scene.set_interactive(c, open, true);
            let img = self.images.get_muscle_atlas(self.data.gender, r.atlas_key());
            media_thumbnail(scene, Some(c), Rect::new(14.0, 14.0, 66.0, 66.0), img.as_ref().map(|(iw, ih, px)| (*iw, *ih, Arc::clone(px))), "", 14.0, tokens);
            let name = i18n::routine_display_name(lang, &r.name);
            label_weighted(scene, Some(c), Rect::new(94.0, 18.0, cw - 94.0 - 40.0, 26.0), short_name(name), 3, 17.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
            Self::facts(scene, c, 94.0, 50.0, &[(NavIcon::Dumbbell, r.exercises.len().to_string()), (NavIcon::List, sets.to_string()), (NavIcon::Timer, format!("{}m", r.estimated_minutes()))], &pal);
            draw_nav_icon(scene, Some(c), Rect::new(cw - 32.0, 34.0, 18.0, 18.0), NavIcon::ChevronRight, pal.text_muted, 2.0);
            let fw = (cw - 28.0 - 24.0) / 4.0;
            for (i, ex) in r.exercises.iter().take(n).enumerate() {
                self.draw_figure(scene, c, Rect::new(14.0 + i as f32 * (fw + 8.0), 94.0, fw, 72.0), ex.exercise_id, &pal);
            }
            let by = h - 56.0;
            let go = self.alloc_tag(AppAction::StartRoutine(ridx));
            let edit = self.alloc_tag(AppAction::OpenEditRoutine(ridx));
            let del = self.alloc_tag(AppAction::DeleteRoutine(ridx));
            theme::primary_cta(scene, Some(c), Rect::new(14.0, by, cw - 28.0 - 104.0, 44.0), i18n::tr(lang, "Start"), Some(NavIcon::Play), go, &pal, input);
            theme::icon_btn(scene, Some(c), Rect::new(cw - 14.0 - 96.0, by, 44.0, 44.0), NavIcon::Edit, theme::Tone::Plain, edit, &pal, input);
            theme::icon_btn(scene, Some(c), Rect::new(cw - 14.0 - 44.0, by, 44.0, 44.0), NavIcon::Trash, theme::Tone::Danger, del, &pal, input);
            y += h + 12.0;
        }
        y + 24.0
    }

    pub(crate) fn build_view_routine(&mut self, scene: &mut Scene, parent: ElementId, w: f32, _tokens: &StyleTokens, input: &InteractionEngine, routine_idx: usize, _stat_tab: usize) -> f32 {
        let Some(r) = self.data.routines.get(routine_idx).cloned() else {
            return 200.0;
        };
        let pal = theme::palette(self.data.dark_mode);
        let pad = 16.0;
        let cw = w - pad * 2.0;
        let mut y = 10.0;
        let sets: u32 = r.exercises.iter().map(|e| e.default_sets).sum();
        let volume: f32 = r.exercises.iter().map(|e| e.default_sets as f32 * e.default_reps as f32 * e.default_weight_kg).sum();
        let items = [
            (NavIcon::List, pal.accent, sets.to_string(), self.tr("Sets")),
            (NavIcon::Trend, pal.telemetry, format!("{:.0}", self.display_weight(volume)), self.weight_unit()),
            (NavIcon::Timer, pal.positive, r.estimated_minutes().to_string(), self.tr("min")),
        ];
        let tw = (cw - 16.0) / 3.0;
        for (i, (icon, color, value, label)) in items.into_iter().enumerate() {
            let c = theme::card(scene, Some(parent), Rect::new(pad + i as f32 * (tw + 8.0), y, tw, 64.0), CardTone::Surface, 14.0, &pal);
            draw_nav_icon(scene, Some(c), Rect::new(13.0, 22.0, 20.0, 20.0), icon, color, 2.0);
            label_weighted(scene, Some(c), Rect::new(42.0, 10.0, tw - 48.0, 26.0), &value, 3, 18.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
            label_weighted(scene, Some(c), Rect::new(42.0, 35.0, tw - 48.0, 16.0), label, 1, 11.5, pal.text_muted, TextAlign::Left, VerticalAlign::Center);
        }
        y += 76.0;
        let (go, sheet, edit) = (self.alloc_tag(AppAction::StartRoutine(routine_idx)), self.alloc_tag(AppAction::StartRoutineSheet(routine_idx)), self.alloc_tag(AppAction::OpenEditRoutine(routine_idx)));
        theme::primary_cta(scene, Some(parent), Rect::new(pad, y, cw - 116.0, 50.0), self.tr("Start"), Some(NavIcon::Play), go, &pal, input);
        theme::icon_btn(scene, Some(parent), Rect::new(pad + cw - 108.0, y, 50.0, 50.0), NavIcon::List, theme::Tone::Plain, sheet, &pal, input);
        theme::icon_btn(scene, Some(parent), Rect::new(pad + cw - 50.0, y, 50.0, 50.0), NavIcon::Edit, theme::Tone::Plain, edit, &pal, input);
        y += 66.0;

        for ex in &r.exercises {
            let c = theme::card(scene, Some(parent), Rect::new(pad, y, cw, 92.0), CardTone::Surface, 16.0, &pal);
            let tag = self.alloc_tag(AppAction::OpenExerciseDetail(ex.exercise_id));
            scene.set_interactive(c, tag, true);
            self.draw_figure(scene, c, Rect::new(10.0, 10.0, 72.0, 72.0), ex.exercise_id, &pal);
            label_weighted(scene, Some(c), Rect::new(96.0, 18.0, cw - 136.0, 24.0), short_name(&ex.exercise_name), 3, 15.5, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
            let work = match ex.tracking {
                TrackingType::DistanceDuration => format!("{:.1} km  ·  {} min", ex.default_distance_km, (ex.default_duration_sec / 60).max(1)),
                TrackingType::Duration => format!("{} × {}", ex.default_sets, format_duration_precise(ex.default_duration_sec.max(15))),
                _ if ex.default_weight_kg > 0.0 => format!("{} × {}  ·  {:.1} {}", ex.default_sets, ex.default_reps, self.display_weight(ex.default_weight_kg), self.weight_unit()),
                _ => format!("{} × {}", ex.default_sets, ex.default_reps),
            };
            label_weighted(scene, Some(c), Rect::new(96.0, 46.0, cw - 136.0, 22.0), &work, 2, 13.5, pal.accent_text(), TextAlign::Left, VerticalAlign::Center);
            draw_nav_icon(scene, Some(c), Rect::new(cw - 30.0, 37.0, 18.0, 18.0), NavIcon::ChevronRight, pal.text_muted, 2.0);
            y += 102.0;
        }
        y + 24.0
    }
}
