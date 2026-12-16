use super::super::*;
use crate::theme::CardTone;

impl ReppApp {
    // ============================================================
    // 3. CREATE ROUTINE SCREEN
    // ============================================================

    pub(crate) fn build_create_routine(
        &mut self,
        scene: &mut Scene,
        parent: ElementId,
        w: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) -> f32 {
        let pal = theme::palette(self.data.dark_mode);
        let pad = 16.0;
        let cw = w - pad * 2.0;
        let mut y = 14.0;

        // Pre-calculate wrapped preset chips layout inside the Routine Name card
        let chip_inner_w = cw - 28.0;
        let mut chip_positions: Vec<(f32, f32, f32)> = Vec::with_capacity(ROUTINE_NAME_PRESETS.len());
        let mut cx = 14.0f32;
        let mut cy = 92.0f32;
        for preset in ROUTINE_NAME_PRESETS {
            let pw = (preset.chars().count() as f32 * 6.8 + 24.0).clamp(84.0, chip_inner_w);
            if cx + pw > 14.0 + chip_inner_w && cx > 14.0 {
                cx = 14.0;
                cy += 34.0;
            }
            chip_positions.push((cx, cy, pw));
            cx += pw + 8.0;
        }
        let name_card_h = cy + 44.0;

        // 1. Routine Name & Presets Card
        let name_owned = self
            .draft_routine
            .custom_name
            .clone()
            .unwrap_or_else(|| ROUTINE_NAME_PRESETS[self.draft_routine.name_idx].to_string());
        let name = name_owned.as_str();
        let nc = theme::card(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, name_card_h),
            CardTone::Surface,
            18.0,
            &pal,
        );
        label_weighted(
            scene,
            Some(nc),
            Rect::new(14.0, 12.0, cw - 28.0, 16.0),
            self.tr("ROUTINE NAME"),
            2,
            10.5,
            pal.text_muted,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        let name_well = theme::card(
            scene,
            Some(nc),
            Rect::new(14.0, 34.0, cw - 122.0, 44.0),
            CardTone::Nested,
            12.0,
            &pal,
        );
        label_weighted(
            scene,
            Some(name_well),
            Rect::new(12.0, 0.0, (cw - 146.0).max(60.0), 44.0),
            name,
            3,
            15.5,
            pal.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        let ctag = self.alloc_tag(AppAction::CycleDraftRoutineName);
        theme::secondary_btn(
            scene,
            Some(nc),
            Rect::new(cw - 100.0, 34.0, 86.0, 44.0),
            "",
            Some(NavIcon::Refresh),
            ctag,
            &pal,
            input,
        );

        for (pi, ((px, py, pw), preset)) in chip_positions
            .iter()
            .zip(ROUTINE_NAME_PRESETS.iter())
            .enumerate()
        {
            let ptag = self.alloc_tag(AppAction::CycleDraftRoutineName);
            theme::pill_chip(
                scene,
                Some(nc),
                Rect::new(*px, *py, *pw, 28.0),
                preset,
                pi == self.draft_routine.name_idx,
                ptag,
                &pal,
                input,
            );
        }
        y += name_card_h + 14.0;

        // 2. Default Rest Timer Card (compact_stepper)
        let rest_card_h = 72.0;
        let rc = theme::card(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, rest_card_h),
            CardTone::Surface,
            16.0,
            &pal,
        );
        label_weighted(
            scene,
            Some(rc),
            Rect::new(44.0, 12.0, (cw - 214.0).max(80.0), 48.0),
            self.tr("Rest"),
            3,
            14.5,
            pal.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        draw_nav_icon(scene, Some(rc), Rect::new(15.0, 26.0, 20.0, 20.0), NavIcon::Timer, pal.accent, 1.9);
        let cur_rest = self.data.default_rest_sec;
        let dec_rest = self.alloc_tag(AppAction::SetDefaultRestSec(
            cur_rest.saturating_sub(15).max(15),
        ));
        let inc_rest = self.alloc_tag(AppAction::SetDefaultRestSec((cur_rest + 15).min(300)));
        theme::compact_stepper(
            scene,
            Some(rc),
            Rect::new(cw - 160.0, 12.0, 146.0, 48.0),
            &format!("{}", cur_rest),
            Some("SEC"),
            dec_rest,
            inc_rest,
            &pal,
            input,
        );
        y += rest_card_h + 20.0;

        // 3. Exercises List
        let add_hdr_tag = self.alloc_tag(AppAction::OpenExercisePicker { for_routine: true });
        theme::section_header(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, 28.0),
            self.tr("EXERCISES"),
            Some((self.tr("Add"), Some(NavIcon::Plus), add_hdr_tag)),
            &pal,
            input,
        );
        y += 36.0;

        if self.draft_routine.exercises.is_empty() {
            let empty_box = theme::card(
                scene,
                Some(parent),
                Rect::new(pad, y, cw, 64.0),
                CardTone::Nested,
                14.0,
                &pal,
            );
            label_weighted(
                scene,
                Some(empty_box),
                Rect::new(16.0, 0.0, cw - 32.0, 64.0),
                self.tr("Add your first exercise"),
                0,
                12.5,
                pal.text_muted,
                TextAlign::Center,
                VerticalAlign::Center,
            );
            y += 76.0;
        } else {
            let draft_exs = self.draft_routine.exercises.clone();
            let unit_upper = if self.data.use_lbs { "LBS" } else { "KG" };
            for (idx, ex) in draft_exs.iter().enumerate() {
                let card_h = 128.0;
                let ec = theme::card(
                    scene,
                    Some(parent),
                    Rect::new(pad, y, cw, card_h),
                    CardTone::Surface,
                    16.0,
                    &pal,
                );
                // Numbered index pill
                self.draw_figure(scene, ec, Rect::new(10.0, 8.0, 42.0, 42.0), ex.exercise_id, &pal);
                label_weighted(
                    scene,
                    Some(ec),
                    Rect::new(62.0, 10.0, (cw - 128.0).max(80.0), 20.0),
                    super::library::short_name(&ex.exercise_name),
                    3,
                    14.5,
                    pal.text_primary,
                    TextAlign::Left,
                    VerticalAlign::Center,
                );
                label_weighted(
                    scene,
                    Some(ec),
                    Rect::new(62.0, 30.0, (cw - 128.0).max(80.0), 16.0),
                    &ex.primary_muscle,
                    0,
                    11.5,
                    pal.text_muted,
                    TextAlign::Left,
                    VerticalAlign::Center,
                );
                // Remove exercise button
                let rm_tag = self.alloc_tag(AppAction::DraftRemoveExercise(idx));
                theme::icon_btn(scene, Some(ec), Rect::new(cw - 48.0, 10.0, 38.0, 38.0), NavIcon::Trash, theme::Tone::Danger, rm_tag, &pal, input);

                // TrackingType-aware Steppers
                let sy = 58.0;
                match ex.tracking {
                    TrackingType::Duration => {
                        let sw2 = (cw - 30.0) * 0.5;
                        let ds = self.alloc_tag(AppAction::DraftDecSets(idx));
                        let is_ = self.alloc_tag(AppAction::DraftIncSets(idx));
                        theme::compact_stepper(
                            scene,
                            Some(ec),
                            Rect::new(12.0, sy, sw2, 56.0),
                            &format!("{}", ex.default_sets),
                            Some("SETS"),
                            ds,
                            is_,
                            &pal,
                            input,
                        );
                        let dr = self.alloc_tag(AppAction::DraftDecReps(idx));
                        let ir = self.alloc_tag(AppAction::DraftIncReps(idx));
                        theme::compact_stepper(
                            scene,
                            Some(ec),
                            Rect::new(12.0 + sw2 + 6.0, sy, sw2, 56.0),
                            &format_duration_precise(ex.default_duration_sec.max(15)),
                            Some("TIME"),
                            dr,
                            ir,
                            &pal,
                            input,
                        );
                    }
                    TrackingType::DistanceDuration => {
                        let sw = (cw - 36.0) / 3.0;
                        let ds = self.alloc_tag(AppAction::DraftDecSets(idx));
                        let is_ = self.alloc_tag(AppAction::DraftIncSets(idx));
                        theme::compact_stepper(
                            scene,
                            Some(ec),
                            Rect::new(12.0, sy, sw, 56.0),
                            &format!("{}", ex.default_sets),
                            Some("SETS"),
                            ds,
                            is_,
                            &pal,
                            input,
                        );
                        let dw = self.alloc_tag(AppAction::DraftDecWeight(idx));
                        let iw = self.alloc_tag(AppAction::DraftIncWeight(idx));
                        theme::compact_stepper(
                            scene,
                            Some(ec),
                            Rect::new(12.0 + sw + 6.0, sy, sw, 56.0),
                            &format!("{:.1}", ex.default_distance_km),
                            Some("KM"),
                            dw,
                            iw,
                            &pal,
                            input,
                        );
                        let dr = self.alloc_tag(AppAction::DraftDecReps(idx));
                        let ir = self.alloc_tag(AppAction::DraftIncReps(idx));
                        theme::compact_stepper(
                            scene,
                            Some(ec),
                            Rect::new(12.0 + (sw + 6.0) * 2.0, sy, sw, 56.0),
                            &format!("{}", (ex.default_duration_sec / 60).max(1)),
                            Some("MIN"),
                            dr,
                            ir,
                            &pal,
                            input,
                        );
                    }
                    TrackingType::BodyweightReps => {
                        let sw = (cw - 36.0) / 3.0;
                        let ds = self.alloc_tag(AppAction::DraftDecSets(idx));
                        let is_ = self.alloc_tag(AppAction::DraftIncSets(idx));
                        theme::compact_stepper(
                            scene,
                            Some(ec),
                            Rect::new(12.0, sy, sw, 56.0),
                            &format!("{}", ex.default_sets),
                            Some("SETS"),
                            ds,
                            is_,
                            &pal,
                            input,
                        );
                        let dr = self.alloc_tag(AppAction::DraftDecReps(idx));
                        let ir = self.alloc_tag(AppAction::DraftIncReps(idx));
                        theme::compact_stepper(
                            scene,
                            Some(ec),
                            Rect::new(12.0 + sw + 6.0, sy, sw, 56.0),
                            &format!("{}", ex.default_reps),
                            Some("REPS"),
                            dr,
                            ir,
                            &pal,
                            input,
                        );
                        let dw = self.alloc_tag(AppAction::DraftDecWeight(idx));
                        let iw = self.alloc_tag(AppAction::DraftIncWeight(idx));
                        let bw_unit = if self.data.use_lbs { "+LBS" } else { "+KG" };
                        let bw_val = if ex.default_weight_kg <= 0.01 {
                            "0".to_string()
                        } else {
                            format!("+{:.0}", self.display_weight(ex.default_weight_kg))
                        };
                        theme::compact_stepper(
                            scene,
                            Some(ec),
                            Rect::new(12.0 + (sw + 6.0) * 2.0, sy, sw, 56.0),
                            &bw_val,
                            Some(bw_unit),
                            dw,
                            iw,
                            &pal,
                            input,
                        );
                    }
                    TrackingType::WeightReps => {
                        let sw = (cw - 36.0) / 3.0;
                        let ds = self.alloc_tag(AppAction::DraftDecSets(idx));
                        let is_ = self.alloc_tag(AppAction::DraftIncSets(idx));
                        theme::compact_stepper(
                            scene,
                            Some(ec),
                            Rect::new(12.0, sy, sw, 56.0),
                            &format!("{}", ex.default_sets),
                            Some("SETS"),
                            ds,
                            is_,
                            &pal,
                            input,
                        );
                        let dr = self.alloc_tag(AppAction::DraftDecReps(idx));
                        let ir = self.alloc_tag(AppAction::DraftIncReps(idx));
                        theme::compact_stepper(
                            scene,
                            Some(ec),
                            Rect::new(12.0 + sw + 6.0, sy, sw, 56.0),
                            &format!("{}", ex.default_reps),
                            Some("REPS"),
                            dr,
                            ir,
                            &pal,
                            input,
                        );
                        let dw = self.alloc_tag(AppAction::DraftDecWeight(idx));
                        let iw = self.alloc_tag(AppAction::DraftIncWeight(idx));
                        theme::compact_stepper(
                            scene,
                            Some(ec),
                            Rect::new(12.0 + (sw + 6.0) * 2.0, sy, sw, 56.0),
                            &format!("{:.0}", self.display_weight(ex.default_weight_kg)),
                            Some(unit_upper),
                            dw,
                            iw,
                            &pal,
                            input,
                        );
                    }
                }

                y += card_h + 10.0;
            }
        }

        // 4. Add Exercise & Save Routine CTAs
        let ptag = self.alloc_tag(AppAction::OpenExercisePicker { for_routine: true });
        theme::secondary_btn(
            scene,
            Some(parent),
            Rect::new(pad, y + 6.0, cw, 46.0),
            self.tr("Add Exercise"),
            Some(NavIcon::Plus),
            ptag,
            &pal,
            input,
        );
        y += 62.0;

        let stag = self.alloc_tag(AppAction::SaveDraftRoutine);
        theme::primary_cta(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, 50.0),
            self.tr("Save"),
            Some(NavIcon::Check),
            stag,
            &pal,
            input,
        );
        y += 62.0;

        if let Some(edit_idx) = self.draft_routine.editing_routine_idx {
            let del_tag = self.alloc_tag(AppAction::DeleteRoutine(edit_idx));
            theme::destructive_btn(
                scene,
                Some(parent),
                Rect::new(pad, y, cw, 44.0),
                self.tr("Delete Routine"),
                del_tag,
                &pal,
                input,
            );
            y += 56.0;
        }
        y + 24.0
    }

}
