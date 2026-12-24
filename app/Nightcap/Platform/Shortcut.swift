import AppKit
import Carbon.HIToolbox
import KeyboardShortcuts
import os

extension KeyboardShortcuts.Name {
    /// Nightcap's one global shortcut (ADR-0015), kept in its user defaults.
    static let nightShift = Self("nightShift", initial: .init(.n, modifiers: [.control, .option, .command]))
}

/// The shortcut tells a tap from a hold by how long the key stays down: the press starts a peek
/// at once, a quick release is a tap, which turns Night Shift on or off, and a later one ends the
/// peek (ADR-0015).
final class Shortcut {
    private let log = Logger(subsystem: Bundle.main.bundleIdentifier!, category: "shortcut")
    private let onPress: () -> Void
    private let onTap: () -> Void
    private let onRelease: () -> Void
    private var keyPress = ShortcutPress()
    private let keys = HotKeyTimes()

    /// `press` runs as the key goes down, then either `tap` or `release` as it comes up.
    init(press: @escaping () -> Void, tap: @escaping () -> Void, release: @escaping () -> Void) {
        onPress = press
        onTap = tap
        onRelease = release
        KeyboardShortcuts.onKeyDown(for: .nightShift) { [weak self] in
            guard let self else { return }
            self.press(at: keys.now)
        }
        KeyboardShortcuts.onKeyUp(for: .nightShift) { [weak self] in
            guard let self else { return }
            self.release(at: keys.now)
        }
        keys.listen()
    }

    /// The key going down, on the keyboard or on the tour's keycaps, at the event's own time.
    func press(at time: TimeInterval) {
        guard keyPress.press(at: time) else { return }
        onPress()
    }

    func release(at time: TimeInterval) {
        guard let (end, held) = keyPress.release(at: time) else { return }
        log.info(
            """
            shortcut \(end == .tap ? "tapped" : "held", privacy: .public) \
            for \(held, format: .fixed(precision: 2), privacy: .public) s
            """)
        switch end {
        case .tap: onTap()
        case .hold: onRelease()
        }
    }
}

/// When the key event being handled happened, in seconds since startup, which KeyboardShortcuts
/// doesn't pass its handlers.
private final class HotKeyTimes {
    /// The hotkey event's time, while its handlers run.
    private var hotKey: TimeInterval?

    /// A hotkey reaches KeyboardShortcuts as a Carbon event, which AppKit never makes its current
    /// one. While a menu is open it's a key event KeyboardShortcuts takes from AppKit's queue,
    /// which is then the current one. Without either's time, the one the handler runs at.
    var now: TimeInterval {
        if let hotKey { return hotKey }
        if let event = NSApp.currentEvent, event.type == .keyDown || event.type == .keyUp { return event.timestamp }
        return ProcessInfo.processInfo.systemUptime
    }

    /// Carbon calls the handler installed last first, so this comes after KeyboardShortcuts
    /// installs its own, and hands each event on to it. KeyboardShortcuts installs its own only
    /// once there's a shortcut: where the user cleared it, one recorded before Nightcap next
    /// starts goes by the time its handler runs at.
    func listen() {
        let events = [kEventHotKeyPressed, kEventHotKeyReleased].map {
            EventTypeSpec(eventClass: OSType(kEventClassKeyboard), eventKind: UInt32($0))
        }
        // Never removed, as the shortcut lasts as long as Nightcap.
        InstallEventHandler(
            GetEventDispatcherTarget(),
            { next, event, times in
                guard let event, let times else { return OSStatus(eventNotHandledErr) }
                // `GetEventTime` says when Carbon made its event, which for a main thread that was
                // stuck is once it's free again; the system's event under it keeps the key's time.
                let time = CopyEventCGEvent(event).map {
                    TimeInterval($0.takeRetainedValue().timestamp) / TimeInterval(NSEC_PER_SEC)
                }
                let address = UInt(bitPattern: times)
                let set = { (time: TimeInterval?) in
                    MainActor.assumeIsolated {
                        let times = UnsafeRawPointer(bitPattern: address)!
                        Unmanaged<HotKeyTimes>.fromOpaque(times).takeUnretainedValue().hotKey = time
                    }
                }
                set(time)
                defer { set(nil) }
                return CallNextEventHandler(next, event)
            }, events.count, events, Unmanaged.passRetained(self).toOpaque(), nil)
    }
}
