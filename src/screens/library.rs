//! Exercise library, exercise page and the live 3D viewer.
use super::super::*;
use crate::figures::Size;
use crate::motion::{muscle_names, View};
use crate::theme::CardTone;

/// Filter value, icon, short label.
const GEAR: [(usize, NavIcon); 7] = [(0, NavIcon::Grid), (1, NavIcon::Barbell), (2, NavIcon::Dumbbell), (3, NavIcon::Machine), (4, NavIcon::Cable), (5, NavIcon::Person), (6, NavIcon::Kettlebell)];

pub(crate) fn gear_icon(equipment: &str) -> NavIcon {
    match equipment {
        "Barbell" => NavIcon::Barbell,
        "Dumbbell" | "Plate" => NavIcon::Dumbbell,
        "Kettlebell" => NavIcon::Kettlebell,
        "Machine" => NavIcon::Machine,
        "Cable" | "Suspension" => NavIcon::Cable,
        "Resistance Band" => NavIcon::Band,
        _ => NavIcon::Person,
    }
}

/// "Bench Press (Barbell)" -> "Bench Press": the icon already tells the equipment.
pub(crate) fn short_name(name: &str) -> &str {
    match name.rfind(" (") {
        Some(i) if name.ends_with(')') && i > 3 => &name[..i],
        _ => name,
    }
}

impl ReppApp {
    /// Live figure that can be turned with a finger, with its controls drawn on top.
    pub(crate) fn build_viewer(&mut self, scene: &mut Scene, parent: ElementId, rect: Rect, exercise_id: usize, controls: bool, input: &InteractionEngine) {
        let pal = theme::palette(self.data.dark_mode);
        if self.viewer_id != exercise_id {
            self.viewer_id = exercise_id;
            self.viewer_yaw = 0.0;
            self.viewer_pitch = 8.0;
            self.viewer_clock = 0.0;
        }
        let (top, bottom) = if pal.dark { (Color::rgb(30, 36, 50), Color::rgb(10, 13, 20)) } else { (Color::rgb(250, 251, 253), Color::rgb(214, 221, 232)) };
        let stage = scene.insert(Some(parent), rect, Primitive::Rect { fill: bottom, radius: 18.0, border_color: Some(pal.border), border_width: 1.0 });
        scene.insert(
            Some(stage),
            Rect::new(1.0, 1.0, rect.w - 2.0, rect.h - 2.0),
            Primitive::Background {
                background: min_engine::scene::Background::Radial(min_engine::scene::RadialGradient::new(
                    0.5,
                    0.42,
                    0.75,
                    vec![min_engine::scene::GradientStop::new(0.0, top), min_engine::scene::GradientStop::new(1.0, bottom)],
                )),
                radius: 17.0,
            },
        );
        let tag = self.alloc_tag(AppAction::ToggleVideoPlay);
        scene.set_interactive(stage, tag, true);
        self.viewer_tag = Some(tag);

        // drawn a little below screen resolution; the figure itself is supersampled
        let k = 1.45;
        let size = ((rect.w * k) as usize & !1, (rect.h * k) as usize & !1);
        let view = View { yaw: self.viewer_yaw, pitch: self.viewer_pitch, zoom: 1.08 };
        let female = self.data.gender == crate::models::Gender::Female;
        if let Some((iw, ih, pixels)) = self.images.figures.live(exercise_id, female, self.viewer_clock, view, size) {
            scene.insert(Some(stage), Rect::new(0.0, 0.0, rect.w, rect.h), Primitive::ImageRgba { width: iw, height: ih, pixels, radius: 18.0 });
        }
        if !self.video_playing {
            let s = 52.0;
            let b = scene.insert(
                Some(stage),
                Rect::new((rect.w - s) * 0.5, (rect.h - s) * 0.5, s, s),
                Primitive::Circle { cx: s * 0.5, cy: s * 0.5, radius: s * 0.5, fill: Color::rgba(0, 0, 0, 150), stroke: None },
            );
            draw_nav_icon(scene, Some(b), Rect::new(16.0, 15.0, 22.0, 22.0), NavIcon::Play, Color::WHITE, 2.4);
        }
        if !controls {
            return;
        }
        let gender = self.alloc_tag(AppAction::SelectGender(if female { crate::models::Gender::Male } else { crate::models::Gender::Female }));
        let turn = self.alloc_tag(AppAction::ViewerTurn);
        let speed = self.alloc_tag(AppAction::ToggleVideoSpeed);
        let x = rect.w - 46.0;
        theme::icon_btn(scene, Some(stage), Rect::new(x, 10.0, 36.0, 36.0), NavIcon::Rotate3d, theme::Tone::Glass, turn, &pal, input);
        theme::icon_btn(scene, Some(stage), Rect::new(x, 54.0, 36.0, 36.0), if female { NavIcon::Female } else { NavIcon::Male }, theme::Tone::Glass, gender, &pal, input);
        let sb = theme::icon_btn(scene, Some(stage), Rect::new(x, 98.0, 36.0, 36.0), NavIcon::Minus, theme::Tone::Empty, speed, &pal, input);
        let slow = self.video_speed < 0.9;
        label_weighted(scene, Some(sb), Rect::new(0.0, 0.0, 36.0, 36.0), if slow { "½×" } else { "1×" }, 3, 12.5, if slow { pal.accent } else { theme::glass_ink(&pal) }, TextAlign::Center, VerticalAlign::Center);
    }

    /// Row of muscle names: filled = main, outlined = helping. Returns the height used.
    fn muscle_row(&self, scene: &mut Scene, parent: ElementId, y: f32, pad: f32, cw: f32, id: usize, pal: &theme::ReppPalette) -> f32 {
        let Some(s) = self.images.figures.spec(id) else { return 0.0 };
        let main = muscle_names(s.main);
        let helps: Vec<_> = muscle_names(s.helps).into_iter().filter(|m| !main.contains(m)).collect();
        let (mut x, mut yy) = (pad, y);
        for (m, strong) in main.iter().map(|m| (m, true)).chain(helps.iter().take(4).map(|m| (m, false))) {
            let label = i18n::muscle_or_equip(self.data.language, m);
            let mw = (label.chars().count() as f32 * 7.0 + 34.0).min(cw);
            if x + mw > pad + cw && x > pad {
                x = pad;
                yy += 34.0;
            }
            let c = scene.insert(
                Some(parent),
                Rect::new(x, yy, mw, 28.0),
                Primitive::Rect {
                    fill: if strong { theme::with_alpha(pal.accent, if pal.dark { 34 } else { 70 }) } else { pal.surface },
                    radius: 14.0,
                    border_color: Some(if strong { theme::with_alpha(pal.accent, 130) } else { pal.border }),
                    border_width: 1.0,
                },
            );
            scene.insert(Some(c), Rect::new(11.0, 10.0, 8.0, 8.0), Primitive::Circle { cx: 4.0, cy: 4.0, radius: 4.0, fill: if strong { pal.accent } else { Color::rgb(168, 138, 70) }, stroke: None });
            label_weighted(scene, Some(c), Rect::new(24.0, 0.0, mw - 30.0, 28.0), label, if strong { 3 } else { 1 }, 12.0, if strong { pal.text_primary } else { pal.text_muted }, TextAlign::Left, VerticalAlign::Center);
            x += mw + 8.0;
        }
        if main.is_empty() && helps.is_empty() {
            0.0
        } else {
            yy - y + 28.0
        }
    }

    pub(crate) fn build_exercises_screen(&mut self, scene: &mut Scene, parent: ElementId, w: f32, tokens: &StyleTokens, input: &InteractionEngine, is_picker: bool) -> f32 {
        let pal = theme::palette(self.data.dark_mode);
        let pad = 16.0;
        let cw = w - pad * 2.0;
        let mut y = 10.0;
        let muscle = MUSCLE_FILTERS[self.muscle_filter_idx];
        self.library();
        let total: usize = self.lib.iter().map(|s| s.ids.len()).sum();

        // search: the text belongs to the app, so it is still there after going back
        let (st, sx) = (self.alloc_tag(AppAction::FocusSearch), self.alloc_tag(AppAction::ClearSearch));
        let query = self.query.clone();
        search_bar(scene, Some(parent), Rect::new(pad, y, cw, 48.0), &query, self.tr("Search exercises or muscles"), self.typing, self.caret < 0.56, tokens, st, sx);
        y += 58.0;

        // equipment: one row of icons
        let gap = 8.0;
        let bw = (cw - gap * (GEAR.len() as f32 - 1.0)) / GEAR.len() as f32;
        for (i, (f, icon)) in GEAR.iter().enumerate() {
            let tag = self.alloc_tag(AppAction::SelectEquipmentFilter(*f));
            let tone = if *f == self.equipment_filter_idx { theme::Tone::Accent } else { theme::Tone::Plain };
            theme::icon_btn(scene, Some(parent), Rect::new(pad + i as f32 * (bw + gap), y, bw, 44.0), *icon, tone, tag, &pal, input);
        }
        y += 54.0;

        // two drop-downs: which muscle, and how the list is sorted
        let half = (cw - 8.0) * 0.5;
        let open_tag = self.alloc_tag(AppAction::ToggleMuscleFilter);
        let bar = theme::card(scene, Some(parent), Rect::new(pad, y, half, 44.0), CardTone::Surface, 14.0, &pal);
        scene.set_interactive(bar, open_tag, true);
        draw_nav_icon(scene, Some(bar), Rect::new(13.0, 12.0, 18.0, 18.0), NavIcon::Target, if self.muscle_filter_idx > 0 { pal.accent } else { pal.text_muted }, 1.8);
        let title = if muscle == "All" { self.tr("All muscles") } else { i18n::muscle_or_equip(self.data.language, muscle) };
        label_weighted(scene, Some(bar), Rect::new(38.0, 0.0, half - 66.0, 44.0), title, 3, 14.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
        draw_nav_icon(scene, Some(bar), Rect::new(half - 28.0, 13.0, 17.0, 17.0), if self.muscles_open { NavIcon::Minus } else { NavIcon::ChevronDown }, pal.text_muted, 2.0);
        let sort_tag = self.alloc_tag(AppAction::ToggleSort);
        let sort = theme::card(scene, Some(parent), Rect::new(pad + half + 8.0, y, half, 44.0), CardTone::Surface, 14.0, &pal);
        scene.set_interactive(sort, sort_tag, true);
        draw_nav_icon(scene, Some(sort), Rect::new(13.0, 13.0, 18.0, 18.0), NavIcon::List, pal.text_muted, 1.8);
        label_weighted(scene, Some(sort), Rect::new(38.0, 0.0, half - 66.0, 44.0), self.tr(if self.data.library_az { "By letter" } else { "By muscle" }), 3, 14.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
        draw_nav_icon(scene, Some(sort), Rect::new(half - 28.0, 13.0, 17.0, 17.0), if self.sort_open { NavIcon::Minus } else { NavIcon::ChevronDown }, pal.text_muted, 2.0);
        y += 52.0;
        if self.sort_open {
            for (i, (az, label)) in [(false, "By muscle and combination"), (true, "By letter, A to Z")].into_iter().enumerate() {
                let tag = self.alloc_tag(AppAction::SetSort(az));
                let on = self.data.library_az == az;
                let c = theme::card(scene, Some(parent), Rect::new(pad, y + i as f32 * 52.0, cw, 46.0), if on { CardTone::Elevated } else { CardTone::Surface }, 14.0, &pal);
                scene.set_interactive(c, tag, true);
                label_weighted(scene, Some(c), Rect::new(16.0, 0.0, cw - 60.0, 46.0), self.tr(label), 2, 14.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
                if on {
                    draw_nav_icon(scene, Some(c), Rect::new(cw - 34.0, 14.0, 18.0, 18.0), NavIcon::Check, pal.accent_text(), 2.2);
                }
            }
            y += 108.0;
        }
        if self.muscles_open {
            let (mut x, mut yy) = (pad, y);
            for (i, m) in MUSCLE_FILTERS.iter().enumerate() {
                let label = i18n::muscle_or_equip(self.data.language, m);
                let mw = label.chars().count() as f32 * 7.2 + 26.0;
                if x + mw > pad + cw {
                    x = pad;
                    yy += 40.0;
                }
                let tag = self.alloc_tag(AppAction::SelectMuscleFilter(i));
                theme::pill_chip(scene, Some(parent), Rect::new(x, yy, mw, 32.0), label, i == self.muscle_filter_idx, tag, &pal, input);
                x += mw + 8.0;
            }
            y = yy + 44.0;
        }

        if total == 0 {
            self.lib_tops.clear();
            let c = theme::card(scene, Some(parent), Rect::new(pad, y, cw, 130.0), CardTone::Surface, 16.0, &pal);
            draw_nav_icon(scene, Some(c), Rect::new(cw * 0.5 - 16.0, 28.0, 32.0, 32.0), NavIcon::Search, pal.text_muted, 2.2);
            label_weighted(scene, Some(c), Rect::new(16.0, 74.0, cw - 32.0, 22.0), self.tr("No Matching Exercises"), 2, 14.0, pal.text_primary, TextAlign::Center, VerticalAlign::Center);
            return y + 160.0;
        }

        // one continuous list; only what is near the screen is drawn
        let female = self.data.gender == crate::models::Gender::Female;
        let searching = !self.query.trim().is_empty();
        let g = 10.0;
        let gw = if searching { cw } else { cw - 18.0 };
        let tw = (gw - g) * 0.5;
        let ph = tw * 0.81;
        let th = ph + 52.0;
        let (from, to) = (self.scroll.offset_y - 260.0, self.scroll.offset_y + self.last_viewport_h + 260.0);
        let sections = std::mem::take(&mut self.lib);
        let mut tops = Vec::with_capacity(sections.len());
        let lang = self.data.language;
        let titled = |t: &str| t.split(" + ").map(|p| crate::search::GROUPS.iter().find(|g| crate::search::short(g) == p).filter(|_| lang == Language::Tamil).map_or(p.to_string(), |g| i18n::muscle_or_equip(lang, g).to_string())).collect::<Vec<_>>().join(" + ");
        for s in &sections {
            tops.push(y);
            if !searching {
                if y > from && y < to {
                    label_weighted(scene, Some(parent), Rect::new(pad + 2.0, y, gw - 70.0, 30.0), &titled(&s.title), 3, 16.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
                    label_weighted(scene, Some(parent), Rect::new(pad + gw - 66.0, y, 62.0, 30.0), &s.ids.len().to_string(), 1, 13.0, pal.text_muted, TextAlign::Right, VerticalAlign::Center);
                }
                y += 36.0;
            }
            for (i, id) in s.ids.iter().enumerate() {
                let (cx, cy) = (pad + (i % 2) as f32 * (tw + g), y + (i / 2) as f32 * (th + g));
                if cy + th < from || cy > to {
                    continue;
                }
                let (name, equipment, muscle) = {
                    let Some(e) = self.exercises.iter().find(|e| e.id == *id) else { continue };
                    (short_name(&e.name).to_string(), e.equipment.clone(), e.primary_muscle.clone())
                };
                let card = theme::card(scene, Some(parent), Rect::new(cx, cy, tw, th), CardTone::Surface, 16.0, &pal);
                let tag = self.alloc_tag(if is_picker { AppAction::PickExercise(*id) } else { AppAction::OpenExerciseDetail(*id) });
                scene.set_interactive(card, tag, true);
                match self.images.figures.still(*id, female, Size::Card) {
                    Some((iw, ih, pixels)) => {
                        scene.insert(Some(card), Rect::new(0.0, 2.0, tw, ph), Primitive::ImageRgba { width: iw, height: ih, pixels, radius: 15.0 });
                    }
                    None => draw_nav_icon(scene, Some(card), Rect::new(tw * 0.5 - 14.0, ph * 0.5 - 14.0, 28.0, 28.0), gear_icon(&equipment), pal.border_strong, 2.0),
                }
                draw_nav_icon(scene, Some(card), Rect::new(10.0, 10.0, 18.0, 18.0), gear_icon(&equipment), pal.text_muted, 1.7);
                if is_picker {
                    let s = 30.0;
                    let b = scene.insert(Some(card), Rect::new(tw - s - 8.0, 8.0, s, s), Primitive::Circle { cx: s * 0.5, cy: s * 0.5, radius: s * 0.5, fill: pal.accent, stroke: None });
                    draw_nav_icon(scene, Some(b), Rect::new(7.0, 7.0, 16.0, 16.0), NavIcon::Plus, pal.on_accent, 2.4);
                }
                label_weighted(scene, Some(card), Rect::new(12.0, ph + 4.0, tw - 22.0, 20.0), &name, 3, 13.5, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
                label_weighted(scene, Some(card), Rect::new(12.0, ph + 24.0, tw - 22.0, 18.0), &format!("{} · {}", i18n::muscle_or_equip(lang, &muscle), i18n::muscle_or_equip(lang, &equipment)), 1, 11.5, pal.text_muted, TextAlign::Left, VerticalAlign::Center);
            }
            y += s.ids.len().div_ceil(2) as f32 * (th + g) + 8.0;
        }
        // the index stays at the edge while the list moves
        if !searching && sections.len() > 2 {
            // below the filters while they are on screen
            let top = (tops[0] - self.scroll.offset_y).max(12.0);
            let (hh, iw) = (self.last_viewport_h - top - 12.0, 210.0);
            let names: Vec<String> = sections.iter().map(|s| titled(&s.title)).collect();
            let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
            let r = Rect::new(w - iw - 2.0, self.scroll.offset_y + top, iw, hh);
            let tag = self.alloc_tag(AppAction::Index);
            section_index(scene, Some(parent), r, &names, &self.index, tokens, tag);
            self.index_tag = Some(tag);
            self.index_rect = Rect::new(r.x, self.safe_top + 54.0 + top, iw, hh);
        }
        self.lib = sections;
        self.lib_tops = tops;
        y + 24.0
    }

    pub(crate) fn build_exercise_detail(&mut self, scene: &mut Scene, parent: ElementId, w: f32, _tokens: &StyleTokens, input: &InteractionEngine, exercise_id: usize) -> f32 {
        let Some(ex) = self.exercises.iter().find(|e| e.id == exercise_id).cloned() else {
            return 200.0;
        };
        let pal = theme::palette(self.data.dark_mode);
        let pad = 16.0;
        let cw = w - pad * 2.0;
        let mut y = 10.0;

        let vh = 372.0;
        self.build_viewer(scene, parent, Rect::new(pad, y, cw, vh), ex.id, true, input);
        y += vh + 14.0;

        let used = self.muscle_row(scene, parent, y, pad, cw, ex.id, &pal);
        if used > 0.0 {
            y += used + 14.0;
        }

        let add = self.alloc_tag(AppAction::PickExercise(ex.id));
        theme::primary_cta(scene, Some(parent), Rect::new(pad, y, cw, 48.0), self.tr("Add to Workout"), Some(NavIcon::Plus), add, &pal, input);
        y += 62.0;

        if let Some(pr) = self.data.prs.iter().find(|p| p.exercise_id == ex.id).cloned() {
            let gap = 10.0;
            let tw = (cw - gap * 2.0) / 3.0;
            let unit = self.weight_unit();
            let items = [
                (self.tr("MAX WEIGHT"), format!("{:.1}{}", self.display_weight(pr.max_weight_kg), unit), pal.accent),
                (self.tr("EST. 1RM"), format!("{:.1}{}", self.display_weight(pr.best_est_1rm_kg), unit), pal.positive),
                (self.tr("BEST SET"), format!("{:.0}{}", self.display_weight(pr.max_volume_set_kg), unit), pal.telemetry),
            ];
            for (i, (l, v, c)) in items.into_iter().enumerate() {
                theme::stat_tile(scene, Some(parent), Rect::new(pad + i as f32 * (tw + gap), y, tw, 72.0), l, &v, Some(c), &pal);
            }
            y += 86.0;
        }

        // steps and tips open in a sheet
        if !ex.also.is_empty() {
            let line = format!("{}: {}", self.tr("Also called"), ex.also.iter().take(4).cloned().collect::<Vec<_>>().join(", "));
            y += wrapped_text(scene, Some(parent), pad + 2.0, y, cw - 4.0, &line, 0, 12.5, 18.0, pal.text_muted) + 12.0;
        }
        let sections: [(usize, NavIcon, &'static str, &Vec<String>); 2] = [(1, NavIcon::List, "Steps", &ex.how_to), (2, NavIcon::Bulb, "Tips", &ex.form_tips)];
        let bw = (cw - 10.0) * 0.5;
        for (k, icon, label, lines) in &sections {
            if lines.is_empty() {
                continue;
            }
            let tag = self.alloc_tag(AppAction::ToggleDetailTab(*k));
            let on = false;
            let b = theme::card(scene, Some(parent), Rect::new(pad + (*k as f32 - 1.0) * (bw + 10.0), y, bw, 46.0), if on { CardTone::Elevated } else { CardTone::Surface }, 14.0, &pal);
            scene.set_interactive(b, tag, true);
            draw_nav_icon(scene, Some(b), Rect::new(14.0, 14.0, 18.0, 18.0), *icon, if on { pal.accent } else { pal.text_muted }, 1.9);
            label_weighted(scene, Some(b), Rect::new(42.0, 0.0, bw - 74.0, 46.0), self.tr(label), 2, 14.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
            draw_nav_icon(scene, Some(b), Rect::new(bw - 30.0, 15.0, 16.0, 16.0), NavIcon::ChevronRight, pal.text_muted, 1.9);
        }
        y + 72.0
    }
}
