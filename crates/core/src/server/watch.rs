//! The context rules match against: the front app, and the host of the browser in front, which
//! Nightcap reads by watching it while website checking is on and macOS allows it, short of on the
//! way out (ADR-0012, ADR-0008). Only the host ever reaches the core (ADR-0009).

use nightcap_protocol::FrontWatch;

use crate::Effect;
use crate::domain::Host;
use crate::server::state::Inner;

/// The front app's place in the shell's browser list, and the watch on it.
#[derive(Default)]
pub(crate) struct Watching {
    /// The frontmost app's process, where it's in the shell's browser list.
    browser_pid: Option<i32>,
    watch: Option<Watch>,
    /// The generation of the last watch started.
    generation: u64,
}

impl Watching {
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
    pub(crate) fn app_activated(&mut self, bundle_id: Option<String>, browser_pid: Option<i32>) {
        tracing::debug!("frontmost app: {bundle_id:?}, browser process: {browser_pid:?}");
        // An app whose bundle ID no rule could name counts as having none.
        let bundle_id = bundle_id.and_then(|bundle_id| {
            bundle_id
                .parse()
                .inspect_err(|error| tracing::debug!("{error}; it counts as having none"))
                .ok()
        });
        self.facts.context.app = bundle_id;
        self.watching.browser_pid = browser_pid;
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

    /// The frontmost browser's process and whether macOS lets Nightcap read it, while website
    /// checking is on, whatever its own place says, since a site in it that says on decides over
    /// it, but not on the way out (ADR-0012, ADR-0008).
    fn browser_in_front(&self) -> Option<(i32, bool)> {
        if !self.facts.website_checking() || self.rules.released() {
            return None;
        }
        let app = self.facts.context.app.as_ref()?;
        let pid = self.watching.browser_pid?;
        Some((pid, self.setup.may_read(app)))
    }

    /// How the watch on the app in front stands, once `rewatch` has settled it.
    pub(crate) fn front_watch(&self) -> FrontWatch {
        match (&self.watching.watch, self.browser_in_front()) {
            (Some(_), _) => FrontWatch::Watching,
            (None, Some(_)) => FrontWatch::NotAllowed,
            (None, None) => FrontWatch::NotNeeded,
        }
    }

    /// Watches the browser in front while macOS lets Nightcap read it, so an input that brings
    /// another process to the front, or a grant that comes or goes, starts or ends the watch
    /// (ADR-0012).
    pub(crate) fn rewatch(&mut self) -> Option<Effect> {
        let wanted = self
            .browser_in_front()
            .and_then(|(pid, allowed)| allowed.then_some(pid));
        match (&self.watching.watch, wanted) {
            (Some(watch), Some(pid)) if watch.pid == pid => None,
            (_, Some(pid)) => {
                self.watching.generation += 1;
                let generation = self.watching.generation;
                self.facts.context.host = None;
                self.watching.watch = Some(Watch {
                    pid,
                    generation,
                    awaits_first_read: true,
                });
                Some(Effect::WatchBrowser { pid, generation })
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
    /// The browser's process, which tells apart two instances of one browser.
    pid: i32,
    generation: u64,
    /// Night Shift stays as it is until the first read under this generation, or a command that
    /// changes a rule.
    awaits_first_read: bool,
}
