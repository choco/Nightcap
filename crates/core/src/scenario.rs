//! Cores staged in memory, for tests and the dev build's renderer: no thread of their own, no
//! socket and no disk. Each decides an input on the caller's thread before it returns. A scene is
//! the files' text and what happens after, and the core gets there by its own code. Release
//! builds have none of this, so the app there can't stage a core.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use nightcap_protocol::{Command, Done, Install, NotSelfManaged, Refusal, Request, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::clock::{Clock, ManualClock, Moment};
use crate::install::install_of;
use crate::lock::lock;
use crate::server::react::{Input, ReplyTo, react};
use crate::server::snapshot::{Published, Snapshot};
use crate::server::start::{Setup, instance_of, zone_of};
use crate::server::state::Inner;
use crate::storage::file::{File, Memory, Paths};
use crate::{AppCommand, Cause, Core, Fact, Outcome, Replied, Reply, Runs};

/// Where a staged core starts: the time and the time zone, the app it runs as, its files in
/// their own formats, then what happens, in order.
#[derive(Debug, uniffi::Record)]
pub struct Scenario {
    /// The time the core's clock reads, and stays at.
    pub now: Timestamp,
    /// The system's IANA time zone ID.
    #[uniffi(default = "Europe/Zurich")]
    pub time_zone: String,
    /// The app's bundle ID, which picks the instance.
    #[uniffi(default = "io.github.choco.nightcap")]
    pub bundle_id: String,
    /// Whether an installer manages the app bundle, which makes it a managed install.
    #[uniffi(default = true)]
    pub managed: bool,
    /// `config.toml`, or None for no such file.
    #[uniffi(default = None)]
    pub config: Option<String>,
    /// `rules.toml`, or None for no such file.
    #[uniffi(default = None)]
    pub rules: Option<String>,
    /// `state.json`, or None for no such file.
    #[uniffi(default = None)]
    pub state: Option<String>,
    /// What happens once the core has read its files, each a turn of its own.
    #[uniffi(default)]
    pub steps: Vec<Step>,
}

#[derive(Debug, uniffi::Enum)]
pub enum Step {
    /// The shell reports a fact.
    Fact(Fact),
    /// The app sends a command. One the core refuses fails the staging.
    Command(Command),
    /// The app sends a command of its own.
    AppCommand(AppCommand),
    /// The config changes to this text, or goes: a reload reads it.
    Config(Option<String>),
}

impl From<Fact> for Step {
    fn from(fact: Fact) -> Self {
        Self::Fact(fact)
    }
}

impl From<Command> for Step {
    fn from(command: Command) -> Self {
        Self::Command(command)
    }
}

impl From<AppCommand> for Step {
    fn from(command: AppCommand) -> Self {
        Self::AppCommand(command)
    }
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum ScenarioError {
    /// The scenario names an app or a time zone the core doesn't know.
    #[error("{message}")]
    Invalid { message: String },
    /// The core refused the command at this step, counted from 0.
    #[error("step {step} was refused: {why:?}")]
    Refused { step: u32, why: Refusal },
}

#[uniffi::export]
impl Core {
    /// A core staged in memory from `scenario`, which answers nothing over a socket and
    /// touches no file. It decides each fact and command before `report` or `send` returns,
    /// and tells no one their outcomes. Dev builds only.
    #[uniffi::constructor]
    pub fn staged(scenario: Scenario) -> Result<Arc<Self>, ScenarioError> {
        Ok(scenario.stage()?.core)
    }
}

impl Scenario {
    /// A managed release in Zurich at `now`, with no files and nothing happening after.
    pub fn at(now: Timestamp) -> Self {
        Self {
            now,
            time_zone: "Europe/Zurich".to_owned(),
            bundle_id: "io.github.choco.nightcap".to_owned(),
            managed: true,
            config: None,
            rules: None,
            state: None,
            steps: Vec::new(),
        }
    }

    /// The scenario run as this kind of install: a release or a dev build, whose bundle an
    /// installer manages in a managed install alone.
    pub fn installed(self, install: Install) -> Self {
        let (bundle_id, managed) = match install {
            Install::SelfManaged => ("io.github.choco.nightcap", false),
            Install::NotSelfManaged(NotSelfManaged::ManagedInstall) => {
                ("io.github.choco.nightcap", true)
            }
            Install::NotSelfManaged(NotSelfManaged::DevBuild) => {
                ("io.github.choco.nightcap.dev", false)
            }
        };
        Self {
            bundle_id: bundle_id.to_owned(),
            managed,
            ..self
        }
    }

    /// The scenario with `config.toml` holding `text`.
    pub fn config(self, text: impl Into<String>) -> Self {
        Self {
            config: Some(text.into()),
            ..self
        }
    }

    /// The scenario with `rules.toml` holding `text`.
    pub fn rules(self, text: impl Into<String>) -> Self {
        Self {
            rules: Some(text.into()),
            ..self
        }
    }

    /// The scenario with `step` after its other steps: a fact, or a command from the app.
    pub fn then(mut self, step: impl Into<Step>) -> Self {
        self.steps.push(step.into());
        self
    }

    /// Starts the scenario's core on files in memory and replays its steps, with their
    /// outcomes dropped.
    pub fn stage(self) -> Result<Staged, ScenarioError> {
        let invalid = |error: crate::CoreError| ScenarioError::Invalid {
            message: error.to_string(),
        };
        let instance = instance_of(&self.bundle_id).map_err(invalid)?;
        let zone = zone_of(&self.time_zone).map_err(invalid)?;
        let files = Arc::new(Memory::new(Paths::xdg(instance).map_err(invalid)?));
        for (file, text) in [
            (File::Config, self.config),
            (File::Rules, self.rules),
            (File::State, self.state),
        ] {
            files.put(file, text);
        }
        let staged = Staged::start(install_of(instance, self.managed), zone, files, self.now);
        for (step, happening) in (0..).zip(self.steps) {
            match happening {
                Step::Fact(fact) => _ = staged.report(fact),
                Step::Command(command) => {
                    if let (_, Err(why)) = staged.send(command) {
                        return Err(ScenarioError::Refused { step, why });
                    }
                }
                Step::AppCommand(command) => _ = staged.send_app(command),
                Step::Config(text) => staged.write_config(text.as_deref()),
            }
        }
        Ok(staged)
    }
}

/// A staged core with what it runs on in reach: its files and its clock. The crate's
/// integration tests drive it, and read each input's outcome, as `react` decides it.
#[derive(Debug)]
pub struct Staged {
    core: Arc<Core>,
    inline: Arc<Inline>,
    files: Arc<Memory>,
    clock: Arc<ManualClock>,
    install: Install,
    zone: TimeZone,
    /// The ticket the next command `send` sends goes under.
    tickets: AtomicU64,
    line: Mutex<Line>,
}

/// How facts reach a staged core: at once, unless a test loses or holds them.
#[derive(Debug, Default)]
struct Line {
    /// How many of the next facts never arrive.
    dropping: u32,
    /// The facts held for `deliver_held`, in order, while they're held.
    held: Option<Vec<Fact>>,
}

/// What a staged core decides on, and the snapshot its reads answer from.
pub(crate) struct Inline {
    inner: Mutex<Inner>,
    clock: Arc<dyn Clock>,
    published: Arc<Published>,
}

impl fmt::Debug for Inline {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Inline").finish_non_exhaustive()
    }
}

impl Inline {
    /// Runs `decide` on the staged core at the time its clock reads, then publishes what it
    /// left, as the core's thread does after each input.
    pub(crate) fn decide<T>(&self, decide: impl FnOnce(&mut Inner, Moment) -> T) -> T {
        let mut inner = lock(&self.inner);
        let now = self.clock.now();
        let answer = decide(&mut inner, now);
        self.published.publish(Snapshot::of(&inner, now.at));
        answer
    }
}

impl Staged {
    fn start(install: Install, zone: TimeZone, files: Arc<Memory>, now: Timestamp) -> Self {
        let clock = Arc::new(ManualClock::new(now));
        let inner = Inner::start(Setup {
            install,
            files: files.clone(),
            clock: clock.clone(),
            zone: zone.clone(),
        });
        let published = Arc::new(Published::new(Snapshot::of(&inner, now)));
        let inline = Arc::new(Inline {
            inner: Mutex::new(inner),
            clock: clock.clone(),
            published: published.clone(),
        });
        Self {
            core: Arc::new(Core {
                published,
                runs: Runs::Inline(inline.clone()),
            }),
            inline,
            files,
            clock,
            install,
            zone,
            tickets: AtomicU64::new(0),
            line: Mutex::default(),
        }
    }

    /// The core, as the shell reaches it.
    pub fn core(&self) -> &Core {
        &self.core
    }

    /// Reports a fact as the shell does, and returns its outcome: one with no effects for a fact
    /// that's dropped or held.
    pub fn report(&self, fact: Fact) -> Outcome {
        let mut line = lock(&self.line);
        if line.dropping > 0 {
            line.dropping -= 1;
            return Outcome::new(Cause::Fact);
        }
        if let Some(held) = &mut line.held {
            held.push(fact);
            return Outcome::new(Cause::Fact);
        }
        drop(line);
        self.deliver(fact)
    }

    /// Has the next `count` facts never reach the core, as a callback macOS doesn't make.
    pub fn drop_next(&self, count: u32) {
        lock(&self.line).dropping = count;
    }

    /// Holds the facts reported from now on, as the shell's do while its main thread is busy.
    pub fn hold(&self) {
        lock(&self.line).held.get_or_insert_default();
    }

    /// Has the held facts reach the core, in the order they were reported, at the time its clock
    /// reads now, and holds no more. Returns their outcomes.
    pub fn deliver_held(&self) -> Vec<Outcome> {
        let held = lock(&self.line).held.take().unwrap_or_default();
        held.into_iter().map(|fact| self.deliver(fact)).collect()
    }

    fn deliver(&self, fact: Fact) -> Outcome {
        self.inline
            .decide(|inner, now| react(inner, Input::Fact(fact), now).0)
    }

    /// Sends a command as the app does, under a ticket of its own, and returns its outcome,
    /// which carries the reply under that ticket, and what the reply says.
    pub fn send(&self, command: Command) -> (Outcome, Result<Done, Refusal>) {
        let ticket = self.tickets.fetch_add(1, Ordering::Relaxed);
        let input = Input::Command(command, ReplyTo::App(Some(ticket)));
        let outcome = self.inline.decide(|inner, now| react(inner, input, now).0);
        #[expect(
            clippy::expect_used,
            reason = "react replies to every command the app sends with a ticket"
        )]
        let Replied { reply, .. } = outcome.reply.as_ref().expect("a reply under its ticket");
        let answer = match reply {
            Reply::Done(done) => Ok(done.clone()),
            Reply::Refused(why) => Err(why.clone()),
        };
        (outcome, answer)
    }

    /// Sends a command only the app has, with no ticket, and returns its outcome.
    pub fn send_app(&self, command: AppCommand) -> Outcome {
        self.inline
            .decide(|inner, now| react(inner, Input::AppCommand(command, None), now).0)
    }

    /// Quits as the shell does, and returns what it must carry out before it exits.
    pub fn stop(&self) -> Outcome {
        self.core.stop()
    }

    /// Sends a request as the CLI does, and returns its outcome and the response, which
    /// crosses the wire format both ways, as over the socket. Queries are answered from the
    /// snapshot, as the socket's thread answers them, and lead to no outcome.
    pub fn request(&self, request: Request) -> (Option<Outcome>, Response) {
        let (outcome, response) = match over_the_wire(&request) {
            Request::Queries(queries) => (None, self.inline.published.latest().answer(&queries)),
            Request::Command(command) => {
                let (waiter, _) = mpsc::channel();
                let input = Input::Command(command, ReplyTo::Cli(waiter));
                let (outcome, answer) = self.inline.decide(|inner, now| react(inner, input, now));
                #[expect(
                    clippy::expect_used,
                    reason = "react answers every command the CLI sends"
                )]
                let (_, answer) = answer.expect("the CLI's answer");
                (Some(outcome), Response::from(answer))
            }
        };
        (outcome, over_the_wire(&response))
    }

    /// What `file` holds, or None where there's no such file.
    pub fn file(&self, file: File) -> Option<String> {
        self.files.get(file)
    }

    /// Changes the config to `text`, or takes it away, as the user or their installer would.
    /// The core reads it on its next reload.
    pub fn write_config(&self, text: Option<&str>) {
        self.files.put(File::Config, text.map(str::to_owned));
    }

    /// Moves the core's clock to `now`, with the Mac awake meanwhile.
    pub fn set_now(&self, now: Timestamp) {
        self.clock.set(now);
    }

    /// Moves the core's clock to `now` with no time awake passing, as the Mac sleeps or as the
    /// clock is set, back too.
    pub fn jump_to(&self, now: Timestamp) {
        self.clock.jump(now);
    }

    /// The core's clock.
    pub fn now(&self) -> Timestamp {
        self.clock.now().at
    }

    /// Starts a second core on this one's files, as the same app, as launchd does after a
    /// restart or a crash.
    pub fn restart(&self) -> Self {
        self.restart_at(self.now())
    }

    /// As `restart`, with the clock at `now`.
    pub fn restart_at(&self, now: Timestamp) -> Self {
        Self::start(self.install, self.zone.clone(), self.files.clone(), now)
    }
}

/// `message` as the other end of the socket reads it.
#[expect(
    clippy::expect_used,
    reason = "the protocol's messages serialize, and read back as they were"
)]
fn over_the_wire<T: Serialize + DeserializeOwned>(message: &T) -> T {
    serde_json::to_vec(message)
        .and_then(|json| serde_json::from_slice(&json))
        .expect("a message crosses the wire format")
}
