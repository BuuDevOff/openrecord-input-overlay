//! What is written on a key. OpenRecord tells the place of a key and never
//! what it writes: the legend comes from the keyboard the user chose.

/// The keyboard whose legends are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyboard {
    /// QWERTY, United States.
    Qwerty,
    /// AZERTY, France.
    AzertyFrance,
    /// AZERTY, Belgium.
    AzertyBelgium,
}

/// What a key has written on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Legend {
    /// The main one.
    pub main: &'static str,
    /// Over it, with Shift.
    pub shift: Option<&'static str>,
    /// Beside it, with AltGr.
    pub third: Option<&'static str>,
}

/// A key: its place, and its legend on each keyboard, `main shift third`
/// with a space between them.
struct Key {
    code: &'static str,
    qwerty: &'static str,
    france: &'static str,
    belgium: &'static str,
}

const fn key(
    code: &'static str,
    qwerty: &'static str,
    france: &'static str,
    belgium: &'static str,
) -> Key {
    Key {
        code,
        qwerty,
        france,
        belgium,
    }
}

/// The same on the three.
const fn same(code: &'static str, legend: &'static str) -> Key {
    key(code, legend, legend, legend)
}

/// The keys that write a character. They stay out of the history unless the
/// user asks for them.
const WRITING: &[Key] = &[
    key("Backquote", "` ~", "²", "² ³"),
    key("Digit1", "1 !", "& 1", "& 1 |"),
    key("Digit2", "2 @", "é 2 ~", "é 2 @"),
    key("Digit3", "3 #", "\" 3 #", "\" 3 #"),
    key("Digit4", "4 $", "' 4 {", "' 4"),
    key("Digit5", "5 %", "( 5 [", "( 5"),
    key("Digit6", "6 ^", "- 6 |", "§ 6 ^"),
    key("Digit7", "7 &", "è 7 `", "è 7"),
    key("Digit8", "8 *", "_ 8 \\", "! 8"),
    key("Digit9", "9 (", "ç 9 ^", "ç 9 {"),
    key("Digit0", "0 )", "à 0 @", "à 0 }"),
    key("Minus", "- _", ") ° ]", ") °"),
    key("Equal", "= +", "= + }", "- _"),
    key("KeyQ", "Q", "A", "A"),
    key("KeyW", "W", "Z", "Z"),
    same("KeyE", "E"),
    same("KeyR", "R"),
    same("KeyT", "T"),
    same("KeyY", "Y"),
    same("KeyU", "U"),
    same("KeyI", "I"),
    same("KeyO", "O"),
    same("KeyP", "P"),
    key("BracketLeft", "[ {", "^ ¨", "^ ¨ ["),
    key("BracketRight", "] }", "$ £ ¤", "$ * ]"),
    key("Backslash", "\\ |", "* µ", "µ £ `"),
    key("KeyA", "A", "Q", "Q"),
    same("KeyS", "S"),
    same("KeyD", "D"),
    same("KeyF", "F"),
    same("KeyG", "G"),
    same("KeyH", "H"),
    same("KeyJ", "J"),
    same("KeyK", "K"),
    same("KeyL", "L"),
    key("Semicolon", "; :", "M", "M"),
    key("Quote", "' \"", "ù %", "ù % ´"),
    key("IntlBackslash", "\\ |", "< >", "< > \\"),
    key("KeyZ", "Z", "W", "W"),
    same("KeyX", "X"),
    same("KeyC", "C"),
    same("KeyV", "V"),
    same("KeyB", "B"),
    same("KeyN", "N"),
    key("KeyM", "M", ", ?", ", ?"),
    key("Comma", ", <", "; .", "; ."),
    key("Period", ". >", ": /", ": /"),
    key("Slash", "/ ?", "! §", "= + ~"),
    same("Numpad0", "0"),
    same("Numpad1", "1"),
    same("Numpad2", "2"),
    same("Numpad3", "3"),
    same("Numpad4", "4"),
    same("Numpad5", "5"),
    same("Numpad6", "6"),
    same("Numpad7", "7"),
    same("Numpad8", "8"),
    same("Numpad9", "9"),
    same("NumpadDecimal", "."),
    same("NumpadComma", ","),
    same("NumpadEqual", "="),
    same("NumpadAdd", "+"),
    same("NumpadSubtract", "-"),
    same("NumpadMultiply", "*"),
    same("NumpadDivide", "/"),
    same("IntlRo", "\\"),
    same("IntlYen", "|"),
];

/// The keys that write nothing, or only a space.
const NAMED: &[Key] = &[
    key("Escape", "Esc", "Échap", "Esc"),
    same("Tab", "⇥"),
    same("CapsLock", "⇪"),
    same("ShiftLeft", "⇧"),
    same("ShiftRight", "⇧"),
    same("ControlLeft", "Ctrl"),
    same("ControlRight", "Ctrl"),
    same("AltLeft", "Alt"),
    key("AltRight", "Alt", "AltGr", "AltGr"),
    same("MetaLeft", "Win"),
    same("MetaRight", "Win"),
    same("ContextMenu", "☰"),
    same("Space", "␣"),
    same("Enter", "↵"),
    same("NumpadEnter", "↵"),
    same("Backspace", "⌫"),
    key("PrintScreen", "Prt", "Impr", "Prt"),
    key("ScrollLock", "Scr", "Défil", "Scr"),
    same("Pause", "Pause"),
    key("Insert", "Ins", "Inser", "Ins"),
    key("Delete", "Del", "Suppr", "Del"),
    key("Home", "Home", "Début", "Home"),
    key("End", "End", "Fin", "End"),
    same("PageUp", "Pg↑"),
    same("PageDown", "Pg↓"),
    same("ArrowUp", "↑"),
    same("ArrowDown", "↓"),
    same("ArrowLeft", "←"),
    same("ArrowRight", "→"),
    key("NumLock", "Num", "Verr", "Num"),
    same("Fn", "Fn"),
    same("F1", "F1"),
    same("F2", "F2"),
    same("F3", "F3"),
    same("F4", "F4"),
    same("F5", "F5"),
    same("F6", "F6"),
    same("F7", "F7"),
    same("F8", "F8"),
    same("F9", "F9"),
    same("F10", "F10"),
    same("F11", "F11"),
    same("F12", "F12"),
    same("F13", "F13"),
    same("F14", "F14"),
    same("F15", "F15"),
    same("F16", "F16"),
    same("F17", "F17"),
    same("F18", "F18"),
    same("F19", "F19"),
    same("F20", "F20"),
    same("F21", "F21"),
    same("F22", "F22"),
    same("F23", "F23"),
    same("F24", "F24"),
];

/// The places of all the keys a layout may show, in the order of the tables.
pub fn codes() -> impl Iterator<Item = &'static str> {
    WRITING.iter().chain(NAMED).map(|key| key.code)
}

/// Whether the key at `code` writes a letter, a figure or a sign.
#[must_use]
pub fn writes(code: &str) -> bool {
    WRITING.iter().any(|key| key.code == code)
}

/// Whether the key at `code` is held with another one.
#[must_use]
pub fn is_modifier(code: &str) -> bool {
    ["Shift", "Control", "Alt", "Meta"].iter().any(|name| {
        code.strip_prefix(name)
            .is_some_and(|side| side == "Left" || side == "Right")
    })
}

/// What is written on the key at `code`; empty for a place that is not known.
#[must_use]
pub fn legend(code: &str, keyboard: Keyboard) -> Legend {
    let key = WRITING.iter().chain(NAMED).find(|key| key.code == code);
    let text = key.map_or("", |key| match keyboard {
        Keyboard::Qwerty => key.qwerty,
        Keyboard::AzertyFrance => key.france,
        Keyboard::AzertyBelgium => key.belgium,
    });
    let mut parts = text.split(' ');
    Legend {
        main: parts.next().unwrap_or(""),
        shift: parts.next(),
        third: parts.next(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_legend_can_be_drawn_and_no_place_is_there_twice() {
        let mut seen = BTreeSet::new();
        for key in WRITING.iter().chain(NAMED) {
            assert!(seen.insert(key.code), "{}", key.code);
            for text in [key.qwerty, key.france, key.belgium] {
                assert!(!text.is_empty() && text.split(' ').count() <= 3);
                assert!(text.chars().all(crate::font::knows), "{text}");
            }
        }
    }

    #[test]
    fn a_place_has_another_letter_on_another_keyboard() {
        let main = |code, keyboard| legend(code, keyboard).main;
        use Keyboard::{AzertyBelgium, AzertyFrance, Qwerty};
        let moves = ["KeyW", "KeyA", "KeyS", "KeyD"];
        assert_eq!(moves.map(|code| main(code, Qwerty)), ["W", "A", "S", "D"]);
        assert_eq!(
            moves.map(|code| main(code, AzertyFrance)),
            ["Z", "Q", "S", "D"]
        );
        assert_eq!(
            moves.map(|code| main(code, AzertyBelgium)),
            ["Z", "Q", "S", "D"]
        );
        assert_eq!(main("Semicolon", AzertyFrance), "M");
        // Where the two AZERTY differ.
        assert_eq!(main("Equal", AzertyFrance), "=");
        assert_eq!(main("Equal", AzertyBelgium), "-");
        assert_eq!(main("Digit6", AzertyBelgium), "§");
        assert_eq!(main("Slash", AzertyBelgium), "=");
        assert_eq!(legend("Digit2", AzertyBelgium).third, Some("@"));
        assert_eq!(legend("Digit0", AzertyFrance).third, Some("@"));
        assert_eq!(main("Nowhere", Qwerty), "");
    }

    #[test]
    fn letters_figures_and_signs_write_and_the_others_do_not() {
        for code in [
            "KeyA",
            "Digit4",
            "Numpad4",
            "Slash",
            "IntlBackslash",
            "IntlYen",
        ] {
            assert!(writes(code), "{code}");
        }
        for code in ["Space", "Enter", "ShiftLeft", "F5", "ArrowUp"] {
            assert!(!writes(code), "{code}");
        }
        assert!(is_modifier("ShiftLeft") && is_modifier("AltRight"));
        assert!(!is_modifier("Space") && !is_modifier("Shift"));
    }
}
