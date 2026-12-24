#![cfg(debug_assertions)]
//! Whose write each status report shows, and Nightcap's own writes that no report shows: made
//! again, and a problem once macOS isn't responding (ADR-0004).

#![expect(
    clippy::unwrap_used,
    reason = "clippy.toml lets tests unwrap, but not the helpers beside them"
)]

mod common;

use nightcap_core::{Effect, Fact, Staged};
use nightcap_protocol::{
    CheckDetail, CheckKind, CheckState, Command, NightShiftDetail, OnOff, Place, Rule,
};

use common::{
    FIGMA_OFF, activate, adopted, at, custom_hours, done, echo, figma_app, found, landing,
    on_by_the_schedule, report, reported, resettable, send, switched, turns_at, written,
};

/// At 23:00:00 with Night Shift on by the custom hours, Figma, which a config rule keeps off, came
/// to the front, and Nightcap wrote Night Shift off, which no report shows yet.
fn turning_off() -> Staged {
    let staged = on_by_the_schedule().config(FIGMA_OFF).stage().unwrap();
    assert_eq!(
        activate(&staged, "com.figma.Desktop"),
        vec![switched(false)]
    );
    staged
}

/// As `turning_off`, then Mail came to the front, where Night Shift should be on: a report of it
/// off is an outside change unless it shows Nightcap's own write.
fn turning_off_then_in_mail() -> Staged {
    let staged = turning_off();
    assert_eq!(activate(&staged, "com.apple.mail"), Vec::new());
    staged
}

/// Night Shift marked as written at `instant`, read then.
fn read_at(staged: &Staged, enabled: bool, instant: &str) -> Vec<Effect> {
    staged.set_now(at(instant));
    done(staged.report(written(enabled, custom_hours(), instant)))
}

/// Everywhere off until the schedule turns Night Shift on, which an outside change sets.
fn off_everywhere() -> Vec<Rule> {
    vec![adopted(
        Place::Everywhere,
        OnOff::Off,
        turns_at("2026-10-17T22:00:00+02:00"),
    )]
}

/// Has the shell answer the wakeup at `instant` with Night Shift as it was.
fn wake_at(staged: &Staged, instant: &str) -> Vec<Effect> {
    staged.set_now(at(instant));
    let mut effects = report(staged, true);
    effects.extend(done(staged.report(Fact::TimerFired)));
    effects
}

fn wakeup(instant: &str) -> Effect {
    Effect::ScheduleWakeup {
        at: at(instant).into(),
    }
}

/// Every write until 23:00:15 goes unshown, the last made then.
fn not_responding() -> Staged {
    let staged = turning_off();
    for instant in [
        "2026-10-16T23:00:05+02:00",
        "2026-10-16T23:00:10+02:00",
        "2026-10-16T23:00:15+02:00",
    ] {
        assert_eq!(found_night_shift(&staged), NightShiftDetail::Available);
        assert_eq!(wake_at(&staged, instant), vec![switched(false)]);
    }
    staged
}

fn found_night_shift(staged: &Staged) -> NightShiftDetail {
    let Some((CheckDetail::NightShift(detail), _)) = found(staged, CheckKind::NightShift) else {
        unreachable!("the check of Night Shift is always there")
    };
    detail
}

#[test]
fn only_a_new_mark_is_an_outside_change() {
    let staged = on_by_the_schedule().stage().unwrap();
    let change = "2026-10-16T23:00:01+02:00";

    assert_eq!(report(&staged, false), Vec::new());
    assert_eq!(resettable(&staged), Vec::new());
    read_at(&staged, false, change);
    assert_eq!(resettable(&staged), off_everywhere());
    send(&staged, Command::Reset(Place::Everywhere));
    staged.report(written(false, custom_hours(), change));

    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn nightcaps_write_is_the_first_new_mark_that_shows_what_it_wrote() {
    let staged = turning_off_then_in_mail();
    let landed = "2026-10-16T23:00:00.005+02:00";

    // CoreBrightness can call back before the write lands, and several times once it does.
    assert_eq!(report(&staged, true), Vec::new());
    assert_eq!(read_at(&staged, false, landed), vec![switched(true)]);
    assert_eq!(read_at(&staged, false, landed), Vec::new());

    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn a_new_mark_that_shows_otherwise_is_an_outside_change_and_so_is_the_next() {
    let staged = turning_off();

    read_at(&staged, true, "2026-10-16T23:00:01+02:00");
    assert_eq!(
        resettable(&staged),
        vec![adopted(
            figma_app(),
            OnOff::On,
            turns_at("2026-10-17T07:00:00+02:00")
        )]
    );
    let effects = read_at(&staged, false, "2026-10-16T23:00:02+02:00");

    assert_eq!(effects, Vec::new());
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn a_write_is_made_once_while_its_on_its_way_and_not_at_all_where_night_shift_is_already_so() {
    let staged = on_by_the_schedule().config(FIGMA_OFF).stage().unwrap();
    assert_eq!(activate(&staged, "com.apple.mail"), Vec::new());

    assert_eq!(
        activate(&staged, "com.figma.Desktop"),
        vec![switched(false)]
    );
    assert_eq!(activate(&staged, "com.apple.mail"), Vec::new());
    assert_eq!(activate(&staged, "com.figma.Desktop"), Vec::new());
    assert_eq!(done(staged.report(Fact::Woke)), Vec::new());

    assert_eq!(echo(&staged, false), Vec::new());
    assert_eq!(activate(&staged, "com.apple.mail"), vec![switched(true)]);
}

#[test]
fn a_write_no_report_shows_is_read_for_then_made_again_every_five_seconds() {
    let staged = on_by_the_schedule().config(FIGMA_OFF).stage().unwrap();
    let in_figma = staged.report(common::activate_event("com.figma.Desktop"));
    assert_eq!(
        in_figma.effects,
        vec![switched(false), wakeup("2026-10-16T23:00:05+02:00")]
    );

    assert_eq!(wake_at(&staged, "2026-10-16T23:00:04.9+02:00"), Vec::new());
    assert_eq!(
        wake_at(&staged, "2026-10-16T23:00:05+02:00"),
        vec![switched(false)]
    );
    assert_eq!(wake_at(&staged, "2026-10-16T23:00:09.9+02:00"), Vec::new());
    assert_eq!(
        wake_at(&staged, "2026-10-16T23:00:10+02:00"),
        vec![switched(false)]
    );
}

#[test]
fn a_write_whose_callback_is_lost_is_shown_by_the_read_and_not_made_again() {
    let staged = turning_off();
    let landed = "2026-10-16T23:00:00.005+02:00";
    staged.drop_next(1);
    staged.report(written(false, custom_hours(), landed));

    staged.set_now(at("2026-10-16T23:00:05+02:00"));
    let effects = staged
        .report(written(false, custom_hours(), landed))
        .effects;

    assert_eq!(effects, vec![wakeup("2026-10-17T07:00:00+02:00")]);
}

#[test]
fn a_write_whose_mark_the_schedule_cleared_is_made_again() {
    let staged = turning_off();
    staged.set_now(at("2026-10-16T23:00:01+02:00"));
    assert_eq!(report(&staged, true), Vec::new());

    assert_eq!(
        wake_at(&staged, "2026-10-16T23:00:05+02:00"),
        vec![switched(false)]
    );
}

#[test]
fn a_write_that_lands_late_is_still_nightcaps_and_so_is_the_one_made_again() {
    let staged = turning_off();
    wake_at(&staged, "2026-10-16T23:00:05+02:00");
    activate(&staged, "com.apple.mail");

    assert_eq!(
        read_at(&staged, false, "2026-10-16T23:00:06+02:00"),
        vec![switched(true)]
    );
    read_at(&staged, false, "2026-10-16T23:00:07+02:00");
    assert_eq!(resettable(&staged), Vec::new());

    read_at(&staged, false, "2026-10-16T23:00:08+02:00");
    assert_eq!(resettable(&staged), off_everywhere());
}

#[test]
fn a_report_can_show_two_writes_at_once() {
    let config =
        "[rules.off]\napp = [\"com.figma.Desktop\"]\n[rules.on]\napp = [\"com.apple.iBooksX\"]\n";
    let staged = on_by_the_schedule().config(config).stage().unwrap();
    activate(&staged, "com.figma.Desktop");
    // The schedule clears the mark of the first before it's read.
    report(&staged, false);
    assert_eq!(activate(&staged, "com.apple.iBooksX"), vec![switched(true)]);

    // The marks trail their calls, so the second write's can be from well after it.
    read_at(&staged, true, "2026-10-16T23:00:00.005+02:00");
    assert_eq!(resettable(&staged), Vec::new());
    read_at(&staged, false, "2026-10-16T23:00:01+02:00");

    let evening = turns_at("2026-10-17T22:00:00+02:00");
    assert_eq!(
        resettable(&staged),
        vec![
            adopted(Place::from(common::books()), OnOff::Off, evening),
            adopted(Place::Everywhere, OnOff::Off, evening),
        ]
    );
}

#[test]
fn while_night_shift_cant_be_read_an_unshown_write_has_it_read_every_five_seconds_for_thirty() {
    let staged = turning_off();
    let unread_at = |instant| {
        staged.set_now(at(instant));
        staged.report(Fact::StatusUnavailable);
        staged.report(Fact::TimerFired).effects
    };

    assert_eq!(
        unread_at("2026-10-16T23:00:05+02:00"),
        vec![wakeup("2026-10-16T23:00:10+02:00")]
    );
    assert_eq!(
        unread_at("2026-10-16T23:00:29+02:00"),
        vec![wakeup("2026-10-16T23:00:30+02:00")]
    );
    assert_eq!(
        unread_at("2026-10-16T23:00:30+02:00"),
        vec![wakeup("2026-10-16T23:01:00+02:00")]
    );
}

#[test]
fn a_write_long_unshown_does_not_claim_the_users_own_switch() {
    let staged = turning_off_then_in_mail();

    read_at(&staged, false, "2026-10-16T23:00:30+02:00");

    assert_eq!(resettable(&staged), off_everywhere());
}

#[test]
fn a_write_that_landed_is_nightcaps_however_late_a_report_shows_it() {
    let staged = on_by_the_schedule().stage().unwrap();
    assert_eq!(send(&staged, Command::Off).0, vec![switched(false)]);
    staged.hold();
    staged.report(landing(&staged, false, custom_hours()));
    assert_eq!(send(&staged, Command::On).0, Vec::new());

    staged.set_now(at("2026-10-16T23:10:00+02:00"));
    let shown: Vec<_> = staged.deliver_held().into_iter().flat_map(done).collect();

    assert_eq!(shown, vec![switched(true)]);
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn a_change_from_before_nightcaps_write_is_an_outside_change() {
    // The user switched Night Shift off just before Figma came to the front, unreported.
    let staged = turning_off_then_in_mail();

    staged.report(written(
        false,
        custom_hours(),
        "2026-10-16T22:59:59.9+02:00",
    ));

    assert_eq!(resettable(&staged), off_everywhere());

    // Nightcap's own write can still land after it.
    assert_eq!(send(&staged, Command::On).0, vec![switched(true)]);
    echo(&staged, false);
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn time_asleep_doesnt_count_against_a_write() {
    let staged = turning_off_then_in_mail();
    staged.jump_to(at("2026-10-17T01:00:00+02:00"));

    let effects = read_at(&staged, false, "2026-10-17T01:00:01+02:00");

    assert_eq!(effects, vec![switched(true)]);
    assert_eq!(resettable(&staged), Vec::new());

    let unshown = turning_off();
    unshown.jump_to(at("2026-10-17T01:00:00+02:00"));
    assert_eq!(wake_at(&unshown, "2026-10-17T01:00:04+02:00"), Vec::new());
    assert_eq!(
        wake_at(&unshown, "2026-10-17T01:00:05+02:00"),
        vec![switched(false)]
    );
}

#[test]
fn a_write_is_nightcaps_whether_the_clock_is_set_back_before_it_lands_or_after() {
    for landed in [
        "2026-10-16T23:00:00.005+02:00",
        "2026-10-16T22:30:00.005+02:00",
    ] {
        let staged = turning_off_then_in_mail();
        staged.jump_to(at("2026-10-16T22:30:00+02:00"));
        staged.set_now(at("2026-10-16T22:30:01+02:00"));

        let effects = done(staged.report(written(false, custom_hours(), landed)));

        assert_eq!(effects, vec![switched(true)], "{landed}");
        assert_eq!(resettable(&staged), Vec::new(), "{landed}");
    }
}

#[test]
fn an_unshown_write_is_read_for_on_time_after_the_clock_is_set_back() {
    let staged = turning_off();
    staged.jump_to(at("2026-10-16T22:30:00+02:00"));

    assert_eq!(
        staged.report(Fact::TimerFired).effects,
        vec![wakeup("2026-10-16T22:30:05+02:00")]
    );
    assert_eq!(
        wake_at(&staged, "2026-10-16T22:30:05+02:00"),
        vec![switched(false)]
    );
}

#[test]
fn an_unshown_write_has_nothing_read_while_another_user_is_in_front() {
    let staged = turning_off();

    let away = staged.report(Fact::SessionChanged { active: false });

    assert_eq!(away.effects, vec![wakeup("2026-10-17T07:00:00+02:00")]);
}

#[test]
fn macos_that_shows_none_of_four_writes_isnt_responding_and_is_tried_ever_less_often() {
    let staged = not_responding();
    assert_eq!(
        found(&staged, CheckKind::NightShift),
        Some((
            CheckDetail::NightShift(NightShiftDetail::NotResponding),
            CheckState::Broken
        ))
    );
    assert_eq!(wake_at(&staged, "2026-10-16T23:00:20+02:00"), Vec::new());
    assert_eq!(wake_at(&staged, "2026-10-16T23:01:14+02:00"), Vec::new());

    let mut next = at("2026-10-16T23:01:15+02:00");
    for pause in [&[60; 9][..], &[900; 3]].concat() {
        staged.set_now(next);
        assert_eq!(report(&staged, true), vec![switched(false)], "{next}");
        let later = next + jiff::SignedDuration::from_secs(pause);
        assert_eq!(
            staged.report(Fact::TimerFired).effects,
            vec![Effect::ScheduleWakeup { at: later.into() }]
        );
        next = later;
    }
    assert_eq!(found_night_shift(&staged), NightShiftDetail::NotResponding);
}

#[test]
fn macos_responds_again_with_the_next_write_a_report_shows_or_outside_change() {
    for (enabled, rules) in [
        (false, Vec::new()),
        (
            true,
            vec![adopted(
                figma_app(),
                OnOff::On,
                turns_at("2026-10-17T07:00:00+02:00"),
            )],
        ),
    ] {
        let staged = not_responding();
        // The schedule's own switch shows no write.
        staged.report(reported(false, custom_hours()));
        assert_eq!(found_night_shift(&staged), NightShiftDetail::NotResponding);

        read_at(&staged, enabled, "2026-10-16T23:00:16+02:00");

        assert_eq!(found_night_shift(&staged), NightShiftDetail::Available);
        assert_eq!(resettable(&staged), rules);
    }
}

#[test]
fn while_macos_isnt_responding_a_command_or_quitting_tries_at_once() {
    let asked = not_responding();
    asked.set_now(at("2026-10-16T23:00:19+02:00"));
    assert_eq!(send(&asked, Command::Off).0, Vec::new());
    asked.set_now(at("2026-10-16T23:00:20+02:00"));
    assert_eq!(activate(&asked, "com.figma.Desktop"), Vec::new());
    assert_eq!(send(&asked, Command::Off).0, vec![switched(false)]);

    let quitting = not_responding();
    send(&quitting, Command::Off);
    quitting.set_now(at("2026-10-16T23:00:25+02:00"));
    assert_eq!(quitting.stop().effects, vec![switched(false)]);
}
