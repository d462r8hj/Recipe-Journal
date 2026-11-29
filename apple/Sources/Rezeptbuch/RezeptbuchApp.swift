import SwiftUI
#if os(macOS)
import AppKit
#else
import UserNotifications
#endif

@main
struct RezeptbuchApp: App {
    #if os(macOS)
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    #endif
    @State private var model = AppModel.shared

    #if os(iOS)
    init() {
        UNUserNotificationCenter.current().delegate = NotificationPresenter.shared
        let args = ProcessInfo.processInfo.arguments
        AppModel.shared.start(demo: args.contains("--demo"))
        if let i = args.firstIndex(of: "--show"), i + 1 < args.count {
            AppModel.shared.applyShowArgument(args[i + 1])
        }
    }
    #endif

    var body: some Scene {
        #if os(macOS)
        WindowGroup("Rezeptbuch", id: "main") {
            RootView()
                .environment(model)
                .frame(minWidth: 980, minHeight: 600)
                .tint(Color.paprika)
        }
        .defaultSize(width: 1240, height: 800)
        .commands { AppCommands(model: model) }

        WindowGroup("Zubereitung", id: "cook", for: String.self) { $uid in
            CookModeView(uid: uid ?? "")
                .tint(Color.paprika)
                .environment(model)
                .frame(minWidth: 760, minHeight: 520)
        }
        .defaultSize(width: 1100, height: 760)
        #else
        WindowGroup {
            RootView()
                .environment(model)
                .tint(Color.paprika)
        }
        #endif
    }
}

extension AppModel {
    /// Test aid: open a given screen (`--show recipe|cook|groceries|pantry|mealPlan|menus|share|settings`).
    func applyShowArgument(_ what: String) {
        if what == "recipe" || what == "cook" {
            if let first = visibleRecipes().first {
                recipePath = [first.uid]
                if what == "cook" { cooking = first.uid }
            }
        } else if what == "drawer" {
            drawerOpen = true
        } else if what == "folderpicker" {
            folderPickerShown = true
        } else if what == "icloud" {
            useICloud()
        } else if let s = AppSection(rawValue: what) {
            section = s
        }
    }
}

#if os(macOS)

struct AppCommands: Commands {
    let model: AppModel
    var body: some Commands {
        CommandGroup(replacing: .newItem) {
            Button("Neues Rezept") { model.section = .recipes; model.newRecipe() }
                .keyboardShortcut("n")
            Button("Importieren …") { model.chooseImport() }
                .keyboardShortcut("i")
            Button("Alle Rezepte exportieren (schema.org JSON) …") { model.export([], suggested: model.cookbookName, format: "json") }
                .keyboardShortcut("e", modifiers: [.command, .shift])
        }
        CommandMenu("Kochbuch") {
            Button("Jetzt synchronisieren") {
                _ = try? Core.call(["cmd": "rescan"])
                model.reloadAll()
            }
            .keyboardShortcut("r")
            Button("Anderes Kochbuch öffnen …") { model.pickCookbookFolder() }
            Divider()
            ForEach(AppSection.allCases) { s in
                Button(s.title) { model.section = s }
            }
        }
    }
}

final class AppDelegate: NSObject, NSApplicationDelegate {
    private var screenshotPath: String?

    func applicationWillFinishLaunching(_ notification: Notification) {
        let args = CommandLine.arguments
        if let i = args.firstIndex(of: "--screenshot"), i + 1 < args.count {
            screenshotPath = args[i + 1]
            // A check must never take focus from what the person is doing.
            NSApp.setActivationPolicy(.accessory)
        }
    }

    @MainActor
    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.applicationIconImage = makeAppIcon()
        let model = AppModel.shared
        model.start(demo: screenshotPath != nil)
        let files = CommandLine.arguments.dropFirst().filter {
            $0.hasSuffix(".paprikarecipes") || $0.hasSuffix(".paprikarecipe")
        }
        if !files.isEmpty, model.status.open { model.importItems(files.map { URL(fileURLWithPath: $0) }) }
        // Test aid: `--show recipe|groceries|pantry|mealPlan|menus|share|settings` opens that screen.
        if let i = CommandLine.arguments.firstIndex(of: "--show"), i + 1 < CommandLine.arguments.count {
            let what = CommandLine.arguments[i + 1]
            if what == "recipe" {
                if let first = model.visibleRecipes().first { model.recipePath = [first.uid] }
            } else if let s = AppSection(rawValue: what) {
                model.section = s
            }
        }
        if let path = screenshotPath { scheduleScreenshot(path) }
    }

    @MainActor
    func application(_ application: NSApplication, open urls: [URL]) {
        AppModel.shared.importItems(urls)
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }

    /// Picture of one of our own windows as composited by the window server.
    /// (Own windows need no screen-recording permission.) Looked up at run time
    /// because the function is hidden from newer SDK headers.
    private static func windowImage(_ window: NSWindow) -> CGImage? {
        typealias Capture = @convention(c) (CGRect, UInt32, UInt32, UInt32) -> Unmanaged<CGImage>?
        guard let handle = dlopen("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics", RTLD_NOW),
              let sym = dlsym(handle, "CGWindowListCreateImage") else { return nil }
        let capture = unsafeBitCast(sym, to: Capture.self)
        let includingWindow: UInt32 = 1 << 3
        let ignoreFraming: UInt32 = 1 << 0, bestResolution: UInt32 = 1 << 3
        return capture(.null, includingWindow, UInt32(window.windowNumber), ignoreFraming | bestResolution)?.takeRetainedValue()
    }

    /// About 120 frames (2 s) after start, save the window as PNG and quit.
    @MainActor
    private func scheduleScreenshot(_ path: String) {
        DispatchQueue.main.asyncAfter(deadline: .now() + 2.5) {
            let window = NSApp.windows.first { $0.isVisible && $0.contentView != nil && $0.frame.width > 400 }
            var ok = false
            // Preferred: the window server's picture of our own window (includes Liquid Glass).
            if let window, let cg = Self.windowImage(window) {
                let rep = NSBitmapImageRep(cgImage: cg)
                if let data = rep.representation(using: .png, properties: [:]) {
                    let url = URL(fileURLWithPath: path)
                    try? FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
                    ok = (try? data.write(to: url)) != nil
                }
            }
            if !ok, let window, let view = window.contentView?.superview ?? window.contentView {
                view.layoutSubtreeIfNeeded()
                let rect = view.bounds
                if let rep = view.bitmapImageRepForCachingDisplay(in: rect) {
                    view.cacheDisplay(in: rect, to: rep)
                    if let data = rep.representation(using: .png, properties: [:]) {
                        let url = URL(fileURLWithPath: path)
                        try? FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
                        ok = (try? data.write(to: url)) != nil
                    }
                }
            }
            if !ok { FileHandle.standardError.write(Data("Screenshot fehlgeschlagen\n".utf8)) }
            exit(ok ? 0 : 1)
        }
    }
}
#endif
