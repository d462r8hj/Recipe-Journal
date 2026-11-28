import SwiftUI
import WebKit

@MainActor @Observable
final class WebController: NSObject, WKNavigationDelegate {
    let view: WKWebView
    var address = ""
    var loading = false
    var title = ""

    override init() {
        let config = WKWebViewConfiguration()
        view = WKWebView(frame: .zero, configuration: config)
        super.init()
        view.navigationDelegate = self
        view.allowsBackForwardNavigationGestures = true
    }

    func load(_ url: URL) {
        address = url.absoluteString
        view.load(URLRequest(url: url))
    }

    func go(_ text: String) {
        let t = text.trimmingCharacters(in: .whitespaces)
        if t.contains(".") && !t.contains(" "), let u = URL(string: t.hasPrefix("http") ? t : "https://" + t) {
            load(u)
        } else if let q = t.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed),
                  let u = URL(string: "https://duckduckgo.com/?q=\(q)") {
            load(u)
        }
    }

    nonisolated func webView(_ webView: WKWebView, didStartProvisionalNavigation navigation: WKNavigation!) {
        Task { @MainActor in self.loading = true }
    }

    nonisolated func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        Task { @MainActor in
            self.loading = false
            self.address = webView.url?.absoluteString ?? self.address
            self.title = webView.title ?? ""
        }
    }

    nonisolated func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        Task { @MainActor in self.loading = false }
    }

    /// Read schema.org recipe data (JSON-LD) from the page.
    func extractRecipes() async -> [Recipe] {
        let js = "Array.from(document.querySelectorAll('script[type=\"application/ld+json\"]')).map(s => s.textContent)"
        let scripts = (try? await view.evaluateJavaScript(js)) as? [String] ?? []
        let url = view.url?.absoluteString ?? ""
        return (try? Core.decode([Recipe].self, ["cmd": "parse_web", "scripts": scripts, "url": url])) ?? []
    }
}

#if os(macOS)
struct WebViewRepresentable: NSViewRepresentable {
    let controller: WebController
    func makeNSView(context: Context) -> WKWebView { controller.view }
    func updateNSView(_ nsView: WKWebView, context: Context) {}
}
#else
struct WebViewRepresentable: UIViewRepresentable {
    let controller: WebController
    func makeUIView(context: Context) -> WKWebView { controller.view }
    func updateUIView(_ uiView: WKWebView, context: Context) {}
}
#endif

struct BrowserBookmarksView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        List {
            Section("Lesezeichen") {
                ForEach(model.browserBookmarks, id: \.self) { b in
                    Button { if let u = URL(string: b) { model.browserURL = u } } label: {
                        Label(URL(string: b)?.host() ?? b, systemImage: "bookmark")
                    }
                    .buttonStyle(.plain)
                    .contextMenu {
                        Button("Entfernen", role: .destructive) { model.browserBookmarks.removeAll { $0 == b } }
                    }
                }
            }
            Section("So geht’s") {
                Text("Öffne eine Rezeptseite und klicke auf „Rezept übernehmen“. Name, Zutaten, Schritte, Zeiten und Foto werden übernommen, wenn die Seite Rezeptdaten enthält.")
                    .font(.caption).foregroundStyle(.secondary)
            }
        }
    }
}

struct BrowserView: View {
    @Environment(AppModel.self) private var model
    @State private var web = WebController()
    @State private var field = ""
    @State private var importing = false

    var body: some View {
        WebViewRepresentable(controller: web)
            .overlay(alignment: .bottom) {
                Button {
                    Task { await importPage() }
                } label: {
                    Label(importing ? "Lese Seite …" : "Rezept übernehmen", systemImage: "square.and.arrow.down")
                        .font(.title3)
                        .padding(.horizontal, 8)
                }
                .buttonStyle(.glassProminent)
                .controlSize(.large)
                .disabled(importing)
                .padding(.bottom, 22)
            }
            .navigationTitle(web.title.isEmpty ? "Browser" : web.title)
            .toolbar {
                ToolbarItem(placement: .navigation) {
                    HStack {
                        Button { web.view.goBack() } label: { Image(systemName: "chevron.left") }.disabled(!web.view.canGoBack)
                        Button { web.view.goForward() } label: { Image(systemName: "chevron.right") }.disabled(!web.view.canGoForward)
                    }
                }
                ToolbarItem(placement: .principal) {
                    TextField("Adresse oder Suchbegriff", text: $field)
                        .textFieldStyle(.roundedBorder)
                        .frame(minWidth: 200, idealWidth: 480)
                        #if os(iOS)
                        .keyboardType(.webSearch)
                        .textInputAutocapitalization(.never)
                        #endif
                        .onSubmit { web.go(field) }
                }
                ToolbarItem {
                    Button {
                        let a = web.address
                        if !a.isEmpty && !model.browserBookmarks.contains(a) { model.browserBookmarks.append(a) }
                    } label: { Label("Lesezeichen", systemImage: "bookmark") }
                }
            }
            .onAppear { if web.address.isEmpty { web.load(model.browserURL) } }
            .onChange(of: model.browserURL) { web.load(model.browserURL) }
            .onChange(of: web.address) { field = web.address }
    }

    private func importPage() async {
        importing = true
        defer { importing = false }
        var found = await web.extractRecipes()
        guard var r = found.first else {
            model.say("Auf dieser Seite wurden keine Rezeptdaten gefunden")
            return
        }
        if r.photoData == nil, let u = URL(string: r.imageUrl), !r.imageUrl.isEmpty,
           let (data, _) = try? await URLSession.shared.data(from: u), PlatformImage(data: data) != nil {
            r.photoData = data.base64EncodedString()
            r.photo = UUID().uuidString + ".jpg"
        }
        found[0] = r
        model.editing = r
    }
}
