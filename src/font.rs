//! The letters and signs of the key caps, drawn as strokes: no font file is
//! needed, and every computer shows the same picture.
//!
//! A glyph is 100 high from the top of a capital to the line it stands on.

use tiny_skia::{Path, PathBuilder, Transform};

/// The space between two glyphs, the thickness of the strokes included.
const BETWEEN: f32 = 27.0;
const SPACE: f32 = 34.0;
/// The thickness of a stroke.
pub const STROKE: f32 = 12.5;

/// Append `path` to `out`, moved and scaled. Commands: `M x y`, `L x y`,
/// `C x1 y1 x2 y2 x y`, `Z`, and `A cx cy rx ry from to`, an arc in degrees
/// (0 right, 90 down) joined to what comes before it. After `Z`, `A` starts
/// anew where the arc starts. What cannot be read ends the path.
pub fn append(out: &mut PathBuilder, path: &str, place: Transform) {
    let point = |x: f32, y: f32| {
        let mut at = tiny_skia::Point::from_xy(x, y);
        place.map_point(&mut at);
        at
    };
    let mut open = false;
    let mut words = path.split_ascii_whitespace();
    while let Some(command) = words.next() {
        let mut n = || words.next().and_then(|word| word.parse::<f32>().ok());
        match command {
            "M" | "L" => {
                let (Some(x), Some(y)) = (n(), n()) else {
                    return;
                };
                let at = point(x, y);
                if command == "M" {
                    out.move_to(at.x, at.y);
                } else {
                    out.line_to(at.x, at.y);
                }
                open = true;
            }
            "C" => {
                let mut v = [0.0; 6];
                for value in &mut v {
                    let Some(read) = n() else { return };
                    *value = read;
                }
                let (a, b, c) = (point(v[0], v[1]), point(v[2], v[3]), point(v[4], v[5]));
                out.cubic_to(a.x, a.y, b.x, b.y, c.x, c.y);
            }
            "A" => {
                let mut v = [0.0; 6];
                for value in &mut v {
                    let Some(read) = n() else { return };
                    *value = read;
                }
                arc(out, v, open, &point);
                open = true;
            }
            _ => {
                out.close();
                open = false;
            }
        }
    }
}

fn arc(
    out: &mut PathBuilder,
    [cx, cy, rx, ry, from, to]: [f32; 6],
    joined: bool,
    point: &dyn Fn(f32, f32) -> tiny_skia::Point,
) {
    let parts = ((to - from).abs() / 45.0).ceil().max(1.0);
    let step = (to - from).to_radians() / parts;
    let handle = 4.0 / 3.0 * (step / 4.0).tan();
    let mut angle = from.to_radians();
    let start = point(cx + rx * angle.cos(), cy + ry * angle.sin());
    if joined {
        out.line_to(start.x, start.y);
    } else {
        out.move_to(start.x, start.y);
    }
    for _ in 0..parts as usize {
        let next = angle + step;
        let (s0, c0, s1, c1) = (angle.sin(), angle.cos(), next.sin(), next.cos());
        let a = point(cx + rx * (c0 - handle * s0), cy + ry * (s0 + handle * c0));
        let b = point(cx + rx * (c1 + handle * s1), cy + ry * (s1 - handle * c1));
        let c = point(cx + rx * c1, cy + ry * s1);
        out.cubic_to(a.x, a.y, b.x, b.y, c.x, c.y);
        angle = next;
    }
}

/// A glyph: its width and its strokes.
fn plain(sign: char) -> Option<(f32, &'static str)> {
    Some(match sign {
        'A' => (78.0, "M 0 100 L 39 0 L 78 100 M 13 67 L 65 67"),
        'B' => (66.0, "M 0 48 L 0 0 L 34 0 A 34 24 25 24 -90 90 L 0 48 L 0 100 L 38 100 A 38 74 28 26 90 -90 L 30 48"),
        'C' => (72.0, "A 42 50 42 50 -48 -312"),
        'D' => (72.0, "M 0 0 L 0 100 L 26 100 A 26 50 46 50 90 -90 Z"),
        'E' => (56.0, "M 56 0 L 0 0 L 0 100 L 56 100 M 0 48 L 48 48"),
        'F' => (54.0, "M 54 0 L 0 0 L 0 100 M 0 50 L 46 50"),
        'G' => (80.0, "A 42 50 42 50 -50 -358 L 48 52"),
        'H' => (70.0, "M 0 0 L 0 100 M 70 0 L 70 100 M 0 48 L 70 48"),
        'I' => (0.0, "M 0 0 L 0 100"),
        'J' => (46.0, "M 46 0 L 46 74 A 23 74 23 26 0 150"),
        'K' => (66.0, "M 0 0 L 0 100 M 62 0 L 0 62 M 23 40 L 66 100"),
        'L' => (52.0, "M 0 0 L 0 100 L 52 100"),
        'M' => (86.0, "M 0 100 L 0 0 L 43 62 L 86 0 L 86 100"),
        'N' => (72.0, "M 0 100 L 0 0 L 72 100 L 72 0"),
        'O' => (86.0, "A 43 50 43 50 0 360 Z"),
        'P' => (62.0, "M 0 100 L 0 0 L 34 0 A 34 28 28 28 -90 90 L 0 56"),
        'Q' => (88.0, "A 43 50 43 50 0 360 Z M 56 72 L 86 102"),
        'R' => (66.0, "M 0 100 L 0 0 L 34 0 A 34 28 28 28 -90 90 L 0 56 M 34 56 L 66 100"),
        'S' => (64.0, "M 61 19 C 56 6 46 0 33 0 C 14 0 3 10 3 25 C 3 42 18 46 33 50 C 51 54 64 59 64 75 C 64 91 51 100 33 100 C 16 100 5 93 0 79"),
        'T' => (70.0, "M 0 0 L 70 0 M 35 0 L 35 100"),
        'U' => (70.0, "M 0 0 L 0 65 A 35 65 35 35 180 0 L 70 0"),
        'V' => (78.0, "M 0 0 L 39 100 L 78 0"),
        'W' => (112.0, "M 0 0 L 28 100 L 56 8 L 84 100 L 112 0"),
        'X' => (72.0, "M 0 0 L 72 100 M 72 0 L 0 100"),
        'Y' => (74.0, "M 0 0 L 37 52 L 74 0 M 37 52 L 37 100"),
        'Z' => (66.0, "M 2 0 L 66 0 L 0 100 L 66 100"),
        'a' => (54.0, "A 27 66 27 34 0 360 Z M 54 32 L 54 100"),
        'b' => (54.0, "A 27 66 27 34 0 360 Z M 0 0 L 0 100"),
        'c' => (46.0, "A 27 66 27 34 -48 -312"),
        'd' => (54.0, "A 27 66 27 34 0 360 Z M 54 0 L 54 100"),
        'e' => (54.0, "M 1 65 L 54 65 A 27 66 27 34 0 -310"),
        'f' => (32.0, "M 34 2 C 18 -3 13 8 13 22 L 13 100 M 0 36 L 30 36"),
        'g' => (54.0, "A 27 66 27 34 0 360 Z M 54 32 L 54 100 A 27 102 27 26 0 150"),
        'h' => (48.0, "M 0 0 L 0 100 M 0 58 A 24 58 24 26 180 360 L 48 100"),
        'i' => (0.0, "M 0 34 L 0 100 M 0 6 L 0 7"),
        'ı' => (0.0, "M 0 34 L 0 100"),
        'j' => (12.0, "M 12 34 L 12 108 C 12 122 6 128 -4 127 M 12 6 L 12 7"),
        'k' => (46.0, "M 0 0 L 0 100 M 42 34 L 0 74 M 16 60 L 46 100"),
        'l' => (0.0, "M 0 0 L 0 100"),
        'm' => (80.0, "M 0 34 L 0 100 M 0 54 A 20 54 20 22 180 360 L 40 100 M 40 54 A 60 54 20 22 180 360 L 80 100"),
        'n' => (48.0, "M 0 34 L 0 100 M 0 58 A 24 58 24 26 180 360 L 48 100"),
        'o' => (56.0, "A 28 66 28 34 0 360 Z"),
        'p' => (54.0, "A 27 66 27 34 0 360 Z M 0 34 L 0 128"),
        'q' => (54.0, "A 27 66 27 34 0 360 Z M 54 34 L 54 128"),
        'r' => (28.0, "M 0 34 L 0 100 M 0 62 C 2 42 14 32 30 34"),
        's' => (45.0, "M 43 44 C 39 36 32 32 23 32 C 10 32 2 39 2 49 C 2 60 12 63 23 65 C 36 67 45 71 45 82 C 45 93 36 100 23 100 C 11 100 3 95 0 87"),
        't' => (32.0, "M 13 10 L 13 82 C 13 96 20 101 33 98 M 0 36 L 32 36"),
        'u' => (48.0, "M 0 34 L 0 74 A 24 74 24 26 180 0 L 48 34 M 48 34 L 48 100"),
        'v' => (50.0, "M 0 34 L 25 100 L 50 34"),
        'w' => (76.0, "M 0 34 L 19 100 L 38 38 L 57 100 L 76 34"),
        'x' => (48.0, "M 0 34 L 48 100 M 48 34 L 0 100"),
        'y' => (52.0, "M 0 34 L 27 98 M 52 34 L 24 108 C 20 120 12 128 2 127"),
        'z' => (46.0, "M 2 34 L 46 34 L 0 100 L 46 100"),
        '0' => (64.0, "A 32 50 32 50 0 360 Z"),
        '1' => (28.0, "M 0 22 L 28 0 L 28 100"),
        '2' => (62.0, "A 31 29 29 29 190 396 L 0 100 L 62 100"),
        '3' => (60.0, "A 29 24 25 24 205 450 L 22 48 M 29 48 A 29 74 30 26 -90 155"),
        '4' => (66.0, "M 48 100 L 48 0 L 0 70 L 66 70"),
        '5' => (60.0, "M 54 0 L 12 0 L 8 42 A 28 67 31 33 230 505"),
        '6' => (62.0, "A 31 68 31 32 0 360 Z M 48 0 C 26 14 0 40 0 68"),
        '7' => (58.0, "M 0 0 L 58 0 L 20 100"),
        '8' => (60.0, "A 30 24 25 24 0 360 Z A 30 74 30 26 0 360 Z"),
        '9' => (62.0, "A 31 32 31 32 0 360 Z M 14 100 C 36 86 62 60 62 32"),
        '.' => (0.0, "M 0 98 L 0 99"),
        ',' => (6.0, "M 6 95 L 0 116"),
        ':' => (0.0, "M 0 44 L 0 45 M 0 94 L 0 95"),
        ';' => (6.0, "M 6 44 L 6 45 M 6 93 L 0 114"),
        '!' => (0.0, "M 0 0 L 0 64 M 0 97 L 0 98"),
        '?' => (50.0, "A 25 26 25 26 190 405 C 34 54 25 56 25 70 M 25 97 L 25 98"),
        '\'' => (0.0, "M 0 0 L 0 26"),
        '"' => (24.0, "M 0 0 L 0 26 M 24 0 L 24 26"),
        '(' => (20.0, "M 20 -8 C -7 24 -7 84 20 114"),
        ')' => (20.0, "M 0 -8 C 27 24 27 84 0 114"),
        '[' => (22.0, "M 22 -8 L 0 -8 L 0 112 L 22 112"),
        ']' => (22.0, "M 0 -8 L 22 -8 L 22 112 L 0 112"),
        '{' => (28.0, "M 28 -8 C 6 -8 14 14 14 34 C 14 46 8 52 0 52 C 8 52 14 58 14 70 C 14 90 6 112 28 112"),
        '}' => (28.0, "M 0 -8 C 22 -8 14 14 14 34 C 14 46 20 52 28 52 C 20 52 14 58 14 70 C 14 90 22 112 0 112"),
        '/' => (44.0, "M 44 -4 L 0 106"),
        '\\' => (44.0, "M 0 -4 L 44 106"),
        '|' => (0.0, "M 0 -8 L 0 112"),
        '-' => (38.0, "M 0 56 L 38 56"),
        '_' => (58.0, "M 0 106 L 58 106"),
        '+' => (56.0, "M 28 28 L 28 84 M 0 56 L 56 56"),
        '=' => (54.0, "M 0 42 L 54 42 M 0 70 L 54 70"),
        '<' => (48.0, "M 48 26 L 0 56 L 48 86"),
        '>' => (48.0, "M 0 26 L 48 56 L 0 86"),
        '*' => (44.0, "M 22 4 L 22 54 M 0 17 L 44 41 M 44 17 L 0 41"),
        '#' => (68.0, "M 24 4 L 14 96 M 56 4 L 46 96 M 4 34 L 68 34 M 0 66 L 64 66"),
        '$' => (60.0, "M 57 24 C 52 13 43 8 31 8 C 13 8 3 16 3 29 C 3 43 17 47 31 50 C 48 53 60 58 60 72 C 60 86 48 93 31 93 C 15 93 5 87 0 75 M 31 -8 L 31 109"),
        '%' => (86.0, "A 17 21 17 21 0 360 Z A 69 79 17 21 0 360 Z M 72 0 L 14 100"),
        '&' => (76.0, "M 76 100 L 18 34 C 8 20 14 0 33 0 C 52 0 58 18 46 31 C 36 42 0 50 0 75 C 0 106 56 112 70 58"),
        '@' => (94.0, "A 47 53 18 20 0 360 Z M 65 34 L 65 62 C 65 80 91 80 93 50 A 47 50 46 50 0 -300"),
        '^' => (44.0, "M 0 26 L 22 0 L 44 26"),
        '`' => (18.0, "M 0 0 L 18 18"),
        '´' => (18.0, "M 18 0 L 0 18"),
        '¨' => (28.0, "M 0 8 L 0 9 M 28 8 L 28 9"),
        '~' => (52.0, "M 0 62 C 8 42 20 46 26 54 C 32 62 44 68 52 48"),
        '°' => (30.0, "A 15 15 15 15 0 360 Z"),
        '²' => (34.0, "A 17 16 16 16 190 396 L 0 54 L 34 54"),
        '³' => (34.0, "A 16 13 14 13 205 450 M 16 26 A 16 41 17 15 -90 155"),
        '£' => (58.0, "M 54 20 C 48 2 18 -4 17 24 C 16 46 28 66 12 100 M 0 100 L 58 100 M 2 52 L 42 52"),
        '€' => (68.0, "A 44 50 36 50 -48 -312 M 0 40 L 48 40 M 0 62 L 44 62"),
        '¤' => (60.0, "A 30 50 18 18 0 360 Z M 4 24 L 16 36 M 56 24 L 44 36 M 4 76 L 16 64 M 56 76 L 44 64"),
        'µ' => (48.0, "M 0 34 L 0 128 M 0 74 A 24 74 24 26 180 0 L 48 34 M 48 34 L 48 100"),
        '§' => (44.0, "M 41 12 C 37 3 28 -2 18 0 C 4 3 2 18 14 27 C 24 34 44 42 44 57 C 44 66 38 71 31 72 M 3 90 C 7 99 16 104 26 102 C 40 99 42 84 30 75 C 20 68 0 60 0 45 C 0 36 6 31 13 30"),
        '×' => (42.0, "M 0 38 L 42 80 M 42 38 L 0 80"),
        '·' => (0.0, "M 0 56 L 0 57"),
        '⇧' => (76.0, "M 38 4 L 0 46 L 20 46 L 20 92 L 56 92 L 56 46 L 76 46 Z"),
        '⇪' => (76.0, "M 38 0 L 0 40 L 20 40 L 20 70 L 56 70 L 56 40 L 76 40 Z M 20 96 L 56 96"),
        '↵' => (80.0, "M 80 16 L 80 60 L 4 60 M 30 34 L 4 60 L 30 86"),
        '⌫' => (98.0, "M 32 14 L 98 14 L 98 86 L 32 86 L 0 50 Z M 50 36 L 78 64 M 78 36 L 50 64"),
        '⌦' => (98.0, "M 66 14 L 0 14 L 0 86 L 66 86 L 98 50 Z M 20 36 L 48 64 M 48 36 L 20 64"),
        '⇥' => (92.0, "M 0 50 L 74 50 M 48 24 L 74 50 L 48 76 M 92 20 L 92 80"),
        '←' => (76.0, "M 76 50 L 0 50 M 30 20 L 0 50 L 30 80"),
        '→' => (76.0, "M 0 50 L 76 50 M 46 20 L 76 50 L 46 80"),
        '↑' => (60.0, "M 30 90 L 30 12 M 0 42 L 30 12 L 60 42"),
        '↓' => (60.0, "M 30 10 L 30 88 M 0 58 L 30 88 L 60 58"),
        '☰' => (66.0, "M 0 24 L 66 24 M 0 50 L 66 50 M 0 76 L 66 76"),
        '␣' => (76.0, "M 0 56 L 0 82 L 76 82 L 76 56"),
        _ => return None,
    })
}

/// A letter with an accent: the letter, and the accent.
fn accented(sign: char) -> Option<(char, char)> {
    const LETTERS: [(char, &str); 5] = [
        ('`', "àèìòùÀÈÌÒÙ"),
        ('´', "áéíóúÁÉÍÓÚ"),
        ('^', "âêîôûÂÊÎÔÛ"),
        ('¨', "äëïöüÄËÏÖÜ"),
        ('~', "ñÑãõÃÕ"),
    ];
    if let Some(letter) = [('ç', 'c'), ('Ç', 'C')].iter().find(|one| one.0 == sign) {
        return Some((letter.1, ','));
    }
    LETTERS.iter().find_map(|(accent, letters)| {
        let place = letters.chars().position(|letter| letter == sign)?;
        let bare = if *accent == '~' {
            "nNaoAO"
        } else {
            "aeıouAEIOU"
        };
        Some((bare.chars().nth(place)?, *accent))
    })
}

/// Whether the plugin can draw `sign`.
#[must_use]
pub fn knows(sign: char) -> bool {
    sign == ' ' || plain(sign).is_some() || accented(sign).is_some()
}

fn width_of(sign: char) -> f32 {
    let letter = accented(sign).map_or(sign, |(letter, _)| letter);
    plain(letter).map_or(SPACE, |(width, _)| width)
}

/// The length of `text`, in the units of a glyph.
#[must_use]
pub fn length(text: &str) -> f32 {
    let count = text.chars().count() as f32;
    text.chars().map(width_of).sum::<f32>() + BETWEEN * (count - 1.0).max(0.0)
}

/// The strokes of `text`, `scale` times as large, from (`x`, `y`): the left
/// and the top of a capital.
#[must_use]
pub fn strokes(text: &str, scale: f32, x: f32, y: f32) -> Option<Path> {
    let mut out = PathBuilder::new();
    let mut along = 0.0;
    for sign in text.chars() {
        let place = |dx: f32, dy: f32, by: f32| {
            Transform::from_translate(x + (along + dx) * scale, y + dy * scale)
                .pre_scale(scale * by, scale * by)
        };
        let (letter, accent) =
            accented(sign).map_or((sign, None), |(letter, accent)| (letter, Some(accent)));
        let width = width_of(sign);
        if let Some((_, path)) = plain(letter) {
            append(&mut out, path, place(0.0, 0.0, 1.0));
        }
        if let Some(accent) = accent {
            // Over a small letter, or higher over a capital.
            let top = if letter.is_uppercase() { -31.0 } else { -2.0 };
            match (accent, plain(accent)) {
                (',', _) => {
                    let cedilla = "M 0 0 C 8 6 8 20 -10 20";
                    append(&mut out, cedilla, place(width * 0.56, 101.0, 1.0));
                }
                (_, Some((wide, path))) => {
                    let by = if accent == '^' { 0.78 } else { 1.0 };
                    let dy = if accent == '~' { top - 42.0 } else { top };
                    append(&mut out, path, place((width - wide * by) / 2.0, dy, by));
                }
                _ => {}
            }
        }
        along += width + BETWEEN;
    }
    out.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_has_strokes_and_stays_near_its_box() {
        let signs = (0x21..=0x2fff_u32).filter_map(char::from_u32);
        let mut known = 0;
        for sign in signs.filter(|sign| knows(*sign)) {
            let path = strokes(&sign.to_string(), 1.0, 0.0, 0.0).expect("strokes");
            let bounds = path.bounds();
            assert!(
                bounds.left() > -18.0 && bounds.right() < width_of(sign) + 18.0,
                "{sign}"
            );
            assert!(bounds.top() > -34.0 && bounds.bottom() < 130.0, "{sign}");
            known += 1;
        }
        assert!(known > 150, "{known}");
        for sign in "ÉéèçàùµABCabc019²£$€§".chars() {
            assert!(knows(sign), "{sign}");
        }
        assert!(!knows('漢') && !knows('\n'));
    }

    #[test]
    fn a_text_is_as_long_as_its_strokes() {
        let path = strokes("Ctrl", 1.0, 10.0, 0.0).unwrap();
        assert!((path.bounds().left() - 10.0).abs() < 3.0);
        assert!((path.bounds().right() - 10.0 - length("Ctrl")).abs() < 3.0);
        assert_eq!(length(""), 0.0);
    }
}
