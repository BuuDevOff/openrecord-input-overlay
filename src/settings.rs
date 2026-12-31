//! What the user can set on each source that shows the plugin.

use std::collections::BTreeMap;

use openrecord_plugin_kit::protocol::settings::{Choice, Label, Setting};
use openrecord_plugin_kit::protocol::OfferedAction;

use crate::layout::BuiltIn;
use crate::legends::Keyboard;

/// Which layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shows {
    BuiltIn(BuiltIn),
    /// A file of the user's, in the plugin's data folder; empty when none is
    /// chosen yet.
    File(String),
}

/// How the keys look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinName {
    Night,
    Caps,
    Paper,
    Outline,
    Own,
}

/// Red, green, blue and alpha.
pub type Rgba = [u8; 4];

/// The settings of one source.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub shows: Shows,
    pub keyboard: Keyboard,
    pub skin: SkinName,
    pub accent: Rgba,
    /// The keys and their legends, for [`SkinName::Own`].
    pub key: Rgba,
    pub ink: Rgba,
    /// A plate behind the keys.
    pub plate: bool,
    /// The side of a key, in pixels.
    pub unit: f32,
    /// Which gamepad, from 0.
    pub pad: u8,
    /// The part of a stick's way that counts as rest, 0 to 1.
    pub dead_zone: f32,
    /// How far the mouse goes in a second for the needle to be at its end.
    pub full_speed: f32,
    pub history: History,
}

/// The list of what was pressed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct History {
    pub on: bool,
    /// The keys that write are in it too.
    pub letters: bool,
    /// The most lines.
    pub rows: usize,
    /// How long a line stays, in microseconds.
    pub stays_us: u64,
}

/// The side of a key at 100 %, in pixels.
pub const UNIT: f32 = 64.0;

impl Default for Settings {
    fn default() -> Self {
        Self {
            shows: Shows::BuiltIn(BuiltIn::Gaming),
            keyboard: Keyboard::Qwerty,
            skin: SkinName::Night,
            accent: [0x7c, 0x3a, 0xed, 0xff],
            key: [0x1f, 0x29, 0x37, 0xf2],
            ink: [0xff, 0xff, 0xff, 0xff],
            plate: true,
            unit: UNIT,
            pad: 0,
            dead_zone: 0.08,
            full_speed: 2500.0,
            history: History {
                on: false,
                letters: false,
                rows: 5,
                stays_us: 4_000_000,
            },
        }
    }
}

fn color(text: &str) -> Option<Rgba> {
    let digits = text.strip_prefix('#').filter(|digits| digits.is_ascii())?;
    let part = |n: usize| {
        digits
            .get(n * 2..n * 2 + 2)
            .and_then(|two| u8::from_str_radix(two, 16).ok())
    };
    let alpha = if digits.len() == 6 { 255 } else { part(3)? };
    Some([part(0)?, part(1)?, part(2)?, alpha])
}

impl Settings {
    /// Read what OpenRecord hands over: a value for each setting offered. One
    /// that is missing or cannot be read has its first value.
    #[must_use]
    pub fn read(values: &BTreeMap<String, String>) -> Self {
        let first = Self::default();
        let value = |key: &str| values.get(key).map_or("", String::as_str);
        let on = |key: &str, first: bool| values.get(key).map_or(first, |value| value == "true");
        let number = |key: &str, least: f32, most: f32, first: f32| {
            let read = value(key)
                .parse::<f32>()
                .ok()
                .filter(|number| number.is_finite());
            read.map_or(first, |number| number.clamp(least, most))
        };
        Self {
            shows: match value("layout") {
                "file" => Shows::File(value("file").to_owned()),
                name => BuiltIn::of(name).map_or(first.shows, Shows::BuiltIn),
            },
            keyboard: match value("keyboard") {
                "azerty-fr" => Keyboard::AzertyFrance,
                "azerty-be" => Keyboard::AzertyBelgium,
                _ => Keyboard::Qwerty,
            },
            skin: match value("skin") {
                "caps" => SkinName::Caps,
                "paper" => SkinName::Paper,
                "outline" => SkinName::Outline,
                "own" => SkinName::Own,
                _ => SkinName::Night,
            },
            accent: color(value("accent")).unwrap_or(first.accent),
            key: color(value("key-color")).unwrap_or(first.key),
            ink: color(value("text-color")).unwrap_or(first.ink),
            plate: on("plate", true),
            unit: (UNIT * number("size", 50.0, 200.0, 100.0) / 100.0).round(),
            pad: number("gamepad", 1.0, 4.0, 1.0) as u8 - 1,
            dead_zone: number("dead-zone", 0.0, 40.0, 8.0) / 100.0,
            // 5 is a mouse at 800 points an inch moved three inches a second.
            full_speed: 12_500.0 / number("mouse-speed", 1.0, 20.0, 5.0),
            history: History {
                on: on("history", false),
                letters: on("history-letters", false),
                rows: number("history-rows", 1.0, 8.0, 5.0) as usize,
                stays_us: (number("history-seconds", 1.0, 10.0, 4.0) * 1e6) as u64,
            },
        }
    }
}

/// A text in English and in French.
fn label(english: &str, french: &str) -> Label {
    [("en", english), ("fr", french)]
        .map(|(language, text)| (language.to_owned(), text.to_owned()))
        .into()
}

fn choice(key: &str, name: Label, options: &[(&str, &str, &str)]) -> Setting {
    let option = |(value, english, french): &(&str, &str, &str)| Choice {
        value: (*value).to_owned(),
        label: label(english, french),
    };
    Setting::Choice {
        key: key.to_owned(),
        label: name,
        options: options.iter().map(option).collect(),
        default: options[0].0.to_owned(),
    }
}

fn toggle(key: &str, label: Label, default: bool) -> Setting {
    Setting::Toggle {
        key: key.to_owned(),
        label,
        default,
    }
}

type When<'a> = Option<(&'a str, &'a str)>;

fn owned(when: When<'_>) -> Option<(String, String)> {
    when.map(|(key, value)| (key.to_owned(), value.to_owned()))
}

fn number(key: &str, label: Label, [min, max, step, default]: [f64; 4], when: When<'_>) -> Setting {
    Setting::Number {
        key: key.to_owned(),
        label,
        min,
        max,
        step,
        default,
        only_when: owned(when),
    }
}

fn paint(key: &str, label: Label, default: &str, when: When<'_>) -> Setting {
    Setting::Color {
        key: key.to_owned(),
        label,
        default: default.to_owned(),
        only_when: owned(when),
    }
}

/// What the plugin offers when it starts.
#[must_use]
pub fn offered() -> Vec<Setting> {
    let history = Some(("history", "true"));
    let own = Some(("skin", "own"));
    vec![
        choice(
            "layout",
            label("Layout", "Disposition"),
            &[
                ("gaming", "Gaming keys", "Touches de jeu"),
                (
                    "gaming-mouse",
                    "Gaming keys and mouse",
                    "Touches de jeu et souris",
                ),
                ("full", "Full keyboard", "Clavier complet"),
                ("sixty", "60 % keyboard", "Clavier 60 %"),
                ("mouse", "Mouse", "Souris"),
                (
                    "gamepad-a",
                    "Gamepad A, sticks at two heights",
                    "Manette A, sticks décalés",
                ),
                (
                    "gamepad-b",
                    "Gamepad B, sticks side by side",
                    "Manette B, sticks alignés",
                ),
                ("file", "My layout (a file)", "Ma disposition (un fichier)"),
            ],
        ),
        Setting::File {
            key: "file".to_owned(),
            label: label("Layout file", "Fichier de disposition"),
            extensions: vec!["json".to_owned()],
            only_when: owned(Some(("layout", "file"))),
        },
        choice(
            "keyboard",
            label("Keyboard", "Clavier"),
            &[
                ("qwerty", "QWERTY", "QWERTY"),
                ("azerty-fr", "AZERTY, France", "AZERTY, France"),
                ("azerty-be", "AZERTY, Belgium", "AZERTY, Belgique"),
            ],
        ),
        choice(
            "gamepad",
            label("Gamepad", "Manette"),
            &[
                ("1", "First", "Première"),
                ("2", "Second", "Deuxième"),
                ("3", "Third", "Troisième"),
                ("4", "Fourth", "Quatrième"),
            ],
        ),
        choice(
            "skin",
            label("Look", "Apparence"),
            &[
                ("night", "Night", "Nuit"),
                ("caps", "Key caps", "Touches en relief"),
                ("paper", "Paper", "Papier"),
                ("outline", "Outline", "Contour"),
                ("own", "My colors", "Mes couleurs"),
            ],
        ),
        paint(
            "accent",
            label("Color when pressed", "Couleur à l'appui"),
            "#7c3aedff",
            None,
        ),
        paint(
            "key-color",
            label("Color of the keys", "Couleur des touches"),
            "#1f2937f2",
            own,
        ),
        paint(
            "text-color",
            label("Color of the texts", "Couleur des textes"),
            "#ffffffff",
            own,
        ),
        toggle(
            "plate",
            label("Plate behind the keys", "Plaque derrière les touches"),
            true,
        ),
        number(
            "size",
            label("Size (%)", "Taille (%)"),
            [50.0, 200.0, 5.0, 100.0],
            None,
        ),
        number(
            "mouse-speed",
            label(
                "Mouse direction: sensitivity",
                "Direction de la souris : sensibilité",
            ),
            [1.0, 20.0, 1.0, 5.0],
            None,
        ),
        number(
            "dead-zone",
            label("Sticks: dead zone (%)", "Sticks : zone morte (%)"),
            [0.0, 40.0, 1.0, 8.0],
            None,
        ),
        toggle(
            "history",
            label("History of what was pressed", "Historique des appuis"),
            false,
        ),
        toggle(
            "history-letters",
            label(
                "Letters in the history: a password typed could be read!",
                "Lettres dans l'historique : un mot de passe serait lisible !",
            ),
            false,
        ),
        number(
            "history-rows",
            label("History: lines", "Historique : lignes"),
            [1.0, 8.0, 1.0, 5.0],
            history,
        ),
        number(
            "history-seconds",
            label(
                "History: seconds on screen",
                "Historique : secondes à l'écran",
            ),
            [1.0, 10.0, 1.0, 4.0],
            history,
        ),
    ]
}

/// The user asks to hide everything.
pub const HIDE: &str = "hide";
/// The user asks to show it again.
pub const SHOW: &str = "show";
/// One shortcut for both.
pub const SWITCH: &str = "switch";

/// What the user can give a shortcut to.
#[must_use]
pub fn actions() -> Vec<OfferedAction> {
    [
        (HIDE, "Hide at once", "Masquer tout de suite"),
        (SHOW, "Show again", "Afficher de nouveau"),
        (SWITCH, "Hide or show", "Masquer ou afficher"),
    ]
    .map(|(id, english, french)| OfferedAction {
        id: id.to_owned(),
        label: label(english, french),
    })
    .into()
}

#[cfg(test)]
mod tests {
    use openrecord_plugin_kit::protocol::settings::may_be_offered;
    use openrecord_plugin_kit::protocol::Call;

    use super::*;

    fn first_value(setting: &Setting) -> (String, String) {
        match setting {
            Setting::Choice { key, default, .. } | Setting::Color { key, default, .. } => {
                (key.clone(), default.clone())
            }
            Setting::Toggle { key, default, .. } => (key.clone(), default.to_string()),
            Setting::Number { key, default, .. } => (key.clone(), default.to_string()),
            Setting::File { key, .. } => (key.clone(), String::new()),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn openrecord_accepts_what_is_offered_and_its_first_values_are_the_default() {
        assert!(may_be_offered(&offered()));
        assert!(Call::OfferActions { actions: actions() }.is_well_formed());
        let values = offered().iter().map(first_value).collect();
        assert_eq!(Settings::read(&values), Settings::default());
        assert_eq!(Settings::read(&BTreeMap::new()), Settings::default());
    }

    #[test]
    fn the_history_and_its_letters_are_off_until_the_user_turns_them_on() {
        let history = Settings::default().history;
        assert!(!history.on && !history.letters);
        let values = [("history".to_owned(), "true".to_owned())].into();
        let history = Settings::read(&values).history;
        assert!(history.on && !history.letters);
    }

    #[test]
    fn what_cannot_be_read_has_its_first_value_and_numbers_stay_in_bounds() {
        let values = [
            ("size", "1e9"),
            ("accent", "#12é"),
            ("dead-zone", "NaN"),
            ("history-rows", "900"),
            ("gamepad", "4"),
            ("layout", "none"),
        ];
        let read = Settings::read(&values.map(|(k, v)| (k.to_owned(), v.to_owned())).into());
        assert_eq!(read.unit, 128.0);
        assert_eq!(read.accent, Settings::default().accent);
        assert_eq!(read.dead_zone, 0.08);
        assert_eq!((read.history.rows, read.pad), (8, 3));
        assert_eq!(read.shows, Settings::default().shows);
        assert_eq!(color("#0a0b0c"), Some([10, 11, 12, 255]));
        assert_eq!(color("#0a0b0c0d"), Some([10, 11, 12, 13]));
    }
}
