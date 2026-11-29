//! The desktop app for Linux (and later Windows): egui/eframe on top of the Rust core.
//! Every piece of logic lives in the core (`rezeptbuch_core::call`); this draws it.
//! On macOS the native SwiftUI app is used instead; start with `--classic` to get this one.

mod app;
mod cook;
pub(crate) mod core;
mod detail;
mod editor;
pub(crate) mod i18n;
mod jobs;
mod model;
mod pages;
mod planning;
pub(crate) mod platform;
mod recipes;
mod theme;
mod timers;
mod widgets;

pub use app::App;
pub use platform::APP_ID;
