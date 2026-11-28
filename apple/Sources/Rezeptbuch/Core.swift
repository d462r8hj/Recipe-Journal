import CRezeptbuch
import Foundation

/// Bridge to the Rust core: one JSON request in, one JSON answer out.
enum Core {
    struct Failure: LocalizedError {
        let message: String
        var errorDescription: String? { message }
    }

    static let decoder: JSONDecoder = {
        let d = JSONDecoder()
        d.keyDecodingStrategy = .convertFromSnakeCase
        return d
    }()

    static let encoder: JSONEncoder = {
        let e = JSONEncoder()
        e.keyEncodingStrategy = .convertToSnakeCase
        return e
    }()

    @discardableResult
    static func call(_ request: [String: Any]) throws -> Any {
        let data = try JSONSerialization.data(withJSONObject: request)
        let text = String(decoding: data, as: UTF8.self)
        guard let raw = text.withCString({ rb_call($0) }) else { throw Failure(message: "Keine Antwort vom Kern") }
        defer { rb_free(raw) }
        let answer = String(cString: raw)
        guard let obj = try JSONSerialization.jsonObject(with: Data(answer.utf8), options: [.fragmentsAllowed]) as? [String: Any] else {
            throw Failure(message: "Ungültige Antwort vom Kern")
        }
        if obj["ok"] as? Bool == true { return obj["data"] ?? NSNull() }
        throw Failure(message: obj["error"] as? String ?? "Unbekannter Fehler")
    }

    static func decode<T: Decodable>(_ type: T.Type, _ request: [String: Any]) throws -> T {
        let any = try call(request)
        let data = try JSONSerialization.data(withJSONObject: any, options: [.fragmentsAllowed])
        return try decoder.decode(T.self, from: data)
    }

    /// Encode a Codable value as a JSON object for a request.
    static func object<T: Encodable>(_ value: T) -> Any {
        guard let data = try? encoder.encode(value),
              let obj = try? JSONSerialization.jsonObject(with: data, options: [.fragmentsAllowed]) else { return NSNull() }
        return obj
    }
}

// MARK: - Models (mirror the core's JSON)

struct CookbookRef: Codable, Hashable, Identifiable {
    var path: String
    var name: String
    var service: String
    var id: String { path }
}

struct CoreStatus: Codable {
    var open: Bool = false
    var icloudAvailable: Bool = false
    var defaultIcloud: String?
    var cookbooks: [CookbookRef] = []
    var savedDir: String?
    var dir: String?
    var demo: Bool?
    var service: String?
    var folder: String?
    var count: Int?
    var pendingCloud: Int?
    var errors: [String]?
    var lastSync: String?
    var format: String?
    var foreignCount: Int?
    var pendingPaths: [String]?
}

struct Summary: Codable, Hashable, Identifiable {
    var uid: String
    var name: String
    var categories: [String]
    var rating: Int
    var onFavorites: Bool
    var created: String
    var hasPhoto: Bool
    var photoKey: String
    var servings: String
    var prepTime: String
    var cookTime: String
    var totalTime: String
    var difficulty: String
    var source: String
    var hash: String
    var id: String { uid }
}

struct Recipe: Codable, Hashable, Identifiable {
    var uid: String = UUID().uuidString
    var name: String = ""
    var ingredients: String = ""
    var directions: String = ""
    var notes: String = ""
    var servings: String = ""
    var prepTime: String = ""
    var cookTime: String = ""
    var totalTime: String = ""
    var difficulty: String = ""
    var rating: Int = 0
    var source: String = ""
    var sourceUrl: String = ""
    var nutritionalInfo: String = ""
    var categories: [String] = []
    var photo: String = ""
    var photoHash: String = ""
    var imageUrl: String = ""
    var created: String = ""
    var onFavorites: Bool = false
    var photoData: String?
    var id: String { uid }
}

struct CategoryCount: Codable, Hashable, Identifiable {
    var name: String
    var count: Int
    var id: String { name }
}

struct TimerHint: Codable, Hashable {
    var label: String
    var seconds: Int
}

struct ImportReport: Codable {
    var added: Int
    var updated: Int
    var files: Int
    var errors: [String]
    var last: String
}

struct GroceryItem: Codable, Hashable, Identifiable {
    var id: String = UUID().uuidString
    var name: String
    var quantity: String = ""
    var aisle: String = ""
    var checked: Bool = false
    var recipe: String = ""
}

struct GroceryList: Codable, Hashable, Identifiable {
    var id: String = UUID().uuidString
    var name: String
    var items: [GroceryItem] = []
}

struct PantryItem: Codable, Hashable, Identifiable {
    var id: String = UUID().uuidString
    var name: String
    var quantity: String = ""
    var aisle: String = ""
    var expires: String = ""
    var inStock: Bool = true
}

struct Meal: Codable, Hashable, Identifiable {
    var id: String = UUID().uuidString
    var date: String
    var slot: Int = 2
    var recipeUid: String = ""
    var name: String = ""
}

struct RecipeMenu: Codable, Hashable, Identifiable {
    var id: String = UUID().uuidString
    var name: String
    var notes: String = ""
    var recipeUids: [String] = []
}

struct CookbookSettings: Codable, Hashable {
    var pinned: [String] = []
    var categories: [String] = []
    var storageFormat: String = "schema"
}

/// Formats for sharing / exporting (open ones first).
struct FormatOption: Identifiable, Hashable {
    let id: String
    let title: String
    let detail: String
}

let exportFormats: [FormatOption] = [
    FormatOption(id: "json", title: String(localized: "schema.org JSON"), detail: String(localized: "Offener Web-Standard – lesen Nextcloud Kochbuch, Mealie, Tandoor, KitchenOwl u. v. m.")),
    FormatOption(id: "nextcloud", title: String(localized: "Nextcloud Kochbuch (ZIP)"), detail: String(localized: "Ordner je Rezept mit recipe.json und Foto")),
    FormatOption(id: "markdown", title: String(localized: "Markdown"), detail: String(localized: "Lesbar in jedem Editor, Obsidian oder Git")),
    FormatOption(id: "cooklang", title: String(localized: "Cooklang"), detail: String(localized: "Offene Rezept-Auszeichnungssprache (.cook)")),
    FormatOption(id: "paprika", title: String(localized: "Paprika (.paprikarecipes)"), detail: String(localized: "App-spezifisch, für Paprika-kompatible Apps")),
]

let storageFormats: [FormatOption] = [
    FormatOption(id: "schema", title: String(localized: "schema.org JSON (empfohlen)"), detail: String(localized: "Ein Ordner je Rezept mit recipe.json und full.jpg – dasselbe Format wie Nextcloud Kochbuch; Mealie, Tandoor und viele andere lesen es.")),
    FormatOption(id: "markdown", title: String(localized: "Markdown"), detail: String(localized: "Eine .md-Datei je Rezept plus Foto – ideal für Obsidian, Git oder jeden Texteditor.")),
    FormatOption(id: "paprika", title: String(localized: "Paprika (.paprikarecipe)"), detail: String(localized: "App-spezifisches, nicht offen dokumentiertes Format – nur für Kompatibilität.")),
]

let mealSlots = [String(localized: "Frühstück"), String(localized: "Mittagessen"), String(localized: "Abendessen"), String(localized: "Snack")]
