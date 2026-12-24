#![cfg(debug_assertions)]
//! Outside changes and their adoption, what only looks like one, and Night Shift while another
//! user's session is active (ADR-0004).

#![expect(
    clippy::unwrap_used,
    reason = "clippy.toml lets tests unwrap, but not the helpers beside them"
)]

mod common;

use nightcap_core::{Cause, Effect, Fact, Outcome, Scenario, Staged};
use nightcap_protocol::{Command, Lasting, Length, OnOff, Place, RuleEnd, Schedule, TimeOfDay};

use common::{
    FIGMA_OFF, activate, adopted, at, custom_hours, echo, echo_on, figma, figma_app, forced, late,
    minutes, noon, off_by_the_schedule, on_by_the_schedule, report, report_zurich_sun, reported,
    resettable, send, set, switched, turns_at, until, until_turn, written, yours, zurich_sun,
};

#[test]
fn an_outside_change_sets_everywhere_until_the_schedule_turns_it_back() {
    let staged = off_by_the_schedule().stage().unwrap();

    let effects = staged
        .report(written(true, custom_hours(), "2026-10-16T20:00:00+02:00"))
        .effects;

    assert_eq!(
        effects,
        vec![Effect::Adopted {
            place: Place::Everywhere,
            snoozed: None,
            state: OnOff::On,
            end: turns_at("2026-10-17T07:00:00+02:00"),
        }]
    );
    assert_eq!(
        resettable(&staged),
        vec![adopted(
            Place::Everywhere,
            OnOff::On,
            turns_at("2026-10-17T07:00:00+02:00")
        )]
    );
}

#[test]
fn an_outside_change_back_takes_off_what_the_switch_held() {
    let staged = off_by_the_schedule().stage().unwrap();
    send(&staged, Command::On);
    echo(&staged, true);

    let effects = staged
        .report(written(false, custom_hours(), "2026-10-16T20:00:30+02:00"))
        .effects;

    assert_eq!(effects, Vec::new());
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn an_edited_schedule_ends_the_rules_waiting_on_its_turn() {
    let staged = on_by_the_schedule().stage().unwrap();
    send(
        &staged,
        set(Place::Everywhere, OnOff::Off, Lasting::UntilScheduleTurns),
    );
    echo(&staged, false);

    // Moving the start to 21:00 makes macOS apply the schedule again, so Night Shift comes on.
    let effects = staged
        .report(reported(
            true,
            Schedule::Custom {
                from: TimeOfDay {
                    hour: 21,
                    minute: 0,
                },
                to: TimeOfDay { hour: 7, minute: 0 },
            },
        ))
        .effects;

    assert_eq!(effects, Vec::new());
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn an_edited_schedule_keeps_rules_until_a_time_and_with_no_end() {
    let staged = on_by_the_schedule().stage().unwrap();
    send(&staged, Command::Off);
    send(&staged, set(Place::Everywhere, OnOff::On, minutes(30)));

    staged.report(reported(true, Schedule::SunsetToSunrise));

    assert_eq!(
        resettable(&staged),
        vec![
            yours(
                Place::Everywhere,
                OnOff::On,
                until("2026-10-16T23:30:00+02:00")
            ),
            yours(Place::Everywhere, OnOff::Off, Length::Indefinite),
        ]
    );
}

#[test]
fn a_change_against_the_coming_transition_is_still_an_outside_change() {
    let staged = off_by_the_schedule().stage().unwrap();
    send(&staged, Command::On);
    echo(&staged, true);

    staged.set_now(at("2026-10-16T21:59:00+02:00"));
    staged.report(written(false, custom_hours(), "2026-10-16T21:59:00+02:00"));

    assert_eq!(resettable(&staged), Vec::new());
    assert_eq!(
        staged.core().snapshot().night_shift().scheduled,
        Some(OnOff::Off)
    );
    assert_eq!(
        staged.core().snapshot().night_shift().next_transition(),
        Some(at("2026-10-16T22:00:00+02:00"))
    );
}

#[test]
fn a_write_just_before_a_schedule_transition_is_an_outside_change() {
    let staged = off_by_the_schedule().stage().unwrap();

    staged.set_now(at("2026-10-16T21:59:00+02:00"));
    staged.report(written(true, custom_hours(), "2026-10-16T21:59:00+02:00"));

    assert_eq!(
        resettable(&staged),
        vec![adopted(
            Place::Everywhere,
            OnOff::On,
            turns_at("2026-10-17T07:00:00+02:00")
        )]
    );
}

#[test]
fn a_transition_macos_performs_however_late_is_not_an_outside_change() {
    let staged = Scenario::at(at("2026-10-16T21:00:00+02:00"))
        .config(FIGMA_OFF)
        .stage()
        .unwrap();
    staged.report(reported(false, custom_hours()));
    activate(&staged, "com.figma.Desktop");
    staged.set_now(at("2026-10-16T22:00:00+02:00"));
    staged.report(Fact::TimerFired);

    staged.set_now(at("2026-10-16T22:30:00+02:00"));
    let effects = staged.report(reported(true, custom_hours())).effects;

    assert_eq!(effects, vec![switched(false)]);
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn nightcaps_own_write_landing_after_the_front_app_moved_on_is_not_an_outside_change() {
    let staged = late()
        .config(FIGMA_OFF)
        .then(reported(true, custom_hours()))
        .stage()
        .unwrap();
    assert_eq!(
        activate(&staged, "com.figma.Desktop"),
        vec![switched(false)]
    );
    // Mail comes to the front before Nightcap's write for Figma lands.
    assert_eq!(activate(&staged, "com.apple.mail"), Vec::new());

    let landed = echo(&staged, false);

    assert_eq!(landed, vec![switched(true)]);
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn a_command_that_changes_what_nightcap_wants_before_its_write_lands_is_not_undone() {
    let staged = on_by_the_schedule().stage().unwrap();
    assert_eq!(
        staged.send(Command::Toggle).0.effects,
        vec![switched(false)]
    );
    // `nightcap on`, before the shortcut's write lands.
    assert_eq!(send(&staged, Command::On).0, Vec::new());

    let landed = echo(&staged, false);

    assert_eq!(landed, vec![switched(true)]);
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn an_external_on_in_front_of_a_rule_snoozes_it_until_the_schedule_turns_and_says_so() {
    let staged = forced();

    let outcome = staged.report(written(true, custom_hours(), "2026-10-16T23:00:30+02:00"));

    assert_eq!(
        outcome,
        Outcome {
            cause: Cause::Fact,
            effects: vec![Effect::Adopted {
                place: figma_app(),
                snoozed: Some(figma()),
                state: OnOff::On,
                end: turns_at("2026-10-17T07:00:00+02:00"),
            }],
            reply: None,
        }
    );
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
fn with_no_schedule_an_outside_change_lasts_until_turned_back() {
    let staged = noon().stage().unwrap();
    staged.report(reported(false, Schedule::Off));

    staged.report(written(true, Schedule::Off, "2026-10-16T12:00:00+02:00"));

    assert_eq!(
        resettable(&staged),
        vec![adopted(Place::Everywhere, OnOff::On, RuleEnd::Never)]
    );
}

#[test]
fn choosing_a_schedule_ends_a_rule_an_outside_change_set_with_none() {
    let staged = noon().stage().unwrap();
    staged.report(reported(false, Schedule::Off));
    staged.report(written(true, Schedule::Off, "2026-10-16T12:00:00+02:00"));

    // macOS applies the custom hours at once, so Night Shift goes off.
    let effects = staged.report(reported(false, custom_hours())).effects;

    assert_eq!(
        effects,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-16T22:00:00+02:00").into()
        }]
    );
    assert_eq!(resettable(&staged), Vec::new());
}

/// Just after login at 21:00, with Night Shift on by sunset to sunrise and no sun times yet.
fn before_the_sun_times() -> Scenario {
    Scenario::at(at("2026-10-16T21:00:00+02:00")).then(reported(true, Schedule::SunsetToSunrise))
}

#[test]
fn a_snooze_adopted_before_the_sun_times_are_known_ends_at_the_turn_they_bring() {
    let staged = before_the_sun_times().config(FIGMA_OFF).stage().unwrap();
    activate(&staged, "com.figma.Desktop");
    echo_on(&staged, false, Schedule::SunsetToSunrise);
    staged.report(written(
        true,
        Schedule::SunsetToSunrise,
        "2026-10-16T21:00:00+02:00",
    ));
    assert_eq!(
        resettable(&staged),
        vec![
            adopted(figma_app(), OnOff::On, RuleEnd::NextTurn),
            adopted(Place::Everywhere, OnOff::On, RuleEnd::NextTurn),
        ]
    );

    report_zurich_sun(&staged);

    let sunrise = turns_at("2026-10-17T05:52:14Z");
    assert_eq!(
        resettable(&staged),
        vec![
            adopted(figma_app(), OnOff::On, sunrise),
            adopted(Place::Everywhere, OnOff::On, sunrise),
        ]
    );
    activate(&staged, "com.apple.mail");
    staged.set_now(at("2026-10-17T12:00:00+02:00"));
    let by_day = staged
        .report(reported(false, Schedule::SunsetToSunrise))
        .effects;
    assert!(!by_day.contains(&switched(true)), "{by_day:?}");
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn a_change_made_before_the_sun_times_are_known_stays_as_they_arrive() {
    let staged = before_the_sun_times().stage().unwrap();

    let adoption = staged
        .report(written(
            false,
            Schedule::SunsetToSunrise,
            "2026-10-16T21:00:00+02:00",
        ))
        .effects;
    let as_they_arrive = staged.report(zurich_sun()).effects;

    assert_eq!(
        adoption,
        vec![Effect::Adopted {
            place: Place::Everywhere,
            snoozed: None,
            state: OnOff::Off,
            end: RuleEnd::NextTurn,
        }]
    );
    assert_eq!(
        as_they_arrive,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-17T05:52:14Z").into()
        }]
    );
    let until_sunset = vec![adopted(
        Place::Everywhere,
        OnOff::Off,
        turns_at("2026-10-17T16:29:41Z"),
    )];
    assert_eq!(resettable(&staged), until_sunset);
    assert_eq!(resettable(&staged.restart()), until_sunset);
    staged.set_now(at("2026-10-17T16:29:41Z"));
    staged.report(Fact::TimerFired);
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn a_write_from_before_the_last_sunset_is_no_change_once_the_sun_times_arrive() {
    // Off since the night before, which macOS hasn't turned on for the night yet.
    let staged = Scenario::at(at("2026-10-16T21:00:00+02:00"))
        .stage()
        .unwrap();
    staged.report(written(
        false,
        Schedule::SunsetToSunrise,
        "2026-10-15T23:00:00+02:00",
    ));

    let effects = staged.report(zurich_sun()).effects;

    assert_eq!(resettable(&staged), Vec::new());
    assert!(!effects.contains(&switched(true)), "{effects:?}");
}

#[test]
fn flipping_back_from_outside_takes_off_both_linked_rules() {
    let staged = noon().config(FIGMA_OFF).stage().unwrap();
    staged.report(reported(false, custom_hours()));
    activate(&staged, "com.figma.Desktop");

    let outcome = staged.report(written(true, custom_hours(), "2026-10-16T12:00:00+02:00"));

    assert_eq!(
        outcome,
        Outcome {
            cause: Cause::Fact,
            effects: vec![Effect::Adopted {
                place: figma_app(),
                snoozed: Some(figma()),
                state: OnOff::On,
                end: turns_at("2026-10-17T07:00:00+02:00"),
            }],
            reply: None,
        }
    );
    let morning = turns_at("2026-10-17T07:00:00+02:00");
    assert_eq!(
        resettable(&staged),
        vec![
            adopted(figma_app(), OnOff::On, morning),
            adopted(Place::Everywhere, OnOff::On, morning),
        ]
    );

    staged.report(written(false, custom_hours(), "2026-10-16T12:00:30+02:00"));

    assert_eq!(resettable(&staged), Vec::new());
    assert_eq!(activate(&staged, "com.apple.mail"), Vec::new());
}

#[test]
fn a_rule_set_over_a_linked_one_leaves_its_partner_unlinked() {
    let staged = noon().config(FIGMA_OFF).stage().unwrap();
    report(&staged, false);
    activate(&staged, "com.figma.Desktop");
    staged.report(written(true, custom_hours(), "2026-10-16T12:00:00+02:00"));

    send(
        &staged,
        set(figma_app(), OnOff::Off, Lasting::UntilScheduleTurns),
    );

    let everywheres = adopted(
        Place::Everywhere,
        OnOff::On,
        turns_at("2026-10-17T07:00:00+02:00"),
    );
    assert_eq!(
        resettable(&staged),
        vec![
            yours(
                figma_app(),
                OnOff::Off,
                until_turn("2026-10-16T22:00:00+02:00")
            ),
            everywheres.clone(),
        ]
    );
    send(&staged, Command::Reset(figma_app()));
    assert_eq!(resettable(&staged), vec![everywheres]);
}

/// Starts at 23:00 with Night Shift on by the custom hours, then turns it off for an hour.
fn disabled() -> Staged {
    let staged = on_by_the_schedule().stage().unwrap();
    send(&staged, set(Place::Everywhere, OnOff::Off, minutes(60)));
    echo(&staged, false);
    staged
}

#[test]
fn while_another_user_is_active_nightcap_writes_nothing() {
    let staged = disabled();
    staged.report(Fact::SessionChanged { active: false });

    staged.set_now(at("2026-10-17T00:00:00+02:00"));

    assert_eq!(
        staged.report(Fact::TimerFired).effects,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-17T07:00:00+02:00").into()
        }]
    );
}

#[test]
fn status_callbacks_while_another_user_is_active_are_ignored() {
    let staged = forced();
    staged.report(Fact::SessionChanged { active: false });

    let effects = staged.report(reported(true, custom_hours())).effects;

    assert_eq!(effects, Vec::new());
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn returning_to_the_session_puts_night_shift_where_nightcap_wants_it() {
    let staged = disabled();
    staged.report(Fact::SessionChanged { active: false });
    staged.set_now(at("2026-10-17T00:00:00+02:00"));
    staged.report(Fact::TimerFired);

    assert_eq!(
        staged.report(Fact::SessionChanged { active: true }).effects,
        Vec::new()
    );
    // The shell's fresh read: still off, as the rule until a time left it.
    let effects = staged
        .report(written(false, custom_hours(), "2026-10-16T23:00:00+02:00"))
        .effects;

    assert_eq!(effects, vec![switched(true)]);
    assert_eq!(resettable(&staged), Vec::new());
}
