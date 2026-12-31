# Guide

[En français](guide.fr.md)

## Put it in a scene

1. Install OR Input Overlay from the Marketplace, turn it on, and allow what it
   asks for: to draw a source, to be told your inputs, and to offer shortcuts.
2. In Production, choose **Add source > Plugin** and pick **OR Input Overlay**.
3. Choose a layout in the settings of the source.

Add the source several times to place a keyboard and a gamepad apart: each one has
its own settings.

## Settings

| Setting | What it does |
|---|---|
| Layout | gaming keys, gaming keys and mouse, full keyboard, 60 %, mouse, gamepad A or B, or your file |
| Layout file | your layout, with **My layout** only |
| Keyboard | the legends: QWERTY, AZERTY France or AZERTY Belgium. The two AZERTY also have the Enter key and the extra key of European keyboards |
| Gamepad | which one, when several are plugged in |
| Look | Night, Key caps, Paper, Outline, or your colors |
| Color when pressed | for keys, buttons, sticks and triggers |
| Color of the keys, of the texts | with **My colors** only |
| Plate behind the keys | the rounded background |
| Size | 50 to 200 %. Prefer it to stretching the source: the picture stays sharp |
| Mouse direction: sensitivity | higher, the needle goes further for the same movement |
| Sticks: dead zone | the part of the way that counts as rest |
| History of what was pressed | off at first, see below |

The keyboard setting changes what is written, not which key lights up. The key left
of S is `A` in QWERTY and `Q` in AZERTY, and it is the same key for the plugin.

## The history

It lists the last things pressed, the newest first, beside the layout. Keys held
together share a line, and a repeat is counted. You choose how many lines, 1 to 8,
and how long they stay, 1 to 10 seconds.

Letters, figures and signs are **not** in it: Ctrl + C shows only Ctrl. To add them,
turn on **Letters in the history**. Your viewers could then read a password you
type.

## Hide it at once

Three actions can have a shortcut of yours:

| Action | What it does |
|---|---|
| Hide at once | shows nothing, and nothing is read any more |
| Show again | |
| Hide or show | one shortcut for both |

**Hide at once** never shows: press it twice without fear.

A small sign with two bars means that OpenRecord does not tell the keys for now.
See [Your keys stay yours](../README.md#your-keys-stay-yours).

## Your own layout

A layout is a JSON file: [the format](layout-format.md). Take one of
[ours](../layouts), change it, and choose **My layout**. When the file has a
mistake, the source says which and where.
