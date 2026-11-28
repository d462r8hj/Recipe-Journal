//! Interim cross-platform window (egui) used on Windows and Linux until the
//! native WinUI 3 / GTK 4 shells exist (see PORTING.md). On macOS the native
//! SwiftUI app is used instead; start with `--classic` to get this one.

mod app;
mod detail;
mod editor;
mod views;
mod widgets;

pub use app::App;
