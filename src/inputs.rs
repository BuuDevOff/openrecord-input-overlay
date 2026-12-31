//! What is held now, and the short history.
//!
//! This is the only place that knows a key, and it knows as little as it can:
//! whether each thing of the layout is held, and the few lines of the history
//! when the user turned it on. A key that is not in the layout is forgotten as
//! it comes. Nothing here can be printed: no type that holds a key has `Debug`.

use std::collections::VecDeque;

use openrecord_plugin_kit::protocol::Input;

use crate::layout::{Item, Kind, Layout};
use crate::legends;
use crate::settings::{History, Settings};

/// A press shorter than this is still shown for as long.
const FLASH_US: u64 = 80_000;
/// How long a turn of the wheel is shown.
const WHEEL_US: u64 = 160_000;
/// The time in which the needle of the mouse falls by two thirds.
const REST_US: f32 = 90_000.0;
/// The steps of a trigger, and of the way of a stick to one side.
pub const STEPS: f32 = 32.0;
/// The directions of the needle.
pub const DIRECTIONS: u8 = 32;
/// The steps of its length.
pub const LENGTHS: u8 = 8;
/// The steps in which a line of the history fades.
pub const FADES: u8 = 10;
/// The most signs in a line.
const MAX_CHIPS: usize = 5;

/// How one thing of the layout looks. Two that are equal are the same picture.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Look {
    pub held: bool,
    pub how: How,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum How {
    #[default]
    Plain,
    /// A trigger, from 0 to [`STEPS`].
    Level(u8),
    /// A stick, each way from -[`STEPS`] to [`STEPS`].
    Stick(i8, i8),
    /// The wheel: 1 down, -1 up.
    Wheel(i8),
    /// The needle of the mouse: one of [`DIRECTIONS`] and of [`LENGTHS`].
    Needle(u8, u8),
}

/// One sign of a line.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Chip {
    /// This item of the layout.
    Item(usize),
    /// The wheel: 1 down, -1 up.
    Wheel(i8),
}

/// A line of the history, as it is drawn.
#[derive(Clone, PartialEq, Eq)]
pub struct Line {
    pub chips: Vec<Chip>,
    /// How many times in a row.
    pub count: u16,
    /// 1 to [`FADES`].
    pub ink: u8,
}

struct Row {
    chips: Vec<Chip>,
    count: u16,
    at_us: u64,
}

/// What one source knows.
pub struct Inputs {
    held: Vec<bool>,
    /// Until when each is shown held all the same.
    flash: Vec<u64>,
    triggers: [f32; 2],
    sticks: [[f32; 2]; 2],
    wheel: (i8, u64),
    /// How fast the mouse goes, and when that was counted.
    speed: [f32; 2],
    counted_us: u64,
    /// The newest first.
    rows: VecDeque<Row>,
}

impl Inputs {
    #[must_use]
    pub fn new(layout: &Layout) -> Self {
        let count = layout.items.len();
        Self {
            held: vec![false; count],
            flash: vec![0; count],
            triggers: [0.0; 2],
            sticks: [[0.0; 2]; 2],
            wheel: (0, 0),
            speed: [0.0; 2],
            counted_us: 0,
            rows: VecDeque::new(),
        }
    }

    /// Let go of everything and forget the history.
    pub fn clear(&mut self) {
        self.held.fill(false);
        self.flash.fill(0);
        self.triggers = [0.0; 2];
        self.sticks = [[0.0; 2]; 2];
        self.wheel = (0, 0);
        self.speed = [0.0; 2];
        self.rows.clear();
    }

    /// Take `events`, gathered at `now`.
    pub fn take(&mut self, layout: &Layout, settings: &Settings, now: u64, events: &[Input]) {
        for event in events {
            match event {
                Input::Key { code, down } => {
                    self.press(layout, settings, now, *down, |item| {
                        item.kind == Kind::Key && item.code == *code
                    });
                }
                Input::Button { button, down } => {
                    self.press(layout, settings, now, *down, |item| match item.kind {
                        Kind::MouseButton => item.code.parse() == Ok(*button),
                        Kind::Wheel => *button == 3,
                        _ => false,
                    });
                }
                Input::Wheel { dy } if *dy != 0 => {
                    if layout.items.iter().any(|item| item.kind == Kind::Wheel) {
                        let way = dy.signum() as i8;
                        self.wheel = (way, now.saturating_add(WHEEL_US));
                        self.remember(settings.history, now, vec![Chip::Wheel(way)]);
                    }
                }
                Input::Move { dx, dy } => {
                    self.slow_down(now);
                    // What was added falls by itself: at a steady speed the sum
                    // is that speed, in points a second.
                    self.speed[0] += *dx as f32 * 1e6 / REST_US;
                    self.speed[1] += *dy as f32 * 1e6 / REST_US;
                }
                Input::PadButton { pad, button, down } if *pad == settings.pad => {
                    self.press(layout, settings, now, *down, |item| match item.kind {
                        Kind::PadButton => item.code == *button,
                        Kind::Stick => {
                            (item.code == "left" && button == "l3")
                                || (item.code == "right" && button == "r3")
                        }
                        _ => false,
                    });
                }
                Input::PadAxis { pad, axis, value } if *pad == settings.pad => {
                    let value = f32::from(*value) / 32767.0;
                    match axis.as_str() {
                        "lx" => self.sticks[0][0] = value,
                        "ly" => self.sticks[0][1] = value,
                        "rx" => self.sticks[1][0] = value,
                        "ry" => self.sticks[1][1] = value,
                        "l2" => self.pull(layout, settings, now, 0, value),
                        "r2" => self.pull(layout, settings, now, 1, value),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        self.forget(settings.history, now);
    }

    fn press(
        &mut self,
        layout: &Layout,
        settings: &Settings,
        now: u64,
        down: bool,
        is_it: impl Fn(&Item) -> bool,
    ) {
        let mut first = None;
        for (n, _) in layout
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| is_it(item))
        {
            if down && !self.held[n] {
                self.flash[n] = now.saturating_add(FLASH_US);
                first = first.or(Some(n));
            }
            self.held[n] = down;
        }
        if let Some(pressed) = first {
            self.write_down(layout, settings.history, now, pressed);
        }
    }

    /// A trigger counts as pressed past its half.
    fn pull(&mut self, layout: &Layout, settings: &Settings, now: u64, side: usize, value: f32) {
        let value = value.clamp(0.0, 1.0);
        let was = std::mem::replace(&mut self.triggers[side], value);
        let code = ["left", "right"][side];
        let mut items = layout.items.iter();
        let Some(item) = items.position(|item| item.kind == Kind::Trigger && item.code == code)
        else {
            return;
        };
        if value >= 0.5 && !self.held[item] {
            self.held[item] = true;
            self.write_down(layout, settings.history, now, item);
        } else if value < 0.35 && was >= value {
            self.held[item] = false;
        }
    }

    /// Put what was just pressed in the history, with the keys held with it.
    fn write_down(&mut self, layout: &Layout, history: History, now: u64, pressed: usize) {
        let item = &layout.items[pressed];
        let is_key = item.kind == Kind::Key;
        // The rule of the privacy: by the place of the key, whatever its label.
        if !history.on || (is_key && legends::writes(&item.code) && !history.letters) {
            return;
        }
        let is_modifier = |n: usize| {
            layout.items[n].kind == Kind::Key && legends::is_modifier(&layout.items[n].code)
        };
        // The keys held with it first, in the order they are usually written.
        let mut with: Vec<usize> = (0..self.held.len())
            .filter(|&n| is_key && self.held[n] && is_modifier(n))
            .collect();
        with.sort_by_key(|&n| {
            let code = &layout.items[n].code;
            ["Control", "Alt", "Shift", "Meta"]
                .iter()
                .position(|name| code.starts_with(name))
        });
        if !with.contains(&pressed) {
            with.truncate(MAX_CHIPS - 1);
            with.push(pressed);
        }
        with.truncate(MAX_CHIPS);
        let chips: Vec<Chip> = with.into_iter().map(Chip::Item).collect();
        // Ctrl then F5: the line of Ctrl alone becomes that of both.
        let begun = self.rows.front().is_some_and(|row| {
            row.count == 1
                && row.chips.len() < chips.len()
                && row.chips.iter().all(|chip| {
                    chips.contains(chip) && matches!(chip, Chip::Item(n) if is_modifier(*n))
                })
        });
        if begun {
            self.rows.pop_front();
        }
        self.remember(history, now, chips);
    }

    fn remember(&mut self, history: History, now: u64, chips: Vec<Chip>) {
        if !history.on {
            return;
        }
        match self.rows.front_mut() {
            Some(row) if row.chips == chips => {
                row.count = (row.count + 1).min(999);
                row.at_us = now;
            }
            _ => self.rows.push_front(Row {
                chips,
                count: 1,
                at_us: now,
            }),
        }
        self.rows.truncate(history.rows);
    }

    fn forget(&mut self, history: History, now: u64) {
        self.rows
            .retain(|row| now.saturating_sub(row.at_us) < history.stays_us);
    }

    fn slow_down(&mut self, now: u64) {
        let passed = now.saturating_sub(self.counted_us) as f32;
        let left = (-passed / REST_US).exp();
        self.speed = self.speed.map(|speed| speed * left);
        self.counted_us = self.counted_us.max(now);
    }

    /// How each thing of the layout looks at `now`.
    #[must_use]
    pub fn looks(&mut self, layout: &Layout, settings: &Settings, now: u64) -> Vec<Look> {
        self.slow_down(now);
        let items = layout.items.iter().enumerate();
        items
            .map(|(n, item)| Look {
                held: self.held[n] || now < self.flash[n],
                how: match item.kind {
                    Kind::Trigger => How::Level(
                        (self.triggers[usize::from(item.code == "right")] * STEPS).round() as u8,
                    ),
                    Kind::Stick => stick(
                        self.sticks[usize::from(item.code == "right")],
                        settings.dead_zone,
                    ),
                    Kind::Wheel if now < self.wheel.1 => How::Wheel(self.wheel.0),
                    Kind::MouseMove => needle(self.speed, settings.full_speed),
                    _ => How::Plain,
                },
            })
            .collect()
    }

    /// The history at `now`, the newest line first.
    #[must_use]
    pub fn lines(&mut self, history: History, now: u64) -> Vec<Line> {
        self.forget(history, now);
        let line = |row: &Row| {
            let age = now.saturating_sub(row.at_us) as f32 / history.stays_us as f32;
            // Whole for the first half of its time, then fainter and fainter.
            let ink = ((1.0 - age) * 2.0).min(1.0) * f32::from(FADES);
            Line {
                chips: row.chips.clone(),
                count: row.count,
                ink: (ink.ceil() as u8).clamp(1, FADES),
            }
        };
        self.rows.iter().map(line).collect()
    }
}

fn stick(at: [f32; 2], dead_zone: f32) -> How {
    let away = at[0].hypot(at[1]);
    if away <= dead_zone {
        return How::Stick(0, 0);
    }
    // From the edge of the dead zone, and never out of the circle.
    let by = ((away - dead_zone) / (1.0 - dead_zone)).min(1.0) / away * STEPS;
    How::Stick((at[0] * by).round() as i8, (at[1] * by).round() as i8)
}

fn needle(speed: [f32; 2], full_speed: f32) -> How {
    let fast = (speed[0].hypot(speed[1]) / full_speed).min(1.0);
    let length = (fast * f32::from(LENGTHS)).round() as u8;
    if length == 0 {
        return How::Needle(0, 0);
    }
    let turn = speed[1].atan2(speed[0]) / std::f32::consts::TAU;
    let direction = (turn * f32::from(DIRECTIONS)).round() as i32;
    How::Needle(direction.rem_euclid(i32::from(DIRECTIONS)) as u8, length)
}

#[cfg(test)]
mod tests;
