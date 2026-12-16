use crate::models::Gender;
use super::super::*;
use crate::theme::CardTone;

/// Work by others that is part of the app: name, what it is used for, licence.
/// Kept in step with NOTICE.md.
const CREDITS: &[(&str, &str, &str)] = &[
    ("Z-Anatomy", "Muscle areas of the 3D bodies, adapted to our figures. By Gauthier Kervyn and Marcin Zielinski. z-anatomy.com", "CC BY-SA 4.0"),
    ("BodyParts3D", "Anatomy that Z-Anatomy is built on. The Database Center for Life Science, Japan.", "CC BY-SA 2.1 Japan"),
    ("MakeHuman / MPFB", "Skeleton of the 3D bodies. makehumancommunity.org", "CC0"),
    ("BlazePose", "Finds your joints in camera mode, on the phone only. From MediaPipe by Google, converted to ONNX.", "Apache 2.0"),
    ("Pocket TTS", "The coach's voice, made on the phone. By Kyutai, with Indian languages by Thanushttk, 8-bit weights.", "CC BY 4.0"),
    ("TRELLIS.2", "Made some of the 3D equipment from pictures. Microsoft.", "MIT"),
    ("Rust libraries", "winit, ndk, tract, serde, zune-jpeg and others.", "MIT / Apache 2.0"),
];

impl ReppApp {
    // ============================================================
    // 5. QUESTS TAB — Obsidian Volt Redesign
    // ============================================================

    pub(crate) fn build_quests_tab(
        &mut self,
        scene: &mut Scene,
        parent: ElementId,
        w: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) -> f32 {
        let pal = theme::palette(self.data.dark_mode);
        let pad = 18.0;
        let cw = w - pad * 2.0;
        let mut y = 12.0;

        let total_quests = self.data.quests.len();
        let claimed_quests = self.data.quests.iter().filter(|q| q.claimed).count();
        // 1. Hunter XP & Quest Progress Banner (Elevated + subtle cyan telemetry accent)
        let banner_h = 128.0;
        let banner = theme::card(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, banner_h),
            CardTone::Elevated,
            18.0,
            &pal,
        );
        let profile_tag = self.alloc_tag(AppAction::OpenPlayerProfile);
        scene.set_interactive(banner, profile_tag, true);

        // Subtle cyan telemetry border overlay + top accent bar
        scene.insert(
            Some(banner),
            Rect::new(0.0, 0.0, cw, banner_h),
            Primitive::Rect {
                fill: Color::TRANSPARENT,
                radius: 18.0,
                border_color: Some(theme::with_alpha(
                    pal.telemetry,
                    if pal.dark { 72 } else { 96 },
                )),
                border_width: 1.0,
            },
        );
        scene.insert(
            Some(banner),
            Rect::new(22.0, 0.0, 56.0, 2.5),
            Primitive::Rect {
                fill: pal.telemetry,
                radius: 1.25,
                border_color: None,
                border_width: 0.0,
            },
        );

        // Circular Rank Emblem
        scene.insert(
            Some(banner),
            Rect::new(16.0, 16.0, 46.0, 46.0),
            Primitive::Circle {
                cx: 23.0,
                cy: 23.0,
                radius: 22.0,
                fill: theme::with_alpha(pal.telemetry, if pal.dark { 28 } else { 22 }),
                stroke: Some((pal.telemetry, 1.8)),
            },
        );
        label_weighted(
            scene,
            Some(banner),
            Rect::new(16.0, 16.0, 46.0, 46.0),
            self.rank_letter(),
            3,
            19.0,
            pal.telemetry,
            TextAlign::Center,
            VerticalAlign::Center,
        );

        // Rank & Level title + quest progress summary
        label_weighted(
            scene,
            Some(banner),
            Rect::new(74.0, 16.0, cw - 170.0, 46.0),
            &format!("{} {}", if self.data.language == Language::Tamil { "லெவல்" } else { "Level" }, self.data.player.level()),
            3,
            15.5,
            pal.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        // Completed count pill on right
        let pill_w = 66.0;
        let pill_id = scene.insert(
            Some(banner),
            Rect::new(cw - pill_w - 16.0, 22.0, pill_w, 28.0),
            Primitive::Rect {
                fill: theme::with_alpha(pal.telemetry, if pal.dark { 26 } else { 20 }),
                radius: 14.0,
                border_color: Some(theme::with_alpha(pal.telemetry, 84)),
                border_width: 1.0,
            },
        );
        draw_nav_icon(
            scene,
            Some(pill_id),
            Rect::new(9.0, 7.0, 14.0, 14.0),
            NavIcon::Quest,
            pal.telemetry,
            1.8,
        );
        label_weighted(
            scene,
            Some(pill_id),
            Rect::new(26.0, 0.0, pill_w - 32.0, 28.0),
            &format!("{}/{}", claimed_quests, total_quests),
            2,
            11.5,
            pal.telemetry,
            TextAlign::Left,
            VerticalAlign::Center,
        );

        // Active XP Progress Row
        label_weighted(
            scene,
            Some(banner),
            Rect::new(cw - 126.0, 74.0, 110.0, 16.0),
            &format!("{}/500", self.data.player.xp % 500),
            2,
            11.5,
            pal.text_primary,
            TextAlign::Right,
            VerticalAlign::Center,
        );
        let bar_w = cw - 32.0;
        scene.insert(
            Some(banner),
            Rect::new(16.0, 99.0, bar_w, 8.0),
            Primitive::Rect {
                fill: theme::with_alpha(pal.text_primary, if pal.dark { 20 } else { 16 }),
                radius: 4.0,
                border_color: None,
                border_width: 0.0,
            },
        );
        let xp_fill_w = (bar_w * self.xp_progress.current.clamp(0.0, 1.0))
            .max(if self.xp_progress.current > 0.0 { 8.0 } else { 0.0 });
        if xp_fill_w > 0.0 {
            scene.insert(
                Some(banner),
                Rect::new(16.0, 99.0, xp_fill_w, 8.0),
                Primitive::Rect {
                    fill: pal.telemetry,
                    radius: 4.0,
                    border_color: None,
                    border_width: 0.0,
                },
            );
        }
        y += banner_h + 14.0;

        // 3. Category Filter Pills (Daily | Weekly | Boss)
        let cat_labels = [self.tr("Daily"), self.tr("Weekly"), self.tr("Boss")];
        let chip_gap = 8.0;
        let chip_w = (cw - chip_gap * 2.0) / 3.0;
        for (i, lbl) in cat_labels.iter().enumerate() {
            let tag = self.alloc_tag(AppAction::SelectQuestSubTab(i));
            let cx = pad + i as f32 * (chip_w + chip_gap);
            theme::pill_chip(
                scene,
                Some(parent),
                Rect::new(cx, y, chip_w, 34.0),
                lbl,
                self.quest_sub_tab == i,
                tag,
                &pal,
                input,
            );
        }
        y += 46.0;

        let wanted = match self.quest_sub_tab {
            0 => QuestCadence::Daily,
            1 => QuestCadence::Weekly,
            _ => QuestCadence::Boss,
        };
        let quests = self.data.quests.clone();
        let mut shown = 0usize;
        for (qi, q) in quests.iter().enumerate() {
            if q.cadence != wanted {
                continue;
            }
            shown += 1;
            let can_claim = q.current >= q.target && !q.claimed;
            let pct = (q.current as f32 / q.target.max(1) as f32).clamp(0.0, 1.0);
            let card_h = 78.0;
            let qc = theme::card(scene, Some(parent), Rect::new(pad, y, cw, card_h), CardTone::Surface, 16.0, &pal);
            let done = q.claimed || can_claim;
            let col = if done { pal.positive } else { pal.telemetry };
            label_weighted(scene, Some(qc), Rect::new(16.0, 12.0, cw - 110.0, 24.0), i18n::quest_text(self.data.language, q.id, &q.title, "").0, 3, 15.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
            let bw = cw - 170.0;
            scene.insert(Some(qc), Rect::new(16.0, 51.0, bw, 7.0), Primitive::Rect { fill: theme::with_alpha(pal.text_primary, if pal.dark { 18 } else { 15 }), radius: 3.5, border_color: None, border_width: 0.0 });
            if pct > 0.0 {
                scene.insert(Some(qc), Rect::new(16.0, 51.0, (bw * pct).max(7.0), 7.0), Primitive::Rect { fill: col, radius: 3.5, border_color: None, border_width: 0.0 });
            }
            label_weighted(scene, Some(qc), Rect::new(16.0 + bw + 10.0, 45.0, 60.0, 18.0), &format!("{}/{}", q.current, q.target), 2, 12.0, pal.text_muted, TextAlign::Left, VerticalAlign::Center);
            if can_claim {
                let ctag = self.alloc_tag(AppAction::ClaimQuest(qi));
                scene.set_interactive(qc, ctag, true);
                theme::primary_cta(scene, Some(qc), Rect::new(cw - 90.0, 18.0, 76.0, 42.0), &format!("+{}", q.xp_reward), Some(NavIcon::Trophy), ctag, &pal, input);
            } else if q.claimed {
                draw_nav_icon(scene, Some(qc), Rect::new(cw - 44.0, 26.0, 26.0, 26.0), NavIcon::Check, pal.positive, 2.4);
            } else {
                label_weighted(scene, Some(qc), Rect::new(cw - 94.0, 12.0, 80.0, 24.0), &format!("+{} XP", q.xp_reward), 2, 12.5, pal.telemetry, TextAlign::Right, VerticalAlign::Center);
            }

            y += card_h + 12.0;
        }

        if shown == 0 {
            let empty = theme::card(
                scene,
                Some(parent),
                Rect::new(pad, y, cw, 76.0),
                CardTone::Surface,
                16.0,
                &pal,
            );
            label_weighted(
                scene,
                Some(empty),
                Rect::new(16.0, 0.0, cw - 32.0, 76.0),
                self.tr("No quests available in this category."),
                1,
                13.5,
                pal.text_muted,
                TextAlign::Center,
                VerticalAlign::Center,
            );
            y += 88.0;
        }

        y + 24.0
    }

    // ============================================================
    // 6. PROFILE TAB — Obsidian Volt Redesign
    // ============================================================

    pub(crate) fn build_profile_tab(
        &mut self,
        scene: &mut Scene,
        parent: ElementId,
        w: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) -> f32 {
        let pal = theme::palette(self.data.dark_mode);
        let tok = theme::style_tokens(self.data.dark_mode);
        let pad = 18.0;
        let cw = w - pad * 2.0;
        let mut y = 14.0;

        // 1. Hunter Identity Card (Tappable -> OpenPlayerProfile)
        let hero_h = 114.0;
        let hero = theme::card(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, hero_h),
            CardTone::Elevated,
            18.0,
            &pal,
        );
        let profile_tag = self.alloc_tag(AppAction::OpenPlayerProfile);
        scene.set_interactive(hero, profile_tag, true);
        if input.hovered == Some(profile_tag) || input.captured == Some(profile_tag) {
            scene.insert(
                Some(hero),
                Rect::new(0.0, 0.0, cw, hero_h),
                Primitive::Rect {
                    fill: Color::TRANSPARENT,
                    radius: 18.0,
                    border_color: Some(theme::with_alpha(pal.accent, 110)),
                    border_width: 1.0,
                },
            );
        }

        // Circular Rank Emblem (Obsidian Volt gold ring like variant_a.png)
        scene.insert(
            Some(hero),
            Rect::new(16.0, 16.0, 48.0, 48.0),
            Primitive::Circle {
                cx: 24.0,
                cy: 24.0,
                radius: 23.0,
                fill: theme::with_alpha(pal.accent, if pal.dark { 22 } else { 32 }),
                stroke: Some((pal.accent, 1.8)),
            },
        );
        label_weighted(
            scene,
            Some(hero),
            Rect::new(16.0, 16.0, 48.0, 48.0),
            self.rank_letter(),
            3,
            20.0,
            if pal.dark { pal.accent } else { pal.on_accent },
            TextAlign::Center,
            VerticalAlign::Center,
        );

        // Player Name & Title
        label_weighted(
            scene,
            Some(hero),
            Rect::new(76.0, 17.0, cw - 134.0, 22.0),
            self.tr("Hunter"),
            3,
            17.5,
            pal.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        label_weighted(
            scene,
            Some(hero),
            Rect::new(76.0, 41.0, cw - 134.0, 18.0),
            &format!(
                "{} {} · {}",
                if self.data.language == Language::Tamil { "லெவல்" } else { "Level" },
                self.data.player.level(),
                i18n::rank_title(self.data.language, self.data.player.rank_title())
            ),
            1,
            12.5,
            pal.text_muted,
            TextAlign::Left,
            VerticalAlign::Center,
        );

        // Subtle circular chevron button on right
        let chev_id = scene.insert(
            Some(hero),
            Rect::new(cw - 48.0, 24.0, 32.0, 32.0),
            Primitive::Rect {
                fill: pal.surface,
                radius: 16.0,
                border_color: Some(pal.border),
                border_width: 1.0,
            },
        );
        draw_nav_icon(
            scene,
            Some(chev_id),
            Rect::new(8.0, 8.0, 16.0, 16.0),
            NavIcon::ChevronRight,
            pal.text_muted,
            1.8,
        );

        // XP Progress Bar Row (matches variant_a.png)
        label_weighted(
            scene,
            Some(hero),
            Rect::new(16.0, 80.0, 26.0, 18.0),
            "XP",
            2,
            11.0,
            pal.text_muted,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        let xp_bar_w = (cw - 134.0).max(60.0);
        scene.insert(
            Some(hero),
            Rect::new(46.0, 86.0, xp_bar_w, 7.0),
            Primitive::Rect {
                fill: theme::with_alpha(pal.text_primary, if pal.dark { 20 } else { 16 }),
                radius: 3.5,
                border_color: None,
                border_width: 0.0,
            },
        );
        let xp_fill = (xp_bar_w * self.xp_progress.current.clamp(0.0, 1.0))
            .max(if self.xp_progress.current > 0.0 { 7.0 } else { 0.0 });
        if xp_fill > 0.0 {
            scene.insert(
                Some(hero),
                Rect::new(46.0, 86.0, xp_fill, 7.0),
                Primitive::Rect {
                    fill: pal.accent,
                    radius: 3.5,
                    border_color: None,
                    border_width: 0.0,
                },
            );
        }
        label_weighted(
            scene,
            Some(hero),
            Rect::new(cw - 82.0, 80.0, 66.0, 18.0),
            &format!("{}/500", self.data.player.xp % 500),
            2,
            11.5,
            pal.text_primary,
            TextAlign::Right,
            VerticalAlign::Center,
        );
        y += hero_h + 14.0;

        // 2. 3-up Quick Summary Stat Tiles
        let stat_gap = 10.0;
        let stat_w = (cw - stat_gap * 2.0) / 3.0;
        let workouts_s = format!("{}", self.data.player.total_workouts);
        let streak_s = format!("{}d", self.data.player.streak_days);
        let xp_s = format!("{}", self.data.player.xp);
        theme::stat_tile(
            scene,
            Some(parent),
            Rect::new(pad, y, stat_w, 66.0),
            self.tr("WORKOUTS"),
            &workouts_s,
            Some(pal.accent),
            &pal,
        );
        theme::stat_tile(
            scene,
            Some(parent),
            Rect::new(pad + stat_w + stat_gap, y, stat_w, 66.0),
            self.tr("STREAK"),
            &streak_s,
            Some(pal.positive),
            &pal,
        );
        theme::stat_tile(
            scene,
            Some(parent),
            Rect::new(pad + (stat_w + stat_gap) * 2.0, y, stat_w, 66.0),
            self.tr("TOTAL XP"),
            &xp_s,
            Some(pal.telemetry),
            &pal,
        );
        y += 80.0;

        // 3. Settings
        let rh = 56.0;
        let set = theme::card(scene, Some(parent), Rect::new(pad, y, cw, rh * 7.0), CardTone::Surface, 16.0, &pal);
        let rows = [
            (NavIcon::Moon, self.tr("Dark Mode")),
            (NavIcon::Barbell, self.tr("Weight unit")),
            (NavIcon::Library, self.tr("Language")),
            (NavIcon::Person, self.tr("Figure")),
            (NavIcon::Bulb, self.tr("Coach voice")),
            (NavIcon::Play, self.tr("Speaker")),
            (NavIcon::Info, self.tr("App tour")),
        ];
        for (i, (icon, label)) in rows.into_iter().enumerate() {
            let ry = i as f32 * rh;
            draw_nav_icon(scene, Some(set), Rect::new(16.0, ry + 18.0, 20.0, 20.0), icon, pal.accent_text(), 1.9);
            label_weighted(scene, Some(set), Rect::new(48.0, ry, cw - 210.0, rh), label, 2, 14.5, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
            if i > 0 {
                scene.insert(Some(set), Rect::new(48.0, ry, cw - 64.0, 1.0), Primitive::Rect { fill: pal.border, radius: 0.0, border_color: None, border_width: 0.0 });
            }
        }
        let switch_ox = ((pad + cw - 42.0) / self.last_screen_w.max(1.0)).clamp(0.08, 0.94);
        let switch_oy = ((self.safe_top + 54.0 + y + 28.0 - self.scroll.offset_y) / self.last_screen_h.max(1.0)).clamp(0.08, 0.94);
        let ttag = self.alloc_tag(AppAction::ToggleThemeAt(switch_ox, switch_oy));
        toggle(scene, Some(set), Rect::new(cw - 68.0, 14.0, 52.0, 28.0), self.data.dark_mode, &tok, ttag, input);
        let vtag = self.alloc_tag(AppAction::CameraVoice);
        toggle(scene, Some(set), Rect::new(cw - 68.0, rh * 4.0 + 14.0, 52.0, 28.0), self.data.voice_on, &tok, vtag, input);
        let siren = crate::voice::speaker(self.data.gender, self.data.voice) == "siren";
        let pairs: [(usize, [(&str, bool, AppAction); 2]); 4] = [
            (5, [("Siren", siren, AppAction::SetVoice(Gender::Female)), ("Archer", !siren, AppAction::SetVoice(Gender::Male))]),
            (1, [("kg", !self.data.use_lbs, AppAction::ToggleUnit), ("lb", self.data.use_lbs, AppAction::ToggleUnit)]),
            (
                2,
                [
                    ("English", self.data.language == Language::English, AppAction::SetLanguage(Language::English)),
                    ("தமிழ்", self.data.language == Language::Tamil, AppAction::SetLanguage(Language::Tamil)),
                ],
            ),
            (
                3,
                [
                    (i18n::gender_label(self.data.language, Gender::Male), self.data.gender == Gender::Male, AppAction::SelectGender(Gender::Male)),
                    (i18n::gender_label(self.data.language, Gender::Female), self.data.gender == Gender::Female, AppAction::SelectGender(Gender::Female)),
                ],
            ),
        ];
        for (row, opts) in pairs {
            for (i, (label, on, act)) in opts.into_iter().enumerate() {
                // the unit switch is a toggle, so the chosen side does nothing
                let tag = if on { WidgetTag(0) } else { self.alloc_tag(act) };
                theme::pill_chip(scene, Some(set), Rect::new(cw - 158.0 + i as f32 * 74.0, row as f32 * rh + 11.0, 68.0, 34.0), label, on, tag, &pal, input);
            }
        }
        let tour = self.alloc_tag(AppAction::OpenOnboarding);
        theme::icon_btn(scene, Some(set), Rect::new(cw - 56.0, rh * 6.0 + 9.0, 40.0, 38.0), NavIcon::Play, theme::Tone::Plain, tour, &pal, input);
        y += rh * 7.0 + 14.0;

        // Credits: folded until asked for
        let open = self.credits_open;
        let names_w = cw - 64.0;
        let bodies: Vec<(&str, &str, &str)> = CREDITS.to_vec();
        let lines = |t: &str, size: f32| (t.chars().count() as f32 * size * 0.53 / names_w).ceil().max(1.0);
        let body_h: f32 = if open { bodies.iter().map(|b| 22.0 + lines(b.1, 13.0) * 18.0 + 18.0 + 16.0).sum::<f32>() + 8.0 } else { 0.0 };
        let cc = theme::card(scene, Some(parent), Rect::new(pad, y, cw, rh + body_h), CardTone::Surface, 16.0, &pal);
        let ctag = self.alloc_tag(AppAction::ToggleCredits);
        let head = scene.insert(Some(cc), Rect::new(0.0, 0.0, cw, rh), Primitive::Rect { fill: Color::TRANSPARENT, radius: 16.0, border_color: None, border_width: 0.0 });
        scene.set_interactive(head, ctag, true);
        draw_nav_icon(scene, Some(head), Rect::new(16.0, 18.0, 20.0, 20.0), NavIcon::Info, pal.accent_text(), 1.9);
        label_weighted(scene, Some(head), Rect::new(48.0, 0.0, cw - 110.0, rh), self.tr("Credits"), 2, 14.5, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
        draw_nav_icon(scene, Some(head), Rect::new(cw - 40.0, 18.0, 20.0, 20.0), if open { NavIcon::Minus } else { NavIcon::ChevronDown }, pal.text_muted, 1.9);
        if open {
            let mut cy = rh + 2.0;
            for (name, what, licence) in bodies {
                label_weighted(scene, Some(cc), Rect::new(48.0, cy, names_w, 20.0), name, 3, 14.0, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
                cy += 22.0;
                cy += wrapped_text(scene, Some(cc), 48.0, cy, names_w, what, 0, 13.0, 18.0, pal.text_muted).max(18.0);
                label_weighted(scene, Some(cc), Rect::new(48.0, cy, names_w, 18.0), licence, 2, 12.0, pal.accent_text(), TextAlign::Left, VerticalAlign::Center);
                cy += 34.0;
            }
        }
        y += rh + body_h + 14.0;

        // 4. Default Rest Timer Card
        let rest_card = theme::card(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, 100.0),
            CardTone::Surface,
            16.0,
            &pal,
        );
        draw_nav_icon(
            scene,
            Some(rest_card),
            Rect::new(16.0, 16.0, 16.0, 16.0),
            NavIcon::Timer,
            if pal.dark { pal.accent } else { pal.text_primary },
            1.9,
        );
        label_weighted(
            scene,
            Some(rest_card),
            Rect::new(38.0, 14.0, cw - 110.0, 20.0),
            self.tr("Rest"),
            3,
            14.5,
            pal.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        let rest_opts: &[(u32, &str)] = &[
            (30, "30s"),
            (60, "60s"),
            (90, "90s"),
            (120, "120s"),
            (180, "180s"),
        ];
        let rchip_gap = 6.0;
        let rchip_w = (cw - 28.0 - rchip_gap * 4.0) / 5.0;
        for (ri, (sec, lbl)) in rest_opts.iter().enumerate() {
            let rtag = self.alloc_tag(AppAction::SetDefaultRestSec(*sec));
            let cx = 14.0 + ri as f32 * (rchip_w + rchip_gap);
            theme::pill_chip(
                scene,
                Some(rest_card),
                Rect::new(cx, 50.0, rchip_w, 34.0),
                lbl,
                self.data.default_rest_sec == *sec,
                rtag,
                &pal,
                input,
            );
        }
        y += 116.0;

        // 5. 1RM Calculator Card
        theme::section_header(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, 26.0),
            self.tr("1RM Calculator"),
            None,
            &pal,
            input,
        );
        self.draw_tooltip_btn(scene, Some(parent), pad + cw - 24.0, y + 2.0, TooltipId::OneRmCalc, &pal);
        y += 32.0;

        let epley = OneRepMaxCalculator::epley(self.calc_weight_kg, self.calc_reps);
        let calc_h = 212.0;
        let calc = theme::card(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, calc_h),
            CardTone::Surface,
            16.0,
            &pal,
        );

        let step_gap = 10.0;
        let step_w = (cw - 28.0 - step_gap) * 0.5;
        let unit_upper = self.weight_unit().to_uppercase();
        let dw = self.alloc_tag(AppAction::Dec1RmWeight);
        let iw = self.alloc_tag(AppAction::Inc1RmWeight);
        theme::compact_stepper(
            scene,
            Some(calc),
            Rect::new(14.0, 14.0, step_w, 46.0),
            &format!("{:.1}", self.display_weight(self.calc_weight_kg)),
            Some(&unit_upper),
            dw,
            iw,
            &pal,
            input,
        );

        let dr = self.alloc_tag(AppAction::Dec1RmReps);
        let ir = self.alloc_tag(AppAction::Inc1RmReps);
        theme::compact_stepper(
            scene,
            Some(calc),
            Rect::new(14.0 + step_w + step_gap, 14.0, step_w, 46.0),
            &format!("{}", self.calc_reps),
            Some("REPS"),
            dr,
            ir,
            &pal,
            input,
        );

        // Nested 1RM Highlight Box
        let well = theme::card(
            scene,
            Some(calc),
            Rect::new(14.0, 72.0, cw - 28.0, 76.0),
            CardTone::Nested,
            14.0,
            &pal,
        );
        label_weighted(
            scene,
            Some(well),
            Rect::new(10.0, 8.0, cw - 48.0, 14.0),
            self.tr("EST. 1RM"),
            2,
            9.5,
            pal.text_muted,
            TextAlign::Center,
            VerticalAlign::Center,
        );
        label_weighted(
            scene,
            Some(well),
            Rect::new(10.0, 28.0, cw - 48.0, 34.0),
            &format!("{:.1} {}", self.display_weight(epley), self.weight_unit()),
            3,
            25.0,
            if pal.dark { pal.accent } else { pal.on_accent },
            TextAlign::Center,
            VerticalAlign::Center,
        );

        // Percentage Breakdown Pills (90%, 80%, 70%)
        let pct_gap = 8.0;
        let pct_w = (cw - 28.0 - pct_gap * 2.0) / 3.0;
        for (pi, (label, mult)) in [("90%", 0.90f32), ("80%", 0.80f32), ("70%", 0.70f32)]
            .iter()
            .enumerate()
        {
            let px = 14.0 + pi as f32 * (pct_w + pct_gap);
            let pbox = theme::card(
                scene,
                Some(calc),
                Rect::new(px, 158.0, pct_w, 40.0),
                CardTone::Nested,
                12.0,
                &pal,
            );
            label_weighted(
                scene,
                Some(pbox),
                Rect::new(4.0, 5.0, pct_w - 8.0, 13.0),
                *label,
                2,
                9.5,
                pal.text_muted,
                TextAlign::Center,
                VerticalAlign::Center,
            );
            label_weighted(
                scene,
                Some(pbox),
                Rect::new(4.0, 19.0, pct_w - 8.0, 17.0),
                &format!(
                    "{:.1} {}",
                    self.display_weight(epley * *mult),
                    self.weight_unit()
                ),
                3,
                12.0,
                pal.text_primary,
                TextAlign::Center,
                VerticalAlign::Center,
            );
        }
        y += calc_h + 18.0;

        // 6. Personal Records Section
        if !self.data.prs.is_empty() {
            theme::section_header(
                scene,
                Some(parent),
                Rect::new(pad, y, cw, 26.0),
                self.tr("PERSONAL RECORDS"),
                None,
                &pal,
                input,
            );
            y += 32.0;

            for pr in &self.data.prs {
                let pr_h = 68.0;
                let pc = theme::card(
                    scene,
                    Some(parent),
                    Rect::new(pad, y, cw, pr_h),
                    CardTone::Surface,
                    16.0,
                    &pal,
                );
                let pill_w = 104.0;
                label_weighted(
                    scene,
                    Some(pc),
                    Rect::new(14.0, 12.0, cw - pill_w - 34.0, 21.0),
                    super::library::short_name(&pr.exercise_name),
                    3,
                    14.5,
                    pal.text_primary,
                    TextAlign::Left,
                    VerticalAlign::Center,
                );
                label_weighted(
                    scene,
                    Some(pc),
                    Rect::new(14.0, 36.0, cw - pill_w - 34.0, 18.0),
                    &format!("{:.1} {}", self.display_weight(pr.max_weight_kg), self.weight_unit()),
                    2,
                    12.0,
                    pal.text_muted,
                    TextAlign::Left,
                    VerticalAlign::Center,
                );

                // Est 1RM Emerald Pill
                let pr_pill = scene.insert(
                    Some(pc),
                    Rect::new(cw - pill_w - 14.0, 15.0, pill_w, 38.0),
                    Primitive::Rect {
                        fill: theme::with_alpha(pal.positive, if pal.dark { 24 } else { 18 }),
                        radius: 12.0,
                        border_color: Some(theme::with_alpha(pal.positive, 84)),
                        border_width: 1.0,
                    },
                );
                label_weighted(
                    scene,
                    Some(pr_pill),
                    Rect::new(4.0, 4.0, pill_w - 8.0, 12.0),
                    self.tr("EST 1RM"),
                    2,
                    8.5,
                    pal.positive,
                    TextAlign::Center,
                    VerticalAlign::Center,
                );
                label_weighted(
                    scene,
                    Some(pr_pill),
                    Rect::new(4.0, 17.0, pill_w - 8.0, 17.0),
                    &format!(
                        "{:.1} {}",
                        self.display_weight(pr.best_est_1rm_kg),
                        self.weight_unit()
                    ),
                    3,
                    12.5,
                    pal.positive,
                    TextAlign::Center,
                    VerticalAlign::Center,
                );
                y += pr_h + 10.0;
            }
        }

        y + 24.0
    }

    // ============================================================
    // 7. HUNTER PROFILE MODAL — Obsidian Volt Status Window
    // ============================================================

    pub(crate) fn build_player_profile(
        &mut self,
        scene: &mut Scene,
        parent: ElementId,
        w: f32,
        _tokens: &StyleTokens,
        input: &InteractionEngine,
    ) -> f32 {
        let pal = theme::palette(self.data.dark_mode);
        let pad = 18.0;
        let cw = w - pad * 2.0;
        let mut y = 14.0;

        // 1. Hunter Status Window Card (Obsidian Elevated + Cyan Telemetry)
        let hero_h = 212.0;
        let status_card = theme::card(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, hero_h),
            CardTone::Elevated,
            20.0,
            &pal,
        );
        scene.insert(
            Some(status_card),
            Rect::new(0.0, 0.0, cw, hero_h),
            Primitive::Rect {
                fill: Color::TRANSPARENT,
                radius: 20.0,
                border_color: Some(theme::with_alpha(
                    pal.telemetry,
                    if pal.dark { 86 } else { 104 },
                )),
                border_width: 1.0,
            },
        );
        scene.insert(
            Some(status_card),
            Rect::new((cw - 76.0) * 0.5, 0.0, 76.0, 3.0),
            Primitive::Rect {
                fill: pal.telemetry,
                radius: 1.5,
                border_color: None,
                border_width: 0.0,
            },
        );


        // Glowing Rank Emblem
        let badge_d = 90.0;
        let bx = (cw - badge_d) * 0.5;
        let by = 18.0;
        scene.insert(
            Some(status_card),
            Rect::new(bx, by, badge_d, badge_d),
            Primitive::Circle {
                cx: badge_d * 0.5,
                cy: badge_d * 0.5,
                radius: badge_d * 0.5,
                fill: theme::with_alpha(pal.telemetry, if pal.dark { 16 } else { 12 }),
                stroke: Some((theme::with_alpha(pal.telemetry, 64), 1.0)),
            },
        );
        scene.insert(
            Some(status_card),
            Rect::new(bx + 8.0, by + 8.0, badge_d - 16.0, badge_d - 16.0),
            Primitive::Circle {
                cx: (badge_d - 16.0) * 0.5,
                cy: (badge_d - 16.0) * 0.5,
                radius: (badge_d - 16.0) * 0.5 - 1.0,
                fill: theme::with_alpha(pal.telemetry, if pal.dark { 34 } else { 24 }),
                stroke: Some((pal.telemetry, 2.5)),
            },
        );
        label_weighted(
            scene,
            Some(status_card),
            Rect::new(bx, by, badge_d, badge_d),
            self.rank_letter(),
            3,
            38.0,
            pal.telemetry,
            TextAlign::Center,
            VerticalAlign::Center,
        );

        label_weighted(
            scene,
            Some(status_card),
            Rect::new(16.0, 114.0, cw - 32.0, 26.0),
            &format!(
                "{} {} · {}",
                if self.data.language == Language::Tamil { "லெவல்" } else { "Level" },
                self.data.player.level(),
                i18n::rank_title(self.data.language, self.data.player.rank_title())
            ),
            3,
            19.5,
            pal.text_primary,
            TextAlign::Center,
            VerticalAlign::Center,
        );

        // Nested XP Progress Well
        let xp_well = theme::card(
            scene,
            Some(status_card),
            Rect::new(16.0, 150.0, cw - 32.0, 48.0),
            CardTone::Nested,
            12.0,
            &pal,
        );
        let well_w = cw - 32.0;
        label_weighted(
            scene,
            Some(xp_well),
            Rect::new(12.0, 8.0, 120.0, 14.0),
            "XP",
            2,
            9.5,
            pal.telemetry,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        label_weighted(
            scene,
            Some(xp_well),
            Rect::new(well_w - 112.0, 8.0, 100.0, 14.0),
            &format!("{}/500 XP", self.data.player.xp % 500),
            2,
            11.0,
            pal.text_primary,
            TextAlign::Right,
            VerticalAlign::Center,
        );
        let xbar_w = well_w - 24.0;
        scene.insert(
            Some(xp_well),
            Rect::new(12.0, 29.0, xbar_w, 8.0),
            Primitive::Rect {
                fill: theme::with_alpha(pal.text_primary, if pal.dark { 20 } else { 16 }),
                radius: 4.0,
                border_color: None,
                border_width: 0.0,
            },
        );
        let xfill_w = (xbar_w * self.xp_progress.current.clamp(0.0, 1.0))
            .max(if self.xp_progress.current > 0.0 { 8.0 } else { 0.0 });
        if xfill_w > 0.0 {
            scene.insert(
                Some(xp_well),
                Rect::new(12.0, 29.0, xfill_w, 8.0),
                Primitive::Rect {
                    fill: pal.telemetry,
                    radius: 4.0,
                    border_color: None,
                    border_width: 0.0,
                },
            );
        }
        y += hero_h + 14.0;

        let bw = (cw - 12.0) * 0.5;
        let bh = 74.0;
        let vol_disp = self.display_weight(self.data.player.total_volume_kg);
        let vol_str = if !self.data.use_lbs && self.data.player.total_volume_kg >= 1000.0 {
            format!("{:.1}t", self.data.player.total_volume_kg / 1000.0)
        } else if vol_disp >= 1000.0 {
            format!("{:.1}k {}", vol_disp / 1000.0, self.weight_unit())
        } else {
            format!("{:.0} {}", vol_disp, self.weight_unit())
        };
        let streak_str = format!(
            "{} {}",
            self.data.player.streak_days,
            if self.data.player.streak_days == 1 {
                "day"
            } else {
                "days"
            }
        );
        let tiles = [
            (
                self.tr("WORKOUTS"),
                format!("{}", self.data.player.total_workouts),
                pal.telemetry,
            ),
            (
                self.tr("TOTAL SETS"),
                format!("{}", self.data.player.total_sets),
                pal.positive,
            ),
            (self.tr("TOTAL VOLUME"), vol_str, pal.accent),
            (self.tr("STREAK"), streak_str, pal.warning),
        ];
        for (i, (lbl, val, bar_col)) in tiles.iter().enumerate() {
            let tx = pad + (i % 2) as f32 * (bw + 12.0);
            let ty = y + (i / 2) as f32 * (bh + 12.0);
            theme::stat_tile(
                scene,
                Some(parent),
                Rect::new(tx, ty, bw, bh),
                lbl,
                val.as_str(),
                Some(*bar_col),
                &pal,
            );
        }
        y += bh * 2.0 + 28.0;

        // 3. Milestones & Achievement Progress Cards
        theme::section_header(
            scene,
            Some(parent),
            Rect::new(pad, y, cw, 26.0),
            self.tr("MILESTONES"),
            None,
            &pal,
            input,
        );
        y += 32.0;

        let claimed_q = self.data.quests.iter().filter(|q| q.claimed).count() as u32;
        let total_q = (self.data.quests.len() as u32).max(1);
        let milestones = [
            (
                self.tr("Iron Consistency"),
                self.tr("Complete 10 logged workouts"),
                self.data.player.total_workouts.min(10),
                10u32,
                pal.telemetry,
            ),
            (
                self.tr("Volume Vanguard"),
                self.tr("Lift 50,000 kg cumulative volume"),
                (self.data.player.total_volume_kg.max(0.0) as u32).min(50_000),
                50_000u32,
                pal.accent,
            ),
            (
                self.tr("Quest Hunter"),
                self.tr("Claim all active hunter quests"),
                claimed_q.min(total_q),
                total_q,
                pal.positive,
            ),
        ];

        for (title, subtitle, cur, tgt, accent) in milestones {
            let done = cur >= tgt;
            let pct = (cur as f32 / tgt.max(1) as f32).clamp(0.0, 1.0);
            let mh = 76.0;
            let mc = theme::card(
                scene,
                Some(parent),
                Rect::new(pad, y, cw, mh),
                CardTone::Surface,
                16.0,
                &pal,
            );

            label_weighted(
                scene,
                Some(mc),
                Rect::new(14.0, 12.0, cw - 110.0, 19.0),
                title,
                3,
                14.0,
                pal.text_primary,
                TextAlign::Left,
                VerticalAlign::Center,
            );
            label_weighted(
                scene,
                Some(mc),
                Rect::new(14.0, 32.0, cw - 110.0, 16.0),
                subtitle,
                1,
                11.5,
                pal.text_muted,
                TextAlign::Left,
                VerticalAlign::Center,
            );

            if done {
                let badge = scene.insert(
                    Some(mc),
                    Rect::new(cw - 76.0, 14.0, 62.0, 22.0),
                    Primitive::Rect {
                        fill: theme::with_alpha(pal.positive, if pal.dark { 24 } else { 18 }),
                        radius: 11.0,
                        border_color: Some(theme::with_alpha(pal.positive, 84)),
                        border_width: 1.0,
                    },
                );
                label_weighted(
                    scene,
                    Some(badge),
                    Rect::new(0.0, 0.0, 62.0, 22.0),
                    self.tr("DONE"),
                    2,
                    10.0,
                    pal.positive,
                    TextAlign::Center,
                    VerticalAlign::Center,
                );
            } else {
                label_weighted(
                    scene,
                    Some(mc),
                    Rect::new(cw - 102.0, 14.0, 88.0, 20.0),
                    &format!("{}%", (pct * 100.0).round() as u32),
                    2,
                    12.0,
                    pal.text_muted,
                    TextAlign::Right,
                    VerticalAlign::Center,
                );
            }

            let mbar_w = cw - 28.0;
            scene.insert(
                Some(mc),
                Rect::new(14.0, 56.0, mbar_w, 6.0),
                Primitive::Rect {
                    fill: theme::with_alpha(pal.text_primary, if pal.dark { 18 } else { 15 }),
                    radius: 3.0,
                    border_color: None,
                    border_width: 0.0,
                },
            );
            let mfill_w = (mbar_w * pct).max(if pct > 0.0 { 6.0 } else { 0.0 });
            if mfill_w > 0.0 {
                scene.insert(
                    Some(mc),
                    Rect::new(14.0, 56.0, mfill_w, 6.0),
                    Primitive::Rect {
                        fill: if done { pal.positive } else { accent },
                        radius: 3.0,
                        border_color: None,
                        border_width: 0.0,
                    },
                );
            }
            y += mh + 10.0;
        }

        y + 24.0
    }
}
