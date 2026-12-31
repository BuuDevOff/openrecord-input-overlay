//! The colors of a look.

use crate::settings::{Rgba, Settings, SkinName};

/// What everything is painted with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skin {
    /// Behind the keys.
    pub plate: Option<Rgba>,
    /// The face of a key at rest, and its edge.
    pub face: Rgba,
    pub edge: Rgba,
    /// The legends, and the small ones beside them.
    pub ink: Rgba,
    pub dim: Rgba,
    /// What is pressed, and the legend on it.
    pub accent: Rgba,
    pub on_accent: Rgba,
    /// The drawing of a mouse or of a gamepad.
    pub body: Rgba,
    pub body_edge: Rgba,
    /// A line around the light strokes, for a look without faces.
    pub halo: Option<Rgba>,
    /// Keys with a side, which go down when pressed.
    pub raised: bool,
}

const DARK: Rgba = [0x14, 0x11, 0x1f, 0xff];
const WHITE: Rgba = [0xff, 0xff, 0xff, 0xff];

const fn alpha([r, g, b, _]: Rgba, a: u8) -> Rgba {
    [r, g, b, a]
}

/// `one` and `other` mixed, `by` 0 to 1; the alpha of `one`.
pub fn mix(one: Rgba, other: Rgba, by: f32) -> Rgba {
    let part = |n: usize| {
        let (one, other) = (f32::from(one[n]), f32::from(other[n]));
        (one + (other - one) * by).round() as u8
    };
    [part(0), part(1), part(2), one[3]]
}

/// `color` with `by` of its alpha.
pub fn fainter([r, g, b, a]: Rgba, by: f32) -> Rgba {
    [r, g, b, (f32::from(a) * by).round() as u8]
}

/// How light a color looks, 0 to 1 (WCAG 2).
fn light(color: Rgba) -> f32 {
    let part = |n: usize| {
        let value = f32::from(color[n]) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * part(0) + 0.7152 * part(1) + 0.0722 * part(2)
}

/// Black or white, whichever reads better on `color`.
#[must_use]
pub fn readable_on(color: Rgba) -> Rgba {
    let on = light(color);
    if 1.05 / (on + 0.05) >= (on + 0.05) / (light(DARK) + 0.05) {
        WHITE
    } else {
        DARK
    }
}

impl Skin {
    /// The look the user chose.
    #[must_use]
    pub fn of(settings: &Settings) -> Self {
        let accent = settings.accent;
        let on_accent = readable_on(accent);
        let night = Self {
            plate: Some([0x0b, 0x0a, 0x12, 0xb8]),
            face: [0x2a, 0x27, 0x36, 0xf4],
            edge: [0xff, 0xff, 0xff, 0x1c],
            ink: [0xf4, 0xf2, 0xfa, 0xff],
            dim: [0xa9, 0xa4, 0xba, 0xff],
            accent,
            on_accent,
            body: [0x1b, 0x19, 0x25, 0xf4],
            body_edge: [0xff, 0xff, 0xff, 0x30],
            halo: None,
            raised: false,
        };
        let mut skin = match settings.skin {
            SkinName::Night => night,
            SkinName::Caps => Self {
                face: [0x4a, 0x45, 0x5c, 0xff],
                edge: [0x2c, 0x28, 0x3a, 0xff],
                raised: true,
                ..night
            },
            SkinName::Paper => Self {
                plate: Some([0xe4, 0xe1, 0xec, 0xe6]),
                face: [0xff, 0xff, 0xff, 0xff],
                edge: [0x14, 0x11, 0x1f, 0x2e],
                ink: [0x1f, 0x1b, 0x2c, 0xff],
                dim: [0x6d, 0x67, 0x7f, 0xff],
                body: [0xf4, 0xf2, 0xf8, 0xff],
                body_edge: [0x14, 0x11, 0x1f, 0x3c],
                ..night
            },
            SkinName::Outline => Self {
                plate: Some([0x0b, 0x0a, 0x12, 0x73]),
                face: [0, 0, 0, 0],
                edge: [0xff, 0xff, 0xff, 0xe6],
                ink: WHITE,
                dim: [0xff, 0xff, 0xff, 0xb4],
                body: [0, 0, 0, 0],
                body_edge: [0xff, 0xff, 0xff, 0xe6],
                halo: Some([0, 0, 0, 0x8c]),
                ..night
            },
            SkinName::Own => {
                let (key, ink) = (settings.key, settings.ink);
                Self {
                    plate: Some(alpha(mix(key, [0, 0, 0, 0], 0.62), 0xb8)),
                    face: key,
                    edge: alpha(ink, 0x24),
                    ink,
                    dim: mix(ink, key, 0.38),
                    body: mix(key, [0, 0, 0, 0], 0.32),
                    body_edge: alpha(ink, 0x38),
                    ..night
                }
            }
        };
        if !settings.plate {
            skin.plate = None;
        }
        skin
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_legend_of_a_pressed_key_is_readable_on_its_color() {
        assert_eq!(readable_on([0x7c, 0x3a, 0xed, 0xff]), WHITE);
        assert_eq!(readable_on([0xff, 0xe0, 0x30, 0xff]), DARK);
        assert_eq!(readable_on(WHITE), DARK);
        assert_eq!(readable_on([0, 0, 0, 0xff]), WHITE);
    }

    #[test]
    fn the_plate_can_be_left_out() {
        let skin = |plate| {
            Skin::of(&Settings {
                plate,
                ..Settings::default()
            })
        };
        assert!(skin(true).plate.is_some() && skin(false).plate.is_none());
    }
}
