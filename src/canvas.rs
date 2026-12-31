//! A part of the picture to paint on, in the coordinates of the whole.

use tiny_skia::{
    FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, PixmapMut, PixmapPaint, Stroke,
    Transform,
};

use crate::font;
use crate::settings::Rgba;

/// A rectangle in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    #[must_use]
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// Smaller by `by` on each side.
    #[must_use]
    pub fn inside(self, by: f32) -> Self {
        Self::new(
            self.x + by,
            self.y + by,
            self.w - 2.0 * by,
            self.h - 2.0 * by,
        )
    }

    #[must_use]
    pub fn middle(self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    #[must_use]
    pub fn touches(self, other: Self) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }

    /// The whole pixels that hold it.
    #[must_use]
    pub fn outward(self) -> Self {
        let (x, y) = (self.x.floor(), self.y.floor());
        Self::new(
            x,
            y,
            (self.x + self.w).ceil() - x,
            (self.y + self.h).ceil() - y,
        )
    }
}

/// A corner: where it is, and how round.
pub type Corner = (f32, f32, f32);

/// The outline through `corners`, each rounded.
#[must_use]
pub fn outline(corners: &[Corner]) -> Option<Path> {
    // How far the handles go for a quarter of a circle.
    const HANDLE: f32 = 0.447_715;
    let mut out = PathBuilder::new();
    let count = corners.len();
    for (n, &(x, y, round)) in corners.iter().enumerate() {
        let toward = |other: Corner| {
            let (dx, dy) = (other.0 - x, other.1 - y);
            let long = dx.hypot(dy).max(0.001);
            (dx / long, dy / long)
        };
        let before = toward(corners[(n + count - 1) % count]);
        let after = toward(corners[(n + 1) % count]);
        let at = |way: (f32, f32), by: f32| (x + way.0 * round * by, y + way.1 * round * by);
        let start = at(before, 1.0);
        if n == 0 {
            out.move_to(start.0, start.1);
        } else {
            out.line_to(start.0, start.1);
        }
        if round > 0.0 {
            let (a, b, end) = (at(before, HANDLE), at(after, HANDLE), at(after, 1.0));
            out.cubic_to(a.0, a.1, b.0, b.1, end.0, end.1);
        }
    }
    out.close();
    out.finish()
}

/// The outline of `rect` with the same corners all around.
#[must_use]
pub fn rounded(rect: Rect, round: f32) -> Option<Path> {
    let round = round.min(rect.w / 2.0).min(rect.h / 2.0).max(0.0);
    let (right, bottom) = (rect.x + rect.w, rect.y + rect.h);
    outline(&[
        (rect.x, rect.y, round),
        (right, rect.y, round),
        (right, bottom, round),
        (rect.x, bottom, round),
    ])
}

/// Where a text is put along its line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Middle,
}

/// See the module.
pub struct Canvas<'a> {
    pixels: PixmapMut<'a>,
    /// The place of the first pixel in the whole picture.
    move_by: Transform,
}

impl<'a> Canvas<'a> {
    /// Paint on `pixels`, which start at (`x`, `y`) of the whole.
    #[must_use]
    pub fn new(pixels: PixmapMut<'a>, x: f32, y: f32) -> Self {
        Self {
            pixels,
            move_by: Transform::from_translate(-x, -y),
        }
    }

    pub fn fill(&mut self, path: Option<&Path>, color: Rgba) {
        if let Some(path) = path.filter(|_| color[3] > 0) {
            self.pixels
                .fill_path(path, &paint(color), FillRule::Winding, self.move_by, None);
        }
    }

    pub fn stroke(&mut self, path: Option<&Path>, color: Rgba, width: f32) {
        if let Some(path) = path.filter(|_| color[3] > 0 && width > 0.0) {
            let stroke = Stroke {
                width,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            self.pixels
                .stroke_path(path, &paint(color), &stroke, self.move_by, None);
        }
    }

    /// Put `picture` at `at`, whole pixels of the whole picture, as strong as
    /// `opacity`.
    pub fn put(&mut self, picture: &Pixmap, at: (f32, f32), opacity: f32) {
        let paint = PixmapPaint {
            opacity,
            ..PixmapPaint::default()
        };
        let (x, y) = (at.0 + self.move_by.tx, at.1 + self.move_by.ty);
        self.pixels.draw_pixmap(
            x as i32,
            y as i32,
            picture.as_ref(),
            &paint,
            Transform::identity(),
            None,
        );
    }

    /// Write `text`, `size` high, across the height of `y`, no longer than
    /// `room`.
    #[expect(clippy::too_many_arguments, reason = "a text has all of these")]
    pub fn text(
        &mut self,
        text: &str,
        (x, y): (f32, f32),
        align: Align,
        size: f32,
        room: f32,
        color: Rgba,
        halo: Option<Rgba>,
    ) {
        let long = font::length(text) + font::STROKE;
        let scale = (size / 100.0).min(room / long);
        let left = match align {
            Align::Left => x + font::STROKE / 2.0 * scale,
            Align::Middle => x - (long - font::STROKE) / 2.0 * scale,
        };
        let path = font::strokes(text, scale, left, y - 50.0 * scale);
        // Never thinner than what reads on a video.
        let width = (font::STROKE * scale).max(1.3);
        if let Some(halo) = halo {
            self.stroke(path.as_ref(), halo, width + 2.5);
        }
        self.stroke(path.as_ref(), color, width);
    }
}

fn paint(color: Rgba) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8(color[0], color[1], color[2], color[3]);
    paint
}
