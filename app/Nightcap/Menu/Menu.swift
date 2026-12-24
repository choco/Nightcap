import Foundation
import NightcapCore

/// What the menu shows (ADR-0018), decided from the core's answers and worded through `Wording`:
/// the moon, the problem line, the Night Shift item, the strength and the place rows, each item
/// with the command it sends. The status item draws it, onboarding's stage copies it, and the
/// tour quotes it.
struct Menu: Equatable {
    /// The menu-bar icon.
    enum Moon: Equatable {
        case on, off
        /// An app or site keeps Night Shift off with everywhere on.
        case forcedOff
        case unavailable
    }

    /// The menu's first item, after the problem line: everywhere's switch.
    struct NightShiftItem: Equatable {
        /// Checked while Night Shift is on everywhere.
        let on: Bool
        /// What decides the screen, under the title: "Off in Figma: your config’s rule".
        let line: String?
        /// The switch; nil while Night Shift is unavailable, which disables the item.
        let command: Command?
    }

    /// The line above the Night Shift item while any problem exists. Choosing it opens Settings
    /// where the problem is, and while it shows the moon carries a dot.
    struct ProblemLine: Equatable {
        /// "2 Things Need Attention…".
        let title: String
        /// What needs it: "Accessibility and notifications".
        let subtitle: String
    }

    /// Under the Night Shift item, in order.
    enum Entry: Equatable {
        /// The strength's slider, 0 to 100. Moving it sends `previewStrength`, and letting go
        /// sends `strength`.
        case strength(UInt8)
        case row(PlaceRow)
        /// Offered when website checking is on and the front browser isn't allowed yet on
        /// macOS 27.3 and later (ADR-0012).
        case allowBrowser(AllowBrowser)
        case separator
    }

    struct AllowBrowser: Equatable {
        let bundleId: String
        let title: String
        let subtitle: String
    }

    /// A place row: a submenu that turns one place the other way, everywhere's under the Night
    /// Shift item, then the front app's and site's.
    struct PlaceRow: Equatable {
        let place: Place
        let title: String
        /// A site's domain, on a line of its own under the title, which says "This Site" so that
        /// a long domain doesn't widen the menu.
        let site: String?
        /// What the place says, or for everywhere's row the place in front that keeps its own say.
        let subtitle: String?
        let items: [Item]
    }

    enum Item: Equatable {
        case action(Action)
        case pickTime(PickTime)
        case separator
    }

    /// Choosing it sends `command`.
    struct Action: Equatable {
        let title: String
        /// A line under the title, such as when a length ends.
        var subtitle: String? = nil
        var enabled = true
        let command: Command
    }

    /// Custom…: asks for an end time in a window titled `title`, starting at `start`, and sends
    /// `set` for `place` and `state` until the time picked.
    struct PickTime: Equatable {
        /// The item's own title.
        let item: String
        let title: String
        let place: Place
        let state: OnOff
        let start: Date
    }

    let moon: Moon
    let problemLine: ProblemLine?
    let nightShift: NightShiftItem
    var entries: [Entry]
}

extension Menu {
    /// The menu for `snapshot` at `now`, in `words`, which call the front app by `appName`'s
    /// name for its bundle ID, else by the bundle ID.
    init(
        _ snapshot: Snapshot, now: Date, appName: (String) -> String?, words: Wording,
        accessibilityScope: AccessibilityScope? = nil
    ) {
        let nightShift = snapshot.nightShift()
        guard nightShift.state != .unavailable else {
            self.init(
                moon: .unavailable, problemLine: nil,
                nightShift: NightShiftItem(on: false, line: words.unavailable, command: nil), entries: [])
            return
        }
        let front = snapshot.front()
        let rows = Rows(
            nightShift: nightShift, front: front, lengths: snapshot.config().lengths, checks: snapshot.checks().checks,
            rulesCanChange: snapshot.rulesCanChange(), now: now, frontName: front.app.flatMap(appName), words: words)
        let everywhere = front.everywhere.gives
        var entries: [Entry] = []
        if let strength = nightShift.strength { entries.append(.strength(strength)) }
        if let row = rows.row(front.everywhere) { entries.append(.row(row)) }
        // The front app's row, then the front site's under it (or an offer to allow the front
        // browser on macOS 27.3+ when website checking is on and this browser isn't allowed yet).
        let inFront = front.places.reversed().compactMap(rows.row)
        let unallowedBrowser: AllowBrowser? = {
            guard snapshot.preferences().websiteChecking.state == .on,
                let scope = accessibilityScope, scope.isPerApp,
                let bundleId = front.app,
                let browser = scope.browsers.first(where: { $0.bundleId == bundleId && !$0.allowed })
            else { return nil }
            let name = appName(bundleId) ?? browser.name
            return AllowBrowser(
                bundleId: bundleId,
                title: words.allowWebsitesIn(name),
                subtitle: words.notAllowedToReadTabs(name))
        }()
        if !inFront.isEmpty || unallowedBrowser != nil { entries.append(.separator) }
        entries += inFront.map(Entry.row)
        if let unallowedBrowser { entries.append(.allowBrowser(unallowedBrowser)) }
        self.init(
            moon: Self.moon(front), problemLine: rows.problemLine(),
            nightShift: NightShiftItem(
                on: everywhere == .on, line: rows.line(), command: everywhere == .on ? .off : .on),
            entries: entries)
    }

    /// The menu-bar icon the menu for `snapshot` shows: the moon, and whether the problem line's
    /// dot is on it.
    static func icon(_ snapshot: Snapshot) -> (moon: Moon, problem: Bool) {
        guard snapshot.nightShift().state != .unavailable else { return (.unavailable, false) }
        return (moon(snapshot.front()), snapshot.checks().checks.contains { $0.state.isProblem() })
    }

    /// The moon while Night Shift is available.
    private static func moon(_ front: Front) -> Moon {
        let decision = front.decision
        let everywhere = front.everywhere.gives
        return switch decision.state ?? everywhere {
        case .off where decision.place != .everywhere && everywhere == .on: .forcedOff
        case .on: .on
        case .off: .off
        }
    }

    /// The icon this menu shows.
    var icon: (moon: Moon, problem: Bool) { (moon, problemLine != nil) }
}

/// What the rows read, and how they word it.
private struct Rows {
    let nightShift: NightShiftState
    let front: Front
    let lengths: [SignedDuration]
    let checks: [Check]
    /// Whether the core takes Always and Remove Your Rule, which are greyed while it doesn't.
    let rulesCanChange: Bool
    let now: Date
    /// The front app's name, where it has one.
    let frontName: String?
    let words: Wording

    /// A place's row (ADR-0018), which turns the place the other way from what it gives: undoing
    /// first, a reset back to what's under its rules where that goes the row's way, and removing a
    /// rule of the user's; else its lengths; then at an app or site Always, its rule. Everywhere's
    /// offers nothing the switch would do anyway, and with nothing to offer is left out; an app's
    /// or site's always offers undoing or its lengths.
    func row(_ at: PlaceInFront) -> Menu.PlaceRow? {
        let place = at.place
        let state = at.gives.other()
        let named = named(place)
        let rule = at.indefinite
        let left = at.resetTo?.says()
        let undo: String? =
            switch at.resetTo {
            case _ where left != state: nil
            case .rule: words.putTheRuleBack
            case .inherited(let inherited):
                switch inherited.from {
                case .domain(let domain): words.likeTheRest(of: .site(domain: domain))
                case .app(let browser): words.likeTheRest(of: .app(name: name(of: browser)))
                case .everywhere: words.likeEverywhereElse
                }
            // Everywhere's switch already removes a temporary rule over the schedule.
            case .schedule(_, .some) where rule?.says == state: words.backToTheSchedule
            case .schedule, .standIn, nil: nil
            }
        var undoing = undo.map { [Menu.Item.action(Menu.Action(title: $0, command: .reset(place)))] } ?? []
        // Removing a rule is the user's to do even where nothing on screen would change.
        if let rule, rule.setBy != .config, let identity = place.identity() {
            undoing.append(
                .action(
                    Menu.Action(title: words.removeYourRule, enabled: rulesCanChange, command: .removeRule(identity))))
        }
        // A new temporary rule takes the place of the one there, so over one with the row's way
        // under it, a length would come to the same as undoing, or as the switch everywhere.
        // Everywhere's schedule already turns it back where it goes the row's way.
        var lengths: [Menu.Item] = []
        if (rule?.says ?? left) != state {
            let window = named.map { words.timePickerTitle(state, at: $0) } ?? words.timePickerTitle(state)
            lengths = picks(at: place, state, window: window)
            if left != state, let until = untilTurn(at: place, state) { lengths.append(until) }
        }
        let always: Menu.Action? =
            switch (place.identity(), rule) {
            case (nil, _): nil
            case (_, let rule?) where rule.says == state: nil
            case (let identity?, let rule?) where rule.setBy == .config:
                Menu.Action(
                    title: words.always, subtitle: words.yourConfigDecides, enabled: false,
                    command: .addRule(identity: identity, says: state))
            case (let identity?, _):
                Menu.Action(
                    title: words.always, enabled: rulesCanChange, command: .addRule(identity: identity, says: state))
            }
        let groups: [[Menu.Item]] = [undoing, lengths, always.map { [.action($0)] } ?? []]
        let items = Array(groups.filter { !$0.isEmpty }.joined(separator: [.separator]))
        guard let named else {
            // The app or site in front keeps the other way, which the row can't change there.
            let keeps = front.decision.state != state ? self.named(front.decision.place) : nil
            return items.isEmpty
                ? nil
                : Menu.PlaceRow(
                    place: place, title: words.turn(state), site: nil, subtitle: keeps.map(words.everywhereBut),
                    items: items)
        }
        let site: String? = if case .domain(let domain) = place { domain } else { nil }
        return Menu.PlaceRow(
            place: place,
            title: words.turn(state, at: named),
            site: site,
            subtitle: words.placeSays(
                at.temporary.map { Wording.TemporaryRule(state: $0.says, until: $0.length.end()) },
                then: rule.map { (says: $0.says, setBy: $0.setBy) }),
            items: items)
    }

    /// The line under the Night Shift item: what decides the screen.
    func line() -> String? {
        let decision = front.decision
        guard let top = decision.reasons.first else {
            // Without the sun times, only macOS knows where the schedule stands, and applies it.
            return nightShift.schedule == .sunsetToSunrise ? words.followingTheSchedule : nil
        }
        return switch (top, named(decision.place)) {
        case (.rule(let rule), let place?) where rule.length == .indefinite:
            words.rule(rule.says, at: place, setBy: rule.setBy)
        case (.rule(let rule), let place?): words.change(rule.says, at: place, until: rule.length.end())
        case (.rule(let rule), nil): words.change(rule.says, until: rule.length.end())
        case (.standIn, _): words.onForTheTour
        case (.schedule(_, let until?), _): words.followingTheSchedule(until: until)
        case (.schedule(_, nil), _):
            nightShift.schedule == .off ? words.noSchedule : words.followingTheSchedule
        }
    }

    /// The problem line, from the checks that are problems: drift or broken.
    func problemLine() -> Menu.ProblemLine? {
        let problems = checks.filter { $0.state.isProblem() }.map(\.detail)
        guard !problems.isEmpty else { return nil }
        return Menu.ProblemLine(title: words.thingsNeedAttention(problems.count), subtitle: words.needing(problems))
    }

    /// The lengths a change can be picked for at a place, then Custom…, whose window `window`
    /// names, starting an hour from now, rounded up to the quarter hour.
    private func picks(at place: Place, _ state: OnOff, window: String) -> [Menu.Item] {
        let quarter: TimeInterval = 15 * 60
        let start = Date(
            timeIntervalSince1970: ((now.timeIntervalSince1970 + 60 * 60) / quarter).rounded(.up) * quarter)
        return lengths.map { length in
            .action(
                Menu.Action(
                    title: words.forLength(length), command: .set(place: place, state: state, length: .for(length))))
        } + [.pickTime(Menu.PickTime(item: words.custom, title: window, place: place, state: state, start: start))]
    }

    /// Until the schedule next turns Night Shift back from `state`, shown as the time with the
    /// moment under it, since the time alone could be any clock's. Nil without a schedule.
    private func untilTurn(at place: Place, _ state: OnOff) -> Menu.Item? {
        guard let schedule = nightShift.schedule, let until = state == .on ? nightShift.nextOff : nightShift.nextOn
        else { return nil }
        return .action(
            Menu.Action(
                title: words.until(until), subtitle: words.moment(of: schedule, turning: state.other()),
                command: .set(place: place, state: state, length: .untilScheduleTurns)))
    }

    /// An app or site as the words name it; everywhere's sentences are their own.
    private func named(_ place: Place) -> Wording.Place? {
        switch place {
        case .everywhere: nil
        case .app(let bundleId): .app(name: name(of: bundleId))
        case .domain(let domain): .site(domain: domain)
        }
    }

    /// An app by its name while it's in front, else by its bundle ID.
    private func name(of bundleId: String) -> String {
        (front.app == bundleId ? frontName : nil) ?? bundleId
    }
}
