//! The CLI's connection (ADR-0010): the socket's thread, which never touches the core's state: a
//! request's queries are all answered from the one snapshot the core last published, and a
//! command goes into the core's mailbox, its answer back over the socket once the core's thread
//! has decided it.

use std::fs::{self, DirBuilder, Permissions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use nightcap_protocol::{
    Hello, HelloMessage, HelloReply, IoFailure, PROTOCOL_VERSION, Request, Response,
};
use serde::{Serialize, de::DeserializeOwned};

use crate::CoreError;
use crate::server::mailbox::{Mail, Mailbox};
use crate::server::react::{Input, ReplyTo};
use crate::server::snapshot::Published;

/// How long a whole conversation may take, the core's turn at a command included: clients are
/// served one at a time, so a stuck one holds up the next.
const TIMEOUT: Duration = Duration::from_secs(5);

/// The longest line a client may send, in bytes, far beyond any request.
const LONGEST_LINE: u64 = 64 * 1024;

/// The socket a server listens on, and where it lives, which the core's thread removes on the way
/// out.
#[derive(Debug)]
pub(crate) struct Socket {
    pub(crate) listener: UnixListener,
    pub(crate) path: PathBuf,
}

/// Takes the socket at `path`, failing if another instance holds it.
pub(crate) fn bind(path: &Path) -> Result<Socket, CoreError> {
    let Some(folder) = path.parent() else {
        tracing::error!("{} has no folder", path.display());
        return Err(CoreError::Io {
            failure: IoFailure::Other,
            path: path.display().to_string(),
        });
    };
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)
        .and_then(|()| fs::set_permissions(folder, Permissions::from_mode(0o700)))
        .map_err(|error| io_error("couldn't prepare", folder, &error))?;
    if fs::symlink_metadata(path).is_ok() {
        if UnixStream::connect(path).is_ok() {
            return Err(CoreError::AlreadyRunning {
                path: path.display().to_string(),
            });
        }
        fs::remove_file(path).map_err(|error| io_error("couldn't remove stale", path, &error))?;
    }
    let listener =
        UnixListener::bind(path).map_err(|error| io_error("couldn't listen at", path, &error))?;
    Ok(Socket {
        listener,
        path: path.to_owned(),
    })
}

/// Serves `listener` on a thread of its own.
pub(crate) fn serve(
    listener: UnixListener,
    mailbox: Mailbox,
    published: Arc<Published>,
) -> Result<(), CoreError> {
    thread::Builder::new()
        .name("nightcap-ipc".to_owned())
        .spawn(move || accept(&listener, &mailbox, &published))
        .map_err(|error| {
            tracing::error!("couldn't start the IPC thread: {error}");
            CoreError::Thread {
                failure: error.kind().into(),
            }
        })?;
    Ok(())
}

fn accept(listener: &UnixListener, mailbox: &Mailbox, published: &Published) {
    for stream in listener.incoming() {
        match stream
            .and_then(|stream| converse(&stream, Instant::now() + TIMEOUT, mailbox, published))
        {
            Ok(()) => {}
            // A client that leaves before saying anything, such as another instance checking
            // whether this one is alive.
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
                tracing::debug!("IPC client hung up before answering");
            }
            Err(error) => tracing::warn!("IPC connection failed: {error}"),
        }
    }
}

/// One client's hello and request, answered by `deadline` or not at all. A command may still
/// be carried out after it.
fn converse(
    stream: &UnixStream,
    deadline: Instant,
    mailbox: &Mailbox,
    published: &Published,
) -> io::Result<()> {
    let mut reader = BufReader::new(Timed { stream, deadline });
    let mut writer = Timed { stream, deadline };

    let hello = match read_line::<HelloMessage>(&mut reader)? {
        Ok(message) => message.hello,
        Err(error) => {
            let message = error.to_string();
            return write_line(&mut writer, &HelloReply::Malformed { message });
        }
    };
    if hello.protocol != PROTOCOL_VERSION {
        return write_line(&mut writer, &HelloReply::Mismatch(Hello::current()));
    }
    write_line(&mut writer, &HelloReply::Hello(Hello::current()))?;

    let request = match read_line::<Request>(&mut reader)? {
        Ok(request) => request,
        Err(error) => {
            let message = error.to_string();
            return write_line(&mut writer, &Response::Malformed { message });
        }
    };
    let response = match request {
        Request::Queries(queries) => published.latest().answer(&queries),
        Request::Command(command) => {
            let (reply, answer) = mpsc::channel();
            mailbox
                .post(Mail::Input(Input::Command(command, ReplyTo::Cli(reply))))
                .map_err(io::Error::other)?;
            Response::from(answer.recv_timeout(left(deadline)?).map_err(|_| {
                io::Error::new(
                    io::ErrorKind::TimedOut,
                    "the core's thread didn't answer in time",
                )
            })?)
        }
    };
    write_line(&mut writer, &response)
}

/// The time left until `deadline`, or the error of having passed it.
fn left(deadline: Instant) -> io::Result<Duration> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "the conversation took too long",
        ));
    }
    Ok(left)
}

/// A client's stream whose every read and write ends by one deadline, however little each moves.
struct Timed<'a> {
    stream: &'a UnixStream,
    deadline: Instant,
}

/// macOS refuses socket options once the peer has closed its end, when no read or write waits.
fn unless_closed(set: io::Result<()>) -> io::Result<()> {
    set.or_else(|error| match error.kind() {
        io::ErrorKind::InvalidInput => Ok(()),
        _ => Err(error),
    })
}

impl Read for Timed<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        unless_closed(self.stream.set_read_timeout(Some(left(self.deadline)?)))?;
        self.stream.read(buffer)
    }
}

impl Write for Timed<'_> {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        unless_closed(self.stream.set_write_timeout(Some(left(self.deadline)?)))?;
        self.stream.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

/// Why a client's line can't be taken for a message.
#[derive(Debug, thiserror::Error)]
enum Unreadable {
    #[error("a line can't be longer than {LONGEST_LINE} bytes")]
    TooLong,
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// Reads one line; the outer error is the connection's, the inner one the message's.
fn read_line<T: DeserializeOwned>(reader: &mut impl BufRead) -> io::Result<Result<T, Unreadable>> {
    let mut line = Vec::new();
    // One byte past the longest line tells a longer one from it.
    let mut capped = reader.take(LONGEST_LINE + 1);
    if capped.read_until(b'\n', &mut line)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "the client hung up",
        ));
    }
    if capped.limit() == 0 {
        return Ok(Err(Unreadable::TooLong));
    }
    Ok(serde_json::from_slice(&line).map_err(Unreadable::from))
}

fn write_line(writer: &mut impl Write, message: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(message)?;
    line.push(b'\n');
    writer.write_all(&line)?;
    writer.flush()
}

/// `error` at `path` as the shell gets it: its kind. The log gets macOS's own reason, after what
/// start-up was `doing` there.
fn io_error(doing: &str, path: &Path, error: &io::Error) -> CoreError {
    tracing::error!("{doing} {}: {error}", path.display());
    CoreError::Io {
        failure: error.kind().into(),
        path: path.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, mpsc};
    use std::thread;
    use std::time::{Duration, Instant};

    use nightcap_protocol::{
        AllowedBrowsers, Answer, Command, Decision, Done, ExportFormat, Front, FrontWatch, Hello,
        HelloMessage, HelloReply, IoFailure, NightShift, NotificationPermission, OnOff,
        PROTOCOL_VERSION, Payload, Place, PlaceInFront, Query, Request, Response,
    };

    use super::{LONGEST_LINE, Timed, bind, converse, read_line, serve};
    use crate::server::mailbox::{Mail, Mailbox};
    use crate::server::react::{Input, ReplyTo};
    use crate::server::snapshot::{Published, Snapshot};
    use crate::server::tests::{ChannelListener, Heard, noon};
    use crate::{Cause, Core, CoreError, Fact, Outcome};

    /// The socket, in a folder that serving creates.
    fn socket_in(dir: &tempfile::TempDir) -> PathBuf {
        dir.path().join("instance").join("nightcap.sock")
    }

    /// Serves `socket` with no core's thread behind it: what reaches the mailbox waits there,
    /// and queries read a snapshot of a core at noon with nothing reported.
    fn served(socket: &Path) -> mpsc::Receiver<Mail> {
        let (mailbox, inbox) = Mailbox::new();
        let stage = noon();
        let published = Arc::new(Published::new(Snapshot::of(&stage.inner, stage.now())));
        serve(bind(socket).unwrap().listener, mailbox, published).unwrap();
        inbox
    }

    /// A core on its own thread at noon, serving `socket`, with the outcomes it tells its
    /// listener.
    fn served_core(socket: &Path) -> (Core, mpsc::Receiver<Heard>) {
        let (listener, outcomes) = ChannelListener::new();
        let stage = noon();
        let core = Core::run(
            stage.inner,
            stage.clock,
            Some(bind(socket).unwrap()),
            Arc::new(listener),
        )
        .unwrap();
        (core, outcomes)
    }

    /// Speaks the wire protocol from the client side: a hello, then at most one request.
    struct Client {
        reader: BufReader<UnixStream>,
        writer: UnixStream,
    }

    impl Client {
        fn connect(socket: &Path) -> Self {
            let stream = UnixStream::connect(socket).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            Self {
                reader: BufReader::new(stream.try_clone().unwrap()),
                writer: stream,
            }
        }

        fn send(&mut self, line: &str) {
            writeln!(self.writer, "{line}").unwrap();
        }

        fn receive<T: serde::de::DeserializeOwned>(&mut self) -> T {
            let mut line = String::new();
            self.reader.read_line(&mut line).unwrap();
            serde_json::from_str(&line).unwrap()
        }

        fn hello(&mut self, protocol: u32) -> HelloReply {
            let hello = HelloMessage {
                hello: Hello {
                    protocol,
                    version: "test".to_owned(),
                },
            };
            self.send(&serde_json::to_string(&hello).unwrap());
            self.receive()
        }
    }

    /// Sends `request` from a thread of its own, which returns the response.
    fn ask(socket: &Path, request: Request) -> thread::JoinHandle<Response> {
        let socket = socket.to_owned();
        thread::spawn(move || {
            let mut client = Client::connect(&socket);
            assert_eq!(
                client.hello(PROTOCOL_VERSION),
                HelloReply::Hello(Hello::current())
            );
            client.send(&serde_json::to_string(&request).unwrap());
            client.receive()
        })
    }

    #[test]
    fn a_client_that_hangs_up_at_once_leaves_the_server_answering() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let inbox = served(&socket);

        drop(UnixStream::connect(&socket).unwrap());

        let response = ask(&socket, Request::Command(Command::Reload));
        let Ok(Mail::Input(Input::Command(command, ReplyTo::Cli(reply)))) =
            inbox.recv_timeout(Duration::from_secs(5))
        else {
            panic!("the reload reaches the mailbox");
        };
        assert_eq!(command, Command::Reload);
        reply.send(Ok(Done::Rules(Vec::new()))).unwrap();
        assert_eq!(
            response.join().unwrap(),
            Response::Ok(Payload::Done(Done::Rules(Vec::new())))
        );
    }

    #[test]
    fn a_protocol_mismatch_is_refused_at_hello() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let inbox = served(&socket);

        let reply = Client::connect(&socket).hello(99);

        assert_eq!(reply, HelloReply::Mismatch(Hello::current()));
        assert!(
            inbox.try_recv().is_err(),
            "a refused client never reaches the core"
        );
    }

    #[test]
    fn a_malformed_request_is_refused_before_the_core() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let inbox = served(&socket);

        let mut client = Client::connect(&socket);
        client.hello(PROTOCOL_VERSION);
        client.send(r#"{"queries":["weather"]}"#);
        let response: Response = client.receive();

        assert!(
            matches!(&response, Response::Malformed { message } if message.contains("weather")),
            "{response:?}"
        );
        assert!(inbox.try_recv().is_err());
    }

    #[test]
    fn a_line_longer_than_any_request_is_refused_before_the_core() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let inbox = served(&socket);
        let mut client = Client::connect(&socket);
        client.hello(PROTOCOL_VERSION);

        // It never ends, so only the cap can answer it.
        let line = vec![b' '; usize::try_from(LONGEST_LINE).unwrap() + 1];
        client.writer.write_all(&line).unwrap();
        let response: Response = client.receive();

        assert!(
            matches!(&response, Response::Malformed { message } if message.contains("longer")),
            "{response:?}"
        );
        assert!(inbox.try_recv().is_err());
    }

    /// How a conversation with `client` ends when it may take 300 milliseconds, and how long it
    /// took, with no core's thread to answer a command.
    fn conversed(client: impl FnOnce(UnixStream) + Send + 'static) -> (std::io::Error, Duration) {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let (mailbox, _inbox) = Mailbox::new();
        let stage = noon();
        let published = Published::new(Snapshot::of(&stage.inner, stage.now()));
        let talking = thread::spawn(move || client(theirs));
        let began = Instant::now();

        let ended = converse(
            &ours,
            began + Duration::from_millis(300),
            &mailbox,
            &published,
        );

        let took = began.elapsed();
        drop(ours);
        talking.join().unwrap();
        (ended.unwrap_err(), took)
    }

    #[test]
    fn a_client_that_keeps_sending_a_little_is_dropped_at_the_conversations_deadline() {
        let (error, took) = conversed(|mut client| {
            // Five seconds of it, unless it's dropped first.
            for _ in 0..250 {
                if client.write_all(b" ").is_err() {
                    return;
                }
                thread::sleep(Duration::from_millis(20));
            }
        });

        assert!(
            matches!(
                error.kind(),
                std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
            ),
            "{error:?}"
        );
        assert!(took < Duration::from_secs(3), "{took:?}");
    }

    #[test]
    fn a_command_the_core_is_slow_to_decide_ends_at_the_conversations_deadline() {
        let (error, took) = conversed(|stream| {
            let mut client = Client {
                reader: BufReader::new(stream.try_clone().unwrap()),
                writer: stream,
            };
            client.hello(PROTOCOL_VERSION);
            client.send(&serde_json::to_string(&Request::Command(Command::Off)).unwrap());
            let mut answer = String::new();
            assert_eq!(client.reader.read_line(&mut answer).unwrap(), 0);
        });

        assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
        assert!(took < Duration::from_secs(3), "{took:?}");
    }

    #[test]
    fn what_a_client_sent_before_it_hung_up_is_still_read() {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        let sent = Request::Command(Command::Off);
        writeln!(theirs, "{}", serde_json::to_string(&sent).unwrap()).unwrap();
        drop(theirs);
        let mut reader = BufReader::new(Timed {
            stream: &ours,
            deadline: Instant::now() + Duration::from_secs(5),
        });

        assert_eq!(read_line::<Request>(&mut reader).unwrap().unwrap(), sent);
        let ended = read_line::<Request>(&mut reader).unwrap_err();

        assert_eq!(ended.kind(), std::io::ErrorKind::UnexpectedEof);
    }

    #[test]
    fn a_bad_identity_is_refused_before_the_core() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let inbox = served(&socket);

        for bad in ["domain:https://figma.com", "app:com.figma.Desktop/", "app:"] {
            let mut client = Client::connect(&socket);
            client.hello(PROTOCOL_VERSION);
            client.send(&format!(
                r#"{{"command":{{"add_rule":{{"identity":"{bad}","says":"off"}}}}}}"#
            ));
            let response: Response = client.receive();
            assert!(
                matches!(response, Response::Malformed { .. }),
                "{bad} was passed on: {response:?}"
            );
        }
        assert!(inbox.try_recv().is_err());
    }

    #[test]
    fn a_second_instance_on_the_same_socket_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let _first = served(&socket);

        let second = bind(&socket);

        assert!(matches!(second, Err(CoreError::AlreadyRunning { .. })));
    }

    #[test]
    fn a_socket_whose_folder_cant_be_made_fails_by_kind_with_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a file"), "").unwrap();
        let folder = dir.path().join("a file/Nightcap");

        let bound = bind(&folder.join("nightcap.sock"));

        assert!(
            matches!(
                &bound,
                Err(CoreError::Io { failure: IoFailure::NotAFolder, path })
                    if *path == folder.display().to_string()
            ),
            "{bound:?}"
        );
    }

    #[test]
    fn a_stale_socket_left_by_a_crash_is_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        std::fs::create_dir_all(socket.parent().unwrap()).unwrap();
        drop(UnixListener::bind(&socket).unwrap());

        let _served = served(&socket);

        assert!(UnixStream::connect(&socket).is_ok());
    }

    #[test]
    fn the_socket_folder_is_private_to_the_user() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);

        let _served = served(&socket);

        let mode = std::fs::metadata(socket.parent().unwrap())
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o700);
    }

    #[test]
    fn queries_are_answered_in_the_order_asked_from_the_snapshot_without_the_mailbox() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let (core, outcomes) = served_core(&socket);

        let response = ask(
            &socket,
            Request::Queries(vec![Query::Front, Query::NightShift]),
        );

        let Response::Ok(Payload::Answers(answers)) = response.join().unwrap() else {
            panic!("expected answers");
        };
        let [Answer::Front(front), Answer::NightShift(night_shift)] = answers.as_slice() else {
            panic!("expected what's in front, then Night Shift, got {answers:?}");
        };
        assert_eq!(
            **front,
            Front {
                app: None,
                watch: FrontWatch::NotNeeded,
                host: None,
                site: None,
                decision: Decision {
                    state: None,
                    place: Place::Everywhere,
                    reasons: Vec::new(),
                },
                places: Vec::new(),
                everywhere: PlaceInFront {
                    reset_to: None,
                    place: Place::Everywhere,
                    gives: OnOff::Off,
                    temporary: None,
                    indefinite: None,
                    base: None,
                    inherits: None,
                },
            }
        );
        assert_eq!(night_shift.state, NightShift::Unavailable);
        assert_eq!(*night_shift, core.snapshot().night_shift());
        assert!(
            outcomes.try_recv().is_err(),
            "a query reaches neither the mailbox nor the shell"
        );
    }

    #[test]
    fn a_snapshot_and_a_request_from_before_an_input_answer_as_it_was_and_after_it_the_change() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let (core, outcomes) = served_core(&socket);
        core.report(Fact::PermissionsChanged {
            browsers: AllowedBrowsers::Only(Vec::new()),
            notifications: Some(NotificationPermission::Granted),
        });
        outcomes.recv_timeout(Duration::from_secs(5)).unwrap();
        let queries = || Request::Queries(vec![Query::Preferences, Query::Checks]);
        let before = core.snapshot();
        let asked_before = ask(&socket, queries()).join().unwrap();

        core.send(Command::Websites(OnOff::On), None);
        outcomes.recv_timeout(Duration::from_secs(5)).unwrap();
        let after = core.snapshot();
        let asked_after = ask(&socket, queries()).join().unwrap();

        assert_eq!(before.preferences().website_checking.state, OnOff::Off);
        assert_eq!(after.preferences().website_checking.state, OnOff::On);
        assert_ne!(before.checks(), after.checks());
        let answers = |snapshot: &Snapshot| {
            Response::Ok(Payload::Answers(vec![
                Answer::Preferences(snapshot.preferences()),
                Answer::Checks(snapshot.checks()),
            ]))
        };
        assert_eq!(asked_before, answers(&before));
        assert_eq!(asked_after, answers(&after));
    }

    #[test]
    fn a_snapshot_and_a_request_from_before_an_input_export_the_ad_hoc_rules_as_they_were() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let (core, outcomes) = served_core(&socket);
        let add_rule = |identity: &str, says| {
            let identity = identity.parse().unwrap();
            core.send(Command::AddRule { identity, says }, None);
            outcomes.recv_timeout(Duration::from_secs(5)).unwrap();
        };
        let export = || Request::Queries(vec![Query::Export(ExportFormat::Toml)]);
        add_rule("app:com.figma.Desktop", OnOff::Off);
        let before = core.snapshot();
        let asked_before = ask(&socket, export()).join().unwrap();

        add_rule("domain:youtube.com", OnOff::On);
        let after = core.snapshot();
        let asked_after = ask(&socket, export()).join().unwrap();

        assert_eq!(
            before.export(ExportFormat::Toml),
            "[rules.off]\napp = [\"com.figma.Desktop\"]\n"
        );
        assert_eq!(
            after.export(ExportFormat::Toml),
            "[rules.off]\napp = [\"com.figma.Desktop\"]\n\n[rules.on]\ndomain = [\"youtube.com\"]\n"
        );
        let exported = |snapshot: &Snapshot| {
            Response::Ok(Payload::Answers(vec![Answer::Export(
                snapshot.export(ExportFormat::Toml),
            )]))
        };
        assert_eq!(asked_before, exported(&before));
        assert_eq!(asked_after, exported(&after));
    }

    #[test]
    fn a_cli_command_is_answered_once_decided_and_its_outcome_reaches_the_shell() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let (core, outcomes) = served_core(&socket);

        let response = ask(&socket, Request::Command(Command::Websites(OnOff::On)));

        assert!(matches!(
            response.join().unwrap(),
            Response::Ok(Payload::Done(Done::Decision(_)))
        ));
        assert_eq!(
            outcomes.recv_timeout(Duration::from_secs(5)).unwrap().0,
            Outcome::new(Cause::Command)
        );
        assert_eq!(
            core.snapshot().preferences().website_checking.state,
            OnOff::On
        );
    }

    #[test]
    fn terminating_removes_the_socket() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let (core, _outcomes) = served_core(&socket);

        assert_eq!(core.stop(), Outcome::new(Cause::Quit));

        assert!(!socket.exists());
    }
}
