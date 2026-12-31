# OR Input Overlay

An [OpenRecord](https://openrecord.studio) plugin that shows your keyboard, your
mouse and your gamepad in a scene.

![Gaming keys and a mouse over a landscape, with a short history. The keys are made up.](listing/banner.png)

- Layouts: full keyboard, 60 %, gaming keys, gaming keys with the mouse, mouse,
  and two gamepads. Or [yours](docs/layout-format.md), from a JSON file.
- Legends: QWERTY, AZERTY France and AZERTY Belgium.
- Clicks, wheel and direction of the mouse. Sticks and triggers move as far as
  you push them.
- Five looks, and your color for what is pressed.
- A short history of what was pressed, off at first.
- A shortcut to hide everything at once.

The guide is in [English](docs/guide.en.md) and in [French](docs/guide.fr.md).

## Your keys stay yours

A plugin that is told your keys has to say what it does with them.

**What it is told.** OpenRecord reads the keyboard, not the plugin. It gives the
plugin the place of each key pressed, such as `KeyW`, once you allowed it. The
plugin asks only for the devices your sources show: with a gamepad on screen, it
is told no key. It asks for nothing while no source is on screen, and nothing
while you hide it.

**What it keeps.** Which things of the layout are held now, in memory. A key that
is not in the layout is dropped as it comes. With the history on, also its lines:
8 at most, 10 seconds at most. After that they are deleted, not only hidden.

**What it never does.** It writes no file, opens no connection, and sends
OpenRecord nothing but its settings, the devices it wants and pictures. It never
puts letters together into a text. [A test](tests/protocol.rs) types a word and
looks for it in every message and in the folder of the plugin.

**The history** has no letter, figure or sign, even one you gave another label.
Space, Enter and the keys that write nothing are in it. The setting **Letters in
the history** adds them, and its label warns you: a password typed then could be
read from the screen.

**When OpenRecord pauses the keys**, because you hid them or you type a password,
the plugin lets go of everything, deletes the history and shows a small sign with
two bars.

**What you still have to watch.** An overlay shows your keys live: whoever watches
a full keyboard can read what you type, one key after the other, with or without
the history. Show the gaming keys rather than a full keyboard, and give **Hide at
once** a shortcut before you type something private.

## Install

You need an OpenRecord that offers host API 0.1.4. Then:

```sh
or plugin add https://github.com/BuuDevOff/openrecord-input-overlay
```

Install the plugin from the Marketplace, turn it on, and in Production choose
**Add source > Plugin**.

## What it costs

On one computer, a changed key took under 1 ms to draw and send, and the program held
6.7 to 9.9 MiB of memory: [all the measurements](docs/measurements.md).

The keys at rest are drawn once. Then only those that changed are drawn again, and
when nothing changed the plugin gives no picture.

## Limits

- The program was tested with made-up keys and a host of its own tests. It was not
  tried yet in OpenRecord with a real keyboard, mouse or gamepad.
- OpenRecord tells the inputs on Windows only for now. On Linux and macOS the
  layouts are shown at rest. It knows the gamepads that Windows sees as Xbox ones,
  and not their middle button.
- OpenRecord hides the password fields it can recognise, and not all can be: a
  password typed in a terminal or shown in clear text is one key after the other.
- The legends are those of the three keyboards above. For another one, make a
  layout with labels of your own.
- A label can have the letters of French, English and a few other languages, not
  every script: the plugin draws its letters itself.
- The direction of the mouse is a needle, not a path. How far it goes for the same
  movement depends on your mouse: there is a setting.
- A shortcut hides the plugin until it is shown again or the plugin starts again.
  Nothing is written, so a restart shows it.
- One source shows one gamepad.

## Build

```sh
cargo test
cargo run --example pictures             # the pictures of the listing
cargo run --release --example measure    # the times
cargo build --release
```

| File | What it does |
|---|---|
| [`src/inputs.rs`](src/inputs.rs) | what is held and the history: the only place that knows a key |
| [`src/app.rs`](src/app.rs) | the conversation with OpenRecord: all that is sent |
| [`src/layout.rs`](src/layout.rs) | the layout format, its checks and its schema |
| [`src/legends.rs`](src/legends.rs) | what is written on each key, for each keyboard |
| [`src/draw.rs`](src/draw.rs) | the picture |
| [`src/font.rs`](src/font.rs) | the letters, drawn as strokes |
| [`layouts/`](layouts) | the layouts, in the format of yours |

## Licence

The code, the drawings and the letters are under the [MIT licence](LICENSE). The
gamepads and the mouse are drawings of no model in particular.
