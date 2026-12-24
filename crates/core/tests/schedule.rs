#![cfg(debug_assertions)]
//! Following the schedule: its transitions, the wakeups for them, the sun times (ADR-0004), and
//! its fades (ADR-0021).

mod common;

use std::time::Duration;

use jiff::Timestamp;
use nightcap_core::{Effect, Fact, Scenario, Staged, TintPoint};
use nightcap_protocol::{Lasting, NightShift, OnOff, Place, Schedule, TimeOfDay};

use common::{
    activate, at, custom_hours, done, echo, forced_at, landing, minutes, off_by_the_schedule,
    on_by_the_schedule, report_zurich_sun, reported, resettable, send, set, switched, until_turn,
    written, yours, zurich_sun,
};

#[test]
fn custom_hours_the_shell_reports_out_of_range_leave_the_schedule_unknown() {
    let staged = on_by_the_schedule().stage().unwrap();
    let hours = Schedule::Custom {
        from: TimeOfDay {
            hour: 25,
            minute: 0,
        },
        to: TimeOfDay {
            hour: 7,
            minute: 60,
        },
    };

    staged.report(reported(true, hours));
    staged.set_now(at("2026-10-17T07:30:00+02:00"));
    staged.report(Fact::TimerFired);

    assert_eq!(staged.core().snapshot().night_shift().state, NightShift::On);
    assert_eq!(staged.core().snapshot().night_shift().schedule, None);
    assert_eq!(
        staged.core().snapshot().night_shift().next_transition(),
        None
    );
    assert_eq!(
        staged.core().snapshot().front().decision.reasons,
        Vec::new()
    );
}

#[test]
fn the_core_asks_to_be_woken_at_the_next_schedule_transition() {
    let staged = Scenario::at(at("2026-10-16T20:00:00+02:00"))
        .stage()
        .unwrap();

    let effects = staged.report(reported(false, custom_hours())).effects;

    assert_eq!(
        effects,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-16T22:00:00+02:00").into()
        }]
    );
}

#[test]
fn a_timer_that_fires_before_its_transition_is_set_again() {
    let staged = off_by_the_schedule().stage().unwrap();

    staged.set_now(at("2026-10-16T21:59:59+02:00"));

    assert_eq!(
        staged.report(Fact::TimerFired).effects,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-16T22:00:00+02:00").into()
        }]
    );
}

#[test]
fn a_rule_ends_on_time_after_the_clock_goes_back() {
    let staged = on_by_the_schedule().stage().unwrap();
    // The Mac's clock is set back from 23:00 to 22:10, then Night Shift is switched off for 30
    // minutes.
    staged.set_now(at("2026-10-16T22:10:00+02:00"));
    send(&staged, set(Place::Everywhere, OnOff::Off, minutes(30)));
    echo(&staged, false);

    staged.set_now(at("2026-10-16T22:41:00+02:00"));

    assert_eq!(done(staged.report(Fact::TimerFired)), vec![switched(true)]);
    assert_eq!(
        staged
            .report(landing(&staged, true, custom_hours()))
            .effects,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-17T07:00:00+02:00").into()
        }]
    );
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn a_transition_only_the_schedule_decides_is_left_to_macos() {
    let staged = off_by_the_schedule().stage().unwrap();

    staged.set_now(at("2026-10-16T22:00:01+02:00"));
    let at_the_transition = staged.report(Fact::TimerFired).effects;
    let once_macos_performs_it = staged.report(reported(true, custom_hours())).effects;

    assert_eq!(
        at_the_transition,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-17T07:00:00+02:00").into()
        }]
    );
    assert_eq!(once_macos_performs_it, Vec::new());
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn a_transition_missed_asleep_is_left_to_macos_however_late() {
    let staged = off_by_the_schedule().stage().unwrap();

    staged.set_now(at("2026-10-16T23:00:00+02:00"));
    let on_waking = staged.report(Fact::Woke).effects;

    assert_eq!(
        on_waking,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-17T07:00:00+02:00").into()
        }]
    );
}

#[test]
fn a_rule_ending_at_a_transition_leaves_the_transition_to_macos() {
    let staged = on_by_the_schedule().stage().unwrap();
    // Off from Control Center: a rule until the schedule turns Night Shift back on.
    staged.report(written(false, custom_hours(), "2026-10-16T23:00:30+02:00"));

    staged.set_now(at("2026-10-17T22:00:01+02:00"));
    let at_the_transition = staged.report(Fact::TimerFired).effects;

    assert_eq!(
        at_the_transition,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-18T07:00:00+02:00").into()
        }]
    );
    assert_eq!(resettable(&staged), Vec::new());
}

/// Figma, which a config rule keeps off, came to the front at `instant` in Zurich with Night
/// Shift on by `schedule`, and Nightcap's write landed.
fn in_figma(instant: &str, schedule: Schedule) -> Staged {
    forced_at(Scenario::at(at(instant)).then(zurich_sun()), schedule)
}

/// Each point of a fade, as the instant it passes and its tint.
fn fade(points: &[(&str, u8)]) -> Vec<TintPoint> {
    points
        .iter()
        .map(|&(instant, tint)| TintPoint {
            at: at(instant),
            tint,
        })
        .collect()
}

#[test]
fn night_shift_given_back_during_the_schedules_fade_in_carries_on_the_fade() {
    let staged = in_figma("2026-10-16T22:01:00+02:00", custom_hours());

    let effects = activate(&staged, "com.apple.Terminal");

    assert_eq!(
        effects,
        vec![Effect::SetNightShift {
            enabled: true,
            tint: Some(fade(&[
                ("2026-10-16T22:00:00+02:00", 0),
                ("2026-10-16T22:02:00+02:00", 100)
            ])),
        }]
    );
}

#[test]
fn sunset_to_sunrise_fades_in_over_the_half_hour_after_sunset() {
    let staged = in_figma("2026-10-16T16:41:32Z", Schedule::SunsetToSunrise);

    let effects = activate(&staged, "com.apple.Terminal");

    assert_eq!(
        effects,
        vec![Effect::SetNightShift {
            enabled: true,
            tint: Some(fade(&[
                ("2026-10-16T16:31:32Z", 0),
                ("2026-10-16T17:01:32Z", 100)
            ])),
        }]
    );
}

#[test]
fn night_shift_given_back_during_the_schedules_fade_out_fades_out_with_it() {
    let staged = in_figma("2026-10-17T06:59:00+02:00", custom_hours());

    let effects = activate(&staged, "com.apple.Terminal");

    assert_eq!(
        effects,
        vec![Effect::SetNightShift {
            enabled: true,
            tint: Some(fade(&[
                ("2026-10-17T06:58:00+02:00", 100),
                ("2026-10-17T07:00:00+02:00", 0)
            ])),
        }]
    );
}

#[test]
fn night_shift_given_back_between_the_schedules_fades_switches_as_any_write() {
    let staged = in_figma("2026-10-16T23:00:00+02:00", custom_hours());

    let effects = activate(&staged, "com.apple.Terminal");

    assert_eq!(effects, vec![switched(true)]);
}

#[test]
fn a_time_zone_change_moves_the_custom_hours() {
    let staged = off_by_the_schedule().stage().unwrap();

    let effects = staged
        .report(Fact::TimeZoneChanged {
            iana_id: "Europe/London".to_owned(),
        })
        .effects;

    assert_eq!(
        effects,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-16T22:00:00+01:00").into()
        }]
    );
}

#[test]
fn a_rule_until_the_schedule_turns_follows_a_time_zone_change() {
    let staged = on_by_the_schedule().stage().unwrap();
    send(
        &staged,
        set(Place::Everywhere, OnOff::On, Lasting::UntilScheduleTurns),
    );

    staged.report(Fact::TimeZoneChanged {
        iana_id: "America/New_York".to_owned(),
    });

    let morning = "2026-10-17T07:00:00-04:00";
    assert_eq!(
        resettable(&staged),
        vec![yours(Place::Everywhere, OnOff::On, until_turn(morning))]
    );
    assert_eq!(
        staged.core().snapshot().night_shift().next_off,
        Some(at(morning))
    );
    staged.set_now(at("2026-10-17T07:30:00+02:00"));
    staged.report(Fact::TimerFired);
    assert_eq!(resettable(&staged).len(), 1);
    staged.set_now(at(morning));
    staged.report(Fact::TimerFired);
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn sunset_to_sunrise_follows_the_reported_sun_times() {
    let staged = Scenario::at(at("2026-10-16T01:40:00+02:00"))
        .stage()
        .unwrap();

    report_zurich_sun(&staged);
    let effects = staged
        .report(reported(true, Schedule::SunsetToSunrise))
        .effects;

    assert_eq!(
        effects,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-16T05:50:47Z").into()
        }]
    );
    assert_eq!(
        staged.core().snapshot().night_shift().scheduled,
        Some(OnOff::On)
    );
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn sun_times_the_shell_reports_out_of_range_count_as_none() {
    let staged = Scenario::at(at("2026-10-16T01:40:00+02:00"))
        .stage()
        .unwrap();
    report_zurich_sun(&staged);
    staged.report(reported(true, Schedule::SunsetToSunrise));

    let past_jiff = std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(400_000_000_000);
    staged.report(Fact::SunTimesChanged {
        sunrises: vec![past_jiff],
        sunsets: Vec::new(),
    });

    assert_eq!(staged.core().snapshot().night_shift().scheduled, None);
    assert_eq!(
        staged.core().snapshot().night_shift().next_transition(),
        None
    );
}

#[test]
fn until_corebrightness_has_the_sun_times_the_shell_reads_them_again_each_minute() {
    let staged = Scenario::at(at("2026-10-16T01:40:20+02:00"))
        .stage()
        .unwrap();

    let effects = staged
        .report(reported(true, Schedule::SunsetToSunrise))
        .effects;
    assert_eq!(
        effects,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-16T01:41:00+02:00").into()
        }]
    );
    staged.set_now(at("2026-10-16T01:40:50+02:00"));
    assert_eq!(staged.report(Fact::Woke).effects, Vec::new());

    staged.set_now(at("2026-10-16T01:41:00+02:00"));
    assert_eq!(
        staged.report(Fact::TimerFired).effects,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-16T01:42:00+02:00").into()
        }]
    );

    staged.set_now(at("2026-10-16T01:42:00+02:00"));
    report_zurich_sun(&staged);
    assert_eq!(
        staged.report(Fact::TimerFired).effects,
        vec![Effect::ScheduleWakeup {
            at: at("2026-10-16T05:50:47Z").into()
        }]
    );
    assert_eq!(
        staged.core().snapshot().night_shift().scheduled,
        Some(OnOff::On)
    );
}

#[test]
fn a_mac_that_never_has_the_sun_times_is_woken_for_them_each_quarter_of_an_hour() {
    let staged = Scenario::at(at("2026-10-16T01:40:00+02:00"))
        .stage()
        .unwrap();
    staged.report(reported(true, Schedule::SunsetToSunrise));
    let mut wakeups = 0;
    let mut next = at("2026-10-16T01:41:00+02:00");

    while next < at("2026-10-17T01:40:00+02:00") {
        staged.set_now(next);
        wakeups += 1;
        let effects = staged.report(Fact::TimerFired).effects;
        let [Effect::ScheduleWakeup { at }] = effects.as_slice() else {
            panic!("expected the next wakeup, got {effects:?}");
        };
        next = Timestamp::try_from(*at).unwrap();
    }

    // Ten by the minute, until 01:50, then 02:00 and each quarter of an hour until 01:30.
    assert_eq!(wakeups, 10 + 95);
}

#[test]
fn turning_the_schedule_off_cancels_the_wakeup() {
    let staged = off_by_the_schedule().stage().unwrap();

    let effects = staged.report(reported(false, Schedule::Off)).effects;

    assert_eq!(effects, vec![Effect::CancelWakeup]);
    assert_eq!(
        staged.core().snapshot().night_shift().scheduled,
        Some(OnOff::Off)
    );
    assert_eq!(
        staged.core().snapshot().night_shift().next_transition(),
        None
    );
}
