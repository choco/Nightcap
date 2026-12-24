//! What the user set up: their choices, the grants and the login item as macOS reports them, and
//! the checks that compare the two.

pub(crate) mod checks;

use nightcap_protocol::{AllowedBrowsers, BundleId, LoginItem, NotificationPermission};

/// The grants and the login item as macOS last reported them, and sunset to sunrise set aside,
/// each with the choice its check compares it with.
pub(crate) struct SetupState {
    /// None until the shell first reports them.
    pub(crate) browsers: Option<AllowedBrowsers>,
    /// None until the shell first reads them.
    pub(crate) notifications: Option<NotificationPermission>,
    /// See `saved_state::Persisted::notifications_wanted`.
    pub(crate) notifications_wanted: bool,
    /// None until the shell first reports it.
    pub(crate) login_item: Option<LoginItem>,
    /// See `saved_state::Persisted::open_at_login`.
    pub(crate) open_at_login: bool,
    /// macOS has sunset to sunrise set aside, and the schedule is off.
    pub(crate) schedule_set_aside: bool,
    /// See `saved_state::Persisted::schedule_off_accepted`.
    pub(crate) schedule_off_accepted: bool,
}

impl SetupState {
    pub(crate) fn login_item_changed(&mut self, item: LoginItem) {
        tracing::info!("login item: {item:?}");
        self.login_item = Some(item);
        // An enabled item becomes the user's wish, however it got enabled.
        if item == LoginItem::Enabled {
            self.open_at_login = true;
        }
    }

    pub(crate) fn permissions_changed(
        &mut self,
        browsers: AllowedBrowsers,
        notifications: Option<NotificationPermission>,
    ) {
        let readable = match &browsers {
            AllowedBrowsers::AllApps => "all apps".to_owned(),
            AllowedBrowsers::Only(allowed) => format!("browsers, {}", allowed.len()),
        };
        tracing::info!(
            "permissions: accessibility for {readable}, notifications {notifications:?}"
        );
        self.browsers = Some(browsers);
        self.notifications = notifications;
        // Allowed notifications become the user's wish, however they got allowed.
        if notifications == Some(NotificationPermission::Granted) {
            self.notifications_wanted = true;
        }
    }

    /// Whether macOS lets Nightcap read this browser: none until the shell reports the grants.
    pub(crate) fn may_read(&self, browser: &BundleId) -> bool {
        self.browsers
            .as_ref()
            .is_some_and(|browsers| browsers.allows(browser.clone()))
    }

    /// Whether macOS has sunset to sunrise set aside, as a status callback reports it with the
    /// schedule off. Accepting it ends once it isn't.
    pub(crate) fn schedule_reported(&mut self, set_aside: bool) {
        self.schedule_set_aside = set_aside;
        if !self.schedule_set_aside {
            self.schedule_off_accepted = false;
        }
    }
}
