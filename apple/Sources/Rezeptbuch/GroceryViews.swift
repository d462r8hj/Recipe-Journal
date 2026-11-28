import SwiftUI

struct GroceryListsView: View {
    @Environment(AppModel.self) private var model
    @State private var naming = false
    @State private var name = ""

    var body: some View {
        @Bindable var model = model
        List(selection: $model.selectedList) {
            Section("Einkaufslisten") {
                ForEach(model.groceries) { l in
                    Label(l.name, systemImage: "basket")
                        .badge(l.items.filter { !$0.checked }.count)
                        .tag(l.id)
                        .contextMenu {
                            Button("Löschen", role: .destructive) {
                                model.groceries.removeAll { $0.id == l.id }
                                if model.groceries.isEmpty { model.groceries = [GroceryList(name: "Einkaufsliste")] }
                                model.selectedList = model.groceries.first?.id
                                model.saveDoc("groceries")
                            }
                            .disabled(model.groceries.count < 2)
                        }
                }
            }
        }
        .toolbar {
            ToolbarItem {
                Button { name = ""; naming = true } label: { Label("Neue Liste", systemImage: "plus") }.help("Neue Einkaufsliste")
            }
        }
        .alert("Neue Einkaufsliste", isPresented: $naming) {
            TextField("Name", text: $name)
            Button("Anlegen") {
                let l = GroceryList(name: name.isEmpty ? "Einkaufsliste" : name)
                model.groceries.append(l)
                model.selectedList = l.id
                model.saveDoc("groceries")
            }
            Button("Abbrechen", role: .cancel) {}
        }
    }
}

struct GroceryItemsView: View {
    @Environment(AppModel.self) private var model
    @State private var newItem = ""
    @State private var byRecipe = false

    private var listIndex: Int? { model.groceries.firstIndex { $0.id == model.selectedList } }

    var body: some View {
        Group {
            if let li = listIndex {
                let list = model.groceries[li]
                VStack(spacing: 0) {
                    HStack {
                        TextField("Artikel hinzufügen, z. B. „2 Zitronen“", text: $newItem)
                            .textFieldStyle(.plain)
                            .onSubmit { add(to: li) }
                        Button("Hinzufügen") { add(to: li) }.buttonStyle(.glass).disabled(newItem.isEmpty)
                    }
                    .padding(12)
                    .glassEffect(.regular, in: .rect(cornerRadius: 14))
                    .padding(16)
                    if list.items.isEmpty {
                        EmptyStateView(title: "Liste ist leer",
                                       message: "Füge Artikel hinzu oder setze in einem Rezept „Zur Einkaufsliste“. Zutaten aus der Vorratskammer werden automatisch abgehakt.",
                                       systemImage: "basket")
                    } else {
                        List {
                            ForEach(groups(list), id: \.0) { title, items in
                                Section(title) {
                                    ForEach(items) { item in row(item, li) }
                                }
                            }
                        }
                        .listStyle(.inset)
                    }
                }
                .navigationTitle(list.name)
                .toolbar {
                    ToolbarItem(placement: .navigation) {
                        Picker("Gruppieren", selection: $byRecipe) {
                            Text("Gang").tag(false)
                            Text("Rezept").tag(true)
                        }
                        .pickerStyle(.segmented)
                    }
                    ToolbarItem(placement: .principal) {
                        Text("\(list.items.filter { !$0.checked }.count) offen").foregroundStyle(.secondary)
                    }
                    ToolbarItem {
                        Button {
                            model.groceries[li].items.removeAll(where: \.checked)
                            model.saveDoc("groceries")
                        } label: { Label("Erledigte entfernen", systemImage: "checkmark.circle.badge.xmark") }
                        .disabled(!list.items.contains(where: \.checked))
                    }
                    ToolbarItem {
                        Button {
                            for i in model.groceries[li].items.indices where model.groceries[li].items[i].checked {
                                let it = model.groceries[li].items[i]
                                if !model.pantry.contains(where: { $0.name.caseInsensitiveCompare(it.name) == .orderedSame }) {
                                    model.pantry.append(PantryItem(name: it.name, quantity: it.quantity, aisle: it.aisle))
                                }
                            }
                            model.saveDoc("pantry")
                            model.say("Erledigte Artikel in die Vorratskammer übernommen")
                        } label: { Label("In Vorratskammer", systemImage: "cabinet") }
                            .help("Gekaufte Artikel in die Vorratskammer übernehmen")
                    }
                    ToolbarItem {
                        Button { model.startScan(.groceries) } label: { Label("Liste scannen", systemImage: "doc.viewfinder") }
                            .help("Handgeschriebene oder gedruckte Liste scannen")
                    }
                    ToolbarItem {
                        ShareLink(item: plainText(list)) { Label("Teilen", systemImage: "square.and.arrow.up") }
                    }
                }
            } else {
                EmptyStateView(title: "Keine Liste", message: "Lege links eine Einkaufsliste an.", systemImage: "basket")
            }
        }
    }

    private func groups(_ list: GroceryList) -> [(String, [GroceryItem])] {
        let open = list.items.filter { !$0.checked }
        let done = list.items.filter(\.checked)
        let other = String(localized: "Sonstiges")
        let key: (GroceryItem) -> String = byRecipe ? { $0.recipe.isEmpty ? other : $0.recipe } : { $0.aisle.isEmpty ? other : localizedAisle($0.aisle) }
        var out = Dictionary(grouping: open, by: key).map { ($0.key, $0.value) }.sorted { $0.0 < $1.0 }
        if !done.isEmpty { out.append((String(localized: "Erledigt"), done)) }
        return out
    }

    private func row(_ item: GroceryItem, _ li: Int) -> some View {
        HStack(spacing: 10) {
            Button {
                if let i = model.groceries[li].items.firstIndex(where: { $0.id == item.id }) {
                    model.groceries[li].items[i].checked.toggle()
                    model.saveDoc("groceries")
                }
            } label: {
                Image(systemName: item.checked ? "checkmark.circle.fill" : "circle")
                    .font(.title3)
                    .foregroundStyle(item.checked ? Color.paprika : .secondary)
            }
            .buttonStyle(.plain)
            VStack(alignment: .leading, spacing: 1) {
                Text("\(Text(item.quantity.isEmpty ? "" : item.quantity + " ").fontWeight(.semibold))\(item.name)")
                    .strikethrough(item.checked)
                    .foregroundStyle(item.checked ? .secondary : .primary)
                if !item.recipe.isEmpty && !byRecipe {
                    Text(item.recipe).font(.caption).foregroundStyle(.tertiary)
                }
            }
            Spacer()
        }
        .contextMenu {
            Button("Löschen", role: .destructive) {
                model.groceries[li].items.removeAll { $0.id == item.id }
                model.saveDoc("groceries")
            }
        }
    }

    private func add(to li: Int) {
        let text = newItem.trimmingCharacters(in: .whitespaces)
        guard !text.isEmpty else { return }
        let (q, rest) = model.quantity(text)
        let name = rest.isEmpty ? text : rest
        model.groceries[li].items.append(GroceryItem(name: name, quantity: q, aisle: model.aisle(for: name)))
        model.saveDoc("groceries")
        newItem = ""
    }

    private func plainText(_ list: GroceryList) -> String {
        "\(list.name)\n" + list.items.filter { !$0.checked }.map { "• \($0.quantity.isEmpty ? "" : $0.quantity + " ")\($0.name)" }.joined(separator: "\n")
    }
}
