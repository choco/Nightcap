#![cfg(debug_assertions)]
//! Night Shift while CoreBrightness can't say how it stands, and reports of it that come late,
//! never, or more than once (ADR-0004).

#![expect(
    clippy::unwrap_used,
    reason = "clippy.toml lets tests unwrap, but not the helpers beside them"
)]

mod common;

use nightcap_core::{AppCommand, Effect, Fact, File, Scenario, Staged, SwitchedBy};
use nightcap_protocol::{
    CheckDetail, CheckKind, CheckState, Command, Lasting, NightShift, NightShiftDetail,
    NightShiftState, OnOff, Place, Refusal, RuleEnd, Schedule, TimeOfDay,
};

use common::{
    FIGMA_OFF, activate, adopted, at, custom_hours, echo, echo_on, figma_app, forced, found, late,
    minutes, noon, off_by_the_schedule, on_by_the_schedule, refusal, reported, resettable, send,
    set, switched, turns_at, until_turn, written, yours, zurich_sun,
};

const UNKNOWN: NightShiftState = NightShiftState {
    state: NightShift::Unavailable,
    strength: None,
    schedule: None,
    scheduled: None,
    next_on: None,
    next_off: None,
};

fn wakeup(instant: &str) -> Effect {
    Effect::ScheduleWakeup {
        at: at(instant).into(),
    }
}

/// Where Night Shift is left, until when, and the rules, as `state.json` has them.
fn saved(staged: &Staged) -> serde_json::Value {
    let state: serde_json::Value =
        serde_json::from_str(&staged.file(File::State).unwrap()).unwrap();
    serde_json::json!([state["night_shift"], state["until"], state["rules"]])
}

#[test]
fn night_shift_that_cant_be_read_is_unavailable_until_it_can() {
    let staged = on_by_the_schedule()
        .then(Fact::StrengthChanged { value: 60 })
        .stage()
        .unwrap();
    let before = staged.core().snapshot().night_shift();

    staged.report(Fact::StatusUnavailable);

    assert_eq!(staged.core().snapshot().night_shift(), UNKNOWN);
    assert_eq!(
        found(&staged, CheckKind::NightShift),
        Some((
            CheckDetail::NightShift(NightShiftDetail::Unavailable),
            CheckState::Broken
        ))
    );
    assert_eq!(
        refusal(send(&staged, Command::Off).1),
        Refusal::NightShiftUnavailable
    );

    staged.report(reported(true, custom_hours()));
    assert_eq!(staged.core().snapshot().night_shift(), before);
}

#[test]
fn nothing_is_written_while_night_shift_cant_be_read_and_what_is_wanted_is_after() {
    let staged = on_by_the_schedule().config(FIGMA_OFF).stage().unwrap();
    staged.report(Fact::StatusUnavailable);

    let in_figma = activate(&staged, "com.figma.Desktop");
    let effects = staged.report(reported(true, custom_hours())).effects;

    assert_eq!(in_figma, Vec::new());
    assert!(effects.contains(&switched(false)), "{effects:?}");
    assert_eq!(resettable(&staged), Vec::new());
}

/// Night Shift forced off for Figma, or on its way there, as it goes unread.
#[test]
fn a_force_found_standing_after_night_shift_went_unread_is_not_an_outside_change() {
    let on_its_way = on_by_the_schedule().config(FIGMA_OFF).stage().unwrap();
    activate(&on_its_way, "com.figma.Desktop");
    for staged in [forced(), on_its_way] {
        staged.report(Fact::StatusUnavailable);
        staged.report(Fact::StatusUnavailable);
        // Mail comes to the front meanwhile, where Night Shift should be on.
        activate(&staged, "com.apple.mail");

        let effects = staged
            .report(written(false, custom_hours(), "2026-10-16T23:00:01+02:00"))
            .effects;

        assert!(effects.contains(&switched(true)), "{effects:?}");
        assert_eq!(resettable(&staged), Vec::new());
    }
}

#[test]
fn a_change_made_while_night_shift_couldnt_be_read_is_an_outside_change() {
    let staged = forced();
    staged.report(Fact::StatusUnavailable);

    staged.report(written(true, custom_hours(), "2026-10-16T23:00:30+02:00"));

    assert_eq!(
        resettable(&staged),
        vec![adopted(
            figma_app(),
            OnOff::On,
            turns_at("2026-10-17T07:00:00+02:00")
        )]
    );
}

#[test]
fn where_night_shift_was_left_counts_only_until_the_schedules_next_transition() {
    let staged = on_by_the_schedule().stage().unwrap();
    staged.report(Fact::StatusUnavailable);

    // On since the evening, then off by the schedule at 07:00 and on again by hand, all unread.
    staged.set_now(at("2026-10-17T08:00:00+02:00"));
    staged.report(written(true, custom_hours(), "2026-10-17T07:30:00+02:00"));

    assert_eq!(
        resettable(&staged),
        vec![adopted(
            Place::Everywhere,
            OnOff::On,
            turns_at("2026-10-18T07:00:00+02:00")
        )]
    );
}

#[test]
fn rules_and_the_saved_state_stand_while_night_shift_cant_be_read() {
    let staged = off_by_the_schedule().stage().unwrap();
    send(
        &staged,
        set(Place::Everywhere, OnOff::On, Lasting::UntilScheduleTurns),
    );
    echo(&staged, true);
    let before = (saved(&staged), resettable(&staged));

    staged.report(Fact::StatusUnavailable);
    staged.report(Fact::TimerFired);
    staged.report(Fact::Woke);

    assert_eq!((saved(&staged), resettable(&staged)), before);
    // A run that ends here leaves the next one what the last report did.
    let next = staged.restart();
    next.report(written(true, custom_hours(), "2026-10-16T20:00:00+02:00"));
    assert_eq!(resettable(&next), before.1);
}

#[test]
fn a_rule_that_ends_while_night_shift_cant_be_read_is_over_once_it_can() {
    let staged = on_by_the_schedule().stage().unwrap();
    send(&staged, set(Place::Everywhere, OnOff::Off, minutes(30)));
    echo(&staged, false);
    staged.report(Fact::StatusUnavailable);

    staged.set_now(at("2026-10-16T23:40:00+02:00"));
    let effects = staged
        .report(written(false, custom_hours(), "2026-10-16T23:00:00+02:00"))
        .effects;

    assert!(effects.contains(&switched(true)), "{effects:?}");
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn a_schedule_edited_while_night_shift_cant_be_read_ends_the_rules_waiting_on_its_turn() {
    let staged = on_by_the_schedule().stage().unwrap();
    send(
        &staged,
        set(Place::Everywhere, OnOff::Off, Lasting::UntilScheduleTurns),
    );
    echo(&staged, false);
    staged.report(Fact::StatusUnavailable);

    let from = TimeOfDay {
        hour: 21,
        minute: 0,
    };
    let to = TimeOfDay { hour: 7, minute: 0 };
    staged.report(reported(true, Schedule::Custom { from, to }));

    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn night_shift_that_cant_be_read_is_read_again_each_minute_then_each_quarter_of_an_hour() {
    let staged = Scenario::at(at("2026-10-16T23:00:20+02:00"))
        .then(reported(true, custom_hours()))
        .stage()
        .unwrap();
    let timer_at = |instant| {
        staged.set_now(at(instant));
        staged.report(Fact::StatusUnavailable);
        staged.report(Fact::TimerFired).effects
    };

    assert_eq!(
        staged.report(Fact::StatusUnavailable).effects,
        vec![wakeup("2026-10-16T23:01:00+02:00")]
    );
    assert_eq!(
        timer_at("2026-10-16T23:01:00+02:00"),
        vec![wakeup("2026-10-16T23:02:00+02:00")]
    );
    assert_eq!(
        timer_at("2026-10-16T23:10:00+02:00"),
        vec![wakeup("2026-10-16T23:11:00+02:00")]
    );
    assert_eq!(
        timer_at("2026-10-16T23:11:00+02:00"),
        vec![wakeup("2026-10-16T23:15:00+02:00")]
    );
    assert_eq!(
        timer_at("2026-10-16T23:15:00+02:00"),
        vec![wakeup("2026-10-16T23:30:00+02:00")]
    );
    assert_eq!(
        staged.report(reported(true, custom_hours())).effects,
        vec![wakeup("2026-10-17T07:00:00+02:00")]
    );
}

#[test]
fn a_first_read_that_fails_is_tried_again() {
    let staged = noon().stage().unwrap();

    let effects = staged.report(Fact::StatusUnavailable).effects;

    assert_eq!(effects, vec![wakeup("2026-10-16T12:01:00+02:00")]);
}

#[test]
fn while_another_user_is_active_night_shift_going_unread_changes_nothing() {
    let staged = forced();
    staged.report(Fact::SessionChanged { active: false });
    let before = staged.core().snapshot().night_shift();

    let effects = staged.report(Fact::StatusUnavailable).effects;

    assert_eq!(effects, Vec::new());
    assert_eq!(staged.core().snapshot().night_shift(), before);
}

#[test]
fn night_shift_unread_as_another_user_comes_to_the_front_is_read_again_only_after() {
    let staged = forced();
    staged.report(Fact::StatusUnavailable);

    let away = staged
        .report(Fact::SessionChanged { active: false })
        .effects;
    staged.report(Fact::SessionChanged { active: true });
    staged.report(Fact::StatusUnavailable);
    activate(&staged, "com.apple.mail");
    let back = staged
        .report(written(false, custom_hours(), "2026-10-16T23:00:00+02:00"))
        .effects;

    assert_eq!(away, vec![wakeup("2026-10-17T07:00:00+02:00")]);
    assert!(back.contains(&switched(true)), "{back:?}");
    assert_eq!(resettable(&staged), Vec::new());
}

/// Night Shift with a write from `instant` that an earlier report showed.
fn standing(enabled: bool, instant: &str) -> Fact {
    Fact::StatusChanged {
        enabled,
        schedule: custom_hours(),
        sun_schedule_set_aside: false,
        written_at: Some(at(instant).into()),
        switched_by: SwitchedBy::Schedule,
    }
}

/// Reads Night Shift again as macOS last had it, as waking, a wakeup and the menu do.
fn read_again(staged: &Staged, status: &dyn Fn() -> Fact) {
    let before = (
        resettable(staged),
        staged.core().snapshot().night_shift(),
        saved(staged),
    );
    for after in [None, Some(Fact::Woke), Some(Fact::TimerFired)] {
        let mut effects = staged.report(status()).effects;
        effects.extend(after.and_then(|fact| {
            let effects = staged.report(fact).effects;
            // A spent timer is asked for again.
            effects
                .into_iter()
                .find(|effect| !matches!(effect, Effect::ScheduleWakeup { .. }))
        }));
        assert_eq!(effects, Vec::new());
    }
    let after = (
        resettable(staged),
        staged.core().snapshot().night_shift(),
        saved(staged),
    );
    assert_eq!(after, before);
}

#[test]
fn reading_night_shift_again_with_nothing_new_changes_nothing() {
    let on = || reported(true, custom_hours());
    let forced_off = || standing(false, "2026-10-16T23:00:00+02:00");
    let snoozed_on = || standing(true, "2026-10-16T23:00:30+02:00");

    read_again(&on_by_the_schedule().stage().unwrap(), &on);
    read_again(&forced(), &forced_off);

    let snoozed = forced();
    snoozed.report(written(true, custom_hours(), "2026-10-16T23:00:30+02:00"));
    read_again(&snoozed, &snoozed_on);

    let trial = on_by_the_schedule().stage().unwrap();
    trial.send_app(AppCommand::BeginTrial { stands_in: false });
    read_again(&trial, &on);
}

#[test]
fn reading_night_shift_again_before_nightcaps_write_lands_has_it_written_again() {
    let staged = on_by_the_schedule().config(FIGMA_OFF).stage().unwrap();
    activate(&staged, "com.figma.Desktop");

    let effects = staged.report(reported(true, custom_hours())).effects;

    assert_eq!(effects, vec![switched(false)]);
    assert_eq!(echo(&staged, false), Vec::new());
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn reading_night_shift_on_waking_leaves_a_transition_missed_asleep_to_macos() {
    let staged = off_by_the_schedule().stage().unwrap();

    staged.set_now(at("2026-10-16T23:00:00+02:00"));
    let mut effects = staged.report(reported(false, custom_hours())).effects;
    effects.extend(staged.report(Fact::Woke).effects);

    assert_eq!(effects, vec![wakeup("2026-10-17T07:00:00+02:00")]);
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn an_outside_change_whose_report_never_came_is_adopted_at_the_next_read() {
    let staged = forced();
    let change = || written(true, custom_hours(), "2026-10-16T23:00:30+02:00");
    staged.drop_next(1);
    staged.report(change());
    assert_eq!(resettable(&staged), Vec::new());

    staged.set_now(at("2026-10-16T23:20:00+02:00"));
    staged.report(change());

    assert_eq!(
        resettable(&staged),
        vec![adopted(
            figma_app(),
            OnOff::On,
            turns_at("2026-10-17T07:00:00+02:00")
        )]
    );
}

#[test]
fn a_write_of_nightcaps_whose_report_never_came_is_no_outside_change_at_the_next_read() {
    let staged = on_by_the_schedule().config(FIGMA_OFF).stage().unwrap();
    activate(&staged, "com.figma.Desktop");
    staged.drop_next(1);
    echo(&staged, false);
    activate(&staged, "com.apple.mail");

    let effects = echo(&staged, false);

    assert_eq!(effects, vec![switched(true)]);
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn reports_that_come_late_and_together_leave_night_shift_where_the_last_app_wants_it() {
    let staged = on_by_the_schedule().config(FIGMA_OFF).stage().unwrap();
    activate(&staged, "com.figma.Desktop");
    staged.hold();
    echo(&staged, false);
    activate(&staged, "com.apple.mail");
    activate(&staged, "com.figma.Desktop");
    activate(&staged, "com.apple.mail");

    let effects: Vec<_> = staged
        .deliver_held()
        .into_iter()
        .flat_map(|outcome| outcome.effects)
        .collect();

    assert_eq!(effects.last(), Some(&switched(true)));
    assert_eq!(echo(&staged, true), Vec::new());
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn a_change_from_before_a_transition_reported_after_it_ends_with_it() {
    let staged = off_by_the_schedule().stage().unwrap();
    staged.set_now(at("2026-10-16T21:59:00+02:00"));
    staged.hold();
    staged.report(written(true, custom_hours(), "2026-10-16T21:59:00+02:00"));

    staged.set_now(at("2026-10-16T22:01:00+02:00"));
    staged.deliver_held();

    // On is what the schedule says by now.
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn a_change_whose_report_comes_after_a_trial_is_adopted_then() {
    let staged = on_by_the_schedule().stage().unwrap();
    staged.send_app(AppCommand::BeginTrial { stands_in: false });
    staged.hold();
    staged.report(written(false, custom_hours(), "2026-10-16T23:00:30+02:00"));
    staged.send_app(AppCommand::EndTrial);

    staged.deliver_held();

    assert_eq!(
        resettable(&staged),
        vec![adopted(
            Place::Everywhere,
            OnOff::Off,
            turns_at("2026-10-17T22:00:00+02:00")
        )]
    );
}

#[test]
fn sun_times_that_come_after_the_turn_a_rule_waited_for_end_it() {
    let staged = Scenario::at(at("2026-10-16T18:00:00+02:00"))
        .then(reported(false, Schedule::SunsetToSunrise))
        .stage()
        .unwrap();
    staged.report(written(
        true,
        Schedule::SunsetToSunrise,
        "2026-10-16T18:00:00+02:00",
    ));
    staged.hold();
    staged.report(zurich_sun());
    assert_eq!(
        resettable(&staged),
        vec![adopted(Place::Everywhere, OnOff::On, RuleEnd::NextTurn)]
    );

    staged.set_now(at("2026-10-17T08:00:00+02:00"));
    staged.deliver_held();

    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn a_rule_until_a_turn_that_isnt_known_yet_is_refused_as_such() {
    let staged = late()
        .then(reported(true, Schedule::SunsetToSunrise))
        .stage()
        .unwrap();
    let until_turn = || set(Place::Everywhere, OnOff::Off, Lasting::UntilScheduleTurns);

    assert_eq!(
        refusal(send(&staged, until_turn()).1),
        Refusal::TurnNotKnown
    );
    staged.report(reported(true, Schedule::Off));
    assert_eq!(refusal(send(&staged, until_turn()).1), Refusal::NoSchedule);
}

#[test]
fn a_rule_waiting_for_a_turn_not_known_yet_ends_as_the_schedule_goes_off() {
    let staged = late()
        .then(reported(true, Schedule::SunsetToSunrise))
        .stage()
        .unwrap();
    staged.report(written(
        false,
        Schedule::SunsetToSunrise,
        "2026-10-16T23:00:00+02:00",
    ));

    let next = staged.restart();
    assert_eq!(resettable(&next), resettable(&staged));
    next.report(reported(false, Schedule::Off));

    assert_eq!(resettable(&next), Vec::new());
}

/// A rule at Mail with no end, as version 2 of `state.json` holds it with and without `since`.
fn without_an_end(since: &str) -> String {
    format!(
        r#"{{"version": 2, "rules": [{{"place": {{"app": "com.apple.mail"}}, "says": "off",
        "length": {{"until_schedule_turns": {{"until": null}}}}, "set_by": "outside_change"{since}}}]}}"#
    )
}

#[test]
fn a_kept_rule_with_no_end_waits_for_a_turn_only_where_the_schedule_has_one() {
    let mail = || common::mail().into();
    for since in ["", r#", "since": "2026-10-16T22:30:00+02:00""#] {
        let start = || {
            let scenario = Scenario {
                state: Some(without_an_end(since)),
                ..late()
            };
            scenario.stage().unwrap()
        };

        let waiting = start();
        waiting.report(reported(true, Schedule::SunsetToSunrise));
        assert_eq!(
            resettable(&waiting),
            vec![adopted(mail(), OnOff::Off, RuleEnd::NextTurn)]
        );

        let unscheduled = start();
        unscheduled.report(reported(true, Schedule::Off));
        assert_eq!(
            resettable(&unscheduled),
            vec![adopted(mail(), OnOff::Off, RuleEnd::Never)]
        );
    }
}

#[test]
fn an_end_already_known_stays_as_the_sun_times_go() {
    let staged = late()
        .then(zurich_sun())
        .then(reported(true, Schedule::SunsetToSunrise))
        .stage()
        .unwrap();
    send(
        &staged,
        set(Place::Everywhere, OnOff::Off, Lasting::UntilScheduleTurns),
    );
    echo_on(&staged, false, Schedule::SunsetToSunrise);

    staged.report(Fact::SunTimesChanged {
        sunrises: Vec::new(),
        sunsets: Vec::new(),
    });

    assert_eq!(
        resettable(&staged),
        vec![yours(
            Place::Everywhere,
            OnOff::Off,
            until_turn("2026-10-17T16:29:41Z")
        )]
    );
}
