#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Rezeptbuch launcher.
//!
//! * macOS: starts the native SwiftUI app (Liquid Glass) that `cargo build`
//!   compiled from `macos/` (see build.rs). `--classic` opens the egui window.
//! * Linux (later Windows): opens the egui desktop app (src/classic/) on the same core.
//!   Files given as arguments (file manager "Open with", `.paprikarecipes`, `.cook`, `.json` …)
//!   are imported into the open cookbook.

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
        let a = &args[i];
        i += 1;
        if a.starts_with("--") {
            continue;
        }
        // file:// URIs come from some file managers (%U in the .desktop file)
        let p = match a.strip_prefix("file://") {
            Some(rest) => PathBuf::from(percent_decode(rest)),
            None => PathBuf::from(a),
        };
        if p.exists() {
            files.push(p);
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Recipe-Journal")
        .with_app_id(classic::APP_ID)
        .with_icon(std::sync::Arc::new(app_icon()))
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
        classic::APP_ID,
        options,
        Box::new(move |cc| Ok(Box::new(classic::App::new(cc, shot, files)))),
    )
}

/// "%20" -> " " in file:// URIs.
fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Window icon (X11; Wayland takes it from the .desktop file).
fn app_icon() -> egui::IconData {
    let bytes = include_bytes!("../packaging/linux/icons/256x256/app.recipejournal.RecipeJournal.png");
    match image::load_from_memory(bytes) {
        Ok(img) => {
            let rgba = img.to_rgba8();
            egui::IconData { width: rgba.width(), height: rgba.height(), rgba: rgba.into_raw() }
        }
        Err(_) => egui::IconData::default(),
    }
}
