//! The window: three columns like the Mac app (main menu · list · detail), the toolbar,
//! keyboard shortcuts, dialogs and messages.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{self, Align, Align2, CornerRadius, FontId, Key, KeyboardShortcut, Layout, Margin, Modifiers, RichText, Stroke, Vec2};

use super::i18n::{self, t, tf};
use super::model::{Dialog, Filter, Model, Section, ThemeChoice, ViewMode};
use super::platform;
use super::theme::{pal, pal_ctx, setup_style};
use super::timers::{self, PillAction};
use super::widgets::*;

struct Shot {
    path: PathBuf,
    frames: u32,
    requested: bool,
    done: Arc<AtomicBool>,
}

pub struct App {
    pub(crate) m: Model,
    shot: Option<Shot>,
    applied_theme: Option<egui::ThemePreference>,
    /// Narrow windows: the main menu slides in over the content (☰).
    sidebar_open: bool,
}

/// Below this width the main menu is hidden behind ☰.
const NARROW: f32 = 900.0;

const SC_NEW: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
const SC_IMPORT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::I);
const SC_EXPORT_ALL: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::E);
const SC_SYNC: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::R);
const SC_FIND: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::F);
const SC_EDIT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::E);
const SC_COOK: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::K);
const SC_WEB: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::L);
const SC_TEXT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::V);
const SC_QUIT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Q);
const SC_HELP: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::F1);

/// (keys, what they do) for the shortcuts dialog.
pub const SHORTCUTS: &[(&str, &str)] = &[
    ("Ctrl+N", "Neues Rezept anlegen"),
    ("Ctrl+I", "Dateien importieren"),
    ("Ctrl+L", "Webseite importieren"),
    ("Ctrl+Shift+V", "Text als Rezept einfügen"),
    ("Ctrl+Shift+E", "Alle Rezepte exportieren"),
    ("Ctrl+F", "Suche fokussieren"),
    ("Ctrl+R", "Jetzt synchronisieren"),
    ("↑ ↓", "Rezept wählen"),
    ("Ctrl+E", "Ausgewähltes Rezept bearbeiten"),
    ("Ctrl+K", "Ausgewähltes Rezept kochen"),
    ("Entf", "In den Papierkorb legen"),
    ("Ctrl+S / Esc", "Rezept sichern / abbrechen"),
    ("Ctrl+1 … 7", "Bereich wechseln"),
    ("Ctrl+Plus / Minus", "Schrift größer / kleiner"),
    ("Tab", "Tastatur"),
];

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<PathBuf>, files: Vec<PathBuf>) -> Self {
        setup_style(&cc.egui_ctx);
        egui_extras_fonts(&cc.egui_ctx);
        let m = Model::new(&cc.egui_ctx, shot.is_some(), files);
        if shot.is_none() {
            platform::watch_color_scheme(cc.egui_ctx.clone());
        }
        cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::Title(t("Rezeptbuch")));
        App {
            m,
            shot: shot.map(|path| Shot { path, frames: 0, requested: false, done: Arc::new(AtomicBool::new(false)) }),
            applied_theme: None,
            sidebar_open: false,
        }
    }

    fn apply_theme(&mut self, ctx: &egui::Context) {
        let want = match self.m.prefs.theme {
            ThemeChoice::Light => egui::ThemePreference::Light,
            ThemeChoice::Dark => egui::ThemePreference::Dark,
            ThemeChoice::System => match platform::system_prefers_dark() {
                Some(true) => egui::ThemePreference::Dark,
                Some(false) => egui::ThemePreference::Light,
                None => egui::ThemePreference::System,
            },
        };
        let want = if self.shot.is_some() {
            match std::env::var("REZEPTBUCH_SHOT_THEME").as_deref() {
                Ok("dark") => egui::ThemePreference::Dark,
                _ => egui::ThemePreference::Light,
            }
        } else {
            want
        };
        if self.applied_theme != Some(want) {
            ctx.set_theme(want);
            self.applied_theme = Some(want);
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.m.dialog.is_some() || self.m.cooking.is_some() {
            return;
        }
        let typing = ctx.egui_wants_keyboard_input();
        let m = &mut self.m;
        let pressed = |sc: &KeyboardShortcut| ctx.input_mut(|i| i.consume_shortcut(sc));
        if pressed(&SC_QUIT) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if pressed(&SC_HELP) {
            m.dialog = Some(Dialog::Shortcuts);
        }
        if m.editing.is_some() || !m.status.open {
            return;
        }
        if pressed(&SC_NEW) {
            m.new_recipe();
        }
        if pressed(&SC_IMPORT) {
            m.choose_import(ctx);
        }
        if pressed(&SC_EXPORT_ALL) {
            let name = m.cookbook_name();
            m.export(Vec::new(), &name, "json");
        }
        if pressed(&SC_SYNC) {
            m.rescan();
        }
        if pressed(&SC_WEB) {
            m.dialog = Some(Dialog::WebImport { url: String::new(), error: None });
        }
        if pressed(&SC_TEXT) {
            m.dialog = Some(Dialog::TextImport { text: String::new() });
        }
        if pressed(&SC_FIND) {
            m.section = Section::Recipes;
            m.focus_search = true;
        }
        for (i, s) in Section::ALL.iter().enumerate() {
            let key = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7][i];
            if pressed(&KeyboardShortcut::new(Modifiers::COMMAND, key)) {
                m.section = *s;
            }
        }
        if m.section != Section::Recipes {
            return;
        }
        let sel = m.selected.clone();
        if let Some(uid) = &sel {
            if !m.in_trash(uid) {
                if pressed(&SC_EDIT) {
                    m.edit(uid);
                }
                if pressed(&SC_COOK) {
                    m.start_cooking(uid);
                }
            }
        }
        if typing {
            return;
        }
        let (up, down, del, enter) = ctx.input(|i| {
            (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::Delete), i.key_pressed(Key::Enter))
        });
        if up || down {
            let v = m.visible();
            if !v.is_empty() {
                let i = sel.as_ref().and_then(|u| v.iter().position(|s| &s.uid == u));
                let j = match (i, down) {
                    (None, _) => 0,
                    (Some(i), true) => (i + 1).min(v.len() - 1),
                    (Some(i), false) => i.saturating_sub(1),
                };
                let uid = v[j].uid.clone();
                m.select(&uid);
            }
        }
        if enter && m.prefs.view_mode == ViewMode::Grid && sel.is_some() {
            m.grid_open = true;
        }
        if del {
            if let Some(uid) = sel {
                if m.in_trash(&uid) {
                    m.purge(Some(&uid));
                } else {
                    m.move_to_trash(&uid);
                }
            }
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let p = pal(ui);
        let m = &mut self.m;
        let narrow = ui.ctx().content_rect().width() < NARROW;
        ui.horizontal(|ui| {
            if narrow {
                let r = ui.selectable_label(self.sidebar_open, RichText::new("☰").size(18.0)).on_hover_text(t("Hauptmenü"));
                if r.clicked() {
                    self.sidebar_open = !self.sidebar_open;
                }
            } else {
                logo(ui, 26.0);
                ui.label(RichText::new(t("Rezeptbuch")).size(18.0).strong());
            }
            ui.add_space(12.0);
            ui.add_enabled_ui(m.editing.is_none(), |ui| {
                ui.menu_button(RichText::new(format!("＋  {}", t("Neues Rezept"))).strong().color(p.accent), |ui| {
                    if ui.button(format!("✏  {}   Ctrl+N", t("Neues Rezept erstellen"))).clicked() {
                        m.new_recipe();
                    }
                    if ui.button(format!("📋  {}   Ctrl+Shift+V", t("Text als Rezept einfügen …"))).clicked() {
                        m.dialog = Some(Dialog::TextImport { text: String::new() });
                    }
                    if ui.button(format!("🌐  {}   Ctrl+L", t("Webseite importieren …"))).clicked() {
                        m.dialog = Some(Dialog::WebImport { url: String::new(), error: None });
                    }
                    ui.separator();
                    if ui.button(format!("⬇  {}   Ctrl+I", t("Importieren …"))).clicked() {
                        m.choose_import(&ctx);
                    }
                    if ui.button(format!("📁  {}", t("Ordner importieren …"))).clicked() {
                        m.choose_import_folder(&ctx);
                    }
                });
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // cookbook picker
                let name = m.cookbook_name();
                let service = i18n::service(m.status.service.as_deref().unwrap_or(""));
                ui.menu_button(format!("📚  {name}"), |ui| {
                    ui.label(RichText::new(t("Kochbücher")).strong());
                    for cb in m.status.cookbooks.clone() {
                        let current = m.status.dir.as_deref() == Some(cb.path.as_str());
                        let label = format!("{}  {}  ·  {}", if current { "✔" } else { "  " }, cb.name, i18n::service(&cb.service));
                        if ui.add_enabled(!current, egui::Button::new(label)).on_hover_text(&cb.path).clicked() {
                            m.open_cookbook(&cb.path, false);
                        }
                    }
                    ui.separator();
                    if ui.button(t("Kochbuch hinzufügen …")).clicked() {
                        m.pick_cookbook_folder(false);
                    }
                    if ui.button(t("Jetzt synchronisieren")).clicked() {
                        m.rescan();
                    }
                })
                .response
                .on_hover_text(format!("{} · {}", t("Kochbuch wählen"), service));
                ui.add_space(6.0);
                let search = egui::TextEdit::singleline(&mut m.search)
                    .hint_text(format!("🔍  {}", t("Suchen")))
                    .desired_width(230.0)
                    .margin(Margin::symmetric(8, 5));
                let resp = ui.add_enabled(m.editing.is_none(), search);
                if std::mem::take(&mut m.focus_search) {
                    resp.request_focus();
                }
                if resp.changed() {
                    m.section = Section::Recipes;
                    m.update_search();
                }
                if resp.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
                    m.search.clear();
                    m.update_search();
                    resp.surrender_focus();
                }
            });
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let m = &mut self.m;
        let p = pal(ui);
        let card_h = 64.0;
        let list_h = (ui.available_height() - card_h - 12.0).max(60.0);
        egui::ScrollArea::vertical().id_salt("side").auto_shrink([false, true]).max_height(list_h).show(ui, |ui| {
            section_label(ui, &t("Hauptmenü"));
            for s in Section::ALL {
                let count = match s {
                    Section::Groceries => m.list_index().map(|i| m.groceries[i].items.iter().filter(|x| !x.checked).count()),
                    _ => None,
                };
                if nav_item(ui, s.icon(), &s.title(), count.filter(|n| *n > 0), m.section == s).clicked() {
                    m.section = s;
                }
            }
            if m.section == Section::Recipes {
                ui.add_space(8.0);
                section_label(ui, &t("Bibliothek"));
                let smart = [
                    (Filter::All, "🏠"),
                    (Filter::Newest, "🕑"),
                    (Filter::TopRated, "★"),
                    (Filter::Favorites, "♥"),
                    (Filter::Uncategorized, "▫"),
                    (Filter::Trash, "🗑"),
                ];
                for (f, icon) in smart {
                    let n = m.count(&f);
                    if nav_item(ui, icon, &f.title(), Some(n), m.filter == f).clicked() {
                        m.filter = f;
                        m.grid_open = false;
                    }
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    section_label(ui, &t("Kategorien"));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("＋").on_hover_text(t("Neue Kategorie")).clicked() {
                            m.dialog = Some(Dialog::NewCategory(String::new()));
                        }
                    });
                });
                if m.categories.is_empty() {
                    small_muted(ui, format!("   {}", t("Noch keine Kategorien")));
                }
                for c in m.categories.clone() {
                    let f = Filter::Category(c.name.clone());
                    if nav_item(ui, "▪", &c.name, Some(c.count), m.filter == f).clicked() {
                        m.filter = f;
                        m.grid_open = false;
                    }
                }
            }
            ui.add_space(8.0);
            section_label(ui, &t("Angeheftete Rezepte"));
            let pinned: Vec<(String, String)> =
                m.settings.pinned.iter().filter_map(|u| m.summary(u).map(|s| (s.uid.clone(), s.name.clone()))).collect();
            if pinned.is_empty() {
                small_muted(ui, format!("   {}", t("Rezepte über „Anheften“ hier ablegen")));
            }
            for (uid, name) in pinned {
                let r = nav_item(ui, "📌", &name, None, false);
                if r.clicked() {
                    m.open(&uid);
                }
                r.context_menu(|ui| {
                    if ui.button(t("Lösen")).clicked() {
                        m.toggle_pin(&uid);
                    }
                });
            }
            ui.add_space(8.0);
            section_label(ui, &t("Timer"));
            let mut act = None;
            for tm in &m.timers.list {
                if let Some(a) = timers::pill(ui, tm, false) {
                    act = Some(a);
                }
            }
            match act {
                Some(PillAction::Toggle(id)) => m.timers.toggle(id),
                Some(PillAction::Remove(id)) => m.timers.remove(id),
                None => {}
            }
            if ui.add(egui::Button::new(RichText::new(format!("⏱  {}", t("Timer hinzufügen"))).color(p.accent)).frame(false)).clicked() {
                m.dialog = Some(Dialog::NewTimer { label: String::new(), minutes: 10 });
            }
            ui.add_space(8.0);
        });

        // sync status at the bottom
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(8.0);
            let service = i18n::service(m.status.service.as_deref().unwrap_or(""));
            let line = if let Some(n) = m.status.pending_cloud.filter(|n| *n > 0) {
                tf("%lld werden aus der Cloud geladen …", &[&n])
            } else if let Some(e) = m.status.errors.as_ref().filter(|e| !e.is_empty()) {
                format!("⚠ {}", tf("%lld Dateien nicht lesbar", &[&e.len()]))
            } else if m.status.demo == Some(true) {
                t("Beispielrezepte (nicht gespeichert)")
            } else {
                tf("Synchron · %@ Uhr", &[&m.status.last_sync.clone().unwrap_or_default()])
            };
            let resp = egui::Frame::new()
                .fill(p.card)
                .corner_radius(CornerRadius::same(9))
                .inner_margin(Margin::same(9))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("📁").size(16.0).color(p.accent));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.add(egui::Label::new(RichText::new(format!("{service} · {}", m.cookbook_name())).size(13.0)).truncate());
                            ui.add(egui::Label::new(RichText::new(line).size(11.0).color(p.muted)).truncate());
                        });
                    });
                })
                .response
                .interact(egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(t("Speicherort"));
            if resp.clicked() {
                m.section = Section::Settings;
                m.settings_page = "storage";
            }
        });
    }

    fn content_column(&mut self, ui: &mut egui::Ui) {
        match self.m.section {
            Section::Recipes => self.m.recipe_list(ui),
            Section::Groceries => self.m.grocery_lists(ui),
            Section::Pantry => self.m.pantry_filters(ui),
            Section::MealPlan => self.m.meal_weeks(ui),
            Section::Menus => self.m.menu_list(ui),
            Section::Share => self.m.share_pages(ui),
            Section::Settings => self.m.settings_pages(ui),
        }
    }

    fn detail_column(&mut self, ui: &mut egui::Ui) {
        if self.m.editing.is_some() {
            self.m.editor(ui);
            return;
        }
        match self.m.section {
            Section::Recipes => {
                if self.m.prefs.view_mode == ViewMode::Grid && !self.m.grid_open {
                    self.m.recipe_grid(ui);
                } else {
                    self.m.recipe_detail(ui);
                }
            }
            Section::Groceries => self.m.grocery_items(ui),
            Section::Pantry => self.m.pantry_items(ui),
            Section::MealPlan => self.m.meal_plan(ui),
            Section::Menus => self.m.menu_detail(ui),
            Section::Share => self.m.share_detail(ui),
            Section::Settings => self.m.settings_detail(ui),
        }
    }

    fn show_toast(&mut self, ctx: &egui::Context) {
        let p = pal_ctx(ctx);
        let now = ctx.input(|i| i.time);
        if let Some((msg, t0)) = self.m.toast.clone() {
            if now - t0 > 4.0 {
                self.m.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
                egui::Area::new(egui::Id::unique("toast"))
                    .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -24.0))
                    .order(egui::Order::Tooltip)
                    .interactable(false)
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(p.toast_bg)
                            .corner_radius(CornerRadius::same(18))
                            .inner_margin(Margin::symmetric(16, 9))
                            .show(ui, |ui| {
                                ui.set_max_width(ui.available_width().min(560.0));
                                ui.add(egui::Label::new(RichText::new(&msg).color(egui::Color32::WHITE)).wrap());
                            });
                    });
                // screen readers: announce the message once
                ctx.accesskit_node_builder(egui::Id::unique("toast_live"), |b| {
                    b.set_role(egui::accesskit::Role::Status);
                    b.set_live(egui::accesskit::Live::Polite);
                    b.set_label(msg.clone());
                });
            }
        }
        if let Some(b) = self.m.busy.clone() {
            egui::Area::new(egui::Id::unique("busy")).anchor(Align2::CENTER_CENTER, Vec2::ZERO).order(egui::Order::Foreground).show(ctx, |ui| {
                egui::Frame::new()
                    .fill(p.card)
                    .stroke(Stroke::new(1.0, p.line))
                    .corner_radius(CornerRadius::same(16))
                    .inner_margin(Margin::same(18))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(b);
                        });
                    });
            });
        }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else { return };
        shot.frames += 1;
        ctx.request_repaint();
        if shot.frames >= 120 && !shot.requested {
            shot.requested = true;
            let path = shot.path.clone();
            let done = shot.done.clone();
            ctx.request_screenshot(move |img| {
                let [w, h] = img.size;
                let mut buf = Vec::with_capacity(w * h * 4);
                for px in &img.pixels {
                    let [r, g, b, _] = px.to_srgba_unmultiplied();
                    buf.extend_from_slice(&[r, g, b, 255]);
                }
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                match image::RgbaImage::from_raw(w as u32, h as u32, buf) {
                    Some(im) => {
                        if let Err(e) = im.save(&path) {
                            eprintln!("Screenshot konnte nicht gespeichert werden: {e}");
                        }
                    }
                    None => eprintln!("Screenshot hatte eine ungültige Größe"),
                }
                done.store(true, Ordering::SeqCst);
            });
        }
        if shot.done.load(Ordering::SeqCst) || shot.frames > 1200 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

/// Extra glyphs (pot, basket, …) come from the system fonts eframe loads; nothing to add yet.
fn egui_extras_fonts(_ctx: &egui::Context) {}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_screenshot(&ctx);
        self.apply_theme(&ctx);
        self.m.tick(&ctx);
        let p = pal_ctx(&ctx);

        // files dropped onto the window are imported
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect()
        });
        if !dropped.is_empty() && self.m.editing.is_none() {
            self.m.import(&ctx, dropped);
        }

        self.shortcuts(&ctx);

        if self.m.cooking.is_some() {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(p.bg)).show(ui, |ui| self.m.cook_view(ui));
        } else if !self.m.status.open || (self.m.needs_onboarding && self.shot.is_none()) {
            egui::CentralPanel::default().frame(egui::Frame::new().fill(p.bg)).show(ui, |ui| self.m.welcome(ui));
        } else {
            egui::Panel::top("toolbar")
                .frame(egui::Frame::new().fill(p.bg).inner_margin(Margin::symmetric(14, 8)))
                .show(ui, |ui| self.toolbar(ui));
            let editing = self.m.editing.is_some();
            let narrow = ctx.content_rect().width() < NARROW;
            if !narrow || self.sidebar_open {
                let section = self.m.section;
                egui::Panel::left("sidebar")
                    .resizable(!narrow)
                    .default_size(232.0)
                    .size_range(200.0..=320.0)
                    .frame(egui::Frame::new().fill(p.sidebar).inner_margin(Margin { left: 10, right: 10, top: 10, bottom: 0 }))
                    .show(ui, |ui| {
                        ui.add_enabled_ui(!editing, |ui| self.sidebar(ui));
                    });
                if narrow && self.m.section != section {
                    self.sidebar_open = false;
                }
            }
            let grid = self.m.section == Section::Recipes && self.m.prefs.view_mode == ViewMode::Grid;
            if !grid {
                let w = ctx.content_rect().width();
                let def = if self.m.section == Section::Recipes { 310.0f32 } else { 250.0 };
                egui::Panel::left(egui::Id::unique(("content", self.m.section == Section::Recipes)))
                    .resizable(true)
                    .default_size(def.min((w * 0.36).max(220.0)))
                    .size_range(220.0..=460.0)
                    .frame(egui::Frame::new().fill(p.list_bg))
                    .show(ui, |ui| {
                        ui.add_enabled_ui(!editing, |ui| self.content_column(ui));
                    });
            }
            egui::CentralPanel::default().frame(egui::Frame::new().fill(p.bg)).show(ui, |ui| self.detail_column(ui));
        }
        self.m.dialogs(&ctx);
        self.show_toast(&ctx);

        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let rect = ctx.content_rect();
            let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("drop")));
            painter.rect_filled(rect, CornerRadius::ZERO, egui::Color32::from_black_alpha(110));
            painter.rect_stroke(rect.shrink(12.0), CornerRadius::same(16), Stroke::new(3.0, egui::Color32::WHITE), egui::StrokeKind::Inside);
            painter.text(rect.center(), Align2::CENTER_CENTER, t("Loslassen zum Importieren"), FontId::proportional(24.0), egui::Color32::WHITE);
        }
        self.m.save_prefs_if_changed();
    }
}
