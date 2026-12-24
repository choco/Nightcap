import Foundation
import NightcapCore

/// Whose write each Night Shift status report is the first to show (ADR-0004). CoreBrightness
/// marks every write, Nightcap's and Control Center's alike, and none of the schedule's
/// switches; only the adapter knows which writes it made. Its mark can come after `setEnabled:`
/// returns, so the write is told by the report that first shows it. A report can also never show
/// one: CoreBrightness can lose it, and the schedule can clear its mark before it's read.
///
/// Times are on a clock that stops while the Mac sleeps, as CoreBrightness does.
struct NightShiftWrites {
    /// How long a write keeps the same one from being made again. It limits how often a write that
    /// goes unshown is made: a report shows one within some 20 ms, and by then macOS's two-second
    /// fade is over, which another write would start again.
    static let retryInterval: Duration = .seconds(5)
    /// How long a write no report shows still counts as Nightcap's. One can land after it was made
    /// again, but past this a new mark is likelier the user's own switch.
    static let claim: Duration = .seconds(30)

    /// The write mark the last report showed.
    private var lastMark: Date?
    /// The writes no report shows yet, in the order they were made and land.
    private var unshown: [(enabled: Bool, at: SuspendingClock.Instant)] = []

    /// Whether writing `enabled` at `now` would add anything to Night Shift as it is, `current`:
    /// not while it's already so, which a write would leave unreported, nor while the same write
    /// is on its way, for up to `retryInterval`.
    func needs(_ enabled: Bool, current: Bool?, now: SuspendingClock.Instant) -> Bool {
        guard current != enabled else { return false }
        guard let last = unshown.last, last.enabled == enabled else { return true }
        return last.at.duration(to: now) >= Self.retryInterval
    }

    /// Nightcap wrote `enabled` at `now`.
    mutating func wrote(_ enabled: Bool, now: SuspendingClock.Instant) {
        unshown.append((enabled, now))
    }

    /// Whether the last write is one no report has shown for `retryInterval`, so the status is due
    /// another read.
    func overdue(now: SuspendingClock.Instant) -> Bool {
        unshown.last.map { $0.at.duration(to: now) >= Self.retryInterval } ?? false
    }

    /// Whether the last write is one no report has shown that would still count as Nightcap's.
    func claimed(now: SuspendingClock.Instant) -> Bool {
        unshown.last.map { $0.at.duration(to: now) < Self.claim } ?? false
    }

    /// Whose write a report of Night Shift `enabled`, marked as written at `writtenAt` and read at
    /// `now`, is the first to show.
    mutating func report(enabled: Bool, writtenAt: Date?, now: SuspendingClock.Instant) -> SwitchedBy {
        defer { lastMark = writtenAt }
        unshown.removeAll { $0.at.duration(to: now) >= Self.claim }
        guard let writtenAt, writtenAt != lastMark else { return .schedule }
        // One report can show several writes, as the last to land, so those before it landed too.
        guard let landed = unshown.firstIndex(where: { $0.enabled == enabled }) else {
            unshown = []
            return .outside
        }
        unshown.removeSubrange(...landed)
        return .nightcap
    }
}
