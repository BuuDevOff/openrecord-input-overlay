//! The conversation with OpenRecord: which sources there are, what is read
//! for them, and their pictures.
//!
//! What is sent back is made of settings, actions, the devices to read and
//! pixels. No message holds a key.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::Path;

use openrecord_plugin_kit::protocol::{Input, Outcome};
use openrecord_plugin_kit::sdk::{Draw, Event, PluginSession, SdkError};

use crate::draw::{message, Painter, Shown};
use crate::inputs::Inputs;
use crate::layout::{Layout, LayoutError, MAX_BYTES};
use crate::legends::Keyboard;
use crate::settings::{self, Settings, Shows};

/// The same as in `plugin.json`: OpenRecord checks.
pub const PLUGIN_ID: &str = "studio.openrecord.input-overlay";
const PLUGIN_VERSION: &str = env!("CARGO_PKG_VERSION");

/// After this many heartbeats without a picture asked, about as many seconds,
/// a source is asleep: it keeps nothing, and nothing is read for it.
const ASLEEP: u8 = 3;

/// The keyboard, the mouse, the gamepads: which are read.
type Devices = [bool; 3];

/// One source of a scene.
struct Source {
    settings: Settings,
    /// The layout, or what to say in its place.
    layout: Result<Layout, [String; 2]>,
    inputs: Option<Inputs>,
    /// Kept while the source is shown.
    painter: Option<Painter>,
    /// The message was given, hidden or not: nothing more to say.
    said: Option<bool>,
    /// Heartbeats since the last picture asked.
    quiet: u8,
}

impl Source {
    fn new(settings: Settings) -> Self {
        let layout = layout_of(&settings);
        Self {
            inputs: layout.as_ref().ok().map(Inputs::new),
            layout,
            settings,
            painter: None,
            said: None,
            quiet: ASLEEP,
        }
    }

    fn is_awake(&self) -> bool {
        self.quiet < ASLEEP
    }

    fn devices(&self) -> Devices {
        self.layout.as_ref().map_or([false; 3], Layout::devices)
    }

    fn let_go(&mut self) {
        if let Some(inputs) = &mut self.inputs {
            inputs.clear();
        }
    }

    /// Keep nothing until a picture is asked again.
    fn sleep(&mut self) {
        self.let_go();
        self.painter = None;
        self.said = None;
    }

    fn take(&mut self, now: u64, events: &[Input]) {
        if let (Ok(layout), Some(inputs)) = (&self.layout, &mut self.inputs) {
            inputs.take(layout, &self.settings, now, events);
        }
    }

    /// Answer `asked`, with nothing when nothing changed.
    fn answer<R: Read, W: Write>(
        &mut self,
        session: &mut PluginSession<R, W>,
        asked: Draw,
        hidden: bool,
        paused: bool,
    ) -> Result<(), SdkError> {
        let (Ok(layout), Some(inputs)) = (&self.layout, &mut self.inputs) else {
            return self.say(session, asked, hidden);
        };
        if self.painter.is_none() {
            self.painter = Painter::new(layout.clone(), self.settings.clone());
        }
        let Some(painter) = &mut self.painter else {
            return session.no_frame(asked);
        };
        let changed = if hidden {
            painter.blank()
        } else {
            let now = asked.time_us;
            painter.show(Shown {
                looks: inputs.looks(layout, &self.settings, now),
                lines: inputs.lines(self.settings.history, now),
                paused,
            })
        };
        if changed {
            session.frame(asked, painter.width(), painter.height(), painter.rgba())
        } else {
            session.no_frame(asked)
        }
    }

    /// Answer with what to tell the user in place of the layout.
    fn say<R: Read, W: Write>(
        &mut self,
        session: &mut PluginSession<R, W>,
        asked: Draw,
        hidden: bool,
    ) -> Result<(), SdkError> {
        let said = self.said.replace(hidden) == Some(hidden);
        let texts = self.layout.as_ref().err().filter(|_| !said);
        match texts.and_then(|texts| message(texts, &self.settings)) {
            Some((width, height, mut rgba)) => {
                if hidden {
                    rgba.fill(0);
                }
                session.frame(asked, width, height, &rgba)
            }
            None => session.no_frame(asked),
        }
    }
}

/// The layout `settings` ask for, or what to tell the user.
fn layout_of(settings: &Settings) -> Result<Layout, [String; 2]> {
    let read = match &settings.shows {
        Shows::BuiltIn(one) => {
            Layout::read(one.file(settings.keyboard != Keyboard::Qwerty).as_bytes())
        }
        Shows::File(file) if file.is_empty() => {
            return Err([
                "Choose a layout file".to_owned(),
                "Choisissez un fichier de disposition".to_owned(),
            ])
        }
        // The program starts in its data folder, where OpenRecord put the
        // file.
        Shows::File(file) => read_file(Path::new(file)),
    };
    read.map_err(LayoutError::texts)
}

/// Read the layout in `file`.
pub fn read_file(file: &Path) -> Result<Layout, LayoutError> {
    let mut bytes = Vec::new();
    std::fs::File::open(file)
        .and_then(|file| file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| LayoutError::Unreadable)?;
    Layout::read(&bytes)
}

/// The plugin.
#[derive(Default)]
struct App {
    sources: BTreeMap<u32, Source>,
    hidden: bool,
    paused: bool,
    /// What OpenRecord was asked to read.
    reads: Devices,
    /// It would not.
    refused: bool,
}

impl App {
    /// The devices the sources on screen show; none while hidden.
    fn wanted(&self) -> Devices {
        let awake = self
            .sources
            .values()
            .filter(|source| source.is_awake() && !self.hidden);
        awake.fold([false; 3], |sum, source| {
            let own = source.devices();
            [sum[0] || own[0], sum[1] || own[1], sum[2] || own[2]]
        })
    }

    /// Ask for the devices wanted, when they are others than before. A source
    /// that is hidden or asleep has let go of everything: no key stays held
    /// because its device is not read any more.
    fn read<R: Read, W: Write>(
        &mut self,
        session: &mut PluginSession<R, W>,
    ) -> Result<(), SdkError> {
        let wanted = self.wanted();
        if wanted == self.reads {
            return Ok(());
        }
        self.reads = wanted;
        let outcome = session.watch_inputs(wanted[0], wanted[1], wanted[2])?;
        self.refused = wanted != [false; 3] && outcome != Outcome::Done;
        Ok(())
    }

    fn let_go(&mut self) {
        for source in self.sources.values_mut() {
            source.let_go();
        }
    }

    fn hide(&mut self, hidden: bool) {
        self.hidden = hidden;
        if hidden {
            self.let_go();
        }
    }
}

/// Talk with OpenRecord until it asks to stop.
pub fn run<R: Read, W: Write>(input: R, output: W) -> Result<(), SdkError> {
    let mut session = PluginSession::connect(input, output, PLUGIN_ID, PLUGIN_VERSION)?;
    session.offer_settings(settings::offered())?;
    session.offer_actions(settings::actions())?;
    let mut app = App::default();
    loop {
        match session.next_event()? {
            Event::PictureSettings { picture, settings } => {
                app.sources
                    .insert(picture, Source::new(Settings::read(&settings)));
            }
            Event::PictureEnd(picture) => {
                app.sources.remove(&picture);
            }
            Event::Draw(asked) => {
                let source = app
                    .sources
                    .entry(asked.picture)
                    .or_insert_with(|| Source::new(Settings::default()));
                source.quiet = 0;
                source.answer(&mut session, asked, app.hidden, app.paused || app.refused)?;
            }
            // What was on its way when the user hid the keys is left aside.
            Event::Inputs { time_us, events } if !app.hidden && !app.paused => {
                for source in app.sources.values_mut().filter(|source| source.is_awake()) {
                    source.take(time_us, &events);
                }
            }
            Event::InputsPaused(paused) => {
                app.paused = paused;
                app.let_go();
            }
            Event::Action(action) => match action.as_str() {
                settings::HIDE => app.hide(true),
                settings::SHOW => app.hide(false),
                settings::SWITCH => app.hide(!app.hidden),
                _ => {}
            },
            Event::Tick(_) => {
                for source in app.sources.values_mut().filter(|source| source.is_awake()) {
                    source.quiet += 1;
                    if !source.is_awake() {
                        source.sleep();
                    }
                }
            }
            Event::Shutdown | Event::Closed => return Ok(()),
            _ => {}
        }
        app.read(&mut session)?;
    }
}
