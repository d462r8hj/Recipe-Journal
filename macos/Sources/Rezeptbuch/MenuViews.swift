import SwiftUI

/// Menus: named collections of recipes (e.g. "Sonntagsessen").
struct MenuListView: View {
    @Environment(AppModel.self) private var model
    @State private var naming = false
    @State private var name = ""

    var body: some View {
        @Bindable var model = model
        List(selection: $model.selectedMenu) {
            Section("Menüs") {
                ForEach(model.menus) { m in
                    Label(m.name, systemImage: "menucard").badge(m.recipeUids.count).tag(m.id)
                        .contextMenu {
                            Button("Löschen", role: .destructive) {
                                model.menus.removeAll { $0.id == m.id }
                                model.selectedMenu = model.menus.first?.id
                                model.saveDoc("menus")
                            }
                        }
                }
                if model.menus.isEmpty {
                    Text("Noch keine Menüs").font(.caption).foregroundStyle(.tertiary)
                }
            }
        }
        .toolbar {
            ToolbarItem {
                Button { name = ""; naming = true } label: { Label("Neues Menü", systemImage: "plus") }.help("Neues Menü")
            }
        }
        .alert("Neues Menü", isPresented: $naming) {
            TextField("Name", text: $name)
            Button("Anlegen") {
                let m = RecipeMenu(name: name.isEmpty ? "Menü" : name)
                model.menus.append(m)
                model.selectedMenu = m.id
                model.saveDoc("menus")
            }
            Button("Abbrechen", role: .cancel) {}
        }
    }
}

struct MenuDetailView: View {
    @Environment(AppModel.self) private var model
    @State private var picking = false

    private var index: Int? { model.menus.firstIndex { $0.id == model.selectedMenu } }

    var body: some View {
        if let i = index {
            let menu = model.menus[i]
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    TextField("Name", text: Binding(get: { model.menus[i].name }, set: { model.menus[i].name = $0; model.saveDoc("menus") }))
                        .font(.largeTitle.weight(.bold))
                        .textFieldStyle(.plain)
                    TextField("Notizen zum Menü", text: Binding(get: { model.menus[i].notes }, set: { model.menus[i].notes = $0; model.saveDoc("menus") }), axis: .vertical)
                        .textFieldStyle(.plain)
                        .foregroundStyle(.secondary)
                    if menu.recipeUids.isEmpty {
                        EmptyStateView(title: "Leeres Menü", message: "Füge Rezepte hinzu, z. B. Vorspeise, Hauptgang und Nachtisch.", systemImage: "menucard")
                    }
                    LazyVGrid(columns: [GridItem(.adaptive(minimum: 170, maximum: 240), spacing: 18)], spacing: 18) {
                        ForEach(menu.recipeUids, id: \.self) { uid in
                            if let s = model.summary(uid) {
                                RecipeCard(summary: s)
                                    .onTapGesture { model.open(uid) }
                                    .contextMenu {
                                        Button("Aus Menü entfernen") {
                                            model.menus[i].recipeUids.removeAll { $0 == uid }
                                            model.saveDoc("menus")
                                        }
                                    }
                            }
                        }
                    }
                }
                .padding(24)
            }
            .navigationTitle(menu.name)
            .toolbar {
                ToolbarItem {
                    Button { picking = true } label: { Label("Rezept hinzufügen", systemImage: "plus") }
                        .popover(isPresented: $picking) {
                            List(model.recipes.sorted { $0.name < $1.name }) { s in
                                Button {
                                    if !model.menus[i].recipeUids.contains(s.uid) { model.menus[i].recipeUids.append(s.uid) }
                                    model.saveDoc("menus")
                                } label: {
                                    HStack {
                                        RecipeThumb(summary: s, corner: 5, letterSize: 11).frame(width: 26, height: 26)
                                        Text(s.name)
                                        Spacer()
                                        if model.menus[i].recipeUids.contains(s.uid) { Image(systemName: "checkmark") }
                                    }
                                }
                                .buttonStyle(.plain)
                            }
                            .frame(width: 320, height: 360)
                        }
                }
                ToolbarItem {
                    Button { model.addToGroceries(menu.recipeUids) } label: { Label("Zur Einkaufsliste", systemImage: "cart.badge.plus") }
                        .disabled(menu.recipeUids.isEmpty)
                }
                ToolbarItem {
                    Button {
                        let today = dayString(Date())
                        for uid in menu.recipeUids {
                            model.meals.append(Meal(date: today, slot: 2, recipeUid: uid, name: model.summary(uid)?.name ?? ""))
                        }
                        model.saveDoc("meals")
                        model.say("„\(menu.name)“ für heute eingeplant")
                    } label: { Label("Heute einplanen", systemImage: "calendar.badge.plus") }
                        .disabled(menu.recipeUids.isEmpty)
                }
            }
        } else {
            EmptyStateView(title: "Kein Menü", message: "Lege links ein Menü an.", systemImage: "menucard")
        }
    }
}
