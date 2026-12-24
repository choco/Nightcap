import Foundation
import NightcapCore
import Testing

/// A write mark CoreBrightness keeps, `seconds` after 23:00 on 16 October.
private func mark(_ seconds: TimeInterval) -> Date {
    at("2026-10-16T23:00:00+02:00") + seconds
}

private let start = SuspendingClock().now

/// `seconds` after the tests start, on the clock the adapter passes.
private func after(_ seconds: Double) -> SuspendingClock.Instant {
    start.advanced(by: .seconds(seconds))
}

/// Whose write a status report is the first to show (ADR-0004): the schedule's switches leave no
/// new mark, and of the new marks, the one saying what Nightcap last wrote is its own.
struct NightShiftWritesTests {
    @Test func aReportWithNoNewMarkIsTheSchedules() {
        var writes = NightShiftWrites()

        #expect(writes.report(enabled: true, writtenAt: nil, now: after(0)) == .schedule)
        #expect(writes.report(enabled: false, writtenAt: mark(0), now: after(0)) == .outside)
        #expect(writes.report(enabled: false, writtenAt: mark(0), now: after(0)) == .schedule)
    }

    @Test func nightcapsWriteIsTheFirstNewMarkSayingWhatItWrote() {
        var writes = NightShiftWrites()
        _ = writes.report(enabled: true, writtenAt: nil, now: after(0))
        writes.wrote(false, now: after(0))

        // CoreBrightness can call back several times for one change, and before the write lands.
        #expect(writes.report(enabled: true, writtenAt: nil, now: after(0)) == .schedule)
        #expect(writes.report(enabled: false, writtenAt: mark(0), now: after(0)) == .nightcap)
        #expect(writes.report(enabled: false, writtenAt: mark(0), now: after(0)) == .schedule)
    }

    @Test func aNewMarkSayingOtherwiseIsAnOutsideChange() {
        var writes = NightShiftWrites()
        writes.wrote(false, now: after(0))

        #expect(writes.report(enabled: true, writtenAt: mark(0), now: after(0)) == .outside)
        #expect(writes.report(enabled: false, writtenAt: mark(1), now: after(0)) == .outside)
    }

    @Test func aWriteIsMadeOnceWhileItsOnItsWayAndNotAtAllWhereNightShiftIsAlreadySo() {
        var writes = NightShiftWrites()

        #expect(!writes.needs(true, current: true, now: after(0)))
        #expect(writes.needs(false, current: true, now: after(0)))
        writes.wrote(false, now: after(0))
        #expect(!writes.needs(false, current: true, now: after(0)))

        _ = writes.report(enabled: false, writtenAt: mark(0), now: after(0))
        #expect(writes.needs(true, current: false, now: after(0)))
    }

    @Test func aWriteNoReportShowsIsMadeAgainAfterTheInterval() {
        var writes = NightShiftWrites()
        writes.wrote(false, now: after(0))

        #expect(!writes.needs(false, current: true, now: after(4.9)))
        #expect(!writes.overdue(now: after(4.9)))
        #expect(writes.needs(false, current: true, now: after(5)))
        #expect(writes.overdue(now: after(5)))

        writes.wrote(false, now: after(5))
        #expect(!writes.needs(false, current: true, now: after(9.9)))
        #expect(writes.needs(false, current: true, now: after(10)))
    }

    @Test func aWriteWhoseMarkTheScheduleClearedIsMadeAgain() {
        var writes = NightShiftWrites()
        writes.wrote(false, now: after(0))
        #expect(writes.report(enabled: true, writtenAt: nil, now: after(1)) == .schedule)

        #expect(writes.needs(false, current: true, now: after(5)))
    }

    @Test func aWriteThatLandsLateIsStillNightcapsAndSoIsTheOneMadeAgain() {
        var writes = NightShiftWrites()
        writes.wrote(false, now: after(0))
        writes.wrote(false, now: after(5))

        #expect(writes.report(enabled: false, writtenAt: mark(6), now: after(6)) == .nightcap)
        #expect(writes.report(enabled: false, writtenAt: mark(7), now: after(7)) == .nightcap)
        #expect(!writes.overdue(now: after(20)))
        #expect(writes.report(enabled: false, writtenAt: mark(8), now: after(8)) == .outside)
    }

    @Test func aReportCanShowTwoWritesAtOnce() {
        var writes = NightShiftWrites()
        writes.wrote(false, now: after(0))
        writes.wrote(true, now: after(1))

        #expect(writes.report(enabled: true, writtenAt: mark(1), now: after(1)) == .nightcap)
        #expect(writes.report(enabled: false, writtenAt: mark(2), now: after(2)) == .outside)
    }

    @Test func anUnshownWriteIsClaimedUntilAReportShowsItOrItsTimeIsUp() {
        var writes = NightShiftWrites()
        #expect(!writes.claimed(now: after(0)))
        writes.wrote(false, now: after(0))

        #expect(writes.claimed(now: after(29)))
        #expect(!writes.claimed(now: after(30)))
        #expect(writes.report(enabled: false, writtenAt: mark(1), now: after(1)) == .nightcap)
        #expect(!writes.claimed(now: after(1)))
    }

    @Test func aWriteLongUnshownDoesNotClaimTheUsersOwnSwitch() {
        var writes = NightShiftWrites()
        writes.wrote(false, now: after(0))

        #expect(writes.report(enabled: false, writtenAt: mark(30), now: after(30)) == .outside)
    }
}
