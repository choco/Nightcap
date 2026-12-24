#![cfg(debug_assertions)]
//! Website checking: watching the front browser's host for the domain rules (ADR-0009, ADR-0012).

mod common;

use nightcap_core::{Effect, Fact, Staged};
use nightcap_protocol::{
    Command, Lasting, OnOff, Place, Reason, Refusal, RuleIdentity, WebsiteChecking,
};

use common::{
    accessibility_granted, activate, activate_browser, add_rule, custom_hours, domain_rule, echo,
    late, minutes, noon, on_by_the_schedule, on_figma, refusal, report_host, reported, resettable,
    send, set, switched, until_turn, watch, with_figma_domain, yours,
};

/// Website checking is useless without Accessibility, so tests about it start granted.
fn grant_accessibility(staged: &Staged) {
    staged.report(accessibility_granted());
}

#[test]
fn a_domain_rule_turns_night_shift_off_on_its_site() {
    let staged = with_figma_domain().stage().unwrap();

    assert_eq!(
        activate_browser(&staged, "com.apple.Safari"),
        vec![watch("com.apple.Safari", 1)]
    );
    assert_eq!(
        report_host(&staged, 1, "www.figma.com"),
        vec![switched(false)]
    );

    assert!(staged.core().snapshot().front().watching);
    assert_eq!(
        staged.core().snapshot().front().host.as_deref(),
        Some("www.figma.com")
    );
    assert_eq!(
        staged.core().snapshot().front().decision.reasons,
        vec![Reason::Rule(domain_rule("figma.com"))]
    );
}

#[test]
fn a_host_from_an_older_watch_is_dropped() {
    let staged = with_figma_domain().stage().unwrap();
    activate_browser(&staged, "com.apple.Safari");
    assert_eq!(
        activate_browser(&staged, "com.google.Chrome"),
        vec![watch("com.google.Chrome", 2)]
    );

    assert_eq!(report_host(&staged, 1, "www.figma.com"), Vec::new());

    assert_eq!(staged.core().snapshot().front().host, None);
}

#[test]
fn leaving_the_browser_stops_watching_and_lifts_the_force() {
    let staged = on_figma().stage().unwrap();

    assert_eq!(
        activate(&staged, "com.apple.Terminal"),
        vec![Effect::StopWatching, switched(true)]
    );
}

#[test]
fn with_website_checking_on_the_front_browser_is_watched_without_any_domain_rule() {
    let staged = late().config("websites = true\n").stage().unwrap();
    grant_accessibility(&staged);
    staged.report(reported(true, custom_hours()));

    assert_eq!(
        activate_browser(&staged, "com.apple.Safari"),
        vec![watch("com.apple.Safari", 1)]
    );
}

#[test]
fn a_new_watch_leaves_night_shift_alone_until_its_first_read() {
    let staged = on_figma().stage().unwrap();

    // Without a host yet, Chrome alone wouldn't force Night Shift off, but switching it on until
    // the first read would only flash it.
    assert_eq!(
        activate_browser(&staged, "com.google.Chrome"),
        vec![watch("com.google.Chrome", 2)]
    );
    assert_eq!(report_host(&staged, 2, "www.figma.com"), Vec::new());
}

#[test]
fn a_command_takes_effect_before_a_new_watchs_first_read() {
    let figma_site = Place::Domain("figma.com".parse().unwrap());
    let chrome = Place::App("com.google.Chrome".parse().unwrap());
    let chrome_rule = RuleIdentity::App("com.google.Chrome".parse().unwrap());
    for (command, night_shift) in [
        (Command::Off, false),
        (Command::Toggle, false),
        (set(Place::Everywhere, OnOff::Off, minutes(30)), false),
        (set(chrome, OnOff::Off, minutes(30)), false),
        (add_rule(chrome_rule, OnOff::Off), false),
    ] {
        let staged = with_figma_domain().stage().unwrap();
        activate_browser(&staged, "com.google.Chrome");

        let (effects, _) = send(&staged, command.clone());

        assert!(
            effects.contains(&switched(night_shift)),
            "{command:?}: {effects:?}"
        );
    }
    // Night Shift is still off by the site left behind.
    for command in [Command::On, Command::Reset(figma_site)] {
        let staged = on_figma().stage().unwrap();
        activate_browser(&staged, "com.google.Chrome");

        let (effects, _) = send(&staged, command.clone());

        assert_eq!(effects, vec![switched(true)], "{command:?}");
    }
}

#[test]
fn a_command_ends_the_wait_for_its_watch_alone() {
    let staged = with_figma_domain().stage().unwrap();
    activate_browser(&staged, "com.google.Chrome");
    send(&staged, Command::Off);

    // Asked again until the status shows the write (ADR-0004).
    assert_eq!(staged.report(Fact::Woke).effects, vec![switched(false)]);
    echo(&staged, false);
    send(&staged, Command::On);
    echo(&staged, true);
    assert_eq!(
        report_host(&staged, 1, "www.figma.com"),
        vec![switched(false)]
    );
    echo(&staged, false);

    assert_eq!(
        activate_browser(&staged, "com.apple.Safari"),
        vec![watch("com.apple.Safari", 2)]
    );
}

#[test]
fn a_refused_command_leaves_a_new_watch_waiting_for_its_first_read() {
    let staged = on_figma().stage().unwrap();
    activate_browser(&staged, "com.google.Chrome");

    let (effects, response) = send(
        &staged,
        Command::RemoveRule("app:com.apple.mail".parse().unwrap()),
    );

    assert_eq!(effects, Vec::new());
    assert!(matches!(refusal(response), Refusal::NoSuchRule { .. }));
}

#[test]
fn an_unreadable_host_leaves_only_app_rules() {
    let staged = on_figma().stage().unwrap();

    let effects = staged
        .report(Fact::HostChanged {
            generation: 1,
            host: None,
        })
        .effects;

    assert_eq!(effects, vec![switched(true)]);
    assert!(staged.core().snapshot().front().watching);
    assert_eq!(staged.core().snapshot().front().host, None);
}

#[test]
fn hosts_compare_in_normal_form() {
    let staged = with_figma_domain().stage().unwrap();
    activate_browser(&staged, "com.apple.Safari");

    assert_eq!(
        report_host(&staged, 1, "WWW.FIGMA.COM."),
        vec![switched(false)]
    );
}

#[test]
fn a_browser_its_own_rule_keeps_off_is_watched_and_a_site_in_it_can_turn_night_shift_on() {
    let staged = late()
        .config("websites = true\n[rules.off]\napp = [\"com.apple.Safari\"]\n")
        .stage()
        .unwrap();
    grant_accessibility(&staged);
    staged.report(reported(true, custom_hours()));
    let example = Place::Domain("example.com".parse().unwrap());

    assert_eq!(
        activate_browser(&staged, "com.apple.Safari"),
        vec![watch("com.apple.Safari", 1)]
    );
    assert_eq!(
        report_host(&staged, 1, "www.example.com"),
        vec![switched(false)]
    );
    echo(&staged, false);
    assert_eq!(
        staged.core().snapshot().front().site,
        Some("example.com".parse().unwrap())
    );
    let (effects, _) = send(&staged, set(example.clone(), OnOff::On, minutes(30)));
    assert!(effects.contains(&switched(true)));
    echo(&staged, true);
    let (effects, _) = send(&staged, Command::Reset(example));
    assert!(effects.contains(&switched(false)));
    assert!(staged.core().snapshot().front().watching);
}

#[test]
fn snoozing_a_domain_rule_lifts_it_and_keeps_watching() {
    let staged = on_figma().stage().unwrap();
    let figma_site = Place::Domain("figma.com".parse().unwrap());

    let (effects, _) = send(
        &staged,
        set(figma_site.clone(), OnOff::On, Lasting::UntilScheduleTurns),
    );

    assert_eq!(effects, vec![switched(true)]);
    assert_eq!(
        resettable(&staged),
        vec![yours(
            figma_site,
            OnOff::On,
            until_turn("2026-10-17T07:00:00+02:00")
        )]
    );
    assert!(staged.core().snapshot().front().watching);
}

#[test]
fn website_checking_is_off_until_turned_on() {
    let staged = on_by_the_schedule()
        .config("[rules.off]\ndomain = [\"figma.com\"]\n")
        .stage()
        .unwrap();

    assert_eq!(activate_browser(&staged, "com.apple.Safari"), Vec::new());
    assert_eq!(
        staged.core().snapshot().preferences().website_checking,
        WebsiteChecking {
            state: OnOff::Off,
            from_config: false,
        }
    );

    let (effects, _) = send(&staged, Command::Websites(OnOff::On));

    assert!(
        effects.contains(&watch("com.apple.Safari", 1)),
        "{effects:?}"
    );
}

#[test]
fn the_config_decides_website_checking_when_it_sets_it() {
    let staged = noon().config("websites = true\n").stage().unwrap();

    let (_, response) = send(&staged, Command::Websites(OnOff::Off));

    assert_eq!(refusal(response), Refusal::WebsiteCheckingInConfig);
    assert_eq!(
        staged.core().snapshot().preferences().website_checking,
        WebsiteChecking {
            state: OnOff::On,
            from_config: true,
        }
    );
}
