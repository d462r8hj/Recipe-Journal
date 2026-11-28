import AppKit
import Observation
import SwiftUI

enum AppSection: String, CaseIterable, Identifiable, Hashable {
    case recipes, browser, groceries, pantry, mealPlan, menus, share, settings
    var id: String { rawValue }
    var title: String {
        switch self {
        case .recipes: "Rezepte"
        case .browser: "Browser"
        case .groceries: "Einkaufsliste"
        case .pantry: "Vorratskammer"
        case .mealPlan: "Speiseplaner"
        case .menus: "Menüs"
        case .share: "Teilen & Import"
        case .settings: "Einstellungen"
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
        case .all: "Alle Rezepte"
        case .newest: "Neueste"
        case .topRated: "Am besten bewertet"
        case .favorites: "Favoriten"
        case .uncategorized: "Unkategorisiert"
        case .trash: "Papierkorb"
        case .category(let c): c
        }
    }
}

enum ViewMode: String, CaseIterable { case list, compact, grid }
enum SortOrder: String, CaseIterable {
    case name = "Name", created = "Hinzugefügt", rating = "Bewertung", time = "Gesamtzeit"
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
    var toast: String?
    var busy: String?
    var needsOnboarding = false
    var screenshotMode = false

    let timers = TimerStore()
    private var photoCache: [String: NSImage] = [:]
    private var pollTask: Task<Void, Never>?

    // MARK: loading

    func start(demo: Bool) {
        screenshotMode = demo
        do {
            status = try Core.decode(CoreStatus.self, ["cmd": demo ? "open_demo" : "open_saved"])
        } catch { say(error.localizedDescription) }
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
                    self.say("Änderungen aus \(self.status.service ?? "der Cloud") geladen")
                }
            }
        }
    }

    func say(_ text: String) {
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
        } catch { say(error.localizedDescription) }
    }

    func useICloud() {
        if let d = status.defaultIcloud { openCookbook(d, copy: status.demo == true ? false : status.open) }
    }

    func pickCookbookFolder(copy: Bool = false) {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.canCreateDirectories = true
        panel.prompt = "Als Kochbuch verwenden"
        panel.message = "Wähle einen Ordner – z. B. in iCloud Drive, Nextcloud, Syncthing, Dropbox, OneDrive, einem Git-Repository oder auf einem Netzlaufwerk."
        if panel.runModal() == .OK, let url = panel.url { openCookbook(url.path, copy: copy) }
    }

    func forgetCookbook(_ path: String) {
        status = (try? Core.decode(CoreStatus.self, ["cmd": "forget_cookbook", "dir": path])) ?? status
    }

    var cookbookName: String {
        if status.demo == true { return "Mein Kochbuch" }
        return status.folder ?? "Mein Kochbuch"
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

    func photo(for s: Summary) -> NSImage? {
        guard s.hasPhoto else { return nil }
        if let img = photoCache[s.photoKey] { return img }
        guard let b64 = (try? Core.call(["cmd": "photo", "uid": s.uid])) as? String,
              let data = Data(base64Encoded: b64, options: .ignoreUnknownCharacters),
              let img = NSImage(data: data) else { return nil }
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
        } catch { say(error.localizedDescription) }
    }

    func save(_ r: Recipe) {
        guard var obj = Core.object(r) as? [String: Any] else { return }
        if r.photoData == nil { obj["photo_data"] = NSNull() }
        do {
            try Core.call(["cmd": "update", "fields": obj])
            reloadRecipes()
            say("„\(r.name.isEmpty ? "Rezept" : r.name)“ gespeichert")
        } catch { say(error.localizedDescription) }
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

    func importItems(_ urls: [URL]) {
        guard !urls.isEmpty else { return }
        busy = "Importiere …"
        let paths = urls.map(\.path)
        Task {
            let result = await Task.detached { () -> Result<ImportReport, Error> in
                Result { try Core.decode(ImportReport.self, ["cmd": "import", "paths": paths]) }
            }.value
            busy = nil
            switch result {
            case .success(let r):
                reloadRecipes()
                var msg = "\(r.added) neu, \(r.updated) aktualisiert aus \(r.files) Datei\(r.files == 1 ? "" : "en")"
                if !r.errors.isEmpty { msg += " · \(r.errors.count) Hinweis\(r.errors.count == 1 ? "" : "e")" }
                say(msg)
                if !r.last.isEmpty, r.added + r.updated == 1 { open(r.last) }
            case .failure(let e): say(e.localizedDescription)
            }
        }
    }

    func chooseImport() {
        let panel = NSOpenPanel()
        panel.canChooseFiles = true
        panel.canChooseDirectories = true
        panel.allowsMultipleSelection = true
        panel.prompt = "Importieren"
        panel.message = "Dateien, ganze Ordner oder Datenbanken: schema.org-JSON, Nextcloud-Kochbuch, Markdown, Cooklang, HTML, Paprika (.paprikarecipes/.paprikarecipe), SQLite"
        if panel.runModal() == .OK { importItems(panel.urls) }
    }

    func exportExt(_ format: String, count: Int) -> String {
        ((try? Core.call(["cmd": "export_ext", "format": format, "count": count])) as? String) ?? "json"
    }

    /// Save recipes as a file (`uids` empty = whole cookbook) in an open or the Paprika format.
    func export(_ uids: [String], suggested: String, format: String = "json") {
        let count = uids.isEmpty ? recipes.count : uids.count
        let ext = exportExt(format, count: count)
        let panel = NSSavePanel()
        panel.nameFieldStringValue = suggested.replacingOccurrences(of: "/", with: "-") + "." + ext
        panel.allowedContentTypes = [.init(filenameExtension: ext) ?? .data]
        guard panel.runModal() == .OK, let url = panel.url else { return }
        do {
            let n = try Core.call(["cmd": "export", "uids": uids, "path": url.path, "format": format]) as? Int ?? 0
            say("\(n) Rezept\(n == 1 ? "" : "e") exportiert (\(exportFormats.first { $0.id == format }?.title ?? ext))")
        } catch { say(error.localizedDescription) }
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
        busy = convert ? "Wandle Rezepte um …" : nil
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
                say(convert ? "\(n) Rezept\(n == 1 ? "" : "e") umgewandelt" : "Speicherformat geändert")
            case .failure(let e): say(e.localizedDescription)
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
        do { try Core.call(["cmd": "doc_set", "name": name, "value": value]) } catch { say(error.localizedDescription) }
    }

    func addToGroceries(_ uids: [String], factor: Double = 1) {
        let list = selectedList ?? groceries.first?.id ?? ""
        let n = (try? Core.call(["cmd": "grocery_add_recipes", "list_id": list, "uids": uids, "factor": factor])) as? Int ?? 0
        reloadDocs()
        say("\(n) Zutat\(n == 1 ? "" : "en") auf die Einkaufsliste gesetzt")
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
