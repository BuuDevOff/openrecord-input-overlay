//! The picture of a source. What never changes is painted once for the
//! settings; then only the things that look different are painted again.

use tiny_skia::{IntRect, Path, Pixmap};

use crate::bodies;
use crate::canvas::{outline, rounded, Align, Canvas, Rect};
use crate::inputs::{Chip, How, Line, Look, DIRECTIONS, FADES, LENGTHS, STEPS};
use crate::layout::{Item, Kind, Layout, Shape};
use crate::legends::{legend, Legend};
use crate::settings::{Rgba, Settings};
use crate::skin::{fainter, mix, Skin};

/// The largest picture OpenRecord takes.
const MAX_WIDTH: f32 = 3840.0;
const MAX_HEIGHT: f32 = 2160.0;
/// Around the keys, in keys.
const MARGIN: f32 = 0.3;
/// The room for the history, and between it and the keys.
const HISTORY: f32 = 4.2;
const HISTORY_GAP: f32 = 0.35;

/// What is shown at one moment.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Shown {
    pub looks: Vec<Look>,
    pub lines: Vec<Line>,
    pub paused: bool,
}

/// See the module.
pub struct Painter {
    layout: Layout,
    settings: Settings,
    skin: Skin,
    /// The side of a key, in pixels.
    unit: f32,
    /// What never changes.
    base: Pixmap,
    /// The picture as OpenRecord takes it: straight alpha.
    rgba: Vec<u8>,
    drawn: Option<Shown>,
    /// The empty picture was given.
    is_blank: bool,
    /// How many pixels were painted since the start: what the tests look at.
    painted: u64,
}

impl Painter {
    /// `None` only when there is no memory for the picture.
    #[must_use]
    pub fn new(layout: Layout, settings: Settings) -> Option<Self> {
        let keys = layout.width + 2.0 * MARGIN;
        let wide = if settings.history.on {
            keys + HISTORY_GAP + HISTORY
        } else {
            keys
        };
        let high = layout.height + 2.0 * MARGIN;
        let unit = settings
            .unit
            .min((MAX_WIDTH / wide).floor())
            .min((MAX_HEIGHT / high).floor());
        let mut base = Pixmap::new((wide * unit).ceil() as u32, (high * unit).ceil() as u32)?;
        let skin = Skin::of(&settings);
        let mut canvas = Canvas::new(base.as_mut(), 0.0, 0.0);
        let plate = Rect::new(0.0, 0.0, (keys * unit).ceil(), (high * unit).ceil());
        if let Some(color) = skin.plate {
            canvas.fill(rounded(plate, unit * 0.36).as_ref(), color);
        }
        let mut painter = Self {
            rgba: vec![0; base.data().len()],
            layout,
            settings,
            skin,
            unit,
            base,
            drawn: None,
            is_blank: false,
            painted: 0,
        };
        // The drawings behind the rest never change either.
        let mut base = painter.base.clone();
        let mut canvas = Canvas::new(base.as_mut(), 0.0, 0.0);
        for item in painter
            .layout
            .items
            .iter()
            .filter(|item| item.kind == Kind::Body)
        {
            painter.body(&mut canvas, item);
        }
        painter.base = base;
        Some(painter)
    }

    #[must_use]
    pub fn width(&self) -> u32 {
        self.base.width()
    }

    #[must_use]
    pub fn height(&self) -> u32 {
        self.base.height()
    }

    /// The picture: red, green, blue and straight alpha.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// Write the picture as a PNG.
    pub fn save(&self, file: &std::path::Path) -> Result<(), String> {
        let mut pixels = self.base.clone();
        for (pixel, rgba) in pixels
            .pixels_mut()
            .iter_mut()
            .zip(self.rgba.as_chunks::<4>().0)
        {
            let [r, g, b, a] = *rgba;
            *pixel = tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
        }
        pixels.save_png(file).map_err(|error| error.to_string())
    }

    /// How many pixels were painted since the start.
    #[must_use]
    pub const fn painted(&self) -> u64 {
        self.painted
    }

    /// Paint `shown`; whether the picture changed.
    pub fn show(&mut self, shown: Shown) -> bool {
        self.is_blank = false;
        let Some(before) = self.drawn.take() else {
            self.paint(
                Rect::new(0.0, 0.0, self.width() as f32, self.height() as f32),
                &shown,
            );
            self.drawn = Some(shown);
            return true;
        };
        let changed = before != shown;
        if changed {
            for (n, look) in shown.looks.iter().enumerate() {
                if before.looks.get(n) != Some(look) {
                    self.paint(self.place(&self.layout.items[n]).outward(), &shown);
                }
            }
            if before.lines != shown.lines {
                self.paint(self.history().outward(), &shown);
            }
            if before.paused != shown.paused {
                self.paint(self.sign().outward(), &shown);
            }
        }
        self.drawn = Some(shown);
        changed
    }

    /// Show nothing, at the same size; whether the picture changed.
    pub fn blank(&mut self) -> bool {
        self.rgba.fill(0);
        let was_blank = std::mem::replace(&mut self.is_blank, true);
        self.drawn.take().is_some() || !was_blank
    }

    /// Where `item` is, on whole pixels.
    fn place(&self, item: &Item) -> Rect {
        let at = |side: f32| ((side + MARGIN) * self.unit).round();
        let (x, y) = (at(item.x), at(item.y));
        Rect::new(x, y, at(item.x + item.w) - x, at(item.y + item.h) - y)
    }

    fn history(&self) -> Rect {
        let left = (self.layout.width + 2.0 * MARGIN + HISTORY_GAP) * self.unit;
        Rect::new(left, 0.0, self.width() as f32 - left, self.height() as f32)
    }

    /// The sign that nothing is read, in the corner of the plate.
    fn sign(&self) -> Rect {
        let side = self.unit * 0.62;
        let right = (self.layout.width + 2.0 * MARGIN) * self.unit;
        Rect::new(
            right - side - self.unit * 0.08,
            self.unit * 0.08,
            side,
            side,
        )
    }

    /// Paint everything that touches `part` again, on what never changes.
    fn paint(&mut self, part: Rect, shown: &Shown) {
        let whole = IntRect::from_xywh(0, 0, self.width(), self.height());
        let wanted = IntRect::from_xywh(
            part.x as i32,
            part.y as i32,
            (part.w as u32).max(1),
            (part.h as u32).max(1),
        );
        let area = whole
            .zip(wanted)
            .and_then(|(whole, wanted)| whole.intersect(&wanted));
        let Some((area, mut pixels)) =
            area.and_then(|area| Some((area, self.base.clone_rect(area)?)))
        else {
            return;
        };
        let (x, y) = (area.x() as f32, area.y() as f32);
        let part = Rect::new(x, y, area.width() as f32, area.height() as f32);
        let mut canvas = Canvas::new(pixels.as_mut(), x, y);
        for (item, look) in self.layout.items.iter().zip(&shown.looks) {
            if self.place(item).outward().touches(part) {
                self.item(&mut canvas, item, *look);
            }
        }
        if !shown.lines.is_empty() && self.history().touches(part) {
            self.lines(&mut pixels, (x, y), &shown.lines);
        }
        if shown.paused && self.sign().outward().touches(part) {
            self.pause(&mut Canvas::new(pixels.as_mut(), x, y));
        }
        let row = area.width() as usize * 4;
        let across = self.width() as usize * 4;
        for (n, from) in pixels.data().chunks_exact(row).enumerate() {
            let start = (area.y() as usize + n) * across + area.x() as usize * 4;
            straight(from, &mut self.rgba[start..start + row]);
        }
        self.painted += u64::from(area.width()) * u64::from(area.height());
    }

    fn item(&self, canvas: &mut Canvas<'_>, item: &Item, look: Look) {
        let rect = self.place(item);
        match (item.kind, look.how) {
            (Kind::Body, _) => {}
            (Kind::Key, _) => self.key(canvas, item, rect, look.held),
            (Kind::PadButton, _) => self.pad_button(canvas, item, rect, look.held),
            (Kind::MouseButton, _) => self.mouse_button(canvas, item, rect, look.held),
            (Kind::Trigger, how) => self.trigger(canvas, item, rect, how),
            (Kind::Stick, how) => self.stick(canvas, rect, look.held, how),
            (Kind::Wheel, how) => self.wheel(canvas, rect, look.held, how),
            (Kind::MouseMove, how) => self.needle(canvas, rect, how),
        }
    }

    /// The thickness of an edge.
    fn line(&self) -> f32 {
        let thin = if self.skin.halo.is_some() {
            0.036
        } else {
            0.022
        };
        (self.unit * thin).max(1.0)
    }

    fn body(&self, canvas: &mut Canvas<'_>, item: &Item) {
        let line = self.line() * 1.4;
        let path = bodies::body(&item.code, self.place(item).inside(line + self.unit * 0.04));
        canvas.fill(path.as_ref(), self.skin.body);
        if let Some(halo) = self.skin.halo {
            canvas.stroke(path.as_ref(), halo, line + 2.5);
        }
        canvas.stroke(path.as_ref(), self.skin.body_edge, line);
    }

    /// A face with its edge, or what is pressed: gives back where its legend
    /// goes, and in which color.
    fn cap(
        &self,
        canvas: &mut Canvas<'_>,
        rect: Rect,
        held: bool,
        form: impl Fn(Rect) -> Option<Path>,
    ) -> (Rect, Rgba) {
        let skin = &self.skin;
        let rect = rect.inside((self.unit * 0.045).max(1.0));
        let ink = if held { skin.on_accent } else { skin.ink };
        if skin.raised {
            let face = if held { skin.accent } else { skin.face };
            let side = if held {
                mix(skin.accent, [0, 0, 0, 0], 0.45)
            } else {
                skin.edge
            };
            canvas.fill(form(rect).as_ref(), side);
            let (top, bottom) = if held { (0.07, 0.05) } else { (0.02, 0.12) };
            let (top, bottom, aside) = (top * self.unit, bottom * self.unit, 0.045 * self.unit);
            let over = Rect::new(
                rect.x + aside,
                rect.y + top,
                rect.w - 2.0 * aside,
                rect.h - top - bottom,
            );
            let path = form(over);
            canvas.fill(path.as_ref(), face);
            let shine = [255, 255, 255, if held { 0x38 } else { 0x16 }];
            let line = self.line();
            canvas.stroke(form(over.inside(line / 2.0)).as_ref(), shine, line);
            return (over, ink);
        }
        let line = self.line();
        let path = form(rect);
        let edge = form(rect.inside(line / 2.0));
        if held {
            canvas.fill(path.as_ref(), skin.accent);
            canvas.stroke(edge.as_ref(), [255, 255, 255, 0x40], line);
        } else {
            canvas.fill(path.as_ref(), skin.face);
            if let Some(halo) = skin.halo {
                canvas.stroke(edge.as_ref(), halo, line + 2.5);
            }
            canvas.stroke(edge.as_ref(), skin.edge, line);
        }
        (rect, ink)
    }

    fn key(&self, canvas: &mut Canvas<'_>, item: &Item, rect: Rect, held: bool) {
        let round = self.unit * 0.17;
        let (face, ink) = match item.shape {
            Some(Shape::IsoEnter) => {
                let (face, ink) = self.cap(canvas, rect, held, |rect| {
                    iso_enter(rect, round, self.unit * 0.09)
                });
                // The legend is in the upper part.
                (Rect::new(face.x, face.y, face.w, face.h * 0.5), ink)
            }
            Some(Shape::Round) => self.cap(canvas, rect, held, |rect| rounded(rect, rect.w)),
            None => self.cap(canvas, rect, held, |rect| rounded(rect, round)),
        };
        if let Some(label) = &item.label {
            self.word(canvas, face, label, ink, held);
            return;
        }
        // Nothing is written on a space bar.
        if item.code == "Space" {
            return;
        }
        let legend = legend(&item.code, self.settings.keyboard);
        match legend.shift {
            None => self.word(canvas, face, legend.main, ink, held),
            Some(shift) => self.signs(canvas, face, legend, shift, ink, held),
        }
    }

    fn halo(&self, held: bool) -> Option<Rgba> {
        self.skin.halo.filter(|_| !held)
    }

    /// One text in the middle of `face`.
    fn word(&self, canvas: &mut Canvas<'_>, face: Rect, text: &str, ink: Rgba, held: bool) {
        let size = match (text.chars().count(), text.chars().next()) {
            (1, Some(sign)) if sign.is_ascii() => 0.32,
            (1, _) => 0.28,
            (2, _) => 0.25,
            _ => 0.21,
        };
        let size = (size * self.unit).min(face.h * 0.62);
        let room = face.w - self.unit * 0.16;
        canvas.text(
            text,
            face.middle(),
            Align::Middle,
            size,
            room,
            ink,
            self.halo(held),
        );
    }

    /// The two or three signs of a key.
    fn signs(
        &self,
        canvas: &mut Canvas<'_>,
        face: Rect,
        legend: Legend,
        shift: &str,
        ink: Rgba,
        held: bool,
    ) {
        let (size, room) = (self.unit * 0.19, self.unit * 0.3);
        let (x, y) = face.middle();
        let (left, right) = match legend.third {
            Some(_) => (x - self.unit * 0.19, x + self.unit * 0.2),
            None => (x, x),
        };
        let (up, down) = (y - self.unit * 0.19, y + self.unit * 0.19);
        let dim = if held {
            mix(ink, self.skin.accent, 0.25)
        } else {
            self.skin.dim
        };
        let halo = self.halo(held);
        let mut write =
            |text, at, color| canvas.text(text, at, Align::Middle, size, room, color, halo);
        write(shift, (left, up), dim);
        write(legend.main, (left, down), ink);
        if let Some(third) = legend.third {
            write(third, (right, down), dim);
        }
    }

    fn pad_button(&self, canvas: &mut Canvas<'_>, item: &Item, rect: Rect, held: bool) {
        let round = match (item.shape, item.code.as_str()) {
            (Some(Shape::Round), _) => rect.w,
            (_, "up" | "down" | "left" | "right") => self.unit * 0.13,
            _ => rect.h * 0.46,
        };
        let (face, ink) = self.cap(canvas, rect, held, |rect| rounded(rect, round));
        let label = match (&item.label, item.code.as_str()) {
            (Some(label), _) => label.as_str(),
            (None, "south" | "east" | "west" | "north") => {
                return self.four_dots(canvas, face, &item.code, ink, held);
            }
            (None, "guide") => {
                let (x, y) = face.middle();
                let side = face.w * 0.3;
                let dot = Rect::new(x - side / 2.0, y - side / 2.0, side, side);
                return canvas.fill(rounded(dot, side).as_ref(), ink);
            }
            (None, "up") => "↑",
            (None, "down") => "↓",
            (None, "left") => "←",
            (None, "right") => "→",
            (None, "l1") => "L1",
            (None, "r1") => "R1",
            (None, "start") => "☰",
            (None, _) => return self.two_sheets(canvas, face, ink),
        };
        let size = (self.unit * 0.3).min(face.h * 0.5);
        canvas.text(
            label,
            face.middle(),
            Align::Middle,
            size,
            face.w * 0.72,
            ink,
            self.halo(held),
        );
    }

    /// The place of a button among the four, for a gamepad without letters.
    fn four_dots(&self, canvas: &mut Canvas<'_>, face: Rect, code: &str, ink: Rgba, held: bool) {
        let (x, y) = face.middle();
        let (away, small, large) = (face.w * 0.2, face.w * 0.05, face.w * 0.13);
        for (place, dx, dy) in [
            ("south", 0.0, 1.0),
            ("east", 1.0, 0.0),
            ("west", -1.0, 0.0),
            ("north", 0.0, -1.0),
        ] {
            let is_it = place == code;
            let radius = if is_it { large } else { small };
            let (x, y) = (x + dx * away, y + dy * away);
            let dot = Rect::new(x - radius, y - radius, radius * 2.0, radius * 2.0);
            let color = if is_it || held { ink } else { self.skin.dim };
            canvas.fill(rounded(dot, radius).as_ref(), color);
        }
    }

    /// Two sheets one over the other: the Select button.
    fn two_sheets(&self, canvas: &mut Canvas<'_>, face: Rect, ink: Rgba) {
        let (x, y) = face.middle();
        let side = face.h.min(face.w) * 0.36;
        let line = (side * 0.13).max(1.0);
        for (dx, dy) in [(-0.68, -0.68), (-0.32, -0.32)] {
            let sheet = Rect::new(x + side * dx, y + side * dy, side, side);
            canvas.stroke(rounded(sheet, side * 0.2).as_ref(), ink, line);
        }
    }

    fn mouse_button(&self, canvas: &mut Canvas<'_>, item: &Item, rect: Rect, held: bool) {
        let (large, small) = (rect.w.min(rect.h) * 0.84, self.unit * 0.12);
        let rounds = match item.code.as_str() {
            "1" => [large, small, small, small],
            "2" => [small, large, small, small],
            _ => [small; 4],
        };
        let form = |rect: Rect| {
            let (right, bottom) = (rect.x + rect.w, rect.y + rect.h);
            outline(&[
                (rect.x, rect.y, rounds[0]),
                (right, rect.y, rounds[1]),
                (right, bottom, rounds[2]),
                (rect.x, bottom, rounds[3]),
            ])
        };
        let (face, ink) = self.cap(canvas, rect, held, form);
        if let Some(label) = &item.label {
            self.word(canvas, face, label, ink, held);
        }
    }

    /// The groove a stick, a wheel or a needle moves in.
    fn groove(&self, canvas: &mut Canvas<'_>, rect: Rect, round: f32) {
        let line = self.line();
        // The halo stays in the place of the item too.
        let path = rounded(rect.inside(line + 1.3), round);
        if self.skin.halo.is_some() {
            canvas.stroke(
                path.as_ref(),
                self.skin.halo.unwrap_or_default(),
                line + 2.5,
            );
        } else {
            canvas.fill(path.as_ref(), fainter(self.skin.body, 0.9));
        }
        canvas.stroke(path.as_ref(), self.skin.edge, line);
    }

    fn wheel(&self, canvas: &mut Canvas<'_>, rect: Rect, held: bool, how: How) {
        let turned = matches!(how, How::Wheel(_));
        let (face, ink) = self.cap(canvas, rect, held || turned, |rect| rounded(rect, rect.w));
        let (x, y) = face.middle();
        let size = face.w * 0.46;
        match how {
            How::Wheel(way) => {
                let sign = if way > 0 { "↓" } else { "↑" };
                canvas.text(sign, (x, y), Align::Middle, size * 1.35, face.w, ink, None);
            }
            _ => {
                let line = (self.unit * 0.036).max(1.2);
                for step in [-1.0, 0.0, 1.0] {
                    let y = y + step * face.h * 0.16;
                    let notch = outline(&[(x - size / 2.0, y, 0.0), (x + size / 2.0, y, 0.0)]);
                    canvas.stroke(notch.as_ref(), ink, line);
                }
            }
        }
    }

    fn needle(&self, canvas: &mut Canvas<'_>, rect: Rect, how: How) {
        self.groove(canvas, rect, rect.w);
        let (x, y) = rect.middle();
        let moving = match how {
            How::Needle(direction, length) if length > 0 => Some((direction, length)),
            _ => None,
        };
        let dot = |x: f32, y: f32, radius: f32| {
            rounded(
                Rect::new(x - radius, y - radius, radius * 2.0, radius * 2.0),
                radius,
            )
        };
        let Some((direction, length)) = moving else {
            canvas.fill(dot(x, y, rect.w * 0.07).as_ref(), self.skin.dim);
            return;
        };
        let turn = f32::from(direction) / f32::from(DIRECTIONS) * std::f32::consts::TAU;
        let away = rect.w * (0.06 + 0.26 * f32::from(length) / f32::from(LENGTHS));
        let (to_x, to_y) = (x + turn.cos() * away, y + turn.sin() * away);
        let path = outline(&[(x, y, 0.0), (to_x, to_y, 0.0)]);
        canvas.stroke(path.as_ref(), self.skin.accent, rect.w * 0.085);
        canvas.fill(dot(to_x, to_y, rect.w * 0.105).as_ref(), self.skin.accent);
        canvas.fill(
            dot(to_x, to_y, rect.w * 0.045).as_ref(),
            self.skin.on_accent,
        );
    }

    fn stick(&self, canvas: &mut Canvas<'_>, rect: Rect, held: bool, how: How) {
        self.groove(canvas, rect, rect.w);
        let (dx, dy) = match how {
            How::Stick(x, y) => (f32::from(x) / STEPS, f32::from(y) / STEPS),
            _ => (0.0, 0.0),
        };
        let side = rect.w * 0.62;
        let reach = (rect.w - side) / 2.0;
        let (x, y) = rect.middle();
        let head = Rect::new(
            x + dx * reach - side / 2.0,
            y + dy * reach - side / 2.0,
            side,
            side,
        );
        let (face, ink) = self.cap(canvas, head, held, |rect| rounded(rect, rect.w));
        // The hollow of the thumb, in color once the stick is pushed.
        let pushed = (dx, dy) != (0.0, 0.0) && !held;
        let color = if pushed {
            self.skin.accent
        } else {
            fainter(ink, 0.5)
        };
        let line = self.unit * if pushed { 0.075 } else { 0.036 };
        canvas.stroke(
            rounded(face.inside(face.w * 0.2), face.w).as_ref(),
            color,
            line.max(1.2),
        );
    }

    fn trigger(&self, canvas: &mut Canvas<'_>, item: &Item, rect: Rect, how: How) {
        let level = match how {
            How::Level(level) => f32::from(level) / STEPS,
            _ => 0.0,
        };
        let round = rect.h * 0.42;
        let (face, ink) = self.cap(canvas, rect, false, |rect| rounded(rect, round));
        let side = if item.code == "left" { "L2" } else { "R2" };
        let label = item.label.as_deref().unwrap_or(side);
        let size = (self.unit * 0.24).min(face.h * 0.46);
        let write = |canvas: &mut Canvas<'_>, color, halo| {
            canvas.text(
                label,
                face.middle(),
                Align::Middle,
                size,
                face.w * 0.7,
                color,
                halo,
            );
        };
        write(canvas, ink, self.halo(false));
        if level <= 0.0 {
            return;
        }
        // The full trigger, of which only the part pulled is kept.
        let full = face.inside(self.line());
        let part = Rect::new(full.x, full.y, full.w * level, full.h).outward();
        let size = IntRect::from_xywh(part.x as i32, part.y as i32, part.w as u32, part.h as u32);
        let Some(mut pixels) = size.and_then(|size| Pixmap::new(size.width(), size.height()))
        else {
            return;
        };
        let mut inside = Canvas::new(pixels.as_mut(), part.x, part.y);
        inside.fill(rounded(full, round).as_ref(), self.skin.accent);
        write(&mut inside, self.skin.on_accent, None);
        canvas.put(&pixels, (part.x, part.y), 1.0);
    }

    fn lines(&self, pixels: &mut Pixmap, at: (f32, f32), lines: &[Line]) {
        let room = self.history();
        let margin = MARGIN * self.unit;
        let rows = self.settings.history.rows as f32;
        let step = ((room.h - 2.0 * margin) / rows).min(self.unit * 0.92);
        for (n, line) in lines.iter().enumerate() {
            let row = Rect::new(room.x, margin + step * n as f32, room.w, step).outward();
            let Some(mut own) = Pixmap::new(row.w as u32, row.h as u32) else {
                return;
            };
            let mut canvas = Canvas::new(own.as_mut(), row.x, row.y);
            self.chips(&mut canvas, Rect::new(room.x, row.y, room.w, step), line);
            let ink = f32::from(line.ink) / f32::from(FADES);
            Canvas::new(pixels.as_mut(), at.0, at.1).put(&own, (row.x, row.y), ink);
        }
    }

    /// One line of the history: a small key for each thing pressed.
    fn chips(&self, canvas: &mut Canvas<'_>, row: Rect, line: &Line) {
        let high = row.h * 0.86;
        let size = high * 0.36;
        let text_of = |chip: &Chip| match chip {
            Chip::Item(n) => self.name(&self.layout.items[*n]),
            Chip::Wheel(_) => None,
        };
        let count = (line.count > 1).then(|| format!("×{}", line.count));
        let long = |text: &str| crate::font::length(text) * size / 100.0;
        let width = |text: &Option<String>| {
            text.as_ref()
                .map_or(high, |text| (long(text) + high * 0.62).max(high))
        };
        let names: Vec<_> = line.chips.iter().map(text_of).collect();
        let gap = high * 0.08;
        let whole = names.iter().map(|name| width(name) + gap).sum::<f32>()
            + count.as_ref().map_or(0.0, |count| long(count) + high * 0.4);
        // Many keys at once are drawn narrower, to stay in the row.
        let by = (row.w / whole).min(1.0);
        let mut x = row.x;
        for (chip, name) in line.chips.iter().zip(&names) {
            let wide = width(name) * by;
            let place = Rect::new(x, row.y, wide, high);
            let form = |rect: Rect| rounded(rect, high * 0.24);
            let (face, ink) = self.cap(canvas, place, false, form);
            match name {
                Some(name) => {
                    canvas.text(
                        name,
                        face.middle(),
                        Align::Middle,
                        size,
                        wide * 0.84,
                        ink,
                        self.halo(false),
                    );
                }
                None => self.sign_of(canvas, face, *chip, ink),
            }
            x += wide + gap * by;
        }
        if let Some(count) = count {
            let at = (x + high * 0.16 * by, row.y + high / 2.0);
            let halo = self.skin.halo.or(Some([0, 0, 0, 0x96]));
            let color = if self.skin.halo.is_some() {
                self.skin.dim
            } else {
                [255; 4]
            };
            canvas.text(&count, at, Align::Left, size, row.w, color, halo);
        }
    }

    /// The name of `item` in the history; none when it is drawn.
    fn name(&self, item: &Item) -> Option<String> {
        if let Some(label) = item.label.as_ref().filter(|label| !label.trim().is_empty()) {
            return Some(label.clone());
        }
        let name = match (item.kind, item.code.as_str()) {
            (Kind::Key, code) => legend(code, self.settings.keyboard).main,
            (Kind::PadButton, "up") => "↑",
            (Kind::PadButton, "down") => "↓",
            (Kind::PadButton, "left") => "←",
            (Kind::PadButton, "right") => "→",
            (Kind::PadButton, "l1") => "L1",
            (Kind::PadButton, "r1") => "R1",
            (Kind::PadButton, "start") => "☰",
            (Kind::Trigger, "left") => "L2",
            (Kind::Trigger, _) => "R2",
            (Kind::Stick, "left") => "L3",
            (Kind::Stick, _) => "R3",
            _ => return None,
        };
        Some(name.to_owned())
    }

    /// What has no name: a button of the mouse, the wheel, a button by its
    /// place.
    fn sign_of(&self, canvas: &mut Canvas<'_>, face: Rect, chip: Chip, ink: Rgba) {
        let item = match chip {
            Chip::Item(n) => Some(&self.layout.items[n]),
            Chip::Wheel(_) => None,
        };
        match item {
            Some(item) if item.kind == Kind::PadButton => match item.code.as_str() {
                "guide" => {
                    let dot = face.inside(face.w * 0.34);
                    canvas.fill(rounded(dot, dot.w).as_ref(), ink);
                }
                "select" => self.two_sheets(canvas, face, ink),
                code => self.four_dots(canvas, face, code, ink, false),
            },
            _ => self.small_mouse(canvas, face, item, chip, ink),
        }
    }

    fn small_mouse(
        &self,
        canvas: &mut Canvas<'_>,
        face: Rect,
        item: Option<&Item>,
        chip: Chip,
        ink: Rgba,
    ) {
        let (x, y) = face.middle();
        let (high, wide) = (face.h * 0.62, face.h * 0.44);
        let body = Rect::new(x - wide / 2.0, y - high / 2.0, wide, high);
        let line = (self.unit * 0.036).max(1.2);
        let accent = self.skin.accent;
        let half = Rect::new(body.x, body.y, wide / 2.0, high * 0.46);
        let pressed = match item.map(|item| item.code.as_str()) {
            Some("1") => outline(&[
                (half.x, half.y, wide * 0.45),
                (x, half.y, 0.0),
                (x, half.y + half.h, 0.0),
                (half.x, half.y + half.h, 0.0),
            ]),
            Some("2") => outline(&[
                (x, half.y, 0.0),
                (x + half.w, half.y, wide * 0.45),
                (x + half.w, half.y + half.h, 0.0),
                (x, half.y + half.h, 0.0),
            ]),
            Some(side @ ("4" | "5")) => {
                let y = body.y + high * if side == "4" { 0.62 } else { 0.4 };
                rounded(
                    Rect::new(body.x - wide * 0.2, y, wide * 0.4, high * 0.18),
                    wide,
                )
            }
            _ => None,
        };
        canvas.fill(pressed.as_ref(), accent);
        canvas.stroke(rounded(body, wide * 0.46).as_ref(), ink, line);
        let middle = body.y + high * 0.26;
        match chip {
            Chip::Wheel(way) => {
                let sign = if way > 0 { "↓" } else { "↑" };
                canvas.text(sign, (x, y), Align::Middle, high * 0.5, wide, ink, None);
            }
            Chip::Item(_) if pressed.is_none() => {
                let wheel = Rect::new(
                    x - wide * 0.15,
                    middle - high * 0.13,
                    wide * 0.3,
                    high * 0.26,
                );
                canvas.fill(rounded(wheel, wide).as_ref(), accent);
            }
            Chip::Item(_) => {}
        }
    }

    /// Two bars in a circle.
    fn pause(&self, canvas: &mut Canvas<'_>) {
        let rect = self.sign();
        canvas.fill(rounded(rect, rect.w).as_ref(), [0x14, 0x11, 0x1f, 0xf0]);
        let ring = rounded(rect.inside(self.line() / 2.0), rect.w);
        canvas.stroke(ring.as_ref(), [255, 255, 255, 0x70], self.line());
        let (x, y) = rect.middle();
        for side in [-1.0, 1.0] {
            let bar = Rect::new(
                x + side * rect.w * 0.13 - rect.w * 0.055,
                y - rect.h * 0.18,
                rect.w * 0.11,
                rect.h * 0.36,
            );
            canvas.fill(rounded(bar, rect.w * 0.04).as_ref(), [255, 255, 255, 0xe6]);
        }
    }
}

/// The Enter key of European keyboards, in the box of its two rows.
fn iso_enter(rect: Rect, round: f32, gap: f32) -> Option<Path> {
    let (right, bottom) = (rect.x + rect.w, rect.y + rect.h);
    // The lower part is a quarter of a key narrower: a sixth of the whole.
    let step = rect.x + (rect.w + gap) / 6.0;
    let under = rect.y + (rect.h - gap) / 2.0;
    outline(&[
        (rect.x, rect.y, round),
        (right, rect.y, round),
        (right, bottom, round),
        (step, bottom, round),
        (step, under, round * 0.5),
        (rect.x, under, round),
    ])
}

/// `from`, premultiplied, written in `to` with straight alpha.
fn straight(from: &[u8], to: &mut [u8]) {
    for (from, to) in from
        .as_chunks::<4>()
        .0
        .iter()
        .zip(to.as_chunks_mut::<4>().0)
    {
        *to = match from[3] {
            0 => [0; 4],
            255 => *from,
            alpha => {
                let part = |value: u8| {
                    let alpha = u16::from(alpha);
                    ((u16::from(value) * 255 + alpha / 2) / alpha).min(255) as u8
                };
                [part(from[0]), part(from[1]), part(from[2]), alpha]
            }
        };
    }
}

/// Two lines of text on a plate, in place of a layout that cannot be shown.
#[must_use]
pub fn message(texts: &[String; 2], settings: &Settings) -> Option<(u32, u32, Vec<u8>)> {
    let unit = settings.unit;
    let skin = Skin::of(settings);
    let size = unit * 0.26;
    let long = |text: &String| crate::font::length(text) * size / 100.0;
    let wide = (long(&texts[0]).max(long(&texts[1])) + unit * 1.0)
        .min(MAX_WIDTH)
        .ceil();
    let high = (unit * 1.7).ceil();
    let mut pixels = Pixmap::new(wide as u32, high as u32)?;
    let mut canvas = Canvas::new(pixels.as_mut(), 0.0, 0.0);
    let plate = rounded(Rect::new(0.0, 0.0, wide, high), unit * 0.3);
    canvas.fill(plate.as_ref(), [0x14, 0x11, 0x1f, 0xf0]);
    let white = [0xf4, 0xf2, 0xfa, 0xff];
    for (n, text) in texts.iter().enumerate() {
        let at = (unit * 0.5, high * (0.34 + 0.34 * n as f32));
        let color = if n == 0 {
            white
        } else {
            [0xa9, 0xa4, 0xba, 0xff]
        };
        canvas.text(
            text,
            at,
            Align::Left,
            size,
            wide - unit * 0.8,
            color,
            skin.halo,
        );
    }
    let mut rgba = vec![0; pixels.data().len()];
    straight(pixels.data(), &mut rgba);
    Some((pixels.width(), pixels.height(), rgba))
}

#[cfg(test)]
mod tests;
