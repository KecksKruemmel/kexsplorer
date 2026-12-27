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
}

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

#[rustfmt::skip]
const OWN: [Palette; 5] = [
    Palette { name: "Gold", light: false, accent: rgb(0xd4af37), dim: rgb(0x5c4a16), bright: rgb(0xf0d27a), text: rgb(0xe6e3dc), muted: rgb(0x8c887f), bg: rgb(0x0e0e0d), panel: rgb(0x141413), card: rgb(0x1a1a18), line: rgb(0x292825), hover: rgb(0x1e1d1b), selected: rgb(0x332b15), danger: rgb(0xe07060), widget: rgb(0x1f1f1d) },
    Palette { name: "Lila", light: false, accent: rgb(0xb48cf0), dim: rgb(0x4a3670), bright: rgb(0xd6bcff), text: rgb(0xe6e1f0), muted: rgb(0x8a8398), bg: rgb(0x0d0b12), panel: rgb(0x14111b), card: rgb(0x1a1622), line: rgb(0x2a2436), hover: rgb(0x1e1829), selected: rgb(0x34264f), danger: rgb(0xe07070), widget: rgb(0x1f1a29) },
    Palette { name: "Ozean", light: false, accent: rgb(0x4fb3ff), dim: rgb(0x1d4a6e), bright: rgb(0x9fd6ff), text: rgb(0xdde8f0), muted: rgb(0x7d8b98), bg: rgb(0x0a0d11), panel: rgb(0x10151b), card: rgb(0x151b23), line: rgb(0x232d38), hover: rgb(0x142030), selected: rgb(0x1a3550), danger: rgb(0xe07070), widget: rgb(0x18202a) },
    Palette { name: "Smaragd", light: false, accent: rgb(0x3ecf8e), dim: rgb(0x18573b), bright: rgb(0x8ef0bf), text: rgb(0xdfeee6), muted: rgb(0x7f9488), bg: rgb(0x0a0e0c), panel: rgb(0x101613), card: rgb(0x151c18), line: rgb(0x23302a), hover: rgb(0x13211a), selected: rgb(0x1a3d2c), danger: rgb(0xe07070), widget: rgb(0x18221d) },
    Palette { name: "Hell", light: true, accent: rgb(0xa87d14), dim: rgb(0xd9c48c), bright: rgb(0x7a5a0a), text: rgb(0x1e1c18), muted: rgb(0x6e6a60), bg: rgb(0xeeebe5), panel: rgb(0xf7f5f1), card: rgb(0xffffff), line: rgb(0xdcd7cc), hover: rgb(0xf1e7cc), selected: rgb(0xe8d6a2), danger: rgb(0xc0392b), widget: rgb(0xe8e4dc) },
];

pub static THEMES: LazyLock<Vec<Palette>> = LazyLock::new(|| OWN.into_iter().chain(kit::PLAIN.iter().filter(|l| l.id != "hell").map(Palette::from_look)).collect());

static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn set(index: usize) {
    CURRENT.store(index.min(THEMES.len() - 1), Ordering::Relaxed);
    let l = p().look();
    kit::put(if l.dark { l } else { kit::Look { plate: l.well, well: l.plate, ..l } });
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
            selected: l.plate.lerp_to_gamma(Color32::BLACK, if l.dark { 0.5 } else { 0.12 }),
            danger: if l.dark { rgb(0xe8725e) } else { rgb(0xc0392b) },
            widget: l.key,
        }
    }

    fn look(&self) -> kit::Look {
        kit::Look { id: self.name, name: self.name, plate: self.panel, key: self.card, text: self.text, muted: self.muted, accent: self.accent, well: self.bg, dark: !self.light }
    }
}

pub fn swatch(ui: &egui::Ui, r: egui::Rect, t: &Palette, on: bool) -> egui::Response {
    kit::flach::chip(ui, r, &t.look(), on)
}

pub fn picked(p: &egui::Painter, rect: egui::Rect) {
    p.add(kit::stoff::pressed(rect, 5.0, widget()));
}

pub fn row_h() -> f32 {
    30.0
}

pub const R_ITEM: u8 = 6;
pub const R_CONTROL: u8 = 6;
pub const R_SURFACE: u8 = 10;

pub const FONT_MODES: [&str; 3] = ["Standard", "Mono", "Segoe UI"];

pub fn apply(ctx: &egui::Context, font_mode: usize) {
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
    v.extreme_bg_color = bg();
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
    w.inactive.bg_stroke = Stroke::new(1.0, line());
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
    let track = egui::Rect::from_min_size(pos2(rect.left() + 2.0, rect.center().y - 10.0), vec2(42.0, 20.0));
    kit::slide(ui.painter(), track, t, f32::from(resp.hovered()));
    ui.painter().text(pos2(track.right() + 14.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.5), text());
    if resp.has_focus() {
        ui.painter().rect_stroke(track.expand(2.0), 12.0, Stroke::new(1.5, gold()), egui::StrokeKind::Outside);
    }
    resp.clicked()
}
