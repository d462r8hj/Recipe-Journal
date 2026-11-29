//! Kitchen timers shown in the sidebar and in the cooking view. When one ends the
//! desktop shows a notification (see platform.rs).

use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, CornerRadius, FontId, Margin, RichText, Sense, Stroke, Vec2};

use super::i18n::t;
use super::theme::pal;

pub struct CookTimer {
    pub id: u64,
    pub label: String,
    pub total: Duration,
    /// Some while running.
    pub end: Option<Instant>,
    pub paused_left: Option<Duration>,
    pub finished: bool,
}

impl CookTimer {
    pub fn left(&self) -> Duration {
        match self.end {
            Some(end) => end.saturating_duration_since(Instant::now()),
            None => self.paused_left.unwrap_or(self.total),
        }
    }
}

#[derive(Default)]
pub struct Timers {
    pub list: Vec<CookTimer>,
    next_id: u64,
}

impl Timers {
    pub fn start(&mut self, label: impl Into<String>, seconds: u64) {
        self.next_id += 1;
        let total = Duration::from_secs(seconds.max(1));
        self.list.push(CookTimer {
            id: self.next_id,
            label: label.into(),
            total,
            end: Some(Instant::now() + total),
            paused_left: None,
            finished: false,
        });
    }

    pub fn toggle(&mut self, id: u64) {
        let Some(tm) = self.list.iter_mut().find(|x| x.id == id) else { return };
        if let Some(end) = tm.end {
            tm.paused_left = Some(end.saturating_duration_since(Instant::now()));
            tm.end = None;
        } else if !tm.finished {
            tm.end = Some(Instant::now() + tm.paused_left.unwrap_or(tm.total));
            tm.paused_left = None;
        }
    }

    pub fn remove(&mut self, id: u64) {
        self.list.retain(|x| x.id != id);
    }

    pub fn running(&self) -> bool {
        self.list.iter().any(|x| x.end.is_some() || x.finished)
    }

    /// Mark timers that ran out; returns their labels (for the notification).
    pub fn tick(&mut self) -> Vec<String> {
        let now = Instant::now();
        let mut done = Vec::new();
        for tm in &mut self.list {
            if let Some(end) = tm.end {
                if end <= now && !tm.finished {
                    tm.finished = true;
                    tm.end = None;
                    tm.paused_left = Some(Duration::ZERO);
                    done.push(tm.label.clone());
                }
            }
        }
        done
    }
}

pub fn format_clock(d: Duration) -> String {
    let s = d.as_secs_f64().ceil() as u64;
    let (h, m, sec) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m}:{sec:02}")
    }
}

pub enum PillAction {
    Toggle(u64),
    Remove(u64),
}

/// One timer as a pill: progress ring, time left, label, pause/play and remove.
pub fn pill(ui: &mut egui::Ui, tm: &CookTimer, large: bool) -> Option<PillAction> {
    let p = pal(ui);
    let mut action = None;
    let fill = if tm.finished { p.accent_soft } else { p.card };
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, if tm.finished { p.accent } else { p.line }))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(10, if large { 8 } else { 5 }))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let d = if large { 26.0 } else { 18.0 };
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(d), Sense::hover());
                let c = rect.center();
                let r = d / 2.0 - 2.0;
                ui.painter().circle_stroke(c, r, Stroke::new(3.0, p.line));
                let frac = if tm.total.as_secs_f32() > 0.0 { tm.left().as_secs_f32() / tm.total.as_secs_f32() } else { 0.0 };
                if frac > 0.0 {
                    let n = 40;
                    let pts: Vec<egui::Pos2> = (0..=n)
                        .map(|i| {
                            let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * frac * i as f32 / n as f32;
                            c + Vec2::new(a.cos(), a.sin()) * r
                        })
                        .collect();
                    ui.painter().add(egui::Shape::line(pts, Stroke::new(3.0, p.accent)));
                } else if tm.finished {
                    ui.painter().text(c, Align2::CENTER_CENTER, "!", FontId::proportional(d * 0.6), p.accent);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let time = if tm.finished { t("Fertig!") } else { format_clock(tm.left()) };
                    let size = if large { 18.0 } else { 14.0 };
                    ui.label(RichText::new(time).size(size).monospace().strong().color(if tm.finished { p.accent } else { p.text }));
                    ui.add(egui::Label::new(RichText::new(&tm.label).size(11.5).color(p.muted)).truncate());
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").on_hover_text(t("Entfernen")).clicked() {
                        action = Some(PillAction::Remove(tm.id));
                    }
                    if !tm.finished {
                        let (icon, tip) = if tm.end.is_some() { ("⏸", t("Pause")) } else { ("▶", t("Fortsetzen")) };
                        if ui.small_button(icon).on_hover_text(tip).clicked() {
                            action = Some(PillAction::Toggle(tm.id));
                        }
                    }
                });
            });
        });
    action
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_runs_out() {
        let mut ts = Timers::default();
        ts.start("Nudeln", 1);
        assert!(ts.tick().is_empty());
        ts.list[0].end = Some(Instant::now());
        assert_eq!(ts.tick(), vec!["Nudeln".to_string()]);
        assert!(ts.list[0].finished);
        assert_eq!(format_clock(Duration::from_secs(3725)), "1:02:05");
    }
}
