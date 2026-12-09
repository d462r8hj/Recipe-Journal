# Recipe-Journal – architecture and porting

```
core/      Rust core (all logic, platform-independent, tested: cargo test -p rezeptbuch-core)
  include/rezeptbuch.h   C interface: rb_call(json) -> json, rb_free
apple/     Native Apple apps, shared SwiftUI code (Liquid Glass) for macOS, iPadOS and iOS
  Sources/Rezeptbuch/   shared interface (+ Localizable.xcstrings, de/en)
  Package.swift         macOS app – built by `cargo build`
  iOS/                  Xcode project (project.yml), Live Activity widget, build-core.sh
src/       Launcher `rezeptbuch` (macOS: starts the SwiftUI app; Linux/Windows: the egui app)
src/classic/  Desktop app (egui/eframe) – the Linux app today, the shared path for Windows later
packaging/ linux/ (.desktop, MIME types, AppStream metainfo, icons), flatpak/ (manifest)
scripts/   make-release.sh (Mac: DMG + IPA; Linux: Flatpak, AppImage, tar.gz), publish-release.sh,
           build-flatpak.sh, build-appimage.sh, install-linux.sh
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
- **iCloud:** “Use iCloud Drive” finds or creates the app's own folder in iCloud Drive (iCloud container
  `iCloud.app.recipejournal.ios`, shown as “Recipe-Journal” in Files and Finder). iOS only allows that
  with the iCloud entitlement, which takes effect when the app is signed with a developer team
  (Xcode › Signing & Capabilities › iCloud › iCloud Documents; the entitlements are already in
  `project.yml`). The container id is “iCloud.” + bundle id – change both together. Unsigned builds and
  devices without iCloud fall back to the system folder picker; a picked folder is remembered as a
  security-scoped bookmark. On the Mac, “Use iCloud Drive” opens the same app folder
  (`~/Library/Mobile Documents/iCloud~app~recipejournal~ios/Documents`) once an iPhone has created it,
  otherwise “Rezepte” in iCloud Drive. iCloud files that are not downloaded yet are fetched with
  `startDownloadingUbiquitousItem`. Nextcloud, Dropbox etc. work through the Files app and the picker.
- **Timers:** ActivityKit Live Activity (Lock Screen, Dynamic Island, StandBy) plus a time-sensitive notification.
- **Scanning:** VisionKit document camera or photos → Vision text recognition (de/en) → `parse_text` in the core.
- **Languages:** String Catalog (source German, English translated); app name “Recipe-Journal” in English,
  “Rezeptbuch” in German (InfoPlist.xcstrings). Extend the catalog in Xcode for more languages.

## Windows: WinUI 3 (C#, Windows App SDK) – done
The native Windows app lives in `windows/RecipeJournal` (see [windows/README.md](windows/README.md)).
1. `windows\build.ps1` builds `rezeptbuch_core.dll` (crate-type `cdylib`, static CRT) and the WinUI project.
2. The project copies the DLL, the String Catalog and `Strings\*.json` as content.
3. Binding (`Core.cs`):
   ```csharp
   [DllImport("rezeptbuch_core", CallingConvention = CallingConvention.Cdecl)] static extern IntPtr rb_call(byte[] utf8Json);
   [DllImport("rezeptbuch_core", CallingConvention = CallingConvention.Cdecl)] static extern void rb_free(IntPtr s);
   // JSON via System.Text.Json; answer: Marshal.PtrToStringUTF8(ptr), then rb_free(ptr)
   ```
4. Interface: `NavigationView` with the recipe filters nested under “Recipes”, list + recipe page
   side by side, Mica, `CommandBar` toolbars, `ContentDialog`s, Windows 11 settings cards.
   The welcome screen offers OneDrive when it is set up.
5. The models in `apple/Sources/Rezeptbuch/Core.swift` show the JSON fields; `Models.cs` mirrors them.

## Linux: egui desktop app (Rust) – done
Decided in [BACKLOG.md](BACKLOG.md): the egui window in `src/classic/` became the full Linux app.
Pure Rust, no GTK/libadwaita/Qt; the same code is the starting point for Windows.

**Build and run**
```sh
cargo run                         # opens the app (Wayland or X11)
cargo test -p rezeptbuch-core     # core
cargo test -p rezeptbuch          # desktop app (translations, timers, sorting)
scripts/install-linux.sh          # binary + menu entry + icon + file types into ~/.local
scripts/build-flatpak.sh          # Flatpak bundle in target/release-files/
scripts/build-appimage.sh         # AppImage (needs appimagetool)
```
Build dependencies on a plain distro: Rust 1.95+, a C compiler (SQLite and `ring` are compiled
from source), the Wayland/X11 and Vulkan/OpenGL libraries any desktop has. No GTK headers.

**How it is built** (`src/classic/`)
| File | What |
|---|---|
| `core.rs` | `rezeptbuch_core::call(json)` + models that mirror `Core.swift` – the only way to the logic |
| `model.rs` | state and actions, like `AppModel.swift` (filters, sorting, saving, documents) |
| `app.rs` | window: toolbar, sidebar, three columns, keyboard shortcuts, toasts |
| `recipes.rs`, `detail.rs`, `editor.rs`, `cook.rs` | recipe list/grid, recipe page, editor, cooking mode |
| `planning.rs` | shopping lists, pantry, meal planner, menus |
| `pages.rs` | share & import (export, bulk import, web page, text), settings, first start, dialogs |
| `jobs.rs` | background work: import, format conversion, `poll`, web download, photo decoding |
| `timers.rs`, `platform.rs` | kitchen timers; freedesktop notifications and colour scheme over D-Bus (`zbus`) |
| `i18n.rs`, `theme.rs` | English/German, light/dark palette |

**Linux specifics**
- *Layout:* main menu · list · detail like the SwiftUI app (recipe filters and categories sit under
  “Recipes” in the main menu). Below 900 px the main menu folds behind ☰.
- *Files:* system dialogs through the XDG desktop portal (`rfd`), so they look like GNOME or KDE and
  work inside the Flatpak. Drag and drop and `rezeptbuch FILE…` import into the open cookbook.
- *Sync:* `poll` every 3 s (not while editing), so changes from Nextcloud, Syncthing, Dropbox or a
  network drive appear on their own. `describe_location` knows Syncthing, GVfs and KIO mounts.
- *Web import:* no built-in browser. “Paste URL and import” downloads the page (`ureq`, rustls) and
  the core finds the recipe (`parse_web` with `html`); the photo is downloaded too. Pages behind a
  login or rendered only by JavaScript may not work.
- *Timers:* `org.freedesktop.Notifications` (critical urgency, alarm sound hint) plus a window
  attention request.
- *Look:* light/dark follows `org.freedesktop.appearance color-scheme` from the desktop portal
  (GNOME and KDE), override in Settings › Appearance. HiDPI scaling comes from winit.
- *Languages:* texts are looked up in the shared String Catalog
  (`apple/Sources/Rezeptbuch/Localizable.xcstrings`), plus a short table in `i18n.rs` for texts only
  the desktop shows; a test fails when a text has no English translation. Language follows
  `LANGUAGE`/`LANG`, override in Settings › Appearance.
- *Accessibility:* AccessKit (AT-SPI, Orca). Custom-drawn rows report their role, label and
  selection; F1 lists the keyboard shortcuts.
- *Settings of this computer* (language, look, list view) are in
  `$XDG_CONFIG_HOME/rezeptbuch/desktop.json`; the open cookbook in `…/rezeptbuch/config.json`.
- *Flatpak:* `--filesystem=home` so a cookbook folder can be anywhere in the home folder,
  `--share=network` for web import, `--talk-name=org.freedesktop.Notifications` for timers.
- *Screenshots for docs:* `rezeptbuch --screenshot out.png` with `REZEPTBUCH_SHOT_VIEW`
  (`groceries`, `pantry`, `meals`, `menus`, `share`, `settings`, `cook`, `edit`, `grid`),
  `REZEPTBUCH_SHOT_THEME=dark`, `REZEPTBUCH_SHOT_DEMO=0` for the saved cookbook.

On Windows `cargo run` still opens the egui app, but the released Windows app is the WinUI 3 app in `windows/`.
