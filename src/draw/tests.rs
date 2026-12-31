use super::*;
use crate::layout::{BuiltIn, FORMAT, MAX_ITEMS, VERSION};
use crate::legends::Keyboard;
use crate::settings::{History, SkinName};

const SKINS: [SkinName; 5] = [
    SkinName::Night,
    SkinName::Caps,
    SkinName::Paper,
    SkinName::Outline,
    SkinName::Own,
];

fn layout(one: BuiltIn, iso: bool) -> Layout {
    Layout::read(one.file(iso).as_bytes()).unwrap()
}

fn history() -> History {
    History {
        on: true,
        letters: true,
        ..Settings::default().history
    }
}

/// Numbers that look random and are the same each time.
struct Dice(u32);

impl Dice {
    fn below(&mut self, most: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) % most
    }

    fn look(&mut self, kind: Kind) -> Look {
        let how = match kind {
            Kind::Trigger => How::Level(self.below(33) as u8),
            Kind::Stick => How::Stick(self.below(45) as i8 - 22, self.below(45) as i8 - 22),
            Kind::Wheel => How::Wheel(1),
            Kind::MouseMove => How::Needle(self.below(32) as u8, self.below(9) as u8),
            _ => How::Plain,
        };
        Look {
            held: self.below(2) == 0,
            how,
        }
    }
}

/// The colors over black: a faint pixel says its own with less precision.
fn seen(painter: &Painter) -> Vec<u8> {
    let pixels = painter.rgba().as_chunks::<4>().0.iter();
    let over = |part: u8, alpha: u8| (u16::from(part) * u16::from(alpha) / 255) as u8;
    pixels
        .flat_map(|&[r, g, b, a]| [over(r, a), over(g, a), over(b, a), a])
        .collect()
}

fn at_rest(layout: &Layout) -> Shown {
    Shown {
        looks: vec![Look::default(); layout.items.len()],
        ..Shown::default()
    }
}

fn held(layout: &Layout, code: &str) -> Shown {
    let mut shown = at_rest(layout);
    let n = layout
        .items
        .iter()
        .position(|item| item.code == code)
        .expect("an item");
    shown.looks[n].held = true;
    shown
}

fn pixels_of(painter: &Painter, color: Rgba) -> usize {
    let near = |a: u8, b: u8| a.abs_diff(b) < 4;
    let pixels = painter.rgba().as_chunks::<4>().0.iter();
    pixels
        .filter(|pixel| (0..4).all(|n| near(pixel[n], color[n])))
        .count()
}

#[test]
fn what_is_painted_bit_by_bit_is_what_is_painted_whole() {
    let mut dice = Dice(7);
    for (n, one) in BuiltIn::ALL.into_iter().enumerate() {
        for skin in SKINS {
            let layout = layout(one, n % 2 == 0);
            let settings = Settings {
                skin,
                history: history(),
                unit: 45.0,
                ..Settings::default()
            };
            let mut painter = Painter::new(layout.clone(), settings.clone()).unwrap();
            let mut shown = at_rest(&layout);
            painter.show(shown.clone());
            for _ in 0..12 {
                for _ in 0..3 {
                    let n = dice.below(layout.items.len() as u32) as usize;
                    shown.looks[n] = dice.look(layout.items[n].kind);
                }
                shown.paused = dice.below(4) == 0;
                shown.lines = (0..dice.below(4))
                    .map(|_| Line {
                        chips: vec![Chip::Item(dice.below(layout.items.len() as u32) as usize)],
                        count: dice.below(3) as u16,
                        ink: 1 + dice.below(10) as u8,
                    })
                    .collect();
                painter.show(shown.clone());
            }
            let mut whole = Painter::new(layout, settings).unwrap();
            whole.show(shown);
            // A curve cut by the edge of a part is smoothed a little otherwise:
            // that is a few pixels, by a shade nobody sees.
            let far: Vec<u8> = seen(&painter)
                .iter()
                .zip(&seen(&whole))
                .map(|(one, other)| one.abs_diff(*other))
                .filter(|far| *far > 2)
                .collect();
            let most = painter.rgba().len() / 5000;
            assert!(
                far.len() <= most && far.iter().all(|far| *far < 32),
                "{} {skin:?}: {} of {most} at most, {:?}",
                one.name(),
                far.len(),
                far.iter().max(),
            );
        }
    }
}

#[test]
fn nothing_is_painted_when_nothing_changed_and_only_a_key_when_a_key_did() {
    let layout = layout(BuiltIn::Full, true);
    let mut painter = Painter::new(layout.clone(), Settings::default()).unwrap();
    assert!(painter.show(at_rest(&layout)));
    let whole = painter.painted();
    assert_eq!(
        whole,
        u64::from(painter.width()) * u64::from(painter.height())
    );
    assert!(!painter.show(at_rest(&layout)));
    assert_eq!(painter.painted(), whole);
    assert!(painter.show(held(&layout, "KeyG")));
    assert_eq!(painter.painted() - whole, 64 * 64, "one key of 64 pixels");
    assert!(!painter.show(held(&layout, "KeyG")));
    // Another one: the first is let go.
    assert!(painter.show(held(&layout, "KeyH")));
    assert_eq!(painter.painted() - whole, 3 * 64 * 64);
}

#[test]
fn a_blank_picture_keeps_its_size_is_given_once_and_hides_everything() {
    let layout = layout(BuiltIn::Gaming, false);
    let mut painter = Painter::new(layout.clone(), Settings::default()).unwrap();
    let size = (painter.width(), painter.height());
    painter.show(held(&layout, "KeyW"));
    assert!(painter.blank() && !painter.blank());
    assert!(painter.rgba().iter().all(|byte| *byte == 0));
    assert_eq!((painter.width(), painter.height()), size);
    assert!(painter.show(at_rest(&layout)));
    assert!(painter.rgba().iter().any(|byte| *byte != 0));
    // Hidden before it was ever shown.
    let mut hidden = Painter::new(layout, Settings::default()).unwrap();
    assert!(hidden.blank() && !hidden.blank());
}

#[test]
fn a_held_key_has_the_color_the_user_chose() {
    let layout = layout(BuiltIn::Gaming, false);
    for skin in SKINS {
        let accent = [0xe0, 0x20, 0x60, 0xff];
        let settings = Settings {
            skin,
            accent,
            ..Settings::default()
        };
        let mut painter = Painter::new(layout.clone(), settings).unwrap();
        painter.show(at_rest(&layout));
        assert_eq!(pixels_of(&painter, accent), 0, "{skin:?}");
        painter.show(held(&layout, "KeyW"));
        assert!(pixels_of(&painter, accent) > 1000, "{skin:?}");
    }
}

#[test]
fn the_legends_are_those_of_the_keyboard() {
    let picture = |keyboard| {
        let layout = layout(BuiltIn::Gaming, true);
        let settings = Settings {
            keyboard,
            ..Settings::default()
        };
        let mut painter = Painter::new(layout.clone(), settings).unwrap();
        painter.show(at_rest(&layout));
        painter.rgba().to_vec()
    };
    assert_ne!(picture(Keyboard::Qwerty), picture(Keyboard::AzertyFrance));
    assert_ne!(
        picture(Keyboard::AzertyBelgium),
        picture(Keyboard::AzertyFrance)
    );
}

#[test]
fn every_layout_fits_in_what_openrecord_takes_at_its_largest() {
    let largest = Settings {
        unit: 128.0,
        history: history(),
        ..Settings::default()
    };
    let mut sizes: Vec<Layout> = BuiltIn::ALL.map(|one| layout(one, true)).into();
    let key = &sizes[0].items[0].clone();
    sizes.push(Layout {
        format: FORMAT.to_owned(),
        version: VERSION,
        name: "Huge".to_owned(),
        width: crate::layout::MAX_WIDTH,
        height: crate::layout::MAX_HEIGHT,
        items: vec![key.clone(); MAX_ITEMS],
    });
    for layout in sizes {
        let name = layout.name.clone();
        let painter = Painter::new(layout, largest.clone()).unwrap();
        assert!(
            painter.width() <= 3840 && painter.height() <= 2160,
            "{name}"
        );
    }
}

#[test]
fn a_message_is_a_picture_in_both_languages() {
    let texts = crate::layout::LayoutError::Label(160).texts();
    let (width, height, rgba) = message(&texts, &Settings::default()).unwrap();
    assert_eq!(rgba.len(), (width * height * 4) as usize);
    assert!(width > 300 && rgba.iter().any(|byte| *byte > 200));
}
