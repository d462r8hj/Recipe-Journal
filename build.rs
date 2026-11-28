//! On macOS, `cargo build` also builds the native SwiftUI app:
//!   1. the Rust core as a static library  -> target/core-ffi/release/librezeptbuch_core.a
//!   2. the SwiftUI package in apple/      -> target/swift/release/Rezeptbuch
//!   3. a proper app bundle                -> target/Recipe-Journal.app (localized en/de)
//! The `rezeptbuch` binary then starts that app (see src/main.rs).
//! Other systems: nothing to do here (see PORTING.md for WinUI 3 / GTK 4).

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    for p in ["core/src", "core/Cargo.toml", "apple/Sources", "apple/Package.swift"] {
        println!("cargo:rerun-if-changed={}", root.join(p).display());
    }
    let target = root.join("target");

    // 1. core static library (own target dir, so it never waits for this build's lock)
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut cmd = Command::new(cargo);
    cmd.current_dir(&root)
        .args(["build", "-p", "rezeptbuch-core", "--release", "--lib", "--target-dir"])
        .arg(target.join("core-ffi"));
    for v in ["CARGO_TARGET_DIR", "CARGO_ENCODED_RUSTFLAGS", "RUSTFLAGS", "CARGO_MAKEFLAGS", "MAKEFLAGS", "MFLAGS", "CARGO_BUILD_TARGET"] {
        cmd.env_remove(v);
    }
    run(&mut cmd, "Rust-Kern");

    // 2. SwiftUI app
    let mut swift = Command::new("swift");
    swift
        .args(["build", "-c", "release", "--disable-sandbox", "--package-path"])
        .arg(root.join("apple"))
        .arg("--scratch-path")
        .arg(target.join("swift"));
    run(&mut swift, "SwiftUI-App");
    let binary = target.join("swift/release/Rezeptbuch");

    // 3. app bundle "Recipe-Journal.app" (German name "Rezeptbuch" via InfoPlist.strings)
    let app = target.join("Recipe-Journal.app");
    let bundle = app.join("Contents");
    std::fs::create_dir_all(bundle.join("MacOS")).unwrap();
    let exe = bundle.join("MacOS/Recipe-Journal");
    let _ = std::fs::remove_file(&exe);
    std::fs::copy(&binary, &exe).expect("App kopieren");
    std::fs::write(bundle.join("Info.plist"), INFO_PLIST).unwrap();
    // 4. translations: compile the shared String Catalog into en.lproj / de.lproj
    let resources = bundle.join("Resources");
    std::fs::create_dir_all(&resources).unwrap();
    let mut strings = Command::new("xcrun");
    strings
        .args(["xcstringstool", "compile"])
        .arg(root.join("apple/Sources/Rezeptbuch/Localizable.xcstrings"))
        .arg("--output-directory")
        .arg(&resources);
    run(&mut strings, "Übersetzungen");
    for (lang, name) in [("en", "Recipe-Journal"), ("de", "Rezeptbuch")] {
        let dir = resources.join(format!("{lang}.lproj"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("InfoPlist.strings"),
            format!("CFBundleName = \"{name}\";\nCFBundleDisplayName = \"{name}\";\n"),
        )
        .unwrap();
    }
    let _ = Command::new("codesign").args(["--force", "--sign", "-"]).arg(&app).status();
    println!("cargo:rustc-env=REZEPTBUCH_MAC_APP={}", exe.display());
}

fn run(cmd: &mut Command, what: &str) {
    let status = cmd.status().unwrap_or_else(|e| panic!("{what} konnte nicht gebaut werden: {e}"));
    if !status.success() {
        panic!("{what} konnte nicht gebaut werden ({status})");
    }
}

const INFO_PLIST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Recipe-Journal</string>
  <key>CFBundleDisplayName</key><string>Recipe-Journal</string>
  <key>CFBundleIdentifier</key><string>app.recipejournal.mac</string>
  <key>CFBundleExecutable</key><string>Recipe-Journal</string>
  <key>CFBundleLocalizations</key><array><string>en</string><string>de</string></array>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.4.0</string>
  <key>CFBundleVersion</key><string>4</string>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>LSMinimumSystemVersion</key><string>26.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.food-and-drink</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key><string>Rezeptarchiv</string>
      <key>CFBundleTypeRole</key><string>Viewer</string>
      <key>LSHandlerRank</key><string>Alternate</string>
      <key>CFBundleTypeExtensions</key><array><string>paprikarecipes</string><string>paprikarecipe</string></array>
    </dict>
  </array>
</dict>
</plist>
"#;
