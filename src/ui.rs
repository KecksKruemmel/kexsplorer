use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;

use eframe::egui::{
    self, Align, Align2, Color32, FontId, Key, Margin, Rect, RichText, Sense, Stroke,
    TextureHandle, Vec2, pos2, vec2,
};

use crate::app::{Action, App, Dialog, SortKey, display_name, file_name, resolve_address, thousands};
use crate::fsops::{self, Item};
use crate::icons::{self, Icon};
use crate::kit::{self, sprache::tr};
use crate::settings::ViewMode;
use crate::theme;
use crate::kit::sprache::tf;

const TILE_W: f32 = 128.0;
const TILE_H: f32 = 150.0;
const THUMB: f32 = 96.0;

impl App {
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let device = theme::device();
        let fill = |c: Color32| if device { Color32::TRANSPARENT } else { c };
        let side = if device { 32 } else { 10 };
        if device {
            let all = ui.max_rect();
            kit::plate(ui.painter(), all);
            kit::plate_edge(ui.painter(), all);
            kit::screws(ui.painter(), all, 15.0);
        } else {
            ui.painter().rect_filled(ui.max_rect(), 0.0, theme::bg());
        }
        egui::Panel::top("title")
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(fill(theme::bg())).inner_margin(Margin { left: side, right: if device { 26 } else { 0 }, top: 0, bottom: 0 }))
            .show(ui, |ui| self.title_bar(ui));
        egui::Panel::top("tools")
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(fill(theme::bg())).inner_margin(if device { Margin::symmetric(16, 6) } else { Margin { left: 10, right: 10, top: 2, bottom: 8 } }))
            .show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status")
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(fill(theme::bg())).inner_margin(Margin::symmetric(if device { 32 } else { 12 }, 5)))
            .show(ui, |ui| self.status_bar(ui));
        egui::Panel::left("side")
            .resizable(true)
            .default_size(if device { 200.0 } else { 212.0 })
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(fill(theme::bg())).inner_margin(Margin { left: if device { 14 } else { 8 }, right: 8, top: 6, bottom: 8 }))
            .show(ui, |ui| self.sidebar(ui));
        if self.settings.preview && self.preview.is_some() {
            egui::Panel::right("preview")
                .resizable(true)
                .default_size(300.0)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(fill(theme::bg())).inner_margin(Margin::same(14)))
                .show(ui, |ui| self.preview_panel(ui));
        }
        egui::CentralPanel::default()
            .frame(if device {
                egui::Frame::new().inner_margin(Margin::symmetric(16, 12))
            } else {
                let right = if self.settings.preview && self.preview.is_some() { 0 } else { 10 };
                egui::Frame::new().fill(theme::panel()).stroke(Stroke::new(1.0, theme::line())).corner_radius(theme::R_SURFACE).inner_margin(Margin::symmetric(8, 6)).outer_margin(Margin { left: 0, right, top: 0, bottom: 0 })
            })
            .show(ui, |ui| {
                if device {
                    kit::well(ui.painter(), ui.max_rect().expand2(vec2(8.0, 8.0)));
                }
                if self.searching() {
                    self.results_list(ui);
                } else if self.other.is_some() {
                    self.split_view(ui);
                } else {
                    self.pane_content(ui, true);
                }
                self.drop_hint(ui);
            });
        self.palette_window(&ctx);
        self.dialogs(&ctx);
        self.tool_windows(&ctx);
    }

    fn pane_content(&mut self, ui: &mut egui::Ui, active: bool) {
        if self.cur().path.is_none() {
            self.this_pc(ui);
        } else if self.settings.view == ViewMode::Map && active {
            self.map_view(ui);
        } else if self.settings.view == ViewMode::Grid {
            self.grid(ui);
        } else {
            self.file_list(ui);
        }
    }

    fn split_view(&mut self, ui: &mut egui::Ui) {
        let full = ui.available_rect_before_wrap();
        ui.allocate_rect(full, Sense::hover());
        let mid = full.center().x;
        let sides = [
            Rect::from_min_max(full.min, pos2(mid - 4.0, full.max.y)),
            Rect::from_min_max(pos2(mid + 4.0, full.min.y), full.max),
        ];
        ui.painter().line_segment([pos2(mid, full.top()), pos2(mid, full.bottom())], Stroke::new(1.0, theme::line()));
        let mut activate = false;
        for (k, rect) in sides.into_iter().enumerate() {
            let active = (k == 1) == self.right_active;
            if !active {
                self.swap_panes();
            }
            let pressed = ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| rect.contains(p)));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt(("pane", k)));
            let head = Rect::from_min_size(rect.min, vec2(rect.width(), 26.0));
            let title = self.cur().path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| tr("Dieser PC").into());
            if active {
                child.painter().rect_filled(head, theme::R_ITEM, theme::card());
            }
            icons::folder_solid(child.painter(), Rect::from_min_size(head.min + vec2(8.0, 5.0), vec2(16.0, 16.0)));
            child.painter().with_clip_rect(head.shrink(4.0)).text(head.left_center() + vec2(32.0, 0.0), Align2::LEFT_CENTER, title, FontId::proportional(12.5), if active { theme::text() } else { theme::muted() });
            child.add_space(32.0);
            self.pane_content(&mut child, active);
            if !active {
                self.swap_panes();
                activate |= pressed;
            }
        }
        if activate {
            self.swap_panes();
            self.right_active = !self.right_active;
        }
    }

    fn title_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            ui.set_height(38.0);
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.add(egui::Image::new(&self.logo).fit_to_exact_size(vec2(20.0, 20.0)));
            ui.add_space(6.0);
            let mut close = None;
            for i in 0..self.tabs.len() {
                let active = i == self.current;
                let title = truncate(&self.tabs[i].title(), 22);
                let device = theme::device();
                let fill = if active && !device { theme::soft(true) } else { Color32::TRANSPARENT };
                let under = ui.painter().add(egui::Shape::Noop);
                let inner = egui::Frame::new()
                    .fill(fill)
                    .corner_radius(theme::R_CONTROL)
                    .inner_margin(if device { Margin { left: 12, right: 6, top: 7, bottom: 7 } } else { Margin { left: 12, right: 8, top: 4, bottom: 4 } })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let color = if active { theme::text() } else { theme::muted() };
                            let label = ui.add(egui::Label::new(RichText::new(title).color(color)).sense(Sense::click()));
                            if label.clicked() {
                                self.current = i;
                            }
                            if label.middle_clicked() {
                                close = Some(i);
                            }
                            if self.tabs.len() > 1 && icons::small(ui, Icon::Close, theme::muted(), tr("Tab schließen (Strg+W)")) {
                                close = Some(i);
                            }
                        });
                    });
                let resp = inner.response.interact(Sense::click());
                if theme::device() {
                    let face = inner.response.rect.shrink2(vec2(1.0, 4.0));
                    ui.painter().set(under, kit::key_shape(face, resp.is_pointer_button_down_on(), f32::from(resp.hovered()), f32::from(active)));
                } else if !active && resp.hovered() {
                    ui.painter().rect_filled(inner.response.rect, theme::R_CONTROL, theme::soft(false));
                }
                if resp.clicked() {
                    self.current = i;
                }
                if resp.middle_clicked() {
                    close = Some(i);
                }
            }
            ui.add_space(2.0);
            if icons::small(ui, Icon::Plus, theme::muted(), tr("Neuer Tab (Strg+T)")) {
                let p = self.cur().path.clone();
                self.new_tab(&ctx, p);
            }
            if let Some(i) = close {
                self.close_tab(i);
            }
            let pill = if self.update.is_some() { 120.0 } else { 0.0 };
            let rest = ui.available_width() - if theme::device() { 3.0 * 36.0 } else { 3.0 * 44.0 } - 44.0 - pill;
            crate::window::drag_area(ui, rest);
            if let Some(v) = &self.update {
                let b = egui::Button::new(RichText::new(format!("Update {v}")).size(12.0).strong().color(theme::bg())).fill(theme::gold()).corner_radius(theme::R_CONTROL);
                if ui.add_sized([112.0, 24.0], b).on_hover_text(tr("Neue Version auf GitHub ansehen")).clicked() {
                    fsops::open(Path::new(crate::update::RELEASES));
                }
            }
            let (r, resp) = ui.allocate_exact_size(vec2(40.0, 38.0), Sense::click());
            let c = if resp.hovered() || self.settings_open { theme::text() } else { theme::muted() };
            icons::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(18.0)), Icon::Settings, c);
            if resp.on_hover_text(tr("Einstellungen")).clicked() {
                self.settings_open = !self.settings_open;
            }
            crate::window::caption_buttons(ui);
        });
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let (can_back, can_fwd, has_parent) = {
                let t = self.cur();
                (!t.back.is_empty(), !t.forward.is_empty(), t.path.is_some())
            };
            if icons::button(ui, Icon::Back, false, can_back, tr("Zurück (Alt+←)")) {
                self.go_back(&ctx);
            }
            if icons::button(ui, Icon::Forward, false, can_fwd, tr("Vor (Alt+→)")) {
                self.go_forward(&ctx);
            }
            if icons::button(ui, Icon::Up, false, has_parent, tr("Hoch (Alt+↑)")) {
                self.go_up(&ctx);
            }
            if icons::button(ui, Icon::Refresh, false, true, tr("Neu laden (F5)")) {
                self.refresh(&ctx);
            }
            ui.add_space(8.0);

            let right_w = 300.0 + 96.0 + 2.0 * 30.0 + 36.0;
            let addr_w = (ui.available_width() - right_w).max(160.0);
            self.address_bar(ui, addr_w);
            ui.add_space(8.0);
            self.search_box(ui);
            ui.add_space(8.0);

            let modes = [ViewMode::List, ViewMode::Grid, ViewMode::Map];
            let current = modes.iter().position(|m| *m == self.settings.view).unwrap_or(0);
            if let Some(k) = icons::segmented(ui, &[(Icon::List, tr("Liste (Strg+1)")), (Icon::Grid, tr("Kacheln (Strg+2)")), (Icon::Map, tr("Speicher-Karte (Strg+3)"))], current) {
                self.settings.view = modes[k];
                self.settings.save();
            }
            ui.add_space(4.0);
            if icons::button(ui, Icon::Split, self.other.is_some(), true, tr("Zwei Ordner nebeneinander (Strg+D)")) {
                self.toggle_split(&ctx);
            }
            if icons::button(ui, Icon::Preview, self.settings.preview, true, tr("Vorschau (Alt+P)")) {
                self.settings.preview = !self.settings.preview;
                self.settings.save();
            }
        });
    }

    fn address_bar(&mut self, ui: &mut egui::Ui, width: f32) {
        let ctx = ui.ctx().clone();
        let editing = self.cur().editing_address;
        if editing {
            let tab = &mut self.tabs[self.current];
            let r = sunken(
                ui,
                egui::TextEdit::singleline(&mut tab.address)
                    .desired_width(width)
                    .margin(Margin::symmetric(8, 5))
                    .hint_text(tr("Pfad oder \\\\server\\freigabe")),
            );
            if !r.has_focus() && !r.lost_focus() {
                r.request_focus();
            }
            if r.lost_focus() {
                tab.editing_address = false;
                if ui.input(|i| i.key_pressed(Key::Enter)) {
                    let text = tab.address.trim().trim_matches('"').to_string();
                    if text.is_empty() || text.eq_ignore_ascii_case(tr("Dieser PC")) {
                        self.navigate(&ctx, None);
                    } else if let Some(p) = resolve_address(&text) {
                        let p = PathBuf::from(p);
                        if p.is_file() {
                            fsops::open(&p);
                        } else {
                            self.navigate(&ctx, Some(p));
                        }
                    }
                } else {
                    tab.address = crate::app::address_of(&tab.path);
                }
            }
            return;
        }

        let path = self.cur().path.clone();
        let mut go: Option<Option<PathBuf>> = None;
        let device = theme::device();
        let under = ui.painter().add(egui::Shape::Noop);
        let frame = egui::Frame::new()
            .fill(if device { Color32::TRANSPARENT } else { theme::panel() })
            .stroke(if device { Stroke::NONE } else { Stroke::new(1.0, theme::line()) })
            .corner_radius(theme::R_CONTROL)
            .inner_margin(Margin::symmetric(6, 2));
        let resp = frame
            .show(ui, |ui| {
                ui.set_width(width - 12.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let (pc_rect, pc) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                    icons::paint(ui.painter(), pc_rect.shrink(3.0), Icon::Pc, if pc.hovered() || path.is_none() { theme::text() } else { theme::muted() });
                    if pc.on_hover_text(tr("Dieser PC")).clicked() {
                        go = Some(None);
                    }
                    if let Some(p) = &path {
                        let chain: Vec<&Path> = p.ancestors().collect::<Vec<_>>().into_iter().rev().collect();
                        let skip = chain.len().saturating_sub(6);
                        if skip > 0 {
                            ui.label(RichText::new("›  …").color(theme::muted()));
                        }
                        for (k, a) in chain.iter().enumerate().skip(skip) {
                            ui.label(RichText::new("›").color(theme::muted()));
                            let name = a
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| a.display().to_string().trim_end_matches('\\').to_string());
                            if crumb(ui, &name, k == chain.len() - 1) {
                                go = Some(Some(a.to_path_buf()));
                            }
                        }
                    }
                    let rest = ui.allocate_response(vec2(ui.available_width(), 22.0), Sense::click());
                    if rest.clicked() {
                        self.tabs[self.current].editing_address = true;
                    }
                    rest.on_hover_cursor(egui::CursorIcon::Text);
                });
            })
            .response;
        if device {
            ui.painter().set(under, kit::well_shape(resp.rect));
        }
        if let Some(target) = go {
            self.navigate(&ctx, target);
        }
    }

    fn search_box(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let here = self.search_here;
        let hint = if here { tr("In diesem Ordner suchen") } else { tr("Überall suchen  (Strg+F)") };
        let (glass, _) = ui.allocate_exact_size(vec2(20.0, 28.0), Sense::hover());
        icons::paint(ui.painter(), glass.shrink2(vec2(0.0, 5.0)), Icon::Search, if self.searching() { theme::text() } else { theme::muted() });
        let search = sunken(
            ui,
            egui::TextEdit::singleline(&mut self.search)
                .desired_width(230.0)
                .margin(Margin::symmetric(8, 5))
                .hint_text(hint),
        );
        if std::mem::take(&mut self.focus_search) {
            search.request_focus();
        }
        if search.changed() {
            self.run_search(&ctx);
        }
        if search.has_focus() && !self.results.is_empty() {
            if ui.input(|i| i.key_pressed(Key::ArrowDown)) {
                self.result_selected = Some(0);
                search.surrender_focus();
            }
            if ui.input(|i| i.key_pressed(Key::Enter)) {
                let h = &self.results[self.result_selected.unwrap_or(0)];
                let (p, d) = (h.path.clone(), h.is_dir);
                self.open_item(&ctx, p, d);
            }
        }
        let scope_icon = if here { Icon::Folder } else { Icon::Globe };
        let tip = if here { tr("Sucht nur im aktuellen Ordner") } else { tr("Sucht auf allen Laufwerken") };
        if icons::button(ui, scope_icon, here, true, tip) {
            self.search_here = !self.search_here;
            if self.searching() {
                self.run_search(&ctx);
            }
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let current = self.cur().path.clone();
            let mut go: Option<Option<PathBuf>> = None;
            let mut unpin = None;

            section(ui, tr("Orte"));
            if side_item(ui, Icon::Pc, tr("Dieser PC"), current.is_none()) {
                go = Some(None);
            }
            for (label, path) in &self.places {
                if side_item(ui, icons::for_place(label), tr(label), current.as_deref() == Some(path.as_path())) {
                    go = Some(Some(path.clone()));
                }
            }

            section(ui, tr("Laufwerke"));
            for (root, kind) in fsops::drives() {
                let icon = if kind == fsops::DRIVE_REMOTE { Icon::Network } else { Icon::Drive };
                let label = root.display().to_string();
                if side_item(ui, icon, &label, current.as_deref() == Some(root.as_path())) {
                    go = Some(Some(root));
                }
            }

            section(ui, tr("Favoriten"));
            if self.settings.favorites.is_empty() {
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.label(RichText::new(tr("Rechtsklick auf einen Ordner,\ndann „Zu Favoriten“")).small().color(theme::muted()));
                });
            }
            for fav in &self.settings.favorites {
                let sel = current.as_deref() == Some(fav.as_path());
                let r = side_item_resp(ui, Icon::Star, &display_name(fav), sel).on_hover_text(fav.display().to_string());
                if r.clicked() {
                    go = Some(Some(fav.clone()));
                }
                r.context_menu(|ui| {
                    if ui.button(tr("Aus Favoriten entfernen")).clicked() {
                        unpin = Some(fav.clone());
                        ui.close();
                    }
                });
            }

            if !self.settings.recent.is_empty() {
                section(ui, tr("Zuletzt"));
                for p in self.settings.recent.iter().take(6) {
                    if side_item_resp(ui, Icon::Recent, &display_name(p), false)
                        .on_hover_text(p.display().to_string())
                        .clicked()
                    {
                        go = Some(Some(p.clone()));
                    }
                }
            }

            if let Some(p) = unpin {
                self.toggle_favorite(&p);
            }
            if let Some(target) = go {
                self.navigate(&ctx, target);
            }
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            if self.searching() {
                if self.searching_now {
                    ui.spinner();
                }
                ui.label(tf!("{} Treffer", thousands(self.result_total)));
                ui.label(RichText::new(format!("{} ms", self.result_ms)).monospace().color(theme::muted()));
                if self.result_total > self.results.len() {
                    ui.label(RichText::new(tf!("beste {} angezeigt", self.results.len())).color(theme::muted()));
                }
            } else {
                let t = self.cur();
                ui.label(plural(t.view.len(), tr("Element"), tr("Elemente")));
                let sel: Vec<&Item> = t.view.iter().map(|&i| &t.items[i]).filter(|i| t.selection.contains(&i.path)).collect();
                if !sel.is_empty() {
                    let bytes: u64 = sel.iter().map(|i| i.size).sum();
                    let mut text = tf!("{} ausgewählt", sel.len());
                    if bytes > 0 {
                        text.push_str(&format!(" · {}", fsops::format_size(bytes)));
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new(text).color(theme::text()));
                }
                if let Some((_, Some(g))) = &self.git {
                    ui.add_space(14.0);
                    let changes = if g.count == 0 { tr("sauber").to_string() } else { plural(g.count, tr("Änderung"), tr("Änderungen")) };
                    ui.label(RichText::new(format!("Git {} · {changes}", g.branch)).color(theme::muted()));
                }
            }
            if let Some((msg, at)) = &self.status
                && at.elapsed().as_secs() < 4
            {
                ui.add_space(14.0);
                ui.label(RichText::new(msg.as_str()).color(theme::text()));
                ctx.request_repaint_after(Duration::from_millis(500));
            }
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                let (building, count) = {
                    let st = self.index.lock().unwrap_or_else(|e| e.into_inner());
                    (st.building, st.index.as_ref().map_or(0, |i| i.entries.len()))
                };
                if building {
                    ui.spinner();
                    ctx.request_repaint_after(Duration::from_millis(300));
                    let n = self.progress.load(Ordering::Relaxed);
                    let text = if count > 0 && n == 0 {
                        tf!("{} im Index · wird aktualisiert", thousands(count))
                    } else {
                        tf!("Index wird aufgebaut · {}", thousands(n))
                    };
                    ui.label(RichText::new(text).color(theme::muted()));
                } else {
                    if ui
                        .add(egui::Button::new(RichText::new(tr("Index neu")).small().color(theme::muted())).frame(false))
                        .on_hover_text(tr("Alle festen Laufwerke neu einlesen"))
                        .clicked()
                    {
                        self.start_index(&ctx, true);
                    }
                    ui.label(RichText::new(tf!("{} im Index", thousands(count))).color(theme::muted()));
                }
                let mut hidden = self.settings.show_hidden;
                if ui.checkbox(&mut hidden, tr("Versteckte")).on_hover_text(tr("Strg+H")).changed() {
                    self.settings.show_hidden = hidden;
                    self.settings.save();
                    self.tab().resort(hidden);
                }
            });
        });
    }

    fn header(&mut self, ui: &mut egui::Ui, cols: &[f32; 4]) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), theme::row_h()), Sense::hover());
        let labels = [
            (tr("Name"), SortKey::Name),
            (tr("Geändert"), SortKey::Modified),
            (tr("Typ"), SortKey::Kind),
            (tr("Größe"), SortKey::Size),
        ];
        let mut x = rect.left();
        let mut changed = false;
        let painter = ui.painter_at(rect);
        let tab = &mut self.tabs[self.current];
        for (k, (label, key)) in labels.iter().enumerate() {
            if cols[k] == 0.0 {
                continue;
            }
            let cell = Rect::from_min_size(pos2(x, rect.top()), vec2(cols[k], theme::row_h()));
            let r = ui.interact(cell, ui.scope_id().with(("hdr", k)), Sense::click());
            let arrow = match (tab.sort == *key, tab.ascending) {
                (true, true) => "  ↑",
                (true, false) => "  ↓",
                _ => "",
            };
            let color = if r.hovered() || tab.sort == *key { theme::text() } else { theme::muted() };
            let (anchor, px) = if k == 3 { (Align2::RIGHT_CENTER, cell.right() - 10.0) } else { (Align2::LEFT_CENTER, x + 10.0) };
            painter.text(pos2(px, rect.center().y), anchor, format!("{label}{arrow}"), FontId::proportional(12.0), color);
            if r.clicked() {
                if tab.sort == *key {
                    tab.ascending = !tab.ascending;
                } else {
                    tab.sort = *key;
                    tab.ascending = true;
                }
                changed = true;
            }
            x += cols[k];
        }
        ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, theme::line()));
        if changed {
            let show = self.settings.show_hidden;
            self.tab().resort(show);
        }
    }

    fn empty_or_error(&self, ui: &mut egui::Ui) -> bool {
        let tab = self.cur();
        if tab.loading && tab.items.is_empty() {
            centered_note(ui, tr("Lade…"), true);
            return true;
        }
        if let Some(err) = &tab.error {
            centered_note(ui, &tf!("Ordner nicht lesbar\n{err}"; err), false);
            return true;
        }
        if tab.view.is_empty() {
            centered_note(ui, tr("Dieser Ordner ist leer"), false);
            return true;
        }
        false
    }

    fn file_list(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let total_w = ui.available_width();
        let kind_w = if total_w >= 530.0 { 100.0 } else { 0.0 };
        let date_w = if total_w >= 430.0 { 150.0 } else { 0.0 };
        let cols = [(total_w - date_w - kind_w - 100.0).max(120.0), date_w, kind_w, 100.0];
        self.header(ui, &cols);
        let bg = ui.interact(ui.available_rect_before_wrap(), ui.scope_id().with("bg"), Sense::click());
        let mut action = None;
        if !self.empty_or_error(ui) {
            let n = self.cur().view.len();
            let scroll_to = if self.cur().scroll_to_cursor { self.cur().cursor } else { None };
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show_rows(ui, theme::row_h(), n, |ui, range| {
                    for row in range {
                        let Some(item) = self.cur().item_at(row).cloned() else { continue };
                        let (rect, r) = ui.allocate_exact_size(vec2(total_w, theme::row_h()), Sense::click_and_drag());
                        if scroll_to == Some(row) {
                            r.scroll_to_me(None);
                        }
                        let tab = self.cur();
                        let selected = tab.selection.contains(&item.path);
                        let focused = tab.cursor == Some(row);
                        paint_row_bg(ui, rect, selected, focused, r.hovered());
                        let icon = if item.is_dir { None } else { self.icon_for(&ctx, &item.path, false) };
                        let p = ui.painter_at(rect);
                        let name_rect = Rect::from_min_max(rect.min, pos2(rect.left() + cols[0] - 8.0, rect.bottom()));
                        draw_icon(&ui.painter_at(name_rect), icon.as_ref(), pos2(rect.left() + 10.0, rect.center().y), 18.0, item.is_dir);
                        let color = if item.hidden { theme::muted() } else { theme::text() };
                        let name_galley = ui.painter_at(name_rect).text(pos2(rect.left() + 36.0, rect.center().y), Align2::LEFT_CENTER, &item.name, FontId::proportional(13.5), color);
                        if let Some(mark) = self.git_mark(&item.path) {
                            let (label, c) = git_style(mark);
                            ui.painter_at(name_rect).text(pos2(name_galley.right() + 8.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(11.0), c);
                        }
                        let mut x = rect.left() + cols[0];
                        if cols[1] > 0.0 {
                            let date = item.modified.map(fsops::format_time).unwrap_or_default();
                            p.text(pos2(x + 10.0, rect.center().y), Align2::LEFT_CENTER, date, FontId::monospace(11.5), theme::muted());
                        }
                        x += cols[1];
                        if cols[2] > 0.0 {
                            p.text(pos2(x + 10.0, rect.center().y), Align2::LEFT_CENTER, fsops::type_label(&item), FontId::proportional(12.5), theme::muted());
                        }
                        x += cols[2];
                        if !item.is_dir {
                            p.text(pos2(x + cols[3] - 10.0, rect.center().y), Align2::RIGHT_CENTER, fsops::format_size(item.size), FontId::monospace(11.5), theme::muted());
                        } else if self.settings.folder_sizes && item.drive.is_none() && crate::archive::split(&item.path).is_none() {
                            let text = match self.sizes.get(&item.path) {
                                Some(s) => fsops::format_size(s),
                                None => "…".to_string(),
                            };
                            p.text(pos2(x + cols[3] - 10.0, rect.center().y), Align2::RIGHT_CENTER, text, FontId::monospace(11.5), theme::muted());
                        }
                        if let Some(a) = self.item_interaction(ui, &r, row, &item) {
                            action = Some(a);
                        }
                    }
                });
        }
        self.tab().scroll_to_cursor = false;
        self.background_menu(&bg, &mut action);
        self.apply(&ctx, action);
    }

    fn grid(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let bg = ui.interact(ui.available_rect_before_wrap(), ui.scope_id().with("bg"), Sense::click());
        let mut action = None;
        if !self.empty_or_error(ui) {
            let total_w = ui.available_width();
            let cols = ((total_w / TILE_W).floor() as usize).max(1);
            self.grid_cols = cols;
            let gap = (total_w - cols as f32 * TILE_W) / cols as f32;
            let n = self.cur().view.len();
            let rows = n.div_ceil(cols);
            let scroll_to = if self.cur().scroll_to_cursor { self.cur().cursor } else { None };
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show_rows(ui, TILE_H, rows, |ui, range| {
                    for r_i in range {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for c in 0..cols {
                                let row = r_i * cols + c;
                                let Some(item) = self.cur().item_at(row).cloned() else { break };
                                let (rect, r) = ui.allocate_exact_size(vec2(TILE_W, TILE_H - 6.0), Sense::click_and_drag());
                                if scroll_to == Some(row) {
                                    r.scroll_to_me(None);
                                }
                                let tab = self.cur();
                                let selected = tab.selection.contains(&item.path);
                                let focused = tab.cursor == Some(row);
                                let bg = if selected { theme::row_selected() } else if r.hovered() { theme::row_hover() } else { Color32::TRANSPARENT };
                                ui.painter().rect_filled(rect, theme::R_CONTROL, bg);
                                if focused && (theme::device() || !selected) {
                                    ui.painter().rect_stroke(rect, theme::R_CONTROL, Stroke::new(1.0, theme::gold_dim()), egui::StrokeKind::Inside);
                                }
                                let thumb_rect = Rect::from_center_size(pos2(rect.center().x, rect.top() + 8.0 + THUMB / 2.0), Vec2::splat(THUMB));
                                let tex = if item.is_dir { None } else { self.thumb_for(&ctx, &item.path, 128).or_else(|| self.icon_for(&ctx, &item.path, false)) };
                                draw_fitted(ui, tex.as_ref(), thumb_rect, item.is_dir);
                                let color = if item.hidden { theme::muted() } else { theme::text() };
                                let mut job = egui::text::LayoutJob::single_section(item.name.clone(), egui::TextFormat::simple(FontId::proportional(12.5), color));
                                job.wrap = egui::text::TextWrapping { max_width: TILE_W - 12.0, max_rows: 2, break_anywhere: true, overflow_character: Some('…') };
                                job.halign = Align::Center;
                                let galley = ui.painter().layout_job(job);
                                ui.painter().galley(pos2(rect.center().x, thumb_rect.bottom() + 8.0), galley, color);
                                if let Some(a) = self.item_interaction(ui, &r, row, &item) {
                                    action = Some(a);
                                }
                            }
                        });
                    }
                });
        }
        self.tab().scroll_to_cursor = false;
        self.background_menu(&bg, &mut action);
        self.apply(&ctx, action);
    }

    fn item_interaction(&self, ui: &egui::Ui, r: &egui::Response, row: usize, item: &Item) -> Option<Action> {
        let mut action = None;
        let mods = ui.input(|i| i.modifiers);
        if r.clicked() {
            action = Some(Action::Click { row, ctrl: mods.ctrl, shift: mods.shift });
        }
        if r.secondary_clicked() {
            action = Some(Action::ContextSelect(row));
        }
        if r.double_clicked() {
            action = Some(Action::Open(item.path.clone(), item.is_dir));
        }
        r.context_menu(|ui| {
            let mut targets = self.cur().selected_paths();
            if !targets.contains(&item.path) {
                targets = vec![item.path.clone()];
            }
            if let Some(a) = item_menu(ui, &item.path, item.is_dir, targets, false, self.settings.favorites.contains(&item.path)) {
                action = Some(a);
            }
        });
        action
    }

    fn background_menu(&self, bg: &egui::Response, action: &mut Option<Action>) {
        let Some(dir) = self.cur().path.clone() else { return };
        if bg.clicked() && action.is_none() {
            *action = Some(Action::Click { row: usize::MAX, ctrl: false, shift: false });
        }
        bg.context_menu(|ui| {
            if ui.button(tr("Neuer Ordner     Strg+Umschalt+N")).clicked() {
                *action = Some(Action::NewFolder);
                ui.close();
            }
            if ui.button(tr("Einfügen     Strg+V")).clicked() {
                *action = Some(Action::Paste(dir.clone()));
                ui.close();
            }
            if ui.button(tr("Duplikate hier suchen")).clicked() {
                *action = Some(Action::FindDupes(dir.clone()));
                ui.close();
            }
            ui.separator();
            if ui.button(tr("Terminal hier")).clicked() {
                *action = Some(Action::Terminal(dir.clone()));
                ui.close();
            }
            if ui.button(tr("Im Windows-Explorer öffnen")).clicked() {
                *action = Some(Action::SystemExplorer(dir.clone()));
                ui.close();
            }
            if ui.button(tr("Eigenschaften")).clicked() {
                *action = Some(Action::Properties(dir.clone()));
                ui.close();
            }
        });
    }

    fn this_pc(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut action = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(12.0);
            ui.label(RichText::new(tr("Laufwerke")).size(15.0).strong().color(theme::text()));
            ui.add_space(10.0);
            if self.cur().loading && self.cur().items.is_empty() {
                ui.spinner();
            }
            let items: Vec<Item> = self.cur().items.clone();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                for item in &items {
                    let Some(info) = &item.drive else { continue };
                    let (rect, r) = ui.allocate_exact_size(vec2(300.0, 84.0), Sense::click());
                    if theme::device() {
                        kit::card(ui.painter(), rect, if r.hovered() { theme::card().lerp_to_gamma(Color32::WHITE, 0.08) } else { theme::card() });
                    } else {
                        let fill = if r.hovered() { theme::row_hover() } else { theme::card() };
                        ui.painter().rect(rect, theme::R_SURFACE, fill, Stroke::new(1.0, theme::line()), egui::StrokeKind::Inside);
                    }
                    let icon = self.icon_for(&ctx, &item.path, true);
                    draw_icon(ui.painter(), icon.as_ref(), pos2(rect.left() + 16.0, rect.top() + 30.0), 34.0, true);
                    let name = format!("{} ({})", info.label, item.name.trim_end_matches('\\'));
                    ui.painter().text(pos2(rect.left() + 62.0, rect.top() + 22.0), Align2::LEFT_CENTER, name, FontId::proportional(14.0), theme::text());
                    if info.total > 0 {
                        let used = 1.0 - info.free as f32 / info.total as f32;
                        let bar = Rect::from_min_size(pos2(rect.left() + 62.0, rect.top() + 41.0), vec2(rect.width() - 80.0, 6.0));
                        let fill_color = if used > 0.9 { theme::danger() } else { theme::gold() };
                        if theme::device() {
                            let lit = if used > 0.9 { theme::danger() } else { kit::now().accent };
                            kit::meter(ui.painter(), bar.translate(vec2(2.0, 0.0)), used, lit);
                        } else {
                            ui.painter().rect_filled(bar, theme::R_ITEM, theme::line());
                            ui.painter().rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * used, bar.height())), theme::R_ITEM, fill_color);
                        }
                        let text = tf!("{} frei von {}", fsops::format_size(info.free), fsops::format_size(info.total));
                        ui.painter().text(pos2(rect.left() + 62.0, rect.top() + 63.0), Align2::LEFT_CENTER, text, FontId::monospace(11.5), theme::muted());
                    }
                    if r.clicked() {
                        action = Some(Action::Navigate(Some(item.path.clone())));
                    }
                    r.context_menu(|ui| {
                        if ui.button(tr("In neuem Tab öffnen")).clicked() {
                            action = Some(Action::OpenInTab(item.path.clone()));
                            ui.close();
                        }
                        if ui.button(tr("Eigenschaften")).clicked() {
                            action = Some(Action::Properties(item.path.clone()));
                            ui.close();
                        }
                    });
                }
            });

            ui.add_space(28.0);
            ui.label(RichText::new(tr("Tastenkürzel")).size(15.0).strong().color(theme::text()));
            ui.add_space(8.0);
            for (keys, text) in [
                (tr("Strg+F"), tr("Sofort-Suche über alle Laufwerke")),
                (tr("Strg+P"), tr("Zu jedem Ordner springen")),
                (tr("ext:png typ:ordner"), tr("Filter in der Suche")),
                (tr("Strg+2"), tr("Kachelansicht mit Vorschaubildern")),
            ] {
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(theme::card())
                        .stroke(Stroke::new(1.0, theme::line()))
                        .corner_radius(theme::R_ITEM)
                        .inner_margin(Margin::symmetric(6, 1))
                        .show(ui, |ui| ui.label(RichText::new(keys).monospace().size(11.5).color(theme::text())));
                    ui.add_space(6.0);
                    ui.label(RichText::new(text).color(theme::muted()));
                });
                ui.add_space(2.0);
            }
        });
        self.apply(&ctx, action);
    }

    fn results_list(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if !self.index_ready() {
            centered_note(ui, tr("Index wird beim ersten Start aufgebaut…"), true);
            return;
        }
        if self.results.is_empty() && !self.searching_now {
            centered_note(ui, tr("Nichts gefunden"), false);
            return;
        }
        let total_w = ui.available_width();
        let row_h = 38.0;
        let mut action = None;
        let n = self.results.len();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, row_h, n, |ui, range| {
                for row in range {
                    let (path, is_dir) = {
                        let h = &self.results[row];
                        (h.path.clone(), h.is_dir)
                    };
                    let (rect, r) = ui.allocate_exact_size(vec2(total_w, row_h), Sense::click());
                    let selected = self.result_selected == Some(row);
                    paint_row_bg(ui, rect, selected, false, r.hovered());
                    let icon = if is_dir { None } else { self.icon_for(&ctx, &path, false) };
                    let p = ui.painter_at(rect);
                    draw_icon(&p, icon.as_ref(), pos2(rect.left() + 10.0, rect.center().y), 22.0, is_dir);
                    let name = file_name(&path);
                    let terms: Vec<String> = self.search.split_whitespace().filter(|t| !t.contains(':')).map(str::to_lowercase).collect();
                    let job = highlight(&name, &terms, FontId::proportional(13.5));
                    let galley = ui.painter().layout_job(job);
                    p.galley(pos2(rect.left() + 42.0, rect.top() + 3.0), galley, theme::text());
                    let parent = path.parent().map(|p| p.display().to_string()).unwrap_or_default();
                    p.text(pos2(rect.left() + 42.0, rect.bottom() - 10.0), Align2::LEFT_CENTER, parent, FontId::proportional(11.5), theme::muted());
                    if r.clicked() || r.secondary_clicked() {
                        action = Some(Action::ResultClick(row));
                    }
                    if r.double_clicked() {
                        action = Some(Action::Open(path.clone(), is_dir));
                    }
                    r.context_menu(|ui| {
                        if let Some(a) = item_menu(ui, &path, is_dir, vec![path.clone()], true, self.settings.favorites.contains(&path)) {
                            action = Some(a);
                        }
                    });
                }
            });
        self.apply(&ctx, action);
    }

    fn preview_panel(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let Some(path) = self.preview.as_ref().map(|p| p.path.clone()) else { return };
        let item = if self.searching() {
            None
        } else {
            self.cur().cursor_item().cloned()
        };
        let is_dir = item.as_ref().map_or_else(|| path.is_dir(), |i| i.is_dir);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let w = ui.available_width();
            let has_text = self.preview.as_ref().is_some_and(|p| p.text.is_some());
            let side = if has_text { 120.0 } else { w.min(260.0) };
            let (rect, _) = ui.allocate_exact_size(vec2(w, side), Sense::hover());
            if theme::device() {
                kit::well(ui.painter(), rect.shrink(4.0));
            } else {
                ui.painter().rect_filled(rect, theme::R_SURFACE, theme::panel());
            }
            let tex = if is_dir { None } else { self.thumb_for(&ctx, &path, 256).or_else(|| self.icon_for(&ctx, &path, false)) };
            draw_fitted(ui, tex.as_ref(), rect.shrink(14.0), is_dir);
            ui.add_space(12.0);
            ui.add(egui::Label::new(RichText::new(file_name(&path)).size(15.0).strong().color(theme::text())).wrap());
            ui.add_space(8.0);
            let meta = item.clone().or_else(|| {
                std::fs::metadata(&path).ok().map(|m| Item {
                    name: file_name(&path),
                    path: path.clone(),
                    is_dir: m.is_dir(),
                    size: m.len(),
                    modified: m.modified().ok(),
                    hidden: false,
                    drive: None,
                })
            });
            if let Some(m) = meta {
                info_row(ui, tr("Typ"), &fsops::type_label(&m), false);
                if !m.is_dir {
                    info_row(ui, tr("Größe"), &fsops::format_size(m.size), true);
                }
                if let Some(t) = m.modified {
                    info_row(ui, tr("Geändert"), &fsops::format_time(t), true);
                }
            }
            info_row(ui, tr("Ort"), &path.parent().map(|p| p.display().to_string()).unwrap_or_default(), false);
            if let Some(text) = self.preview.as_ref().and_then(|p| p.text.clone()) {
                ui.add_space(12.0);
                let under = ui.painter().add(egui::Shape::Noop);
                let sheet = egui::Frame::new().fill(if theme::device() { Color32::TRANSPARENT } else { theme::panel() }).corner_radius(theme::R_CONTROL).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(text).monospace().size(11.5).color(theme::text()));
                });
                if theme::device() {
                    ui.painter().set(under, kit::well_shape(sheet.response.rect));
                }
            }
        });
    }

    fn drop_hint(&self, ui: &mut egui::Ui) {
        let hovering = ui.input(|i| !i.raw.hovered_files.is_empty());
        if !hovering || self.cur().path.is_none() {
            return;
        }
        let rect = ui.max_rect().shrink(10.0);
        ui.painter().rect(rect, theme::R_SURFACE, Color32::from_black_alpha(170), Stroke::new(2.0, theme::gold()), egui::StrokeKind::Inside);
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, tr("Hier ablegen zum Kopieren  ·  Umschalt = Verschieben"), FontId::proportional(16.0), theme::text());
    }

    fn palette_window(&mut self, ctx: &egui::Context) {
        if !self.palette.open {
            return;
        }
        let mut go = None;
        let mut close = false;
        egui::Area::new(egui::Id::unique("palette_dim"))
            .order(egui::Order::Background)
            .fixed_pos(pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let screen = ctx.content_rect();
                ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(140));
                if ui.allocate_rect(screen, Sense::click()).clicked() {
                    close = true;
                }
            });
        egui::Window::new("palette")
            .title_bar(false)
            .resizable(false)
            .fixed_size(vec2(600.0, 0.0))
            .anchor(Align2::CENTER_TOP, [0.0, 90.0])
            .order(egui::Order::Foreground)
            .frame(egui::Frame::new().fill(theme::card()).stroke(Stroke::new(1.0, theme::line())).corner_radius(theme::R_SURFACE).inner_margin(Margin::same(10)).shadow(egui::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(120) }))
            .show(ctx, |ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.palette.query)
                        .desired_width(f32::INFINITY)
                        .font(FontId::proportional(17.0))
                        .margin(Margin::symmetric(10, 8))
                        .hint_text(tr("Ordner, Favorit oder Ort…")),
                );
                if std::mem::take(&mut self.palette.focus) || !r.has_focus() {
                    r.request_focus();
                }
                if r.changed() || self.palette.entries.is_empty() && self.palette.query.is_empty() {
                    self.palette.selected = 0;
                    self.update_palette();
                }
                let n = self.palette.entries.len();
                if ui.input(|i| i.key_pressed(Key::ArrowDown)) && n > 0 {
                    self.palette.selected = (self.palette.selected + 1) % n;
                }
                if ui.input(|i| i.key_pressed(Key::ArrowUp)) && n > 0 {
                    self.palette.selected = (self.palette.selected + n - 1) % n;
                }
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    close = true;
                }
                if ui.input(|i| i.key_pressed(Key::Enter))
                    && let Some((_, _, p)) = self.palette.entries.get(self.palette.selected)
                {
                    go = Some(p.clone());
                }
                ui.add_space(6.0);
                egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                    for (k, (icon, label, path)) in self.palette.entries.iter().enumerate() {
                        let sel = k == self.palette.selected;
                        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
                        if sel {
                            ui.painter().rect_filled(rect, theme::R_CONTROL, theme::row_selected());
                            resp.scroll_to_me(None);
                        } else if resp.hovered() {
                            ui.painter().rect_filled(rect, theme::R_CONTROL, theme::row_hover());
                        }
                        let color = theme::text();
                        icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.left() + 22.0, rect.center().y), Vec2::splat(20.0)), *icon, if sel { theme::gold() } else { theme::muted() });
                        ui.painter().text(pos2(rect.left() + 44.0, rect.top() + 13.0), Align2::LEFT_CENTER, label, FontId::proportional(14.0), color);
                        ui.painter().text(pos2(rect.left() + 44.0, rect.bottom() - 10.0), Align2::LEFT_CENTER, path.display().to_string(), FontId::proportional(11.0), theme::muted());
                        if resp.clicked() {
                            go = Some(path.clone());
                        }
                    }
                    if self.palette.entries.is_empty() {
                        ui.label(RichText::new(tr("Keine Treffer")).color(theme::muted()));
                    }
                });
            });
        if let Some(p) = go {
            self.palette.open = false;
            self.navigate(ctx, Some(p));
        } else if close {
            self.palette.open = false;
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(Dialog::Rename { path, name, focus }) = &mut self.dialog else { return };
        let mut done = None;
        egui::Window::new(tr("Umbenennen"))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(egui::Frame::new().fill(theme::card()).stroke(Stroke::new(1.0, theme::line())).corner_radius(theme::R_SURFACE).inner_margin(Margin::same(16)))
            .show(ctx, |ui| {
                ui.label(RichText::new(tr("Umbenennen")).size(15.0).strong().color(theme::text()));
                ui.add_space(6.0);
                let r = ui.add(egui::TextEdit::singleline(name).desired_width(380.0).margin(Margin::symmetric(8, 6)));
                if std::mem::take(focus) {
                    r.request_focus();
                    let stem = Path::new(name.as_str()).file_stem().map_or(name.len(), |s| s.len());
                    if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), r.id) {
                        let range = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(name[..stem].chars().count()));
                        state.cursor.set_char_range(Some(range));
                        state.store(ui.ctx(), r.id);
                    }
                }
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(RichText::new(tr("Umbenennen")).strong().color(theme::bg())).fill(theme::gold())).clicked() || enter {
                        done = Some(true);
                    }
                    if ui.button(tr("Abbrechen")).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        done = Some(false);
                    }
                });
            });
        match done {
            Some(true) => {
                let (path, name) = (path.clone(), name.clone());
                self.dialog = None;
                match fsops::rename(&path, &name) {
                    Ok(new_path) => {
                        if new_path != path {
                            self.remember(vec![(new_path.clone(), path.clone())]);
                        }
                        for h in &mut self.results {
                            if h.path == path {
                                h.path = new_path.clone();
                            }
                        }
                        let tab = self.tab();
                        tab.select_after_load = Some(new_path);
                        tab.reload(ctx);
                    }
                    Err(e) => self.notify(tf!("Umbenennen fehlgeschlagen: {e}"; e)),
                }
            }
            Some(false) => self.dialog = None,
            None => {}
        }
    }
}

fn item_menu(ui: &mut egui::Ui, path: &Path, is_dir: bool, targets: Vec<PathBuf>, from_search: bool, is_fav: bool) -> Option<Action> {
    let mut a = None;
    let p = || path.to_path_buf();
    let multi = targets.len() > 1;
    if !multi {
        if ui.button(tr("Öffnen")).clicked() {
            a = Some(Action::Open(p(), is_dir));
        }
        if is_dir && ui.button(tr("In neuem Tab öffnen")).clicked() {
            a = Some(Action::OpenInTab(p()));
        }
        if !is_dir && ui.button(tr("Öffnen mit…")).clicked() {
            a = Some(Action::OpenWith(p()));
        }
        if from_search && ui.button(tr("Im Ordner zeigen")).clicked() {
            a = Some(Action::Reveal(p()));
        }
        ui.separator();
    }
    let n = targets.len();
    let suffix = if multi { format!(" ({n})") } else { String::new() };
    if ui.button(tf!("Kopieren{suffix}     Strg+C"; suffix)).clicked() {
        a = Some(Action::Clip(targets.clone(), false));
    }
    if ui.button(tf!("Ausschneiden{suffix}     Strg+X"; suffix)).clicked() {
        a = Some(Action::Clip(targets.clone(), true));
    }
    if is_dir && !multi && ui.button(tr("Hier einfügen")).clicked() {
        a = Some(Action::Paste(p()));
    }
    if ui.button(tr("Pfad kopieren")).clicked() {
        a = Some(Action::CopyPath(targets.clone()));
    }
    let in_archive = crate::archive::split(path).is_some_and(|(_, inner)| !inner.is_empty());
    if path.parent().is_some() && !in_archive {
        ui.separator();
        if !multi && !is_dir && crate::archive::is_archive(path) {
            if ui.button(tr("Hier entpacken")).clicked() {
                a = Some(Action::Extract(p(), false));
            }
            if ui.button(tr("In eigenen Ordner entpacken")).clicked() {
                a = Some(Action::Extract(p(), true));
            }
        }
        if ui.button(tf!("Als ZIP packen{suffix}"; suffix)).clicked() {
            a = Some(Action::Zip(targets.clone()));
        }
        if multi && ui.button(tf!("Massen-Umbenennen{suffix}     F2"; suffix)).clicked() {
            a = Some(Action::BulkRename(targets.clone()));
        }
        if !multi && !is_dir && ui.button(tr("Prüfsumme (SHA-256)")).clicked() {
            a = Some(Action::Hash(p()));
        }
        if !multi && is_dir && ui.button(tr("Duplikate suchen")).clicked() {
            a = Some(Action::FindDupes(p()));
        }
    }
    if is_dir && !multi {
        let label = if is_fav { tr("Aus Favoriten entfernen") } else { tr("Zu Favoriten") };
        if ui.button(label).clicked() {
            a = Some(Action::Favorite(p()));
        }
    }
    if path.parent().is_some() {
        ui.separator();
        if !multi && ui.button(tr("Umbenennen     F2")).clicked() {
            a = Some(Action::Rename(p()));
        }
        if ui.button(RichText::new(tf!("In den Papierkorb{suffix}     Entf"; suffix)).color(theme::danger())).clicked() {
            a = Some(Action::Recycle(targets.clone()));
        }
    }
    ui.separator();
    if ui.button(tr("Im Windows-Explorer zeigen")).clicked() {
        a = Some(Action::SystemExplorer(p()));
    }
    if !multi && ui.button(tr("Eigenschaften     Alt+Enter")).clicked() {
        a = Some(Action::Properties(p()));
    }
    if a.is_some() {
        ui.close();
    }
    a
}

fn highlight(text: &str, terms: &[String], font: FontId) -> egui::text::LayoutJob {
    let lower = text.to_lowercase();
    let mut marks = vec![false; text.len()];
    if lower.len() == text.len() {
        for t in terms.iter().filter(|t| !t.is_empty()) {
            let mut from = 0;
            while let Some(pos) = lower[from..].find(t.as_str()) {
                let start = from + pos;
                for m in &mut marks[start..start + t.len()] {
                    *m = true;
                }
                from = start + t.len();
            }
        }
    }
    let mut job = egui::text::LayoutJob::default();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, _)) = chars.next() {
        let next = chars.peek().map_or(text.len(), |(j, _)| *j);
        let end_of_run = next == text.len() || marks[next] != marks[i];
        if end_of_run {
            let color = if marks[i] { theme::gold_bright() } else { theme::text() };
            job.append(&text[start..next], 0.0, egui::TextFormat::simple(font.clone(), color));
            start = next;
        }
    }
    job
}

fn crumb(ui: &mut egui::Ui, text: &str, last: bool) -> bool {
    let color = if last { theme::text() } else { theme::muted() };
    ui.add(egui::Button::new(RichText::new(text).color(color)).frame(false).min_size(vec2(0.0, 22.0)))
        .clicked()
}

fn sunken(ui: &mut egui::Ui, edit: egui::TextEdit) -> egui::Response {
    if !theme::device() {
        return ui.add(edit);
    }
    let under = ui.painter().add(egui::Shape::Noop);
    let resp = ui
        .scope(|ui| {
            let v = ui.visuals_mut();
            v.text_edit_bg_color = Some(Color32::TRANSPARENT);
            v.widgets.inactive.bg_stroke = Stroke::NONE;
            v.widgets.hovered.bg_stroke = Stroke::NONE;
            ui.add(edit)
        })
        .inner;
    ui.painter().set(under, kit::well_shape(resp.rect));
    resp
}

fn section(ui: &mut egui::Ui, title: &str) {
    if theme::device() {
        ui.add_space(12.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::hover());
        let r = kit::engrave(ui.painter(), pos2(rect.left() + 8.0, rect.center().y), Align2::LEFT_CENTER, &kit::sprache::upper(title), 10.0, kit::now().text.gamma_multiply(0.72));
        kit::groove(ui.painter(), pos2(r.right() + 8.0, rect.center().y), pos2(rect.right() - 2.0, rect.center().y));
        ui.add_space(3.0);
        return;
    }
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        ui.label(RichText::new(title).size(12.0).color(theme::muted()));
    });
    ui.add_space(3.0);
}

fn side_item(ui: &mut egui::Ui, icon: Icon, label: &str, selected: bool) -> bool {
    side_item_resp(ui, icon, label, selected).clicked()
}

pub fn side_item_resp(ui: &mut egui::Ui, icon: Icon, label: &str, selected: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), if theme::device() { 26.0 } else { 29.0 }), Sense::click());
    if theme::device() {
        if selected || r.hovered() {
            ui.painter().add(kit::key_shape(rect.shrink2(vec2(3.0, 0.5)), r.is_pointer_button_down_on(), 0.0, f32::from(selected)));
        }
    } else if selected || r.hovered() {
        ui.painter().rect_filled(rect, theme::R_ITEM, theme::soft(selected));
    }
    icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), Vec2::splat(16.0)), icon, if selected { theme::gold() } else { theme::muted() });
    let color = if selected || r.hovered() || theme::device() { theme::text() } else { theme::text().lerp_to_gamma(theme::muted(), 0.45) };
    ui.painter_at(rect).text(pos2(rect.left() + 32.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.0), color);
    r
}

fn git_style(mark: char) -> (&'static str, Color32) {
    match mark {
        'N' => (tr("neu"), Color32::from_rgb(0x5c, 0xd6, 0x8a)),
        'D' => (tr("gelöscht"), theme::danger()),
        '*' => ("●", theme::gold_dim().lerp_to_gamma(theme::gold(), 0.5)),
        _ => (tr("geändert"), theme::gold()),
    }
}

fn paint_row_bg(ui: &egui::Ui, rect: Rect, selected: bool, focused: bool, hovered: bool) {
    let fill = if selected {
        theme::row_selected()
    } else if hovered {
        theme::row_hover()
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, theme::R_ITEM, fill);
    if focused && (theme::device() || !selected) {
        ui.painter().rect_stroke(rect, theme::R_ITEM, Stroke::new(1.0, theme::gold_dim()), egui::StrokeKind::Inside);
    }
}

fn draw_icon(painter: &egui::Painter, tex: Option<&TextureHandle>, left_center: egui::Pos2, size: f32, is_dir: bool) {
    let rect = Rect::from_min_size(pos2(left_center.x, left_center.y - size / 2.0), Vec2::splat(size));
    match tex {
        Some(t) => {
            painter.image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        None if is_dir => icons::folder_solid(painter, rect),
        None => icons::paint(painter, rect, Icon::File, theme::muted()),
    }
}

fn draw_fitted(ui: &egui::Ui, tex: Option<&TextureHandle>, area: Rect, is_dir: bool) {
    match tex {
        Some(t) => {
            let s = t.resolution_vec2();
            let scale = (area.width() / s.x).min(area.height() / s.y).min(4.0);
            let rect = Rect::from_center_size(area.center(), s * scale);
            ui.painter().image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        None => {
            let r = Rect::from_center_size(area.center(), Vec2::splat((area.width().min(area.height()) * 0.72).min(110.0)));
            if is_dir {
                icons::folder_solid(ui.painter(), r);
            } else {
                icons::paint(ui.painter(), r, Icon::File, theme::muted());
            }
        }
    }
}

fn info_row(ui: &mut egui::Ui, key: &str, value: &str, mono: bool) {
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(vec2(72.0, 18.0), egui::Layout::left_to_right(Align::Min), |ui| {
            ui.label(RichText::new(key).color(theme::muted()));
        });
        let text = if mono { RichText::new(value).monospace().color(theme::text()) } else { RichText::new(value).color(theme::text()) };
        ui.add(egui::Label::new(text).wrap());
    });
    ui.add_space(2.0);
}

fn centered_note(ui: &mut egui::Ui, text: &str, spinner: bool) {
    ui.add_space(60.0);
    ui.vertical_centered(|ui| {
        if spinner {
            ui.spinner();
        }
        ui.label(RichText::new(text).size(15.0).color(theme::muted()));
    });
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", thousands(n), if n == 1 { one } else { many })
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    }
}
