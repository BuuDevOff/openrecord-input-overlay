//! The drawings of a mouse and of two gamepads: outlines of our own, of no
//! model in particular, in a box of 900 by 525 for the gamepads.

use tiny_skia::{Path, PathBuilder, Transform};

use crate::canvas::{outline, Rect};
use crate::font;

/// Sticks at two heights: round shoulders and full grips.
const PAD_A: &str = "M 262 8 C 190 8 142 28 116 78 C 66 172 26 306 22 408 \
    C 18 498 78 540 140 498 C 196 460 226 386 290 378 L 610 378 \
    C 674 386 704 460 760 498 C 822 540 882 498 878 408 \
    C 874 306 834 172 784 78 C 758 28 710 8 638 8 \
    C 600 8 590 30 552 30 L 348 30 C 310 30 300 8 262 8 Z";

/// Sticks side by side: a flat top, and long grips that open.
const PAD_B: &str = "M 150 14 C 112 14 90 34 80 72 C 46 200 10 330 12 424 \
    C 14 528 96 538 142 470 C 170 430 182 404 236 404 \
    L 664 404 C 718 404 730 430 758 470 C 804 538 886 528 888 424 \
    C 890 330 854 200 820 72 C 810 34 788 14 750 14 \
    L 640 14 C 616 14 614 26 592 26 L 308 26 C 286 26 284 14 260 14 Z";

/// The outline of the drawing `name` in `rect`.
#[must_use]
pub fn body(name: &str, rect: Rect) -> Option<Path> {
    let drawing = match name {
        "pad-a" => PAD_A,
        "pad-b" => PAD_B,
        _ => return mouse(rect),
    };
    let mut out = PathBuilder::new();
    let place = Transform::from_translate(rect.x, rect.y).pre_scale(rect.w / 900.0, rect.h / 525.0);
    font::append(&mut out, drawing, place);
    out.finish()
}

fn mouse(rect: Rect) -> Option<Path> {
    let (top, bottom) = (rect.w * 0.46, rect.w * 0.5);
    let (right, down) = (rect.x + rect.w, rect.y + rect.h);
    outline(&[
        (rect.x, rect.y, top),
        (right, rect.y, top),
        (right, down, bottom),
        (rect.x, down, bottom),
    ])
}
