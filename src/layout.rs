//! The layouts: which keys, buttons and sticks are shown, and where. Those of
//! the plugin and those of the user are the same JSON, read by the same rules:
//! `docs/layout-format.md`.

use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{font, legends};

/// What the first field of a file says.
pub const FORMAT: &str = "openrecord.input-layout";
/// The version of the format.
pub const VERSION: u32 = 1;
/// The largest file, in bytes.
pub const MAX_BYTES: usize = 64 * 1024;
/// The largest layout, in keys.
pub const MAX_WIDTH: f32 = 26.0;
/// Its height.
pub const MAX_HEIGHT: f32 = 14.0;
/// Most things in a layout.
pub const MAX_ITEMS: usize = 160;
/// The smallest thing, in keys.
pub const MIN_SIDE: f32 = 0.2;
/// The longest label, in characters.
pub const MAX_LABEL: usize = 8;
/// The longest name, in characters.
pub const MAX_NAME: usize = 40;

/// A layout.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    /// [`FORMAT`].
    pub format: String,
    /// [`VERSION`].
    pub version: u32,
    /// What it is.
    pub name: String,
    /// How wide it is: 1 is the side of a key.
    pub width: f32,
    /// How high it is.
    pub height: f32,
    /// What it shows; the last ones are over the first ones.
    pub items: Vec<Item>,
}

/// One thing shown.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    /// What it is.
    #[serde(rename = "type")]
    pub kind: Kind,
    /// From the left.
    pub x: f32,
    /// From the top.
    pub y: f32,
    /// How wide it is, 1 when it is left out.
    #[serde(default = "one")]
    pub w: f32,
    /// How high it is, 1 when it is left out.
    #[serde(default = "one")]
    pub h: f32,
    /// Which key or button: the place of a key, the number of a button of the
    /// mouse, the name of a button of the gamepad, the side of a stick or of a
    /// trigger, the drawing of a body.
    #[serde(default)]
    pub code: String,
    /// What is written on it, in place of its own legend.
    #[serde(default)]
    pub label: Option<String>,
    /// Its outline, when it is not a plain key.
    #[serde(default)]
    pub shape: Option<Shape>,
}

const fn one() -> f32 {
    1.0
}

/// What an item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A key of the keyboard.
    Key,
    /// A button of the mouse.
    MouseButton,
    /// The wheel of the mouse, and its button.
    Wheel,
    /// Where the mouse goes.
    MouseMove,
    /// A button of the gamepad.
    PadButton,
    /// A stick of the gamepad, and its button.
    Stick,
    /// A trigger of the gamepad.
    Trigger,
    /// The drawing of a mouse or of a gamepad, behind the rest.
    Body,
}

/// The outline of a key or of a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Shape {
    /// A circle.
    Round,
    /// The Enter key of European keyboards, two rows high.
    IsoEnter,
}

const MOUSE_BUTTONS: [&str; 5] = ["1", "2", "3", "4", "5"];
const PAD_BUTTONS: [&str; 13] = [
    "south", "east", "west", "north", "l1", "r1", "select", "start", "guide", "up", "down", "left",
    "right",
];
const SIDES: [&str; 2] = ["left", "right"];
/// The drawings.
const BODIES: [&str; 3] = ["mouse", "pad-a", "pad-b"];

impl Kind {
    /// Its name in a file.
    fn name(self) -> &'static str {
        match self {
            Self::Key => "key",
            Self::MouseButton => "mouse-button",
            Self::Wheel => "wheel",
            Self::MouseMove => "mouse-move",
            Self::PadButton => "pad-button",
            Self::Stick => "stick",
            Self::Trigger => "trigger",
            Self::Body => "body",
        }
    }

    const ALL: [Self; 8] = [
        Self::Key,
        Self::MouseButton,
        Self::Wheel,
        Self::MouseMove,
        Self::PadButton,
        Self::Stick,
        Self::Trigger,
        Self::Body,
    ];

    /// The codes it takes; none for one without a code.
    fn codes(self) -> Vec<&'static str> {
        match self {
            Self::Key => legends::codes().collect(),
            Self::MouseButton => MOUSE_BUTTONS.to_vec(),
            Self::PadButton => PAD_BUTTONS.to_vec(),
            Self::Stick | Self::Trigger => SIDES.to_vec(),
            Self::Body => BODIES.to_vec(),
            Self::Wheel | Self::MouseMove => Vec::new(),
        }
    }

    const fn takes_a_label(self) -> bool {
        matches!(
            self,
            Self::Key | Self::MouseButton | Self::PadButton | Self::Trigger
        )
    }

    const fn takes(self, shape: Shape) -> bool {
        match shape {
            Shape::Round => matches!(self, Self::Key | Self::PadButton),
            Shape::IsoEnter => matches!(self, Self::Key),
        }
    }
}

/// Why a file is not a layout. It says where, and repeats nothing the file
/// holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutError {
    /// The file cannot be read.
    Unreadable,
    /// It is over [`MAX_BYTES`].
    TooLarge,
    /// It is not JSON of this format, at this line.
    NotTheFormat(usize),
    /// It is not a layout, by its first fields.
    AnotherFile,
    /// It is of a later version.
    AnotherVersion,
    /// The name is empty, too long, or has a sign that cannot be written.
    Name,
    /// The size is out of bounds.
    Size,
    /// There is no item, or too many.
    Count,
    /// This item, counted from 1, is outside the layout or too small.
    Place(usize),
    /// This one names no key or button known.
    Code(usize),
    /// This one is there twice.
    Twice(usize),
    /// This one has a label too long, or that cannot be drawn.
    Label(usize),
    /// This one cannot have this outline.
    Shape(usize),
}

impl LayoutError {
    /// In English, then in French.
    #[must_use]
    pub fn texts(self) -> [String; 2] {
        let both = |english: &str, french: &str| [english.to_owned(), french.to_owned()];
        let item = |n: usize, english: &str, french: &str| {
            [
                format!("Item {n}: {english}"),
                format!("Élément {n} : {french}"),
            ]
        };
        match self {
            Self::Unreadable => both("The file cannot be read", "Le fichier est illisible"),
            Self::TooLarge => both("The file is over 64 KiB", "Le fichier dépasse 64 Kio"),
            Self::NotTheFormat(line) => [
                format!("Line {line}: not in the layout format"),
                format!("Ligne {line} : hors du format des dispositions"),
            ],
            Self::AnotherFile => both(
                "This file is not a layout",
                "Ce fichier n'est pas une disposition",
            ),
            Self::AnotherVersion => both(
                "This layout needs a later version",
                "Cette disposition demande une version plus récente",
            ),
            Self::Name => both("The name does not fit", "Le nom ne convient pas"),
            Self::Size => both("The size is out of bounds", "La taille est hors limites"),
            Self::Count => both(
                "A layout has 1 to 160 items",
                "Une disposition a de 1 à 160 éléments",
            ),
            Self::Place(n) => item(
                n,
                "outside the layout, or too small",
                "hors du cadre ou trop petit",
            ),
            Self::Code(n) => item(n, "unknown code", "code inconnu"),
            Self::Twice(n) => item(n, "already there", "déjà présent"),
            Self::Label(n) => item(
                n,
                "label too long or not drawable",
                "texte trop long ou impossible",
            ),
            Self::Shape(n) => item(n, "shape not possible here", "forme impossible ici"),
        }
    }
}

impl fmt::Display for LayoutError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.texts()[0])
    }
}

impl std::error::Error for LayoutError {}

impl Layout {
    /// Read a layout, strictly: a field that is not known, a code that is not
    /// known or a thing out of the frame refuses the whole file.
    pub fn read(bytes: &[u8]) -> Result<Self, LayoutError> {
        if bytes.len() > MAX_BYTES {
            return Err(LayoutError::TooLarge);
        }
        // The first fields, before the rest is held to this version.
        #[derive(Deserialize)]
        struct Envelope {
            format: Option<Value>,
            version: Option<Value>,
        }
        let not_json = |error: serde_json::Error| LayoutError::NotTheFormat(error.line().max(1));
        let envelope: Envelope = serde_json::from_slice(bytes).map_err(not_json)?;
        if envelope.format != Some(json!(FORMAT)) {
            return Err(LayoutError::AnotherFile);
        }
        if envelope
            .version
            .and_then(|version| version.as_u64())
            .is_some_and(|version| version > 1)
        {
            return Err(LayoutError::AnotherVersion);
        }
        let layout: Self = serde_json::from_slice(bytes).map_err(not_json)?;
        layout.check()?;
        Ok(layout)
    }

    fn check(&self) -> Result<(), LayoutError> {
        if self.version != VERSION {
            return Err(LayoutError::AnotherVersion);
        }
        let name = self.name.chars().count();
        if !(1..=MAX_NAME).contains(&name) || self.name.chars().any(char::is_control) {
            return Err(LayoutError::Name);
        }
        let fits = |side: f32, most: f32| side.is_finite() && (1.0..=most).contains(&side);
        if !fits(self.width, MAX_WIDTH) || !fits(self.height, MAX_HEIGHT) {
            return Err(LayoutError::Size);
        }
        if !(1..=MAX_ITEMS).contains(&self.items.len()) {
            return Err(LayoutError::Count);
        }
        let mut seen = BTreeSet::new();
        for (n, item) in self.items.iter().enumerate() {
            item.check(self.width, self.height, n + 1)?;
            if !seen.insert((item.kind.name(), item.code.as_str())) {
                return Err(LayoutError::Twice(n + 1));
            }
        }
        Ok(())
    }

    /// Which devices it shows: the keyboard, the mouse, the gamepads.
    #[must_use]
    pub fn devices(&self) -> [bool; 3] {
        let any = |kinds: &[Kind]| self.items.iter().any(|item| kinds.contains(&item.kind));
        [
            any(&[Kind::Key]),
            any(&[Kind::MouseButton, Kind::Wheel, Kind::MouseMove]),
            any(&[Kind::PadButton, Kind::Stick, Kind::Trigger]),
        ]
    }
}

impl Item {
    fn check(&self, width: f32, height: f32, n: usize) -> Result<(), LayoutError> {
        let numbers = [self.x, self.y, self.w, self.h]
            .iter()
            .all(|side| side.is_finite());
        // A little more than the frame: sums of decimals are not exact.
        let inside = self.x >= 0.0
            && self.y >= 0.0
            && self.x + self.w <= width + 0.001
            && self.y + self.h <= height + 0.001;
        if !numbers || !inside || self.w < MIN_SIDE || self.h < MIN_SIDE {
            return Err(LayoutError::Place(n));
        }
        let codes = self.kind.codes();
        let known = if codes.is_empty() {
            self.code.is_empty()
        } else {
            codes.contains(&self.code.as_str())
        };
        if !known {
            return Err(LayoutError::Code(n));
        }
        if let Some(label) = &self.label {
            let drawable = label.chars().all(font::knows);
            if !self.kind.takes_a_label() || label.chars().count() > MAX_LABEL || !drawable {
                return Err(LayoutError::Label(n));
            }
        }
        if self.shape.is_some_and(|shape| !self.kind.takes(shape)) {
            return Err(LayoutError::Shape(n));
        }
        Ok(())
    }
}

/// The layouts of the plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltIn {
    Full,
    Sixty,
    Gaming,
    GamingMouse,
    Mouse,
    PadA,
    PadB,
}

impl BuiltIn {
    pub const ALL: [Self; 7] = [
        Self::Full,
        Self::Sixty,
        Self::Gaming,
        Self::GamingMouse,
        Self::Mouse,
        Self::PadA,
        Self::PadB,
    ];

    /// Its name in the settings and on the command line.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Sixty => "sixty",
            Self::Gaming => "gaming",
            Self::GamingMouse => "gaming-mouse",
            Self::Mouse => "mouse",
            Self::PadA => "gamepad-a",
            Self::PadB => "gamepad-b",
        }
    }

    /// The one of this name.
    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.name() == name)
    }

    /// Its file. An American keyboard has one key less than a European one
    /// and another Enter: `iso` picks the European one.
    #[must_use]
    pub const fn file(self, iso: bool) -> &'static str {
        match (self, iso) {
            (Self::Full, false) => include_str!("../layouts/full-ansi.json"),
            (Self::Full, true) => include_str!("../layouts/full-iso.json"),
            (Self::Sixty, false) => include_str!("../layouts/sixty-ansi.json"),
            (Self::Sixty, true) => include_str!("../layouts/sixty-iso.json"),
            (Self::Gaming, _) => include_str!("../layouts/gaming.json"),
            (Self::GamingMouse, _) => include_str!("../layouts/gaming-mouse.json"),
            (Self::Mouse, _) => include_str!("../layouts/mouse.json"),
            (Self::PadA, _) => include_str!("../layouts/gamepad-a.json"),
            (Self::PadB, _) => include_str!("../layouts/gamepad-b.json"),
        }
    }
}

/// The JSON Schema of the format, made from the rules above: an editor can
/// check a file with it. `docs/layout.schema.json` is this.
#[must_use]
pub fn schema() -> Value {
    let side = |least: f32, most: f32| json!({"type": "number", "minimum": least, "maximum": most});
    let items: Vec<Value> = Kind::ALL
        .into_iter()
        .map(|kind| {
            let mut fields = json!({
                "type": {"const": kind.name()},
                "x": side(0.0, MAX_WIDTH),
                "y": side(0.0, MAX_HEIGHT),
                "w": side(MIN_SIDE, MAX_WIDTH),
                "h": side(MIN_SIDE, MAX_HEIGHT),
            });
            let mut needed = vec!["type", "x", "y"];
            if !kind.codes().is_empty() {
                fields["code"] = json!({"enum": kind.codes()});
                needed.push("code");
            }
            if kind.takes_a_label() {
                fields["label"] = json!({"type": "string", "maxLength": MAX_LABEL});
            }
            let shapes: Vec<Shape> = [Shape::Round, Shape::IsoEnter]
                .into_iter()
                .filter(|shape| kind.takes(*shape))
                .collect();
            if !shapes.is_empty() {
                fields["shape"] = json!({"enum": shapes});
            }
            json!({
                "type": "object",
                "properties": fields,
                "required": needed,
                "additionalProperties": false,
            })
        })
        .collect();
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "A layout of OR Input Overlay",
        "type": "object",
        "properties": {
            "format": {"const": FORMAT},
            "version": {"const": VERSION},
            "name": {"type": "string", "minLength": 1, "maxLength": MAX_NAME},
            "width": side(1.0, MAX_WIDTH),
            "height": side(1.0, MAX_HEIGHT),
            "items": {
                "type": "array",
                "minItems": 1,
                "maxItems": MAX_ITEMS,
                "items": {"oneOf": items},
            },
        },
        "required": ["format", "version", "name", "width", "height", "items"],
        "additionalProperties": false,
    })
}

#[cfg(test)]
mod tests;
