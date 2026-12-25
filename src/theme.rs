use eframe::egui::{self, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Sense, Stroke, pos2, vec2};
use crate::kit;
use std::sync::{Arc, LazyLock};
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Palette {
    pub name: &'static str,
    light: bool,
    accent: Color32,
    dim: Color32,
    bright: Color32,
    text: Color32,
    muted: Color32,
    bg: Color32,
    panel: Color32,
    card: Color32,
    line: Color32,
    hover: Color32,
    selected: Color32,
    danger: Color32,
    widget: Color32,
    device: &'static str,
}

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

#[rustfmt::skip]
const OWN: [Palette; 11] = [
    Palette { name: "Gold", light: false, accent: rgb(0xd4af37), dim: rgb(0x5c4a16), bright: rgb(0xf0d27a), text: rgb(0xe6e3dc), muted: rgb(0x8c887f), bg: rgb(0x0e0e0d), panel: rgb(0x141413), card: rgb(0x1a1a18), line: rgb(0x292825), hover: rgb(0x1e1d1b), selected: rgb(0x332b15), danger: rgb(0xe07060), widget: rgb(0x1f1f1d), device: "" },
    Palette { name: "Lila", light: false, accent: rgb(0xb48cf0), dim: rgb(0x4a3670), bright: rgb(0xd6bcff), text: rgb(0xe6e1f0), muted: rgb(0x8a8398), bg: rgb(0x0d0b12), panel: rgb(0x14111b), card: rgb(0x1a1622), line: rgb(0x2a2436), hover: rgb(0x1e1829), selected: rgb(0x34264f), danger: rgb(0xe07070), widget: rgb(0x1f1a29), device: "" },
    Palette { name: "Ozean", light: false, accent: rgb(0x4fb3ff), dim: rgb(0x1d4a6e), bright: rgb(0x9fd6ff), text: rgb(0xdde8f0), muted: rgb(0x7d8b98), bg: rgb(0x0a0d11), panel: rgb(0x10151b), card: rgb(0x151b23), line: rgb(0x232d38), hover: rgb(0x142030), selected: rgb(0x1a3550), danger: rgb(0xe07070), widget: rgb(0x18202a), device: "" },
    Palette { name: "Smaragd", light: false, accent: rgb(0x3ecf8e), dim: rgb(0x18573b), bright: rgb(0x8ef0bf), text: rgb(0xdfeee6), muted: rgb(0x7f9488), bg: rgb(0x0a0e0c), panel: rgb(0x101613), card: rgb(0x151c18), line: rgb(0x23302a), hover: rgb(0x13211a), selected: rgb(0x1a3d2c), danger: rgb(0xe07070), widget: rgb(0x18221d), device: "" },
    Palette { name: "Hell", light: true, accent: rgb(0xa87d14), dim: rgb(0xd9c48c), bright: rgb(0x7a5a0a), text: rgb(0x1e1c18), muted: rgb(0x6e6a60), bg: rgb(0xeeebe5), panel: rgb(0xf7f5f1), card: rgb(0xffffff), line: rgb(0xdcd7cc), hover: rgb(0xf1e7cc), selected: rgb(0xe8d6a2), danger: rgb(0xc0392b), widget: rgb(0xe8e4dc), device: "" },
    Palette { name: "Gerät", light: false, accent: rgb(0xffb891), dim: rgb(0x6b4a39), bright: rgb(0xffd3b8), text: rgb(0xece9e4), muted: rgb(0x96959c), bg: rgb(0x1f1f24), panel: rgb(0x0f0f12), card: rgb(0x303137), line: rgb(0x3a3b42), hover: rgb(0x1d1d22), selected: rgb(0x3d2c24), danger: rgb(0xe8725e), widget: rgb(0x303137), device: "geraet" },
    Palette { name: "Silber", light: true, accent: rgb(0xb9501a), dim: rgb(0xe8b394), bright: rgb(0x8f3a0c), text: rgb(0x1d1d21), muted: rgb(0x5d5e66), bg: rgb(0xd4d5d9), panel: rgb(0xf1f1ef), card: rgb(0xe4e4e7), line: rgb(0xb9bac0), hover: rgb(0xe2e2e1), selected: rgb(0xf3cdb6), danger: rgb(0xc0392b), widget: rgb(0xe4e4e7), device: "silber" },
    Palette { name: "Creme", light: true, accent: rgb(0xb5481c), dim: rgb(0xe3b18f), bright: rgb(0x8a3410), text: rgb(0x2c2519), muted: rgb(0x6f6550), bg: rgb(0xe2d7bf), panel: rgb(0xf8f2e4), card: rgb(0xf0e7d2), line: rgb(0xc4b696), hover: rgb(0xece2cc), selected: rgb(0xf0cba9), danger: rgb(0xc0392b), widget: rgb(0xf0e7d2), device: "creme" },
    Palette { name: "Nussbaum", light: false, accent: rgb(0xffb454), dim: rgb(0x6e4a1c), bright: rgb(0xffd699), text: rgb(0xf5e6d2), muted: rgb(0xc2a081), bg: rgb(0x2c1c12), panel: rgb(0x150e0a), card: rgb(0x3a281d), line: rgb(0x5a4030), hover: rgb(0x241811), selected: rgb(0x47301a), danger: rgb(0xec7a5c), widget: rgb(0x3a281d), device: "nussbaum" },
    Palette { name: "Nachtblau", light: false, accent: rgb(0x7cc7ff), dim: rgb(0x2b4f73), bright: rgb(0xb8e2ff), text: rgb(0xe6ecf8), muted: rgb(0x92a0bd), bg: rgb(0x1a2338), panel: rgb(0x0c101b), card: rgb(0x2b3858), line: rgb(0x35446a), hover: rgb(0x151c2e), selected: rgb(0x1f3a5a), danger: rgb(0xee7a72), widget: rgb(0x2b3858), device: "nacht" },
    Palette { name: "Funkgrün", light: false, accent: rgb(0xa4f58a), dim: rgb(0x3f6a34), bright: rgb(0xccffba), text: rgb(0xe9efe0), muted: rgb(0x9fab95), bg: rgb(0x272f25), panel: rgb(0x0d120c), card: rgb(0x414e3d), line: rgb(0x4d5b48), hover: rgb(0x182016), selected: rgb(0x2a4423), danger: rgb(0xee7a62), widget: rgb(0x414e3d), device: "funk" },
];

pub static THEMES: LazyLock<Vec<Palette>> = LazyLock::new(|| OWN.into_iter().chain(kit::PLAIN.iter().filter(|l| l.id != "hell").map(Palette::from_look)).collect());

static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn set(index: usize) {
    CURRENT.store(index.min(THEMES.len() - 1), Ordering::Relaxed);
    if device() {
        let look = kit::LOOKS.iter().find(|l| l.id == p().device).unwrap_or(&kit::LOOKS[0]);
        kit::put(kit::Look { well: p().panel, ..*look });
    } else {
        kit::put(p().look());
    }
}

pub fn current() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

fn p() -> &'static Palette {
    &THEMES[current()]
}

pub fn gold() -> Color32 { p().accent }
pub fn gold_dim() -> Color32 { p().dim }
pub fn gold_bright() -> Color32 { p().bright }
pub fn text() -> Color32 { p().text }
pub fn muted() -> Color32 { p().muted }
pub fn bg() -> Color32 { p().bg }
pub fn panel() -> Color32 { p().panel }
pub fn card() -> Color32 { p().card }
pub fn line() -> Color32 { p().line }
pub fn row_hover() -> Color32 { p().hover }
pub fn row_selected() -> Color32 { p().selected }
pub fn danger() -> Color32 { p().danger }
pub fn widget() -> Color32 { p().widget }
pub fn device() -> bool { !p().device.is_empty() }
pub fn is_light() -> bool { p().light }

impl Palette {
    fn from_look(l: &kit::Look) -> Palette {
        Palette {
            name: l.name,
            light: !l.dark,
            accent: l.accent,
            dim: l.plate.lerp_to_gamma(l.accent, 0.45),
            bright: l.accent.lerp_to_gamma(l.text, 0.3),
            text: l.text,
            muted: l.muted,
            bg: l.well,
            panel: l.plate,
            card: l.key,
            line: l.plate.lerp_to_gamma(l.text, 0.11),
            hover: l.plate.lerp_to_gamma(l.text, 0.06),
            selected: l.plate.lerp_to_gamma(l.accent, 0.2),
            danger: if l.dark { rgb(0xe8725e) } else { rgb(0xc0392b) },
            widget: l.key,
            device: "",
        }
    }

    fn look(&self) -> kit::Look {
        kit::Look { id: self.name, name: self.name, plate: self.panel, key: self.card, text: self.text, muted: self.muted, accent: self.accent, well: self.bg, dark: !self.light, flat: true }
    }

    pub fn is_device(&self) -> bool {
        !self.device.is_empty()
    }
}

pub fn swatch(ui: &egui::Ui, r: egui::Rect, t: &Palette, on: bool) -> egui::Response {
    let Some(look) = kit::LOOKS.iter().find(|l| l.id == t.device) else {
        return kit::flach::tile(ui, r, &t.look(), on);
    };
    let resp = ui.interact(r, ui.scope_id().with(t.name), Sense::click());
    let p = ui.painter();
    kit::card(p, r, look.plate);
    kit::spaced(p, r.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, &kit::sprache::upper(kit::sprache::tr(t.name)), 10.0, 1.0, look.text);
    kit::lamp(p, r.right_center() - vec2(18.0, 0.0), false, look.accent, if on { 1.0 } else if resp.hovered() { 0.6 } else { 0.0 });
    if on {
        p.rect_stroke(r, 7.0, Stroke::new(1.5, gold()), egui::StrokeKind::Outside);
    }
    resp
}

pub fn soft(on: bool) -> Color32 {
    text().gamma_multiply(if on { 0.09 } else { 0.05 })
}

pub fn row_h() -> f32 {
    if device() { 26.0 } else { 30.0 }
}

pub const R_ITEM: u8 = 6;
pub const R_CONTROL: u8 = 6;
pub const R_SURFACE: u8 = 10;

pub const FONT_MODES: [&str; 3] = ["Standard", "Mono", "Segoe UI"];

pub fn apply(ctx: &egui::Context, font_mode: usize) {
    kit::load(ctx);
    kit::calm(!wants_motion());
    apply_fonts(ctx, font_mode);
    apply_colors(ctx);
}

fn wants_motion() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
    let mut on: i32 = 1;
    let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut on as *mut i32 as *mut _, 0) };
    ok == 0 || on != 0
}

pub fn apply_colors(ctx: &egui::Context) {
    let mut v = if is_light() { egui::Visuals::light() } else { egui::Visuals::dark() };
    v.panel_fill = panel();
    v.window_fill = panel();
    v.extreme_bg_color = if device() { panel() } else { bg() };
    if device() {
        v.panel_fill = bg();
        v.window_fill = card();
    }
    if !device() {
        v.window_fill = card();
        v.text_edit_bg_color = Some(panel());
    }
    v.faint_bg_color = card();
    v.override_text_color = Some(text());
    v.hyperlink_color = gold();
    v.selection.bg_fill = gold_dim();
    v.selection.stroke = Stroke::new(1.0, gold());
    v.window_corner_radius = CornerRadius::same(R_SURFACE);
    v.menu_corner_radius = CornerRadius::same(R_CONTROL);
    v.window_stroke = Stroke::new(1.0, line());
    v.popup_shadow = egui::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(90) };

    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = Stroke::new(1.0, line());
    w.inactive.weak_bg_fill = widget();
    w.inactive.bg_fill = widget();
    w.hovered.weak_bg_fill = row_hover();
    w.hovered.bg_fill = row_hover();
    w.inactive.bg_stroke = Stroke::new(1.0, if device() { line().lerp_to_gamma(muted(), 0.35) } else { line() });
    w.hovered.bg_stroke = Stroke::new(1.0, line());
    w.active.weak_bg_fill = row_selected();
    w.active.bg_fill = row_selected();
    w.active.bg_stroke = Stroke::new(1.0, gold_dim());
    for s in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        s.corner_radius = CornerRadius::same(R_CONTROL);
    }
    ctx.set_visuals(v);
    ctx.all_styles_mut(|style| {
        use egui::TextStyle;
        style.text_styles.insert(TextStyle::Body, FontId::proportional(13.0));
        style.text_styles.insert(TextStyle::Button, FontId::proportional(13.0));
        style.text_styles.insert(TextStyle::Small, FontId::proportional(11.0));
        style.text_styles.insert(TextStyle::Monospace, FontId::monospace(12.5));
        style.spacing.button_padding = vec2(10.0, 4.0);
        style.spacing.menu_margin = egui::Margin::same(6);
    });
}

pub fn apply_fonts(ctx: &egui::Context, mode: usize) {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let read = |paths: &[String]| paths.iter().find_map(|p| std::fs::read(p).ok());
    let sans = read(&[format!("{windir}\\Fonts\\segoeui.ttf")]);
    let mono = read(&[
        format!("{windir}\\Fonts\\JetBrainsMono.ttf"),
        format!("{local}\\Microsoft\\Windows\\Fonts\\JetBrainsMono.ttf"),
        format!("{windir}\\Fonts\\consola.ttf"),
    ]);
    let mut fonts = FontDefinitions::default();
    let has_sans = sans.is_some();
    let has_mono = mono.is_some();
    if let Some(b) = sans {
        fonts.font_data.insert("sans".into(), Arc::new(FontData::from_owned(b)));
    }
    if let Some(b) = mono {
        fonts.font_data.insert("mono".into(), Arc::new(FontData::from_owned(b)));
    }
    let pick = |want_mono: bool| match (want_mono, has_sans, has_mono) {
        (true, _, true) | (false, false, true) => Some("mono"),
        (false, true, _) | (true, true, false) => Some("sans"),
        _ => None,
    };
    let (prop, monospace) = match mode {
        1 => (pick(true), pick(true)),
        2 => (pick(false), pick(false)),
        _ => (pick(false), pick(true)),
    };
    for (family, name) in [(FontFamily::Proportional, prop), (FontFamily::Monospace, monospace)] {
        if let Some(n) = name {
            fonts.families.entry(family).or_default().insert(0, n.into());
        }
    }
    kit::fonts(&mut fonts);
    ctx.set_fonts(fonts);
}

pub const ICON_RGBA: &[u8] = include_bytes!("../assets/icon64.rgba");

pub fn icon() -> egui::IconData {
    egui::IconData {
        rgba: ICON_RGBA.to_vec(),
        width: 64,
        height: 64,
    }
}

pub fn icon_image() -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([64, 64], ICON_RGBA)
}

pub fn toggle(ui: &mut egui::Ui, on: &mut bool, label: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
    }
    let t = if kit::is_calm() { f32::from(*on) } else { ui.ctx().animate_bool(resp.id, *on) };
    if device() {
        let track = egui::Rect::from_min_size(pos2(rect.left() + 2.0, rect.center().y - 10.0), vec2(42.0, 20.0));
        kit::slide(ui.painter(), track, t, f32::from(resp.hovered()));
        ui.painter().text(pos2(track.right() + 14.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.5), text());
        return resp.clicked();
    }
    let track = egui::Rect::from_min_size(pos2(rect.right() - 36.0, rect.center().y - 10.0), vec2(36.0, 20.0));
    let hot = if resp.hovered() { 0.24 } else { 0.18 };
    ui.painter().rect_filled(track, 10.0, text().gamma_multiply(hot).lerp_to_gamma(gold(), t));
    let knob = if is_light() { Color32::WHITE } else { Color32::WHITE.lerp_to_gamma(kit::on_accent(), t) };
    ui.painter().circle_filled(pos2(track.left() + 10.0 + t * 16.0, track.center().y), 7.0, knob);
    ui.painter().text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.5), text());
    if resp.has_focus() {
        ui.painter().rect_stroke(track.expand(2.0), 12.0, Stroke::new(1.5, gold()), egui::StrokeKind::Outside);
    }
    resp.clicked()
}
