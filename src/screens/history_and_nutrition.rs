use super::super::*;
use crate::theme::{self, CardTone, ReppPalette};

/// Formats a Unix timestamp (seconds) into a short readable date like `"Dec 14"`.
/// Falls back to `"Recent"` if the timestamp is synthetic/unset.
fn format_short_date(timestamp_sec: u64) -> String {
    if timestamp_sec < 86_400 {
        return "Recent".to_string();
    }
    // Howard Hinnant's civil-from-days algorithm (UTC)
    let z = (timestamp_sec / 86_400) as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let m_str = MONTHS.get((month.saturating_sub(1)) as usize).copied().unwrap_or("Jan");
    format!("{m_str} {day}")
}

/// Formats a compact volume string (`42.8t` or `850 kg` / `1.9k lbs`).
fn format_compact_volume(val: f32, use_lbs: bool) -> String {
    if use_lbs {
        if val >= 1000.0 {
            format!("{:.1}k lb", val / 1000.0)
        } else {
            format!("{:.0} lb", val)
        }
    } else if val >= 1000.0 {
        format!("{:.1}t", val / 1000.0)
    } else {
        format!("{:.0}kg", val)
    }
}

/// Draws a crisp vector chevron pointing up (expanded) or down (collapsed).
fn draw_chevron_vertical(
    scene: &mut Scene,
    parent: Option<ElementId>,
    bounds: Rect,
    expanded: bool,
    color: Color,
    stroke: f32,
) {
    let w = bounds.w;
    let h = bounds.h;
    let points = if expanded {
        vec![(w * 0.24, h * 0.62), (w * 0.50, h * 0.36), (w * 0.76, h * 0.62)]
    } else {
        vec![(w * 0.24, h * 0.38), (w * 0.50, h * 0.64), (w * 0.76, h * 0.38)]
    };
    scene.insert(
        parent,
        bounds,
        Primitive::Path {
            points,
            closed: false,
            stroke: Some((color, stroke)),
        },
    );
}

/// Draws a compact non-interactive telemetry pill and returns its rendered width.
fn draw_telemetry_pill(
    scene: &mut Scene,
    parent: Option<ElementId>,
    x: f32,
    y: f32,
    text: &str,
    tint: Option<Color>,
    pal: &ReppPalette,
) -> f32 {
    let h = 22.0f32;
    let pill_w = (text.chars().count() as f32 * 6.4 + 18.0).clamp(44.0, 148.0);
    let (fill, border, fg) = if let Some(c) = tint {
        (
            theme::with_alpha(c, if pal.dark { 26 } else { 22 }),
            theme::with_alpha(c, if pal.dark { 72 } else { 88 }),
            c,
        )
    } else {
        (pal.surface_elevated, pal.border, pal.text_muted)
    };
    let pill = scene.insert(
        parent,
        Rect::new(x, y, pill_w, h),
        Primitive::Rect {
            fill,
            radius: h * 0.5,
            border_color: Some(border),
            border_width: 1.0,
        },
    );
    label_weighted(
        scene,
        Some(pill),
        Rect::new(6.0, 0.0, (pill_w - 12.0).max(16.0), h),
        text,
        2,
        10.5,
        fg,
        TextAlign::Center,
        VerticalAlign::Center,
    );
    pill_w
}

/// Formats an exercise's completed set count and best set cleanly for the expanded log inset.
fn format_exercise_summary(ex: &WorkoutExercise, use_lbs: bool) -> String {
    let done = ex.sets.iter().filter(|s| s.completed).count();
    match ex.tracking {
        TrackingType::DistanceDuration => {
            if let Some(b) = ex.sets.iter().filter(|s| s.completed).max_by(|a, b| {
                a.distance_km
                    .partial_cmp(&b.distance_km)
                    .unwrap_or(std::cmp::Ordering::Equal)
            }) {
                format!("{:.1} km · {} min", b.distance_km, (b.duration_sec / 60).max(1))
            } else {
                format!("{done} sets")
            }
        }
        TrackingType::Duration => {
            if let Some(b) = ex.sets.iter().filter(|s| s.completed).max_by_key(|s| s.duration_sec) {
                format!("{done}s · {}", format_duration_precise(b.duration_sec.max(15)))
            } else {
                format!("{done} sets")
            }
        }
        TrackingType::BodyweightReps | TrackingType::WeightReps => {
            let best = ex
                .sets
                .iter()
                .filter(|s| s.completed && s.reps > 0)
                .max_by(|a, b| {
                    let va = a.weight_kg * a.reps as f32;
                    let vb = b.weight_kg * b.reps as f32;
                    va.partial_cmp(&vb).unwrap_or(std::cmp::Ordering::Equal)
                });
            if let Some(b) = best {
                let wt = if use_lbs { b.weight_kg * 2.20462 } else { b.weight_kg };
                let unit = if use_lbs { "lb" } else { "kg" };
                if wt > 0.0 {
                    let wt_str = if (wt - wt.round()).abs() < 0.05 {
                        format!("{:.0}", wt)
                    } else {
                        format!("{:.1}", wt)
                    };
                    format!("{done}s · {wt_str}{unit} × {}", b.reps)
                } else {
                    format!("{done} sets · {} reps", b.reps)
                }
            } else {
                format!("{done} sets")
            }
        }
    }
}

impl ReppApp {
    // ============================================================
    // 3. HISTORY TAB — Obsidian Volt Redesign
    // ============================================================

    pub(crate) fn build_history_tab(
        &mut self,
        scene: &mut Scene,
        parent: ElementId,
        w: f32,
        tokens: &StyleTokens,
        input: &InteractionEngine,
    ) -> f32 {
        let _ = tokens;
        let pal = theme::palette(self.data.dark_mode);
        let pad = 16.0f32;
        let cw = w - pad * 2.0;
        let mut y = 12.0f32;

        // 1. Top 3-up stat_tile summary row
        let vol_disp = self.display_weight(self.data.player.total_volume_kg);
        let vol_str = format_compact_volume(vol_disp, self.data.use_lbs);
        let avg_min = if self.data.workouts.is_empty() {
            0
        } else {
            (self.data.workouts.iter().map(|wk| wk.duration_sec).sum::<u64>()
                / self.data.workouts.len() as u64)
                / 60
        };
        let (third_label, third_val) = if avg_min > 0 {
            (self.tr("AVG TIME"), format!("{avg_min}m"))
        } else {
            (self.tr("STREAK"), format!("{}d", self.data.player.streak_days))
        };

        let tile_gap = 10.0f32;
        let tile_w = (cw - tile_gap * 2.0) / 3.0;
        let tile_h = 74.0f32;
        let summary_tiles = [
            (self.tr("WORKOUTS"), format!("{}", self.data.player.total_workouts), pal.accent),
            (self.tr("VOLUME"), vol_str, pal.positive),
            (third_label, third_val, pal.telemetry),
        ];
        for (idx, (lbl, val, bar_col)) in summary_tiles.iter().enumerate() {
            let tx = pad + idx as f32 * (tile_w + tile_gap);
            theme::stat_tile(
                scene,
                Some(parent),
                Rect::new(tx, y, tile_w, tile_h),
                lbl,
                val,
                Some(*bar_col),
                &pal,
            );
        }
        y += tile_h + 16.0;

        // 2. Weekly Volume / Activity Chart Card
        let chart_h = 188.0f32;
        let chart_card = theme::card(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, chart_h),
            CardTone::Surface,
            18.0,
            &pal,
        );
        self.draw_tooltip_btn(scene, Some(chart_card), cw - 34.0, 13.0, TooltipId::HistoryVolume, &pal);

        draw_nav_icon(scene, Some(chart_card), Rect::new(16.0, 15.0, 20.0, 20.0), NavIcon::Trend, pal.accent, 2.0);
        // Build 7-day slot array (right-aligned with the most recent 7 workouts)
        let mut day_vals = [0.0f32; 7];
        let recent_count = self.data.workouts.len().min(7);
        let offset = 7 - recent_count;
        for (i, wk) in self.data.workouts.iter().take(recent_count).rev().enumerate() {
            day_vals[offset + i] = self.display_weight(wk.total_volume_kg).max(0.0);
        }
        let max_val = day_vals.iter().copied().fold(0.0f32, f32::max);
        let total_7d: f32 = day_vals.iter().sum();
        let peak_idx = if max_val > 0.0 {
            day_vals
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
                .map(|(i, _)| i)
        } else {
            None
        };

        let summary_caption = if total_7d > 0.0 {
            format_compact_volume(total_7d, self.data.use_lbs)
        } else {
            "—".to_string()
        };
        label_weighted(
            scene,
            Some(chart_card),
            Rect::new(44.0, 13.0, 160.0, 24.0),
            &summary_caption,
            3,
            17.0,
            pal.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );

        // Bars area (zero grid clutter, crisp rounded vertical bars)
        let chart_pad_x = 18.0f32;
        let inner_w = cw - chart_pad_x * 2.0;
        let slot_w = inner_w / 7.0;
        let bar_w = (slot_w * 0.46).clamp(14.0, 26.0);
        let bar_bottom = chart_h - 36.0;
        let bar_max_h = 84.0f32;
        // each bar is one workout, labelled with the day of the month it was done
        let mut days: [String; 7] = Default::default();
        for (i, wk) in self.data.workouts.iter().take(recent_count).rev().enumerate() {
            days[offset + i] = format_short_date(wk.timestamp_sec).rsplit(' ').next().unwrap_or("").to_string();
        }

        // Subtle baseline hairline
        scene.insert(
            Some(chart_card),
            Rect::new(chart_pad_x, bar_bottom + 2.0, inner_w, 1.0),
            Primitive::Rect {
                fill: pal.border,
                radius: 0.5,
                border_color: None,
                border_width: 0.0,
            },
        );

        for (i, &val) in day_vals.iter().enumerate() {
            let slot_x = chart_pad_x + i as f32 * slot_w;
            let bx = slot_x + (slot_w - bar_w) * 0.5;
            let is_peak = peak_idx == Some(i);
            let is_active = val > 0.0 && max_val > 0.0;

            let bh = if is_active {
                ((val / max_val) * bar_max_h).clamp(14.0, bar_max_h)
            } else {
                10.0
            };
            let by = bar_bottom - bh;
            let fill = if is_peak {
                pal.accent
            } else if is_active {
                theme::with_alpha(pal.accent, if pal.dark { 155 } else { 185 })
            } else {
                pal.surface_elevated
            };
            let border = if is_active { None } else { Some(pal.border) };

            scene.insert(
                Some(chart_card),
                Rect::new(bx, by, bar_w, bh),
                Primitive::Rect {
                    fill,
                    radius: (bar_w * 0.36).clamp(5.0, 8.0),
                    border_color: border,
                    border_width: if border.is_some() { 1.0 } else { 0.0 },
                },
            );

            if is_peak {
                let peak_lbl = format_compact_volume(val, self.data.use_lbs);
                label_weighted(
                    scene,
                    Some(chart_card),
                    Rect::new(slot_x - 8.0, (by - 18.0).max(40.0), slot_w + 16.0, 15.0),
                    &peak_lbl,
                    2,
                    9.5,
                    if pal.dark { pal.accent } else { pal.text_primary },
                    TextAlign::Center,
                    VerticalAlign::Center,
                );
            }

            label_weighted(
                scene,
                Some(chart_card),
                Rect::new(slot_x, bar_bottom + 9.0, slot_w, 16.0),
                &days[i],
                if is_peak { 3 } else { 2 },
                11.0,
                if is_peak { pal.text_primary } else { pal.text_muted },
                TextAlign::Center,
                VerticalAlign::Center,
            );
        }
        y += chart_h + 20.0;

        // 3. Workout Log Cards
        theme::section_header(
            scene,
            Some(parent),
            Rect::new(pad, y, cw - 84.0, 28.0),
            self.tr("Workout Logs"),
            None,
            &pal,
            input,
        );
        let session_count_lbl = self.data.workouts.len().to_string();
        label_weighted(
            scene,
            Some(parent),
            Rect::new(pad + cw - 84.0, y, 84.0, 28.0),
            &session_count_lbl,
            1,
            12.0,
            pal.text_muted,
            TextAlign::Right,
            VerticalAlign::Center,
        );
        y += 36.0;

        if self.data.workouts.is_empty() {
            let empty_card = theme::card(
                scene,
                Some(parent),
                Rect::new(pad, y, cw, 110.0),
                CardTone::Surface,
                16.0,
                &pal,
            );
            label_weighted(
                scene,
                Some(empty_card),
                Rect::new(20.0, 64.0, cw - 40.0, 22.0),
                self.tr("No workouts logged yet"),
                3,
                15.0,
                pal.text_primary,
                TextAlign::Center,
                VerticalAlign::Center,
            );
            draw_nav_icon(scene, Some(empty_card), Rect::new(cw * 0.5 - 15.0, 22.0, 30.0, 30.0), NavIcon::Dumbbell, pal.text_muted, 2.2);
            return y + 138.0;
        }

        let workouts = self.data.workouts.clone();
        let use_lbs = self.data.use_lbs;
        for (wi, wk) in workouts.iter().enumerate() {
            let expanded = self.expanded_workout_idx == Some(wi);
            let ex_row_h = 28.0f32;
            let nested_pad_y = 10.0f32;
            let nested_h = if wk.exercises.is_empty() {
                38.0
            } else {
                nested_pad_y * 2.0 + wk.exercises.len() as f32 * ex_row_h
            };
            let header_h = 98.0f32;
            let card_h = if expanded {
                header_h + nested_h + 14.0
            } else {
                header_h
            };

            let wcard = theme::card(
                scene,
                Some(parent),
                Rect::new(pad, y, cw, card_h),
                CardTone::Surface,
                16.0,
                &pal,
            );

            // Interactive header hit area + expand/collapse chevron button
            let etag = self.alloc_tag(AppAction::ToggleHistoryExpand(wi));
            let header_hit = scene.insert(
                Some(wcard),
                Rect::new(0.0, 0.0, cw, header_h),
                Primitive::None,
            );
            scene.set_interactive(header_hit, etag, true);

            // Title (16pt Bold)
            label_weighted(
                scene,
                Some(wcard),
                Rect::new(16.0, 14.0, cw - 72.0, 22.0),
                super::library::short_name(i18n::routine_display_name(self.data.language, &wk.name)),
                3,
                16.0,
                pal.text_primary,
                TextAlign::Left,
                VerticalAlign::Center,
            );

            // Date + duration subtitle
            let date_str = format_short_date(wk.timestamp_sec);
            let dur_str = Self::format_mmss(wk.duration_sec);
            label_weighted(
                scene,
                Some(wcard),
                Rect::new(16.0, 38.0, cw - 72.0, 16.0),
                &format!("{date_str} · {dur_str}"),
                1,
                12.0,
                pal.text_muted,
                TextAlign::Left,
                VerticalAlign::Center,
            );

            // Subtle circular expand/collapse chevron indicator
            let hovered = input.hovered == Some(etag);
            let pressed = input.captured == Some(etag);
            let chev_fill = if pressed {
                theme::with_alpha(pal.accent, 34)
            } else if hovered || expanded {
                pal.surface_elevated
            } else {
                pal.surface_nested
            };
            let chev_box = scene.insert(
                Some(wcard),
                Rect::new(cw - 46.0, 16.0, 30.0, 30.0),
                Primitive::Rect {
                    fill: chev_fill,
                    radius: 15.0,
                    border_color: Some(if expanded { pal.border_strong } else { pal.border }),
                    border_width: 1.0,
                },
            );
            draw_chevron_vertical(
                scene,
                Some(chev_box),
                Rect::new(7.0, 7.0, 16.0, 16.0),
                expanded,
                if expanded { pal.accent } else { pal.text_muted },
                1.9,
            );

            // Telemetry pills row (volume, sets, PRs)
            let mut px = 16.0f32;
            let py = 64.0f32;
            let vol_lbl = format!(
                "{:.0} {}",
                self.display_weight(wk.total_volume_kg),
                self.weight_unit()
            );
            px += draw_telemetry_pill(scene, Some(wcard), px, py, &vol_lbl, Some(pal.accent), &pal)
                + 6.0;
            let sets_lbl = format!("{} {}", wk.total_sets, if wk.total_sets == 1 { "set" } else { "sets" });
            px += draw_telemetry_pill(scene, Some(wcard), px, py, &sets_lbl, None, &pal) + 6.0;
            if wk.prs_achieved > 0 {
                let pr_lbl = if wk.prs_achieved == 1 {
                    "1 PR".to_string()
                } else {
                    format!("{} PRs", wk.prs_achieved)
                };
                draw_telemetry_pill(scene, Some(wcard), px, py, &pr_lbl, Some(pal.positive), &pal);
            }

            // Expanded exercise breakdown inside CardTone::Nested inset
            if expanded {
                let inset_w = cw - 28.0;
                let inset = theme::card(
                    scene,
                    Some(wcard),
                    Rect::new(14.0, header_h, inset_w, nested_h),
                    CardTone::Nested,
                    12.0,
                    &pal,
                );
                if wk.exercises.is_empty() {
                    label_weighted(
                        scene,
                        Some(inset),
                        Rect::new(12.0, 0.0, inset_w - 24.0, nested_h),
                        self.tr("No exercises recorded"),
                        0,
                        12.0,
                        pal.text_muted,
                        TextAlign::Left,
                        VerticalAlign::Center,
                    );
                } else {
                    let summary_w = 112.0f32;
                    let name_w = (inset_w - 32.0 - summary_w - 8.0).max(80.0);
                    for (ei, ex) in wk.exercises.iter().enumerate() {
                        let ry = nested_pad_y + ei as f32 * ex_row_h;
                        // Accent dot (matches variant_a.png routine list)
                        scene.insert(
                            Some(inset),
                            Rect::new(12.0, ry + (ex_row_h - 5.0) * 0.5, 5.0, 5.0),
                            Primitive::Rect {
                                fill: pal.accent,
                                radius: 2.5,
                                border_color: None,
                                border_width: 0.0,
                            },
                        );
                        label_weighted(
                            scene,
                            Some(inset),
                            Rect::new(24.0, ry, name_w, ex_row_h),
                            &ex.exercise_name,
                            2,
                            12.5,
                            pal.text_primary,
                            TextAlign::Left,
                            VerticalAlign::Center,
                        );
                        let summary = format_exercise_summary(ex, use_lbs);
                        label_weighted(
                            scene,
                            Some(inset),
                            Rect::new(inset_w - summary_w - 12.0, ry, summary_w, ex_row_h),
                            &summary,
                            1,
                            11.5,
                            pal.text_muted,
                            TextAlign::Right,
                            VerticalAlign::Center,
                        );
                        if ei + 1 < wk.exercises.len() {
                            scene.insert(
                                Some(inset),
                                Rect::new(12.0, ry + ex_row_h - 0.5, inset_w - 24.0, 1.0),
                                Primitive::Rect {
                                    fill: pal.border,
                                    radius: 0.0,
                                    border_color: None,
                                    border_width: 0.0,
                                },
                            );
                        }
                    }
                }
            }

            y += card_h + 12.0;
        }

        y + 24.0
    }

    // ============================================================
    // 4. NUTRITION TAB — Obsidian Volt Redesign
    // ============================================================

    pub(crate) fn build_nutrition_tab(
        &mut self,
        scene: &mut Scene,
        parent: ElementId,
        w: f32,
        tokens: &StyleTokens,
        input: &InteractionEngine,
    ) -> f32 {
        let _ = tokens;
        let pal = theme::palette(self.data.dark_mode);
        let pad = 16.0f32;
        let cw = w - pad * 2.0;
        let mut y = 12.0f32;

        let tot_cal: u32 = self.data.food_logs.iter().map(|f| f.calories).sum();
        let tot_p: u32 = self.data.food_logs.iter().map(|f| f.protein_g).sum();
        let tot_c: u32 = self.data.food_logs.iter().map(|f| f.carbs_g).sum();
        let tot_f: u32 = self.data.food_logs.iter().map(|f| f.fat_g).sum();
        let tgt = self.data.nutrition_target.clone();

        // 1. Calorie & Macro Hero Card (CardTone::Elevated, radius 20.0)
        let hero_h = 208.0f32;
        let hero = theme::card(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, hero_h),
            CardTone::Elevated,
            20.0,
            &pal,
        );

        let remaining = tgt.calories.saturating_sub(tot_cal);
        let over = tot_cal.saturating_sub(tgt.calories);
        let cal_ratio = (tot_cal as f32 / tgt.calories.max(1) as f32).clamp(0.0, 1.0);
        let cal_bar_color = if over > 120 {
            pal.warning
        } else if cal_ratio >= 0.92 {
            pal.positive
        } else {
            pal.accent
        };

        // Top caption + remaining status pill
        label_weighted(
            scene,
            Some(hero),
            Rect::new(16.0, 14.0, cw - 150.0, 18.0),
            self.tr("DAILY CALORIES"),
            2,
            10.0,
            pal.text_muted,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        let (status_lbl, status_tint) = if over > 0 {
            (if self.data.language == Language::Tamil { format!("+{over} அதிகம்") } else { format!("+{over} over") }, pal.danger_text)
        } else {
            (if self.data.language == Language::Tamil { format!("{remaining} மீதி") } else { format!("{remaining} left") }, pal.positive)
        };
        let status_w = (status_lbl.chars().count() as f32 * 6.4 + 18.0).clamp(58.0, 118.0);
        draw_telemetry_pill(
            scene,
            Some(hero),
            cw - 16.0 - status_w,
            12.0,
            &status_lbl,
            Some(status_tint),
            &pal,
        );

        // Large bold consumed numeral + goal readout
        label_weighted(
            scene,
            Some(hero),
            Rect::new(16.0, 38.0, cw - 140.0, 36.0),
            &format!("{tot_cal}"),
            3,
            30.0,
            pal.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        label_weighted(
            scene,
            Some(hero),
            Rect::new(cw - 140.0, 48.0, 124.0, 22.0),
            &format!("/ {} kcal", tgt.calories),
            2,
            13.0,
            pal.text_muted,
            TextAlign::Right,
            VerticalAlign::Center,
        );

        // Calorie progress bar
        let bar_w = cw - 32.0;
        let bar_y = 84.0f32;
        scene.insert(
            Some(hero),
            Rect::new(16.0, bar_y, bar_w, 8.0),
            Primitive::Rect {
                fill: pal.surface_nested,
                radius: 4.0,
                border_color: Some(pal.border),
                border_width: 1.0,
            },
        );
        if cal_ratio > 0.0 {
            scene.insert(
                Some(hero),
                Rect::new(16.0, bar_y, (bar_w * cal_ratio).max(8.0), 8.0),
                Primitive::Rect {
                    fill: cal_bar_color,
                    radius: 4.0,
                    border_color: None,
                    border_width: 0.0,
                },
            );
        }

        // Hairline separator above macro columns
        scene.insert(
            Some(hero),
            Rect::new(16.0, 108.0, bar_w, 1.0),
            Primitive::Rect {
                fill: pal.border,
                radius: 0.0,
                border_color: None,
                border_width: 0.0,
            },
        );

        // 3 Macro progress columns (PROTEIN in pal.telemetry, CARBS in pal.accent, FAT in pal.positive)
        let col_gap = 12.0f32;
        let col_w = (bar_w - col_gap * 2.0) / 3.0;
        let macro_y = 122.0f32;
        let macros = [
            (self.tr("PROTEIN"), tot_p, tgt.protein_g, pal.telemetry),
            (self.tr("CARBS"), tot_c, tgt.carbs_g, pal.accent),
            (self.tr("FAT"), tot_f, tgt.fat_g, pal.positive),
        ];
        for (mi, (lbl, cur, target, col)) in macros.iter().enumerate() {
            let cx = 16.0 + mi as f32 * (col_w + col_gap);
            // Color dot + uppercase label
            scene.insert(
                Some(hero),
                Rect::new(cx, macro_y + 4.0, 6.0, 6.0),
                Primitive::Rect {
                    fill: *col,
                    radius: 3.0,
                    border_color: None,
                    border_width: 0.0,
                },
            );
            label_weighted(
                scene,
                Some(hero),
                Rect::new(cx + 10.0, macro_y, col_w - 10.0, 14.0),
                *lbl,
                2,
                9.5,
                pal.text_muted,
                TextAlign::Left,
                VerticalAlign::Center,
            );
            // Bold grams consumed
            label_weighted(
                scene,
                Some(hero),
                Rect::new(cx, macro_y + 18.0, col_w, 22.0),
                &format!("{cur}g"),
                3,
                16.5,
                pal.text_primary,
                TextAlign::Left,
                VerticalAlign::Center,
            );
            // Goal caption
            label_weighted(
                scene,
                Some(hero),
                Rect::new(cx, macro_y + 40.0, col_w, 14.0),
                &if self.data.language == Language::Tamil { format!("/ {target}g") } else { format!("of {target}g") },
                1,
                10.5,
                pal.text_subtle,
                TextAlign::Left,
                VerticalAlign::Center,
            );
            // Macro progress track + fill
            let mpct = (*cur as f32 / (*target).max(1) as f32).clamp(0.0, 1.0);
            scene.insert(
                Some(hero),
                Rect::new(cx, macro_y + 60.0, col_w, 5.0),
                Primitive::Rect {
                    fill: pal.surface_nested,
                    radius: 2.5,
                    border_color: None,
                    border_width: 0.0,
                },
            );
            if mpct > 0.0 {
                scene.insert(
                    Some(hero),
                    Rect::new(cx, macro_y + 60.0, (col_w * mpct).max(5.0), 5.0),
                    Primitive::Rect {
                        fill: *col,
                        radius: 2.5,
                        border_color: None,
                        border_width: 0.0,
                    },
                );
            }
        }
        y += hero_h + 16.0;

        // 2. Quick Log & Custom Meal Card (CardTone::Surface, radius 16.0)
        let quick_h = 262.0f32;
        let quick_card = theme::card(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, quick_h),
            CardTone::Surface,
            16.0,
            &pal,
        );
        theme::section_header(
            scene,
            Some(quick_card),
            Rect::new(16.0, 12.0, cw - 32.0, 26.0),
            self.tr("Quick Log"),
            None,
            &pal,
            input,
        );

        // 2x2 pill_chip quick presets
        let inner_w = cw - 32.0;
        let preset_gap = 8.0f32;
        let preset_w = (inner_w - preset_gap) * 0.5;
        let presets = [
            self.tr("+ Chicken & Rice"),
            self.tr("+ Whey & Oats"),
            self.tr("+ Greek Yogurt"),
            self.tr("+ Eggs & Toast"),
        ];
        for (pi, name) in presets.iter().enumerate() {
            let px = 16.0 + (pi % 2) as f32 * (preset_w + preset_gap);
            let py = 46.0 + (pi / 2) as f32 * 42.0;
            let ptag = self.alloc_tag(AppAction::AddPresetMeal(pi));
            theme::pill_chip(
                scene,
                Some(quick_card),
                Rect::new(px, py, preset_w, 34.0),
                name,
                false,
                ptag,
                &pal,
                input,
            );
        }

        // Hairline divider
        scene.insert(
            Some(quick_card),
            Rect::new(16.0, 134.0, inner_w, 1.0),
            Primitive::Rect {
                fill: pal.border,
                radius: 0.0,
                border_color: None,
                border_width: 0.0,
            },
        );

        // Custom Meal row label + estimated C/F preview

        // 2-up compact_stepper for Calories & Protein
        let step_gap = 10.0f32;
        let step_w = (inner_w - step_gap) * 0.5;
        let dk = self.alloc_tag(AppAction::DecCustomKcal);
        let ik = self.alloc_tag(AppAction::IncCustomKcal);
        theme::compact_stepper(
            scene,
            Some(quick_card),
            Rect::new(16.0, 150.0, step_w, 46.0),
            &format!("{}", self.custom_kcal),
            Some(self.tr("KCAL")),
            dk,
            ik,
            &pal,
            input,
        );
        let dp = self.alloc_tag(AppAction::DecCustomProtein);
        let ip = self.alloc_tag(AppAction::IncCustomProtein);
        theme::compact_stepper(
            scene,
            Some(quick_card),
            Rect::new(16.0 + step_w + step_gap, 150.0, step_w, 46.0),
            &format!("{}g", self.custom_protein),
            Some(self.tr("PROTEIN")),
            dp,
            ip,
            &pal,
            input,
        );

        // Primary CTA button ("Log Meal")
        let ltag = self.alloc_tag(AppAction::LogCustomMeal);
        theme::primary_cta(
            scene,
            Some(quick_card),
            Rect::new(16.0, 206.0, inner_w, 42.0),
            self.tr("Log Meal"),
            Some(NavIcon::Plus),
            ltag,
            &pal,
            input,
        );
        y += quick_h + 20.0;

        // 3. Today's Meals List
        theme::section_header(
            scene,
            Some(parent),
            Rect::new(pad, y, cw - 80.0, 28.0),
            self.tr("TODAY'S LOG"),
            None,
            &pal,
            input,
        );
        let meal_count_lbl = self.data.food_logs.len().to_string();
        label_weighted(
            scene,
            Some(parent),
            Rect::new(pad + cw - 80.0, y, 80.0, 28.0),
            &meal_count_lbl,
            1,
            12.0,
            pal.text_muted,
            TextAlign::Right,
            VerticalAlign::Center,
        );
        y += 36.0;

        if self.data.food_logs.is_empty() {
            let empty_card = theme::card(
                scene,
                Some(parent),
                Rect::new(pad, y, cw, 108.0),
                CardTone::Nested,
                14.0,
                &pal,
            );
            label_weighted(
                scene,
                Some(empty_card),
                Rect::new(20.0, 62.0, cw - 40.0, 22.0),
                self.tr("No meals logged today"),
                3,
                15.0,
                pal.text_primary,
                TextAlign::Center,
                VerticalAlign::Center,
            );
            draw_nav_icon(scene, Some(empty_card), Rect::new(cw * 0.5 - 15.0, 22.0, 30.0, 30.0), NavIcon::Nutrition, pal.text_muted, 2.2);
            return y + 128.0;
        }

        let logs = self.data.food_logs.clone();
        for (fi, f) in logs.iter().enumerate() {
            let row_h = 74.0f32;
            let fc = theme::card(
                scene,
                Some(parent),
                Rect::new(pad, y, cw, row_h),
                CardTone::Nested,
                14.0,
                &pal,
            );

            // Meal name (left-aligned, leaves room for kcal + delete button on right)
            label_weighted(
                scene,
                Some(fc),
                Rect::new(14.0, 12.0, cw - 144.0, 20.0),
                i18n::meal_display_name(self.data.language, &f.name),
                2,
                14.5,
                pal.text_primary,
                TextAlign::Left,
                VerticalAlign::Center,
            );

            // Macro pills (P / C / F)
            let mut mx = 14.0f32;
            let my = 40.0f32;
            mx += draw_telemetry_pill(
                scene,
                Some(fc),
                mx,
                my,
                &format!("{}g P", f.protein_g),
                Some(pal.telemetry),
                &pal,
            ) + 6.0;
            mx += draw_telemetry_pill(
                scene,
                Some(fc),
                mx,
                my,
                &format!("{}g C", f.carbs_g),
                Some(pal.accent),
                &pal,
            ) + 6.0;
            draw_telemetry_pill(
                scene,
                Some(fc),
                mx,
                my,
                &format!("{}g F", f.fat_g),
                Some(pal.positive),
                &pal,
            );

            // Bold kcal readout
            label_weighted(
                scene,
                Some(fc),
                Rect::new(cw - 134.0, 0.0, 74.0, row_h),
                &format!("{} kcal", f.calories),
                3,
                13.5,
                pal.text_primary,
                TextAlign::Right,
                VerticalAlign::Center,
            );

            // Compact tinted-red delete button
            let dtag = self.alloc_tag(AppAction::DeleteFoodLog(fi));
            theme::icon_btn(scene, Some(fc), Rect::new(cw - 50.0, (row_h - 38.0) * 0.5, 38.0, 38.0), NavIcon::Trash, theme::Tone::Danger, dtag, &pal, input);

            y += row_h + 10.0;
        }

        y + 24.0
    }
}
