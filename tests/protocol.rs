//! The program as OpenRecord runs it, with a host of the tests' own at the
//! other end of its pipes. Every key here is made up.

use std::collections::BTreeMap;
use std::io::{BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use openrecord_plugin_kit::protocol::{
    read_frame, write_frame, Call, HostMessage, Input, Outcome, PluginMessage, Refusal,
    PROTOCOL_VERSION,
};

struct Host {
    program: Child,
    to: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    folder: PathBuf,
    seq: u64,
    now: u64,
    /// The answer to a request to read the devices.
    allows: Outcome,
    /// What the program asked to read last.
    reads: Option<[bool; 3]>,
    /// Every message of the program, as it was written, without its pixels.
    said: Vec<String>,
}

/// A picture, or none when nothing changed.
type Answer = Option<(u32, u32, Vec<u8>)>;

impl Host {
    fn start(name: &str) -> Self {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let mut program = Command::new(env!("CARGO_BIN_EXE_input-overlay"))
            .current_dir(&folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (to, from) = (program.stdin.take(), program.stdout.take().unwrap());
        let mut host = Self {
            program,
            to,
            from: BufReader::new(from),
            folder,
            seq: 0,
            now: 1_000_000,
            allows: Outcome::Done,
            reads: None,
            said: Vec::new(),
        };
        host.send(&HostMessage::Hello {
            protocol: PROTOCOL_VERSION,
            host_api: "0.1.4".into(),
            plugin_id: "studio.openrecord.input-overlay".into(),
            granted: ["video-source", "input-events", "hotkeys"]
                .map(String::from)
                .into(),
        });
        assert!(matches!(host.hear(), PluginMessage::Welcome { .. }));
        host.settle();
        host
    }

    fn send(&mut self, message: &HostMessage) {
        write_frame(self.to.as_mut().unwrap(), message).unwrap();
    }

    fn hear(&mut self) -> PluginMessage {
        let message: PluginMessage = read_frame(&mut self.from).unwrap().expect("a message");
        self.said.push(serde_json::to_string(&message).unwrap());
        message
    }

    /// The next message that is not a request; those are answered.
    fn next(&mut self) -> PluginMessage {
        loop {
            match self.hear() {
                PluginMessage::Request { id, call } => {
                    assert!(call.is_well_formed());
                    let outcome = match call {
                        Call::WatchInputs {
                            keyboard,
                            mouse,
                            gamepads,
                        } => {
                            self.reads = Some([keyboard, mouse, gamepads]);
                            self.allows
                        }
                        Call::OfferSettings { .. } | Call::OfferActions { .. } => Outcome::Done,
                        other => panic!("{other:?}"),
                    };
                    self.send(&HostMessage::Reply { id, outcome });
                }
                other => return other,
            }
        }
    }

    /// A heartbeat: once it is answered, all that was sent before is done.
    fn settle(&mut self) {
        self.seq += 1;
        let seq = self.seq;
        self.send(&HostMessage::Ping { seq });
        assert_eq!(self.next(), PluginMessage::Pong { seq });
    }

    fn draw(&mut self, picture: u32) -> Answer {
        self.seq += 1;
        self.now += 16_000;
        let (seq, time_us) = (self.seq, self.now);
        let picture = Some(picture).filter(|n| *n > 0);
        self.send(&HostMessage::DrawFrame {
            seq,
            time_us,
            picture,
        });
        match self.next() {
            PluginMessage::NoFrame { seq: answered } => {
                assert_eq!(answered, seq);
                None
            }
            PluginMessage::VideoFrame {
                seq: answered,
                width,
                height,
                bytes,
            } => {
                assert_eq!(answered, seq);
                let mut rgba = vec![0; bytes as usize];
                self.from.read_exact(&mut rgba).unwrap();
                assert_eq!(rgba.len(), (width * height * 4) as usize);
                Some((width, height, rgba))
            }
            other => panic!("{other:?}"),
        }
    }

    fn set(&mut self, picture: u32, settings: &[(&str, &str)]) {
        let settings: BTreeMap<String, String> = settings
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        self.send(&HostMessage::PictureSettings { picture, settings });
    }

    fn inputs(&mut self, events: Vec<Input>) {
        let time_us = self.now;
        self.send(&HostMessage::Inputs { time_us, events });
    }

    fn key(&mut self, code: &str, down: bool) {
        self.inputs(vec![Input::Key {
            code: code.into(),
            down,
        }]);
    }

    fn act(&mut self, action: &str) {
        self.send(&HostMessage::Action {
            action: action.into(),
        });
    }

    /// Ask it to stop, and see that it does.
    fn stop(mut self) -> Vec<String> {
        self.send(&HostMessage::Shutdown {});
        assert_eq!(self.next(), PluginMessage::Goodbye {});
        drop(self.to.take());
        assert!(self.program.wait().unwrap().success());
        self.said
    }
}

#[test]
fn a_key_changes_the_picture_and_nothing_else_does() {
    let mut host = Host::start("key");
    assert_eq!(host.reads, None, "nothing is read before a source is shown");
    let rest = host.draw(0).expect("the first picture");
    assert_eq!(host.draw(0), None);
    host.settle();
    assert_eq!(
        host.reads,
        Some([true, false, false]),
        "the gaming keys: no mouse"
    );
    host.key("KeyW", true);
    let held = host.draw(0).expect("W is held");
    assert_ne!(held, rest);
    for _ in 0..10 {
        assert_eq!(host.draw(0), None);
    }
    host.key("KeyP", true);
    assert_eq!(host.draw(0), None, "P is not in the layout");
    host.key("KeyW", false);
    assert_eq!(host.draw(0), Some(rest));
    host.stop();
}

#[test]
fn hiding_is_at_once_reads_nothing_and_forgets_what_was_held() {
    let mut host = Host::start("hide");
    let rest = host.draw(0).unwrap();
    host.key("KeyW", true);
    host.draw(0).unwrap();
    for (hide, show) in [("hide", "show"), ("switch", "switch")] {
        host.act(hide);
        // On its way when the user hid the keys.
        host.key("KeyA", true);
        let (width, height, rgba) = host.draw(0).expect("an empty picture");
        assert_eq!((width, height), (rest.0, rest.1), "it stays in its place");
        assert!(rgba.iter().all(|byte| *byte == 0));
        assert_eq!(host.draw(0), None);
        assert_eq!(host.reads, Some([false; 3]));
        host.act(show);
        assert_eq!(host.draw(0).as_ref(), Some(&rest), "W is not held any more");
        host.settle();
        assert_eq!(host.reads, Some([true, false, false]));
    }
    host.act("hide");
    host.act("hide");
    assert!(
        host.draw(0).unwrap().2.iter().all(|byte| *byte == 0),
        "twice is still hidden"
    );
    host.stop();
}

#[test]
fn a_pause_lets_go_of_everything_and_shows_a_sign() {
    let mut host = Host::start("pause");
    let rest = host.draw(0).unwrap();
    host.key("KeyW", true);
    host.draw(0).unwrap();
    host.send(&HostMessage::InputsPaused { paused: true });
    let paused = host.draw(0).expect("the sign");
    host.key("KeyA", true);
    assert_eq!(host.draw(0), None, "nothing is taken while paused");
    let differ = rest
        .2
        .chunks(4)
        .zip(paused.2.chunks(4))
        .filter(|(one, other)| one != other);
    let share = differ.count() * 100 / (rest.2.len() / 4);
    assert!(share < 2, "only the sign: {share} %");
    host.send(&HostMessage::InputsPaused { paused: false });
    assert_eq!(host.draw(0), Some(rest));
    host.stop();
}

#[test]
fn a_host_that_refuses_the_devices_gets_the_sign_too() {
    let mut host = Host::start("refused");
    host.allows = Outcome::Refused(Refusal::NotGranted);
    let rest = host.draw(0).unwrap();
    let sign = host.draw(0).expect("the sign");
    assert_ne!(sign, rest);
    assert_eq!(host.draw(0), None);
    host.stop();
}

#[test]
fn a_source_not_shown_reads_nothing_and_sources_read_only_what_they_show() {
    let mut host = Host::start("sleep");
    host.set(1, &[("layout", "gamepad-a")]);
    host.set(2, &[("layout", "mouse")]);
    host.settle();
    assert_eq!(host.reads, None);
    host.draw(1).unwrap();
    host.settle();
    assert_eq!(host.reads, Some([false, false, true]));
    host.draw(2).unwrap();
    host.settle();
    assert_eq!(host.reads, Some([false, true, true]));
    host.send(&HostMessage::EndPicture { picture: 2 });
    host.settle();
    assert_eq!(host.reads, Some([false, false, true]));
    for _ in 0..5 {
        host.settle();
    }
    assert_eq!(host.reads, Some([false; 3]), "nobody asked for a picture");
    assert!(host.draw(1).is_some(), "the picture is whole again");
    host.settle();
    assert_eq!(host.reads, Some([false, false, true]));
    host.stop();
}

#[test]
fn a_layout_of_the_users_is_read_and_a_wrong_one_is_told() {
    let mut host = Host::start("file");
    let good = r#"{"format":"openrecord.input-layout","version":1,"name":"Two","width":2,"height":1,
        "items":[{"type":"key","x":0,"y":0,"code":"KeyJ"},{"type":"wheel","x":1,"y":0}]}"#;
    std::fs::write(host.folder.join("good.json"), good).unwrap();
    std::fs::write(host.folder.join("bad.json"), good.replace("KeyJ", "KeyÇ")).unwrap();
    let file = |name| [("layout", "file"), ("file", name)];
    host.set(1, &file("good.json"));
    host.set(2, &file("bad.json"));
    host.set(3, &file("gone.json"));
    host.set(4, &file(""));
    let (width, height, _) = host.draw(1).unwrap();
    // Two keys by one, and the margin of the plate.
    assert_eq!((width, height), (167, 103));
    host.key("KeyJ", true);
    assert!(host.draw(1).is_some());
    host.settle();
    assert_eq!(host.reads, Some([true, true, false]));
    for picture in [2, 3, 4] {
        assert!(host.draw(picture).is_some(), "a message");
        assert_eq!(host.draw(picture), None);
    }
    host.stop();
}

#[test]
fn no_key_is_ever_sent_or_written() {
    let mut host = Host::start("privacy");
    host.set(
        1,
        &[
            ("layout", "full"),
            ("history", "true"),
            ("history-letters", "true"),
        ],
    );
    host.draw(1).unwrap();
    let typed = [
        "KeyS", "KeyE", "KeyC", "KeyR", "KeyE", "KeyT", "Digit4", "Digit2", "Enter",
    ];
    for code in typed {
        host.key(code, true);
        host.draw(1);
        host.key(code, false);
        host.settle();
    }
    host.inputs(vec![
        Input::Key {
            code: "NotAKey".into(),
            down: true
        };
        64
    ]);
    host.draw(1);
    let folder = host.folder.clone();
    let said = host.stop();
    // The first messages are the settings and the actions; then only answers.
    let kinds = [
        r#""type":"pong""#,
        r#""type":"video-frame""#,
        r#""type":"no-frame""#,
    ];
    let watch = r#""op":"watch-inputs""#;
    for message in &said[4..said.len() - 1] {
        assert!(
            kinds.iter().any(|kind| message.contains(kind)) || message.contains(watch),
            "{message}"
        );
    }
    for code in typed.iter().chain(&["NotAKey"]) {
        assert!(!said.iter().any(|message| message.contains(code)), "{code}");
    }
    assert_eq!(
        std::fs::read_dir(folder).unwrap().count(),
        0,
        "no file is left"
    );
}
