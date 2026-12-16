//! Picture of Min's toggles in every style: toggles <out.png> <dark|light>; shows off, halfway and on
use min_engine::{font::FontRegistry, font_anbu::register_anbu_weights, input::InteractionEngine, render::{Frame, RasterRenderer}, render_soft::SoftRenderer, scene::*};
use min_ui_ux::{widgets::*, StyleId, StylePack, ThemeMode};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mode = if a[2] == "dark" { ThemeMode::Dark } else { ThemeMode::Light };
    let one = a.get(3).and_then(|s| s.parse::<usize>().ok());
    let (w, h) = if one.is_some() { (1240.0f32, 780.0f32) } else { (2460.0, 1290.0) };
    let mut s = Scene::new();
    s.insert(None, Rect::new(0.0, 0.0, w, h), Primitive::Rect { fill: Color::rgb(60, 60, 66), radius: 0.0, border_color: None, border_width: 0.0 });
    let input = InteractionEngine::default();
    for (k, style) in StyleId::ALL.into_iter().enumerate() {
        if one.is_some_and(|o| o != k) { continue; }
        let z = if one.is_some() { 2.0 } else { 1.0 };
        let t = StylePack::for_style(style, mode);
        let (x, y) = if one.is_some() { (10.0, 10.0) } else { (k as f32 % 4.0 * 610.0 + 20.0, (k / 4) as f32 * 425.0 + 12.0) };
        let p = s.insert(None, Rect::new(x, y, 590.0 * z + 30.0 * (z - 1.0), 410.0 * z - 50.0 * (z - 1.0)), Primitive::Background { background: t.canvas_bg.clone(), radius: 16.0 });
        s.set_clip(p, true);
        label_weighted(&mut s, Some(p), Rect::new(14.0, 4.0, 300.0, 20.0), style.name(), 3, 13.0, t.text_primary, TextAlign::Left, VerticalAlign::Center);
        for (i, kind) in ToggleKind::ALL.into_iter().enumerate() {
            let (cx, cy) = ((i % 2) as f32 * 290.0 * z + 14.0, (i / 2) as f32 * 92.0 * z + 34.0);
            for (j, at) in [0.0f32, 0.5, 1.0].into_iter().enumerate() {
                let mut st = ToggleState::new(at > 0.4);
                if j == 1 { st.pos.value = 0.52; st.pos.velocity = 8.0; }
                let (nw, nh) = kind.size();
                let q = if kind == ToggleKind::Lock { 0.76 } else { 0.92 } * z;
                let dx = if kind == ToggleKind::PowerDial { -10.0 * z } else { 0.0 };
                toggle_switch(&mut s, Some(p), Rect::new(cx + j as f32 * 94.0 * z + (90.0 * z - nw * q) * 0.5 + dx, cy + (56.0 * z - nh * q) * 0.5, nw * q, nh * q), kind, &st, Some(kind.words()), &t, WidgetTag(10), &input);
            }
        }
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
