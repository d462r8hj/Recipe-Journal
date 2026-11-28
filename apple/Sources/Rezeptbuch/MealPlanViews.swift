import SwiftUI

func weekStart(_ offset: Int) -> Date {
    var cal = Calendar(identifier: .gregorian)
    cal.firstWeekday = 2
    let start = cal.dateInterval(of: .weekOfYear, for: Date())?.start ?? Date()
    return cal.date(byAdding: .day, value: offset * 7, to: start) ?? start
}

func weekTitle(_ offset: Int) -> String {
    switch offset {
    case -1: return String(localized: "Letzte Woche")
    case 0: return String(localized: "Diese Woche")
    case 1: return String(localized: "Nächste Woche")
    default:
        let f = DateFormatter()
        f.setLocalizedDateFormatFromTemplate("dMMM")
        return String(localized: "Woche ab \(f.string(from: weekStart(offset)))")
    }
}

struct MealWeeksView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        @Bindable var model = model
        List(selection: Binding<Int?>(get: { model.weekOffset }, set: { if let w = $0 { model.weekOffset = w } })) {
            Section("Wochen") {
                ForEach(-2...6, id: \.self) { w in
                    Label(weekTitle(w), systemImage: w == 0 ? "calendar.circle.fill" : "calendar")
                        .badge(count(w))
                        .tag(w)
                }
            }
        }
    }

    private func count(_ w: Int) -> Int {
        let days = (0..<7).map { dayString(Calendar.current.date(byAdding: .day, value: $0, to: weekStart(w))!) }
        return model.meals.filter { days.contains($0.date) }.count
    }
}

struct MealPlanView: View {
    @Environment(AppModel.self) private var model
    @State private var addingDay: String?

    var body: some View {
        let start = weekStart(model.weekOffset)
        let days = (0..<7).map { Calendar.current.date(byAdding: .day, value: $0, to: start)! }
        ScrollView {
            LazyVGrid(columns: [GridItem(.adaptive(minimum: 220), spacing: 14)], spacing: 14) {
                ForEach(days, id: \.self) { day in dayCard(day) }
            }
            .padding(18)
        }
        .navigationTitle(weekTitle(model.weekOffset))
        .toolbar {
            ToolbarItem(placement: .navigation) {
                HStack {
                    Button { model.weekOffset -= 1 } label: { Image(systemName: "chevron.left") }
                    Button("Heute") { model.weekOffset = 0 }
                    Button { model.weekOffset += 1 } label: { Image(systemName: "chevron.right") }
                }
            }
            ToolbarItem {
                Menu {
                    ForEach(model.menus) { m in
                        Button(m.name) { plan(menu: m, from: days) }
                    }
                    if model.menus.isEmpty { Text("Noch keine Menüs") }
                } label: { Label("Menü einplanen", systemImage: "menucard") }
                    .help("Ein Menü auf die Tage dieser Woche verteilen")
            }
            ToolbarItem {
                Button {
                    let set = Set(days.map(dayString))
                    let uids = model.meals.filter { set.contains($0.date) && !$0.recipeUid.isEmpty }.map(\.recipeUid)
                    model.addToGroceries(uids)
                } label: { Label("Woche zur Einkaufsliste", systemImage: "cart.badge.plus") }
                    .help("Zutaten aller Gerichte dieser Woche auf die Einkaufsliste")
            }
        }
    }

    private func dayCard(_ day: Date) -> some View {
        let key = dayString(day)
        let meals = model.meals.filter { $0.date == key }.sorted { $0.slot < $1.slot }
        let isToday = Calendar.current.isDateInToday(day)
        let f = DateFormatter()
        f.setLocalizedDateFormatFromTemplate("EEEEdMMMM")
        return VStack(alignment: .leading, spacing: 8) {
            HStack {
                Text(f.string(from: day)).font(.headline).foregroundStyle(isToday ? Color.paprika : .primary)
                Spacer()
                Button { addingDay = key } label: { Image(systemName: "plus") }
                    .buttonStyle(.glass).controlSize(.small)
                    .popover(isPresented: Binding(get: { addingDay == key }, set: { if !$0 { addingDay = nil } })) {
                        MealPicker(date: key).environment(model)
                    }
            }
            if meals.isEmpty {
                Text("Nichts geplant").font(.callout).foregroundStyle(.tertiary).padding(.vertical, 8)
            }
            ForEach(meals) { meal in
                HStack(spacing: 8) {
                    if let s = model.summary(meal.recipeUid) {
                        RecipeThumb(summary: s, corner: 6, letterSize: 13).frame(width: 34, height: 34)
                    } else {
                        Image(systemName: "fork.knife").frame(width: 34, height: 34).background(.quaternary, in: RoundedRectangle(cornerRadius: 6))
                    }
                    VStack(alignment: .leading, spacing: 0) {
                        Text(mealSlots[min(meal.slot, 3)]).font(.caption).foregroundStyle(.secondary)
                        Text(model.summary(meal.recipeUid)?.name ?? meal.name).lineLimit(2)
                    }
                    Spacer()
                }
                .contentShape(Rectangle())
                .onTapGesture { if !meal.recipeUid.isEmpty { model.open(meal.recipeUid) } }
                .contextMenu {
                    if !meal.recipeUid.isEmpty { Button("Rezept öffnen") { model.open(meal.recipeUid) } }
                    Button("Entfernen", role: .destructive) {
                        model.meals.removeAll { $0.id == meal.id }
                        model.saveDoc("meals")
                    }
                }
            }
        }
        .padding(14)
        .frame(maxWidth: .infinity, minHeight: 150, alignment: .topLeading)
        .background(.background.secondary, in: RoundedRectangle(cornerRadius: 16, style: .continuous))
        .overlay(RoundedRectangle(cornerRadius: 16, style: .continuous).stroke(isToday ? Color.paprika.opacity(0.6) : .clear, lineWidth: 1.5))
    }

    private func plan(menu: RecipeMenu, from days: [Date]) {
        for (i, uid) in menu.recipeUids.enumerated() {
            let day = days[min(i, days.count - 1)]
            model.meals.append(Meal(date: dayString(day), slot: 2, recipeUid: uid, name: model.summary(uid)?.name ?? ""))
        }
        model.saveDoc("meals")
        model.say("„\(menu.name)“ eingeplant")
    }
}

/// Pick a recipe (or free text) for one day.
struct MealPicker: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let date: String
    @State private var slot = 2
    @State private var query = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Picker("Mahlzeit", selection: $slot) {
                ForEach(mealSlots.indices, id: \.self) { Text(mealSlots[$0]).tag($0) }
            }
            .pickerStyle(.segmented)
            TextField("Rezept suchen oder eigenen Eintrag", text: $query).textFieldStyle(.roundedBorder)
            List(model.recipes.filter { query.isEmpty || $0.name.localizedCaseInsensitiveContains(query) }.sorted { $0.name < $1.name }) { s in
                Button { add(uid: s.uid, name: s.name) } label: {
                    HStack {
                        RecipeThumb(summary: s, corner: 5, letterSize: 11).frame(width: 26, height: 26)
                        Text(s.name)
                    }
                }
                .buttonStyle(.plain)
            }
            .frame(height: 240)
            if !query.isEmpty {
                Button("„\(query)“ als Eintrag hinzufügen") { add(uid: "", name: query) }.buttonStyle(.glass)
            }
        }
        .padding(14)
        .frame(width: 340)
    }

    private func add(uid: String, name: String) {
        model.meals.append(Meal(date: date, slot: slot, recipeUid: uid, name: name))
        model.saveDoc("meals")
        dismiss()
    }
}
