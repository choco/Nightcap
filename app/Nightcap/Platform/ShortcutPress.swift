import Foundation

/// Tells a tap of the shortcut from a hold by how long the key stays down (ADR-0015). The times
/// are the events' own, in seconds since startup, so a main thread that's slow to hear of the
/// press or the release turns neither into the other.
struct ShortcutPress {
    enum End: Equatable {
        case tap
        case hold
    }

    private static let tap: TimeInterval = 0.3
    private var pressedAt: TimeInterval?

    /// False while the key is down already.
    mutating func press(at time: TimeInterval) -> Bool {
        guard pressedAt == nil else { return false }
        pressedAt = time
        return true
    }

    /// What the release at `time` ends, and for how long the key was down, or nil when no press
    /// came before it.
    mutating func release(at time: TimeInterval) -> (end: End, held: TimeInterval)? {
        guard let pressedAt else { return nil }
        self.pressedAt = nil
        let held = time - pressedAt
        return (held < Self.tap ? .tap : .hold, held)
    }
}
