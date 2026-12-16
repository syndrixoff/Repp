//! Picture of Min's navigation widgets in every style: bars <out.png> <dark|light>
use min_engine::{font::FontRegistry, font_anbu::register_anbu_weights, input::InteractionEngine, render::{Frame, RasterRenderer}, render_soft::SoftRenderer, scene::*};
use min_ui_ux::{widgets::*, StyleId, StylePack, ThemeMode};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mode = if a[2] == "dark" { ThemeMode::Dark } else { ThemeMode::Light };
    let (w, h) = (2460.0f32, 1190.0f32);
    let mut s = Scene::new();
    let base = StylePack::for_style(StyleId::LiquidGlass, mode);
    s.insert(None, Rect::new(0.0, 0.0, w, h), Primitive::Background { background: base.canvas_bg.clone(), radius: 0.0 });
    let input = InteractionEngine::default();
    let items = [(NavIcon::Home, "Home"), (NavIcon::Search, "Search"), (NavIcon::Plus, "Create"), (NavIcon::Bulb, "Alerts"), (NavIcon::Person, "Profile")];
    for (k, style) in StyleId::ALL.into_iter().enumerate() {
        let t = StylePack::for_style(style, mode);
        let (x, y) = (k as f32 % 4.0 * 610.0 + 20.0, (k / 4) as f32 * 390.0 + 15.0);
        let p = s.insert(None, Rect::new(x, y, 590.0, 375.0), Primitive::Background { background: t.canvas_bg.clone(), radius: 16.0 });
        s.set_clip(p, true);
        for (cx, cy, c) in [(60.0, 120.0, Color::rgb(88, 60, 220)), (420.0, 300.0, Color::rgb(8, 130, 160))] {
            s.insert(Some(p), Rect::new(cx - 150.0, cy - 150.0, 340.0, 340.0), Primitive::Background { background: Background::Radial(RadialGradient::new(0.5, 0.5, 0.5, vec![GradientStop::new(0.0, Color::rgba(c.r, c.g, c.b, 110)), GradientStop::new(1.0, Color::rgba(c.r, c.g, c.b, 0))])), radius: 0.0 });
        }
        label_weighted(&mut s, Some(p), Rect::new(14.0, 4.0, 300.0, 20.0), style.name(), 3, 13.0, t.text_primary, TextAlign::Left, VerticalAlign::Center);
        for (i, kind) in TabBarKind::ALL.into_iter().enumerate() {
            let st = TabBarState::new([4, 3, 1, 1, 3, 2][i]);
            tab_bar(&mut s, Some(p), Rect::new(14.0, 34.0 + i as f32 * 56.0, 290.0, 46.0), kind, &items, &st, &t, 10, &input);
        }
        search_bar(&mut s, Some(p), Rect::new(320.0, 34.0, 256.0, 46.0), "blue shoes", "Search", true, true, &t, WidgetTag(50), WidgetTag(51));
        let mut ix = SectionIndexState::default();
        ix.pos.snap(2.0);
        ix.open.snap(1.0);
        section_index(&mut s, Some(p), Rect::new(320.0, 92.0, 150.0, 190.0), &["Intro", "Work", "Focus", "Domains", "Flow", "Toolchain", "Contact"], &ix, &t, WidgetTag(52));
        ix.open.snap(0.0);
        section_index(&mut s, Some(p), Rect::new(470.0, 92.0, 60.0, 190.0), &["Intro", "Work", "Focus", "Domains", "Flow", "Toolchain", "Contact"], &ix, &t, WidgetTag(52));
        let az: Vec<String> = ('A'..='N').map(|c| c.to_string()).collect();
        section_index(&mut s, Some(p), Rect::new(546.0, 92.0, 30.0, 190.0), &az.iter().map(|s| s.as_str()).collect::<Vec<_>>(), &ix, &t, WidgetTag(52));
        let mut sh = SheetState::default();
        sh.pos.snap(1.0);
        let part = s.insert(Some(p), Rect::new(320.0, 290.0, 256.0, 78.0), Primitive::None);
        s.set_clip(part, true);
        handle_sheet(&mut s, Some(part), Rect::new(0.0, 0.0, 256.0, 78.0), 84.0, "Walk notes", "", &sh, &t, WidgetTag(60), WidgetTag(61), WidgetTag(62));
    }
    let mut reg = FontRegistry::new();
    let _ = register_anbu_weights(&mut reg);
    let (pw, ph) = (w as usize, h as usize);
    let (it, _) = s.compile_scaled(1.0);
    let mut buf = vec![0u32; pw * ph];
    SoftRenderer::new().render_rgb(&Frame { items: &it, width: pw, height: ph }, &reg, &mut buf);
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&a[1]).unwrap()), pw as u32, ph as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&buf.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect::<Vec<_>>()).unwrap();
}
