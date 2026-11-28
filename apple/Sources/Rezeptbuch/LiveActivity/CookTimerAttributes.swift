// Shared between the app and the timer widget extension (Live Activity).
#if os(iOS) && canImport(ActivityKit)
import ActivityKit
import Foundation

struct CookTimerAttributes: ActivityAttributes {
    public struct ContentState: Codable, Hashable {
        /// When the timer rings; nil while paused or finished.
        var end: Date?
        /// Seconds left (shown while paused).
        var remaining: TimeInterval
        var finished: Bool
    }

    var timerID: String
    var label: String
    var total: TimeInterval
}
#endif
