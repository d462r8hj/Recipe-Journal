//! Small widget helpers and dates shared by the pages.

use adw::prelude::*;
use chrono::Datelike;

use crate::i18n::{self, t, tf, Lang};

pub fn label(text: &str, classes: &[&str]) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    l.set_xalign(0.0);
    l.set_wrap(true);
    l.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    for c in classes {
        l.add_css_class(c);
    }
    l
}

pub fn clear(b: &gtk::Box) {
    while let Some(c) = b.first_child() {
        b.remove(&c);
    }
}

pub fn icon_button(icon: &str, tip: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icon);
    b.set_tooltip_text(Some(tip));
    b.update_property(&[gtk::accessible::Property::Label(tip)]);
    b.add_css_class("flat");
    b.set_valign(gtk::Align::Center);
    b
}

/// A page: header bar with a title, scrolling content no wider than `width`.
pub fn page(title: &str, width: i32) -> (adw::ToolbarView, adw::HeaderBar, gtk::Box) {
    let view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&adw::WindowTitle::new(title, "")));
    view.add_top_bar(&header);
    let content = gtk::Box::new(gtk::Orientation::Vertical, 18);
    content.set_margin_top(18);
    content.set_margin_bottom(24);
    content.set_margin_start(12);
    content.set_margin_end(12);
    let clamp = adw::Clamp::builder().maximum_size(width).child(&content).build();
    let scroll = gtk::ScrolledWindow::builder().child(&clamp).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build();
    view.set_content(Some(&scroll));
    (view, header, content)
}

pub fn empty_state(icon: &str, title: &str, text: &str) -> adw::StatusPage {
    adw::StatusPage::builder().icon_name(icon).title(title).description(text).vexpand(true).build()
}

pub fn esc(s: &str) -> String {
    gtk::glib::markup_escape_text(s).to_string()
}

/// Asks for one line of text; `then` gets it when confirmed.
pub fn prompt(parent: &impl IsA<gtk::Widget>, heading: &str, placeholder: &str, confirm: &str, initial: &str, then: impl Fn(String) + 'static) {
    let d = adw::AlertDialog::new(Some(heading), None);
    let entry = gtk::Entry::builder().placeholder_text(placeholder).text(initial).activates_default(true).build();
    d.set_extra_child(Some(&entry));
    d.add_responses(&[("cancel", &t("Abbrechen")), ("ok", confirm)]);
    d.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
    d.set_default_response(Some("ok"));
    d.connect_response(None, move |_, r| {
        if r == "ok" && !entry.text().trim().is_empty() {
            then(entry.text().trim().to_string());
        }
    });
    d.present(Some(parent));
}

// ---------- dates (meal plan) ----------

/// Monday of the week `offset` weeks from now.
pub fn week_start(offset: i64) -> chrono::NaiveDate {
    let today = chrono::Local::now().date_naive();
    let monday = today - chrono::Duration::days(today.weekday().num_days_from_monday() as i64);
    monday + chrono::Duration::days(offset * 7)
}

pub fn day_string(d: chrono::NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

pub fn week_title(offset: i64) -> String {
    match offset {
        -1 => t("Letzte Woche"),
        0 => t("Diese Woche"),
        1 => t("Nächste Woche"),
        _ => tf("Woche ab %@", &[&short_date(week_start(offset))]),
    }
}

const MONTHS_EN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTHS_DE: [&str; 12] = ["Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sept.", "Okt.", "Nov.", "Dez."];
const DAYS_EN: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_DE: [&str; 7] = ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"];

pub fn short_date(d: chrono::NaiveDate) -> String {
    let m = d.month0() as usize;
    if i18n::lang() == Lang::En {
        format!("{} {}", MONTHS_EN[m], d.day())
    } else {
        format!("{}. {}", d.day(), MONTHS_DE[m])
    }
}

pub fn day_title(d: chrono::NaiveDate) -> String {
    let w = d.weekday().num_days_from_monday() as usize;
    if i18n::lang() == Lang::En {
        format!("{}, {}", DAYS_EN[w], short_date(d))
    } else {
        format!("{}, {}", DAYS_DE[w], short_date(d))
    }
}
