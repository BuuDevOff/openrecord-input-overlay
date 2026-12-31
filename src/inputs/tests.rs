use super::*;
use crate::layout::BuiltIn;

const SECOND: u64 = 1_000_000;

struct Bench {
    layout: Layout,
    settings: Settings,
    inputs: Inputs,
}

impl Bench {
    fn new(layout: BuiltIn) -> Self {
        let layout = Layout::read(layout.file(false).as_bytes()).unwrap();
        let inputs = Inputs::new(&layout);
        Self {
            layout,
            settings: Settings::default(),
            inputs,
        }
    }

    fn with_history(layout: BuiltIn, letters: bool) -> Self {
        let mut bench = Self::new(layout);
        bench.settings.history.on = true;
        bench.settings.history.letters = letters;
        bench
    }

    fn take(&mut self, now: u64, events: &[Input]) {
        self.inputs.take(&self.layout, &self.settings, now, events);
    }

    /// Press and let go, one after the other.
    fn tap(&mut self, now: u64, code: &str) {
        self.take(now, &[key(code, true), key(code, false)]);
    }

    fn look(&mut self, now: u64, code: &str) -> Look {
        let n = self
            .layout
            .items
            .iter()
            .position(|item| item.code == code)
            .expect("an item");
        self.inputs.looks(&self.layout, &self.settings, now)[n]
    }

    fn held(&mut self, now: u64) -> Vec<String> {
        let looks = self.inputs.looks(&self.layout, &self.settings, now);
        let held = self
            .layout
            .items
            .iter()
            .zip(looks)
            .filter(|(_, look)| look.held);
        held.map(|(item, _)| item.code.clone()).collect()
    }

    /// Each line as its codes and its count.
    fn lines(&mut self, now: u64) -> Vec<String> {
        let lines = self.inputs.lines(self.settings.history, now);
        let chip = |chip: &Chip| match chip {
            Chip::Item(n) => self.layout.items[*n].code.clone(),
            Chip::Wheel(way) => format!("wheel{way}"),
        };
        lines
            .iter()
            .map(|line| {
                let chips: Vec<_> = line.chips.iter().map(chip).collect();
                format!("{} x{}", chips.join("+"), line.count)
            })
            .collect()
    }
}

fn key(code: &str, down: bool) -> Input {
    Input::Key {
        code: code.to_owned(),
        down,
    }
}

fn axis(axis: &str, value: i16) -> Input {
    Input::PadAxis {
        pad: 0,
        axis: axis.to_owned(),
        value,
    }
}

#[test]
fn a_key_is_shown_while_it_is_held_and_a_short_press_is_seen() {
    let mut bench = Bench::new(BuiltIn::Gaming);
    bench.take(SECOND, &[key("KeyW", true), key("ShiftLeft", true)]);
    assert_eq!(bench.held(9 * SECOND), ["KeyW", "ShiftLeft"]);
    bench.take(9 * SECOND, &[key("KeyW", false)]);
    assert_eq!(bench.held(9 * SECOND), ["ShiftLeft"]);
    // Down and up between two pictures.
    bench.tap(10 * SECOND, "KeyD");
    assert!(bench.look(10 * SECOND + 1, "KeyD").held);
    assert!(!bench.look(10 * SECOND + FLASH_US, "KeyD").held);
}

#[test]
fn a_key_outside_the_layout_leaves_nothing() {
    let mut bench = Bench::with_history(BuiltIn::Gaming, true);
    bench.take(
        SECOND,
        &[key("KeyP", true), key("F9", true), key("Enter", true)],
    );
    assert!(bench.held(SECOND).is_empty());
    assert!(bench.lines(SECOND).is_empty());
    let mut mouse = Bench::with_history(BuiltIn::Mouse, true);
    mouse.take(SECOND, &[key("KeyW", true)]);
    assert!(mouse.held(SECOND).is_empty() && mouse.lines(SECOND).is_empty());
}

#[test]
fn the_history_is_off_at_first_and_has_no_letter_until_asked() {
    let mut off = Bench::new(BuiltIn::Full);
    off.tap(SECOND, "F5");
    assert!(off.lines(SECOND).is_empty());

    let mut bench = Bench::with_history(BuiltIn::Full, false);
    for code in [
        "KeyP",
        "KeyA",
        "Digit1",
        "Numpad7",
        "Slash",
        "IntlBackslash",
        "Quote",
    ] {
        bench.tap(SECOND, code);
    }
    assert!(bench.lines(SECOND).is_empty(), "no letter, figure nor sign");
    // Ctrl + C: Ctrl alone is told.
    bench.take(SECOND, &[key("ControlLeft", true), key("KeyC", true)]);
    assert_eq!(bench.lines(SECOND), ["ControlLeft x1"]);

    let mut asked = Bench::with_history(BuiltIn::Full, true);
    asked.take(SECOND, &[key("ControlLeft", true), key("KeyC", true)]);
    assert_eq!(asked.lines(SECOND), ["ControlLeft+KeyC x1"]);
}

#[test]
fn a_letter_with_a_label_of_the_users_is_still_a_letter() {
    let mut bench = Bench::with_history(BuiltIn::Gaming, false);
    for item in &mut bench.layout.items {
        item.label = Some("Reload".to_owned());
    }
    bench.tap(SECOND, "KeyR");
    assert!(bench.lines(SECOND).is_empty());
}

#[test]
fn the_history_joins_keys_held_together_and_counts_repeats() {
    let mut bench = Bench::with_history(BuiltIn::Full, false);
    bench.take(SECOND, &[key("ControlLeft", true)]);
    bench.take(SECOND, &[key("ShiftLeft", true)]);
    assert_eq!(bench.lines(SECOND), ["ControlLeft+ShiftLeft x1"]);
    bench.take(
        SECOND,
        &[key("F5", true), key("F5", true), key("F5", false)],
    );
    assert_eq!(
        bench.lines(SECOND),
        ["ControlLeft+ShiftLeft+F5 x1"],
        "a repeat is not a press"
    );
    bench.tap(SECOND, "F5");
    bench.take(
        SECOND,
        &[key("ControlLeft", false), key("ShiftLeft", false)],
    );
    bench.tap(SECOND, "Space");
    assert_eq!(
        bench.lines(SECOND),
        ["Space x1", "ControlLeft+ShiftLeft+F5 x2"]
    );
}

#[test]
fn the_history_is_bounded_in_number_and_in_time() {
    let mut bench = Bench::with_history(BuiltIn::Full, false);
    for n in 1..=12 {
        bench.tap(SECOND, &format!("F{n}"));
    }
    let lines = bench.lines(SECOND);
    assert_eq!(lines.len(), bench.settings.history.rows);
    assert_eq!(lines[0], "F12 x1");
    let stays = bench.settings.history.stays_us;
    let ink = |bench: &mut Bench, now| bench.inputs.lines(bench.settings.history, now)[0].ink;
    assert_eq!(ink(&mut bench, SECOND + stays / 4), FADES);
    let faint = ink(&mut bench, SECOND + stays * 3 / 4);
    assert!(faint < FADES && faint > 0);
    assert!(bench.lines(SECOND + stays).is_empty());
    assert!(bench.inputs.rows.is_empty(), "forgotten, not only hidden");
    // Another event forgets the old ones too, without a picture asked.
    bench.tap(9 * SECOND, "F1");
    bench.take(20 * SECOND, &[Input::Move { dx: 1, dy: 0 }]);
    assert!(bench.inputs.rows.is_empty());
}

#[test]
fn clearing_lets_go_of_everything() {
    let mut bench = Bench::with_history(BuiltIn::GamingMouse, true);
    let rest = bench.inputs.looks(&bench.layout, &bench.settings, SECOND);
    bench.take(
        SECOND,
        &[
            key("KeyW", true),
            Input::Button {
                button: 1,
                down: true,
            },
            Input::Wheel { dy: 120 },
            Input::Move { dx: 400, dy: 0 },
        ],
    );
    assert!(bench.inputs.looks(&bench.layout, &bench.settings, SECOND) != rest);
    bench.inputs.clear();
    assert!(bench.inputs.looks(&bench.layout, &bench.settings, SECOND) == rest);
    assert!(bench.lines(SECOND).is_empty());
}

#[test]
fn the_mouse_has_its_buttons_its_wheel_and_a_needle_that_falls() {
    let mut bench = Bench::with_history(BuiltIn::Mouse, false);
    for button in 1..=5 {
        bench.take(SECOND, &[Input::Button { button, down: true }]);
    }
    assert_eq!(bench.held(9 * SECOND).len(), 5, "the wheel is the third");
    let wheel = |bench: &mut Bench, now| {
        let n = bench
            .layout
            .items
            .iter()
            .position(|item| item.kind == Kind::Wheel)
            .unwrap();
        bench.inputs.looks(&bench.layout, &bench.settings, now)[n].how
    };
    bench.take(
        9 * SECOND,
        &[Input::Wheel { dy: -120 }, Input::Wheel { dy: -120 }],
    );
    assert!(wheel(&mut bench, 9 * SECOND) == How::Wheel(-1));
    assert!(wheel(&mut bench, 9 * SECOND + WHEEL_US) == How::Plain);
    assert_eq!(bench.lines(9 * SECOND)[0], "wheel-1 x2");

    let needle = |bench: &mut Bench, now| {
        let n = bench
            .layout
            .items
            .iter()
            .position(|item| item.kind == Kind::MouseMove)
            .unwrap();
        bench.inputs.looks(&bench.layout, &bench.settings, now)[n].how
    };
    assert!(needle(&mut bench, 9 * SECOND) == How::Needle(0, 0));
    bench.take(10 * SECOND, &[Input::Move { dx: 0, dy: 900 }]);
    assert!(
        needle(&mut bench, 10 * SECOND) == How::Needle(DIRECTIONS / 4, LENGTHS),
        "down"
    );
    let mut last = LENGTHS;
    for step in 0..30 {
        if let How::Needle(_, length) = needle(&mut bench, 10 * SECOND + step * 50_000) {
            assert!(length <= last);
            last = length;
        }
    }
    assert_eq!(last, 0);
}

#[test]
fn sticks_and_triggers_are_analog_and_only_of_the_gamepad_chosen() {
    let mut bench = Bench::with_history(BuiltIn::PadB, false);
    bench.take(
        SECOND,
        &[
            axis("lx", 32767),
            axis("ly", 1000),
            axis("r2", 16384),
            axis("l2", 6000),
        ],
    );
    let looks = bench.inputs.looks(&bench.layout, &bench.settings, SECOND);
    let of = |kind, code: &str| {
        let mut items = bench.layout.items.iter();
        looks[items
            .position(|item| item.kind == kind && item.code == code)
            .unwrap()]
    };
    assert!(of(Kind::Stick, "left").how == How::Stick(32, 1));
    assert!(of(Kind::Stick, "right").how == How::Stick(0, 0));
    assert!(
        of(Kind::Trigger, "right")
            == Look {
                held: true,
                how: How::Level(16)
            }
    );
    assert!(
        of(Kind::Trigger, "left")
            == Look {
                held: false,
                how: How::Level(6)
            }
    );
    // A corner stays in the circle, and the dead zone is rest.
    assert!(stick([1.0, 1.0], 0.1) == How::Stick(23, 23));
    assert!(stick([0.05, 0.05], 0.1) == How::Stick(0, 0));

    let other = Input::PadButton {
        pad: 1,
        button: "south".to_owned(),
        down: true,
    };
    let mine = Input::PadButton {
        pad: 0,
        button: "l3".to_owned(),
        down: true,
    };
    bench.take(SECOND, &[axis("r2", 0), other, mine]);
    assert_eq!(bench.held(9 * SECOND), ["left"]);
    assert_eq!(bench.lines(SECOND), ["left x1", "right x1"]);
}
