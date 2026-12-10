# Backlog – Recipe-Journal

As of: 29 Nov 2026 · current version: 0.4.0-alpha.1 (macOS, iPadOS, iOS); 0.5.0-alpha.1 (Linux, branch `linux-build`)

## Open

### P1 · Windows build
- **Status (8 Dec 2026):** first egui build published as ZIP in 0.5.0-alpha.2. Still open: installer or MSIX,
  timer notifications, tests of screen reader, high DPI, dark mode and synced folders.
- **Requirement:** Recipe-Journal runs on Windows with a Windows-style interface (target: WinUI 3)
  on top of the existing Rust core (`core/`, C interface `rb_call`).
- **Today:** The egui app from the Linux build (`src/classic/`) is the starting point; it has all
  features but is untested on Windows (no notifications or colour-scheme detection there yet,
  no package).
- **Done when:** an installable package (MSIX or installer) is part of the release; recipes, import/export,
  shopping list, meal planner, timers and synced folders (OneDrive, iCloud for Windows, Nextcloud) work;
  English/German; keyboard, screen reader, high DPI and light/dark mode are tested.
- **Open decision:** extend egui vs. WinUI 3 (`windows-reactor` in Rust or C#) – see the analysis below.

### P1 · Linux build – done in 0.5.0-alpha.1 (branch `linux-build`)
- **Decision:** extend egui (pure Rust, no GTK/libadwaita/Qt).
- **Done:** full desktop app in `src/classic/` on `rezeptbuch_core::call`; Flatpak manifest and
  bundle script, AppImage script, `.desktop`, icon, MIME types and file associations for
  `.paprikarecipes`, `.paprikarecipe`, `.cook`, `.json`; timer notifications through the desktop;
  English/German, light/dark from the desktop, keyboard shortcuts, AccessKit; Linux step in
  `scripts/make-release.sh`. See PORTING.md › Linux.
- **Still to test by hand:** Orca screen reader walk-through, KDE Plasma (developed on a Wayland
  tiling desktop), an X11 session, a real Nextcloud/Syncthing folder shared with a second device,
  fractional scaling.

### P1 · Linux: native GTK 4 + libadwaita front end – issue #3 (work on a Linux machine)
Start Claude Code in the project folder on Linux and say **“Work through the Linux tasks in BACKLOG.md”**.
Tick off what is done and commit. Tracking issue: #5. Reference for features, layout and shortcuts: the Windows
app in `windows/RecipeJournal` (PR #6, `windows/README.md`).

Requirements (Arch): `sudo pacman -S rust gtk4 libadwaita pkgconf flatpak-builder`
(Debian/Ubuntu: `libgtk-4-dev libadwaita-1-dev pkg-config`; Fedora: `gtk4-devel libadwaita-devel`).

- [x] **L0 Decide first:** the Linux build above deliberately uses egui because the Craft standard forbids
      linking LGPL code (GTK, libadwaita, Qt), see “Craft standard” below. Issue #3 proposes GTK 4 + libadwaita
      for a GNOME-native look. Check whether the Craft rule still matters for Recipe-Journal. If it does: keep
      egui and only do L9–L10 for the egui app (and close #3 with that reason). If not: continue with L1.
      **Decided:** the owner's goal for all projects is GTK 4 / libadwaita on Linux, egui at most as a bridge,
      so the Craft rule no longer applies here.
- [x] **L1 Skeleton:** new crate `linux/` (binary `recipe-journal-gtk`) on `rezeptbuch_core::call`, app id
      `app.recipejournal.RecipeJournal` (as the existing `.desktop`/metainfo), `AdwApplicationWindow` with
      `AdwToolbarView` + `AdwHeaderBar`, `AdwToastOverlay`, onboarding as `AdwStatusPage`/`AdwCarousel`.
- [x] **L2 Recipes:** `AdwNavigationSplitView` (sidebar: recipes with filters and categories, groceries,
      pantry, meal plan, menus, share); recipe list as `GtkListView` / `GtkGridView` with search, recipe page
      beside it, one pane on narrow windows (`AdwBreakpoint`).
- [x] **L3 Editor and cooking:** editor as `AdwDialog` or a pushed `AdwNavigationPage` (photo via portal),
      cooking mode full screen with large steps and timers; timers as `GNotification` through the desktop.
- [x] **L4 Other pages:** groceries, pantry, meal plan (with recipe picker), menus, share / web import
      (“paste URL”, `parse_web` / `parse_text`), export of all recipes.
- [x] **L5 Files and folders:** `GtkFileDialog` (portals) for choosing the cookbook folder, import and export;
      drag and drop of `.paprikarecipes`, `.cook`, `.json`; reload on changes from Nextcloud/Syncthing.
- [x] **L6 GNOME shortcuts:** Ctrl+N new recipe, Ctrl+F search, Ctrl+E edit, Ctrl+O cookbook, Ctrl+I import,
      F5 reload, F11 cooking mode, Ctrl+Z / Ctrl+Shift+Z, Ctrl+W, Ctrl+Q, Ctrl+, preferences, F10 primary menu,
      Ctrl+? shortcuts dialog.
- [x] **L7 Texts:** German keys; English from `apple/Sources/Rezeptbuch/Localizable.xcstrings` plus
      `windows/RecipeJournal/Strings/desktop.json` (shared desktop texts) and a `linux.json` for Linux-only texts;
      a check like `windows/tools/check-strings.py`.
- [x] **L8 Preferences:** `AdwPreferencesDialog` (language, view, cookbook folder); colour scheme and accent
      from the desktop (`AdwStyleManager`).
- [ ] **L9 Accessibility and display:** Orca walk-through, keyboard only, HiDPI and fractional scaling, high
      contrast, Wayland and X11, GNOME and KDE Plasma.
- [ ] **L10 Test mode and packaging:** (test mode done; Flatpak still builds the egui app) `--demo` / `--screenshot <file>` with a view variable (as
      `RECIPE_JOURNAL_VIEW` on Windows); Flatpak with `org.gnome.Platform` and `cargo-sources.json`, metainfo
      screenshots, release step in `scripts/make-release.sh`.
- [x] **L11 Record the decision** here and in issue #3: does the GTK app replace the egui app on Linux?
      **Yes**, once L9 and the Flatpak part of L10 are done; until then both exist (`cargo run` = egui,
      `cargo run -p recipe-journal-gtk` = GTK). Still to do: note the decision in issue #3.
      State of the GTK app: all pages, editor, cooking mode, timers, file dialogs, drag and drop, reload,
      shortcuts and `--demo` / `--screenshot` with `REZEPTBUCH_SHOT_VIEW` work (checked on the Steam Deck,
      GTK 4.14 / libadwaita 1.5). Deviations from the plan: lists use `GtkListBox`, preferences are a page
      instead of an `AdwPreferencesDialog`, and Linux-only texts live in `src/classic/i18n.rs` (shared with
      the egui app; the test `texts_are_translated` checks them) instead of a `linux.json`.

### P2 · Sync with Nextcloud Cookbook
- **Requirement:** Recipes stay in sync with the [Nextcloud Cookbook](https://apps.nextcloud.com/apps/cookbook)
  app, so the same recipes can be used in the browser via Nextcloud and in Recipe-Journal.
- **Today:** Recipe-Journal already stores recipes in the Nextcloud Cookbook folder layout
  (`Name/recipe.json` + `full.jpg`, schema.org). Pointing the cookbook at the synced Nextcloud
  “Recipes” folder should therefore work at file level – not yet tested against a real Nextcloud.
- **To do:** test with a real Nextcloud Cookbook folder (ids, categories/keywords, image names, thumbnails,
  fields Nextcloud adds); optionally a direct connection via the Cookbook REST API
  (`/apps/cookbook/api/v1/…`) for devices without the Nextcloud desktop/Files sync; app password stored in
  the Keychain/credential store; conflict handling when both sides changed a recipe.
- **Done when:** a recipe created or edited on either side appears on the other with all fields and the
  photo, without duplicates; deletions are handled.

### P2 · Sync with Mealie
- **Requirement:** Two-way sync with a self-hosted [Mealie](https://mealie.io) server (recipes, ideally also
  shopping lists and meal plans).
- **Today:** Recipe-Journal exports schema.org JSON, which Mealie can import, but there is no live sync.
- **To do:** connection to the Mealie REST API with server URL + API token (stored in the Keychain/credential
  store); mapping between Mealie recipe ids/slugs and Recipe-Journal uids (kept in `x-rezeptbuch`);
  initial import from Mealie, then incremental sync by modification date; conflict handling; mapping of
  categories/tags, images, servings and times; optional sync of shopping lists and meal plan.
- **Done when:** connecting a Mealie server shows its recipes in Recipe-Journal and changes flow both ways
  without duplicates; works offline and catches up later.
- **Note:** both syncs belong in the Rust core so that Mac, iPhone/iPad and later Windows/Linux share them.

### P2 · Further items
- Meal planner with day/week/month views like the original.
- Mac recipe page: ingredient column on the left like the original.
- iOS release via TestFlight (Apple developer account, signing; notarization of the Mac DMG).
- Web import without a built-in browser (“paste URL and import”): done for Linux (egui), Windows gets it with the same code.
- Linux: Flathub submission (needs `cargo-sources.json` from flatpak-cargo-generator instead of the vendored folder).
- Linux: scanning a recipe from a photo (no on-device text recognition yet; “paste text” works).

---

## Analysis and recommendation for Windows and Linux

**My recommendation: extend your existing egui interface for Windows and Linux.** Craft Anything itself uses [egui and eframe](https://github.com/storytold/craft-anything), and this way you maintain only one interface in Rust for both systems. macOS, iPadOS and iOS stay with SwiftUI.

| Approach | Closeness to Craft | Feels native | Main drawback |
|---|---|---|---|
| **egui** | high | little | its own look on every system |
| **WinUI 3 with `windows-reactor`** | partial, Rust | yes, on Windows | still young |
| **WinUI 3 with C#** | low | yes, on Windows | second language, binding to the core |
| **GTK 4 + libadwaita** | low because of the license | yes, especially on GNOME | looks out of place on KDE |
| **Kirigami + `cxx-qt`** | low | yes, on KDE | QML, C++/Qt tooling, license |

### Craft standard
Their [rules](https://github.com/storytold/craft-contrib/tree/main/standards) require pure Rust for native apps, without a webview wrapper. In addition, the clean-room rules forbid **linking GPL, LGPL or AGPL code**. GTK, libadwaita, Kirigami and Qt (in the free edition) bring LGPL code with them, even if the Rust binding may be licensed more freely. The LGPL does not forbid you from publishing; this is about ArtCraft's stricter rule. Their README does, however, list `libgtk-3-dev` as a Linux build requirement. What for, I have not checked.

### Native alternatives
- **Windows:** For a native look in Rust I would test [`windows-reactor`](https://docs.rs/windows-reactor/latest/windows_reactor/) with a small prototype. It is declarative and builds on WinUI 3. The documentation I found described it as a preview, so APIs may change. C# is probably the more proven path and is what your `PORTING.md` describes so far.
- **KDE:** For Rust, KDE documents the path [Kirigami with `cxx-qt`](https://develop.kde.org/docs/getting-started/rust/). The logic stays in Rust; you write the interface in QML.
- **GNOME:** `gtk4-rs` and libadwaita fit here, optionally with Relm4. That has been your plan for Linux so far.

Native interfaces for Windows, GNOME **and** KDE together with SwiftUI would be four interfaces. For a hobby or one-person project I advise against it.

### What to check with egui
The “interim window” would have to become a full app. How far it lags behind the SwiftUI version I have not compared. Test early on both systems:
- **Interaction:** keyboard, screen reader (egui supports AccessKit for this), scaling, and light as well as dark mode.
- **Text:** editing long recipes, selecting and copying, input methods and special characters.
- **System features:** file dialogs, drag and drop, timer notifications, recipe file associations and synced folders.
- **Web import:** egui has no browser. Close to Craft would be “paste URL and import recipe”; pages with a login or a lot of JavaScript may not work that way.

Your project uses eframe and egui **0.37**, Craft Anything **0.36**. So I would not downgrade. For the look you can follow the idea of their [design system](https://github.com/storytold/craft-anything/blob/main/docs/design-system.md): central sizes, colors and controls. Create your own style while doing so.

Sources: [Craft Anything](https://github.com/storytold/craft-anything), [ArtCraft standards](https://github.com/storytold/craft-contrib/tree/main/standards), [windows-rs, as of November 2026](https://github.com/microsoft/windows-rs/issues/5445), [windows-reactor](https://docs.rs/windows-reactor/latest/windows_reactor/), [KDE: Rust with Kirigami](https://develop.kde.org/docs/getting-started/rust/), [Relm4](https://docs.rs/relm4)
