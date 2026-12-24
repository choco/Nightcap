import Foundation
import NightcapCore

/// The line under the menu's Night Shift item: what decides the screen (ADR-0018).
extension Wording {
    /// While Night Shift is unavailable, which is all the menu says.
    var unavailable: String { text("Unavailable") }

    /// With no schedule, and nothing else deciding.
    var noSchedule: String { text("No schedule") }

    /// The schedule decides, and only macOS knows when it next turns: sunset to sunrise without
    /// the sun times.
    var followingTheSchedule: String { text("Following the schedule") }

    /// The schedule decides until it next turns, at `turn`: "Following the schedule until 07:00".
    func followingTheSchedule(until turn: Date) -> String {
        text("Following the schedule until \(time(turn))")
    }

    /// A trial stands in for the schedule with Night Shift on: only the tour begins one
    /// (ADR-0016).
    var onForTheTour: String { text("On for the tour") }

    /// A change everywhere decides: "Off until 23:30", "Off until the schedule turns it on" while
    /// its turn isn't known, or with no end "Off until you turn it on".
    func change(_ state: OnOff, until end: RuleEnd) -> String {
        switch (state, end) {
        case (.on, .at(let end)): text("On until \(time(end))")
        case (.off, .at(let end)): text("Off until \(time(end))")
        case (.on, .nextTurn): text("On until the schedule turns it off")
        case (.off, .nextTurn): text("Off until the schedule turns it on")
        case (.on, .never): text("On until you turn it off")
        case (.off, .never): text("Off until you turn it on")
        }
    }

    /// A change at an app or site decides: "On in Figma until 07:00".
    func change(_ state: OnOff, at place: Place, until end: RuleEnd) -> String {
        switch (state, place, end) {
        case (.on, .app(let name), .at(let end)): text("On in \(name) until \(time(end))")
        case (.off, .app(let name), .at(let end)): text("Off in \(name) until \(time(end))")
        case (.on, .site(let domain), .at(let end)): text("On at \(domain) until \(time(end))")
        case (.off, .site(let domain), .at(let end)): text("Off at \(domain) until \(time(end))")
        case (.on, .app(let name), .nextTurn): text("On in \(name) until the schedule turns it off")
        case (.off, .app(let name), .nextTurn): text("Off in \(name) until the schedule turns it on")
        case (.on, .site(let domain), .nextTurn): text("On at \(domain) until the schedule turns it off")
        case (.off, .site(let domain), .nextTurn): text("Off at \(domain) until the schedule turns it on")
        case (.on, .app(let name), .never): text("On in \(name) until you turn it off")
        case (.off, .app(let name), .never): text("Off in \(name) until you turn it on")
        case (.on, .site(let domain), .never): text("On at \(domain) until you turn it off")
        case (.off, .site(let domain), .never): text("Off at \(domain) until you turn it on")
        }
    }

    /// An app's or site's rule decides: "Off in Figma: your config’s rule".
    func rule(_ says: OnOff, at place: Place, setBy: SetBy) -> String {
        let rule = whose(setBy)
        return switch (says, place) {
        case (.on, .app(let name)): text("On in \(name): \(rule)")
        case (.off, .app(let name)): text("Off in \(name): \(rule)")
        case (.on, .site(let domain)): text("On at \(domain): \(rule)")
        case (.off, .site(let domain)): text("Off at \(domain): \(rule)")
        }
    }
}
