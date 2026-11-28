import SwiftUI
import UniformTypeIdentifiers
#if os(macOS)
import AppKit
public typealias PlatformImage = NSImage
#else
import UIKit
public typealias PlatformImage = UIImage
#endif

extension Image {
    init(platformImage: PlatformImage) {
        #if os(macOS)
        self.init(nsImage: platformImage)
        #else
        self.init(uiImage: platformImage)
        #endif
    }
}

extension PlatformImage {
    /// JPEG, longest side at most `maxSide` (like the recipe file formats expect).
    func jpegForRecipe(maxSide: CGFloat = 1400, quality: CGFloat = 0.85) -> Data? {
        var target = size
        if max(size.width, size.height) > maxSide {
            let s = maxSide / max(size.width, size.height)
            target = CGSize(width: size.width * s, height: size.height * s)
        }
        #if os(macOS)
        guard let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(target.width), pixelsHigh: Int(target.height),
                                         bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                                         colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0) else { return nil }
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
        draw(in: NSRect(origin: .zero, size: target))
        NSGraphicsContext.restoreGraphicsState()
        return rep.representation(using: .jpeg, properties: [.compressionFactor: quality])
        #else
        let format = UIGraphicsImageRendererFormat.default()
        format.scale = 1
        let img = UIGraphicsImageRenderer(size: target, format: format).image { _ in draw(in: CGRect(origin: .zero, size: target)) }
        return img.jpegData(compressionQuality: quality)
        #endif
    }

    var cgImageForVision: CGImage? {
        #if os(macOS)
        cgImage(forProposedRect: nil, context: nil, hints: nil)
        #else
        cgImage
        #endif
    }
}

enum Platform {
    static var isMac: Bool {
        #if os(macOS)
        true
        #else
        false
        #endif
    }

    /// Show the cookbook folder in Finder / the Files app.
    @MainActor static func reveal(_ path: String) {
        #if os(macOS)
        NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: path)])
        #else
        if let url = URL(string: "shareddocuments://" + (path.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? path)) {
            UIApplication.shared.open(url)
        }
        #endif
    }

    @MainActor static func timerFinishedAlert() {
        #if os(macOS)
        NSSound(named: "Glass")?.play()
        NSApp.requestUserAttention(.criticalRequest)
        #else
        UINotificationFeedbackGenerator().notificationOccurred(.success)
        #endif
    }

    /// Keep the display on while cooking.
    @MainActor static func keepScreenOn(_ on: Bool, token: inout NSObjectProtocol?) {
        #if os(macOS)
        if on, token == nil {
            token = ProcessInfo.processInfo.beginActivity(options: [.idleDisplaySleepDisabled, .userInitiated], reason: "Kochmodus")
        } else if !on, let t = token {
            ProcessInfo.processInfo.endActivity(t)
            token = nil
        }
        #else
        UIApplication.shared.isIdleTimerDisabled = on
        #endif
    }

    static var pasteboardText: String? {
        #if os(macOS)
        NSPasteboard.general.string(forType: .string)
        #else
        UIPasteboard.general.string
        #endif
    }
}

/// Bytes handed to the system "save file" dialog (fileExporter).
struct ExportDocument: FileDocument {
    static var readableContentTypes: [UTType] { [.data] }
    var data: Data
    var filename: String
    var type: UTType

    init(data: Data, filename: String, type: UTType) {
        self.data = data
        self.filename = filename
        self.type = type
    }

    init(configuration: ReadConfiguration) throws {
        data = configuration.file.regularFileContents ?? Data()
        filename = "Rezepte"
        type = .data
    }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: data)
    }
}

/// Files the importer accepts (open formats, Paprika, databases, folders).
let importTypes: [UTType] = {
    var t: [UTType] = [.folder, .json, .html, .zip, .plainText, .data]
    for ext in ["paprikarecipes", "paprikarecipe", "md", "cook", "sqlite", "db"] {
        if let u = UTType(filenameExtension: ext) { t.append(u) }
    }
    return t
}()

/// Run `body` with access to a file the system picker handed us (needed on iPhone/iPad).
func withSecurityScope<T>(_ urls: [URL], _ body: () -> T) -> T {
    let started = urls.map { $0.startAccessingSecurityScopedResource() }
    defer { for (u, s) in zip(urls, started) where s { u.stopAccessingSecurityScopedResource() } }
    return body()
}
