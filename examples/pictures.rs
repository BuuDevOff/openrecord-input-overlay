//! Writes the pictures of the listing: `cargo run --example pictures`. The
//! keys are made up, the pictures come from the same code as the plugin, over
//! a landscape of our own in place of a scene.

use std::path::Path;

use input_overlay::canvas::{outline, rounded, Align, Canvas, Rect};
use input_overlay::draw::{Painter, Shown};
use input_overlay::inputs::Inputs;
use input_overlay::layout::{BuiltIn, Layout};
use input_overlay::legends::Keyboard;
use input_overlay::settings::{History, Settings, SkinName};
use openrecord_plugin_kit::protocol::Input;
use resvg::tiny_skia::{
    Color, ColorU8, FilterQuality, GradientStop, LinearGradient, Paint, Pixmap, PixmapPaint, Point,
    RadialGradient, Rect as Area, SpreadMode, Transform,
};

const SECOND: u64 = 1_000_000;

fn key(code: &str) -> Input {
    Input::Key {
        code: code.into(),
        down: true,
    }
}

fn tap(code: &str) -> [Input; 2] {
    [
        key(code),
        Input::Key {
            code: code.into(),
            down: false,
        },
    ]
}

fn button(button: u8) -> Input {
    Input::Button { button, down: true }
}

fn pad(button: &str) -> Input {
    Input::PadButton {
        pad: 0,
        button: button.into(),
        down: true,
    }
}

fn axis(axis: &str, value: i16) -> Input {
    Input::PadAxis {
        pad: 0,
        axis: axis.into(),
        value,
    }
}

/// The picture of `one` after `events`, given one after the other.
fn picture(one: BuiltIn, settings: &Settings, events: &[(u64, Vec<Input>)]) -> Pixmap {
    let iso = settings.keyboard != Keyboard::Qwerty;
    let layout = Layout::read(one.file(iso).as_bytes()).expect("a layout");
    let mut inputs = Inputs::new(&layout);
    let mut now = SECOND;
    for (at, events) in events {
        now = *at;
        inputs.take(&layout, settings, now, events);
    }
    let shown = Shown {
        looks: inputs.looks(&layout, settings, now),
        lines: inputs.lines(settings.history, now),
        paused: false,
    };
    let mut painter = Painter::new(layout, settings.clone()).expect("a picture");
    painter.show(shown);
    let mut pixels = Pixmap::new(painter.width(), painter.height()).expect("a size");
    let straight = painter.rgba().as_chunks::<4>().0;
    for (pixel, [r, g, b, a]) in pixels.pixels_mut().iter_mut().zip(straight) {
        *pixel = ColorU8::from_rgba(*r, *g, *b, *a).premultiply();
    }
    pixels
}

fn held(one: BuiltIn, settings: &Settings, events: Vec<Input>) -> Pixmap {
    picture(one, settings, &[(SECOND, events)])
}

/// Hills at dusk, `width` by `height`.
fn landscape(width: u32, height: u32) -> Pixmap {
    let mut page = Pixmap::new(width, height).expect("a size");
    let (w, h) = (width as f32, height as f32);
    let all = Area::from_xywh(0.0, 0.0, w, h).expect("a page");
    let stop = |at, [r, g, b, a]: [u8; 4]| GradientStop::new(at, Color::from_rgba8(r, g, b, a));
    let sky = LinearGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(0.0, h),
        vec![
            stop(0.0, [16, 12, 34, 255]),
            stop(0.45, [66, 38, 122, 255]),
            stop(0.75, [178, 84, 140, 255]),
            stop(1.0, [240, 150, 120, 255]),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    );
    let fill = |page: &mut Pixmap, shader| {
        let paint = Paint {
            shader,
            ..Paint::default()
        };
        page.fill_rect(all, &paint, Transform::identity(), None);
    };
    fill(&mut page, sky.expect("a gradient"));
    let sun = Point::from_xy(w * 0.7, h * 0.46);
    let glow = RadialGradient::new(
        sun,
        0.0,
        sun,
        h * 0.5,
        vec![
            stop(0.0, [255, 214, 170, 190]),
            stop(0.18, [255, 180, 150, 110]),
            stop(1.0, [255, 150, 150, 0]),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    );
    fill(&mut page, glow.expect("a gradient"));
    let hills: [(f32, f32, f32, [u8; 4]); 4] = [
        (0.56, 0.05, 2.3, [112, 58, 128, 255]),
        (0.66, 0.06, 3.7, [70, 38, 98, 255]),
        (0.78, 0.05, 2.9, [38, 23, 62, 255]),
        (0.90, 0.04, 5.1, [18, 12, 34, 255]),
    ];
    let mut canvas = Canvas::new(page.as_mut(), 0.0, 0.0);
    for (n, (base, size, waves, color)) in hills.into_iter().enumerate() {
        let mut line = vec![(-20.0, h + 20.0, 0.0)];
        for step in 0..=120 {
            let at = step as f32 / 120.0;
            let wave = (at * waves * 3.1 + n as f32 * 1.7).sin()
                + 0.5 * (at * waves * 7.3 + n as f32).sin()
                + 0.18 * (at * waves * 19.0).sin();
            line.push((at * w, h * (base - size * wave), 0.0));
        }
        line.push((w + 20.0, h + 20.0, 0.0));
        canvas.fill(outline(&line).as_ref(), color);
    }
    page
}

/// Put `picture` on `page`, `wide` pixels wide, centred on (`x`, `y`).
fn put(page: &mut Pixmap, picture: &Pixmap, wide: f32, x: f32, y: f32) {
    let scale = wide / picture.width() as f32;
    let high = picture.height() as f32 * scale;
    let whole = scale == 1.0;
    let at = |place: f32| if whole { place.round() } else { place };
    let place =
        Transform::from_translate(at(x - wide / 2.0), at(y - high / 2.0)).pre_scale(scale, scale);
    let quality = if whole {
        FilterQuality::Nearest
    } else {
        FilterQuality::Bicubic
    };
    let paint = PixmapPaint {
        quality,
        ..PixmapPaint::default()
    };
    page.draw_pixmap(0, 0, picture.as_ref(), &paint, place, None);
}

/// The same at its own size.
fn put_as_is(page: &mut Pixmap, picture: &Pixmap, x: f32, y: f32) {
    put(page, picture, picture.width() as f32, x, y);
}

fn write(page: &mut Pixmap, text: &str, size: f32, x: f32, y: f32) {
    let long = input_overlay::font::length(text) * size / 100.0;
    let mut canvas = Canvas::new(page.as_mut(), 0.0, 0.0);
    let plate = Rect::new(
        x - long / 2.0 - size,
        y - size * 1.1,
        long + size * 2.0,
        size * 2.2,
    );
    canvas.fill(rounded(plate, size * 1.1).as_ref(), [11, 10, 18, 176]);
    canvas.text(text, (x, y), Align::Middle, size, 2000.0, [255; 4], None);
}

fn save(page: &Pixmap, name: &str) {
    page.save_png(format!("listing/{name}.png"))
        .expect("a file");
}

fn main() {
    let normal = Settings::default();
    let of = |unit: f32| Settings {
        unit,
        ..normal.clone()
    };
    let mouse = || vec![button(1), Input::Move { dx: 260, dy: -130 }];

    // The banner.
    let mut page = landscape(1600, 900);
    let history = Settings {
        history: History {
            on: true,
            ..normal.history
        },
        ..of(100.0)
    };
    let mut play = vec![key("KeyW"), key("KeyD"), key("ShiftLeft")];
    play.extend(mouse());
    let before = [
        (SECOND, tap("Tab").to_vec()),
        (SECOND * 5 / 2, tap("Space").to_vec()),
        (SECOND * 5 / 2 + 1, tap("Space").to_vec()),
        (SECOND * 4, play.clone()),
    ];
    let main = picture(BuiltIn::GamingMouse, &history, &before);
    put_as_is(&mut page, &main, 860.0, 450.0);
    save(&page, "banner");

    // The keyboards.
    let mut page = landscape(1600, 900);
    let azerty = Settings {
        keyboard: Keyboard::AzertyFrance,
        ..of(58.0)
    };
    let typed = vec![
        key("ControlLeft"),
        key("ShiftLeft"),
        key("KeyS"),
        key("F5"),
        key("Enter"),
    ];
    let full = held(BuiltIn::Full, &azerty, typed);
    put_as_is(&mut page, &full, 800.0, 250.0);
    let sixty = held(BuiltIn::Sixty, &of(58.0), vec![key("KeyW"), key("Space")]);
    put_as_is(&mut page, &sixty, 800.0, 675.0);
    save(&page, "keyboards");

    // The gamepads.
    let mut page = landscape(1600, 900);
    let pushed = vec![
        axis("lx", 21000),
        axis("ly", -23000),
        axis("r2", 24000),
        pad("south"),
        pad("l1"),
    ];
    let a = held(BuiltIn::PadA, &of(78.0), pushed);
    put_as_is(&mut page, &a, 420.0, 450.0);
    let caps = Settings {
        skin: SkinName::Paper,
        ..of(78.0)
    };
    let pushed = vec![
        axis("rx", -28000),
        axis("ry", 9000),
        axis("l2", 32767),
        pad("east"),
        pad("up"),
    ];
    let b = held(BuiltIn::PadB, &caps, pushed);
    put_as_is(&mut page, &b, 1180.0, 450.0);
    save(&page, "gamepads");

    // The looks.
    let mut page = landscape(1600, 900);
    let looks = [
        ("Night", SkinName::Night, [0x7c, 0x3a, 0xed, 0xff]),
        ("Key caps", SkinName::Caps, [0x0e, 0xa5, 0xe9, 0xff]),
        ("Paper", SkinName::Paper, [0xe1, 0x1d, 0x48, 0xff]),
        ("Outline", SkinName::Outline, [0xff, 0xff, 0xff, 0xff]),
        ("My colors", SkinName::Own, [0xfa, 0xcc, 0x15, 0xff]),
    ];
    for (n, (name, skin, accent)) in looks.into_iter().enumerate() {
        let settings = Settings {
            skin,
            accent,
            key: [0x06, 0x4e, 0x3b, 0xf2],
            ink: [0xec, 0xfd, 0xf5, 0xff],
            ..of(64.0)
        };
        let one = held(
            BuiltIn::Gaming,
            &settings,
            vec![key("KeyW"), key("ShiftLeft")],
        );
        let (column, row) = if n < 3 {
            (n as f32, 0.0)
        } else {
            (n as f32 - 2.5, 1.0)
        };
        let (x, y) = (300.0 + column * 500.0, 212.0 + row * 440.0);
        put_as_is(&mut page, &one, x, y);
        write(&mut page, name, 17.0, x, y + 204.0);
    }
    save(&page, "looks");

    // The three keyboards of the legends, and the history.
    let mut page = landscape(1600, 900);
    let boards = [
        ("QWERTY", Keyboard::Qwerty),
        ("AZERTY, France", Keyboard::AzertyFrance),
        ("AZERTY, Belgium", Keyboard::AzertyBelgium),
    ];
    for (n, (name, keyboard)) in boards.into_iter().enumerate() {
        let settings = Settings {
            keyboard,
            ..of(64.0)
        };
        let one = held(BuiltIn::Gaming, &settings, vec![key("KeyW"), key("KeyD")]);
        let x = 300.0 + n as f32 * 500.0;
        put_as_is(&mut page, &one, x, 225.0);
        write(&mut page, name, 17.0, x, 429.0);
    }
    let history = Settings {
        history: History {
            on: true,
            ..normal.history
        },
        ..of(64.0)
    };
    let done = [
        (
            SECOND,
            vec![
                button(2),
                Input::Button {
                    button: 2,
                    down: false,
                },
            ],
        ),
        (SECOND * 5 / 2, vec![key("ControlLeft"), key("Tab")]),
        (SECOND * 3, vec![Input::Wheel { dy: 120 }]),
        (SECOND * 3, vec![Input::Wheel { dy: 120 }]),
        (
            SECOND * 4,
            vec![
                Input::Key {
                    code: "ControlLeft".into(),
                    down: false,
                },
                button(1),
            ],
        ),
    ];
    let one = picture(BuiltIn::GamingMouse, &history, &done);
    put_as_is(&mut page, &one, 800.0, 670.0);
    save(&page, "legends-and-history");

    let logo = std::fs::read_to_string(Path::new("listing/logo.svg")).expect("the logo");
    let tree = resvg::usvg::Tree::from_str(&logo, &resvg::usvg::Options::default()).expect("SVG");
    let mut logo = Pixmap::new(512, 512).expect("a size");
    resvg::render(&tree, Transform::identity(), &mut logo.as_mut());
    save(&logo, "logo");
}
