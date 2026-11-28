import CryptoKit
import PhotosUI
import SwiftUI

struct RecipeEditor: View {
    @Environment(AppModel.self) private var model
    @Environment(\.horizontalSizeClass) private var sizeClass
    @State var draft: Recipe
    @State private var newCategory = ""
    @State private var photoItem: PhotosPickerItem?
    @State private var cameraShown = false
    @State private var fileImporterShown = false

    private var isNew: Bool { model.summary(draft.uid) == nil }
    private var compact: Bool { sizeClass == .compact }

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    TextField("Name des Rezepts", text: $draft.name)
                        .font(.title2)
                        .textFieldStyle(.plain)
                        .padding(10)
                        .background(.quaternary.opacity(0.5), in: RoundedRectangle(cornerRadius: 10))
                    if compact {
                        photoBox.frame(maxWidth: .infinity)
                        details
                    } else {
                        HStack(alignment: .top, spacing: 20) {
                            photoBox
                            details
                        }
                    }
                    categories
                    if compact {
                        editorBox("Zutaten", text: $draft.ingredients, hint: "Eine Zutat pro Zeile · Überschriften mit Doppelpunkt, z. B. „Teig:“").frame(minHeight: 220)
                        editorBox("Zubereitung", text: $draft.directions, hint: "Ein Schritt pro Zeile · Zeiten wie „20 Min.“ werden zu Timern").frame(minHeight: 260)
                    } else {
                        HStack(alignment: .top, spacing: 16) {
                            editorBox("Zutaten", text: $draft.ingredients, hint: "Eine Zutat pro Zeile · Überschriften mit Doppelpunkt, z. B. „Teig:“")
                            editorBox("Zubereitung", text: $draft.directions, hint: "Ein Schritt pro Zeile · Zeiten wie „20 Min.“ werden zu Timern")
                        }
                        .frame(minHeight: 260)
                    }
                    editorBox("Notizen", text: $draft.notes, hint: nil).frame(height: 90)
                    editorBox("Nährwerte", text: $draft.nutritionalInfo, hint: nil).frame(height: 70)
                }
                .padding(20)
            }
            .navigationTitle(isNew ? "Neues Rezept" : "Rezept bearbeiten")
            #if os(iOS)
            .navigationBarTitleDisplayMode(.inline)
            #endif
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Abbrechen") { model.editing = nil }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Sichern") {
                        model.save(draft)
                        model.editing = nil
                        if isNew { model.open(draft.uid) }
                    }
                    .buttonStyle(.glassProminent)
                    .keyboardShortcut("s")
                    .disabled(draft.name.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            }
        }
        #if os(macOS)
        .frame(minWidth: 820, idealWidth: 900, minHeight: 640, idealHeight: 760)
        #endif
        .onChange(of: photoItem) {
            guard let item = photoItem else { return }
            Task {
                if let data = try? await item.loadTransferable(type: Data.self), let img = PlatformImage(data: data) { setPhoto(img) }
                photoItem = nil
            }
        }
        .fileImporter(isPresented: $fileImporterShown, allowedContentTypes: [.image]) { result in
            if case .success(let url) = result {
                withSecurityScope([url]) { if let img = PlatformImage(contentsOfFile: url.path) { setPhoto(img) } }
            }
        }
        #if os(iOS)
        .fullScreenCover(isPresented: $cameraShown) {
            CameraPicker { img in
                cameraShown = false
                if let img { setPhoto(img) }
            }
            .ignoresSafeArea()
        }
        #endif
    }

    private var details: some View {
        Form {
            LabeledContent("Bewertung") {
                StarRating(rating: draft.rating, size: 16) { draft.rating = $0 }
            }
            Toggle("Favorit", isOn: $draft.onFavorites)
            TextField("Portionen", text: $draft.servings, prompt: Text("z. B. 4"))
            TextField("Vorbereitung", text: $draft.prepTime, prompt: Text("z. B. 15 Min."))
            TextField("Kochzeit", text: $draft.cookTime, prompt: Text("z. B. 30 Min."))
            TextField("Gesamtzeit", text: $draft.totalTime, prompt: Text("z. B. 45 Min."))
            TextField("Schwierigkeit", text: $draft.difficulty, prompt: Text("z. B. Einfach"))
            TextField("Quelle", text: $draft.source, prompt: Text("Buch, Website …"))
            TextField("Link", text: $draft.sourceUrl, prompt: Text("https://…"))
                #if os(iOS)
                .keyboardType(.URL)
                .textInputAutocapitalization(.never)
                #endif
        }
        #if os(macOS)
        .formStyle(.columns)
        #else
        .formStyle(.grouped)
        .scrollDisabled(true)
        .frame(minHeight: 470)
        #endif
    }

    private var photoBox: some View {
        VStack(spacing: 8) {
            Group {
                if let b64 = draft.photoData, let data = Data(base64Encoded: b64, options: .ignoreUnknownCharacters),
                   let img = PlatformImage(data: data) {
                    Image(platformImage: img).resizable().scaledToFill()
                } else {
                    let (a, b) = tileColors(draft.name.isEmpty ? "?" : draft.name)
                    ZStack {
                        LinearGradient(colors: [a, b], startPoint: .topLeading, endPoint: .bottomTrailing)
                        Image(systemName: "photo.badge.plus").font(.system(size: 30)).foregroundStyle(.white.opacity(0.9))
                    }
                }
            }
            .frame(width: 200, height: 150)
            .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
            .dropDestination(for: Data.self) { items, _ in
                if let d = items.first, let img = PlatformImage(data: d) { setPhoto(img) }
                return true
            }
            HStack {
                Menu {
                    PhotosPicker(selection: $photoItem, matching: .images) { Label("Aus Fotos", systemImage: "photo.on.rectangle") }
                    #if os(iOS)
                    if UIImagePickerController.isSourceTypeAvailable(.camera) {
                        Button { cameraShown = true } label: { Label("Foto aufnehmen", systemImage: "camera") }
                    }
                    #endif
                    Button { fileImporterShown = true } label: { Label("Aus Dateien …", systemImage: "folder") }
                } label: {
                    Label("Foto", systemImage: "photo")
                }
                .buttonStyle(.glass).controlSize(.small)
                if draft.photoData != nil {
                    Button("Entfernen") { draft.photoData = nil; draft.photo = ""; draft.photoHash = "" }
                        .buttonStyle(.glass).controlSize(.small)
                }
            }
        }
    }

    private var categories: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text("Kategorien").font(.headline)
            let all = Array(Set(model.categories.map(\.name) + draft.categories)).sorted()
            FlowLayout(spacing: 6) {
                ForEach(all, id: \.self) { c in
                    let on = draft.categories.contains(c)
                    Button {
                        if on { draft.categories.removeAll { $0 == c } } else { draft.categories.append(c) }
                    } label: {
                        Label(c, systemImage: on ? "checkmark" : "plus").font(.callout)
                    }
                    .buttonStyle(.glass)
                    .tint(on ? .paprika : nil)
                    .controlSize(.small)
                }
                TextField("Neue Kategorie", text: $newCategory)
                    .textFieldStyle(.roundedBorder)
                    .frame(width: 150)
                    .onSubmit {
                        let c = newCategory.trimmingCharacters(in: .whitespaces)
                        if !c.isEmpty && !draft.categories.contains(c) { draft.categories.append(c) }
                        newCategory = ""
                    }
            }
        }
    }

    private func editorBox(_ title: LocalizedStringKey, text: Binding<String>, hint: LocalizedStringKey?) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title).font(.headline)
            TextEditor(text: text)
                .font(.body)
                .scrollContentBackground(.hidden)
                .padding(6)
                .frame(minHeight: 60)
                .background(.quaternary.opacity(0.5), in: RoundedRectangle(cornerRadius: 10))
            if let hint { Text(hint).font(.caption).foregroundStyle(.secondary) }
        }
    }

    /// Shrink to max 1400 px and store as JPEG (like the recipe file formats expect).
    private func setPhoto(_ img: PlatformImage) {
        guard let jpeg = img.jpegForRecipe() else { return }
        draft.photoData = jpeg.base64EncodedString()
        draft.photo = UUID().uuidString + ".jpg"
        draft.photoHash = SHA256.hash(data: jpeg).map { String(format: "%02x", $0) }.joined()
    }
}

#if os(iOS)
/// System camera for a recipe photo.
struct CameraPicker: UIViewControllerRepresentable {
    let onFinish: (UIImage?) -> Void

    func makeUIViewController(context: Context) -> UIImagePickerController {
        let vc = UIImagePickerController()
        vc.sourceType = .camera
        vc.delegate = context.coordinator
        return vc
    }

    func updateUIViewController(_ vc: UIImagePickerController, context: Context) {}
    func makeCoordinator() -> Coordinator { Coordinator(onFinish: onFinish) }

    final class Coordinator: NSObject, UIImagePickerControllerDelegate, UINavigationControllerDelegate {
        let onFinish: (UIImage?) -> Void
        init(onFinish: @escaping (UIImage?) -> Void) { self.onFinish = onFinish }
        func imagePickerController(_ picker: UIImagePickerController, didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]) {
            onFinish(info[.originalImage] as? UIImage)
        }
        func imagePickerControllerDidCancel(_ picker: UIImagePickerController) { onFinish(nil) }
    }
}
#endif

/// Wraps its children onto new lines when they don't fit.
struct FlowLayout: Layout {
    var spacing: CGFloat = 6

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.width ?? 600
        var x: CGFloat = 0, y: CGFloat = 0, rowH: CGFloat = 0
        for s in subviews {
            let sz = s.sizeThatFits(.unspecified)
            if x + sz.width > width && x > 0 { x = 0; y += rowH + spacing; rowH = 0 }
            x += sz.width + spacing
            rowH = max(rowH, sz.height)
        }
        return CGSize(width: width, height: y + rowH)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var x = bounds.minX, y = bounds.minY, rowH: CGFloat = 0
        for s in subviews {
            let sz = s.sizeThatFits(.unspecified)
            if x + sz.width > bounds.maxX && x > bounds.minX { x = bounds.minX; y += rowH + spacing; rowH = 0 }
            s.place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(sz))
            x += sz.width + spacing
            rowH = max(rowH, sz.height)
        }
    }
}
