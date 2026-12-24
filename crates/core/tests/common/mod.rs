//! What the integration tests share: the scenarios they start from, the shell's reports, the
//! CLI's queries, and the rules and checks they expect.

#![allow(
    dead_code,
    reason = "each test crate uses only some of these, so `expect` would fail in most"
)]
#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "clippy.toml lets tests unwrap and panic, but not the helpers they share"
)]

use std::sync::atomic::{AtomicI64, Ordering};

use jiff::{SignedDuration, Timestamp};
use nightcap_core::{AppCommand, Effect, Fact, File, Outcome, Scenario, Staged};
use nightcap_protocol::{
    AllowedBrowsers, Answer, Check, CheckDetail, CheckKind, CheckState, Command, Front, Lasting,
    Length, ListedRule, NotificationPermission, OnOff, Payload, Place, PlaceInFront, Query,
    Refusal, Request, Response, Rule, RuleEnd, RuleIdentity, Rules, Schedule, SetBy, TimeOfDay,
};

/// A config whose one rule keeps Figma off.
pub(crate) const FIGMA_OFF: &str = "[rules.off]\napp = [\"com.figma.Desktop\"]\n";

/// The instant `instant` names, such as "2026-10-16T23:00:00+02:00".
pub(crate) fn at(instant: &str) -> Timestamp {
    instant.parse().unwrap()
}

/// Noon in Zurich, with no files and nothing reported yet.
pub(crate) fn noon() -> Scenario {
    Scenario::at(at("2026-10-16T12:00:00+02:00"))
}

/// 23:00 in Zurich, inside the custom hours.
pub(crate) fn late() -> Scenario {
    Scenario::at(at("2026-10-16T23:00:00+02:00"))
}

/// At 20:00, with Night Shift off by the custom hours until 22:00.
pub(crate) fn off_by_the_schedule() -> Scenario {
    Scenario::at(at("2026-10-16T20:00:00+02:00")).then(reported(false, custom_hours()))
}

/// At 23:00, with Night Shift on by the custom hours until 07:00.
pub(crate) fn on_by_the_schedule() -> Scenario {
    late().then(reported(true, custom_hours()))
}

/// Starts at 23:00 with Night Shift on by the custom hours, then brings Figma, which a config
/// rule forces off, to the front, and reports the result.
pub(crate) fn forced() -> Staged {
    forced_at(late(), custom_hours())
}

/// Starts as `scenario` with Night Shift on by `schedule`, then brings Figma, which a config rule
/// forces off, to the front, and reports the result.
pub(crate) fn forced_at(scenario: Scenario, schedule: Schedule) -> Staged {
    let staged = scenario
        .config(FIGMA_OFF)
        .then(reported(true, schedule))
        .stage()
        .unwrap();
    assert_eq!(
        activate(&staged, "com.figma.Desktop"),
        vec![switched(false)]
    );
    echo_on(&staged, false, schedule);
    staged
}

/// At 23:00 with Night Shift on by the custom hours, website checking on and a config rule for
/// figma.com.
pub(crate) fn with_figma_domain() -> Scenario {
    late()
        .config("websites = true\n[rules.off]\ndomain = [\"figma.com\"]\n")
        .then(accessibility_granted())
        .then(reported(true, custom_hours()))
}

/// Safari in front on figma.com, Night Shift forced off and reported off.
pub(crate) fn on_figma() -> Scenario {
    with_figma_domain()
        .then(activate_browser_event("com.apple.Safari"))
        .then(host_event(1, "www.figma.com"))
        .then(written(false, custom_hours(), "2026-10-16T23:00:00+02:00"))
}

/// At noon, off by the custom hours, with Books in front.
pub(crate) fn in_books_at_noon() -> Scenario {
    noon()
        .then(reported(false, custom_hours()))
        .then(activate_event("com.apple.iBooksX"))
}

/// What an outcome has the shell do beside its wakeup, which each write moves to read the status
/// again until a report shows it (ADR-0004), and the report back.
pub(crate) fn done(outcome: Outcome) -> Vec<Effect> {
    let wakeup =
        |effect: &Effect| matches!(effect, Effect::ScheduleWakeup { .. } | Effect::CancelWakeup);
    (outcome.effects.into_iter())
        .filter(|effect| !wakeup(effect))
        .collect()
}

/// Sends a command as the CLI does, with what it has the shell do and the response.
pub(crate) fn send(staged: &Staged, command: Command) -> (Vec<Effect>, Response) {
    let (outcome, response) = staged.request(Request::Command(command));
    (done(outcome.unwrap()), response)
}

/// What `queries` answer over the socket, in the order asked, as the CLI asks them in one
/// request; asking changes nothing.
pub(crate) fn ask(staged: &Staged, queries: Vec<Query>) -> Vec<Answer> {
    let (outcome, response) = staged.request(Request::Queries(queries));
    assert_eq!(outcome, None);
    let Response::Ok(Payload::Answers(answers)) = response else {
        panic!("expected answers, got {response:?}");
    };
    answers
}

/// What the rules query and what's in front answer, in one request.
fn rules_and_front(staged: &Staged) -> (Rules, Front) {
    let Ok([Answer::Rules(rules), Answer::Front(front)]) =
        <[Answer; 2]>::try_from(ask(staged, vec![Query::Rules, Query::Front]))
    else {
        panic!("expected the rules and what's in front");
    };
    (rules, *front)
}

/// The apps' and sites' indefinite rules, as `nightcap rules` lists them.
pub(crate) fn rules(staged: &Staged) -> Vec<Rule> {
    let (rules, _) = rules_and_front(staged);
    rules.rules.into_iter().map(|listed| listed.rule).collect()
}

/// Every rule a reset takes off: the temporary ones, and everywhere's indefinite one.
pub(crate) fn resettable(staged: &Staged) -> Vec<Rule> {
    let (rules, front) = rules_and_front(staged);
    (rules.temporary.into_iter())
        .chain(front.everywhere.indefinite)
        .collect()
}

/// A rule as the rules query lists it while nothing snoozes it.
pub(crate) fn listed(rule: Rule) -> ListedRule {
    ListedRule { rule, snooze: None }
}

/// How `place` stands while in front.
pub(crate) fn standing(staged: &Staged, place: &Place) -> PlaceInFront {
    let front = staged.core().snapshot().front();
    front
        .places
        .into_iter()
        .chain([front.everywhere])
        .find(|at| at.place == *place)
        .unwrap()
}

/// Why the core refused a request, which it must have.
pub(crate) fn refusal(response: Response) -> Refusal {
    let Response::Refused(refusal) = response else {
        panic!("expected a refusal, got {response:?}");
    };
    refusal
}

/// The ad-hoc rules `rules.toml` keeps, as a core started on it alone would load them.
pub(crate) fn kept_ad_hoc(staged: &Staged) -> Vec<Rule> {
    let alone = Scenario {
        rules: staged.file(File::Rules),
        ..noon()
    };
    rules(&alone.stage().unwrap())
}

/// Night Shift as CoreBrightness reports it with no write standing, as the schedule leaves it,
/// with sunset to sunrise not set aside.
pub(crate) fn reported(enabled: bool, schedule: Schedule) -> Fact {
    Fact::StatusChanged {
        enabled,
        schedule,
        sun_schedule_set_aside: false,
        written_at: None,
    }
}

/// Night Shift as CoreBrightness reports it after a write at `instant`, by another app such as
/// Control Center, with sunset to sunrise not set aside.
pub(crate) fn written(enabled: bool, schedule: Schedule, instant: &str) -> Fact {
    Fact::StatusChanged {
        enabled,
        schedule,
        sun_schedule_set_aside: false,
        written_at: Some(at(instant).into()),
    }
}

/// 22:00 to 07:00, local time.
pub(crate) fn custom_hours() -> Schedule {
    Schedule::Custom {
        from: TimeOfDay {
            hour: 22,
            minute: 0,
        },
        to: TimeOfDay { hour: 7, minute: 0 },
    }
}

pub(crate) fn report(staged: &Staged, enabled: bool) -> Vec<Effect> {
    done(staged.report(reported(enabled, custom_hours())))
}

/// Night Shift on the custom hours as CoreBrightness reports it once Nightcap's own write
/// lands, marked as written now.
pub(crate) fn echo(staged: &Staged, enabled: bool) -> Vec<Effect> {
    echo_on(staged, enabled, custom_hours())
}

/// Night Shift on `schedule` as CoreBrightness reports it once Nightcap's own write lands,
/// marked as written just after now.
pub(crate) fn echo_on(staged: &Staged, enabled: bool, schedule: Schedule) -> Vec<Effect> {
    done(staged.report(landing(staged, enabled, schedule)))
}

/// Night Shift on `schedule` as CoreBrightness reports it once a write lands, marked as written
/// just after now, at a time no other write has.
pub(crate) fn landing(staged: &Staged, enabled: bool, schedule: Schedule) -> Fact {
    static LANDED: AtomicI64 = AtomicI64::new(1);
    let after = SignedDuration::from_micros(LANDED.fetch_add(1, Ordering::Relaxed));
    Fact::StatusChanged {
        enabled,
        schedule,
        sun_schedule_set_aside: false,
        written_at: Some((staged.now() + after).into()),
    }
}

/// Night Shift written `enabled`, which macOS fades as a switch (ADR-0021).
pub(crate) fn switched(enabled: bool) -> Effect {
    Effect::SetNightShift {
        enabled,
        tint: None,
    }
}

/// Night Shift off with `schedule`, at `strength`, as the shell reports it before `Launched`.
pub(crate) fn report_night_shift(staged: &Staged, schedule: Schedule, strength: u8) {
    staged.report(reported(false, schedule));
    staged.report(Fact::StrengthChanged { value: strength });
}

pub(crate) fn report_zurich_sun(staged: &Staged) {
    staged.report(zurich_sun());
}

/// The sun times CoreBrightness reported in Zurich around the night of 15 October 2026.
pub(crate) fn zurich_sun() -> Fact {
    Fact::SunTimesChanged {
        sunrises: [
            "2026-10-15T05:49:20Z",
            "2026-10-16T05:50:47Z",
            "2026-10-17T05:52:14Z",
        ]
        .map(|sunrise| at(sunrise).into())
        .to_vec(),
        sunsets: [
            "2026-10-15T16:33:25Z",
            "2026-10-16T16:31:32Z",
            "2026-10-17T16:29:41Z",
        ]
        .map(|sunset| at(sunset).into())
        .to_vec(),
    }
}

/// The shell's launch, and its outcome.
pub(crate) fn launch(staged: &Staged) -> Outcome {
    staged.report(Fact::Launched)
}

pub(crate) fn activate(staged: &Staged, bundle_id: &str) -> Vec<Effect> {
    done(staged.report(activate_event(bundle_id)))
}

/// An app that isn't a browser comes to the front.
pub(crate) fn activate_event(bundle_id: &str) -> Fact {
    Fact::AppActivated {
        bundle_id: Some(bundle_id.to_owned()),
        browser_pid: None,
    }
}

pub(crate) fn activate_browser(staged: &Staged, bundle_id: &str) -> Vec<Effect> {
    done(staged.report(activate_browser_event(bundle_id)))
}

/// A browser comes to the front, running as `pid_of` has it.
pub(crate) fn activate_browser_event(bundle_id: &str) -> Fact {
    activate_instance_event(bundle_id, pid_of(bundle_id))
}

/// The instance of a browser that runs as `pid` comes to the front.
pub(crate) fn activate_instance_event(bundle_id: &str, pid: i32) -> Fact {
    Fact::AppActivated {
        bundle_id: Some(bundle_id.to_owned()),
        browser_pid: Some(pid),
    }
}

/// The process each browser the tests bring to the front runs as.
fn pid_of(bundle_id: &str) -> i32 {
    match bundle_id {
        "com.apple.Safari" => 501,
        "com.google.Chrome" => 502,
        other => panic!("no process for {other}"),
    }
}

pub(crate) fn report_host(staged: &Staged, generation: u64, host: &str) -> Vec<Effect> {
    done(staged.report(host_event(generation, host)))
}

/// The watched browser's host, read under `generation`.
pub(crate) fn host_event(generation: u64, host: &str) -> Fact {
    Fact::HostChanged {
        generation,
        host: Some(host.to_owned()),
    }
}

pub(crate) fn accessibility_granted() -> Fact {
    permissions(AllowedBrowsers::AllApps, NotificationPermission::Granted)
}

pub(crate) fn permissions(
    browsers: AllowedBrowsers,
    notifications: NotificationPermission,
) -> Fact {
    Fact::PermissionsChanged {
        browsers,
        notifications: Some(notifications),
    }
}

/// macOS lets Nightcap read these browsers alone.
pub(crate) fn only(bundle_ids: &[&str]) -> AllowedBrowsers {
    AllowedBrowsers::Only(
        (bundle_ids.iter())
            .map(|bundle_id| bundle_id.parse().unwrap())
            .collect(),
    )
}

/// The browser, running as `pid_of` has it, is watched.
pub(crate) fn watch(bundle_id: &str, generation: u64) -> Effect {
    Effect::WatchBrowser {
        pid: pid_of(bundle_id),
        generation,
    }
}

pub(crate) fn figma() -> RuleIdentity {
    RuleIdentity::App("com.figma.Desktop".parse().unwrap())
}

pub(crate) fn mail() -> RuleIdentity {
    RuleIdentity::App("com.apple.mail".parse().unwrap())
}

pub(crate) fn books() -> RuleIdentity {
    RuleIdentity::App("com.apple.iBooksX".parse().unwrap())
}

pub(crate) fn domain(name: &str) -> RuleIdentity {
    RuleIdentity::Domain(name.parse().unwrap())
}

pub(crate) fn figma_app() -> Place {
    Place::App("com.figma.Desktop".parse().unwrap())
}

/// A config rule for an app that says off.
pub(crate) fn app_rule(bundle_id: &str) -> Rule {
    Rule {
        place: Place::App(bundle_id.parse().unwrap()),
        says: OnOff::Off,
        length: Length::Indefinite,
        set_by: SetBy::Config,
    }
}

/// A config rule for a site that says off.
pub(crate) fn domain_rule(domain: &str) -> Rule {
    Rule {
        place: Place::Domain(domain.parse().unwrap()),
        says: OnOff::Off,
        length: Length::Indefinite,
        set_by: SetBy::Config,
    }
}

/// An ad-hoc rule that says off.
pub(crate) fn ad_hoc(identity: RuleIdentity) -> Rule {
    Rule {
        place: Place::from(identity),
        says: OnOff::Off,
        length: Length::Indefinite,
        set_by: SetBy::You,
    }
}

/// A rule of the user's.
pub(crate) fn yours(place: Place, says: OnOff, length: Length) -> Rule {
    Rule {
        place,
        says,
        length,
        set_by: SetBy::You,
    }
}

/// A rule an outside change set until the schedule turns, which ends it at `end`.
pub(crate) fn adopted(place: Place, says: OnOff, end: RuleEnd) -> Rule {
    Rule {
        place,
        says,
        length: Length::UntilScheduleTurns { end },
        set_by: SetBy::OutsideChange,
    }
}

/// The end of a rule until the schedule turns, at `instant`.
pub(crate) fn turns_at(instant: &str) -> RuleEnd {
    RuleEnd::At(at(instant))
}

/// Until `instant`.
pub(crate) fn until(instant: &str) -> Length {
    Length::Until { until: at(instant) }
}

/// Until the schedule turns, at `instant`.
pub(crate) fn until_turn(instant: &str) -> Length {
    Length::UntilScheduleTurns {
        end: turns_at(instant),
    }
}

/// Adds a rule saying `says` at the app or site `identity` names.
pub(crate) fn add_rule(identity: RuleIdentity, says: OnOff) -> Command {
    Command::AddRule { identity, says }
}

pub(crate) fn set(place: Place, state: OnOff, length: Lasting) -> Command {
    Command::Set {
        place,
        state,
        length,
    }
}

pub(crate) fn minutes(count: i64) -> Lasting {
    Lasting::For(SignedDuration::from_mins(count))
}

/// The check of `kind`, as the checks query answers it.
pub(crate) fn check(staged: &Staged, kind: CheckKind) -> Option<Check> {
    staged
        .core()
        .snapshot()
        .checks()
        .checks
        .into_iter()
        .find(|check| check.detail.kind() == kind)
}

/// What the check of `kind` found and where that leaves it, as the checks query answers it.
pub(crate) fn found(staged: &Staged, kind: CheckKind) -> Option<(CheckDetail, CheckState)> {
    check(staged, kind).map(|check| (check.detail, check.state))
}

/// Begins a trial as the app does, standing in for the schedule if `stands_in`.
pub(crate) fn begin_trial(staged: &Staged, stands_in: bool) -> Vec<Effect> {
    done(staged.send_app(AppCommand::BeginTrial { stands_in }))
}

/// Ends the trial as the app does.
pub(crate) fn end_trial(staged: &Staged) -> Vec<Effect> {
    done(staged.send_app(AppCommand::EndTrial))
}
