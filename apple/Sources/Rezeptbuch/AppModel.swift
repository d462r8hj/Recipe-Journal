import Observation
import SwiftUI
import UniformTypeIdentifiers

enum AppSection: String, CaseIterable, Identifiable, Hashable {
    case recipes, browser, groceries, pantry, mealPlan, menus, share, settings
    var id: String { rawValue }
    var title: String {
        switch self {
        case .recipes: String(localized: "Rezepte")
        case .browser: String(localized: "Browser")
        case .groceries: String(localized: "Einkaufsliste")
        case .pantry: String(localized: "Vorratskammer")
        case .mealPlan: String(localized: "Speiseplaner")
        case .menus: String(localized: "Menüs")
        case .share: String(localized: "Teilen & Import")
        case .settings: String(localized: "Einstellungen")
        }
    }
    var icon: String {
        switch self {
        case .recipes: "archivebox"
        case .browser: "safari"
        case .groceries: "basket"
        case .pantry: "cabinet"
        case .mealPlan: "calendar"
        case .menus: "menucard"
        case .share: "person.2"
        case .settings: "gearshape"
        }
    }
}

enum RecipeFilter: Hashable {
    case all, newest, topRated, favorites, uncategorized, trash
    case category(String)

    var title: String {
        switch self {
        case .all: String(localized: "Alle Rezepte")
        case .newest: String(localized: "Neueste")
        case .topRated: String(localized: "Am besten bewertet")
        case .favorites: String(localized: "Favoriten")
        case .uncategorized: String(localized: "Unkategorisiert")
        case .trash: String(localized: "Papierkorb")
        case .category(let c): c
        }
    }
}

enum ViewMode: String, CaseIterable { case list, compact, grid }
enum SortOrder: String, CaseIterable {
    case name = "Name", created = "Hinzugefügt", rating = "Bewertung", time = "Gesamtzeit"

    var label: String {
        switch self {
        case .name: String(localized: "Name")
        case .created: String(localized: "Hinzugefügt")
        case .rating: String(localized: "Bewertung")
        case .time: String(localized: "Gesamtzeit")
        }
    }
}

/// Everything the windows show. Data lives in the Rust core; this mirrors it.
@MainActor @Observable
final class AppModel {
    static let shared = AppModel()

    var status = CoreStatus()
    var recipes: [Summary] = []
    var trash: [Summary] = []
    var categories: [CategoryCount] = []
    var groceries: [GroceryList] = []
    var pantry: [PantryItem] = []
    var meals: [Meal] = []
    var menus: [RecipeMenu] = []
    var settings = CookbookSettings()

    var section: AppSection = .recipes
    var filter: RecipeFilter = .all
    var search = ""
    var searchHits: Set<String>?
    var sort: SortOrder = .name
    var viewMode: ViewMode = .list
    var recipePath: [String] = []
    var selectedList: String?
    var selectedMenu: String?
    var pantryFilter = "Alle"
    var weekOffset = 0
    var browserURL = URL(string: "https://duckduckgo.com/?q=rezept")!
    var browserBookmarks: [String] = ["https://duckduckgo.com/?q=rezept"]
    var sharePage = "export"
    var settingsPage = "storage"
    var editing: Recipe?
    /// Recipe shown in the cooking view (iPhone/iPad: full screen; Mac: own window).
    var cooking: String?
    var importerShown = false
    var folderPickerShown = false
    var folderPickCopies = false
    var exportDocument: ExportDocument?
    var scannerShown = false
    var scanTarget: ScanTarget = .recipe
    var drawerOpen = false
    var toast: String?
    var busy: String?
    var needsOnboarding = false
    var screenshotMode = false

    let timers = TimerStore()
    private var photoCache: [String: PlatformImage] = [:]
    private var pollTask: Task<Void, Never>?

    // MARK: loading

    func start(demo: Bool) {
        screenshotMode = demo
        do {
            if !demo, let dir = Self.restoreBookmarkedFolder() {
                status = try Core.decode(CoreStatus.self, ["cmd": "open", "dir": dir])
            } else {
                status = try Core.decode(CoreStatus.self, ["cmd": demo ? "open_demo" : "open_saved"])
            }
        } catch { sayText(error.localizedDescription) }
        needsOnboarding = !status.open
        reloadAll()
        if !demo { startPolling() }
    }

    func reloadAll() {
        guard status.open else { return }
        reloadRecipes()
        reloadDocs()
    }

    func reloadRecipes() {
        recipes = (try? Core.decode([Summary].self, ["cmd": "recipes"])) ?? []
        trash = (try? Core.decode([Summary].self, ["cmd": "trash_list"])) ?? []
        categories = (try? Core.decode([CategoryCount].self, ["cmd": "categories"])) ?? []
        status = (try? Core.decode(CoreStatus.self, ["cmd": "status"])) ?? status
        updateSearch()
        downloadPendingCloudFiles()
    }

    func reloadDocs() {
        groceries = (try? Core.decode([GroceryList].self, ["cmd": "doc_get", "name": "groceries"])) ?? []
        pantry = (try? Core.decode([PantryItem].self, ["cmd": "doc_get", "name": "pantry"])) ?? []
        meals = (try? Core.decode([Meal].self, ["cmd": "doc_get", "name": "meals"])) ?? []
        menus = (try? Core.decode([RecipeMenu].self, ["cmd": "doc_get", "name": "menus"])) ?? []
        settings = (try? Core.decode(CookbookSettings.self, ["cmd": "doc_get", "name": "settings"])) ?? CookbookSettings()
        if selectedList == nil || !groceries.contains(where: { $0.id == selectedList }) { selectedList = groceries.first?.id }
        if selectedMenu == nil { selectedMenu = menus.first?.id }
    }

    /// Another device changed the synced folder -> reload.
    private func startPolling() {
        pollTask?.cancel()
        pollTask = Task { [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: .seconds(3))
                guard let self, self.status.open, self.editing == nil else { continue }
                let changed = await Task.detached { (try? Core.call(["cmd": "poll"])) as? Bool ?? false }.value
                if changed {
                    self.photoCache.removeAll()
                    self.reloadAll()
                    self.say("Änderungen aus \(localizedService(self.status.service)) geladen")
                }
            }
        }
    }

    /// Short message at the bottom (translated).
    func say(_ text: LocalizedStringResource) {
        sayText(String(localized: text))
    }

    /// Message that is already a finished string (e.g. an error from the system).
    func sayText(_ text: String) {
        toast = text
        Task { @MainActor in
            try? await Task.sleep(for: .seconds(3.5))
            if self.toast == text { self.toast = nil }
        }
    }

    // MARK: cookbooks

    func openCookbook(_ path: String, copy: Bool = false) {
        do {
            status = try Core.decode(CoreStatus.self, ["cmd": "open", "dir": path, "copy": copy])
            needsOnboarding = false
            photoCache.removeAll()
            recipePath = []
            filter = .all
            reloadAll()
            startPolling()
            say("Kochbuch „\(status.folder ?? "")“ geöffnet")
        } catch { sayText(error.localizedDescription) }
    }

    /// Mac: the "Rezepte" folder in iCloud Drive. iPhone/iPad: the system folder picker
    /// opens (choose or create a folder in iCloud Drive) – the same folder syncs everywhere.
    /// Look around with the sample cookbook (kept in memory, nothing is written).
    func tryWithSamples() {
        status = (try? Core.decode(CoreStatus.self, ["cmd": "open_demo"])) ?? status
        needsOnboarding = false
        reloadAll()
    }

    /// The app's own folder in iCloud Drive (shown as "Recipe-Journal"/"Rezeptbuch" in Files and Finder).
    /// iOS only lets an app create and find a folder there through its iCloud container,
    /// which needs the iCloud permission of a signed build.
    static let iCloudContainerFolder = "iCloud~app~recipejournal~ios"

    /// iCloud: use the app's own iCloud folder (found or created automatically).
    /// Falls back to the system folder picker when the build has no iCloud permission
    /// (e.g. unsigned alpha) or iCloud Drive is off.
    func useICloud(copy: Bool? = nil) {
        let copy = copy ?? (status.demo == true ? false : status.open)
        #if os(macOS)
        // Same folder as on iPhone/iPad when it exists, else "Rezepte" in iCloud Drive.
        let shared = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Mobile Documents/\(Self.iCloudContainerFolder)/Documents")
        if FileManager.default.fileExists(atPath: shared.path) {
            openCookbook(shared.path, copy: copy)
        } else if let d = status.defaultIcloud {
            openCookbook(d, copy: copy)
        }
        #else
        busy = String(localized: "Suche den iCloud-Ordner …")
        Task {
            // Apple: ask for the container off the main thread (it may set it up first).
            let folder = await Task.detached { () -> URL? in
                guard let base = FileManager.default.url(forUbiquityContainerIdentifier: nil) else { return nil }
                let docs = base.appendingPathComponent("Documents", isDirectory: true)
                try? FileManager.default.createDirectory(at: docs, withIntermediateDirectories: true)
                return FileManager.default.fileExists(atPath: docs.path) ? docs : nil
            }.value
            busy = nil
            if let folder {
                UserDefaults.standard.removeObject(forKey: Self.bookmarkKey) // no picked folder any more
                openCookbook(folder.path, copy: copy)
            } else {
                say("Kein eigener iCloud-Ordner verfügbar – bitte wähle einen Ordner in iCloud Drive.")
                pickCookbookFolder(copy: copy)
            }
        }
        #endif
    }

    var iCloudAvailableHere: Bool {
        #if os(macOS)
        status.icloudAvailable
        #else
        iCloudSignedIn
        #endif
    }

    func pickCookbookFolder(copy: Bool = false) {
        folderPickCopies = copy
        folderPickerShown = true
    }

    /// The person picked a folder (iCloud Drive, Nextcloud, …) in the system picker.
    func folderPicked(_ url: URL) {
        _ = url.startAccessingSecurityScopedResource() // kept for the whole session
        Self.saveBookmark(for: url)
        openCookbook(url.path, copy: folderPickCopies)
    }

    private static let bookmarkKey = "cookbookBookmark"

    /// iPhone/iPad can only reach a picked folder again through a bookmark.
    private static func saveBookmark(for url: URL) {
        #if os(iOS)
        if let data = try? url.bookmarkData(options: [], includingResourceValuesForKeys: nil, relativeTo: nil) {
            UserDefaults.standard.set(data, forKey: bookmarkKey)
        }
        #endif
    }

    private static func restoreBookmarkedFolder() -> String? {
        #if os(iOS)
        guard let data = UserDefaults.standard.data(forKey: bookmarkKey) else { return nil }
        var stale = false
        guard let url = try? URL(resolvingBookmarkData: data, options: [], relativeTo: nil, bookmarkDataIsStale: &stale) else { return nil }
        _ = url.startAccessingSecurityScopedResource()
        if stale { saveBookmark(for: url) }
        return url.path
        #else
        return nil
        #endif
    }

    /// iCloud keeps files that were not opened yet in the cloud; ask the system to fetch them.
    private func downloadPendingCloudFiles() {
        for p in status.pendingPaths ?? [] {
            let placeholder = URL(fileURLWithPath: p)
            var name = placeholder.lastPathComponent
            if name.hasPrefix(".") { name.removeFirst() }
            if name.hasSuffix(".icloud") { name.removeLast(".icloud".count) }
            let real = placeholder.deletingLastPathComponent().appendingPathComponent(name)
            try? FileManager.default.startDownloadingUbiquitousItem(at: real)
        }
    }

    var iCloudSignedIn: Bool { FileManager.default.ubiquityIdentityToken != nil }

    func forgetCookbook(_ path: String) {
        status = (try? Core.decode(CoreStatus.self, ["cmd": "forget_cookbook", "dir": path])) ?? status
    }

    var cookbookName: String {
        if status.demo == true { return String(localized: "Mein Kochbuch") }
        return status.folder ?? String(localized: "Mein Kochbuch")
    }

    // MARK: recipes

    func visibleRecipes() -> [Summary] {
        var list: [Summary]
        switch filter {
        case .all: list = recipes
        case .newest: list = recipes.sorted { $0.created > $1.created }.prefix(50).map { $0 }
        case .topRated: list = recipes.filter { $0.rating >= 4 }
        case .favorites: list = recipes.filter(\.onFavorites)
        case .uncategorized: list = recipes.filter { $0.categories.isEmpty }
        case .trash: list = trash
        case .category(let c): list = recipes.filter { $0.categories.contains(c) }
        }
        if let hits = searchHits { list = list.filter { hits.contains($0.uid) } }
        switch (filter, sort) {
        case (.newest, _): break
        case (.topRated, _): list.sort { ($0.rating, $1.name) > ($1.rating, $0.name) }
        case (_, .name): list.sort { $0.name.localizedStandardCompare($1.name) == .orderedAscending }
        case (_, .created): list.sort { $0.created > $1.created }
        case (_, .rating): list.sort { $0.rating > $1.rating }
        case (_, .time): list.sort { minutes($0.totalTime) < minutes($1.totalTime) }
        }
        return list
    }

    private func minutes(_ s: String) -> Int {
        let nums = s.split(whereSeparator: { !$0.isNumber }).compactMap { Int($0) }
        if s.lowercased().contains("std"), let h = nums.first { return h * 60 + (nums.dropFirst().first ?? 0) }
        return nums.first ?? Int.max
    }

    func updateSearch() {
        let q = search.trimmingCharacters(in: .whitespaces)
        if q.isEmpty { searchHits = nil; return }
        searchHits = Set((try? Core.decode([String].self, ["cmd": "search", "query": q])) ?? [])
    }

    func summary(_ uid: String) -> Summary? { recipes.first { $0.uid == uid } ?? trash.first { $0.uid == uid } }

    func recipe(_ uid: String) -> Recipe? { try? Core.decode(Recipe.self, ["cmd": "recipe", "uid": uid]) }

    func photo(for s: Summary) -> PlatformImage? {
        guard s.hasPhoto else { return nil }
        if let img = photoCache[s.photoKey] { return img }
        guard let b64 = (try? Core.call(["cmd": "photo", "uid": s.uid])) as? String,
              let data = Data(base64Encoded: b64, options: .ignoreUnknownCharacters),
              let img = PlatformImage(data: data) else { return nil }
        photoCache[s.photoKey] = img
        return img
    }

    /// Change some fields of a recipe (rating, favourite, …) and save it.
    func update(_ uid: String, _ fields: [String: Any]) {
        var f = fields
        f["uid"] = uid
        do {
            try Core.call(["cmd": "update", "fields": f])
            reloadRecipes()
        } catch { sayText(error.localizedDescription) }
    }

    func save(_ r: Recipe) {
        guard var obj = Core.object(r) as? [String: Any] else { return }
        if r.photoData == nil { obj["photo_data"] = NSNull() }
        do {
            try Core.call(["cmd": "update", "fields": obj])
            reloadRecipes()
            say("„\(r.name)“ gespeichert")
        } catch { sayText(error.localizedDescription) }
    }

    func newRecipe() {
        var r = Recipe()
        r.created = Self.stamp()
        if case .category(let c) = filter { r.categories = [c] }
        editing = r
    }

    func edit(_ uid: String) { editing = recipe(uid) }

    func moveToTrash(_ uid: String) {
        let name = summary(uid)?.name ?? "Rezept"
        _ = try? Core.call(["cmd": "trash", "uid": uid])
        recipePath.removeAll { $0 == uid }
        settings.pinned.removeAll { $0 == uid }
        saveDoc("settings")
        reloadRecipes()
        say("„\(name)“ in den Papierkorb gelegt")
    }

    func restore(_ uid: String) {
        _ = try? Core.call(["cmd": "restore", "uid": uid])
        reloadRecipes()
        say("Wiederhergestellt")
    }

    func purge(_ uid: String?) {
        var req: [String: Any] = ["cmd": "purge"]
        if let uid { req["uid"] = uid }
        _ = try? Core.call(req)
        reloadRecipes()
    }

    func togglePin(_ uid: String) {
        if settings.pinned.contains(uid) { settings.pinned.removeAll { $0 == uid } } else { settings.pinned.append(uid) }
        saveDoc("settings")
    }

    func addCategory(_ name: String) {
        let n = name.trimmingCharacters(in: .whitespaces)
        guard !n.isEmpty, !settings.categories.contains(n) else { return }
        settings.categories.append(n)
        saveDoc("settings")
        reloadRecipes()
    }

    func open(_ uid: String) {
        section = .recipes
        if recipePath.last != uid { recipePath = [uid] }
    }

    static func stamp() -> String {
        let f = DateFormatter()
        f.dateFormat = "yyyy-MM-dd HH:mm:ss"
        return f.string(from: Date())
    }

    // MARK: import / export

    func importItems(_ urls: [URL], done: (() -> Void)? = nil) {
        guard !urls.isEmpty else { done?(); return }
        busy = String(localized: "Importiere …")
        let paths = urls.map(\.path)
        Task {
            let result = await Task.detached { () -> Result<ImportReport, Error> in
                Result { try Core.decode(ImportReport.self, ["cmd": "import", "paths": paths]) }
            }.value
            busy = nil
            done?()
            switch result {
            case .success(let r):
                reloadRecipes()
                var msg = String(localized: "\(r.added) neu, \(r.updated) aktualisiert aus \(r.files) Dateien")
                if !r.errors.isEmpty { msg += " · " + String(localized: "\(r.errors.count) Hinweise") }
                sayText(msg)
                if !r.last.isEmpty, r.added + r.updated == 1 { open(r.last) }
            case .failure(let e): sayText(e.localizedDescription)
            }
        }
    }

    func chooseImport() { importerShown = true }

    func importPicked(_ urls: [URL]) {
        // keep access while the core reads the files in the background
        let started = urls.map { $0.startAccessingSecurityScopedResource() }
        importItems(urls) {
            for (u, s) in zip(urls, started) where s { u.stopAccessingSecurityScopedResource() }
        }
    }

    func exportExt(_ format: String, count: Int) -> String {
        ((try? Core.call(["cmd": "export_ext", "format": format, "count": count])) as? String) ?? "json"
    }

    /// Save recipes as a file (`uids` empty = whole cookbook) in an open or the Paprika format.
    func export(_ uids: [String], suggested: String, format: String = "json") {
        let count = uids.isEmpty ? recipes.count : uids.count
        let ext = exportExt(format, count: count)
        let tmp = FileManager.default.temporaryDirectory.appendingPathComponent("export-\(UUID().uuidString).\(ext)")
        do {
            try Core.call(["cmd": "export", "uids": uids, "path": tmp.path, "format": format])
            let data = try Data(contentsOf: tmp)
            try? FileManager.default.removeItem(at: tmp)
            exportDocument = ExportDocument(data: data,
                                            filename: suggested.replacingOccurrences(of: "/", with: "-"),
                                            type: UTType(filenameExtension: ext) ?? .data)
        } catch { sayText(error.localizedDescription) }
    }

    func exportFinished(_ result: Result<URL, Error>) {
        switch result {
        case .success: say("Exportiert")
        case .failure(let e): if (e as NSError).code != NSUserCancelledError { sayText(e.localizedDescription) }
        }
    }

    /// A temporary file for the share sheet.
    func shareFile(_ uids: [String], name: String, format: String = "json") -> URL? {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("Rezeptbuch-Teilen/\(format)", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let safe = name.replacingOccurrences(of: "/", with: "-")
        let url = dir.appendingPathComponent("\(safe).\(exportExt(format, count: max(uids.count, 1)))")
        return (try? Core.call(["cmd": "export", "uids": uids, "path": url.path, "format": format])) != nil ? url : nil
    }

    /// Change how this cookbook stores recipes; optionally rewrite all existing ones.
    func setStorageFormat(_ id: String, convert: Bool) {
        busy = convert ? String(localized: "Wandle Rezepte um …") : nil
        Task {
            let result = await Task.detached { () -> Result<Any, Error> in
                Result { try Core.call(["cmd": "set_format", "format": id, "convert": convert]) }
            }.value
            busy = nil
            switch result {
            case .success(let v):
                let n = (v as? [String: Any])?["converted"] as? Int ?? 0
                photoCache.removeAll()
                reloadAll()
                if convert { say("\(n) Rezepte umgewandelt") } else { say("Speicherformat geändert") }
            case .failure(let e): sayText(e.localizedDescription)
            }
        }
    }

    // MARK: documents (shopping, pantry, meal plan, menus)

    func saveDoc(_ name: String) {
        let value: Any
        switch name {
        case "groceries": value = Core.object(groceries)
        case "pantry": value = Core.object(pantry)
        case "meals": value = Core.object(meals)
        case "menus": value = Core.object(menus)
        default: value = Core.object(settings)
        }
        do { try Core.call(["cmd": "doc_set", "name": name, "value": value]) } catch { sayText(error.localizedDescription) }
    }

    func addToGroceries(_ uids: [String], factor: Double = 1) {
        let list = selectedList ?? groceries.first?.id ?? ""
        let n = (try? Core.call(["cmd": "grocery_add_recipes", "list_id": list, "uids": uids, "factor": factor])) as? Int ?? 0
        reloadDocs()
        say("\(n) Zutaten auf die Einkaufsliste gesetzt")
    }

    func aisle(for name: String) -> String { ((try? Core.call(["cmd": "aisle", "name": name])) as? String) ?? "Sonstiges" }

    func timerHints(_ text: String) -> [TimerHint] { (try? Core.decode([TimerHint].self, ["cmd": "timers", "text": text])) ?? [] }

    func scaled(_ text: String, _ factor: Double) -> String {
        guard factor != 1 else { return text }
        return ((try? Core.call(["cmd": "scale_text", "text": text, "factor": factor])) as? String) ?? text
    }

    func quantity(_ line: String) -> (String, String) {
        let v = (try? Core.call(["cmd": "split_quantity", "line": line])) as? [String] ?? ["", line]
        return (v.first ?? "", v.last ?? line)
    }
}
