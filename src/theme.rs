//! Repp Consumer Design System — "Obsidian Volt" (with full Dark & Light modes).
//!
//! Selected from 2x HiDPI design variant exploration (`Obsidian Volt` vs `Titanium Amber`
//! vs `Monarch Kinetic`), combining Obsidian Volt's crisp athletic carbon surfaces and `#FACC15`
//! primary volt accent with Titanium Amber's emerald positive telemetry (`#10B981`) and
//! Monarch Kinetic's disciplined cyan Hunter XP telemetry (`#22D3EE`).

use min_engine::input::InteractionEngine;
use min_engine::scene::{
    Background, Color, ElementId, LiquidGlassSpec, Primitive, Rect, Scene, SurfaceMaterial,
    TextAlign, VerticalAlign, WidgetTag,
};
use min_ui_ux::widgets::{draw_nav_icon, label_weighted, NavIcon};
use min_ui_ux::{StyleId, StylePack, StyleTokens, ThemeMode};

/// Returns `c` with its alpha channel replaced by `a`.
#[inline]
pub const fn with_alpha(c: Color, a: u8) -> Color {
    Color::rgba(c.r, c.g, c.b, a)
}

#[inline]
fn blend_tint(base: Color, tint: Color, amount: f32) -> Color {
    let t = amount.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color::rgba(
        (base.r as f32 * inv + tint.r as f32 * t).round() as u8,
        (base.g as f32 * inv + tint.g as f32 * t).round() as u8,
        (base.b as f32 * inv + tint.b as f32 * t).round() as u8,
        base.a,
    )
}

/// Complete semantic color and geometry token set for Repp's Obsidian Volt design system.
#[derive(Debug, Clone, Copy)]
pub struct ReppPalette {
    pub dark: bool,
    pub canvas: Color,
    pub surface: Color,
    pub surface_elevated: Color,
    pub surface_nested: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub telemetry: Color,
    pub positive: Color,
    pub warning: Color,
    pub danger_fill: Color,
    pub danger_text: Color,
    pub danger_border: Color,
    pub text_primary: Color,
    pub text_muted: Color,
    pub text_subtle: Color,
    pub border: Color,
    pub border_strong: Color,
    pub top_highlight: Color,
    pub glass_fill: Color,
    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,
}

/// Returns the Repp Obsidian Volt palette for either dark or light mode.
pub fn palette(dark: bool) -> ReppPalette {
    if dark {
        ReppPalette {
            dark: true,
            canvas: Color::rgb(9, 11, 15),           // #090B0F Deep Obsidian
            surface: Color::rgb(18, 22, 31),         // #12161F Carbon Surface
            surface_elevated: Color::rgb(26, 32, 46),// #1A202E Elevated Carbon
            surface_nested: Color::rgb(13, 16, 23),  // #0D1017 Nested Well
            accent: Color::rgb(250, 204, 21),        // #FACC15 Athletic Volt
            on_accent: Color::rgb(9, 11, 15),        // #090B0F High-Contrast Ink
            telemetry: Color::rgb(34, 211, 238),     // #22D3EE Hunter XP / System Telemetry
            positive: Color::rgb(16, 185, 129),      // #10B981 Emerald Positive / PR
            warning: Color::rgb(245, 158, 11),       // #F59E0B Warm Amber
            danger_fill: Color::rgba(239, 68, 68, 41), // rgba(239,68,68,0.16)
            danger_text: Color::rgb(248, 113, 113),  // #F87171
            danger_border: Color::rgba(239, 68, 68, 78),
            text_primary: Color::rgb(248, 250, 252), // #F8FAFC
            text_muted: Color::rgb(139, 149, 167),   // #8B95A7
            text_subtle: Color::rgb(94, 104, 122),   // #5E687A
            border: Color::rgba(255, 255, 255, 23),  // rgba(255,255,255,0.09)
            border_strong: Color::rgba(255, 255, 255, 38),
            top_highlight: Color::rgba(255, 255, 255, 18),
            glass_fill: Color::rgba(18, 22, 31, 204),
            radius_sm: 10.0,
            radius_md: 14.0,
            radius_lg: 18.0,
        }
    } else {
        ReppPalette {
            dark: false,
            canvas: Color::rgb(245, 247, 250),         // #F5F7FA Crisp Alabaster
            surface: Color::rgb(255, 255, 255),        // #FFFFFF Pure Card
            surface_elevated: Color::rgb(238, 242, 247), // #EEF2F7 Tonal Surface
            surface_nested: Color::rgb(243, 246, 250), // #F3F6FA Subtle Well
            accent: Color::rgb(250, 204, 21),          // #FACC15 Athletic Volt
            on_accent: Color::rgb(15, 23, 42),         // #0F172A Slate Ink
            telemetry: Color::rgb(2, 132, 199),        // #0284C7 Crisp Sky Telemetry
            positive: Color::rgb(5, 150, 105),         // #059669 Deep Emerald
            warning: Color::rgb(217, 119, 6),          // #D97706 Deep Amber
            danger_fill: Color::rgba(239, 68, 68, 28), // Soft Red Tint
            danger_text: Color::rgb(220, 38, 38),      // #DC2626
            danger_border: Color::rgba(220, 38, 38, 64),
            text_primary: Color::rgb(15, 23, 42),      // #0F172A
            text_muted: Color::rgb(100, 116, 139),     // #64748B
            text_subtle: Color::rgb(148, 163, 184),    // #94A3B8
            border: Color::rgba(15, 23, 42, 20),       // rgba(15,23,42,0.08)
            border_strong: Color::rgba(15, 23, 42, 36),
            top_highlight: Color::rgba(255, 255, 255, 180),
            glass_fill: Color::rgba(255, 255, 255, 212),
            radius_sm: 10.0,
            radius_md: 14.0,
            radius_lg: 18.0,
        }
    }
}

/// Builds Min UI SDK `StyleTokens` synchronized with `palette(dark)`.
impl ReppPalette {
    /// Accent that stays readable as text on both themes.
    pub fn accent_text(&self) -> Color {
        if self.dark {
            self.accent
        } else {
            Color::rgb(146, 104, 0)
        }
    }
}

pub fn style_tokens(dark: bool) -> StyleTokens {
    let p = palette(dark);
    StyleTokens {
        style_id: StyleId::LiquidGlass,
        mode: if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        canvas_bg: Background::Solid(p.canvas),
        surface_material: SurfaceMaterial::Flat { fill: p.surface },
        elevated_material: SurfaceMaterial::Flat {
            fill: p.surface_elevated,
        },
        accent_material: SurfaceMaterial::Flat { fill: p.accent },
        accent: p.accent,
        accent_text: p.on_accent,
        secondary_fill: if dark {
            Color::rgba(255, 255, 255, 14)
        } else {
            Color::rgba(15, 23, 42, 10)
        },
        text_primary: p.text_primary,
        text_muted: p.text_muted,
        border: p.border,
        border_width: 1.0,
        radius_sm: p.radius_sm,
        radius_md: p.radius_md,
        radius_lg: p.radius_lg,
        space_sm: 8.0,
        space_md: 14.0,
        space_lg: 20.0,
        font_body: 14.0,
        font_title: 17.0,
        font_hero: 24.0,
        glass_spec: LiquidGlassSpec::default(),
    }
}

/// Right-side compact action rendered inside `top_bar`.
#[derive(Debug, Clone, Copy)]
pub enum TopBarAction<'a> {
    /// Circular 36x36 glass/tonal icon button.
    Icon {
        icon: NavIcon,
        tag: WidgetTag,
        tint: Option<Color>,
    },
    /// Compact pill badge button with optional leading icon (e.g. streak or "+ New").
    Pill {
        label: &'a str,
        icon: Option<NavIcon>,
        tag: WidgetTag,
        tint: Option<Color>,
    },
}

/// Surface depth & tint variant for `card`.
#[derive(Debug, Clone, Copy)]
pub enum CardTone {
    /// Default carbon (dark) / pure white (light) card.
    Surface,
    /// Raised secondary surface for active controls or highlighted blocks.
    Elevated,
    /// Recessed nested surface for grouped lists or input wells inside a card.
    Nested,
    /// Subtle tinted surface with a matching hairline border.
    AccentTint(Color),
}

fn draw_chevron_left(
    scene: &mut Scene,
    parent: Option<ElementId>,
    bounds: Rect,
    color: Color,
    stroke: f32,
) {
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
            stroke: Some((color, stroke)),
        },
    );
}

/// Sleek editorial top bar with translucent backdrop, optional circular back chevron button,
/// crisp AnbuFont display title + optional subtitle, and up to 2 right-side compact actions.
#[allow(clippy::too_many_arguments)]
pub fn top_bar(
    scene: &mut Scene,
    parent: Option<ElementId>,
    bounds: Rect,
    title: &str,
    subtitle: Option<&str>,
    back_tag: Option<WidgetTag>,
    actions: &[TopBarAction<'_>],
    palette: &ReppPalette,
    input: &InteractionEngine,
) -> ElementId {
    // Seamless flush top header — blends directly into the page canvas without a floating slab
    let root = scene.insert(parent, bounds, Primitive::None);
    let pad_x = 18.0f32;
    let btn_size = 36.0f32;
    let btn_y = ((bounds.h - btn_size) * 0.5).max(4.0);

    // Optional circular back chevron button (no boxed "< Back" chrome)
    let mut left_x = pad_x;
    if let Some(tag) = back_tag {
        let hovered = input.hovered == Some(tag);
        let pressed = input.captured == Some(tag);
        let fill = if pressed {
            blend_tint(palette.surface_elevated, palette.accent, 0.14)
        } else if hovered {
            blend_tint(palette.surface_elevated, palette.text_primary, 0.08)
        } else {
            palette.surface_elevated
        };
        let back_id = scene.insert(
            Some(root),
            Rect::new(pad_x, btn_y, btn_size, btn_size),
            Primitive::Rect {
                fill,
                radius: btn_size * 0.5,
                border_color: Some(palette.border_strong),
                border_width: 1.0,
            },
        );
        scene.set_interactive(back_id, tag, true);
        draw_chevron_left(
            scene,
            Some(back_id),
            Rect::new(9.0, 9.0, 18.0, 18.0),
            palette.text_primary,
            2.0,
        );
        left_x = pad_x + btn_size + 12.0;
    }

    // Right-side compact actions (capped at 2)
    let mut right_x = bounds.w - pad_x;
    for action in actions.iter().take(2).rev() {
        match *action {
            TopBarAction::Icon { icon, tag, tint } => {
                let x = right_x - btn_size;
                let hovered = input.hovered == Some(tag);
                let pressed = input.captured == Some(tag);
                let (base_fill, bdr, icon_color) = if let Some(t) = tint {
                    (with_alpha(t, 28), with_alpha(t, 76), t)
                } else {
                    (
                        palette.surface_elevated,
                        palette.border_strong,
                        palette.text_primary,
                    )
                };
                let fill = if pressed {
                    blend_tint(base_fill, palette.text_primary, 0.14)
                } else if hovered {
                    blend_tint(base_fill, palette.text_primary, 0.07)
                } else {
                    base_fill
                };
                let id = scene.insert(
                    Some(root),
                    Rect::new(x, btn_y, btn_size, btn_size),
                    Primitive::Rect {
                        fill,
                        radius: btn_size * 0.5,
                        border_color: Some(bdr),
                        border_width: 1.0,
                    },
                );
                scene.set_interactive(id, tag, true);
                draw_nav_icon(
                    scene,
                    Some(id),
                    Rect::new(9.0, 9.0, 18.0, 18.0),
                    icon,
                    icon_color,
                    1.9,
                );
                right_x = x - 8.0;
            }
            TopBarAction::Pill {
                label,
                icon,
                tag,
                tint,
            } => {
                let text_w = (label.chars().count() as f32 * 7.6).max(22.0);
                let icon_extra = if icon.is_some() { 20.0 } else { 0.0 };
                let pill_w = (text_w + icon_extra + 24.0).clamp(54.0, 132.0);
                let x = right_x - pill_w;
                let hovered = input.hovered == Some(tag);
                let pressed = input.captured == Some(tag);
                let (base_fill, bdr, fg) = if let Some(t) = tint {
                    (with_alpha(t, 28), with_alpha(t, 76), t)
                } else {
                    (
                        palette.surface_elevated,
                        palette.border_strong,
                        palette.text_primary,
                    )
                };
                let fill = if pressed {
                    blend_tint(base_fill, palette.text_primary, 0.14)
                } else if hovered {
                    blend_tint(base_fill, palette.text_primary, 0.07)
                } else {
                    base_fill
                };
                let id = scene.insert(
                    Some(root),
                    Rect::new(x, btn_y, pill_w, btn_size),
                    Primitive::Rect {
                        fill,
                        radius: btn_size * 0.5,
                        border_color: Some(bdr),
                        border_width: 1.0,
                    },
                );
                scene.set_interactive(id, tag, true);
                if let Some(ic) = icon {
                    draw_nav_icon(
                        scene,
                        Some(id),
                        Rect::new(11.0, (btn_size - 16.0) * 0.5, 16.0, 16.0),
                        ic,
                        fg,
                        1.8,
                    );
                    label_weighted(
                        scene,
                        Some(id),
                        Rect::new(30.0, 0.0, pill_w - 38.0, btn_size),
                        label,
                        2,
                        12.5,
                        fg,
                        TextAlign::Left,
                        VerticalAlign::Center,
                    );
                } else {
                    label_weighted(
                        scene,
                        Some(id),
                        Rect::new(8.0, 0.0, pill_w - 16.0, btn_size),
                        label,
                        2,
                        12.5,
                        fg,
                        TextAlign::Center,
                        VerticalAlign::Center,
                    );
                }
                right_x = x - 8.0;
            }
        }
    }

    let title_w = (right_x - left_x).max(60.0);
    if let Some(sub) = subtitle {
        let title_size = if back_tag.is_some() { 20.0 } else { 23.0 };
        let top_pad = ((bounds.h - 42.0) * 0.5).max(4.0);
        label_weighted(
            scene,
            Some(root),
            Rect::new(left_x, top_pad, title_w, 26.0),
            title,
            3,
            title_size,
            palette.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );
        label_weighted(
            scene,
            Some(root),
            Rect::new(left_x, top_pad + 25.0, title_w, 16.0),
            sub,
            1,
            11.5,
            palette.text_muted,
            TextAlign::Left,
            VerticalAlign::Center,
        );
    } else {
        let title_size = if back_tag.is_some() { 20.0 } else { 24.0 };
        label_weighted(
            scene,
            Some(root),
            Rect::new(left_x, 0.0, title_w, bounds.h),
            title,
            3,
            title_size,
            palette.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );
    }

    root
}

/// Refined surface card with crisp 1px hairline border, subtle top-edge specular highlight,
/// and generous corner radius (`16.0`–`20.0`).
/// Corner of every button: large and continuous, never a circle or a plain rectangle.
pub fn button_radius(w: f32, h: f32) -> f32 {
    w.min(h) * 0.458
}
/// Gives everything that can be pressed the same squircle shape.
pub fn squircle_buttons(scene: &mut Scene) {
    for e in scene.elements_mut() {
        // the filled pill of the open tab lies inside its button and has no tag of its own
        if let (None, Primitive::Surface { radius, .. }) = (e.tag, &mut e.primitive) {
            let side = e.bounds.w.min(e.bounds.h);
            if (40.0..=60.0).contains(&side) && *radius >= side * 0.49 {
                *radius = button_radius(e.bounds.w, e.bounds.h);
            }
        }
        let (w, h) = (e.bounds.w, e.bounds.h);
        // cards and panels keep their own corners; the on/off switch (52 x 28) is not a button
        if e.tag.is_none() || w.min(h) > 66.0 || w.min(h) < 20.0 || (w == 52.0 && h == 28.0) {
            continue;
        }
        let r = button_radius(w, h);
        match &mut e.primitive {
            Primitive::Rect { radius, .. } | Primitive::Surface { radius, .. } => *radius = r,
            Primitive::Circle { fill, stroke, .. } => {
                let (fill, stroke) = (*fill, *stroke);
                e.primitive = Primitive::Rect { fill, radius: r, border_color: stroke.map(|s| s.0), border_width: stroke.map_or(0.0, |s| s.1) };
            }
            _ => {}
        }
    }
}

/// Min's liquid glass, tuned for small text on top: clear enough to show the light behind the
/// page, dark (or bright) enough to read.
pub fn glass_spec(dark: bool) -> LiquidGlassSpec {
    let base = StylePack::for_style(StyleId::LiquidGlass, if dark { ThemeMode::Dark } else { ThemeMode::Light })
        .glass_spec
        // only soft light lies behind a card, so blur, colour fringes and a shadow would cost time and show nothing
        .blur(0.0)
        .dispersion(0.0)
        .shadow(0.0);
    if dark {
        base.tint(Color::rgb(30, 38, 58)).tint_opacity(0.40)
    } else {
        base.tint(Color::WHITE).tint_opacity(0.55)
    }
}
/// A pane of glass; `ring` colours its rim.
pub fn glass(scene: &mut Scene, parent: Option<ElementId>, bounds: Rect, radius: f32, ring: Option<Color>, palette: &ReppPalette) -> ElementId {
    scene.insert(
        parent,
        bounds,
        Primitive::Surface {
            radius,
            material: SurfaceMaterial::LiquidGlass(glass_spec(palette.dark)),
            border_color: Some(ring.map_or(palette.border_strong, |c| with_alpha(c, 120))),
            border_width: 1.0,
        },
    )
}

pub fn card(
    scene: &mut Scene,
    parent: Option<ElementId>,
    bounds: Rect,
    tone: CardTone,
    radius: f32,
    palette: &ReppPalette,
) -> ElementId {
    let r = radius.clamp(12.0, 24.0);
    let (fill, border) = match tone {
        CardTone::Surface => (palette.surface, palette.border),
        CardTone::Elevated => (palette.surface_elevated, palette.border_strong),
        CardTone::Nested => (palette.surface_nested, palette.border),
        CardTone::AccentTint(c) => (
            blend_tint(palette.surface, c, if palette.dark { 0.10 } else { 0.08 }),
            with_alpha(c, if palette.dark { 72 } else { 96 }),
        ),
    };

    let id = match tone {
        CardTone::Surface | CardTone::Elevated => glass(scene, parent, bounds, r, None, palette),
        _ => scene.insert(parent, bounds, Primitive::Rect { fill, radius: r, border_color: Some(border), border_width: 1.0 }),
    };

    // Subtle 1px specular top-edge highlight on primary/elevated cards
    if !matches!(tone, CardTone::Nested) && bounds.w > r * 2.0 + 8.0 {
        scene.insert(
            Some(id),
            Rect::new(r, 0.5, bounds.w - r * 2.0, 1.0),
            Primitive::Rect {
                fill: palette.top_highlight,
                radius: 0.5,
                border_color: None,
                border_width: 0.0,
            },
        );
    }

    id
}

/// Consumer-grade primary action button in Athletic Volt with bold AnbuFont and hover/press feedback.
#[allow(clippy::too_many_arguments)]
pub fn primary_cta(
    scene: &mut Scene,
    parent: Option<ElementId>,
    bounds: Rect,
    label: &str,
    icon: Option<NavIcon>,
    tag: WidgetTag,
    palette: &ReppPalette,
    input: &InteractionEngine,
) -> ElementId {
    let hovered = input.hovered == Some(tag);
    let pressed = input.captured == Some(tag);
    let fill = if pressed {
        blend_tint(palette.accent, palette.on_accent, 0.16)
    } else if hovered {
        blend_tint(palette.accent, Color::WHITE, 0.10)
    } else {
        palette.accent
    };
    let radius = (bounds.h * 0.32).clamp(12.0, 16.0);
    let id = scene.insert(
        parent,
        bounds,
        Primitive::Rect {
            fill,
            radius,
            border_color: Some(with_alpha(Color::WHITE, if palette.dark { 42 } else { 20 })),
            border_width: 1.0,
        },
    );
    scene.set_interactive(id, tag, true);

    if let Some(ic) = icon {
        let icon_sz = 18.0f32;
        let approx_w = (label.chars().count() as f32 * 8.2).min(bounds.w - 48.0);
        let group_w = icon_sz + 8.0 + approx_w;
        let start_x = ((bounds.w - group_w) * 0.5).max(14.0);
        draw_nav_icon(
            scene,
            Some(id),
            Rect::new(start_x, (bounds.h - icon_sz) * 0.5, icon_sz, icon_sz),
            ic,
            palette.on_accent,
            2.1,
        );
        label_weighted(
            scene,
            Some(id),
            Rect::new(
                start_x + icon_sz + 8.0,
                0.0,
                (bounds.w - start_x - icon_sz - 16.0).max(40.0),
                bounds.h,
            ),
            label,
            3,
            14.5,
            palette.on_accent,
            TextAlign::Left,
            VerticalAlign::Center,
        );
    } else {
        label_weighted(
            scene,
            Some(id),
            Rect::new(12.0, 0.0, (bounds.w - 24.0).max(20.0), bounds.h),
            label,
            3,
            14.5,
            palette.on_accent,
            TextAlign::Center,
            VerticalAlign::Center,
        );
    }

    id
}

/// Look of an icon button.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Accent,
    Danger,
    /// Over pictures.
    Glass,
    /// Glass without the icon, for a short text drawn by the caller.
    Empty,
}

pub fn glass_ink(palette: &ReppPalette) -> Color {
    if palette.dark {
        Color::rgb(236, 240, 248)
    } else {
        Color::rgb(40, 48, 64)
    }
}

/// Square or round button that shows only an icon.
#[allow(clippy::too_many_arguments)]
pub fn icon_btn(scene: &mut Scene, parent: Option<ElementId>, bounds: Rect, icon: NavIcon, tone: Tone, tag: WidgetTag, palette: &ReppPalette, input: &InteractionEngine) -> ElementId {
    let (fill, border, ink) = match tone {
        Tone::Plain => (palette.surface_elevated, palette.border_strong, palette.text_primary),
        Tone::Accent => (palette.accent, palette.accent, palette.on_accent),
        Tone::Danger => (palette.danger_fill, palette.danger_border, palette.danger_text),
        Tone::Glass | Tone::Empty => (if palette.dark { Color::rgba(16, 20, 30, 200) } else { Color::rgba(255, 255, 255, 214) }, with_alpha(palette.text_primary, 40), glass_ink(palette)),
    };
    let fill = if input.captured == Some(tag) {
        blend_tint(fill, palette.text_primary, 0.18)
    } else if input.hovered == Some(tag) {
        blend_tint(fill, palette.text_primary, 0.08)
    } else {
        fill
    };
    let round = matches!(tone, Tone::Glass | Tone::Empty);
    let radius = if round { bounds.h * 0.5 } else { (bounds.h * 0.30).clamp(10.0, 14.0) };
    let rest = input.captured != Some(tag) && input.hovered != Some(tag);
    let id = if rest && matches!(tone, Tone::Plain | Tone::Glass | Tone::Empty) {
        glass(scene, parent, bounds, radius, None, palette)
    } else {
        scene.insert(parent, bounds, Primitive::Rect { fill, radius, border_color: Some(border), border_width: 1.0 })
    };
    scene.set_interactive(id, tag, true);
    if tone != Tone::Empty {
        let s = (bounds.h.min(bounds.w) * 0.50).clamp(16.0, 24.0);
        draw_nav_icon(scene, Some(id), Rect::new((bounds.w - s) * 0.5, (bounds.h - s) * 0.5, s, s), icon, ink, 2.0);
    }
    id
}

/// Sleek tonal secondary button with crisp hairline border and subtle press/hover states.
#[allow(clippy::too_many_arguments)]
pub fn secondary_btn(
    scene: &mut Scene,
    parent: Option<ElementId>,
    bounds: Rect,
    label: &str,
    icon: Option<NavIcon>,
    tag: WidgetTag,
    palette: &ReppPalette,
    input: &InteractionEngine,
) -> ElementId {
    let hovered = input.hovered == Some(tag);
    let pressed = input.captured == Some(tag);
    let fill = if pressed {
        blend_tint(palette.surface_elevated, palette.text_primary, 0.14)
    } else if hovered {
        blend_tint(palette.surface_elevated, palette.text_primary, 0.07)
    } else {
        palette.surface_elevated
    };
    let radius = (bounds.h * 0.30).clamp(11.0, 14.0);
    let id = scene.insert(
        parent,
        bounds,
        Primitive::Rect {
            fill,
            radius,
            border_color: Some(palette.border_strong),
            border_width: 1.0,
        },
    );
    scene.set_interactive(id, tag, true);

    if let Some(ic) = icon {
        let icon_sz = if label.is_empty() { 20.0f32 } else { 16.0 };
        let approx_w = (label.chars().count() as f32 * 7.6).min(bounds.w - 40.0);
        let group_w = if label.is_empty() { icon_sz } else { icon_sz + 7.0 + approx_w };
        let start_x = ((bounds.w - group_w) * 0.5).max(12.0);
        draw_nav_icon(
            scene,
            Some(id),
            Rect::new(start_x, (bounds.h - icon_sz) * 0.5, icon_sz, icon_sz),
            ic,
            palette.text_primary,
            1.9,
        );
        label_weighted(
            scene,
            Some(id),
            Rect::new(
                start_x + icon_sz + 7.0,
                0.0,
                (bounds.w - start_x - icon_sz - 14.0).max(32.0),
                bounds.h,
            ),
            label,
            2,
            13.5,
            palette.text_primary,
            TextAlign::Left,
            VerticalAlign::Center,
        );
    } else {
        label_weighted(
            scene,
            Some(id),
            Rect::new(10.0, 0.0, (bounds.w - 20.0).max(20.0), bounds.h),
            label,
            2,
            13.5,
            palette.text_primary,
            TextAlign::Center,
            VerticalAlign::Center,
        );
    }

    id
}

/// Refined tinted-red destructive button (`rgba(239,68,68,0.16)` fill + `#F87171` text + subtle red border).
pub fn destructive_btn(
    scene: &mut Scene,
    parent: Option<ElementId>,
    bounds: Rect,
    label: &str,
    tag: WidgetTag,
    palette: &ReppPalette,
    input: &InteractionEngine,
) -> ElementId {
    let hovered = input.hovered == Some(tag);
    let pressed = input.captured == Some(tag);
    let fill = if pressed {
        with_alpha(Color::rgb(239, 68, 68), 68)
    } else if hovered {
        with_alpha(Color::rgb(239, 68, 68), 54)
    } else {
        palette.danger_fill
    };
    let radius = (bounds.h * 0.30).clamp(9.0, 14.0);
    let id = scene.insert(
        parent,
        bounds,
        Primitive::Rect {
            fill,
            radius,
            border_color: Some(palette.danger_border),
            border_width: 1.0,
        },
    );
    scene.set_interactive(id, tag, true);

    let font_size = if bounds.h <= 30.0 { 11.5 } else { 13.5 };
    label_weighted(
        scene,
        Some(id),
        Rect::new(8.0, 0.0, (bounds.w - 16.0).max(20.0), bounds.h),
        label,
        2,
        font_size,
        palette.danger_text,
        TextAlign::Center,
        VerticalAlign::Center,
    );

    id
}

/// Crisp editorial section title with an optional right-aligned compact action pill.
pub fn section_header(
    scene: &mut Scene,
    parent: Option<ElementId>,
    bounds: Rect,
    title: &str,
    action: Option<(&str, Option<NavIcon>, WidgetTag)>,
    palette: &ReppPalette,
    input: &InteractionEngine,
) -> ElementId {
    let root = scene.insert(parent, bounds, Primitive::None);
    let mut title_w = bounds.w;

    if let Some((act_lbl, act_icon, tag)) = action {
        let pill_h = bounds.h.clamp(24.0, 28.0);
        let pill_y = (bounds.h - pill_h) * 0.5;
        let text_w = (act_lbl.chars().count() as f32 * 7.2).max(24.0);
        let icon_extra = if act_icon.is_some() { 18.0 } else { 0.0 };
        let pill_w = (text_w + icon_extra + 22.0).clamp(58.0, 128.0);
        let pill_x = bounds.w - pill_w;

        let hovered = input.hovered == Some(tag);
        let pressed = input.captured == Some(tag);
        let fill = if pressed {
            blend_tint(palette.surface_elevated, palette.accent, 0.14)
        } else if hovered {
            blend_tint(palette.surface_elevated, palette.text_primary, 0.08)
        } else {
            palette.surface_elevated
        };

        let pill = scene.insert(
            Some(root),
            Rect::new(pill_x, pill_y, pill_w, pill_h),
            Primitive::Rect {
                fill,
                radius: pill_h * 0.5,
                border_color: Some(palette.border_strong),
                border_width: 1.0,
            },
        );
        scene.set_interactive(pill, tag, true);

        if let Some(ic) = act_icon {
            draw_nav_icon(
                scene,
                Some(pill),
                Rect::new(9.0, (pill_h - 14.0) * 0.5, 14.0, 14.0),
                ic,
                palette.text_primary,
                1.8,
            );
            label_weighted(
                scene,
                Some(pill),
                Rect::new(26.0, 0.0, pill_w - 34.0, pill_h),
                act_lbl,
                2,
                12.0,
                palette.text_primary,
                TextAlign::Left,
                VerticalAlign::Center,
            );
        } else {
            label_weighted(
                scene,
                Some(pill),
                Rect::new(6.0, 0.0, pill_w - 12.0, pill_h),
                act_lbl,
                2,
                12.0,
                palette.text_primary,
                TextAlign::Center,
                VerticalAlign::Center,
            );
        }
        title_w = (pill_x - 10.0).max(80.0);
    }

    label_weighted(
        scene,
        Some(root),
        Rect::new(0.0, 0.0, title_w, bounds.h),
        title,
        3,
        18.0,
        palette.text_primary,
        TextAlign::Left,
        VerticalAlign::Center,
    );

    root
}

/// Selectable filter or preset pill chip with active athletic volt accent and inactive surface states.
#[allow(clippy::too_many_arguments)]
pub fn pill_chip(
    scene: &mut Scene,
    parent: Option<ElementId>,
    bounds: Rect,
    label: &str,
    active: bool,
    tag: WidgetTag,
    palette: &ReppPalette,
    input: &InteractionEngine,
) -> ElementId {
    let hovered = input.hovered == Some(tag);
    let pressed = input.captured == Some(tag);
    let (base_fill, border, text_color) = if active {
        if palette.dark {
            (
                with_alpha(palette.accent, 30),
                with_alpha(palette.accent, 120),
                palette.accent,
            )
        } else {
            (palette.accent, palette.accent, palette.on_accent)
        }
    } else {
        (palette.surface, palette.border, palette.text_muted)
    };
    let fill = if pressed {
        blend_tint(base_fill, palette.accent, 0.14)
    } else if hovered && !active {
        palette.surface_elevated
    } else {
        base_fill
    };
    let id = scene.insert(
        parent,
        bounds,
        Primitive::Rect {
            fill,
            radius: bounds.h * 0.5,
            border_color: Some(border),
            border_width: 1.0,
        },
    );
    scene.set_interactive(id, tag, true);

    label_weighted(
        scene,
        Some(id),
        Rect::new(8.0, 0.0, (bounds.w - 16.0).max(16.0), bounds.h),
        label,
        2,
        12.0,
        text_color,
        TextAlign::Center,
        VerticalAlign::Center,
    );

    id
}

/// Clean metric tile with uppercase label, bold ExtraBold display value, and optional thin accent bar.
pub fn stat_tile(
    scene: &mut Scene,
    parent: Option<ElementId>,
    bounds: Rect,
    label: &str,
    value: &str,
    accent_bar: Option<Color>,
    palette: &ReppPalette,
) -> ElementId {
    let tile = card(scene, parent, bounds, CardTone::Surface, 14.0, palette);

    let label_x = if let Some(bar_c) = accent_bar {
        scene.insert(
            Some(tile),
            Rect::new(12.0, 13.0, 3.0, 10.0),
            Primitive::Rect {
                fill: bar_c,
                radius: 1.5,
                border_color: None,
                border_width: 0.0,
            },
        );
        20.0
    } else {
        12.0
    };

    label_weighted(
        scene,
        Some(tile),
        Rect::new(label_x, 11.0, (bounds.w - label_x - 10.0).max(24.0), 14.0),
        label,
        2,
        9.5,
        palette.text_muted,
        TextAlign::Left,
        VerticalAlign::Center,
    );

    label_weighted(
        scene,
        Some(tile),
        Rect::new(
            12.0,
            29.0,
            (bounds.w - 24.0).max(24.0),
            (bounds.h - 36.0).max(22.0),
        ),
        value,
        3,
        20.0,
        palette.text_primary,
        TextAlign::Left,
        VerticalAlign::Center,
    );

    tile
}

/// Modern `- | value | +` weight/rep stepper with crisp hairline dividers and generous tap targets.
#[allow(clippy::too_many_arguments)]
pub fn compact_stepper(
    scene: &mut Scene,
    parent: Option<ElementId>,
    bounds: Rect,
    value: &str,
    unit: Option<&str>,
    dec_tag: WidgetTag,
    inc_tag: WidgetTag,
    palette: &ReppPalette,
    input: &InteractionEngine,
) -> ElementId {
    let radius = (bounds.h * 0.28).clamp(11.0, 14.0);
    let root = scene.insert(
        parent,
        bounds,
        Primitive::Rect {
            fill: palette.surface_nested,
            radius,
            border_color: Some(palette.border_strong),
            border_width: 1.0,
        },
    );

    let btn_w = (bounds.w * 0.28).clamp(36.0, 48.0);
    let center_w = (bounds.w - btn_w * 2.0).max(32.0);

    // Decrement tap target
    let dec_pressed = input.captured == Some(dec_tag);
    let dec_hovered = input.hovered == Some(dec_tag);
    let dec_fill = if dec_pressed {
        with_alpha(palette.text_primary, 24)
    } else if dec_hovered {
        with_alpha(palette.text_primary, 12)
    } else {
        Color::TRANSPARENT
    };
    let dec_id = scene.insert(
        Some(root),
        Rect::new(0.0, 0.0, btn_w, bounds.h),
        Primitive::Rect {
            fill: dec_fill,
            radius,
            border_color: None,
            border_width: 0.0,
        },
    );
    scene.set_interactive(dec_id, dec_tag, true);
    label_weighted(
        scene,
        Some(dec_id),
        Rect::new(0.0, 0.0, btn_w, bounds.h),
        "−",
        2,
        18.0,
        palette.text_muted,
        TextAlign::Center,
        VerticalAlign::Center,
    );

    // Left hairline divider
    scene.insert(
        Some(root),
        Rect::new(btn_w, 10.0, 1.0, (bounds.h - 20.0).max(8.0)),
        Primitive::Rect {
            fill: palette.border,
            radius: 0.0,
            border_color: None,
            border_width: 0.0,
        },
    );

    // Center value (+ optional unit caption)
    if let Some(u) = unit {
        let top_y = ((bounds.h - 34.0) * 0.5).max(3.0);
        label_weighted(
            scene,
            Some(root),
            Rect::new(btn_w, top_y, center_w, 21.0),
            value,
            3,
            16.0,
            palette.text_primary,
            TextAlign::Center,
            VerticalAlign::Center,
        );
        label_weighted(
            scene,
            Some(root),
            Rect::new(btn_w, top_y + 20.0, center_w, 14.0),
            u,
            2,
            9.0,
            palette.text_subtle,
            TextAlign::Center,
            VerticalAlign::Center,
        );
    } else {
        label_weighted(
            scene,
            Some(root),
            Rect::new(btn_w, 0.0, center_w, bounds.h),
            value,
            3,
            16.0,
            palette.text_primary,
            TextAlign::Center,
            VerticalAlign::Center,
        );
    }

    // Right hairline divider
    scene.insert(
        Some(root),
        Rect::new(bounds.w - btn_w, 10.0, 1.0, (bounds.h - 20.0).max(8.0)),
        Primitive::Rect {
            fill: palette.border,
            radius: 0.0,
            border_color: None,
            border_width: 0.0,
        },
    );

    // Increment tap target
    let inc_pressed = input.captured == Some(inc_tag);
    let inc_hovered = input.hovered == Some(inc_tag);
    let inc_fill = if inc_pressed {
        with_alpha(palette.accent, 34)
    } else if inc_hovered {
        with_alpha(palette.accent, 18)
    } else {
        Color::TRANSPARENT
    };
    let inc_id = scene.insert(
        Some(root),
        Rect::new(bounds.w - btn_w, 0.0, btn_w, bounds.h),
        Primitive::Rect {
            fill: inc_fill,
            radius,
            border_color: None,
            border_width: 0.0,
        },
    );
    scene.set_interactive(inc_id, inc_tag, true);
    label_weighted(
        scene,
        Some(inc_id),
        Rect::new(0.0, 0.0, btn_w, bounds.h),
        "+",
        2,
        18.0,
        if palette.dark {
            palette.accent
        } else {
            palette.text_primary
        },
        TextAlign::Center,
        VerticalAlign::Center,
    );

    root
}
