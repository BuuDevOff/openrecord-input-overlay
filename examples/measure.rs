//! Times the drawing: `cargo run --release --example measure`.

use std::time::Instant;

use input_overlay::draw::{Painter, Shown};
use input_overlay::inputs::Inputs;
use input_overlay::layout::{BuiltIn, Layout};
use input_overlay::settings::Settings;
use openrecord_plugin_kit::protocol::Input;

const TURNS: usize = 2000;

/// The middle and the 99th hundredth of `times`, in microseconds.
fn told(times: &mut [f64]) -> String {
    times.sort_by(f64::total_cmp);
    format!(
        "{:7.1} {:7.1}",
        times[times.len() / 2],
        times[times.len() * 99 / 100]
    )
}

fn timed(mut work: impl FnMut()) -> f64 {
    let start = Instant::now();
    work();
    start.elapsed().as_secs_f64() * 1e6
}

fn main() {
    println!("microseconds, middle and 99th hundredth");
    println!(
        "layout        pixels      whole picture     one change        no change      buffers"
    );
    for one in BuiltIn::ALL {
        let layout = Layout::read(one.file(false).as_bytes()).expect("a layout");
        let settings = Settings::default();
        let mut inputs = Inputs::new(&layout);
        let mut whole = Vec::new();
        for _ in 0..200 {
            let shown = Shown {
                looks: inputs.looks(&layout, &settings, 0),
                ..Shown::default()
            };
            whole.push(timed(|| {
                let mut painter =
                    Painter::new(layout.clone(), settings.clone()).expect("a picture");
                painter.show(shown.clone());
            }));
        }
        let mut painter = Painter::new(layout.clone(), settings.clone()).expect("a picture");
        let (mut changes, mut nothing) = (Vec::new(), Vec::new());
        let mut now = 1_000_000;
        for turn in 0..TURNS {
            now += 200_000;
            let down = turn % 2 == 0;
            let event = match one {
                BuiltIn::Mouse => Input::Button { button: 1, down },
                BuiltIn::PadA | BuiltIn::PadB => Input::PadAxis {
                    pad: 0,
                    axis: "lx".into(),
                    value: if down { 30000 } else { -30000 },
                },
                _ => Input::Key {
                    code: "KeyD".into(),
                    down,
                },
            };
            inputs.take(&layout, &settings, now, &[event]);
            let mut show = |now| {
                let shown = Shown {
                    looks: inputs.looks(&layout, &settings, now),
                    ..Shown::default()
                };
                painter.show(shown)
            };
            let mut changed = false;
            changes.push(timed(|| changed = show(now)));
            assert!(changed);
            now += 100_000;
            show(now);
            nothing.push(timed(|| changed = show(now + 1)));
            assert!(!changed);
        }
        let pixels = painter.width() * painter.height();
        println!(
            "{:13} {:4}x{:<4} {}  {}  {}  {:5.1} MiB",
            one.name(),
            painter.width(),
            painter.height(),
            told(&mut whole),
            told(&mut changes),
            told(&mut nothing),
            // What never changes, and the picture.
            f64::from(pixels) * 8.0 / 1024.0 / 1024.0,
        );
    }
}
