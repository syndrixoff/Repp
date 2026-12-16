use std::sync::Arc;
use crate::models::Gender;
use super::super::*;
use crate::theme::CardTone;

/// Small helper to draw a crisp left chevron inside circular back buttons.
fn draw_back_chevron(scene: &mut Scene, parent: Option<ElementId>, bounds: Rect, color: Color) {
    let w = bounds.w;
    let h = bounds.h;
    scene.insert(
        parent,
        bounds,
        Primitive::Path {
            points: vec![
                (w * 0.62, h * 0.22),
                (w * 0.34, h * 0.50),
                (w * 0.62, h * 0.78),
            ],
            closed: false,
            stroke: Some((color, 2.0)),
        },
    );
}

/// Renders a sleek Obsidian Volt horizontal progress bar.
fn obsidian_progress_bar(
    scene: &mut Scene,
    parent: Option<ElementId>,
    bounds: Rect,
    progress: f32,
    fill_color: Color,
    pal: &theme::ReppPalette,
) {
    let r = (bounds.h * 0.5).max(2.0);
    scene.insert(
        parent,
        bounds,
        Primitive::Rect {
            fill: pal.surface_nested,
            radius: r,
            border_color: Some(pal.border),
            border_width: 0.75,
        },
    );
    let clamped = progress.clamp(0.0, 1.0);
    if clamped > 0.005 {
        let fw = (bounds.w * clamped).max(bounds.h);
        scene.insert(
            parent,
            Rect::new(bounds.x, bounds.y, fw.min(bounds.w), bounds.h),
            Primitive::Rect {
                fill: fill_color,
                radius: r,
                border_color: None,
                border_width: 0.0,
            },
        );
    }
}

/// Maps a player level to a single-letter Hunter rank emblem (matching Obsidian Volt hero).
#[allow(dead_code)]
fn rank_letter(level: u32) -> &'static str {
    match level {
        1..=2 => "E",
        3..=5 => "D",
        6..=9 => "C",
        10..=14 => "B",
        15..=20 => "A",
        21..=30 => "S",
        _ => "M",
    }
}

impl ReppApp {
    // ============================================================
    // 1. ACTIVE WORKOUT TOP BAR (Obsidian Volt Frosted Header)
    // ============================================================

    pub(crate) fn build_active_workout_appbar(
        &mut self,
        scene: &mut Scene,
        root: ElementId,
        rect: Rect,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) {
        let pal = theme::palette(self.data.dark_mode);

        // Seamless flush top header — no floating slab or hard divider seam
        let pad_x = 16.0f32;
        let btn_size = 36.0f32;
        let btn_y = rect.y + ((rect.h - btn_size) * 0.5).max(4.0);

        // Circular minimize/back button
        let mtag = self.alloc_tag(AppAction::MinimizeActiveWorkout);
        let back_hovered = input.hovered == Some(mtag);
        let back_pressed = input.captured == Some(mtag);
        let back_fill = if back_pressed {
            theme::with_alpha(pal.accent, 36)
        } else if back_hovered {
            pal.surface_elevated
        } else {
            pal.surface
        };
        let back_id = scene.insert(
            Some(root),
            Rect::new(pad_x, btn_y, btn_size, btn_size),
            Primitive::Rect {
                fill: back_fill,
                radius: btn_size * 0.5,
                border_color: Some(pal.border_strong),
                border_width: 1.0,
            },
        );
        scene.set_interactive(back_id, mtag, true);
        draw_back_chevron(
            scene,
            Some(back_id),
            Rect::new(9.0, 9.0, 18.0, 18.0),
            pal.text_primary,
        );

        let (raw_name, elapsed_sec, is_guided, has_ex) = self
            .active_workout
            .as_ref()
            .map(|aw| {
                (
                    aw.name.as_str(),
                    aw.elapsed_sec.round() as u64,
                    aw.guided_mode && !aw.exercises.is_empty(),
                    !aw.exercises.is_empty(),
                )
            })
            .unwrap_or(("Workout", 0, false, false));

        let raw_name = super::library::short_name(raw_name);
        let wname = if raw_name.chars().count() > 16 {
            let truncated: String = raw_name.chars().take(14).collect();
            format!("{truncated}…")
        } else {
            raw_name.to_string()
        };
        let clock_str = Self::format_mmss(elapsed_sec);

        // Right-side compact pill actions
        let mut right_x = rect.w - pad_x;
        if is_guided {
            let ctag = self.alloc_tag(AppAction::OpenCancelConfirm);
            right_x -= btn_size;
            theme::icon_btn(scene, Some(root), Rect::new(right_x, btn_y, btn_size, btn_size), NavIcon::Close, theme::Tone::Danger, ctag, &pal, input);
            right_x -= 8.0;
        }
        if has_ex {
            // switches between one-set-at-a-time and the full list
            let gtag = self.alloc_tag(AppAction::ToggleGuidedMode);
            right_x -= btn_size;
            let icon = if is_guided { NavIcon::List } else { NavIcon::Person };
            theme::icon_btn(scene, Some(root), Rect::new(right_x, btn_y, btn_size, btn_size), icon, theme::Tone::Plain, gtag, &pal, input);
            right_x -= 6.0;
        }

        right_x -= 4.0;

        // Title + live elapsed clock subtitle in bold volt accent
        let left_x = pad_x + btn_size + 10.0;
        let title_w = (right_x - left_x).max(52.0);
        let top_pad = rect.y + ((rect.h - 40.0) * 0.5).max(4.0);

        label_weighted(
            scene,
            Some(root),
            Rect::new(left_x, top_pad, title_w, 22.0),
            &wname,
            3,
            16.5,
            pal.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );

        scene.insert(
            Some(root),
            Rect::new(left_x, top_pad + 27.0, 6.0, 6.0),
            Primitive::Circle {
                cx: 3.0,
                cy: 3.0,
                radius: 3.0,
                fill: pal.accent,
                stroke: None,
            },
        );
        label_weighted(
            scene,
            Some(root),
            Rect::new(left_x + 11.0, top_pad + 22.0, title_w - 11.0, 16.0),
            &clock_str,
            3,
            12.5,
            pal.accent_text(),
            TextAlign::Left,
            VerticalAlign::Center,
        );
    }

    // ============================================================
    // 2. ACTIVE WORKOUT BOTTOM BAR (Frosted Obsidian Dock)
    // ============================================================

    pub(crate) fn build_active_workout_bottom_bar(
        &mut self,
        scene: &mut Scene,
        root: ElementId,
        w: f32,
        h: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) {
        let pal = theme::palette(self.data.dark_mode);
        let bar_h = 72.0 + self.safe_bottom;
        let bar_y = h - bar_h;

        blur_backdrop(
            scene,
            Some(root),
            Rect::new(0.0, bar_y, w, bar_h),
            18.0,
            pal.canvas,
            if pal.dark { 0.88 } else { 0.92 },
            0.0,
        );
        scene.insert(
            Some(root),
            Rect::new(0.0, bar_y, w, 1.0),
            Primitive::Rect {
                fill: pal.border,
                radius: 0.0,
                border_color: None,
                border_width: 0.0,
            },
        );

        let pad = 16.0;
        let gap = 10.0;
        let inner_w = w - pad * 2.0;
        let cancel_w = 52.0;
        let finish_w = (inner_w - cancel_w - gap).max(120.0);

        let ctag = self.alloc_tag(AppAction::OpenCancelConfirm);
        theme::icon_btn(scene, Some(root), Rect::new(pad, bar_y + 12.0, cancel_w, 46.0), NavIcon::Trash, theme::Tone::Danger, ctag, &pal, input);

        let ftag = self.alloc_tag(AppAction::FinishWorkout);
        theme::primary_cta(
            scene,
            Some(root),
            Rect::new(pad + cancel_w + gap, bar_y + 12.0, finish_w, 46.0),
            self.tr("Finish"),
            Some(NavIcon::Check),
            ftag,
            &pal,
            input,
        );
    }

    // ============================================================
    // 3. ACTIVE WORKOUT BODY (Telemetry + Exercise Cards)
    // ============================================================

    pub(crate) fn build_active_workout_body(
        &mut self,
        scene: &mut Scene,
        parent: ElementId,
        w: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) -> f32 {
        let Some(aw) = self.active_workout.clone() else {
            return 200.0;
        };
        let pal = theme::palette(self.data.dark_mode);
        let pad = 16.0;
        let cw = w - pad * 2.0;
        let mut y = 12.0;

        let mut total_vol = 0.0f32;
        let mut done_sets = 0u32;
        let mut all_sets = 0u32;
        for ex in &aw.exercises {
            for s in &ex.sets {
                all_sets += 1;
                if s.completed {
                    done_sets += 1;
                    total_vol += s.volume();
                }
            }
        }

        // 1. Live 3-up Telemetry Strip using theme::stat_tile
        let tile_gap = 8.0;
        let tile_w = (cw - tile_gap) / 2.0;
        let tile_h = 68.0;
        let vol_disp = self.display_weight(total_vol);
        let vol_str = if vol_disp >= 1000.0 {
            format!("{:.1}k", vol_disp / 1000.0)
        } else {
            format!("{:.0} {}", vol_disp, self.weight_unit())
        };
        let sets_str = format!("{done_sets}/{all_sets}");

        theme::stat_tile(
            scene,
            Some(parent),
            Rect::new(pad, y, tile_w, tile_h),
            self.tr("VOLUME"),
            &vol_str,
            Some(pal.telemetry),
            &pal,
        );
        theme::stat_tile(
            scene,
            Some(parent),
            Rect::new(pad + tile_w + tile_gap, y, tile_w, tile_h),
            self.tr("SETS"),
            &sets_str,
            Some(pal.positive),
            &pal,
        );
        y += tile_h + 12.0;

        // 3. Compact Rest Timer Strip (Obsidian Volt Surface Card)
        let rest_h = 62.0;
        let rest_card = theme::card(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, rest_h),
            CardTone::Surface,
            16.0,
            &pal,
        );
        let rest_str = Self::format_mmss(aw.rest_remaining_sec.ceil() as u64);
        let otag = self.alloc_tag(AppAction::OpenRestOverlay);
        scene.set_interactive(rest_card, otag, true);
        draw_nav_icon(
            scene,
            Some(rest_card),
            Rect::new(14.0, 14.0, 16.0, 16.0),
            NavIcon::Timer,
            if aw.rest_running {
                pal.accent
            } else {
                pal.text_muted
            },
            1.9,
        );
        label_weighted(
            scene,
            Some(rest_card),
            Rect::new(35.0, 8.0, 74.0, 28.0),
            &rest_str,
            3,
            15.0,
            if aw.rest_running {
                pal.accent
            } else {
                pal.text_primary
            },
            TextAlign::Left,
            VerticalAlign::Center,
        );

        // Quick preset pills + Ring + Play/Pause
        let ctrl_h = 28.0;
        let ctrl_y = 9.0;
        let play_w = 34.0;
        let preset_w = 50.0;
        let gap_c = 5.0;
        let mut rx = cw - 12.0 - play_w;

        let ptag = self.alloc_tag(AppAction::ToggleRestTimer);
        theme::icon_btn(scene, Some(rest_card), Rect::new(rx, 6.0, play_w, 34.0), if aw.rest_running { NavIcon::Pause } else { NavIcon::Play }, theme::Tone::Accent, ptag, &pal, input);

        for (lbl, secs) in [("120", 120.0), ("90", 90.0), ("60", 60.0)] {
            rx -= gap_c + preset_w;
            if rx < 108.0 {
                break;
            }
            let rtag = self.alloc_tag(AppAction::SetRestTimer(secs));
            let active_preset = (aw.rest_total_sec - secs).abs() < 1.0 && aw.rest_running;
            theme::pill_chip(
                scene,
                Some(rest_card),
                Rect::new(rx, ctrl_y, preset_w, ctrl_h),
                lbl,
                active_preset,
                rtag,
                &pal,
                input,
            );
        }

        obsidian_progress_bar(
            scene,
            Some(rest_card),
            Rect::new(14.0, rest_h - 13.0, cw - 28.0, 5.0),
            self.rest_progress.current,
            if aw.rest_running {
                pal.accent
            } else {
                pal.telemetry
            },
            &pal,
        );
        y += rest_h + 14.0;

        // 4. Exercise Cards
        if aw.exercises.is_empty() {
            let ec_h = 186.0;
            let ec = theme::card(
                scene,
                Some(parent),
                Rect::new(pad, y + 6.0, cw, ec_h),
                CardTone::Surface,
                18.0,
                &pal,
            );
            let icon_bg = scene.insert(
                Some(ec),
                Rect::new((cw - 48.0) * 0.5, 22.0, 48.0, 48.0),
                Primitive::Rect {
                    fill: theme::with_alpha(pal.accent, 24),
                    radius: 14.0,
                    border_color: Some(theme::with_alpha(pal.accent, 72)),
                    border_width: 1.0,
                },
            );
            draw_nav_icon(
                scene,
                Some(icon_bg),
                Rect::new(13.0, 13.0, 22.0, 22.0),
                NavIcon::Dumbbell,
                pal.accent,
                2.0,
            );
            label_weighted(
                scene,
                Some(ec),
                Rect::new(16.0, 78.0, cw - 32.0, 22.0),
                self.tr("No exercises added yet"),
                3,
                16.0,
                pal.text_primary,
                TextAlign::Center,
                VerticalAlign::Center,
            );
            let add_ex_tag = self.alloc_tag(AppAction::OpenExercisePicker { for_routine: false });
            theme::primary_cta(
                scene,
                Some(ec),
                Rect::new(24.0, 128.0, cw - 48.0, 42.0),
                self.tr("Add Exercise"),
                Some(NavIcon::Plus),
                add_ex_tag,
                &pal,
                input,
            );
            return y + ec_h + 36.0;
        }

        let w_hdr = if self.data.use_lbs { "LBS" } else { "KG" };

        for (ex_idx, ex) in aw.exercises.iter().enumerate() {
            let row_h = 44.0;
            let row_gap = 6.0;
            let header_area = 94.0;
            let footer_area = 52.0;
            let sets_h = ex.sets.len() as f32 * (row_h + row_gap);
            let card_h = header_area + sets_h + footer_area;

            let card = theme::card(
                scene,
                Some(parent),
                Rect::new(pad, y, cw, card_h),
                CardTone::Surface,
                18.0,
                &pal,
            );

            // Exercise header: thumbnail + title + muscle pill + subtle Remove button
            let dtag = self.alloc_tag(AppAction::OpenExerciseDetail(ex.exercise_id));
            let hit = scene.insert(Some(card), Rect::new(0.0, 0.0, cw - 60.0, 62.0), Primitive::Rect { fill: Color::TRANSPARENT, radius: 0.0, border_color: None, border_width: 0.0 });
            scene.set_interactive(hit, dtag, true);
            self.draw_figure(scene, hit, Rect::new(10.0, 8.0, 52.0, 52.0), ex.exercise_id, &pal);

            let rem_ex = self.alloc_tag(AppAction::RemoveWorkoutExercise(ex_idx));
            theme::icon_btn(scene, Some(card), Rect::new(cw - 50.0, 14.0, 38.0, 38.0), NavIcon::Trash, theme::Tone::Danger, rem_ex, &pal, input);

            let name_w = (cw - 148.0).max(80.0);
            label_weighted(
                scene,
                Some(card),
                Rect::new(74.0, 12.0, name_w, 22.0),
                super::library::short_name(&ex.exercise_name),
                3,
                15.5,
                pal.text_primary,
                TextAlign::Left,
                VerticalAlign::Center,
            );

            // Muscle badge pill
            let muscle_w = (ex.primary_muscle.chars().count() as f32 * 6.5 + 16.0).clamp(48.0, name_w);
            let mbadge = scene.insert(
                Some(card),
                Rect::new(74.0, 37.0, muscle_w, 19.0),
                Primitive::Rect {
                    fill: theme::with_alpha(pal.accent, 22),
                    radius: 9.5,
                    border_color: Some(theme::with_alpha(pal.accent, 64)),
                    border_width: 0.75,
                },
            );
            label_weighted(
                scene,
                Some(mbadge),
                Rect::new(6.0, 0.0, muscle_w - 12.0, 19.0),
                &ex.primary_muscle,
                2,
                10.0,
                pal.accent,
                TextAlign::Center,
                VerticalAlign::Center,
            );

            // Responsive column layout inside card
            let row_x = 10.0;
            let rw = cw - 20.0;
            let badge_x = 6.0;
            let badge_w = 34.0;
            let check_w = 34.0;
            let check_x = rw - check_w - 6.0;
            let mid_x = badge_x + badge_w + 8.0;
            let mid_w = (check_x - 8.0 - mid_x).max(160.0);
            let step_gap = 6.0;
            let weight_w = ((mid_w - step_gap) * 0.54).max(88.0);
            let reps_x = mid_x + weight_w + step_gap;
            let reps_w = (mid_w - step_gap - weight_w).max(76.0);

            // Set-row header adapted to TrackingType
            let hdr_y = 68.0;
            let bw_hdr = if self.data.use_lbs { "+LBS" } else { "+KG" };
            match ex.tracking {
                TrackingType::Duration => {
                    for (hx, hw, htxt) in [
                        (row_x + badge_x, badge_w, "SET"),
                        (row_x + mid_x, mid_w, "DURATION"),
                        (row_x + check_x, check_w, ""),
                    ] {
                        label_weighted(
                            scene,
                            Some(card),
                            Rect::new(hx, hdr_y, hw, 18.0),
                            htxt,
                            2,
                            9.5,
                            pal.text_subtle,
                            TextAlign::Center,
                            VerticalAlign::Center,
                        );
                    }
                }
                TrackingType::DistanceDuration => {
                    for (hx, hw, htxt) in [
                        (row_x + badge_x, badge_w, "SET"),
                        (row_x + mid_x, weight_w, "KM"),
                        (row_x + reps_x, reps_w, "MIN"),
                        (row_x + check_x, check_w, ""),
                    ] {
                        label_weighted(
                            scene,
                            Some(card),
                            Rect::new(hx, hdr_y, hw, 18.0),
                            htxt,
                            2,
                            9.5,
                            pal.text_subtle,
                            TextAlign::Center,
                            VerticalAlign::Center,
                        );
                    }
                }
                TrackingType::BodyweightReps => {
                    for (hx, hw, htxt) in [
                        (row_x + badge_x, badge_w, "SET"),
                        (row_x + mid_x, weight_w, bw_hdr),
                        (row_x + reps_x, reps_w, "REPS"),
                        (row_x + check_x, check_w, ""),
                    ] {
                        label_weighted(
                            scene,
                            Some(card),
                            Rect::new(hx, hdr_y, hw, 18.0),
                            htxt,
                            2,
                            9.5,
                            pal.text_subtle,
                            TextAlign::Center,
                            VerticalAlign::Center,
                        );
                    }
                }
                TrackingType::WeightReps => {
                    for (hx, hw, htxt) in [
                        (row_x + badge_x, badge_w, "SET"),
                        (row_x + mid_x, weight_w, w_hdr),
                        (row_x + reps_x, reps_w, "REPS"),
                        (row_x + check_x, check_w, ""),
                    ] {
                        label_weighted(
                            scene,
                            Some(card),
                            Rect::new(hx, hdr_y, hw, 18.0),
                            htxt,
                            2,
                            9.5,
                            pal.text_subtle,
                            TextAlign::Center,
                            VerticalAlign::Center,
                        );
                    }
                }
            }

            // Set rows
            for (s_idx, s) in ex.sets.iter().enumerate() {
                let ry = header_area + s_idx as f32 * (row_h + row_gap);
                let row_rect = Rect::new(row_x, ry, rw, row_h);

                let row_id = if s.completed {
                    scene.insert(
                        Some(card),
                        row_rect,
                        Primitive::Rect {
                            fill: theme::with_alpha(pal.positive, if pal.dark { 36 } else { 26 }),
                            radius: 12.0,
                            border_color: Some(theme::with_alpha(pal.positive, 84)),
                            border_width: 1.0,
                        },
                    )
                } else {
                    theme::card(scene, Some(card), row_rect, CardTone::Nested, 12.0, &pal)
                };

                // Tappable set-type badge (W, N/number, D, F)
                let st_tag = self.alloc_tag(AppAction::OpenSetTypeSheet(ex_idx, s_idx));
                let st_lbl = match s.set_type {
                    SetType::Normal => format!("{}", s_idx + 1),
                    _ => s.set_type.short_label().to_string(),
                };
                let (st_bg, st_bdr, st_fg) = match s.set_type {
                    SetType::Warmup => (
                        theme::with_alpha(pal.warning, 34),
                        theme::with_alpha(pal.warning, 96),
                        pal.warning,
                    ),
                    SetType::Drop => (
                        theme::with_alpha(pal.telemetry, 34),
                        theme::with_alpha(pal.telemetry, 96),
                        pal.telemetry,
                    ),
                    SetType::Failure => (pal.danger_fill, pal.danger_border, pal.danger_text),
                    SetType::Normal => (pal.surface_elevated, pal.border_strong, pal.text_primary),
                };
                let sbadge = scene.insert(
                    Some(row_id),
                    Rect::new(badge_x, 5.0, badge_w, 34.0),
                    Primitive::Rect {
                        fill: st_bg,
                        radius: 10.0,
                        border_color: Some(st_bdr),
                        border_width: 1.0,
                    },
                );
                scene.set_interactive(sbadge, st_tag, true);
                label_weighted(
                    scene,
                    Some(sbadge),
                    Rect::new(0.0, 0.0, badge_w, 34.0),
                    &st_lbl,
                    3,
                    12.5,
                    st_fg,
                    TextAlign::Center,
                    VerticalAlign::Center,
                );

                // TrackingType-aware row steppers
                match ex.tracking {
                    TrackingType::Duration => {
                        let dr = self.alloc_tag(AppAction::DecReps(ex_idx, s_idx));
                        let ir = self.alloc_tag(AppAction::IncReps(ex_idx, s_idx));
                        theme::compact_stepper(
                            scene,
                            Some(row_id),
                            Rect::new(mid_x, 4.0, mid_w, 36.0),
                            &format_duration_precise(s.duration_sec.max(15)),
                            None,
                            dr,
                            ir,
                            &pal,
                            input,
                        );
                    }
                    TrackingType::DistanceDuration => {
                        let dw = self.alloc_tag(AppAction::DecWeight(ex_idx, s_idx));
                        let iw = self.alloc_tag(AppAction::IncWeight(ex_idx, s_idx));
                        theme::compact_stepper(
                            scene,
                            Some(row_id),
                            Rect::new(mid_x, 4.0, weight_w, 36.0),
                            &format!("{:.1}", s.distance_km),
                            None,
                            dw,
                            iw,
                            &pal,
                            input,
                        );
                        let dr = self.alloc_tag(AppAction::DecReps(ex_idx, s_idx));
                        let ir = self.alloc_tag(AppAction::IncReps(ex_idx, s_idx));
                        theme::compact_stepper(
                            scene,
                            Some(row_id),
                            Rect::new(reps_x, 4.0, reps_w, 36.0),
                            &format!("{}m", (s.duration_sec / 60).max(1)),
                            None,
                            dr,
                            ir,
                            &pal,
                            input,
                        );
                    }
                    TrackingType::BodyweightReps => {
                        let dw = self.alloc_tag(AppAction::DecWeight(ex_idx, s_idx));
                        let iw = self.alloc_tag(AppAction::IncWeight(ex_idx, s_idx));
                        let wt_lbl = if s.weight_kg <= 0.01 {
                            "BW".to_string()
                        } else {
                            format!("+{:.1}", self.display_weight(s.weight_kg))
                        };
                        theme::compact_stepper(
                            scene,
                            Some(row_id),
                            Rect::new(mid_x, 4.0, weight_w, 36.0),
                            &wt_lbl,
                            None,
                            dw,
                            iw,
                            &pal,
                            input,
                        );
                        let dr = self.alloc_tag(AppAction::DecReps(ex_idx, s_idx));
                        let ir = self.alloc_tag(AppAction::IncReps(ex_idx, s_idx));
                        theme::compact_stepper(
                            scene,
                            Some(row_id),
                            Rect::new(reps_x, 4.0, reps_w, 36.0),
                            &format!("{}", s.reps),
                            None,
                            dr,
                            ir,
                            &pal,
                            input,
                        );
                    }
                    TrackingType::WeightReps => {
                        let dw = self.alloc_tag(AppAction::DecWeight(ex_idx, s_idx));
                        let iw = self.alloc_tag(AppAction::IncWeight(ex_idx, s_idx));
                        theme::compact_stepper(
                            scene,
                            Some(row_id),
                            Rect::new(mid_x, 4.0, weight_w, 36.0),
                            &format!("{:.1}", self.display_weight(s.weight_kg)),
                            None,
                            dw,
                            iw,
                            &pal,
                            input,
                        );
                        let dr = self.alloc_tag(AppAction::DecReps(ex_idx, s_idx));
                        let ir = self.alloc_tag(AppAction::IncReps(ex_idx, s_idx));
                        theme::compact_stepper(
                            scene,
                            Some(row_id),
                            Rect::new(reps_x, 4.0, reps_w, 36.0),
                            &format!("{}", s.reps),
                            None,
                            dr,
                            ir,
                            &pal,
                            input,
                        );
                    }
                }

                // Circular completion toggle (emerald when checked, hairline ring when unchecked)
                let ctag = self.alloc_tag(AppAction::ToggleSetDone(ex_idx, s_idx));
                let c_hov = input.hovered == Some(ctag);
                let cbox = scene.insert(
                    Some(row_id),
                    Rect::new(check_x, 5.0, check_w, 34.0),
                    Primitive::Rect {
                        fill: if s.completed {
                            pal.positive
                        } else if c_hov {
                            theme::with_alpha(pal.positive, 24)
                        } else {
                            pal.surface
                        },
                        radius: 17.0,
                        border_color: Some(if s.completed {
                            pal.positive
                        } else {
                            pal.border_strong
                        }),
                        border_width: if s.completed { 1.0 } else { 1.5 },
                    },
                );
                scene.set_interactive(cbox, ctag, true);
                draw_nav_icon(
                    scene,
                    Some(cbox),
                    Rect::new(8.0, 8.0, 18.0, 18.0),
                    NavIcon::Check,
                    if s.completed {
                        Color::WHITE
                    } else {
                        pal.text_subtle
                    },
                    2.2,
                );
            }

            // Card footer: "+ Add Set" (secondary_btn) & "- Set" (destructive_btn)
            let btn_y = card_h - 44.0;
            let footer_w = cw - 24.0;
            let rem_w = 48.0;
            let add_w = footer_w - rem_w - 8.0;

            let add_s = self.alloc_tag(AppAction::AddSet(ex_idx));
            theme::secondary_btn(
                scene,
                Some(card),
                Rect::new(12.0, btn_y, add_w, 34.0),
                self.tr("Add Set"),
                Some(NavIcon::Plus),
                add_s,
                &pal,
                input,
            );

            let rem_s = self.alloc_tag(AppAction::RemoveSet(
                ex_idx,
                ex.sets.len().saturating_sub(1),
            ));
            theme::icon_btn(scene, Some(card), Rect::new(12.0 + add_w + 8.0, btn_y, rem_w, 34.0), NavIcon::Minus, theme::Tone::Plain, rem_s, &pal, input);

            y += card_h + 14.0;
        }

        // Bottom "+ Add Exercise" CTA
        let add_ex_tag = self.alloc_tag(AppAction::OpenExercisePicker { for_routine: false });
        theme::secondary_btn(
            scene,
            Some(parent),
            Rect::new(pad, y + 2.0, cw, 46.0),
            self.tr("Add Exercise"),
            Some(NavIcon::Plus),
            add_ex_tag,
            &pal,
            input,
        );

        y + 72.0
    }

    // ============================================================
    // 4. GUIDED WORKOUT BODY & BOTTOM BAR (Spotlight Hero Flow)
    // ============================================================

    pub(crate) fn build_guided_workout_body(
        &mut self,
        scene: &mut Scene,
        parent: ElementId,
        w: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) -> f32 {
        let Some(aw) = self.active_workout.clone() else {
            return 200.0;
        };
        let pal = theme::palette(self.data.dark_mode);
        let pad = 16.0;
        let cw = w - pad * 2.0;
        let mut y = 4.0;

        let ex_idx = aw.guided_ex_idx.min(aw.exercises.len().saturating_sub(1));
        let ex = &aw.exercises[ex_idx];
        let set_idx = aw.guided_set_idx.min(ex.sets.len().saturating_sub(1));
        let cur_set = &ex.sets[set_idx];
        let cam_on = self.live_pose_enabled;

        let (st_col, st_name) = match cur_set.set_type {
            SetType::Warmup => (pal.warning, "Warmup"),
            SetType::Drop => (pal.telemetry, "Drop"),
            SetType::Failure => (pal.danger_text, "Failure"),
            SetType::Normal => (pal.accent_text(), "Normal"),
        };

        // 2. Segmented Set Progress Bar
        let seg_count = ex.sets.len().max(1).min(8);
        let seg_gap = 6.0;
        let seg_w = (cw - seg_gap * (seg_count as f32 - 1.0)) / seg_count as f32;
        for si in 0..seg_count {
            let sx = pad + si as f32 * (seg_w + seg_gap);
            let s_done = ex.sets.get(si).map(|s| s.completed).unwrap_or(false);
            let s_fill = if s_done {
                pal.positive
            } else if si == set_idx {
                pal.accent
            } else {
                pal.surface_nested
            };
            scene.insert(
                Some(parent),
                Rect::new(sx, y, seg_w, 5.0),
                Primitive::Rect {
                    fill: s_fill,
                    radius: 2.5,
                    border_color: None,
                    border_width: 0.0,
                },
            );
        }
        y += 11.0;

        let native_visible = !aw.rest_overlay_visible
            && aw.set_type_sheet.is_none()
            && !aw.cancel_confirm_open
            && !self.show_tips_popup
            && !self.show_onboarding;

        let cam_tag = self.alloc_tag(AppAction::ToggleLivePose);
        let tips_tag = self.alloc_tag(AppAction::OpenTipsPopup);
        let name = super::library::short_name(&ex.exercise_name).to_string();
        let place = format!("{}/{}", set_idx + 1, ex.sets.len());
        if cam_on {
            let c = theme::card(scene, Some(parent), Rect::new(pad, y, cw, 126.0), CardTone::Surface, 18.0, &pal);
            self.build_viewer(scene, c, Rect::new(8.0, 8.0, 124.0, 110.0), ex.exercise_id, false, input);
            label_weighted(scene, Some(c), Rect::new(144.0, 12.0, cw - 156.0, 24.0), &name, 3, 16.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
            label_weighted(scene, Some(c), Rect::new(144.0, 38.0, cw - 156.0, 20.0), &place, 2, 13.5, pal.text_muted, TextAlign::Left, VerticalAlign::Center);
            theme::icon_btn(scene, Some(c), Rect::new(144.0, 74.0, 44.0, 44.0), NavIcon::Camera, theme::Tone::Accent, cam_tag, &pal, input);
            theme::icon_btn(scene, Some(c), Rect::new(196.0, 74.0, 44.0, 44.0), NavIcon::Bulb, theme::Tone::Plain, tips_tag, &pal, input);
            y += 134.0;
        } else {
            let vh = 300.0;
            self.build_viewer(scene, parent, Rect::new(pad, y, cw, vh), ex.exercise_id, true, input);
            theme::icon_btn(scene, Some(parent), Rect::new(pad + 10.0, y + 10.0, 36.0, 36.0), NavIcon::Bulb, theme::Tone::Glass, tips_tag, &pal, input);
            theme::icon_btn(scene, Some(parent), Rect::new(pad + 10.0, y + 54.0, 36.0, 36.0), NavIcon::Camera, theme::Tone::Glass, cam_tag, &pal, input);
            y += vh + 10.0;
            label_weighted(scene, Some(parent), Rect::new(pad + 2.0, y, cw - 60.0, 26.0), &name, 3, 18.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
            label_weighted(scene, Some(parent), Rect::new(pad + cw - 58.0, y, 56.0, 26.0), &place, 2, 15.0, pal.text_muted, TextAlign::Right, VerticalAlign::Center);
            y += 34.0;
        }

        // back, set type, rest, forward
        let (bh, gap) = (42.0, 8.0);
        let (prev, kind, rest, next) = (
            self.alloc_tag(AppAction::GuidedPrevStep),
            self.alloc_tag(AppAction::OpenSetTypeSheet(ex_idx, set_idx)),
            self.alloc_tag(AppAction::OpenRestOverlay),
            self.alloc_tag(AppAction::GuidedNextStep),
        );
        let mid = (cw - 48.0 * 2.0 - gap * 3.0) * 0.5;
        theme::icon_btn(scene, Some(parent), Rect::new(pad, y, 48.0, bh), NavIcon::ChevronLeft, theme::Tone::Plain, prev, &pal, input);
        let k = scene.insert(
            Some(parent),
            Rect::new(pad + 48.0 + gap, y, mid, bh),
            Primitive::Rect { fill: theme::with_alpha(st_col, 26), radius: 13.0, border_color: Some(theme::with_alpha(st_col, 100)), border_width: 1.0 },
        );
        scene.set_interactive(k, kind, true);
        label_weighted(scene, Some(k), Rect::new(12.0, 0.0, mid - 36.0, bh), self.tr(st_name), 2, 13.5, st_col, TextAlign::Left, VerticalAlign::Center);
        draw_nav_icon(scene, Some(k), Rect::new(mid - 26.0, 13.0, 16.0, 16.0), NavIcon::ChevronDown, st_col, 1.9);
        theme::secondary_btn(scene, Some(parent), Rect::new(pad + 48.0 + gap * 2.0 + mid, y, mid, bh), &format!("{}s", self.data.default_rest_sec), Some(NavIcon::Timer), rest, &pal, input);
        theme::icon_btn(scene, Some(parent), Rect::new(pad + cw - 48.0, y, 48.0, bh), NavIcon::ChevronRight, theme::Tone::Plain, next, &pal, input);
        y += bh + 12.0;

        // 4. CENTERED BREATHING SET TIMER (like Rest Timer; grows bigger & pulses larger when Cam OFF)
        let breath = 0.5 + 0.5 * (self.pulse_phase * 1.45).sin();
        let set_clock = Self::format_mmss(aw.set_elapsed_sec.round() as u64);
        let ring_progress = ((aw.set_elapsed_sec % 60.0) / 60.0).clamp(0.05, 1.0);

        let (ring_base, ring_amp, font_base, font_amp, ring_stroke, ring_box_h) = if cam_on {
            (108.0, 8.0, 26.0, 4.0, 7.0, 118.0)
        } else {
            (112.0, 8.0, 28.0, 3.0, 7.0, 124.0)
        };
        let ring_size = ring_base + breath * ring_amp;
        let ring_font = font_base + breath * font_amp;
        let ring_x = (w - ring_size) * 0.5;
        let ring_y = y + (ring_box_h - ring_size) * 0.5;

        // Soft outer breathing halo ring
        scene.insert(
            Some(parent),
            Rect::new(ring_x - 6.0, ring_y - 6.0, ring_size + 12.0, ring_size + 12.0),
            Primitive::Circle {
                cx: (ring_size + 12.0) * 0.5,
                cy: (ring_size + 12.0) * 0.5,
                radius: (ring_size + 12.0) * 0.5,
                fill: theme::with_alpha(pal.accent, (10.0 + breath * 14.0) as u8),
                stroke: Some((theme::with_alpha(pal.accent, (35.0 + breath * 45.0) as u8), 1.0)),
            },
        );
        countdown_ring(
            scene,
            Some(parent),
            Rect::new(ring_x, ring_y, ring_size, ring_size),
            ring_progress,
            ring_stroke,
            theme::with_alpha(pal.border_strong, 110),
            pal.accent,
            &set_clock,
            ring_font,
            pal.text_primary,
        );
        y += ring_box_h + if cam_on { 8.0 } else { 14.0 };

        // 5. WEIGHT / REPS STEPPERS (Compact when Cam ON, Expanded when Cam OFF)
        let step_h = if cam_on { 52.0 } else { 62.0 };
        let step_w = (cw - 10.0) * 0.5;
        let unit_upper = if self.data.use_lbs { "LBS" } else { "KG" };
        match ex.tracking {
            TrackingType::Duration => {
                let dr = self.alloc_tag(AppAction::DecReps(ex_idx, set_idx));
                let ir = self.alloc_tag(AppAction::IncReps(ex_idx, set_idx));
                theme::compact_stepper(
                    scene,
                    Some(parent),
                    Rect::new(pad, y, cw, step_h),
                    &format_duration_precise(cur_set.duration_sec.max(15)),
                    Some("DURATION"),
                    dr,
                    ir,
                    &pal,
                    input,
                );
            }
            TrackingType::DistanceDuration => {
                let dw = self.alloc_tag(AppAction::DecWeight(ex_idx, set_idx));
                let iw = self.alloc_tag(AppAction::IncWeight(ex_idx, set_idx));
                theme::compact_stepper(
                    scene,
                    Some(parent),
                    Rect::new(pad, y, step_w, step_h),
                    &format!("{:.1}", cur_set.distance_km),
                    Some("KM"),
                    dw,
                    iw,
                    &pal,
                    input,
                );
                let dr = self.alloc_tag(AppAction::DecReps(ex_idx, set_idx));
                let ir = self.alloc_tag(AppAction::IncReps(ex_idx, set_idx));
                theme::compact_stepper(
                    scene,
                    Some(parent),
                    Rect::new(pad + step_w + 10.0, y, step_w, step_h),
                    &format!("{}", (cur_set.duration_sec / 60).max(1)),
                    Some("MIN"),
                    dr,
                    ir,
                    &pal,
                    input,
                );
            }
            TrackingType::BodyweightReps => {
                let dw = self.alloc_tag(AppAction::DecWeight(ex_idx, set_idx));
                let iw = self.alloc_tag(AppAction::IncWeight(ex_idx, set_idx));
                let bw_unit = if self.data.use_lbs { "+LBS" } else { "+KG" };
                let bw_val = if cur_set.weight_kg <= 0.01 {
                    "BW".to_string()
                } else {
                    format!("+{:.1}", self.display_weight(cur_set.weight_kg))
                };
                theme::compact_stepper(
                    scene,
                    Some(parent),
                    Rect::new(pad, y, step_w, step_h),
                    &bw_val,
                    Some(bw_unit),
                    dw,
                    iw,
                    &pal,
                    input,
                );
                let dr = self.alloc_tag(AppAction::DecReps(ex_idx, set_idx));
                let ir = self.alloc_tag(AppAction::IncReps(ex_idx, set_idx));
                theme::compact_stepper(
                    scene,
                    Some(parent),
                    Rect::new(pad + step_w + 10.0, y, step_w, step_h),
                    &format!("{}", cur_set.reps),
                    Some("REPS"),
                    dr,
                    ir,
                    &pal,
                    input,
                );
            }
            TrackingType::WeightReps => {
                let dw = self.alloc_tag(AppAction::DecWeight(ex_idx, set_idx));
                let iw = self.alloc_tag(AppAction::IncWeight(ex_idx, set_idx));
                theme::compact_stepper(
                    scene,
                    Some(parent),
                    Rect::new(pad, y, step_w, step_h),
                    &format!("{:.1}", self.display_weight(cur_set.weight_kg)),
                    Some(unit_upper),
                    dw,
                    iw,
                    &pal,
                    input,
                );
                let dr = self.alloc_tag(AppAction::DecReps(ex_idx, set_idx));
                let ir = self.alloc_tag(AppAction::IncReps(ex_idx, set_idx));
                theme::compact_stepper(
                    scene,
                    Some(parent),
                    Rect::new(pad + step_w + 10.0, y, step_w, step_h),
                    &format!("{}", cur_set.reps),
                    Some("REPS"),
                    dr,
                    ir,
                    &pal,
                    input,
                );
            }
        }
        y += step_h + 12.0;

        // 6. BOTTOM SECTION: Full-Width Squircle Live Camera Feed (when Cam ON) OR Expanded Add Set + Up Next (when Cam OFF)
        if cam_on {
            let cam_pad = 10.0;
            let cam_w = w - cam_pad * 2.0;
            let cam_h = 264.0;
            let cam_rect = Rect::new(cam_pad, y, cam_w, cam_h);
            let pose_card = scene.insert(
                Some(parent),
                cam_rect,
                Primitive::Rect {
                    fill: Color::rgb(12, 15, 22),
                    radius: 26.0,
                    border_color: Some(pal.border_strong),
                    border_width: 1.2,
                },
            );

            // Preview / fallback translucent top pill with red live dot
            let top_pill = scene.insert(
                Some(pose_card),
                Rect::new(12.0, 12.0, 108.0, 26.0),
                Primitive::Rect {
                    fill: Color::rgba(10, 13, 20, 120),
                    radius: 13.0,
                    border_color: Some(Color::rgba(255, 255, 255, 40)),
                    border_width: 0.8,
                },
            );
            scene.insert(
                Some(top_pill),
                Rect::new(10.0, 9.0, 8.0, 8.0),
                Primitive::Circle { cx: 4.0, cy: 4.0, radius: 4.0, fill: Color::rgb(239, 68, 68), stroke: None },
            );
            label_weighted(
                scene,
                Some(top_pill),
                Rect::new(24.0, 0.0, 78.0, 26.0),
                "LIVE CAM",
                3,
                11.5,
                Color::rgb(248, 250, 252),
                TextAlign::Left,
                VerticalAlign::Center,
            );

            if native_visible {
                scene.register_media_slot(
                    Some(parent),
                    cam_rect,
                    "live_pose://heavy".to_string(),
                    true,
                    1.0,
                    true,
                    26.0,
                );
            }
            y += cam_h + 12.0;
        } else {
            let add_tag = self.alloc_tag(AppAction::AddSet(ex_idx));
            theme::secondary_btn(scene, Some(parent), Rect::new(pad, y, cw, 42.0), self.tr("Add Set"), Some(NavIcon::Plus), add_tag, &pal, input);
            y += 54.0;
            if set_idx + 1 >= ex.sets.len() {
                if let Some(nx) = aw.exercises.get(ex_idx + 1) {
                    let nc = theme::card(scene, Some(parent), Rect::new(pad, y, cw, 64.0), CardTone::Surface, 14.0, &pal);
                    self.draw_figure(scene, nc, Rect::new(6.0, 6.0, 52.0, 52.0), nx.exercise_id, &pal);
                    draw_nav_icon(scene, Some(nc), Rect::new(70.0, 24.0, 16.0, 16.0), NavIcon::Skip, pal.telemetry, 1.9);
                    label_weighted(scene, Some(nc), Rect::new(94.0, 0.0, cw - 106.0, 64.0), super::library::short_name(&nx.exercise_name), 2, 14.5, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
                    y += 74.0;
                }
            }
        }

        y + 12.0
    }

    pub(crate) fn build_guided_workout_bottom_bar(
        &mut self,
        scene: &mut Scene,
        root: ElementId,
        w: f32,
        h: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) {
        let Some(ref aw) = self.active_workout else {
            return;
        };
        let pal = theme::palette(self.data.dark_mode);
        let is_last = aw.guided_ex_idx + 1 >= aw.exercises.len()
            && aw
                .exercises
                .get(aw.guided_ex_idx)
                .map(|e| aw.guided_set_idx + 1 >= e.sets.len())
                .unwrap_or(true);

        let bar_h = 74.0 + self.safe_bottom;
        let bar_y = h - bar_h;
        blur_backdrop(
            scene,
            Some(root),
            Rect::new(0.0, bar_y, w, bar_h),
            18.0,
            pal.canvas,
            if pal.dark { 0.88 } else { 0.92 },
            0.0,
        );
        scene.insert(
            Some(root),
            Rect::new(0.0, bar_y, w, 1.0),
            Primitive::Rect {
                fill: pal.border,
                radius: 0.0,
                border_color: None,
                border_width: 0.0,
            },
        );

        let ctag = self.alloc_tag(AppAction::CompleteGuidedSet);
        theme::primary_cta(
            scene,
            Some(root),
            Rect::new(16.0, bar_y + 12.0, w - 32.0, 50.0),
            if is_last {
                self.tr("Finish")
            } else {
                self.tr("Done")
            },
            Some(NavIcon::Check),
            ctag,
            &pal,
            input,
        );
    }

    // ============================================================
    // 5. ANIMATED BLUR REST TIMER OVERLAY (Obsidian Volt Modal)
    // ============================================================

    pub(crate) fn build_rest_timer_overlay(
        &mut self,
        scene: &mut Scene,
        root: ElementId,
        w: f32,
        h: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) {
        let Some(aw) = self.active_workout.clone() else {
            return;
        };
        let pal = theme::palette(self.data.dark_mode);
        let fade = self.rest_fade.current.clamp(0.0, 1.0);
        let blur_px = 24.0 * fade;

        // Fullscreen atmospheric glass blur — NO heavy modal card box
        let shield = blur_backdrop(
            scene,
            Some(root),
            Rect::new(0.0, 0.0, w, h),
            blur_px,
            Color::rgb(5, 7, 11),
            0.78 * fade,
            0.0,
        );
        // nothing behind may react while this is open
        scene.set_interactive(shield, WidgetTag(999_995), false);

        let top_y = self.safe_top + 22.0;

        // Borderless top status label
        let status_color = if aw.rest_waiting_start {
            pal.positive
        } else if aw.rest_running {
            pal.accent
        } else {
            pal.telemetry
        };
        let status_lbl = if aw.rest_waiting_start {
            self.tr("REST COMPLETE")
        } else if aw.rest_running {
            self.tr("Rest")
        } else {
            self.tr("REST PAUSED")
        };
        label_weighted(
            scene,
            Some(root),
            Rect::new(0.0, top_y, w, 28.0),
            status_lbl,
            3,
            12.0,
            status_color,
            TextAlign::Center,
            VerticalAlign::Center,
        );



        // Floating Pulsing Countdown Ring centered over the blurred workout
        let pulse = 0.5 + 0.5 * self.pulse_phase.sin();
        let ring_size = 218.0 + pulse * 8.0;
        let ring_x = (w - ring_size) * 0.5;
        let ring_y = (h * 0.34 - ring_size * 0.5).max(top_y + 56.0);
        let progress = if aw.rest_total_sec > 0.0 {
            (aw.rest_remaining_sec / aw.rest_total_sec).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let ring_txt = if aw.rest_waiting_start || aw.rest_remaining_sec <= 0.05 {
            "Start".to_string()
        } else {
            Self::format_mmss(aw.rest_remaining_sec.ceil() as u64)
        };
        let ring_col = if aw.rest_waiting_start {
            pal.positive
        } else if aw.rest_running {
            pal.accent
        } else {
            pal.telemetry
        };
        let ring_id = countdown_ring(
            scene,
            Some(root),
            Rect::new(ring_x, ring_y, ring_size, ring_size),
            if aw.rest_waiting_start { 1.0 } else { progress },
            11.0,
            Color::rgba(255, 255, 255, 26),
            ring_col,
            &ring_txt,
            if aw.rest_waiting_start { 38.0 } else { 48.0 },
            Color::rgb(248, 250, 252),
        );
        if aw.rest_waiting_start {
            let start_tag = self.alloc_tag(AppAction::SkipRestTimer);
            scene.set_interactive(ring_id, start_tag, true);
        }

        // Completely borderless -15s / Pause / +15s floating controls
        let ctrl_y = ring_y + ring_size + 36.0;
        let pad_x = 32.0;
        let inner_w = w - pad_x * 2.0;
        let btn_w = (inner_w - 16.0) / 3.0;
        let m15 = self.alloc_tag(AppAction::AdjustRestTimer(-15.0));
        let tog = self.alloc_tag(AppAction::ToggleRestTimer);
        let p15 = self.alloc_tag(AppAction::AdjustRestTimer(15.0));

        let mid = if aw.rest_running { NavIcon::Pause } else { NavIcon::Play };
        for (idx, (lbl, tag)) in [("−15", m15), ("", tog), ("+15", p15)].into_iter().enumerate() {
            let s = if idx == 1 { 64.0 } else { 54.0 };
            let bx = pad_x + (btn_w + 8.0) * idx as f32 + (btn_w - s) * 0.5;
            let on = input.hovered == Some(tag) || input.captured == Some(tag);
            let bid = scene.insert(
                Some(root),
                Rect::new(bx, ctrl_y + (46.0 - s) * 0.5, s, s),
                Primitive::Circle { cx: s * 0.5, cy: s * 0.5, radius: s * 0.5, fill: Color::rgba(255, 255, 255, if on { 52 } else { 26 }), stroke: None },
            );
            scene.set_interactive(bid, tag, true);
            if idx == 1 {
                draw_nav_icon(scene, Some(bid), Rect::new(20.0, 20.0, 24.0, 24.0), mid, Color::WHITE, 2.6);
            } else {
                label_weighted(scene, Some(bid), Rect::new(0.0, 0.0, s, s), lbl, 3, 16.0, Color::WHITE, TextAlign::Center, VerticalAlign::Center);
            }
        }

        // Borderless Next Up telemetry floating cleanly below
        let next_y = ctrl_y + 72.0;
        let next_ex = aw
            .exercises
            .get(aw.guided_ex_idx)
            .or_else(|| aw.exercises.first());
        if let Some(ex) = next_ex {
            self.draw_figure(scene, root, Rect::new((w - 84.0) * 0.5, next_y, 84.0, 84.0), ex.exercise_id, &pal);
            let set_num = (aw.guided_set_idx + 1).min(ex.sets.len().max(1));
            let s = ex.sets.get(aw.guided_set_idx).or_else(|| ex.sets.first());
            let detail = if let Some(s) = s {
                match ex.tracking {
                    TrackingType::DistanceDuration => format!(
                        "Set {}  ·  {:.1} km · {} min",
                        set_num,
                        s.distance_km,
                        (s.duration_sec / 60).max(1)
                    ),
                    TrackingType::Duration => format!(
                        "Set {}  ·  {}",
                        set_num,
                        format_duration_precise(s.duration_sec.max(15))
                    ),
                    TrackingType::BodyweightReps => {
                        if s.weight_kg > 0.01 {
                            format!(
                                "Set {}  ·  +{:.1} {} × {} reps",
                                set_num,
                                self.display_weight(s.weight_kg),
                                self.weight_unit(),
                                s.reps
                            )
                        } else {
                            format!("Set {}  ·  {} reps (BW)", set_num, s.reps)
                        }
                    }
                    TrackingType::WeightReps => format!(
                        "Set {}  ·  {:.1} {} × {} reps",
                        set_num,
                        self.display_weight(s.weight_kg),
                        self.weight_unit(),
                        s.reps
                    ),
                }
            } else {
                ex.primary_muscle.clone()
            };
            label_weighted(
                scene,
                Some(root),
                Rect::new(24.0, next_y + 92.0, w - 48.0, 24.0),
                super::library::short_name(&ex.exercise_name),
                3,
                16.5,
                Color::rgb(248, 250, 252),
                TextAlign::Center,
                VerticalAlign::Center,
            );
            label_weighted(
                scene,
                Some(root),
                Rect::new(24.0, next_y + 118.0, w - 48.0, 20.0),
                &detail,
                1,
                13.0,
                Color::rgba(203, 213, 225, 200),
                TextAlign::Center,
                VerticalAlign::Center,
            );
        }

        // Sole prominent bordered action: Red "Skip Rest" (or Emerald "Start Next Set" when done)
        let skip_tag = self.alloc_tag(AppAction::SkipRestTimer);
        let btn_total_w = (w - 64.0).min(260.0);
        let skip_x = (w - btn_total_w) * 0.5;
        let skip_y = (h - self.safe_bottom - 92.0).max(next_y + 150.0);
        let s_hov = input.hovered == Some(skip_tag);
        let s_prs = input.captured == Some(skip_tag);

        let (s_fill, s_bdr, s_txt_col, s_lbl) = if aw.rest_waiting_start {
            (
                if s_prs {
                    Color::rgba(5, 150, 105, 245)
                } else if s_hov {
                    Color::rgba(16, 185, 129, 235)
                } else {
                    Color::rgba(16, 185, 129, 215)
                },
                Color::rgb(52, 211, 153),
                Color::rgb(9, 11, 15),
                self.tr("Start Next Set"),
            )
        } else {
            (
                if s_prs {
                    Color::rgba(255, 255, 255, 70)
                } else if s_hov {
                    Color::rgba(255, 255, 255, 50)
                } else {
                    Color::rgba(255, 255, 255, 30)
                },
                Color::rgba(255, 255, 255, 90),
                Color::rgb(255, 255, 255),
                self.tr("Skip"),
            )
        };

        let sbtn = scene.insert(
            Some(root),
            Rect::new(skip_x, skip_y, btn_total_w, 50.0),
            Primitive::Rect {
                fill: s_fill,
                radius: 25.0,
                border_color: Some(s_bdr),
                border_width: 1.5,
            },
        );
        scene.set_interactive(sbtn, skip_tag, true);
        label_weighted(
            scene,
            Some(sbtn),
            Rect::new(12.0, 0.0, btn_total_w - 24.0, 50.0),
            s_lbl,
            3,
            15.5,
            s_txt_col,
            TextAlign::Center,
            VerticalAlign::Center,
        );
    }

    // ============================================================
    // 6. BLURRED SET TYPE BOTTOM SHEET & CANCEL CONFIRM OVERLAY
    // ============================================================

    pub(crate) fn build_set_type_bottom_sheet(
        &mut self,
        scene: &mut Scene,
        root: ElementId,
        w: f32,
        h: f32,
        ex_idx: usize,
        set_idx: usize,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) {
        let pal = theme::palette(self.data.dark_mode);
        let backdrop = blur_backdrop(
            scene,
            Some(root),
            Rect::new(0.0, 0.0, w, h),
            12.0,
            Color::rgb(5, 7, 11),
            0.62,
            0.0,
        );
        let close_tag = self.alloc_tag(AppAction::CloseSetTypeSheet);
        scene.set_interactive(backdrop, close_tag, true);

        let current_type = self
            .active_workout
            .as_ref()
            .and_then(|aw| aw.exercises.get(ex_idx))
            .and_then(|ex| ex.sets.get(set_idx))
            .map(|s| s.set_type);

        let sheet_h = 308.0 + self.safe_bottom;
        let sheet_y = h - sheet_h;
        let sw = w - 20.0;
        let sheet = theme::card(
            scene,
            Some(root),
            Rect::new(10.0, sheet_y, sw, sheet_h - 8.0),
            CardTone::Elevated,
            22.0,
            &pal,
        );

        // Top drag handle pill
        scene.insert(
            Some(sheet),
            Rect::new((sw - 40.0) * 0.5, 10.0, 40.0, 4.0),
            Primitive::Rect {
                fill: pal.border_strong,
                radius: 2.0,
                border_color: None,
                border_width: 0.0,
            },
        );


        let items = [
            (
                "W",
                self.tr("Warmup"),
                pal.warning,
                SetType::Warmup,
            ),
            (
                "N",
                self.tr("Normal"),
                pal.accent,
                SetType::Normal,
            ),
            (
                "D",
                self.tr("Drop"),
                pal.telemetry,
                SetType::Drop,
            ),
            (
                "F",
                self.tr("Failure"),
                pal.danger_text,
                SetType::Failure,
            ),
        ];

        let mut sy = 26.0;
        for (badge, title, col, st) in items {
            let tag = self.alloc_tag(AppAction::SelectSetType(ex_idx, set_idx, st));
            let selected = current_type == Some(st);
            let hovered = input.hovered == Some(tag);
            let tone = if selected {
                CardTone::AccentTint(col)
            } else if hovered {
                CardTone::Surface
            } else {
                CardTone::Nested
            };
            let row = theme::card(
                scene,
                Some(sheet),
                Rect::new(14.0, sy, sw - 28.0, 50.0),
                tone,
                14.0,
                &pal,
            );
            scene.set_interactive(row, tag, true);

            // Color-coded badge
            let b_box = scene.insert(
                Some(row),
                Rect::new(12.0, 8.0, 34.0, 34.0),
                Primitive::Rect {
                    fill: theme::with_alpha(col, 34),
                    radius: 10.0,
                    border_color: Some(theme::with_alpha(col, 92)),
                    border_width: 1.0,
                },
            );
            label_weighted(
                scene,
                Some(b_box),
                Rect::new(0.0, 0.0, 34.0, 34.0),
                badge,
                3,
                13.5,
                col,
                TextAlign::Center,
                VerticalAlign::Center,
            );

            label_weighted(
                scene,
                Some(row),
                Rect::new(58.0, 0.0, sw - 118.0, 50.0),
                title,
                3,
                14.0,
                pal.text_primary,
                TextAlign::Left,
                VerticalAlign::Center,
            );

            if selected {
                draw_nav_icon(
                    scene,
                    Some(row),
                    Rect::new(sw - 62.0, 16.0, 18.0, 18.0),
                    NavIcon::Check,
                    col,
                    2.2,
                );
            }

            sy += 56.0;
        }

        let rem_tag = self.alloc_tag(AppAction::RemoveSet(ex_idx, set_idx));
        theme::destructive_btn(
            scene,
            Some(sheet),
            Rect::new(14.0, sy + 6.0, sw - 28.0, 44.0),
            self.tr("Remove Set"),
            rem_tag,
            &pal,
            input,
        );
    }

    pub(crate) fn build_cancel_confirm_overlay(
        &mut self,
        scene: &mut Scene,
        root: ElementId,
        w: f32,
        h: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) {
        let pal = theme::palette(self.data.dark_mode);
        let backdrop = blur_backdrop(
            scene,
            Some(root),
            Rect::new(0.0, 0.0, w, h),
            12.0,
            Color::rgb(5, 7, 11),
            0.66,
            0.0,
        );
        let ctag = self.alloc_tag(AppAction::CloseCancelConfirm);
        scene.set_interactive(backdrop, ctag, true);

        let cw = (w - 44.0).min(348.0);
        let ch = 188.0;
        let card = theme::card(
            scene,
            Some(root),
            Rect::new((w - cw) * 0.5, (h - ch) * 0.5, cw, ch),
            CardTone::Elevated,
            20.0,
            &pal,
        );

        label_weighted(
            scene,
            Some(card),
            Rect::new(20.0, 20.0, cw - 40.0, 24.0),
            self.tr("Discard Workout?"),
            3,
            18.5,
            pal.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        wrapped_text(
            scene,
            Some(card),
            20.0,
            52.0,
            cw - 40.0,
            self.tr("Your logged sets and live timer progress will not be saved."),
            0,
            13.0,
            19.0,
            pal.text_muted,
        );

        let bw = (cw - 50.0) * 0.5;
        let keep_tag = self.alloc_tag(AppAction::CloseCancelConfirm);
        let disc_tag = self.alloc_tag(AppAction::DiscardWorkout);
        theme::secondary_btn(
            scene,
            Some(card),
            Rect::new(20.0, ch - 60.0, bw, 42.0),
            self.tr("Keep Going"),
            None,
            keep_tag,
            &pal,
            input,
        );
        theme::destructive_btn(
            scene,
            Some(card),
            Rect::new(30.0 + bw, ch - 60.0, bw, 42.0),
            self.tr("Discard"),
            disc_tag,
            &pal,
            input,
        );
    }

    // ============================================================
    // 7. SOLO LEVELING WORKOUT COMPLETE (Obsidian Volt Celebration)
    // ============================================================

    pub(crate) fn build_workout_complete(
        &mut self,
        scene: &mut Scene,
        parent: ElementId,
        w: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
        workout_idx: usize,
        earned_xp: u32,
        leveled_up: bool,
    ) -> f32 {
        let pal = theme::palette(self.data.dark_mode);
        let pad = 18.0;
        let cw = w - pad * 2.0;
        let mut y = self.safe_top + 24.0;

        // Edge-to-edge ambient celebratory aura (starts cleanly at y = 0, zero top seam/gap)
        scene.insert(
            Some(parent),
            Rect::new(0.0, 0.0, w, 340.0),
            Primitive::Circle {
                cx: w * 0.5,
                cy: 48.0,
                radius: 220.0,
                fill: theme::with_alpha(pal.telemetry, if pal.dark { 22 } else { 14 }),
                stroke: None,
            },
        );
        scene.insert(
            Some(parent),
            Rect::new(0.0, 0.0, w, 300.0),
            Primitive::Circle {
                cx: w * 0.78,
                cy: 20.0,
                radius: 150.0,
                fill: theme::with_alpha(pal.accent, if pal.dark { 16 } else { 10 }),
                stroke: None,
            },
        );

        let workout_opt = self.data.workouts.get(workout_idx).cloned();
        let (w_name, dur_sec, total_vol, _done_sets, pr_names, ex_summaries) =
            if let Some(ref wk) = workout_opt {
                let vol: f32 = wk
                    .exercises
                    .iter()
                    .flat_map(|e| e.sets.iter())
                    .filter(|s| s.completed)
                    .map(|s| s.weight_kg * s.reps as f32)
                    .sum();
                let dsets: usize = wk
                    .exercises
                    .iter()
                    .flat_map(|e| e.sets.iter())
                    .filter(|s| s.completed)
                    .count();
                let mut summaries: Vec<(String, usize, String)> = Vec::new();
                for ex in &wk.exercises {
                    let completed: Vec<_> = ex.sets.iter().filter(|s| s.completed).collect();
                    let best = match ex.tracking {
                        TrackingType::DistanceDuration => completed
                            .iter()
                            .max_by(|a, b| {
                                a.distance_km
                                    .partial_cmp(&b.distance_km)
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            })
                            .map(|s| {
                                format!(
                                    "{:.1} km · {}m",
                                    s.distance_km,
                                    (s.duration_sec / 60).max(1)
                                )
                            })
                            .unwrap_or_else(|| "—".to_string()),
                        TrackingType::Duration => completed
                            .iter()
                            .max_by_key(|s| s.duration_sec)
                            .map(|s| format_duration_precise(s.duration_sec.max(15)))
                            .unwrap_or_else(|| "—".to_string()),
                        TrackingType::BodyweightReps => completed
                            .iter()
                            .max_by_key(|s| s.reps)
                            .map(|s| {
                                if s.weight_kg > 0.01 {
                                    format!(
                                        "+{:.0} {} × {}",
                                        self.display_weight(s.weight_kg),
                                        self.weight_unit(),
                                        s.reps
                                    )
                                } else {
                                    format!("{} reps", s.reps)
                                }
                            })
                            .unwrap_or_else(|| "—".to_string()),
                        TrackingType::WeightReps => completed
                            .iter()
                            .max_by(|a, b| {
                                (a.weight_kg * a.reps as f32)
                                    .partial_cmp(&(b.weight_kg * b.reps as f32))
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            })
                            .map(|s| {
                                format!(
                                    "{:.0} {} × {}",
                                    self.display_weight(s.weight_kg),
                                    self.weight_unit(),
                                    s.reps
                                )
                            })
                            .unwrap_or_else(|| "—".to_string()),
                    };
                    summaries.push((ex.exercise_name.clone(), completed.len(), best));
                }
                let prs: Vec<String> = wk
                    .exercises
                    .iter()
                    .filter(|e| e.sets.iter().any(|s| s.completed && s.weight_kg > 0.0))
                    .take(3)
                    .map(|e| e.exercise_name.clone())
                    .collect();
                (
                    wk.name.clone(),
                    wk.duration_sec,
                    vol,
                    dsets,
                    prs,
                    summaries,
                )
            } else {
                ("Workout".to_string(), 0, 0.0, 0, Vec::new(), Vec::new())
            };

        y += 16.0;

        // Title + Subtitle
        label_weighted(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, 34.0),
            if leveled_up { self.tr("Rank Up · Dungeon Cleared") } else { self.tr("Dungeon Cleared") },
            3,
            26.0,
            pal.text_primary,
            TextAlign::Center,
            VerticalAlign::Center,
        );
        y += 34.0;
        label_weighted(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, 20.0),
            super::library::short_name(&w_name),
            1,
            13.0,
            pal.text_muted,
            TextAlign::Center,
            VerticalAlign::Center,
        );
        y += 28.0;

        // Hero Rank & XP Card
        let rank_h = 136.0;
        let rcard = theme::card(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, rank_h),
            CardTone::AccentTint(pal.telemetry),
            20.0,
            &pal,
        );

        let rank_letter = match self.data.player.level() { 1..=2 => "E", 3..=4 => "D", 5..=7 => "C", 8..=11 => "B", 12..=16 => "A", _ => "S" };
        let rank_badge = scene.insert(
            Some(rcard),
            Rect::new(16.0, 16.0, 52.0, 52.0),
            Primitive::Circle {
                cx: 26.0,
                cy: 26.0,
                radius: 25.0,
                fill: theme::with_alpha(pal.accent, 22),
                stroke: Some((pal.accent, 2.0)),
            },
        );
        label_weighted(
            scene,
            Some(rank_badge),
            Rect::new(0.0, 0.0, 52.0, 52.0),
            rank_letter,
            3,
            22.0,
            pal.accent,
            TextAlign::Center,
            VerticalAlign::Center,
        );

        label_weighted(
            scene,
            Some(rcard),
            Rect::new(80.0, 18.0, cw - 190.0, 24.0),
            &format!("{} {}", if self.data.language == Language::Tamil { "லெவல்" } else { "Level" }, self.data.player.level()),
            3,
            18.0,
            pal.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        label_weighted(
            scene,
            Some(rcard),
            Rect::new(80.0, 42.0, cw - 190.0, 18.0),
            self.data.player.rank_title(),
            1,
            12.5,
            pal.text_muted,
            TextAlign::Left,
            VerticalAlign::Center,
        );

        label_weighted(
            scene,
            Some(rcard),
            Rect::new(cw - 116.0, 18.0, 100.0, 24.0),
            &format!("+{earned_xp} XP"),
            3,
            18.5,
            pal.telemetry,
            TextAlign::Right,
            VerticalAlign::Center,
        );

        let xp_in_lvl = self.data.player.xp % 500;
        let xp_frac = (xp_in_lvl as f32 / 500.0).clamp(0.0, 1.0);
        label_weighted(
            scene,
            Some(rcard),
            Rect::new(cw * 0.5, 82.0, cw * 0.5 - 16.0, 16.0),
            &format!("{xp_in_lvl} / 500 XP"),
            2,
            11.0,
            pal.text_primary,
            TextAlign::Right,
            VerticalAlign::Center,
        );
        obsidian_progress_bar(
            scene,
            Some(rcard),
            Rect::new(16.0, 104.0, cw - 32.0, 8.0),
            xp_frac,
            pal.accent,
            &pal,
        );
        y += rank_h + 14.0;

        // 3-Up Summary Stat Tiles
        let tile_w = (cw - 16.0) / 3.0;
        theme::stat_tile(
            scene,
            Some(parent),
            Rect::new(pad, y, tile_w, 72.0),
            self.tr("DURATION"),
            &Self::format_mmss(dur_sec),
            Some(pal.accent),
            &pal,
        );
        theme::stat_tile(
            scene,
            Some(parent),
            Rect::new(pad + tile_w + 8.0, y, tile_w, 72.0),
            self.tr("VOLUME"),
            &format!("{:.0} {}", self.display_weight(total_vol), self.weight_unit()),
            Some(pal.telemetry),
            &pal,
        );
        theme::stat_tile(
            scene,
            Some(parent),
            Rect::new(pad + (tile_w + 8.0) * 2.0, y, tile_w, 72.0),
            self.tr("STREAK"),
            &format!("{}d", self.data.player.streak_days.max(1)),
            Some(pal.positive),
            &pal,
        );
        y += 86.0;

        // Session Breakdown Card (fills screen meaningfully with real workout stats!)
        if !ex_summaries.is_empty() {
            let show_n = ex_summaries.len().min(5);
            let bd_h = 12.0 + show_n as f32 * 34.0 + 4.0;
            let bd = theme::card(
                scene,
                Some(parent),
                Rect::new(pad, y, cw, bd_h),
                CardTone::Surface,
                18.0,
                &pal,
            );
            let mut ry = 12.0;
            for (ename, scnt, best) in ex_summaries.iter().take(show_n) {
                scene.insert(
                    Some(bd),
                    Rect::new(16.0, ry + 10.0, 6.0, 6.0),
                    Primitive::Circle {
                        cx: 3.0,
                        cy: 3.0,
                        radius: 3.0,
                        fill: if *scnt > 0 { pal.positive } else { pal.text_muted },
                        stroke: None,
                    },
                );
                label_weighted(
                    scene,
                    Some(bd),
                    Rect::new(30.0, ry, cw - 156.0, 26.0),
                    super::library::short_name(ename),
                    2,
                    13.0,
                    pal.text_primary,
                    TextAlign::Left,
                    VerticalAlign::Center,
                );
                label_weighted(
                    scene,
                    Some(bd),
                    Rect::new(cw - 126.0, ry, 110.0, 26.0),
                    &format!("{scnt} · {best}"),
                    2,
                    11.5,
                    pal.telemetry,
                    TextAlign::Right,
                    VerticalAlign::Center,
                );
                ry += 34.0;
            }
            y += bd_h + 14.0;
        }

        // PR Highlights Card
        if !pr_names.is_empty() {
            let pr_h = 68.0;
            let prc = theme::card(
                scene,
                Some(parent),
                Rect::new(pad, y, cw, pr_h),
                CardTone::AccentTint(pal.positive),
                16.0,
                &pal,
            );
            label_weighted(
                scene,
                Some(prc),
                Rect::new(16.0, 12.0, cw - 92.0, 20.0),
                self.tr("Personal Records Logged"),
                3,
                14.0,
                pal.text_primary,
                TextAlign::Left,
                VerticalAlign::Center,
            );
            label_weighted(
                scene,
                Some(prc),
                Rect::new(16.0, 34.0, cw - 92.0, 18.0),
                &pr_names.join(" · "),
                1,
                11.5,
                pal.text_muted,
                TextAlign::Left,
                VerticalAlign::Center,
            );
            let pb = scene.insert(
                Some(prc),
                Rect::new(cw - 76.0, 20.0, 60.0, 26.0),
                Primitive::Rect {
                    fill: theme::with_alpha(pal.positive, 28),
                    radius: 13.0,
                    border_color: Some(theme::with_alpha(pal.positive, 96)),
                    border_width: 1.0,
                },
            );
            label_weighted(
                scene,
                Some(pb),
                Rect::new(0.0, 0.0, 60.0, 26.0),
                &format!("+{} PR", pr_names.len()),
                3,
                11.0,
                pal.positive,
                TextAlign::Center,
                VerticalAlign::Center,
            );
            y += pr_h + 18.0;
        }

        // Full-width Continue CTA
        let cont_tag = self.alloc_tag(AppAction::CancelModal);
        theme::primary_cta(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, 50.0),
            self.tr("Continue"),
            Some(NavIcon::Check),
            cont_tag,
            &pal,
            input,
        );
        y + 72.0
    }

    // ============================================================
    // 8. ROUTINE RULES & EXERCISE FORM TIPS POPUP OVERLAY
    // ============================================================

    pub(crate) fn build_tips_popup_overlay(
        &mut self,
        scene: &mut Scene,
        root: ElementId,
        w: f32,
        h: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) {
        let pal = theme::palette(self.data.dark_mode);

        // Fullscreen blurred backdrop (tap outside to dismiss)
        blur_backdrop(
            scene,
            Some(root),
            Rect::new(0.0, 0.0, w, h),
            20.0,
            Color::rgb(5, 7, 11),
            0.76,
            0.0,
        );
        let dismiss_tag = self.alloc_tag(AppAction::CloseTipsPopup);
        let bg_hit = scene.insert(Some(root), Rect::new(0.0, 0.0, w, h), Primitive::None);
        scene.set_interactive(bg_hit, dismiss_tag, true);

        // Resolve current context: active workout exercise OR viewed routine
        let mut header_title = self.tr("Tips").to_string();
        let mut muscle_line = String::new();
        let mut rules_lines: Vec<String> = vec![format!("{}s", self.data.default_rest_sec)];
        let mut form_tips: Vec<String> = Vec::new();

        if let Some(ref aw) = self.active_workout {
            let ex_idx = aw.guided_ex_idx.min(aw.exercises.len().saturating_sub(1));
            if let Some(aex) = aw.exercises.get(ex_idx) {
                header_title = super::library::short_name(&aex.exercise_name).to_string();
                let sets_n = aex.sets.len();
                let reps_n = aex.sets.first().map(|s| s.reps).unwrap_or(8);
                rules_lines[0] = format!(
                    "{} × {}   ·   {}s",
                    sets_n, reps_n, self.data.default_rest_sec
                );
                if let Some(ex_meta) = self.exercises.iter().find(|e| e.id == aex.exercise_id) {
                    let sec = if ex_meta.secondary_muscles.is_empty() {
                        String::new()
                    } else {
                        format!(" · {}", ex_meta.secondary_muscles.join(", "))
                    };
                    muscle_line = format!(
                        "{}{}  ·  {}",
                        ex_meta.primary_muscle, sec, ex_meta.equipment
                    );
                    form_tips = if !ex_meta.form_tips.is_empty() {
                        ex_meta.form_tips.iter().take(4).cloned().collect()
                    } else {
                        ex_meta.how_to.iter().take(4).cloned().collect()
                    };
                }
            }
        } else if let ActiveModal::ViewRoutine { routine_idx, .. } = self.modal {
            if let Some(r) = self.data.routines.get(routine_idx) {
                header_title = r.name.clone();
                let total_sets: u32 = r.exercises.iter().map(|e| e.default_sets).sum();
                muscle_line = if self.data.language == Language::Tamil { format!("{} எக்சர்சைஸ் · {} செட்", r.exercises.len(), total_sets) } else { format!("{} exercises  ·  {} total sets", r.exercises.len(), total_sets) };
                for (i, re) in r.exercises.iter().take(4).enumerate() {
                    form_tips.push(format!(
                        "{}. {} — {}×{} ({:.0} {})",
                        i + 1,
                        re.exercise_name,
                        re.default_sets,
                        re.default_reps,
                        self.display_weight(re.default_weight_kg),
                        self.weight_unit()
                    ));
                }
            }
        }

        if form_tips.is_empty() {
            form_tips = vec![
                self.tr("Brace your core and keep a neutral spine throughout every rep.").to_string(),
                self.tr("Use full range of motion before increasing working weight.").to_string(),
                self.tr("Warm up with 1–2 lighter sets before your top working sets.").to_string(),
            ];
        }

        let card_w = (w - 32.0).min(380.0);
        let card_h = (h - self.safe_top - self.safe_bottom - 96.0).clamp(320.0, 400.0);
        let card_x = (w - card_w) * 0.5;
        let card_y = ((h - card_h) * 0.5).max(self.safe_top + 24.0);

        let glass_spec = GlassMaterial::frosted()
            .blur(26.0)
            .clarity(0.76)
            .edge_glow(0.55)
            .tint(if pal.dark { Color::rgb(14, 18, 28) } else { Color::rgb(245, 248, 255) })
            .tint_opacity(if pal.dark { 0.72 } else { 0.84 });
        let modal = glass_panel(
            scene,
            Some(root),
            Rect::new(card_x, card_y, card_w, card_h),
            24.0,
            glass_spec,
            Some(if pal.dark { Color::rgba(255, 255, 255, 44) } else { Color::rgba(15, 23, 42, 32) }),
        );
        // Stop clicks inside card from dismissing
        scene.set_interactive(modal, WidgetTag(999_996), false);
        let inner_w = card_w - 36.0;
        let mut cy = 18.0;

        // Top badge + close X
        let x_tag = self.alloc_tag(AppAction::CloseTipsPopup);
        let xbtn = scene.insert(
            Some(modal),
            Rect::new(card_w - 48.0, cy - 4.0, 32.0, 32.0),
            Primitive::Rect {
                fill: pal.surface_nested,
                radius: 16.0,
                border_color: None,
                border_width: 0.0,
            },
        );
        scene.set_interactive(xbtn, x_tag, true);
        label_weighted(
            scene,
            Some(xbtn),
            Rect::new(0.0, 0.0, 32.0, 32.0),
            "×",
            3,
            18.0,
            pal.text_muted,
            TextAlign::Center,
            VerticalAlign::Center,
        );
        cy += 22.0;

        label_weighted(
            scene,
            Some(modal),
            Rect::new(18.0, cy, inner_w - 34.0, 24.0),
            &header_title,
            3,
            18.0,
            pal.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        cy += 24.0;
        label_weighted(
            scene,
            Some(modal),
            Rect::new(18.0, cy, inner_w, 16.0),
            &muscle_line,
            1,
            11.5,
            pal.text_muted,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        cy += 24.0;

        for rule in &rules_lines {
            draw_nav_icon(scene, Some(modal), Rect::new(18.0, cy + 2.0, 16.0, 16.0), NavIcon::Target, pal.accent_text(), 1.9);
            label_weighted(scene, Some(modal), Rect::new(42.0, cy, inner_w - 24.0, 20.0), rule, 2, 14.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
            cy += 34.0;
        }

        let max_tips_y = card_h - 74.0;
        for (idx, tip) in form_tips.iter().enumerate() {
            if cy + 32.0 > max_tips_y {
                break;
            }
            let trimmed = tip.trim();
            let has_num = trimmed.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) && trimmed.contains(". ");
            let txt = if has_num { trimmed.to_string() } else { format!("{}. {}", idx + 1, trimmed) };
            let h_used = wrapped_text(
                scene,
                Some(modal),
                18.0,
                cy,
                inner_w,
                &txt,
                0,
                12.5,
                17.0,
                pal.text_muted,
            );
            cy += h_used.max(22.0) + 8.0;
        }

        // Bottom Got It button
        let ok_tag = self.alloc_tag(AppAction::CloseTipsPopup);
        theme::primary_cta(
            scene,
            Some(modal),
            Rect::new(18.0, card_h - 62.0, inner_w, 44.0),
            self.tr("Got It"),
            Some(NavIcon::Check),
            ok_tag,
            &pal,
            input,
        );
    }

    // ============================================================
    // 9. FIRST-LAUNCH INTERACTIVE ONBOARDING TUTORIAL
    // ============================================================

    pub(crate) fn build_onboarding_overlay(
        &mut self,
        scene: &mut Scene,
        root: ElementId,
        w: f32,
        h: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) {
        let pal = theme::palette(self.data.dark_mode);
        let lang = self.data.language;
        let step = self.onboarding_step.min(3);

        let shield = blur_backdrop(
            scene,
            Some(root),
            Rect::new(0.0, 0.0, w, h),
            22.0,
            Color::rgb(5, 7, 11),
            0.84,
            0.0,
        );
        // nothing behind may react while this is open
        scene.set_interactive(shield, WidgetTag(999_995), false);

        let card_w = (w - 32.0).min(380.0);
        let card_h = 372.0;
        let card_x = (w - card_w) * 0.5;
        let card_y = ((h - card_h) * 0.5).max(self.safe_top + 24.0);

        let tour_glass = GlassMaterial::frosted()
            .blur(28.0)
            .clarity(0.74)
            .edge_glow(0.62)
            .tint(if pal.dark { Color::rgb(14, 18, 28) } else { Color::rgb(245, 248, 255) })
            .tint_opacity(if pal.dark { 0.70 } else { 0.84 });
        let modal = glass_panel(
            scene,
            Some(root),
            Rect::new(card_x, card_y, card_w, card_h),
            26.0,
            tour_glass,
            Some(if pal.dark { Color::rgba(255, 255, 255, 48) } else { Color::rgba(15, 23, 42, 32) }),
        );

        let tamil = lang == Language::Tamil;
        let pages: [(NavIcon, &str, &str); 4] = if tamil {
            [
                (NavIcon::Rotate3d, "3D எக்சர்சைஸ்", "விரலால இழுத்து எல்லா பக்கமும் பாருங்க"),
                (NavIcon::Check, "ஒவ்வொரு செட்டா", "முடிச்சதும் ரெஸ்ட் டைமர் தானா ஓடும்"),
                (NavIcon::List, "முழு லிஸ்ட்", "மேல இருக்க ஐகான் அழுத்தி மாத்துங்க"),
                (NavIcon::Trophy, "லெவல் அப்", "ஒர்க்அவுட் முடிச்சா XP கிடைக்கும்"),
            ]
        } else {
            [
                (NavIcon::Rotate3d, "Live 3D figures", "Drag to turn. Yellow shows the working muscles."),
                (NavIcon::Check, "One set at a time", "Tap Done and the rest timer starts."),
                (NavIcon::List, "See the full list", "Switch any time from the top bar."),
                (NavIcon::Trophy, "Level up", "Every workout earns XP."),
            ]
        };
        let (icon, title, line) = pages[step];
        let skip = self.alloc_tag(AppAction::OnboardingComplete);
        theme::icon_btn(scene, Some(modal), Rect::new(card_w - 54.0, 14.0, 40.0, 40.0), NavIcon::Close, theme::Tone::Glass, skip, &pal, input);
        let e = 112.0;
        let em = scene.insert(
            Some(modal),
            Rect::new((card_w - e) * 0.5, 54.0, e, e),
            Primitive::Circle { cx: e * 0.5, cy: e * 0.5, radius: e * 0.5 - 1.0, fill: theme::with_alpha(pal.accent, 30), stroke: Some((theme::with_alpha(pal.accent, 150), 1.6)) },
        );
        draw_nav_icon(scene, Some(em), Rect::new(30.0, 30.0, 52.0, 52.0), icon, pal.accent_text(), 3.2);
        label_weighted(scene, Some(modal), Rect::new(16.0, 186.0, card_w - 32.0, 30.0), title, 3, 21.0, pal.text_primary, TextAlign::Center, VerticalAlign::Center);
        label_weighted(scene, Some(modal), Rect::new(16.0, 220.0, card_w - 32.0, 22.0), line, 1, 13.5, pal.text_muted, TextAlign::Center, VerticalAlign::Center);
        for i in 0..4usize {
            let on = i == step;
            let dw = if on { 22.0 } else { 8.0 };
            let x = card_w * 0.5 - 35.0 + i as f32 * 16.0 + if i > step { 14.0 } else { 0.0 };
            scene.insert(Some(modal), Rect::new(x, 266.0, dw, 8.0), Primitive::Rect { fill: if on { pal.accent } else { pal.border_strong }, radius: 4.0, border_color: None, border_width: 0.0 });
        }
        let next = self.alloc_tag(AppAction::OnboardingNext);
        let x0 = if step > 0 { 84.0 } else { 20.0 };
        if step > 0 {
            let back = self.alloc_tag(AppAction::OnboardingPrev);
            theme::icon_btn(scene, Some(modal), Rect::new(20.0, card_h - 68.0, 54.0, 48.0), NavIcon::ChevronLeft, theme::Tone::Plain, back, &pal, input);
        }
        let (label, ic) = if step == 3 { (i18n::tr(lang, "Get Started"), NavIcon::Check) } else { (i18n::tr(lang, "Next"), NavIcon::ChevronRight) };
        theme::primary_cta(scene, Some(modal), Rect::new(x0, card_h - 68.0, card_w - x0 - 20.0, 48.0), label, Some(ic), next, &pal, input);
    }

    pub fn build_gender_picker_overlay(
        &mut self,
        scene: &mut Scene,
        root: ElementId,
        w: f32,
        h: f32,
        tokens: &StyleTokens,
        input: &InteractionEngine,
    ) {
        let pal = theme::palette(self.data.dark_mode);
        let lang = self.data.language;
        let bd = blur_backdrop(
            scene,
            Some(root),
            Rect::new(0.0, 0.0, w, h),
            1.0,
            if pal.dark { Color::rgba(2, 6, 23, 224) } else { Color::rgba(15, 23, 42, 185) },
            22.0,
            1.0,
        );
        scene.set_interactive(bd, WidgetTag(999_993), false);

        let card_w = (w - 28.0).min(388.0);
        let card_h = 372.0;
        let card_x = (w - card_w) * 0.5;
        let card_y = ((h - card_h) * 0.5).max(self.safe_top + 12.0);

        let mut glass_mat = GlassMaterial::frosted()
            .blur(26.0)
            .clarity(0.28)
            .edge_glow(0.45);
        glass_mat.tint = if pal.dark {
            Color::rgba(15, 23, 42, 220)
        } else {
            Color::rgba(255, 255, 255, 234)
        };
        glass_mat.tint_opacity = if pal.dark { 0.84 } else { 0.90 };
        let modal = glass_panel(
            scene,
            Some(root),
            Rect::new(card_x, card_y, card_w, card_h),
            26.0,
            glass_mat,
            Some(pal.border_strong),
        );
        scene.set_interactive(modal, WidgetTag(999_994), false);

        let inner_w = card_w - 40.0;

        // 1. LANGUAGE SELECTOR (English / தமிழ்)

        let lang_w = (inner_w - 12.0) * 0.5;
        let lang_y = 24.0;
        for (li, (lopt, lbl)) in [
            (Language::English, "English"),
            (Language::Tamil, "தமிழ் (Tamil)"),
        ]
        .into_iter()
        .enumerate()
        {
            let lx = 20.0 + li as f32 * (lang_w + 12.0);
            let ltag = self.alloc_tag(AppAction::SetLanguage(lopt));
            let active = lang == lopt;
            let lbtn = scene.insert(
                Some(modal),
                Rect::new(lx, lang_y, lang_w, 40.0),
                Primitive::Rect {
                    fill: if active {
                        pal.accent
                    } else if pal.dark {
                        Color::rgba(17, 24, 39, 230)
                    } else {
                        Color::rgba(241, 245, 249, 245)
                    },
                    radius: 14.0,
                    border_color: Some(if active { pal.accent } else { pal.border_strong }),
                    border_width: if active { 1.8 } else { 1.0 },
                },
            );
            scene.set_interactive(lbtn, ltag, true);
            label_weighted(
                scene,
                Some(lbtn),
                Rect::new(0.0, 0.0, lang_w, 40.0),
                lbl,
                if active { 3 } else { 2 },
                13.5,
                if active { pal.on_accent } else { pal.text_primary },
                TextAlign::Center,
                VerticalAlign::Center,
            );
        }

        // 2. PHYSIQUE SELECTOR (Male / Female)

        let opt_w = (inner_w - 14.0) * 0.5;
        let opt_h = 212.0;
        let opt_y = 80.0;

        for (i, (g, title)) in [
            (Gender::Male, i18n::tr(lang, "Male")),
            (Gender::Female, i18n::tr(lang, "Female")),
        ]
        .into_iter()
        .enumerate()
        {
            let ox = 20.0 + i as f32 * (opt_w + 14.0);
            let gtag = self.alloc_tag(AppAction::PreviewGender(g));
            let selected = self.data.gender == g;
            let opt_card = scene.insert(
                Some(modal),
                Rect::new(ox, opt_y, opt_w, opt_h),
                Primitive::Rect {
                    fill: if pal.dark {
                        Color::rgba(17, 24, 39, 240)
                    } else {
                        Color::rgba(248, 250, 252, 245)
                    },
                    radius: 20.0,
                    border_color: Some(if selected { pal.accent } else { pal.border_strong }),
                    border_width: if selected { 2.2 } else { 1.1 },
                },
            );
            scene.set_interactive(opt_card, gtag, true);
            let thumb = self.images.get_muscle_atlas(g, "push");
            let img_sz = opt_w - 20.0;
            media_thumbnail(
                scene,
                Some(opt_card),
                Rect::new(10.0, 10.0, img_sz, img_sz),
                thumb.as_ref().map(|(iw, ih, px)| (*iw, *ih, Arc::clone(px))),
                title,
                14.0,
                tokens,
            );
            label_weighted(
                scene,
                Some(opt_card),
                Rect::new(8.0, img_sz + 18.0, opt_w - 16.0, 24.0),
                title,
                3,
                15.5,
                pal.text_primary,
                TextAlign::Center,
                VerticalAlign::Center,
            );
        }

        let start_tag = self.alloc_tag(AppAction::SelectGender(self.data.gender));
        theme::primary_cta(
            scene,
            Some(modal),
            Rect::new(20.0, card_h - 62.0, inner_w, 46.0),
            i18n::tr(lang, "Continue"),
            Some(NavIcon::Check),
            start_tag,
            &pal,
            input,
        );
    }
}
