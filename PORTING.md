# Recipe-Journal – architecture and porting

```
core/      Rust core (all logic, platform-independent, tested: cargo test -p rezeptbuch-core)
  include/rezeptbuch.h   C interface: rb_call(json) -> json, rb_free
apple/     Native Apple apps, shared SwiftUI code (Liquid Glass) for macOS, iPadOS and iOS
  Sources/Rezeptbuch/   shared interface (+ Localizable.xcstrings, de/en)
  Package.swift         macOS app – built by `cargo build`
  iOS/                  Xcode project (project.yml), Live Activity widget, build-core.sh
src/       Launcher `rezeptbuch` (macOS: starts the SwiftUI app; elsewhere: interim window)
src/classic/  Interim window (egui) for Windows/Linux until the native interfaces exist
scripts/   make-release.sh (DMG + IPA), publish-release.sh (GitHub pre-release)
```

## File formats
`.paprikarecipes` is not an open standard: it is a ZIP of gzip-compressed JSON per recipe, defined by the
Paprika app and not publicly documented. That's why Recipe-Journal stores recipes openly:

| Purpose | Format |
|---|---|
| Storage (default) | schema.org Recipe JSON, one folder per recipe: `Name/recipe.json` + `full.jpg` (Nextcloud Cookbook layout; Mealie, Tandoor, KitchenOwl read it) |
| Storage (alternatives) | Markdown with YAML front matter `Name.md` + `Name.jpg`, or Paprika `.paprikarecipe` |
| Sharing/export | schema.org JSON, Nextcloud Cookbook ZIP, Markdown, Cooklang `.cook`, Paprika `.paprikarecipes` |
| Import | all of the above + Paprika archives/files, HTML with schema.org data, SQLite databases |

Personal data that schema.org has no field for (rating, favorite, notes …) is stored under `"x-rezeptbuch"`;
other apps ignore it. The format is chosen per cookbook (Settings › Storage); “Convert All Now” rewrites
existing recipes. All formats are always read.

## What the core does (the same for every interface)
Cookbooks are folders (iCloud Drive, Nextcloud, Syncthing, Dropbox, OneDrive, network drive, Git); recipes
in open formats (see above); detecting changes from other devices (`poll`); trash; bulk import (files,
folders, `.paprikarecipes`, JSON, HTML with schema.org, SQLite databases); export; shopping lists grouped by
aisle; pantry; meal plan; menus; pinned recipes; scaling amounts; detecting timers in directions; importing
web recipes (`parse_web`); turning scanned or copied text into a recipe (`parse_text`).
All commands are listed in `core/include/rezeptbuch.h`.

## iPhone and iPad
- **Layout:** three columns on iPad and Mac (NavigationSplitView); on iPhone like the original with a
  slide-out main menu (☰), a title button for filters and the search field at the bottom; lists collapse
  via `preferredCompactColumn`.
- **iCloud:** no app-specific container needed – on iPhone/iPad you pick the same iCloud Drive folder as on
  the Mac in the system folder picker. Access is remembered as a security-scoped bookmark; iCloud files that
  are not downloaded yet are fetched with `startDownloadingUbiquitousItem`. Works the same way with
  Nextcloud, Dropbox etc. through the Files app.
- **Timers:** ActivityKit Live Activity (Lock Screen, Dynamic Island, StandBy) plus a time-sensitive notification.
- **Scanning:** VisionKit document camera or photos → Vision text recognition (de/en) → `parse_text` in the core.
- **Languages:** String Catalog (source German, English translated); app name “Recipe-Journal” in English,
  “Rezeptbuch” in German (InfoPlist.xcstrings). Extend the catalog in Xcode for more languages.

## Windows: WinUI 3 (C#, Windows App SDK)
See [BACKLOG.md](BACKLOG.md) for the open decision (extend egui vs. WinUI 3).
1. `cargo build -p rezeptbuch-core --release` → `rezeptbuch_core.dll` (crate-type `cdylib` is set).
2. New WinUI 3 project “RecipeJournal.Windows”, copy the DLL as content.
3. Binding:
   ```csharp
   [DllImport("rezeptbuch_core", CallingConvention = CallingConvention.Cdecl)] static extern IntPtr rb_call(byte[] utf8Json);
   [DllImport("rezeptbuch_core", CallingConvention = CallingConvention.Cdecl)] static extern void rb_free(IntPtr s);
   // JSON via System.Text.Json; answer: Marshal.PtrToStringUTF8(ptr), then rb_free(ptr)
   ```
4. Interface like macOS: `NavigationView` (main menu on the left) + `ListView` (filters) + content;
   Mica/Acrylic as material, `CommandBar` for the toolbar. Default folder: OneDrive.
5. The models in `apple/Sources/Rezeptbuch/Core.swift` show the JSON fields.

## Linux: GTK 4 + libadwaita (Rust)
See [BACKLOG.md](BACKLOG.md) – note the license question (LGPL) for GTK/libadwaita.
1. New crate `linux/` with `gtk4`, `libadwaita`, `rezeptbuch-core` (directly as a Rust dependency,
   `rezeptbuch_core::call(json)`).
2. `adw::NavigationSplitView` / `adw::OverlaySplitView` for the three columns, `adw::HeaderBar`.
3. Start it from the launcher `src/main.rs` under `cfg(target_os = "linux")` instead of the interim window.

Until then, `cargo run` on Windows/Linux opens the interim window with the same file format.
