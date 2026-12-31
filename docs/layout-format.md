# The layout format

A layout is a JSON file in UTF-8, 64 KiB at most. The layouts of the plugin, in
[`layouts/`](../layouts), are in this format too: copy one to start yours, or let the
program write one.

```sh
input-overlay --export gaming > mine.json   # or: full, sixty, gaming-mouse, mouse, gamepad-a, gamepad-b
input-overlay --export full iso             # a European keyboard
input-overlay --check mine.json
input-overlay --picture mine.json mine.png
```

To share a layout, share its file. An editor can check it as you write with
[`layout.schema.json`](layout.schema.json).

```json
{
  "format": "openrecord.input-layout",
  "version": 1,
  "name": "Three keys and the wheel",
  "width": 4,
  "height": 1,
  "items": [
    {"type": "key", "x": 0, "y": 0, "code": "KeyQ"},
    {"type": "key", "x": 1, "y": 0, "code": "KeyE", "label": "Use"},
    {"type": "key", "x": 2, "y": 0, "code": "Space"},
    {"type": "wheel", "x": 3.25, "y": 0, "w": 0.5}
  ]
}
```

## The file

| Field | What it is |
|---|---|
| `format` | `openrecord.input-layout` |
| `version` | `1` |
| `name` | 1 to 40 characters |
| `width`, `height` | the size, 1 to 26 and 1 to 14. **1 is the side of a key**, 64 pixels at 100 % |
| `items` | 1 to 160 things. The last ones are drawn over the first ones |

## An item

| Field | What it is |
|---|---|
| `type` | what it is, see below |
| `x`, `y` | its top left corner, from the top left of the layout |
| `w`, `h` | its size: 1 when left out, 0.2 at least. It stays inside the layout |
| `code` | which one it is |
| `label` | what is written on it, up to 8 characters, in place of its own legend. `""` writes nothing |
| `shape` | `round`, for a key or a button of the gamepad; `iso-enter`, for a key in a box of 1.5 by 2 |

| `type` | `code` | `label` |
|---|---|---|
| `key` | the place of the key | yes |
| `mouse-button` | `1` left, `2` right, `3` middle, `4` back, `5` forward | yes |
| `wheel` | none. It lights up for the middle button too | no |
| `mouse-move` | none: where the mouse goes | no |
| `pad-button` | `south`, `east`, `west`, `north`, `l1`, `r1`, `select`, `start`, `guide`, `up`, `down`, `left`, `right` | yes |
| `stick` | `left`, `right`. It lights up when it is pressed | no |
| `trigger` | `left`, `right` | yes |
| `body` | `mouse`, `pad-a`, `pad-b`: a drawing behind the rest | no |

The code of a key is its **place**, by the name it has on an American keyboard, as
in the `code` of web pages: `KeyQ` is the key right of Tab, which writes `A` on an
AZERTY keyboard. All of them are in [the schema](layout.schema.json). Without a
label, the key has the legend of the keyboard chosen in the settings.

A label can have the letters `A` to `Z` in both cases with the usual accents, figures,
the signs of a keyboard, and `← ↑ → ↓ ⇧ ⇪ ⇥ ↵ ⌫ ⌦ ☰ ␣`.

## What is refused

The file is read strictly, and a mistake refuses all of it: a field that is not
known or given twice, a value of another type, a code that is not known, the same
thing twice, an item out of the layout, a label too long or that cannot be drawn. The
source then says what is wrong and in which line or item, counted from 1, and never
shows what the file holds.

A label does not change the rule of the history: a key that writes a letter stays out
of it, whatever its label.
