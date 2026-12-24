#![cfg(debug_assertions)]
//! What each kind of install does for itself: updating, and opening at login (ADR-0011).

mod common;

use nightcap_core::{Cause, Effect, Fact, Reply, Scenario};
use nightcap_protocol::{
    CheckDetail, CheckKind, CheckState, Command, Done, Install, LoginItem, NotSelfManaged, OnOff,
    OpenAtLoginDetail, Payload, Refusal, Response,
};

use common::{check, found, launch, noon, refusal, send};

#[test]
fn update_in_a_self_managed_release_starts_sparkles_check() {
    let staged = noon().installed(Install::SelfManaged).stage().unwrap();

    let (effects, response) = send(&staged, Command::CheckForUpdates);

    assert_eq!(effects, vec![Effect::CheckForUpdates]);
    assert_eq!(
        response,
        Response::Ok(Payload::Done(Done::UpdateCheckStarted))
    );
}

#[test]
fn update_is_refused_where_nightcap_doesnt_update_itself() {
    for why in [NotSelfManaged::ManagedInstall, NotSelfManaged::DevBuild] {
        let staged = noon()
            .installed(Install::NotSelfManaged(why))
            .stage()
            .unwrap();

        let (effects, response) = send(&staged, Command::CheckForUpdates);

        assert_eq!(effects, Vec::new());
        assert_eq!(refusal(response), Refusal::NoUpdater(why));
    }
}

#[test]
fn the_apps_update_check_starts_sparkles_check_or_is_replied_to_with_why_not() {
    let self_managed = noon().installed(Install::SelfManaged).stage().unwrap();
    let managed = noon().stage().unwrap();

    let (started, _) = self_managed.send(Command::CheckForUpdates);
    let (refused, _) = managed.send(Command::CheckForUpdates);

    assert_eq!(started.cause, Cause::Command);
    assert_eq!(started.effects, vec![Effect::CheckForUpdates]);
    assert_eq!(
        started.reply.map(|replied| replied.reply),
        Some(Reply::Done(Done::UpdateCheckStarted))
    );
    assert_eq!(refused.effects, Vec::new());
    assert_eq!(
        refused.reply.map(|replied| replied.reply),
        Some(Reply::Refused(Refusal::NoUpdater(
            NotSelfManaged::ManagedInstall
        )))
    );
}

#[test]
fn a_self_managed_release_starts_its_updater_at_launch_and_registers_nothing() {
    let staged = noon().installed(Install::SelfManaged).stage().unwrap();

    assert_eq!(launch(&staged).effects, vec![Effect::StartUpdater]);
}

/// `state.json` as a managed install leaves it, whose user was never asked about opening at login.
const MANAGED_STATE: &str = r#"{ "version": 2, "websites": true, "open_at_login": false }"#;

#[test]
fn a_managed_installs_state_opens_nothing_at_login_in_a_self_managed_install() {
    let staged = Scenario {
        state: Some(MANAGED_STATE.to_owned()),
        ..noon().installed(Install::SelfManaged)
    }
    .stage()
    .unwrap();

    assert_eq!(launch(&staged).effects, vec![Effect::StartUpdater]);
    let outcome = staged.report(login_item(LoginItem::NotRegistered));

    assert_eq!(outcome.effects, Vec::new());
    assert_eq!(
        found(&staged, CheckKind::OpenAtLogin),
        opening(OpenAtLoginDetail::Off, CheckState::Off)
    );
}

#[test]
fn a_managed_install_leaves_starting_at_login_to_its_installer() {
    let staged = noon()
        .installed(Install::NotSelfManaged(NotSelfManaged::ManagedInstall))
        .stage()
        .unwrap();

    assert_eq!(launch(&staged).effects, Vec::new());
}

#[test]
fn a_dev_build_never_registers_a_login_item() {
    let staged = noon()
        .installed(Install::NotSelfManaged(NotSelfManaged::DevBuild))
        .stage()
        .unwrap();

    assert_eq!(launch(&staged).effects, Vec::new());
}

#[test]
fn only_an_install_that_updates_itself_opens_itself_at_login() {
    let managed = Install::NotSelfManaged(NotSelfManaged::ManagedInstall);
    let dev = Install::NotSelfManaged(NotSelfManaged::DevBuild);
    for (bundle_id, managed_bundle, install) in [
        ("io.github.choco.nightcap", false, Install::SelfManaged),
        ("io.github.choco.nightcap", true, managed),
        ("io.github.choco.nightcap.dev", false, dev),
        ("io.github.choco.nightcap.dev", true, managed),
    ] {
        let staged = Scenario {
            bundle_id: bundle_id.to_owned(),
            managed: managed_bundle,
            ..noon()
        }
        .stage()
        .unwrap();
        staged.report(login_item(LoginItem::NotRegistered));

        let (_, update) = send(&staged, Command::CheckForUpdates);
        let (_, login) = send(&staged, Command::OpenAtLogin(OnOff::On));

        let case = format!("{bundle_id}, managed: {managed_bundle}");
        let manages_itself = install == Install::SelfManaged;
        assert_eq!(staged.core().snapshot().about().install, install, "{case}");
        assert_eq!(matches!(update, Response::Ok(_)), manages_itself, "{case}");
        assert_eq!(matches!(login, Response::Ok(_)), manages_itself, "{case}");
        assert_eq!(
            check(&staged, CheckKind::OpenAtLogin).is_some(),
            manages_itself,
            "{case}"
        );
    }
}

fn login_item(item: LoginItem) -> Fact {
    Fact::LoginItemChanged { item }
}

#[test]
fn opening_at_login_registers_and_unregisters_the_login_item_in_a_self_managed_install() {
    let staged = noon().installed(Install::SelfManaged).stage().unwrap();
    staged.report(login_item(LoginItem::NotRegistered));

    assert_eq!(
        found(&staged, CheckKind::OpenAtLogin),
        opening(OpenAtLoginDetail::Off, CheckState::Off)
    );
    assert!(
        staged
            .send(Command::OpenAtLogin(OnOff::On))
            .0
            .effects
            .contains(&Effect::RegisterLoginItem)
    );
    staged.report(login_item(LoginItem::Enabled));
    assert_eq!(
        found(&staged, CheckKind::OpenAtLogin),
        opening(OpenAtLoginDetail::Opens, CheckState::Ok)
    );
    assert!(
        staged
            .send(Command::OpenAtLogin(OnOff::Off))
            .0
            .effects
            .contains(&Effect::UnregisterLoginItem)
    );
}

#[test]
fn managed_installs_and_dev_builds_have_no_open_at_login_check() {
    let managed = noon()
        .installed(Install::NotSelfManaged(NotSelfManaged::ManagedInstall))
        .stage()
        .unwrap();
    managed.report(login_item(LoginItem::NotRegistered));
    assert_eq!(found(&managed, CheckKind::OpenAtLogin), None);
    let (_, response) = send(&managed, Command::OpenAtLogin(OnOff::On));
    assert_eq!(
        refusal(response),
        Refusal::NoLoginItem(NotSelfManaged::ManagedInstall)
    );

    let dev = noon()
        .installed(Install::NotSelfManaged(NotSelfManaged::DevBuild))
        .stage()
        .unwrap();
    dev.report(login_item(LoginItem::NotRegistered));
    assert_eq!(found(&dev, CheckKind::OpenAtLogin), None);
    let (_, response) = send(&dev, Command::OpenAtLogin(OnOff::On));
    assert_eq!(
        refusal(response),
        Refusal::NoLoginItem(NotSelfManaged::DevBuild)
    );
}

fn opening(found: OpenAtLoginDetail, state: CheckState) -> Option<(CheckDetail, CheckState)> {
    Some((CheckDetail::OpenAtLogin(found), state))
}

#[test]
fn opening_at_login_that_stops_after_the_user_chose_it_is_a_problem() {
    let staged = noon().installed(Install::SelfManaged).stage().unwrap();
    let off = opening(OpenAtLoginDetail::Off, CheckState::Off);
    staged.report(login_item(LoginItem::NotRegistered));

    assert_eq!(found(&staged, CheckKind::OpenAtLogin), off);
    _ = staged.send(Command::OpenAtLogin(OnOff::On));
    staged.report(login_item(LoginItem::Enabled));
    assert_eq!(
        found(&staged, CheckKind::OpenAtLogin),
        opening(OpenAtLoginDetail::Opens, CheckState::Ok)
    );
    staged.report(login_item(LoginItem::NotRegistered));
    assert_eq!(
        found(&staged, CheckKind::OpenAtLogin),
        opening(OpenAtLoginDetail::Removed, CheckState::Drifted)
    );
    assert!(
        staged
            .send(Command::OpenAtLogin(OnOff::On))
            .0
            .effects
            .contains(&Effect::RegisterLoginItem)
    );
    _ = staged.send(Command::OpenAtLogin(OnOff::Off));
    assert_eq!(found(&staged, CheckKind::OpenAtLogin), off);

    let staged = staged.restart();
    staged.report(login_item(LoginItem::NotRegistered));
    assert_eq!(found(&staged, CheckKind::OpenAtLogin), off);
}

#[test]
fn opening_at_login_waiting_for_approval_is_a_problem_the_user_can_accept() {
    let staged = noon().installed(Install::SelfManaged).stage().unwrap();
    _ = staged.send(Command::OpenAtLogin(OnOff::On));
    staged.report(login_item(LoginItem::RequiresApproval));

    assert_eq!(
        found(&staged, CheckKind::OpenAtLogin),
        opening(OpenAtLoginDetail::AwaitingApproval, CheckState::Drifted)
    );
    assert!(
        staged
            .send(Command::OpenAtLogin(OnOff::Off))
            .0
            .effects
            .contains(&Effect::UnregisterLoginItem)
    );
}

#[test]
fn choosing_not_to_open_at_login_leaves_an_item_that_isnt_registered_alone() {
    let staged = noon().installed(Install::SelfManaged).stage().unwrap();
    _ = staged.send(Command::OpenAtLogin(OnOff::On));
    staged.report(login_item(LoginItem::NotRegistered));

    let (outcome, answer) = staged.send(Command::OpenAtLogin(OnOff::Off));

    assert_eq!(outcome.effects, Vec::new());
    assert!(answer.is_ok());
    assert_eq!(
        check(&staged, CheckKind::OpenAtLogin).map(|check| check.state),
        Some(CheckState::Off)
    );
}

#[test]
fn a_login_item_added_in_system_settings_becomes_the_users_choice() {
    let staged = noon().installed(Install::SelfManaged).stage().unwrap();

    staged.report(login_item(LoginItem::Enabled));
    staged.report(login_item(LoginItem::NotRegistered));
    assert_eq!(
        check(&staged, CheckKind::OpenAtLogin).map(|check| check.state),
        Some(CheckState::Drifted)
    );
}
