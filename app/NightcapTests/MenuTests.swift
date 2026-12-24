import Foundation
import NightcapCore
import Testing

/// At 23:00 with Night Shift on by the custom hours, website checking on and a config rule for
/// figma.com, then Safari in front on www.figma.com, with Night Shift forced off.
private func onFigma(_ steps: Step...) throws -> Core {
    try Core.staged(
        scenario: Scenario(
            now: at("2026-10-16T23:00:00+02:00"), config: "websites = true\n[rules.off]\ndomain = [\"figma.com\"]\n",
            steps: [
                accessibilityGranted, reported(true), front("com.apple.Safari", browser: true), host("www.figma.com"),
                reported(false),
            ] + steps))
}

private func action(_ title: String, _ command: Command) -> Menu.Item {
    .action(Menu.Action(title: title, command: command))
}

/// A site row's title, and the site it names under it.
private func siteTitle(_ row: Menu.PlaceRow?) -> (String?, String?) {
    (row?.title, row?.site)
}

/// What the menu shows, in its words, and the commands its items send (ADR-0018): the moon, the
/// Night Shift item, the problem line, the strength and the place rows.
struct MenuTests {
    @Test func theMenuSaysWhatNightShiftIsDoingAndWhy() throws {
        let core = try forced()
        let item = { (on: Bool, line: String, command: Command) in
            Menu.NightShiftItem(on: on, line: line, command: command)
        }

        #expect(core.menu().moon == .forcedOff)
        #expect(core.menu().nightShift == item(true, "Off in Figma: your config’s rule", .off))
        core.send(command: .set(place: .everywhere, state: .off, length: minutes(30)))
        #expect(core.menu().nightShift == item(false, "Off in Figma: your config’s rule", .on))
        core.bringToFront("com.apple.Terminal")
        #expect(core.menu().moon == .off)
        #expect(core.menu().nightShift == item(false, "Off until 23:30", .on))
        core.send(command: .on)
        #expect(core.menu().nightShift == item(true, "Following the schedule until 07:00", .off))
        core.send(command: .off)
        #expect(core.menu().nightShift == item(false, "Off until you turn it on", .on))
    }

    @Test func whileNightShiftIsUnavailableTheMenuOnlySaysSo() throws {
        let menu = try staged("2026-10-16T12:00:00+02:00").menu()

        #expect(menu.moon == .unavailable)
        #expect(menu.nightShift == Menu.NightShiftItem(on: false, line: "Unavailable", command: nil))
        #expect(menu.entries.isEmpty)
    }

    @Test func theMenuHasEverywheresRowThenTheAppsAndTheSites() throws {
        let core = try onFigma(.fact(.strengthChanged(value: 60)))

        let kinds = core.menu().entries.map { entry in
            switch entry {
            case .strength: "strength"
            case .allowBrowser: "allowBrowser"
            case .separator: "—"
            case .row(let row):
                switch row.place {
                case .everywhere: "everywhere"
                case .app: "app"
                case .domain: "site"
                }
            }
        }

        #expect(kinds == ["strength", "everywhere", "—", "app", "site"])
        // A site's row is drawn under its browser's.
        #expect(core.siteRow?.place == .domain("figma.com"))
    }

    @Test func everywheresRowHasEveryLengthButTheSwitchs() throws {
        let core = try onByTheSchedule()
        let off = { (length: Lasting) in Command.set(place: .everywhere, state: .off, length: length) }

        let menu = core.menu(at: at("2026-10-16T23:00:00+02:00"))

        #expect(menu.moon == .on)
        #expect(menu.nightShift.command == .off)
        #expect(
            menu.rows.first
                == Menu.PlaceRow(
                    place: .everywhere, title: "Turn Off", site: nil, subtitle: nil,
                    items: [
                        action("For 30 Minutes", off(minutes(30))),
                        action("For 1 Hour", off(minutes(60))),
                        action("For 2 Hours", off(minutes(120))),
                        .pickTime(
                            Menu.PickTime(
                                item: "Custom…", title: "Turn Off Everywhere", place: .everywhere, state: .off,
                                start: at("2026-10-17T00:00:00+02:00"))),
                        .action(
                            Menu.Action(
                                title: "Until 22:00", subtitle: "When the schedule starts",
                                command: off(.untilScheduleTurns))),
                    ]))
    }

    @Test func theMenusLengthsComeFromTheConfigWordedWithTheirPlurals() throws {
        let preset: [(text: String, seconds: Int64, title: String)] = [
            ("1m", 60, "For 1 Minute"), ("15m", 900, "For 15 Minutes"), ("1h", 3600, "For 1 Hour"),
            ("1h1m", 3660, "For 1 Hour 1 Minute"), ("1h30m", 5400, "For 1 Hour 30 Minutes"),
            ("2h", 7200, "For 2 Hours"), ("2h1m", 7260, "For 2 Hours 1 Minute"), ("24h", 86400, "For 24 Hours"),
        ]
        let core = try onByTheSchedule(config: lengths(preset.map(\.text)))

        let row = try #require(core.everywhereRow)

        #expect(row.titles == preset.map(\.title) + ["Custom…", "Until 22:00"])
        for (_, seconds, title) in preset {
            let item = row.action(sending: .set(place: .everywhere, state: .off, length: .for(seconds)))
            #expect(item?.title == title)
        }
    }

    @Test func untilTheScheduleTurnsNamesSunriseOrSunsetOrTheCustomHoursEnd() throws {
        let cases: [(now: String, enabled: Bool, schedule: Schedule, state: OnOff, title: String, moment: String)] = [
            ("2026-10-16T01:40:00+02:00", true, .sunsetToSunrise, .off, "Until 18:31", "At sunset"),
            ("2026-10-16T12:00:00+02:00", false, .sunsetToSunrise, .on, "Until 07:52", "At sunrise"),
            ("2026-10-16T12:00:00+02:00", false, customHours, .on, "Until 07:00", "When the schedule ends"),
        ]
        for (now, enabled, schedule, state, title, moment) in cases {
            let core = try staged(now, zurichSun, reported(enabled, schedule))

            let row = try #require(core.everywhereRow)

            let until = try #require(
                row.action(sending: .set(place: .everywhere, state: state, length: .untilScheduleTurns)))
            #expect(until.title == title)
            #expect(until.subtitle == moment)
        }
    }

    @Test func everywheresRowNamesThePlaceThatKeepsTheOtherWay() throws {
        let config = "[rules.off]\napp = [\"com.figma.Desktop\"]\n[rules.on]\napp = [\"com.apple.iBooksX\"]\n"
        let day = try staged("2026-10-16T12:00:00+02:00", config: config, reported(false))
        let night = try staged("2026-10-16T23:00:00+02:00", config: config, reported(true))
        let site = try staged(
            "2026-10-16T12:00:00+02:00", config: "websites = true\n[rules.off]\ndomain = [\"figma.com\"]\n",
            accessibilityGranted, reported(false), front("com.apple.Safari", browser: true), host("www.figma.com"))
        let row = { (core: Core, bundleId: String) in
            core.bringToFront(bundleId)
            let row = core.everywhereRow
            return [row?.title, row?.subtitle]
        }

        // By day, turning Night Shift on everywhere leaves Figma off, and Books on as it is.
        #expect(row(day, "com.figma.Desktop") == ["Turn On", "Everywhere but in Figma"])
        #expect(row(day, "com.apple.iBooksX") == ["Turn On", nil])
        // At night, turning it off everywhere leaves Books on, and Figma off as it is.
        #expect(row(night, "com.apple.iBooksX") == ["Turn Off", "Everywhere but in Books"])
        #expect(row(night, "com.figma.Desktop") == ["Turn Off", nil])
        #expect(site.everywhereRow?.subtitle == "Everywhere but at figma.com")
    }

    @Test func byDayTheRowsTurnOnAndByNightOff() throws {
        let day = try staged("2026-10-16T12:00:00+02:00", reported(false), front("com.apple.mail"))
        let night = try staged("2026-10-16T23:00:00+02:00", reported(true), front("com.apple.mail"))

        #expect(day.rows.map(\.title) == ["Turn On", "Turn On in Mail"])
        #expect(day.everywhereRow?.timePickerTitle == "Turn On Everywhere")
        #expect(night.rows.map(\.title) == ["Turn Off", "Turn Off in Mail"])
    }

    @Test func anAppWhoseNameIsntKnownGoesByItsBundleId() throws {
        let core = try onByTheSchedule(front("com.figma.Desktop"))

        #expect(core.menu(names: [:]).rows.last?.title == "Turn Off in com.figma.Desktop")
    }

    /// The line under an app's or site's row: its temporary rule, then its rule.
    @Test func anAppsOrSitesRowSaysItsTemporaryRuleThenItsRule() throws {
        let lines: [(row: Menu.PlaceRow?, line: String?)] = try [
            (onByTheSchedule(front("com.figma.Desktop")).appRow, nil),
            (
                onByTheSchedule(
                    front("com.figma.Desktop"), .command(.addRule(identity: .app("com.figma.Desktop"), says: .off))
                ).appRow, "Always off: your rule"
            ),
            (forced().appRow, "Always off: your config’s rule"),
            (
                onByTheSchedule(
                    front("com.apple.mail"), .command(.set(place: mailApp, state: .off, length: minutes(30)))
                ).appRow, "Off until 23:30"
            ),
            (
                forced(.command(.set(place: figmaApp, state: .on, length: .untilScheduleTurns))).appRow,
                "On until 07:00, then your config’s rule"
            ),
            // Without the sun times, an outside change holds the site in front with no end.
            (
                staged(
                    "2026-10-16T12:00:00+02:00", config: "websites = true\n[rules.on]\ndomain = [\"figma.com\"]\n",
                    accessibilityGranted, reported(false, .sunsetToSunrise), front("com.apple.Safari", browser: true),
                    host("figma.com"), written(true, .sunsetToSunrise, at: "2026-10-16T12:00:00+02:00"),
                    written(false, .sunsetToSunrise, at: "2026-10-16T12:00:30+02:00")
                ).siteRow, "Off until you turn it on, then your config’s rule"
            ),
        ]
        for (row, line) in lines {
            #expect(try #require(row).subtitle == line)
        }
    }

    @Test func aConfigRulesAlwaysIsGreyedBecauseTheConfigDecides() throws {
        let always = try #require(
            try forced().appRow?.action(sending: .addRule(identity: .app("com.figma.Desktop"), says: .on)))

        #expect(always.title == "Always")
        #expect(always.subtitle == "Your config decides")
        #expect(!always.enabled)
    }

    /// The problem line already says that something needs attention.
    @Test func alwaysIsGreyedWhileAdHocRulesAreOff() throws {
        let core = try atNoon(rules: "version = 99\n", reported(false), front("com.apple.mail"))

        let always = try #require(core.appRow).action(titled: "Always")

        #expect(always.subtitle == nil)
        #expect(!always.enabled)
        #expect(core.menu().problemLine != nil)
        core.send(command: always.command)
        #expect(core.snapshot().rules().rules.isEmpty)
    }

    /// A trial's rules never reach `rules.toml` (ADR-0016), so the tour's rule is made and
    /// removed whatever the file holds.
    @Test func duringATrialAlwaysAndRemoveYourRuleStayOnWhileAdHocRulesAreOff() throws {
        let core = try atNoon(rules: "version = 99\n", reported(false), tourBegun, front(tourSample))

        let always = try #require(core.appRow).action(titled: "Always")
        #expect(always.enabled)
        core.send(command: always.command)
        #expect(core.snapshot().rules().rules.map(\.rule.setBy) == [.trial])
        let remove = try #require(core.appRow).action(titled: "Remove Your Rule")
        #expect(remove.enabled)
        core.send(command: remove.command)
        #expect(core.snapshot().rules().rules.isEmpty)
    }

    @Test func withoutTheSunTimesAnAppsRowTurnsNightShiftTheOtherWayFromHowItIs() throws {
        let core = try staged("2026-10-16T23:00:00+02:00", front("com.googlecode.iterm2"))

        core.report(
            fact: .statusChanged(
                enabled: true, schedule: .sunsetToSunrise, sunScheduleSetAside: false, writtenAt: nil,
                switchedBy: .schedule))
        #expect(core.appRow?.title == "Turn Off in iTerm2")
        core.report(
            fact: .statusChanged(
                enabled: false, schedule: .sunsetToSunrise, sunScheduleSetAside: false, writtenAt: nil,
                switchedBy: .schedule)
        )
        #expect(core.appRow?.title == "Turn On in iTerm2")
    }

    @Test func withoutTheSunTimesTheMenuFollowsTheScheduleAsMacOSAppliesIt() throws {
        let core = try staged("2026-10-16T23:00:00+02:00", reported(true, .sunsetToSunrise))

        let menu = core.menu()

        #expect(menu.nightShift.on)
        #expect(menu.nightShift.line == "Following the schedule")
        let row = try #require(core.everywhereRow)
        #expect(row.title == "Turn Off")
        #expect(row.titles == ["For 30 Minutes", "For 1 Hour", "For 2 Hours", "Custom…"])
        core.send(command: try row.action(titled: "For 30 Minutes").command)
        #expect(core.snapshot().front().decision.state == .off)
    }

    @Test func undoingIsOfferedWhereItGoesTheRightWayAndARuleOfYoursCanAlwaysGo() throws {
        let core = try forced()
        core.send(command: .set(place: figmaApp, state: .on, length: .untilScheduleTurns))
        #expect(core.appRow?.items.first == action("Put the Rule Back", .reset(figmaApp)))

        core.bringToFront("com.apple.mail")
        core.send(command: .set(place: mailApp, state: .off, length: minutes(30)))
        #expect(core.appRow?.items.first == action("Like Everywhere Else", .reset(mailApp)))

        core.send(command: .reset(mailApp))
        core.send(command: .addRule(identity: .app("com.apple.mail"), says: .off))
        #expect(
            try #require(core.appRow).action(titled: "Remove Your Rule").command == .removeRule(.app("com.apple.mail")))
        // By day removing it changes nothing on screen, but the rule is still the user's to remove.
        let day = try staged(
            "2026-10-17T12:00:00+02:00", config: "[rules.off]\napp = [\"com.figma.Desktop\"]\n", reported(false),
            front("com.apple.mail"), .command(.addRule(identity: .app("com.apple.mail"), says: .off)))
        #expect(
            try #require(day.appRow).action(titled: "Remove Your Rule").command == .removeRule(.app("com.apple.mail")))
    }

    @Test func lengthsThatComeToTheSameAsUndoingAreLeftOut() throws {
        let core = try forced(.command(.set(place: figmaApp, state: .on, length: .untilScheduleTurns)))

        #expect(core.appRow?.titles == ["Put the Rule Back"])
        core.bringToFront("com.apple.mail")
        core.send(command: .set(place: mailApp, state: .off, length: minutes(30)))
        #expect(core.appRow?.titles == ["Like Everywhere Else", "—", "Always"])
    }

    @Test func aTemporaryRuleOverWhatSaysTheSameKeepsTheLengths() throws {
        let core = try onByTheSchedule(
            front("com.apple.mail"), .command(.set(place: mailApp, state: .off, length: minutes(120))), .command(.off))

        #expect(
            core.appRow?.titles
                == ["For 30 Minutes", "For 1 Hour", "For 2 Hours", "Custom…", "Until 07:00", "—", "Always"])
    }

    /// `nightcap off`, then `nightcap off --for 1h`, at 23:00 over the schedule's on: a length
    /// sits over everywhere's indefinite off, where the switch would take both off.
    @Test func overEverywheresIndefiniteRuleItsRowKeepsTheLengths() throws {
        let core = try onByTheSchedule(
            .command(.off), .command(.set(place: .everywhere, state: .off, length: minutes(60))))

        #expect(core.everywhereRow?.titles == ["For 30 Minutes", "For 1 Hour", "For 2 Hours", "Custom…"])
    }

    @Test func backToTheScheduleIsOfferedOnlyWhereTheSwitchWouldKeepARuleOfEverywheres() throws {
        // The switch takes the hour off, as Back to the Schedule would.
        let offForAnHour = try onByTheSchedule(.command(.set(place: .everywhere, state: .off, length: minutes(60))))
        #expect(offForAnHour.everywhereRow == nil)

        let core = try onByTheSchedule(
            .command(.set(place: .everywhere, state: .on, length: .indefinite)),
            .command(.set(place: .everywhere, state: .off, length: minutes(60))))
        let row = try #require(core.everywhereRow)
        #expect(row.titles == ["Back to the Schedule"])
        core.send(command: try row.action(titled: "Back to the Schedule").command)
        let everywhere = core.snapshot().front().everywhere
        #expect(everywhere.temporary == nil && everywhere.indefinite == nil)
    }

    /// Each item that resets a place, in the situations the menu's tests stage, does what its
    /// title says: Put the Rule Back leaves the place giving its rule's say, Like Everywhere Else,
    /// Like the Rest of Safari or Like the Rest of figma.com what it inherits, and Back to the
    /// Schedule the schedule deciding everywhere, each the way its row turns the place.
    @Test func theItemsThatUndoDoWhatTheirTitlesSay() throws {
        let safariOff = "websites = true\n[rules.off]\napp = [\"com.apple.Safari\"]\n"
        let situations: [() throws -> Core] = [
            { try forced() },
            { try forced(.command(.set(place: figmaApp, state: .on, length: .untilScheduleTurns))) },
            { try forced(.command(.set(place: figmaApp, state: .on, length: minutes(30)))) },
            { try forced(.command(.set(place: .everywhere, state: .off, length: minutes(30)))) },
            { try forced(front("com.apple.mail"), .command(.set(place: mailApp, state: .off, length: minutes(30)))) },
            { try onFigma() },
            { try onFigma(.command(.set(place: .domain("figma.com"), state: .on, length: .untilScheduleTurns))) },
            {
                try onFigma(
                    host("docs.figma.com"),
                    .command(.set(place: .domain("docs.figma.com"), state: .on, length: minutes(30))))
            },
            {
                try onByTheSchedule(
                    config: safariOff, front("com.apple.Safari", browser: true), host("example.com"),
                    .command(.set(place: .domain("example.com"), state: .on, length: minutes(30))))
            },
            {
                try onByTheSchedule(
                    .command(.set(place: .everywhere, state: .on, length: .indefinite)),
                    .command(.set(place: .everywhere, state: .off, length: minutes(60))))
            },
            {
                try onByTheSchedule(
                    front("com.apple.mail"), .command(.set(place: mailApp, state: .off, length: minutes(120))),
                    .command(.off))
            },
            {
                try offByTheSchedule(
                    tourBegunStandingIn, reported(true),
                    .command(.set(place: .everywhere, state: .on, length: .untilScheduleTurns)),
                    .command(.set(place: .everywhere, state: .off, length: minutes(30))))
            },
            // An outside change snoozes Figma's rule by day, and sets everywhere's on beside it.
            {
                try staged(
                    "2026-10-16T12:00:00+02:00", config: "[rules.off]\napp = [\"com.figma.Desktop\"]\n",
                    reported(false), front("com.figma.Desktop"), written(true, at: "2026-10-16T12:00:00+02:00"))
            },
        ]
        var offered: Set<String> = []

        for situation in situations {
            for row in try situation().rows {
                for case .action(let action) in row.items {
                    guard case .reset(let place) = action.command else { continue }
                    let core = try situation()
                    let standing = { (place: Place) -> PlaceInFront? in
                        let front = core.snapshot().front()
                        return (front.places + [front.everywhere]).first { $0.place == place }
                    }
                    let before = try #require(standing(place))
                    let state = before.gives.other()
                    core.send(command: action.command)
                    // A site left with no rules of its own gives way to the domain that covers it.
                    let after = try #require(standing(place) ?? before.inherits.flatMap { standing($0.from) })
                    #expect(after.gives == state, "\(action.title) at \(place)")
                    #expect(after.temporary == nil, "\(action.title) at \(place)")
                    switch action.title {
                    case "Put the Rule Back":
                        #expect(before.indefinite?.says == state)
                    case "Like Everywhere Else", "Like the Rest of Safari", "Like the Rest of figma.com":
                        #expect(before.inherits?.says == state)
                    case "Back to the Schedule":
                        guard case .schedule(let scheduled, _) = after.base else {
                            Issue.record("no schedule under everywhere")
                            continue
                        }
                        #expect(scheduled == state)
                        #expect(after.indefinite == nil)
                    default:
                        Issue.record("\(action.title) resets \(place)")
                    }
                    offered.insert(action.title)
                }
            }
        }
        #expect(
            offered == [
                "Put the Rule Back", "Like Everywhere Else", "Like the Rest of Safari", "Like the Rest of figma.com",
                "Back to the Schedule",
            ])
    }

    @Test func customIsOfferedBesideTheLengthsWithItsPlaceAndWay() throws {
        let row = try #require(try forced().menu(at: at("2026-10-16T23:10:00+02:00")).rows.last)

        #expect(
            row.items.contains(
                .pickTime(
                    Menu.PickTime(
                        item: "Custom…", title: "Turn On in Figma", place: figmaApp, state: .on,
                        start: at("2026-10-17T00:15:00+02:00")))))
    }

    @Test func theSiteRowIsTheTabDomainOrTheMostSpecificCoveringRules() throws {
        let core = try onByTheSchedule(config: "websites = true\n", front("com.apple.Safari", browser: true))
        core.reportHost("docs.figma.com")
        #expect(siteTitle(core.siteRow) == ("Turn Off at This Site", "docs.figma.com"))
        #expect(core.siteRow?.timePickerTitle == "Turn Off at docs.figma.com")
        #expect(
            try #require(core.siteRow).action(titled: "Always").command
                == .addRule(identity: .domain("docs.figma.com"), says: .off))
        core.reportHost("www.figma.com")
        #expect(siteTitle(core.siteRow) == ("Turn Off at This Site", "figma.com"))

        core.reportHost("docs.figma.com")
        core.send(command: .addRule(identity: .domain("figma.com"), says: .off))
        #expect(siteTitle(core.siteRow) == ("Turn On at This Site", "figma.com"))
        core.send(command: .addRule(identity: .domain("docs.figma.com"), says: .off))
        #expect(siteTitle(core.siteRow) == ("Turn On at This Site", "docs.figma.com"))
    }

    @Test func aSiteGoesBackToTheSayOfADomainThatCoversItByThatDomain() throws {
        let docs = Place.domain("docs.figma.com")
        let core = try onFigma(host("docs.figma.com"), .command(.set(place: docs, state: .on, length: minutes(30))))

        let row = try #require(core.siteRow)

        #expect(siteTitle(row) == ("Turn Off at This Site", "docs.figma.com"))
        let undo = try row.action(titled: "Like the Rest of figma.com").command
        #expect(undo == .reset(docs))
        core.send(command: undo)
        #expect(siteTitle(core.siteRow) == ("Turn On at This Site", "figma.com"))
    }

    /// A site that says on decides over its browser's rule, so a browser its own rule keeps off
    /// is watched, and its site's row turns Night Shift on there (ADR-0012).
    @Test func aSiteInABrowserKeptOffTurnsNightShiftOnThere() throws {
        let core = try onByTheSchedule(
            config: "websites = true\n[rules.off]\napp = [\"com.apple.Safari\"]\n",
            front("com.apple.Safari", browser: true),
            host("example.com"))
        #expect(core.snapshot().front().decision.state == .off)

        let row = try #require(core.siteRow)

        #expect(siteTitle(row) == ("Turn On at This Site", "example.com"))
        #expect(try row.action(titled: "Always").command == .addRule(identity: .domain("example.com"), says: .on))
        core.send(command: try row.action(titled: "For 30 Minutes").command)
        #expect(core.snapshot().front().decision.state == .on)
    }

    @Test func theMenuOpensWithAStrengthSliderOnceTheStrengthIsKnown() throws {
        let core = try staged("2026-10-16T12:00:00+02:00", reported(false, .off))
        #expect(!core.menu().entries.contains { if case .strength = $0 { true } else { false } })

        core.report(fact: .strengthChanged(value: 60))

        #expect(core.menu().entries.first == .strength(60))
    }

    @Test func theMenuShowsAProblemLineWhileAnyProblemExists() throws {
        let core = try staged("2026-10-16T12:00:00+02:00", config: "websites = true\n", reported(false, .off))
        let line = { (title: String, subtitle: String) in Menu.ProblemLine(title: title, subtitle: subtitle) }

        #expect(core.menu().problemLine == nil)
        core.report(fact: .permissionsChanged(accessibility: false, notifications: .granted))
        #expect(core.menu().problemLine == line("1 Thing Needs Attention…", "Accessibility"))
        core.report(fact: .permissionsChanged(accessibility: false, notifications: .denied))
        #expect(core.menu().problemLine == line("2 Things Need Attention…", "Accessibility and notifications"))
        core.report(fact: .permissionsChanged(accessibility: true, notifications: .granted))
        #expect(core.menu().problemLine == nil)
    }

    /// The menu bar draws the icon alone while the menu is closed.
    @Test func theIconIsTheMenusMoonAndProblemDot() throws {
        let problem = Step.fact(.permissionsChanged(accessibility: false, notifications: .granted))
        let cores = try [
            onByTheSchedule(), offByTheSchedule(), forced(),
            staged("2026-10-16T12:00:00+02:00", config: "websites = true\n", reported(false, .off), problem),
            staged("2026-10-16T12:00:00+02:00", config: "websites = true\n", problem),
        ]

        let icons = cores.map { Menu.icon($0.snapshot()) }

        #expect(icons.map(\.moon) == cores.map { $0.menu().moon })
        #expect(icons.map(\.problem) == cores.map { $0.menu().problemLine != nil })
        #expect(icons.map(\.moon) == [.on, .off, .forcedOff, .off, .unavailable])
        #expect(icons.map(\.problem) == [false, false, false, true, false])
    }

    @Test func aScheduleSetAsideIsAProblemWithNightShift() throws {
        let core = try staged("2026-10-16T01:40:00+02:00", zurichSun, reported(true, .sunsetToSunrise))

        core.report(
            fact: .statusChanged(
                enabled: false, schedule: .off, sunScheduleSetAside: true, writtenAt: nil, switchedBy: .schedule))

        #expect(core.menu().problemLine == Menu.ProblemLine(title: "1 Thing Needs Attention…", subtitle: "Night Shift"))
    }

    @Test func whileTheTourStandsInEverywheresRowOffersNoWayBackToTheSchedule() throws {
        let core = try offByTheSchedule(
            tourBegunStandingIn, reported(true),
            .command(.set(place: .everywhere, state: .on, length: .untilScheduleTurns)),
            .command(.set(place: .everywhere, state: .off, length: minutes(30))))

        // With nothing else to offer, the row is left out.
        #expect(core.everywhereRow.map { !$0.titles.contains("Back to the Schedule") } ?? true)
    }

    @Test func theMenuOffersToAddTheSamplesRuleAndThenToRemoveIt() throws {
        let core = try onByTheSchedule(tourBegun, front(tourSample))
        let sample = RuleIdentity.app(tourSample)

        var row = try #require(core.appRow)
        #expect(row.title == "Turn Off in Tour Sample")
        #expect(try row.action(titled: "Always").command == .addRule(identity: sample, says: .off))
        core.send(command: .addRule(identity: sample, says: .off))
        row = try #require(core.appRow)
        #expect(row.title == "Turn On in Tour Sample")
        #expect(row.subtitle == "Always off: the tour’s rule")
        #expect(try row.action(titled: "Remove Your Rule").command == .removeRule(sample))
    }

    /// With nothing else deciding, the moon is Night Shift as last reported.
    @Test func withTheScheduleUnknownTheLineSaysNothing() throws {
        let outOfRange = Schedule.custom(from: TimeOfDay(hour: 25, minute: 0), to: TimeOfDay(hour: 7, minute: 60))

        let menu = try onByTheSchedule(reported(true, outOfRange)).menu()

        #expect(menu.nightShift.line == nil)
        #expect(menu.moon == .on)
    }

    @Test func theMenuLeavesWebsiteCheckingToSettings() throws {
        #expect(try !onByTheSchedule().rows.contains { $0.title == "Check Websites" })
    }

    @Test func theMenuOffersToAllowAnUnallowedBrowserInFrontOnMacOS273() throws {
        let safari = BrowserAccess(bundleId: "com.apple.Safari", name: "Safari", allowed: true, isDefault: true)
        let firefox = BrowserAccess(
            bundleId: "org.mozilla.firefox", name: "Firefox", allowed: false, isDefault: false)
        let firefoxAllowed = BrowserAccess(
            bundleId: "org.mozilla.firefox", name: "Firefox", allowed: true, isDefault: false)
        let core = try onByTheSchedule(
            config: "websites = true\n", accessibilityGranted, front("org.mozilla.firefox", browser: true))
        let names = ["org.mozilla.firefox": "Firefox"]

        let unallowed = Menu(
            core.snapshot(), now: Date(), appName: { names[$0] }, words: .stagedPerApp,
            accessibilityScope: .perApp(browsers: [safari, firefox], allApps: false))
        #expect(
            unallowed.entries.contains(
                .allowBrowser(
                    Menu.AllowBrowser(
                        bundleId: "org.mozilla.firefox",
                        title: "Allow Websites in Firefox…",
                        subtitle: "Nightcap isn’t allowed to read Firefox’s tabs yet"))))

        let allowed = Menu(
            core.snapshot(), now: Date(), appName: { names[$0] }, words: .stagedPerApp,
            accessibilityScope: .perApp(browsers: [safari, firefoxAllowed], allApps: false))
        #expect(!allowed.entries.contains { if case .allowBrowser = $0 { true } else { false } })
    }
}
