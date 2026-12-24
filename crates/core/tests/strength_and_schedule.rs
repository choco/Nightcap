#![cfg(debug_assertions)]
//! Night Shift's strength and schedule, which Nightcap writes only on a command or from the config
//! (ADR-0014).

#![expect(
    clippy::unwrap_used,
    reason = "clippy.toml lets tests unwrap, but not the helpers beside them"
)]

mod common;

use nightcap_core::{Effect, Fact, Scenario, Staged, SwitchedBy};
use nightcap_protocol::{Command, Done, Payload, Refusal, Response, Schedule, TimeOfDay};

use common::{
    at, custom_hours, launch, noon, on_by_the_schedule, refusal, report_night_shift, reported,
    resettable, send,
};

/// Night Shift reported off with no schedule, at a strength of 60.
fn at_strength_60() -> Staged {
    noon()
        .then(reported(false, Schedule::Off))
        .then(Fact::StrengthChanged { value: 60 })
        .stage()
        .unwrap()
}

/// At noon, with a config that sets both of Night Shift's values.
fn config_sets_both() -> Scenario {
    noon().config("[night_shift]\nstrength = 40\nschedule = \"22:00-07:00\"\n")
}

fn strength_reported(staged: &Staged, value: u8) -> Vec<Effect> {
    staged.report(Fact::StrengthChanged { value }).effects
}

fn schedule_reported(staged: &Staged, schedule: Schedule) -> Vec<Effect> {
    staged.report(reported(false, schedule)).effects
}

fn strength_set(value: u8) -> Effect {
    Effect::SetStrength {
        value,
        commit: true,
    }
}

fn schedule_set(schedule: Schedule) -> Effect {
    Effect::SetSchedule { schedule }
}

#[test]
fn strength_sets_it_and_answers_with_the_decision() {
    let staged = at_strength_60();
    let decision = staged.core().snapshot().front().decision;

    let (effects, response) = send(&staged, Command::Strength(40));

    assert_eq!(
        effects,
        vec![Effect::SetStrength {
            value: 40,
            commit: true
        }]
    );
    assert_eq!(
        response,
        Response::Ok(Payload::Done(Done::Decision(decision)))
    );
}

#[test]
fn previewing_a_strength_writes_it_without_saving_it() {
    let staged = at_strength_60();

    let (effects, _) = send(&staged, Command::PreviewStrength(80));

    assert_eq!(
        effects,
        vec![Effect::SetStrength {
            value: 80,
            commit: false
        }]
    );
}

#[test]
fn strength_while_night_shift_is_unavailable_is_refused() {
    let staged = noon().stage().unwrap();

    let (effects, response) = send(&staged, Command::Strength(40));

    assert_eq!(effects, Vec::new());
    assert_eq!(refusal(response), Refusal::NightShiftUnavailable);
}

#[test]
fn strength_before_the_shell_could_read_it_is_refused() {
    let staged = noon().then(reported(false, Schedule::Off)).stage().unwrap();

    let (effects, response) = send(&staged, Command::PreviewStrength(40));

    assert_eq!(effects, Vec::new());
    assert_eq!(refusal(response), Refusal::StrengthUnavailable);
}

#[test]
fn a_strength_above_100_is_refused() {
    let staged = at_strength_60();

    let (effects, response) = send(&staged, Command::Strength(101));

    assert_eq!(effects, Vec::new());
    assert_eq!(
        refusal(response),
        Refusal::StrengthOutOfRange { strength: 101 }
    );
}

#[test]
fn set_schedule_writes_it_and_answers_with_the_decision() {
    let staged = at_strength_60();
    let decision = staged.core().snapshot().front().decision;

    let (effects, response) = send(&staged, Command::SetSchedule(custom_hours()));

    assert_eq!(
        effects,
        vec![Effect::SetSchedule {
            schedule: custom_hours()
        }]
    );
    assert_eq!(
        response,
        Response::Ok(Payload::Done(Done::Decision(decision)))
    );
}

#[test]
fn switching_the_schedule_off_while_night_shift_is_on_lets_it_go_off_with_it() {
    let staged = on_by_the_schedule().stage().unwrap();

    send(&staged, Command::SetSchedule(Schedule::Off));
    // macOS switches Night Shift off along with the schedule.
    let effects = staged.report(reported(false, Schedule::Off)).effects;

    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::SetNightShift { .. }))
    );
    assert_eq!(resettable(&staged), Vec::new());
}

#[test]
fn set_schedule_while_night_shift_is_unavailable_is_refused() {
    let staged = noon().stage().unwrap();

    let (effects, response) = send(&staged, Command::SetSchedule(Schedule::Off));

    assert_eq!(effects, Vec::new());
    assert_eq!(refusal(response), Refusal::NightShiftUnavailable);
}

#[test]
fn custom_hours_that_arent_times_of_day_are_refused() {
    let staged = at_strength_60();
    let hours = Schedule::Custom {
        from: TimeOfDay {
            hour: 24,
            minute: 0,
        },
        to: TimeOfDay { hour: 7, minute: 0 },
    };

    let (effects, response) = send(&staged, Command::SetSchedule(hours));

    assert_eq!(effects, Vec::new());
    assert_eq!(
        refusal(response),
        Refusal::NotATimeOfDay(TimeOfDay {
            hour: 24,
            minute: 0
        })
    );
}

#[test]
fn the_configs_night_shift_values_are_applied_at_launch() {
    let staged = noon()
        .config("[night_shift]\nstrength = 40\nschedule = \"sunset-to-sunrise\"\n")
        .stage()
        .unwrap();
    report_night_shift(&staged, Schedule::Off, 60);

    assert_eq!(
        launch(&staged).effects,
        vec![
            Effect::SetStrength {
                value: 40,
                commit: true
            },
            Effect::SetSchedule {
                schedule: Schedule::SunsetToSunrise
            },
        ]
    );
}

#[test]
fn the_configs_night_shift_values_apply_once_and_a_change_made_since_stays() {
    let staged = noon()
        .config("[night_shift]\nstrength = 40\nschedule = \"sunset-to-sunrise\"\n")
        .stage()
        .unwrap();
    report_night_shift(&staged, Schedule::Off, 60);
    launch(&staged);
    report_night_shift(&staged, Schedule::SunsetToSunrise, 40);

    // The user moved the strength in System Settings, then Nightcap started again.
    assert_eq!(strength_reported(&staged, 70), Vec::new());
    let staged = staged.restart_at(at("2026-10-16T12:05:00+02:00"));
    report_night_shift(&staged, Schedule::SunsetToSunrise, 70);

    assert_eq!(launch(&staged).effects, Vec::new());
}

#[test]
fn a_config_value_macos_refused_is_written_again_only_at_the_next_launch_or_reload() {
    let staged = config_sets_both().stage().unwrap();
    report_night_shift(&staged, Schedule::Off, 60);
    let both = vec![strength_set(40), schedule_set(custom_hours())];
    assert_eq!(launch(&staged).effects, both);

    // CoreBrightness refused both, so its reports show what it had.
    assert_eq!(schedule_reported(&staged, Schedule::Off), Vec::new());
    assert_eq!(strength_reported(&staged, 60), Vec::new());
    assert_eq!(staged.report(Fact::Woke).effects, Vec::new());

    assert_eq!(send(&staged, Command::Reload).0, both);
    let staged = staged.restart();
    report_night_shift(&staged, Schedule::Off, 60);
    assert_eq!(launch(&staged).effects, both);
}

#[test]
fn the_configs_values_are_applied_as_each_first_becomes_known_after_launch() {
    let staged = config_sets_both().stage().unwrap();
    assert_eq!(launch(&staged).effects, Vec::new());

    let effects = schedule_reported(&staged, Schedule::Off);
    assert!(
        effects.contains(&schedule_set(custom_hours())),
        "{effects:?}"
    );
    assert_eq!(strength_reported(&staged, 60), vec![strength_set(40)]);
}

#[test]
fn a_config_value_macos_already_has_counts_as_applied_without_a_write() {
    let staged = config_sets_both().stage().unwrap();
    report_night_shift(&staged, custom_hours(), 40);
    let effects = launch(&staged).effects;
    assert!(!effects.contains(&strength_set(40)), "{effects:?}");
    assert!(
        !effects.contains(&schedule_set(custom_hours())),
        "{effects:?}"
    );

    assert_eq!(strength_reported(&staged, 70), Vec::new());
    let staged = staged.restart();
    report_night_shift(&staged, custom_hours(), 70);
    assert_eq!(launch(&staged).effects, Vec::new());
}

#[test]
fn a_schedule_the_user_changes_once_the_configs_is_applied_stands() {
    let staged = config_sets_both().stage().unwrap();
    report_night_shift(&staged, Schedule::Off, 60);
    launch(&staged);
    report_night_shift(&staged, custom_hours(), 40);

    let effects = schedule_reported(&staged, Schedule::Off);
    assert!(
        !effects.contains(&schedule_set(custom_hours())),
        "{effects:?}"
    );
    assert_eq!(send(&staged, Command::Reload).0, Vec::new());
    let staged = staged.restart();
    report_night_shift(&staged, Schedule::Off, 40);
    assert_eq!(launch(&staged).effects, Vec::new());
}

#[test]
fn a_config_strength_that_reads_back_rounded_counts_as_applied() {
    let staged = config_sets_both().stage().unwrap();
    report_night_shift(&staged, custom_hours(), 60);
    launch(&staged);
    assert_eq!(strength_reported(&staged, 39), Vec::new());

    let staged = staged.restart();
    report_night_shift(&staged, custom_hours(), 70);

    assert_eq!(launch(&staged).effects, Vec::new());
}

#[test]
fn a_config_strength_one_from_the_macs_is_still_written() {
    let staged = config_sets_both().stage().unwrap();
    report_night_shift(&staged, custom_hours(), 41);

    let effects = launch(&staged).effects;

    assert!(effects.contains(&strength_set(40)), "{effects:?}");
}

#[test]
fn the_configs_sunset_to_sunrise_counts_as_applied_while_macos_has_it_set_aside() {
    let staged = noon()
        .config("[night_shift]\nschedule = \"sunset-to-sunrise\"\n")
        .then(reported(false, Schedule::Off))
        .stage()
        .unwrap();
    assert_eq!(
        launch(&staged).effects,
        vec![schedule_set(Schedule::SunsetToSunrise)]
    );
    // Location Services is off.
    staged.report(Fact::StatusChanged {
        enabled: false,
        schedule: Schedule::Off,
        sun_schedule_set_aside: true,
        written_at: None,
        switched_by: SwitchedBy::Schedule,
    });

    let staged = staged.restart();
    schedule_reported(&staged, Schedule::Off);

    assert_eq!(launch(&staged).effects, Vec::new());
}

#[test]
fn the_configs_values_wait_while_another_user_is_in_front() {
    let staged = config_sets_both().stage().unwrap();
    report_night_shift(&staged, Schedule::Off, 60);
    staged.report(Fact::SessionChanged { active: false });

    assert_eq!(launch(&staged).effects, Vec::new());
    staged.report(Fact::SessionChanged { active: true });

    assert_eq!(
        schedule_reported(&staged, Schedule::Off),
        vec![strength_set(40), schedule_set(custom_hours())]
    );
}

#[test]
fn a_launch_with_an_invalid_config_forgets_nothing_it_applied() {
    let staged = config_sets_both().stage().unwrap();
    report_night_shift(&staged, custom_hours(), 60);
    launch(&staged);
    strength_reported(&staged, 40);

    staged.write_config(Some("[night_shift\n"));
    let staged = staged.restart();
    report_night_shift(&staged, custom_hours(), 70);
    launch(&staged);
    staged.write_config(Some(
        "[night_shift]\nstrength = 40\nschedule = \"22:00-07:00\"\n",
    ));

    assert_eq!(send(&staged, Command::Reload).0, Vec::new());
}

#[test]
fn values_an_earlier_nightcap_recorded_as_applied_are_not_written_again() {
    let staged = Scenario {
        state: Some(
            r#"{
                "version": 2,
                "applied_from_config": {
                    "strength": 40,
                    "schedule": {"custom": {"from": {"hour": 22, "minute": 0}, "to": {"hour": 7, "minute": 0}}}
                }
            }"#
            .to_owned(),
        ),
        ..config_sets_both()
    }
    .stage()
    .unwrap();
    report_night_shift(&staged, Schedule::Off, 70);

    assert_eq!(launch(&staged).effects, Vec::new());
}

#[test]
fn the_config_answers_its_night_shift_values_beside_the_macs() {
    let staged = noon()
        .config("[night_shift]\nstrength = 40\nschedule = \"sunset-to-sunrise\"\n")
        .stage()
        .unwrap();
    report_night_shift(&staged, Schedule::Off, 60);

    assert_eq!(
        (
            staged.core().snapshot().night_shift().strength,
            staged.core().snapshot().config().strength
        ),
        (Some(60), Some(40))
    );
    assert_eq!(
        (
            staged.core().snapshot().night_shift().schedule,
            staged.core().snapshot().config().schedule
        ),
        (Some(Schedule::Off), Some(Schedule::SunsetToSunrise))
    );
}

#[test]
fn reloading_applies_only_the_night_shift_value_that_changed() {
    let staged = noon()
        .config("[night_shift]\nstrength = 40\nschedule = \"sunset-to-sunrise\"\n")
        .stage()
        .unwrap();
    report_night_shift(&staged, Schedule::Off, 60);
    launch(&staged);
    report_night_shift(&staged, Schedule::SunsetToSunrise, 40);

    staged.write_config(Some(
        "[night_shift]\nstrength = 50\nschedule = \"sunset-to-sunrise\"\n",
    ));
    let (effects, _) = send(&staged, Command::Reload);

    assert_eq!(
        effects,
        vec![Effect::SetStrength {
            value: 50,
            commit: true
        }]
    );
}

#[test]
fn a_night_shift_value_taken_out_of_the_config_stays_and_applies_again_when_put_back() {
    let staged = noon()
        .config("[night_shift]\nstrength = 40\n")
        .stage()
        .unwrap();
    report_night_shift(&staged, Schedule::Off, 60);
    launch(&staged);

    staged.write_config(Some(""));
    let (taken_out, _) = send(&staged, Command::Reload);
    staged.write_config(Some("[night_shift]\nstrength = 40\n"));
    let (put_back, _) = send(&staged, Command::Reload);

    assert_eq!(taken_out, Vec::new());
    assert_eq!(
        put_back,
        vec![Effect::SetStrength {
            value: 40,
            commit: true
        }]
    );
}

#[test]
fn a_night_shift_value_the_config_cant_have_makes_it_invalid() {
    let staged = noon().stage().unwrap();
    report_night_shift(&staged, Schedule::Off, 60);

    for night_shift in [
        "strength = 101",
        "schedule = \"dusk\"",
        "schedule = \"22:00-7am\"",
        "schedule = \"24:00-07:00\"",
    ] {
        staged.write_config(Some(format!("[night_shift]\n{night_shift}\n").as_str()));
        let (effects, response) = send(&staged, Command::Reload);
        assert_eq!(effects, Vec::new(), "{night_shift}");
        assert!(
            matches!(refusal(response), Refusal::InvalidConfig(_)),
            "{night_shift}"
        );
    }
}
