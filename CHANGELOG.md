# Changelog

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
