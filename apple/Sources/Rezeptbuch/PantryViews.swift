import SwiftUI

struct PantryFiltersView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        @Bindable var model = model
        let aisles = Array(Set(model.pantry.map { $0.aisle.isEmpty ? "Sonstiges" : $0.aisle })).sorted()
        List(selection: Binding<String?>(get: { model.pantryFilter }, set: { if let f = $0 { model.pantryFilter = f } })) {
            Section {
                Label("Alle Vorräte", systemImage: "cabinet").badge(model.pantry.count).tag("Alle")
                Label("Läuft bald ab", systemImage: "exclamationmark.triangle").badge(soon.count).tag("Bald")
                Label("Aufgebraucht", systemImage: "circle.dashed").badge(model.pantry.filter { !$0.inStock }.count).tag("Leer")
            }
            Section("Gänge") {
                ForEach(aisles, id: \.self) { a in
                    Label(localizedAisle(a), systemImage: "square.stack").badge(model.pantry.filter { ($0.aisle.isEmpty ? "Sonstiges" : $0.aisle) == a }.count).tag(a)
                }
            }
        }
    }

    private var soon: [PantryItem] {
        let limit = Calendar.current.date(byAdding: .day, value: 7, to: Date())!
        return model.pantry.filter { item in
            guard let d = parseDay(item.expires) else { return false }
            return d <= limit
        }
    }
}

func parseDay(_ s: String) -> Date? {
    let f = DateFormatter()
    f.dateFormat = "yyyy-MM-dd"
    return f.date(from: s)
}

func dayString(_ d: Date) -> String {
    let f = DateFormatter()
    f.dateFormat = "yyyy-MM-dd"
    return f.string(from: d)
}

struct PantryItemsView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.horizontalSizeClass) private var sizeClass
    @State private var newItem = ""

    private var items: [PantryItem] {
        let all = model.pantry.sorted { $0.name.localizedStandardCompare($1.name) == .orderedAscending }
        switch model.pantryFilter {
        case "Alle": return all
        case "Bald":
            let limit = Calendar.current.date(byAdding: .day, value: 7, to: Date())!
            return all.filter { parseDay($0.expires).map { $0 <= limit } ?? false }
        case "Leer": return all.filter { !$0.inStock }
        default: return all.filter { ($0.aisle.isEmpty ? "Sonstiges" : $0.aisle) == model.pantryFilter }
        }
    }

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                TextField("Vorrat hinzufügen, z. B. „1 kg Mehl“", text: $newItem)
                    .textFieldStyle(.plain)
                    .onSubmit(add)
                Button("Hinzufügen", action: add).buttonStyle(.glass).disabled(newItem.isEmpty)
            }
            .padding(12)
            .glassEffect(.regular, in: .rect(cornerRadius: 14))
            .padding(16)
            if items.isEmpty {
                EmptyStateView(title: "Keine Vorräte",
                               message: "Trage ein, was du zu Hause hast. Beim Übernehmen von Rezepten auf die Einkaufsliste wird Vorhandenes automatisch abgehakt.",
                               systemImage: "cabinet")
            } else if sizeClass == .compact {
                // iPhone: one row per item, swipe for actions
                List {
                    ForEach(items) { item in
                        HStack(spacing: 12) {
                            Button { set(item.id, \.inStock, !item.inStock) } label: {
                                Image(systemName: item.inStock ? "checkmark.circle.fill" : "circle")
                                    .font(.title3).foregroundStyle(item.inStock ? Color.paprika : .secondary)
                            }
                            .buttonStyle(.plain)
                            VStack(alignment: .leading, spacing: 2) {
                                Text("\(item.quantity.isEmpty ? "" : item.quantity + " ")\(item.name)")
                                    .foregroundStyle(item.inStock ? .primary : .secondary)
                                Text(localizedAisle(item.aisle)).font(.caption).foregroundStyle(.secondary)
                            }
                            Spacer()
                            if let d = parseDay(item.expires) {
                                Text(d, format: .dateTime.day().month(.abbreviated)).font(.caption)
                                    .foregroundStyle(d < Date().addingTimeInterval(3 * 86400) ? Color.paprika : .secondary)
                            }
                        }
                        .swipeActions {
                            Button("Löschen", role: .destructive) {
                                model.pantry.removeAll { $0.id == item.id }
                                model.saveDoc("pantry")
                            }
                            Button("Einkaufen") {
                                if let li = model.groceries.firstIndex(where: { $0.id == model.selectedList }) ?? model.groceries.indices.first {
                                    model.groceries[li].items.append(GroceryItem(name: item.name, quantity: "", aisle: item.aisle))
                                    model.saveDoc("groceries")
                                }
                            }
                            .tint(.orange)
                        }
                    }
                }
                .listStyle(.plain)
            } else {
                Table(items) {
                    TableColumn("Vorrätig") { item in
                        Toggle("", isOn: binding(item.id, \.inStock)).labelsHidden()
                    }
                    .width(60)
                    TableColumn("Artikel") { item in TextField("", text: binding(item.id, \.name)) }
                    TableColumn("Menge") { item in TextField("", text: binding(item.id, \.quantity)) }.width(110)
                    TableColumn("Gang") { item in Text(localizedAisle(item.aisle)).foregroundStyle(.secondary) }.width(150)
                    TableColumn("Haltbar bis") { item in
                        HStack {
                            if let d = parseDay(item.expires) {
                                DatePicker("", selection: Binding(get: { d }, set: { set(item.id, \.expires, dayString($0)) }), displayedComponents: .date)
                                    .labelsHidden()
                                Button { set(item.id, \.expires, "") } label: { Image(systemName: "xmark.circle.fill") }.buttonStyle(.plain).foregroundStyle(.tertiary)
                            } else {
                                Button("Datum") { set(item.id, \.expires, dayString(Date().addingTimeInterval(7 * 86400))) }.buttonStyle(.borderless)
                            }
                        }
                    }
                    .width(170)
                }
                .contextMenu(forSelectionType: PantryItem.ID.self) { ids in
                    Button("Löschen", role: .destructive) {
                        model.pantry.removeAll { ids.contains($0.id) }
                        model.saveDoc("pantry")
                    }
                    Button("Auf die Einkaufsliste") {
                        let picked = model.pantry.filter { ids.contains($0.id) }
                        if let li = model.groceries.firstIndex(where: { $0.id == model.selectedList }) ?? model.groceries.indices.first {
                            model.groceries[li].items += picked.map { GroceryItem(name: $0.name, quantity: "", aisle: $0.aisle) }
                            model.saveDoc("groceries")
                            model.say("\(picked.count) Artikel auf die Einkaufsliste gesetzt")
                        }
                    }
                }
            }
        }
        .navigationTitle("Vorratskammer")
    }

    private func binding<T>(_ id: String, _ key: WritableKeyPath<PantryItem, T>) -> Binding<T> {
        Binding(get: { model.pantry.first { $0.id == id }![keyPath: key] }, set: { set(id, key, $0) })
    }

    private func set<T>(_ id: String, _ key: WritableKeyPath<PantryItem, T>, _ v: T) {
        guard let i = model.pantry.firstIndex(where: { $0.id == id }) else { return }
        model.pantry[i][keyPath: key] = v
        if key == \PantryItem.name { model.pantry[i].aisle = model.aisle(for: model.pantry[i].name) }
        model.saveDoc("pantry")
    }

    private func add() {
        let text = newItem.trimmingCharacters(in: .whitespaces)
        guard !text.isEmpty else { return }
        let (q, rest) = model.quantity(text)
        let name = rest.isEmpty ? text : rest
        model.pantry.append(PantryItem(name: name, quantity: q, aisle: model.aisle(for: name)))
        model.saveDoc("pantry")
        newItem = ""
    }
}
