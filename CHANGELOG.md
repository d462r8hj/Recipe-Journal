# Changelog

## Unreleased

### Added
- **Native Windows app (WinUI 3)** in `windows/`, replacing the egui window on Windows: Mica window,
  navigation pane with the recipe filters and categories, list / compact / grid view, recipe page with
  scaling, timers and Windows notifications, cooking mode, editor, shopping lists, pantry, meal planner,
  menus, import (files, folders, web pages, text, drag and drop) and export, settings in the Windows 11 style.
  Windows shortcuts: Ctrl+N, Ctrl+F, Ctrl+E, Ctrl+S, Ctrl+I, Ctrl+O, F5, F11, Del, Esc, F1 (list of shortcuts).
  German and English like the other apps. ZIP and MSI now ship this app (self-contained, no runtime needed).

### Fixed
- **iPhone/iPad:** the welcome screen no longer runs off the screen (e.g. iPhone 15); “Use iCloud Drive”
  and “Choose Another Folder …” now open the system folder picker (they did nothing before), and
  “Try It First with Sample Recipes” lets you continue without choosing a folder.

### Changed
- **iCloud on iPhone/iPad:** “Use iCloud Drive” now finds or creates the app's own folder in iCloud Drive
  (“Recipe-Journal” in Files and Finder) instead of asking for a folder. This needs a build signed with a
  developer team that has iCloud enabled; unsigned builds still show the folder picker. On the Mac the same
  button uses that folder once it exists, so Mac and iPhone share it automatically.

## 0.5.0-alpha.2 – 8 Dec 2026 (early alpha, Windows)

First build for **Windows** (x64): the same egui desktop app as on Linux. Unzip and start
`Recipe-Journal.exe`.

### Installer
- `Recipe-Journal-0.5.0.2-windows-x64.msi`: installs for all users into Program Files with a Start menu entry
  and an entry under Installed apps; later versions upgrade it in place.

### Known limitations
- No notification when a kitchen timer ends (Linux only so far)
- No installer and no code signature; Windows SmartScreen warns on first start
- Screen reader, high DPI and synced folders have not been tested on Windows yet

## 0.5.0-alpha.1 – 29 Nov 2026 (early alpha, Linux)

First version for **Linux** (GNOME and KDE, Wayland and X11). The Mac and iPhone/iPad apps are
unchanged since 0.4.0-alpha.1; their DMG and IPA are added to this release from a Mac.

### New
- Full desktop app (egui, pure Rust) on the same core as the Apple apps: recipes with search,
  filters, categories, list/compact/grid, scaling, pin/favourite/rating, editor with photo and trash
- Cookbook folders anywhere (Nextcloud, Syncthing, Dropbox, network drive, Git); changes from
  other devices load automatically; storage format per cookbook with conversion
- Import of files and whole folders (Paprika, JSON, Markdown, Cooklang, HTML, SQLite) and export in
  open formats or Paprika, through the system file dialogs; drag and drop; “Open with” from the file manager
- Shopping lists by aisle or recipe, pantry, meal planner, menus
- Cooking mode with timers and a desktop notification when a timer ends
- “Paste URL and import” and “paste text → recipe” (no built-in browser)
- English and German, light and dark mode following the desktop, keyboard shortcuts (F1),
  screen reader support (AccessKit)
- Packaging: Flatpak, AppImage script, `.desktop` file, icon and file associations
- Core: numbered cooking steps (`steps`), Syncthing/GVfs/KIO folders recognised, config under
  `XDG_CONFIG_HOME`

### Files
| File | For |
|---|---|
| `Recipe-Journal-0.5.0-alpha.1-x86_64.flatpak` | Linux (any distribution with Flatpak) – `flatpak install --user …` |
| `Recipe-Journal-0.5.0-alpha.1-x86_64.AppImage` | Linux without installing – make it executable and run it |
| `Recipe-Journal-0.5.0-alpha.1-linux-x86_64.tar.gz` | Linux without Flatpak (binary, menu entry, icons, file types) |
| `SHA256SUMS-0.5.0-alpha.1-linux.txt` | checksums |

### Known limitations
- No scanning from a photo on Linux yet (paste the text instead).
- Web import works for pages that contain schema.org recipe data in their HTML; pages behind a login
  or rendered only by JavaScript may not work.
- Tested on a Wayland desktop; KDE, X11 and the Orca screen reader still need a manual pass.
- Please back up your recipe folder first – this is an early test version.

## 0.4.0-alpha.1 – 28 Nov 2026 (early alpha)

First test version for **macOS, iPadOS and iOS** (version 26 or newer each).

### New
- Native SwiftUI app with Liquid Glass for Mac, iPad and iPhone on a shared Rust core
- Recipes in open formats (schema.org JSON in the Nextcloud Cookbook layout, Markdown); import of
  Paprika files, Cooklang, JSON, web pages and SQLite databases – including whole folders
- Sync via iCloud Drive (or Nextcloud, Dropbox …): choose the same folder on every device
- Shopping lists, pantry, meal planner, menus, cooking mode with timers, browser with recipe import
- iPhone/iPad: timers as Live Activities, scan recipes and shopping lists with the camera
- English and German (English “Recipe-Journal”, German “Rezeptbuch”)

### Files
| File | For |
|---|---|
| `Recipe-Journal-0.4.0-alpha.1-macOS.dmg` | Mac with Apple silicon, macOS 26+ |
| `Recipe-Journal-0.4.0-alpha.1-iOS.ipa` | iPhone/iPad, iOS/iPadOS 26+ |
| `SHA256SUMS-0.4.0-alpha.1.txt` | checksums |

### Known limitations of this alpha
- **Mac:** not notarized (ad-hoc signed only). On first launch, right-click the app in Finder › “Open”,
  or allow it under System Settings › Privacy & Security.
- **iPhone/iPad:** the IPA is **unsigned**. It can only be installed by signing it yourself (e.g. Xcode with
  your own developer team, or a sideloading tool). A TestFlight build will follow once an Apple developer
  account is set up.
- Live Activities, the document camera and iCloud sync between two devices have only been tested in the
  simulator or individually, not yet on real devices.
- Windows and Linux: no package yet (see `BACKLOG.md`).
- Please back up your data first – the format is open, but this is an early test version.

## 0.3.0
- Native macOS app, open recipe formats, Paprika import (first state with Git history)
