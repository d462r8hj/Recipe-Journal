//! Cooking mode over the whole window: ingredients to tick off on the left, one large
//! step at a time on the right, a timer button for every time found in the step.

use eframe::egui::{self, CornerRadius, Key, Margin, RichText, Sense, Vec2};

use super::i18n::{t, tf};
use super::model::{factor_label, IngLine, Model};
use super::theme::pal;
use super::timers::{self, PillAction};
use super::widgets::*;

impl Model {
    pub fn cook_view(&mut self, ui: &mut egui::Ui) {
        let p = pal(ui);
        let Some(c) = self.cooking.as_mut() else { return };
        let steps: Vec<usize> = c.detail.steps.iter().enumerate().filter(|(_, (s, _))| !s.heading).map(|(i, _)| i).collect();
        let n = steps.len();
        let typing = ui.ctx().egui_wants_keyboard_input();
        let (next, prev, close) = ui.input(|i| {
            (
                !typing && (i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::Space) || i.key_pressed(Key::PageDown)),
                !typing && (i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::PageUp)),
                i.key_pressed(Key::Escape),
            )
        });
        if next && c.index + 1 < n {
            c.index += 1;
        }
        if prev && c.index > 0 {
            c.index -= 1;
        }
        let mut close = close;
        let mut new_factor = None;
        let mut start_timer = None;

        egui::Panel::top("cook_bar").frame(egui::Frame::new().fill(p.bg).inner_margin(Margin::symmetric(16, 10))).show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button(format!("✕  {}", t("Kochmodus beenden"))).on_hover_text("Esc").clicked() {
                    close = true;
                }
                ui.add_space(10.0);
                ui.add(egui::Label::new(RichText::new(tf("Kochen: %@", &[&c.detail.recipe.name])).size(18.0).strong()).truncate());
            });
        });
        let side = (ui.available_width() * 0.34).clamp(220.0, 340.0);
        egui::Panel::left("cook_ingredients")
            .resizable(true)
            .default_size(side)
            .frame(egui::Frame::new().fill(p.sidebar).inner_margin(Margin::same(20)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    section_title(ui, &t("Zutaten"));
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t("Menge")).color(p.muted));
                        for f in [0.5, 1.0, 2.0, 3.0] {
                            if ui.selectable_label(c.factor == f, factor_label(f)).on_hover_text(t("Menge anpassen")).clicked() {
                                new_factor = Some(f);
                            }
                        }
                    });
                    let servings = c.detail.recipe.servings.trim();
                    if !servings.is_empty() {
                        let s = if c.factor == 1.0 { servings.to_string() } else { format!("{servings} × {}", factor_label(c.factor)) };
                        muted(ui, tf("%@ Portionen", &[&s]));
                    }
                    ui.add_space(6.0);
                    for (i, line) in c.detail.ingredients.iter().enumerate() {
                        match line {
                            IngLine::Gap => ui.add_space(6.0),
                            IngLine::Heading(h) => {
                                ui.add_space(6.0);
                                ui.label(RichText::new(h).size(16.0).strong().color(p.accent));
                            }
                            IngLine::Item { qty, rest } => {
                                let done = c.checked.contains(&i);
                                if ingredient_row(ui, qty, rest, done, 17.0).clicked() {
                                    if done {
                                        c.checked.remove(&i);
                                    } else {
                                        c.checked.insert(i);
                                    }
                                }
                            }
                        }
                    }
                });
            });
        let mut timer_action = None;
        let pad = if ui.available_width() > 700.0 { 36 } else { 16 };
        egui::CentralPanel::default().frame(egui::Frame::new().fill(p.bg).inner_margin(Margin::symmetric(pad, 20))).show(ui, |ui| {
            if n == 0 {
                empty_state(ui, "🍳", &t("Keine Schritte"), &t("Dieses Rezept hat noch keine Zubereitung."));
                return;
            }
            let idx = c.index.min(n - 1);
            let (step, hints) = &c.detail.steps[steps[idx]];
            // progress dots
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for i in 0..n {
                    let w = if i == idx { 26.0 } else { 10.0 };
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 10.0), Sense::click());
                    let col = if i == idx {
                        p.accent
                    } else if i < idx {
                        p.accent.gamma_multiply(0.45)
                    } else {
                        p.line
                    };
                    ui.painter().rect_filled(rect, CornerRadius::same(5), col);
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, i == idx, tf("Schritt %lld von %lld", &[&(i + 1), &n])));
                    if resp.clicked() {
                        c.index = i;
                    }
                }
            });
            let footer_h = if self.timers.list.is_empty() { 90.0 } else { 160.0 };
            let body_h = (ui.available_height() - footer_h).max(120.0);
            egui::ScrollArea::vertical().id_salt("cook_step").max_height(body_h).auto_shrink([false, false]).show(ui, |ui| {
                ui.add_space((body_h * 0.12).min(60.0));
                ui.set_max_width(ui.available_width().min(780.0));
                ui.label(RichText::new(tf("Schritt %lld von %lld", &[&step.number, &n])).size(16.0).strong().color(p.accent));
                ui.add_space(10.0);
                ui.add(egui::Label::new(RichText::new(&step.text).size(30.0)).wrap().selectable(true));
                ui.add_space(16.0);
                ui.horizontal_wrapped(|ui| {
                    for h in hints {
                        let b = egui::Button::new(RichText::new(tf("Timer %@", &[&h.label])).size(17.0).color(p.on_accent)).fill(p.accent).min_size(Vec2::new(0.0, 38.0));
                        if ui.add(b).clicked() {
                            start_timer = Some((tf("%@: Schritt %lld", &[&c.detail.recipe.name, &step.number]), h.seconds));
                        }
                    }
                });
            });
            ui.add_space(8.0);
            if !self.timers.list.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    for tm in &self.timers.list {
                        ui.allocate_ui(Vec2::new(250.0f32.min(ui.available_width()), 50.0), |ui| {
                            if let Some(a) = timers::pill(ui, tm, true) {
                                timer_action = Some(a);
                            }
                        });
                    }
                });
                ui.add_space(8.0);
            }
            let bw = ((ui.available_width() - 12.0) / 2.0).clamp(80.0, 140.0);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 2.0 * bw - 10.0).max(0.0) / 2.0);
                let back = egui::Button::new(RichText::new(format!("‹  {}", t("Zurück"))).size(17.0)).min_size(Vec2::new(bw, 42.0));
                if ui.add_enabled(idx > 0, back).clicked() {
                    c.index = idx - 1;
                }
                let last = idx + 1 == n;
                let label = if last { t("Fertig") } else { format!("{}  ›", t("Weiter")) };
                let fwd = egui::Button::new(RichText::new(label).size(17.0).color(p.on_accent)).fill(p.accent).min_size(Vec2::new(bw, 42.0));
                if ui.add(fwd).clicked() {
                    if last {
                        close = true;
                    } else {
                        c.index = idx + 1;
                    }
                }
            });
            ui.vertical_centered(|ui| small_muted(ui, t("Pfeiltasten oder Leertaste: nächster Schritt · Esc: schließen")));
        });
        match timer_action {
            Some(PillAction::Toggle(id)) => self.timers.toggle(id),
            Some(PillAction::Remove(id)) => self.timers.remove(id),
            None => {}
        }
        if let Some((label, secs)) = start_timer {
            self.timers.start(label, secs);
        }
        if let Some(f) = new_factor {
            self.set_cooking_factor(f);
        }
        if close {
            self.cooking = None;
        }
    }
}
