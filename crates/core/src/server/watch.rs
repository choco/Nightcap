//! The context rules match against: the front app, and the host of the browser in front, which
//! Nightcap reads by watching it while website checking allows, short of on the way out
//! (ADR-0012, ADR-0008). Only the host ever reaches the core (ADR-0009).

use nightcap_protocol::BundleId;

use crate::Effect;
use crate::domain::Host;
use crate::server::state::Inner;

/// The front app's place in the shell's browser list, and the watch on it.
#[derive(Default)]
pub(crate) struct Watching {
    /// Whether the frontmost app is in the shell's browser list.
    is_browser: bool,
    watch: Option<Watch>,
    /// The generation of the last watch started.
    generation: u64,
}

impl Watching {
    /// Whether a browser's host is being read.
    pub(crate) fn is_watching(&self) -> bool {
        self.watch.is_some()
    }

    /// Whether a watch keeps Night Shift as it is until its first read.
    pub(crate) fn awaits_first_read(&self) -> bool {
        self.watch
            .as_ref()
            .is_some_and(|watch| watch.awaits_first_read)
    }

    /// Ends the wait for the watch that runs: the user asked for a change, which the write
    /// carries out however many inputs it takes to land (ADR-0004, ADR-0012). The next watch
    /// waits for its own first read.
    pub(crate) fn stop_awaiting(&mut self) {
        if let Some(watch) = &mut self.watch {
            watch.awaits_first_read = false;
        }
    }
}

impl Inner {
    /// An app came to the front, by its bundle ID if it has one.
    pub(crate) fn app_activated(&mut self, bundle_id: Option<String>, is_browser: bool) {
        tracing::debug!("frontmost app: {bundle_id:?}, browser: {is_browser}");
        // An app whose bundle ID no rule could name counts as having none.
        let bundle_id = bundle_id.and_then(|bundle_id| {
            bundle_id
                .parse()
                .inspect_err(|error| tracing::debug!("{error}; it counts as having none"))
                .ok()
        });
        self.facts.context.app = bundle_id;
        self.watching.is_browser = is_browser;
    }

    /// The watched browser's host, read under `generation`, which a stale watch's doesn't
    /// change.
    pub(crate) fn host_changed(&mut self, generation: u64, host: Option<String>) {
        // The host itself is never logged (ADR-0009).
        match &mut self.watching.watch {
            Some(watch) if watch.generation == generation => {
                watch.awaits_first_read = false;
                self.facts.context.host = host.as_deref().and_then(Host::new);
                tracing::debug!("host reported for watch {generation}");
            }
            _ => tracing::debug!("dropped a host from stale watch {generation}"),
        }
    }

    /// Watches the frontmost browser while website checking is on, whatever its own place says,
    /// since a site in it that says on decides over it, but not on the way out (ADR-0012,
    /// ADR-0008).
    pub(crate) fn rewatch(&mut self) -> Option<Effect> {
        let wanted = self.facts.context.app.clone().filter(|_| {
            self.watching.is_browser && self.facts.website_checking() && !self.rules.released()
        });
        match (&self.watching.watch, wanted) {
            (Some(watch), Some(bundle_id)) if watch.bundle_id == bundle_id => None,
            (_, Some(bundle_id)) => {
                self.watching.generation += 1;
                let generation = self.watching.generation;
                self.facts.context.host = None;
                self.watching.watch = Some(Watch {
                    bundle_id: bundle_id.clone(),
                    generation,
                    awaits_first_read: true,
                });
                Some(Effect::WatchBrowser {
                    bundle_id: bundle_id.into(),
                    generation,
                })
            }
            (Some(_), None) => {
                self.facts.context.host = None;
                self.watching.watch = None;
                Some(Effect::StopWatching)
            }
            (None, None) => None,
        }
    }
}

/// The browser being watched.
struct Watch {
    bundle_id: BundleId,
    generation: u64,
    /// Night Shift stays as it is until the first read under this generation, or a command that
    /// changes a rule.
    awaits_first_read: bool,
}
