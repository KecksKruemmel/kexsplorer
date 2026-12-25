use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::Duration;

use eframe::egui::{self, Align2, Color32, FontId, Key, Margin, RichText, Sense, Stroke, vec2};

use crate::app::{App, Dialog};
use crate::bulk;
use crate::fsops::{self, format_size};
use crate::icons::{self, Icon};
use crate::kit::sprache::{self, tr};
use crate::theme;
use crate::kit::sprache::tf;
use crate::treemap;

fn map_color(k: usize) -> Color32 {
    let mix = [0.45, 0.58, 0.38, 0.66, 0.52, 0.72][k % 6];
    theme::gold().lerp_to_gamma(theme::bg(), mix)
}

fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::card())
        .stroke(Stroke::new(1.0, theme::line()))
        .corner_radius(theme::R_SURFACE)
        .inner_margin(Margin::same(18))
}

const PAGES: [(Icon, &str); 5] = [(Icon::Folder, "Explorer"), (Icon::List, "Ansicht"), (Icon::Image, "Aussehen"), (Icon::Search, "Suche"), (Icon::Pc, "Über")];

fn pick(ui: &mut egui::Ui, id: &str, width: f32, at: usize, names: &[&str], tips: &[&str]) -> Option<usize> {
    let (r, _) = ui.allocate_exact_size(vec2(names.len() as f32 * width, 32.0), Sense::hover());
    if !theme::device() {
        return crate::kit::flach::segment(ui, r, id, at, names);
    }
    let mut hit = None;
    for (i, name) in names.iter().enumerate() {
        let r = egui::Rect::from_min_size(r.min + vec2(i as f32 * width, 1.0), vec2(width - 4.0, 30.0));
        if crate::kit::key_text(ui, r, name, i == at).on_hover_text(tips[i]).clicked() && i != at {
            hit = Some(i);
        }
    }
    hit
}

fn note(ui: &mut egui::Ui, text: &str, color: Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(color)).wrap());
}

fn primary(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
    let (fill, color) = if enabled { (theme::gold(), theme::bg()) } else { (theme::widget(), theme::muted()) };
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).strong().color(color)).fill(fill).stroke(Stroke::NONE).corner_radius(theme::R_CONTROL).min_size(vec2(120.0, 30.0)),
    )
    .clicked()
}

fn secondary(ui: &mut egui::Ui, label: &str) -> bool {
    ui.add(egui::Button::new(RichText::new(label).color(theme::text())).fill(theme::widget()).stroke(Stroke::new(1.0, theme::line())).corner_radius(theme::R_CONTROL).min_size(vec2(100.0, 30.0)))
        .clicked()
}

fn install_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("Programs").join("Kexplorer"))
}

impl App {
    pub fn tool_windows(&mut self, ctx: &egui::Context) {
        self.settings_window(ctx);
        self.bulk_dialog(ctx);
        self.hash_dialog(ctx);
        self.dupes_dialog(ctx);
        self.quick_look(ctx);
    }

    fn quick_look(&mut self, ctx: &egui::Context) {
        if !self.quick {
            return;
        }
        let Some((path, is_dir)) = self.focused_path() else {
            self.quick = false;
            return;
        };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.display().to_string());
        let text_file = !is_dir && fsops::is_text(&name);
        if text_file && self.quick_text.as_ref().is_none_or(|(p, _)| p != &path) {
            self.quick_text = Some((path.clone(), fsops::read_text_preview(&path, 200_000, 4000)));
        }
        let tex = if is_dir || text_file { None } else { self.thumb_for(ctx, &path, 1024).or_else(|| self.icon_for(ctx, &path, false)) };
        let size = if is_dir { String::new() } else { std::fs::metadata(&path).map(|m| format_size(m.len())).unwrap_or_default() };
        let screen = ctx.content_rect();
        let mut close = false;
        egui::Area::new(egui::Id::unique("quick_dim"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(170));
                if ui.allocate_rect(screen, Sense::click()).clicked() {
                    close = true;
                }
            });
        let box_rect = egui::Rect::from_center_size(screen.center(), screen.size() * vec2(0.78, 0.84));
        egui::Area::new(egui::Id::unique("quick"))
            .order(egui::Order::Tooltip)
            .fixed_pos(box_rect.min)
            .show(ctx, |ui| {
                ui.set_min_size(box_rect.size());
                ui.set_max_size(box_rect.size());
                ui.painter().rect(box_rect, theme::R_SURFACE, theme::card(), Stroke::new(1.0, theme::line()), egui::StrokeKind::Inside);
                let inner = box_rect.shrink(18.0);
                let p = ui.painter();
                p.text(inner.min, Align2::LEFT_TOP, &name, FontId::proportional(16.0), theme::text());
                p.text(inner.right_top(), Align2::RIGHT_TOP, tr("Leertaste schließt   ·   Pfeiltasten blättern"), FontId::proportional(12.0), theme::muted());
                p.text(inner.min + vec2(0.0, 26.0), Align2::LEFT_TOP, &size, FontId::proportional(12.0), theme::muted());
                let area = egui::Rect::from_min_max(inner.min + vec2(0.0, 52.0), inner.max);
                if let Some((_, Some(text))) = self.quick_text.as_ref().filter(|_| text_file) {
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
                    egui::Frame::new().fill(theme::bg()).corner_radius(theme::R_CONTROL).inner_margin(Margin::same(12)).show(&mut child, |ui| {
                        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                            ui.add(egui::Label::new(RichText::new(text.as_str()).font(FontId::monospace(13.0)).color(theme::text())).extend());
                        });
                    });
                } else if let Some(t) = tex {
                    let s = t.resolution_vec2();
                    let scale = (area.width() / s.x).min(area.height() / s.y).min(if s.x < 300.0 { 1.5 } else { 8.0 });
                    let r = egui::Rect::from_center_size(area.center(), s * scale);
                    ui.painter().image(t.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                } else if is_dir {
                    icons::folder_solid(ui.painter(), egui::Rect::from_center_size(area.center(), egui::Vec2::splat(area.height().min(area.width()) * 0.45)));
                } else {
                    ui.painter().text(area.center(), Align2::CENTER_CENTER, tr("Keine Vorschau"), FontId::proportional(16.0), theme::muted());
                }
            });
        if close {
            self.quick = false;
        }
    }

    fn hash_dialog(&mut self, ctx: &egui::Context) {
        let Some(Dialog::Hash { path, total, done, cancel, rx, result, compare }) = &mut self.dialog else { return };
        if result.is_none()
            && let Ok(r) = rx.try_recv()
        {
            *result = Some(r);
        }
        let mut close = ctx.input(|i| i.key_pressed(Key::Escape));
        egui::Window::new("hash")
            .title_bar(false)
            .resizable(false)
            .fixed_size(vec2(560.0, 0.0))
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .order(egui::Order::Foreground)
            .frame(card())
            .show(ctx, |ui| {
                ui.label(RichText::new(tr("Prüfsumme SHA-256")).size(16.0).strong().color(theme::text()));
                ui.label(RichText::new(path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()).color(theme::muted()));
                ui.add_space(12.0);
                match result {
                    None => {
                        let d = done.load(Ordering::Relaxed);
                        let f = if *total > 0 { d as f32 / *total as f32 } else { 0.0 };
                        ui.add(egui::ProgressBar::new(f).fill(theme::gold()).text(tf!("{} von {}", format_size(d), format_size(*total))));
                        ctx.request_repaint_after(Duration::from_millis(100));
                    }
                    Some(Ok(hex)) => {
                        egui::Frame::new().fill(theme::bg()).corner_radius(theme::R_CONTROL).inner_margin(Margin::same(10)).show(ui, |ui| {
                            ui.add(egui::Label::new(RichText::new(hex.as_str()).font(FontId::monospace(13.0)).color(theme::text())).selectable(true).wrap());
                        });
                        ui.add_space(8.0);
                        ui.add(egui::TextEdit::singleline(compare).desired_width(f32::INFINITY).margin(Margin::symmetric(8, 6)).hint_text(tr("Prüfsumme zum Vergleichen hier einfügen")));
                        let want = compare.trim().to_lowercase();
                        if !want.is_empty() {
                            let (text, color) = if want == *hex { (tr("Stimmt überein"), Color32::from_rgb(0x5c, 0xd6, 0x8a)) } else { (tr("Weicht ab"), theme::danger()) };
                            ui.label(RichText::new(text).strong().color(color));
                        }
                    }
                    Some(Err(e)) => {
                        ui.label(RichText::new(tf!("Fehler: {e}"; e)).color(theme::danger()));
                    }
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if let Some(Ok(hex)) = result
                        && primary(ui, tr("Kopieren"), true)
                    {
                        ctx.copy_text(hex.clone());
                    }
                    let label = if result.is_some() { tr("Schließen") } else { tr("Abbrechen") };
                    if secondary(ui, label) {
                        close = true;
                    }
                });
            });
        if close {
            cancel.store(true, Ordering::Relaxed);
            self.dialog = None;
        }
    }

    fn dupes_dialog(&mut self, ctx: &egui::Context) {
        let Some(Dialog::Dupes { root, scanned, cancel, rx, groups, marked }) = &mut self.dialog else { return };
        let cancel = cancel.clone();
        if groups.is_none()
            && let Ok(g) = rx.try_recv()
        {
            *groups = Some(g);
        }
        let mut close = ctx.input(|i| i.key_pressed(Key::Escape));
        let mut recycle = false;
        let mut reveal = None;
        egui::Window::new("dupes")
            .title_bar(false)
            .resizable(false)
            .fixed_size(vec2(780.0, 0.0))
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .order(egui::Order::Foreground)
            .frame(card())
            .show(ctx, |ui| {
                ui.label(RichText::new(tr("Duplikate")).size(16.0).strong().color(theme::text()));
                ui.label(RichText::new(root.display().to_string()).color(theme::muted()));
                ui.add_space(10.0);
                match groups {
                    None => {
                        ui.horizontal(|ui| {
                            ui.add(egui::Spinner::new().color(theme::gold()));
                            ui.label(RichText::new(tf!("{} Dateien geprüft, vergleiche Inhalte…", crate::app::thousands(scanned.load(Ordering::Relaxed) as usize))).color(theme::text()));
                        });
                        ctx.request_repaint_after(Duration::from_millis(150));
                    }
                    Some(gs) if gs.is_empty() => {
                        ui.label(RichText::new(tr("Keine doppelten Dateien ab 1 KB gefunden.")).color(theme::text()));
                    }
                    Some(gs) => {
                        let wasted: u64 = gs.iter().map(|g| g.size * (g.files.len() as u64 - 1)).sum();
                        let marked_size: u64 = gs.iter().map(|g| g.size * g.files.iter().filter(|f| marked.contains(*f)).count() as u64).sum();
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(tf!("{} Gruppen, {} doppelt belegt", gs.len(), format_size(wasted))).color(theme::text()));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if secondary(ui, tr("Keine")) {
                                    marked.clear();
                                }
                                if secondary(ui, tr("Alle außer erster")) {
                                    marked.clear();
                                    for g in gs.iter() {
                                        marked.extend(g.files.iter().skip(1).cloned());
                                    }
                                }
                            });
                        });
                        ui.add_space(8.0);
                        egui::Frame::new().fill(theme::bg()).corner_radius(theme::R_CONTROL).inner_margin(Margin::same(10)).show(ui, |ui| {
                            egui::ScrollArea::vertical().max_height(420.0).min_scrolled_height(420.0).auto_shrink([false, true]).show(ui, |ui| {
                                for g in gs.iter().take(400) {
                                    ui.label(RichText::new(format!("{}  ×  {}", format_size(g.size), g.files.len())).monospace().color(theme::muted()));
                                    for f in &g.files {
                                        ui.horizontal(|ui| {
                                            let mut on = marked.contains(f);
                                            if ui.checkbox(&mut on, "").changed() {
                                                if on {
                                                    marked.insert(f.clone());
                                                } else {
                                                    marked.remove(f);
                                                }
                                            }
                                            let rel = f.strip_prefix(&*root).unwrap_or(f).display().to_string();
                                            let color = if on { theme::danger() } else { theme::text() };
                                            if ui.add(egui::Label::new(RichText::new(rel).color(color)).truncate().sense(Sense::click())).on_hover_text(tr("Im Ordner zeigen")).clicked() {
                                                reveal = Some(f.clone());
                                            }
                                        });
                                    }
                                    ui.add_space(6.0);
                                }
                            });
                        });
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            let label = tf!("{} in den Papierkorb ({})", marked.len(), format_size(marked_size));
                            let all_marked = gs.iter().any(|g| g.files.iter().all(|f| marked.contains(f)));
                            if primary(ui, &label, !marked.is_empty() && !all_marked) {
                                recycle = true;
                            }
                            if all_marked {
                                ui.label(RichText::new(tr("Von jeder Gruppe muss eine Datei bleiben")).color(theme::danger()));
                            }
                        });
                    }
                }
                ui.add_space(8.0);
                if secondary(ui, if groups.is_some() { tr("Schließen") } else { tr("Abbrechen") }) {
                    close = true;
                }
            });
        let mut recycled = 0;
        if recycle {
            let list: Vec<PathBuf> = marked.iter().cloned().collect();
            if fsops::recycle(&list) {
                if let Some(gs) = groups {
                    for g in gs.iter_mut() {
                        g.files.retain(|f| !marked.contains(f));
                    }
                    gs.retain(|g| g.files.len() > 1);
                }
                marked.clear();
                recycled = list.len();
            }
        }
        if recycled > 0 {
            self.notify(tf!("{recycled} Duplikate im Papierkorb"; recycled));
            self.tab().reload(ctx);
        }
        if let Some(p) = reveal {
            cancel.store(true, Ordering::Relaxed);
            self.dialog = None;
            self.apply(ctx, Some(crate::app::Action::Reveal(p)));
            return;
        }
        if close {
            cancel.store(true, Ordering::Relaxed);
            self.dialog = None;
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let mut close = ctx.input(|i| i.key_pressed(Key::Escape));
        let mut rebuild = false;
        let mut open_data = false;
        egui::Area::new(egui::Id::unique("settings_dim")).order(egui::Order::Middle).fixed_pos(egui::Pos2::ZERO).show(ctx, |ui| {
            let screen = ctx.content_rect();
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(if theme::is_light() { 70 } else { 130 }));
            close |= ui.allocate_rect(screen, Sense::click()).clicked();
        });
        let room = ctx.content_rect().size();
        let size = vec2((room.x - 60.0).min(780.0), (room.y - 60.0).min(560.0));
        egui::Window::new("settings")
            .title_bar(false)
            .resizable(false)
            .fixed_size(size)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .order(egui::Order::Foreground)
            .frame(card().fill(if theme::device() { theme::card() } else { theme::panel() }).inner_margin(Margin::ZERO))
            .show(ctx, |ui| {
                let (all, _) = ui.allocate_exact_size(size, Sense::hover());
                let split = all.left() + 190.0;
                let side = egui::Rect::from_min_max(all.min, egui::pos2(split, all.bottom()));
                if !theme::device() {
                    let r = theme::R_SURFACE;
                    ui.painter().rect_filled(side, egui::CornerRadius { nw: r, sw: r, ne: 0, se: 0 }, theme::bg());
                }
                ui.painter().vline(split, all.y_range(), Stroke::new(1.0, theme::line()));
                ui.scope_builder(egui::UiBuilder::new().max_rect(side.shrink2(vec2(10.0, 16.0))), |ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        ui.label(RichText::new(tr("Einstellungen")).size(15.0).strong().color(theme::text()));
                    });
                    ui.add_space(10.0);
                    for (i, (icon, name)) in PAGES.into_iter().enumerate() {
                        if crate::ui::side_item_resp(ui, icon, tr(name), self.settings_page == i).clicked() {
                            self.settings_page = i;
                        }
                    }
                });
                let page = egui::Rect::from_min_max(egui::pos2(split + 26.0, all.top() + 16.0), all.max - vec2(14.0, 14.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(page), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(tr(PAGES[self.settings_page.min(4)].1)).size(16.0).strong().color(theme::text()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icons::small(ui, Icon::Close, theme::muted(), tr("Schließen (Esc)")) {
                                close = true;
                            }
                        });
                    });
                    ui.add_space(12.0);
                    egui::ScrollArea::vertical().id_salt(self.settings_page).auto_shrink([false, false]).show(ui, |ui| {
                        ui.set_width(ui.available_width() - 12.0);
                        match self.settings_page {
                                0 => {
                                    let mut on = self.explorer_on;
                                    if theme::toggle(ui, &mut on, tr("Ordner immer mit Kexplorer öffnen")) {
                                        if on {
                                            if let Ok(exe) = std::env::current_exe() {
                                                crate::explorer::enable(&exe);
                                            }
                                        } else {
                                            crate::explorer::disable();
                                        }
                                        self.explorer_on = crate::explorer::is_enabled();
                                        self.notify(if self.explorer_on { tr("Kexplorer öffnet jetzt deine Ordner") } else { tr("Windows-Explorer ist wieder Standard") });
                                    }
                                    note(ui, tr("Doppelklick auf Ordner, Win+E und „Ordner öffnen“ aus anderen Programmen landen hier. Ausschalten stellt den Windows-Explorer sofort wieder her. Systemordner wie Papierkorb und Systemsteuerung bleiben beim Explorer."), theme::muted());
                                    let portable = std::env::current_exe().ok().zip(install_dir()).is_some_and(|(exe, dir)| !exe.starts_with(dir));
                                    if self.explorer_on && portable {
                                        ui.add_space(4.0);
                                        note(ui, tr("Du nutzt gerade die portable Datei. Wenn du sie verschiebst oder löschst, öffnen Ordner nicht mehr. Mit dem Installer bist du auf der sicheren Seite."), theme::danger());
                                    }
                                }
                                1 => {
                                    let mut hidden = self.settings.show_hidden;
                                    if theme::toggle(ui, &mut hidden, tr("Versteckte Dateien anzeigen  (Strg+H)")) {
                                        self.settings.show_hidden = hidden;
                                        self.settings.save();
                                        self.tab().resort(hidden);
                                    }
                                    let mut preview = self.settings.preview;
                                    if theme::toggle(ui, &mut preview, tr("Vorschau-Leiste  (Alt+P)")) {
                                        self.settings.preview = preview;
                                        self.settings.save();
                                    }
                                    let mut sizes = self.settings.folder_sizes;
                                    if theme::toggle(ui, &mut sizes, tr("Ordnergrößen in der Liste berechnen")) {
                                        self.settings.folder_sizes = sizes;
                                        self.settings.save();
                                    }
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(tr("Schrift")).color(theme::text()));
                                        let tips = [tr("Segoe UI, Größen und Daten in Mono"), tr("JetBrains Mono, sonst Consolas"), tr("Überall Segoe UI")];
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if let Some(i) = pick(ui, "Schrift", 92.0, self.settings.font, &theme::FONT_MODES.map(tr), &tips) {
                                                self.settings.font = i;
                                                self.settings.save();
                                                theme::apply_fonts(ctx, i);
                                            }
                                        });
                                    });
                                }
                                2 => {
                                    let retro = theme::THEMES[self.settings.theme.min(theme::THEMES.len() - 1)].is_device();
                                    let mut look_changed = false;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(tr("Stil")).size(13.5).color(theme::text()));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if pick(ui, "Stil", 92.0, usize::from(retro), &["Normal", "Retro"], &[tr("Schlicht und flach"), tr("Wie ein echtes Gerät mit Tasten und Schrauben")]).is_some() {
                                                self.settings.swap_look();
                                                look_changed = true;
                                            }
                                        });
                                    });
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(tr("Sprache")).size(13.5).color(theme::text()));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let at = sprache::LANGS.iter().position(|l| l.0 == self.settings.language).unwrap_or(0);
                                            let tips = sprache::LANGS.map(|l| tr(l.1));
                                            if let Some(i) = pick(ui, "Sprache", 48.0, at, &["Auto", "DE", "EN", "FR", "ES", "PL", "TR"], &tips) {
                                                self.settings.language = sprache::LANGS[i].0.into();
                                                sprache::set(&self.settings.language);
                                                self.settings.save();
                                            }
                                        });
                                    });
                                    ui.add_space(12.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
                                        let each = (ui.available_width() - 21.0) / 3.0;
                                        for (i, t) in theme::THEMES.iter().enumerate().filter(|(_, t)| t.is_device() == retro) {
                                            let (r, _) = ui.allocate_exact_size(if retro { vec2(each, 46.0) } else { vec2(each, 104.0) }, Sense::hover());
                                            let on = self.settings.theme == i;
                                            let resp = theme::swatch(ui, r, t, on);
                                            if resp.clicked() && !on {
                                                self.settings.theme = i;
                                                look_changed = true;
                                            }
                                        }
                                    });
                                    if look_changed {
                                        self.settings.save();
                                        theme::set(self.settings.theme);
                                        theme::apply_colors(ctx);
                                    }
                                    ui.add_space(4.0);
                                }
                                3 => {
                                    let (count, building) = {
                                        let st = self.index.lock().unwrap_or_else(|e| e.into_inner());
                                        (st.index.as_ref().map_or(0, |i| i.entries.len()), st.building)
                                    };
                                    ui.horizontal(|ui| {
                                        let text = if building { tr("Wird gerade aufgebaut…").to_string() } else { tf!("{} Einträge", crate::app::thousands(count)) };
                                        ui.label(RichText::new(text).color(theme::text()));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if !building && secondary(ui, tr("Neu aufbauen")) {
                                                rebuild = true;
                                            }
                                        });
                                    });
                                    note(ui, tr("Wird alle 6 Stunden beim Start erneuert, mit niedriger Priorität."), theme::muted());
                                    if !fsops::onedrive_roots().is_empty() {
                                        ui.add_space(6.0);
                                        let mut od = self.settings.onedrive;
                                        if theme::toggle(ui, &mut od, tr("OneDrive einbeziehen")) {
                                            self.settings.onedrive = od;
                                            self.settings.save();
                                            self.places = crate::app::known_places(od);
                                            rebuild = true;
                                        }
                                        note(ui, tr("Aus: OneDrive fehlt in Suche und Seitenleiste. Es werden nur Namen gelesen, nichts heruntergeladen."), theme::muted());
                                    }
                                }
                                _ => {
                                    ui.horizontal(|ui| {
                                        ui.add(egui::Image::new(&self.logo).fit_to_exact_size(vec2(28.0, 28.0)));
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(format!("Kexplorer {}", env!("CARGO_PKG_VERSION"))).strong().color(theme::text()));
                                            ui.label(RichText::new(tr("Keine Telemetrie, kein Konto.")).size(12.0).color(theme::muted()));
                                        });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if secondary(ui, tr("Datenordner")) {
                                                open_data = true;
                                            }
                                        });
                                    });

                                    ui.add_space(14.0);
                                    let mut upd = self.settings.update_check;
                                    if theme::toggle(ui, &mut upd, tr("Beim Start nach neuer Version schauen")) {
                                        self.settings.update_check = upd;
                                        self.settings.save();
                                        if upd {
                                            self.check_update(ctx);
                                        }
                                    }
                                    note(ui, tr("Fragt dafür einmal github.com nach der neuesten Version. Sonst baut Kexplorer keine Verbindung auf."), theme::muted());
                                }
                        }
                    });
                });
            });
        if rebuild {
            self.start_index(ctx, true);
        }
        if open_data {
            close = true;
            self.navigate(ctx, Some(fsops::data_dir()));
        }
        if close {
            self.settings_open = false;
        }
    }

    fn bulk_dialog(&mut self, ctx: &egui::Context) {
        let Some(Dialog::Bulk { files, rule }) = &mut self.dialog else { return };
        let planned = bulk::plan(files, rule);
        let changes = planned.iter().filter(|p| p.from.file_name().is_some_and(|n| n.to_string_lossy() != p.to)).count();
        let problems = planned.iter().filter(|p| p.problem.is_some()).count();
        let mut done = None;
        egui::Window::new("bulk")
            .title_bar(false)
            .resizable(false)
            .fixed_size(vec2(680.0, 0.0))
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .order(egui::Order::Foreground)
            .frame(card())
            .show(ctx, |ui| {
                ui.horizontal(|ui| {

                    ui.add_space(30.0);
                    ui.label(RichText::new(tf!("{} Dateien umbenennen", files.len())).size(16.0).strong().color(theme::text()));
                });
                ui.add_space(10.0);
                egui::Grid::new("bulk_fields").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                    ui.label(RichText::new(tr("Suchen")).color(theme::muted()));
                    ui.add(egui::TextEdit::singleline(&mut rule.find).desired_width(520.0).margin(Margin::symmetric(8, 5)).hint_text(tr("Text im Namen, z. B. IMG_")));
                    ui.end_row();
                    ui.label(RichText::new(tr("Ersetzen")).color(theme::muted()));
                    ui.add(egui::TextEdit::singleline(&mut rule.replace).desired_width(520.0).margin(Margin::symmetric(8, 5)).hint_text(tr("leer lassen zum Entfernen")));
                    ui.end_row();
                    ui.label(RichText::new(tr("Muster")).color(theme::muted()));
                    ui.add(egui::TextEdit::singleline(&mut rule.pattern).desired_width(520.0).margin(Margin::symmetric(8, 5)).font(FontId::monospace(14.0)));
                    ui.end_row();
                    ui.label("");
                    ui.horizontal(|ui| {
                        for (label, add, front) in [(tr("+ Nummer"), " {n}", false), (tr("+ Datum"), "{date} ", true), (tr("Zurücksetzen"), "", false)] {
                            if ui.add(egui::Button::new(RichText::new(label).size(12.0).color(theme::text())).fill(theme::widget()).stroke(Stroke::new(1.0, theme::line())).corner_radius(theme::R_CONTROL)).clicked() {
                                if add.is_empty() {
                                    *rule = bulk::Rule::default();
                                } else if front {
                                    rule.pattern.insert_str(0, add);
                                } else {
                                    rule.pattern.push_str(add);
                                }
                            }
                        }
                        ui.add_space(8.0);
                        ui.label(RichText::new(tr("Start")).color(theme::muted()));
                        ui.add(egui::DragValue::new(&mut rule.start).range(0..=99_999));
                    });
                    ui.end_row();
                });
                ui.add_space(4.0);
                note(ui, tr("{name} = bisheriger Name   {n} = laufende Nummer   {date} = Änderungsdatum. Die Endung bleibt."), theme::muted());
                ui.add_space(10.0);
                egui::Frame::new().fill(theme::bg()).corner_radius(theme::R_CONTROL).inner_margin(Margin::same(10)).show(ui, |ui| {
                    let rows = (planned.len() as f32 * 26.0).min(300.0);
                    egui::ScrollArea::vertical().min_scrolled_height(rows).max_height(300.0).auto_shrink([false, true]).show(ui, |ui| {
                        for p in &planned {
                            let old = p.from.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                            let changed = old != p.to;
                            ui.horizontal(|ui| {
                                ui.set_min_height(22.0);
                                ui.allocate_ui_with_layout(vec2(280.0, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    ui.set_width(280.0);
                                    ui.add(egui::Label::new(RichText::new(&old).color(theme::muted())).truncate());
                                });
                                ui.label(RichText::new("→").color(if changed { theme::gold() } else { theme::line() }));
                                let color = if p.problem.is_some() { theme::danger() } else if changed { theme::gold_bright() } else { theme::muted() };
                                let text = match p.problem {
                                    Some(why) => format!("{}  ({why})", p.to),
                                    None => p.to.clone(),
                                };
                                ui.add(egui::Label::new(RichText::new(text).color(color)).truncate());
                            });
                        }
                    });
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let label = if problems > 0 { tf!("{problems} Probleme"; problems) } else { tf!("{changes} umbenennen"; changes) };
                    if primary(ui, &label, problems == 0 && changes > 0) {
                        done = Some(true);
                    }
                    if secondary(ui, tr("Abbrechen")) || ui.input(|i| i.key_pressed(Key::Escape)) {
                        done = Some(false);
                    }
                });
            });
        match done {
            Some(true) => {
                let result = bulk::apply(&planned);
                self.dialog = None;
                let (done, error) = result;
                match error {
                    None => self.notify(tf!("{} Dateien umbenannt", done.len())),
                    Some(e) => self.notify(tf!("Umbenennen fehlgeschlagen: {e}"; e)),
                }
                self.remember(done);
                self.tab().reload(ctx);
            }
            Some(false) => self.dialog = None,
            None => {}
        }
    }

    pub fn map_view(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.ensure_map(&ctx);
        let Some(m) = &self.map else { return };
        let Some(blocks) = &m.blocks else {
            let done = m.done.load(Ordering::Relaxed);
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(ui.available_height() / 2.0 - 40.0);
                    ui.add(egui::Spinner::new().size(28.0).color(theme::gold()));
                    ui.add_space(8.0);
                    ui.label(RichText::new(tf!("Ordnergrößen werden berechnet…  {}", format_size(done))).color(theme::muted()));
                });
            });
            ctx.request_repaint_after(Duration::from_millis(120));
            return;
        };
        let total: u64 = blocks.iter().map(|b| b.size).sum();
        ui.horizontal(|ui| {

            ui.add_space(24.0);
            ui.label(RichText::new(tr("Speicher-Karte")).strong().color(theme::text()));
            ui.label(RichText::new(tf!("{}  in {} Einträgen   ·   Klick auf einen Ordner geht hinein", format_size(total), blocks.len())).color(theme::muted()));
        });
        ui.add_space(6.0);
        let area = ui.available_rect_before_wrap();
        ui.allocate_rect(area, Sense::hover());
        let shown: Vec<&treemap::Block> = blocks.iter().filter(|b| b.size > 0).take(250).collect();
        if shown.is_empty() {
            ui.painter().text(area.center(), Align2::CENTER_CENTER, tr("Hier liegt nichts, das Platz braucht"), FontId::proportional(14.0), theme::muted());
            return;
        }
        let sizes: Vec<u64> = shown.iter().map(|b| b.size).collect();
        let rects = treemap::squarify(&sizes, area);
        let mut go = None;
        let mut open = None;
        for (k, (b, r)) in shown.iter().zip(rects).enumerate() {
            let r = r.shrink(2.0);
            if r.width() < 2.0 || r.height() < 2.0 {
                continue;
            }
            let resp = ui.interact(r, ui.scope_id().with(("map", k)), Sense::click());
            let base = if b.is_dir { map_color(k) } else { theme::line() };
            let hover = resp.hovered();
            ui.painter().rect(r, theme::R_ITEM, if hover { base.lerp_to_gamma(theme::gold(), 0.2) } else { base }, Stroke::new(1.0, if hover { theme::gold() } else { theme::bg() }), egui::StrokeKind::Inside);
            let share = b.size as f64 / total.max(1) as f64 * 100.0;
            if r.width() > 70.0 && r.height() > 36.0 {
                let p = ui.painter().with_clip_rect(r.shrink(6.0));
                let icon = if b.is_dir { Icon::Folder } else if crate::archive::is_archive(&b.path) { Icon::Archive } else { Icon::File };
                icons::paint(&p, egui::Rect::from_min_size(r.min + vec2(9.0, 9.0), vec2(16.0, 16.0)), icon, theme::gold_bright());
                p.text(r.min + vec2(31.0, 17.0), Align2::LEFT_CENTER, &b.name, FontId::proportional(14.0), theme::text());
                p.text(r.min + vec2(10.0, 36.0), Align2::LEFT_CENTER, format!("{}  ·  {share:.1} %", format_size(b.size)), FontId::proportional(11.5), theme::text().gamma_multiply(0.7));
            }
            let inner = egui::Rect::from_min_max(r.min + vec2(6.0, 50.0), r.max - vec2(6.0, 6.0));
            let mut on_child = false;
            let kids: Vec<&treemap::Block> = b.children.iter().filter(|c| c.size > 0).take(60).collect();
            if !kids.is_empty() && inner.width() > 60.0 && inner.height() > 40.0 {
                let ks: Vec<u64> = kids.iter().map(|c| c.size).collect();
                for (j, (c, cr)) in kids.iter().zip(treemap::squarify(&ks, inner)).enumerate() {
                    let cr = cr.shrink(1.5);
                    if cr.width() < 2.0 || cr.height() < 2.0 {
                        continue;
                    }
                    let cresp = ui.interact(cr, ui.scope_id().with(("map", k, j)), Sense::click());
                    let shade = if j % 2 == 0 { 0.32 } else { 0.22 };
                    let fill = if cresp.hovered() { base.lerp_to_gamma(theme::gold(), 0.45) } else { base.lerp_to_gamma(theme::bg(), shade) };
                    ui.painter().rect(cr, theme::R_ITEM, fill, Stroke::new(1.0, if cresp.hovered() { theme::gold_bright() } else { Color32::TRANSPARENT }), egui::StrokeKind::Inside);
                    if cr.width() > 60.0 && cr.height() > 30.0 {
                        let p = ui.painter().with_clip_rect(cr.shrink(4.0));
                        p.text(cr.min + vec2(7.0, 11.0), Align2::LEFT_CENTER, &c.name, FontId::proportional(12.0), theme::text());
                        p.text(cr.min + vec2(7.0, 25.0), Align2::LEFT_CENTER, format_size(c.size), FontId::proportional(10.5), theme::text().gamma_multiply(0.6));
                    }
                    let cresp = cresp.on_hover_text(format!("{}\n{}", c.name, format_size(c.size)));
                    on_child |= cresp.hovered();
                    if cresp.clicked() {
                        go = Some(if c.is_dir { c.path.clone() } else { b.path.clone() });
                    }
                    if cresp.double_clicked() && !c.is_dir {
                        open = Some(c.path.clone());
                    }
                }
            }
            if on_child {
                continue;
            }
            let resp = resp.on_hover_text(format!("{}\n{}  ·  {share:.1} %", b.name, format_size(b.size)));
            if resp.clicked() && b.is_dir {
                go = Some(b.path.clone());
            }
            if resp.double_clicked() && !b.is_dir {
                open = Some(b.path.clone());
            }
        }
        if let Some(p) = go {
            self.navigate(&ctx, Some(p));
        }
        if let Some(p) = open {
            fsops::open(&p);
        }
    }
}
