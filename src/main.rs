#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Rezeptbuch launcher.
//!
//! * macOS: starts the native SwiftUI app (Liquid Glass) that `cargo build`
//!   compiled from `macos/` (see build.rs). `--classic` opens the egui window.
//! * Windows / Linux: opens the interim egui window, which uses the same core.

mod classic;

use std::path::PathBuf;

use eframe::egui;

#[cfg(target_os = "macos")]
fn run_native_mac_app() {
    use std::os::unix::process::CommandExt;
    let Some(app) = option_env!("REZEPTBUCH_MAC_APP") else { return };
    if !std::path::Path::new(app).exists() {
        return;
    }
    let err = std::process::Command::new(app).args(std::env::args().skip(1)).exec();
    eprintln!("Die macOS-App konnte nicht gestartet werden ({err}); öffne das klassische Fenster.");
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(target_os = "macos")]
    if !args.iter().any(|a| a == "--classic") {
        run_native_mac_app();
    }

    let mut shot = None;
    let mut files = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--screenshot" {
            shot = args.get(i + 1).map(PathBuf::from);
            i += 2;
            continue;
        }
        let p = PathBuf::from(&args[i]);
        if p.extension().is_some_and(|e| e == "paprikarecipes" || e == "paprikarecipe") {
            files.push(p);
        }
        i += 1;
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Rezeptbuch")
        .with_inner_size([1200.0, 780.0])
        .with_min_inner_size([820.0, 520.0])
        .with_drag_and_drop(true);
    let mut options = eframe::NativeOptions::default();
    if shot.is_some() {
        // Checks must never steal focus from what the person is doing.
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
        #[cfg(target_os = "macos")]
        {
            options.event_loop_builder = Some(Box::new(|builder| {
                use winit::platform::macos::EventLoopBuilderExtMacOS;
                builder.with_activate_ignoring_other_apps(false);
            }));
        }
    }
    options.viewport = viewport;
    eframe::run_native(
        "Rezeptbuch",
        options,
        Box::new(move |cc| Ok(Box::new(classic::App::new(cc, shot, files)))),
    )
}
