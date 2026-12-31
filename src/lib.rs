//! OR Input Overlay: the keyboard, the mouse and the gamepad in a scene of
//! OpenRecord.
//!
//! OpenRecord starts the program, tells it what is pressed on the devices it
//! asked for, and asks it for pictures. The program keeps what is held now and
//! nothing else: `inputs` holds all of it, and `app` what is sent back.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]

pub mod app;
mod bodies;
pub mod canvas;
pub mod draw;
pub mod font;
pub mod inputs;
pub mod layout;
pub mod legends;
pub mod settings;
mod skin;
