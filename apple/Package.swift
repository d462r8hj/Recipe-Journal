// swift-tools-version: 6.0
// Native macOS front end (SwiftUI, Liquid Glass). Built by app/build.rs after
// the Rust core has been compiled to target/core-ffi/release/librezeptbuch_core.a.
import PackageDescription

let coreLibDir = Context.packageDirectory + "/../target/core-ffi/release"

let package = Package(
    name: "Rezeptbuch",
    platforms: [.macOS("26.0")],
    targets: [
        .target(name: "CRezeptbuch", path: "Sources/CRezeptbuch"),
        .executableTarget(
            name: "Rezeptbuch",
            dependencies: ["CRezeptbuch"],
            path: "Sources/Rezeptbuch",
            exclude: ["Localizable.xcstrings"],  // compiled into the app bundle by build.rs
            swiftSettings: [.swiftLanguageMode(.v5)],
            linkerSettings: [
                .unsafeFlags(["-L", coreLibDir]),
                .linkedLibrary("rezeptbuch_core"),
                .linkedFramework("CoreFoundation"),
                .linkedFramework("Security"),
                .linkedFramework("WebKit"),
            ]
        ),
    ]
)
