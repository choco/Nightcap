//! The connection to the server: its socket, the Hello before each request, and the queries
//! the CLI asks.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Context;
use nightcap_protocol::{
    About, Answer, Check, Checks, ConfigState, Front, Hello, HelloMessage, HelloReply, Instance,
    ListedRule, NightShiftState, Payload, Preferences, Query, Request, Response, Rule, Rules,
    TrialState,
};
use serde::Serialize;

use crate::{Failure, unexpected_reply, wording};

/// How long the server may take to answer, including the core's turn at a command.
const TIMEOUT: Duration = Duration::from_secs(10);

pub(crate) fn request(
    instance: Instance,
    request: &Request,
    wait: Option<Duration>,
) -> Result<Payload, Failure> {
    let socket = instance
        .socket_path()
        .context("couldn't locate the socket")?;
    converse(connect(&socket, wait)?, request, TIMEOUT)
}

/// Says hello over `stream`, then sends `request` and gives its answer, each reply within
/// `timeout`. A command left without an answer may have reached the core, which can still carry
/// it out, so the failure says so.
fn converse(stream: UnixStream, request: &Request, timeout: Duration) -> Result<Payload, Failure> {
    stream
        .set_read_timeout(Some(timeout))
        .context("couldn't set a timeout on the socket")?;
    let mut reader = BufReader::new(stream.try_clone().context("couldn't read the socket")?);
    let mut writer = stream;

    send(
        &mut writer,
        &HelloMessage {
            hello: Hello::current(),
        },
    )?;
    match serde_json::from_str(&receive(&mut reader)?) {
        Ok(HelloReply::Hello(_)) => {}
        Ok(HelloReply::Mismatch(server)) => return Err(Failure::Mismatch(Some(server))),
        Ok(HelloReply::Malformed { message }) => return Err(Failure::Malformed(message)),
        // A Nightcap that speaks another protocol can answer in a shape this CLI can't read.
        Err(_) => return Err(Failure::Mismatch(None)),
    }
    send(&mut writer, request)?;
    let answer = receive(&mut reader).map_err(|error| match request {
        Request::Command(_) => error.context(wording::may_still_apply()),
        Request::Queries(_) => error,
    })?;
    let response = serde_json::from_str(&answer)
        .context("Nightcap sent a message this CLI doesn't understand")?;
    match response {
        Response::Ok(payload) => Ok(payload),
        Response::Refused(refusal) => Err(Failure::Refused(refusal)),
        Response::Malformed { message } => Err(Failure::Malformed(message)),
    }
}

/// Asks `queries`, in the one request `send` sends, and gives their answers in the order asked.
fn answers<const N: usize>(
    send: impl FnOnce(&Request) -> Result<Payload, Failure>,
    queries: [Query; N],
) -> Result<[Answer; N], Failure> {
    let Payload::Answers(answers) = send(&Request::Queries(queries.into()))? else {
        return Err(unexpected_reply());
    };
    <[Answer; N]>::try_from(answers).map_err(|_| unexpected_reply())
}

/// Asks `query` alone, in the one request `send` sends, and gives its answer.
pub(crate) fn ask(
    send: impl FnOnce(&Request) -> Result<Payload, Failure>,
    query: Query,
) -> Result<Answer, Failure> {
    let [answer] = answers(send, [query])?;
    Ok(answer)
}

/// The apps' and sites' rules, each with its snooze, in the one request `send` sends.
pub(crate) fn rules(
    send: impl FnOnce(&Request) -> Result<Payload, Failure>,
) -> Result<Vec<ListedRule>, Failure> {
    let Answer::Rules(rules) = ask(send, Query::Rules)? else {
        return Err(unexpected_reply());
    };
    Ok(rules.rules)
}

/// What a command leaves, in the one request `send` sends: the apps' and sites' rules, each with
/// its snooze, and the trial that runs, if one does.
pub(crate) fn rules_and_trial(
    send: impl FnOnce(&Request) -> Result<Payload, Failure>,
) -> Result<(Vec<ListedRule>, Option<TrialState>), Failure> {
    let [Answer::Rules(rules), Answer::Trial(trial)] = answers(send, [Query::Rules, Query::Trial])?
    else {
        return Err(unexpected_reply());
    };
    Ok((rules.rules, trial))
}

/// What `nightcap status` shows, from the queries it asks in one request, so every answer is
/// as of the same input (ADR-0010).
#[derive(Debug)]
pub(crate) struct Report {
    pub(crate) about: About,
    pub(crate) night_shift: NightShiftState,
    pub(crate) front: Front,
    pub(crate) rules: Rules,
    pub(crate) config: ConfigState,
    pub(crate) preferences: Preferences,
    pub(crate) checks: Checks,
    pub(crate) trial: Option<TrialState>,
}

impl Report {
    /// Every place's temporary rule, then everywhere's indefinite one: what a reset takes off.
    pub(crate) fn changes(&self) -> impl Iterator<Item = &Rule> {
        (self.rules.temporary.iter()).chain(&self.front.everywhere.indefinite)
    }

    /// The checks that need the user.
    pub(crate) fn problems(&self) -> impl Iterator<Item = &Check> {
        (self.checks.checks.iter()).filter(|check| check.state.is_problem())
    }
}

/// Asks what `nightcap status` shows, in the one request `send` sends to the server.
pub(crate) fn report(
    send: impl FnOnce(&Request) -> Result<Payload, Failure>,
) -> Result<Report, Failure> {
    let [
        Answer::About(about),
        Answer::NightShift(night_shift),
        Answer::Front(front),
        Answer::Rules(rules),
        Answer::Config(config),
        Answer::Preferences(preferences),
        Answer::Checks(checks),
        Answer::Trial(trial),
    ] = answers(
        send,
        [
            Query::About,
            Query::NightShift,
            Query::Front,
            Query::Rules,
            Query::Config,
            Query::Preferences,
            Query::Checks,
            Query::Trial,
        ],
    )?
    else {
        return Err(unexpected_reply());
    };
    Ok(Report {
        about,
        night_shift,
        front: *front,
        rules,
        config: *config,
        preferences,
        checks,
        trial,
    })
}

/// Connects to the server, retrying for up to `wait` while it starts.
fn connect(socket: &Path, wait: Option<Duration>) -> anyhow::Result<UnixStream> {
    let wait = wait.unwrap_or_default();
    let deadline = Instant::now()
        .checked_add(wait)
        .with_context(|| format!("can't wait {wait:?} for Nightcap: that's too long"))?;
    loop {
        match UnixStream::connect(socket) {
            Ok(stream) => return Ok(stream),
            Err(_) if Instant::now() < deadline => thread::sleep(Duration::from_millis(100)),
            Err(error) => {
                return Err(error).with_context(|| {
                    format!(
                        "Nightcap isn't running (nothing is listening at {})",
                        socket.display()
                    )
                });
            }
        }
    }
}

fn send(writer: &mut impl Write, message: &impl Serialize) -> anyhow::Result<()> {
    serde_json::to_writer(&mut *writer, message).context("couldn't send to Nightcap")?;
    writer
        .write_all(b"\n")
        .and_then(|()| writer.flush())
        .context("couldn't send to Nightcap")
}

/// The next line Nightcap sends.
fn receive(reader: &mut impl BufRead) -> anyhow::Result<String> {
    let mut line = String::new();
    let read = reader
        .read_line(&mut line)
        .context("Nightcap didn't answer in time")?;
    anyhow::ensure!(read > 0, "Nightcap closed the connection without answering");
    Ok(line)
}

#[cfg(test)]
mod conversation_tests {
    use super::*;

    /// How `request` fails when the server says hello, then holds on to the request for
    /// `silence` and closes the connection.
    fn unanswered(request: &Request, silence: Duration) -> String {
        let (client, server) = UnixStream::pair().unwrap();
        let serving = thread::spawn(move || {
            let mut reader = BufReader::new(server.try_clone().unwrap());
            let mut writer = server;
            receive(&mut reader).unwrap();
            send(&mut writer, &HelloReply::Hello(Hello::current())).unwrap();
            receive(&mut reader).unwrap();
            thread::sleep(silence);
        });
        let failed = converse(client, request, Duration::from_millis(200));
        serving.join().unwrap();
        let Err(Failure::Unreachable(error)) = failed else {
            panic!("no answer counts as not reaching Nightcap");
        };
        format!("{error:#}")
    }

    #[test]
    fn a_command_left_without_an_answer_says_it_may_still_apply() {
        let command = Request::Command(nightcap_protocol::Command::Off);

        let timed_out = unanswered(&command, Duration::from_millis(600));
        let closed = unanswered(&command, Duration::ZERO);

        assert!(
            timed_out.starts_with(
                "the command was sent and may still apply: Nightcap didn't answer in time"
            ),
            "{timed_out}"
        );
        assert_eq!(
            closed,
            "the command was sent and may still apply: Nightcap closed the connection without answering"
        );
    }

    #[test]
    fn a_query_left_without_an_answer_says_only_that() {
        let queries = Request::Queries(vec![Query::NightShift]);

        assert_eq!(
            unanswered(&queries, Duration::ZERO),
            "Nightcap closed the connection without answering"
        );
    }
}

// Staged cores exist only in debug builds.
#[cfg(test)]
#[cfg(debug_assertions)]
pub(crate) mod tests {
    use nightcap_core::Scenario;

    use super::*;

    /// What `report` reads from `scenario`'s core, staged in memory, with each request carried
    /// as the socket carries it, from Nightcap 1.2.0.
    pub(crate) fn staged_report(scenario: Scenario) -> Report {
        let staged = scenario.stage().unwrap();
        let Ok(mut report) = report(|request| match staged.request(request.clone()) {
            (_, Response::Ok(payload)) => Ok(payload),
            (_, response) => panic!("expected answers, got {response:?}"),
        }) else {
            panic!("the status reads its answers");
        };
        report.about.version = "1.2.0".to_owned();
        report
    }
}
