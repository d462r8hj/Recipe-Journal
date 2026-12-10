# Recipe-Journal

A recipe manager for Mac, iPad, iPhone and Linux – a native SwiftUI interface with Liquid Glass on the
Apple devices and a pure-Rust desktop app (egui) on Linux, both on top of the same platform-independent
Rust core. Available in English and German (German name: “Rezeptbuch”).

- Recipes stored in open formats (schema.org JSON in the Nextcloud Cookbook layout, Markdown, Cooklang)
- Import of Paprika files (`.paprikarecipes`, `.paprikarecipe`), JSON, HTML pages and SQLite databases – including whole folders
- Store your cookbook wherever you like: iCloud Drive, Nextcloud, Syncthing, Dropbox, OneDrive, a network drive or Git
- Shopping lists, pantry, meal planner, menus, cooking mode with timers, built-in browser with recipe import
  (Linux: paste a web address or copied text; timer notifications through the desktop)
- iPhone/iPad: timers as Live Activities (Lock Screen, Dynamic Island) with a notification when they finish,
  scan recipes and shopping lists with the camera (on-device text recognition), extract recipes from copied text
- Sync via iCloud Drive: choose the same folder on every device

## Download

Early alpha builds (macOS DMG, iOS IPA, Windows ZIP) are attached to the
[GitHub releases](https://github.com/d462r8hj/Recipe-Journal/releases). See [CHANGELOG.md](CHANGELOG.md)
for what's included and the known limitations (the Mac app is not notarized, the IPA is unsigned).

## Building

```sh
cargo build            # builds the core and the macOS app (target/Recipe-Journal.app)
cargo run              # starts the app
cargo test -p rezeptbuch-core
```

iPhone/iPad:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
apple/iOS/build-core.sh                                   # core as an XCFramework
xcodegen generate --spec apple/iOS/project.yml            # optional, the project is checked in
open apple/iOS/RecipeJournal.xcodeproj                    # set your team (enable iCloud), run on a device
```

Release files:

```sh
scripts/make-release.sh 0.4.0-alpha.1      # DMG + IPA + checksums in target/release-files/
scripts/publish-release.sh 0.4.0-alpha.1   # GitHub pre-release with those files (needs gh with write access)
```

Linux (GNOME, KDE; Wayland and X11):

```sh
cargo run                         # opens the desktop app (egui)
cargo run -p recipe-journal-gtk   # GTK 4 / libadwaita app in linux/ (replaces egui later; needs GTK 4.14+, libadwaita 1.5+)
scripts/install-linux.sh          # menu entry, icon and file types in ~/.local
scripts/build-flatpak.sh          # Flatpak bundle in target/release-files/
```

Windows (native WinUI 3 app in `windows/`, needs the .NET 8 SDK):

```powershell
powershell -ExecutionPolicy Bypass -File windows\build.ps1                         # core DLL + WinUI app
powershell -ExecutionPolicy Bypass -File scripts\make-release.ps1 0.6.0-alpha.1   # ZIP in target\release-files\
powershell -ExecutionPolicy Bypass -File scripts\make-msi.ps1 0.6.0.1             # MSI installer (needs WiX 5)
```

Requirements: Rust (1.95+), Xcode 26 or newer for macOS/iOS 26+. The egui app needs no GTK; details and
Windows in [PORTING.md](PORTING.md) and [BACKLOG.md](BACKLOG.md).

## License

MIT – see [LICENSE](LICENSE).
