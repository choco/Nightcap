//! What the core decides from, which its thread alone owns (ADR-0002).

use std::sync::Arc;

use jiff::{SignedDuration, Timestamp};
use nightcap_protocol::{Decision, Install, NightShift, OnOff};

use crate::rules::{Context, Rules, World};
use crate::schedule::Timeline;
use crate::server::watch::Watching;
use crate::setup::SetupState;
use crate::storage::ad_hoc_rules;
use crate::storage::config::NightShiftConfig;
use crate::storage::document::Unusable;
use crate::storage::file::Files;
use crate::storage::saved_state::{Persisted, Store};

/// What the core decides from, which its thread alone owns (ADR-0002): what it believes about
/// the system, as last reported by the shell, what it keeps across restarts, and the files it
/// keeps them in. The time comes with each input, from whoever runs the core.
pub(crate) struct Inner {
    /// Whether Nightcap updates itself through Sparkle and opens itself at login if the user
    /// wants (ADR-0011).
    pub(crate) install: Install,
    pub(crate) files: Arc<dyn Files>,
    pub(crate) store: Store,
    pub(crate) ad_hoc_store: ad_hoc_rules::Store,
    pub(crate) facts: Facts,
    pub(crate) rules: Rules,
    pub(crate) strength: Option<u8>,
    /// The wakeup the shell was last asked for, until it fires.
    pub(crate) wakeup: Option<Timestamp>,
    pub(crate) watching: Watching,
    pub(crate) setup: SetupState,
    pub(crate) loaded: Loaded,
    /// What was last written to `state.json`.
    pub(crate) saved: Persisted,
}

/// What the rules read but don't own, lent to them as a `World` for each call, and what the
/// core believes about Night Shift and the session from the shell's reports.
pub(crate) struct Facts {
    pub(crate) night_shift: NightShift,
    /// The write CoreBrightness last marked, while it stands (ADR-0004).
    pub(crate) written_at: Option<Timestamp>,
    /// What Nightcap last asked the shell to write, until a status report.
    pub(crate) on_its_way: Option<OnOff>,
    /// Where Night Shift was left as it went unread, by the last run (ADR-0008) or as
    /// CoreBrightness stopped answering (ADR-0004), which the next status report shows: not an
    /// outside change.
    pub(crate) left: Option<Left>,
    /// Since when CoreBrightness can't say how Night Shift stands; None while it can, and until
    /// the shell first reports.
    pub(crate) unread_since: Option<Timestamp>,
    pub(crate) session: Session,
    pub(crate) timeline: Timeline,
    /// Since when sunset to sunrise has had no transition ahead, for want of sun times.
    pub(crate) sun_times_awaited_since: Option<Timestamp>,
    pub(crate) context: Context,
    /// Every schedule transition up to here has been applied.
    pub(crate) applied_until: Timestamp,
    /// Website checking as the user chose it; `websites` in the config wins (ADR-0012).
    pub(crate) websites: bool,
    pub(crate) config_websites: Option<bool>,
}

/// Where Night Shift was left while nothing reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Left {
    pub(crate) state: OnOff,
    /// The schedule transition that ends it, if one was coming, which macOS performs.
    pub(crate) until: Option<Timestamp>,
}

impl Left {
    /// Whether finding Night Shift `observed` at `now` is only finding it where it was left.
    pub(crate) fn shows(self, observed: OnOff, now: Timestamp) -> bool {
        self.state == observed && self.until.is_none_or(|until| until > now)
    }
}

/// Whether Night Shift is this user's to change: with fast user switching, another user's
/// session can be in front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Session {
    Active,
    /// Another user is in front: status callbacks aren't this user's, and nothing is written.
    Away,
    /// Back in front, waiting for the shell's fresh read of a status that went unwatched.
    Back,
}

impl Facts {
    pub(crate) fn world(&self, now: Timestamp) -> World<'_> {
        World {
            context: &self.context,
            timeline: &self.timeline,
            applied_until: self.applied_until,
            now,
            observed: OnOff::from(self.night_shift == NightShift::On),
            website_checking: self.website_checking(),
        }
    }

    pub(crate) fn website_checking(&self) -> bool {
        self.config_websites.unwrap_or(self.websites)
    }

    pub(crate) fn session_changed(&mut self, active: bool) {
        tracing::info!("session active: {active}");
        self.session = if active { Session::Back } else { Session::Away };
    }
}

impl Inner {
    /// The decision at `now`: what Night Shift should be for the context, the place that decides
    /// it, and what it rests on.
    pub(crate) fn decision(&self, now: Timestamp) -> Decision {
        self.rules.decide(&self.facts.world(now))
    }

    /// Where Night Shift is left if Nightcap stops now, and the schedule transition that ends
    /// that: as last asked of the shell, since the state is saved before the shell writes, else
    /// as last reported. What's wanted but not written is no part of it, or the next run would
    /// take Nightcap's own force for an outside change (ADR-0008). It stands as saved while
    /// nothing is reported or written: before the first status report, while CoreBrightness can't
    /// say, and until the first report after another user was in front.
    pub(crate) fn left(&self) -> Option<Left> {
        let facts = &self.facts;
        if facts.night_shift == NightShift::Unavailable || facts.session != Session::Active {
            return self.saved.left();
        }
        let observed = OnOff::from(facts.night_shift == NightShift::On);
        Some(Left {
            state: facts.on_its_way.unwrap_or(observed),
            until: facts.timeline.next_transition(facts.applied_until),
        })
    }

    /// Mid-trial, the state the trial's end would leave, with Night Shift as the trial holds it:
    /// a run after a crash finds it there, as the last run left it, and puts it back (ADR-0016).
    fn persisted(&self) -> Persisted {
        let (rules, linked) = self.rules.kept();
        let left = self.left();
        Persisted {
            rules,
            linked,
            websites: self.facts.websites,
            notifications_wanted: self.setup.notifications_wanted,
            open_at_login: self.setup.open_at_login,
            night_shift: left.map(|left| left.state),
            until: left.and_then(|left| left.until),
            applied_from_config: self.loaded.applied_from_config,
            schedule_off_accepted: self.setup.schedule_off_accepted,
        }
    }

    /// Writes `state.json` whenever what it holds changes, so a crash loses nothing (ADR-0008).
    pub(crate) fn save(&mut self) {
        let persisted = self.persisted();
        if persisted == self.saved {
            return;
        }
        match self.store.save(&persisted) {
            Ok(()) => self.saved = persisted,
            Err(error) => tracing::warn!("couldn't save the state: {error}"),
        }
    }
}

/// What the core read from its files: the config's lengths and `[night_shift]`, whether the
/// config was found, and why it or `rules.toml` can't be used; with what of the config's
/// `[night_shift]` was last applied (ADR-0014).
pub(crate) struct Loaded {
    pub(crate) config_error: Option<Unusable>,
    /// Whether the config file existed when it was last loaded.
    pub(crate) config_found: bool,
    /// The lengths a change can be picked for, from the config or else 30 minutes, 1 hour and
    /// 2 hours.
    pub(crate) lengths: Vec<SignedDuration>,
    pub(crate) config_night_shift: NightShiftConfig,
    /// The config's values as macOS last reported having them: None too while another is asked
    /// for.
    pub(crate) applied_from_config: NightShiftConfig,
    /// What's been asked of the shell for the config's values since the launch or the last
    /// reload, each once, so a refused write isn't asked again with every fact. None until the
    /// launch, before which nothing is asked.
    pub(crate) asked_from_config: Option<NightShiftConfig>,
    /// Why `rules.toml` can't be used; while set, ad-hoc rules are off and the file is left be.
    pub(crate) ad_hoc_error: Option<Unusable>,
}
