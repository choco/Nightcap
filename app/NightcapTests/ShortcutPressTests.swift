import Testing

/// A tap is let go within 0.3 seconds, by the events' own times (ADR-0015).
struct ShortcutPressTests {
    @Test func aQuickReleaseIsATapAndALaterOneAHold() {
        var press = ShortcutPress()

        _ = press.press(at: 100)
        let quick = press.release(at: 100.29)
        _ = press.press(at: 200)
        let later = press.release(at: 200.31)

        #expect(quick?.end == .tap)
        #expect(later?.end == .hold)
    }

    @Test func aPressWhileTheKeyIsDownChangesNothing() {
        var press = ShortcutPress()

        let first = press.press(at: 100)
        let second = press.press(at: 100.9)
        let release = press.release(at: 101)

        #expect(first)
        #expect(!second)
        #expect(release?.held == 1)
    }

    @Test func aReleaseWithNoPressEndsNothing() {
        var press = ShortcutPress()

        let release = press.release(at: 100)

        #expect(release == nil)
    }
}
