# Measurements

Taken on 2026-12-31 with the release build on Windows 11, on an AMD Ryzen 7 7800X3D
that was busy with other builds at the same time. The look is Night, the size 100 %,
the history off. To take them again: `cargo run --release --example measure`.

## The drawing

Middle of 200 pictures for the whole picture, of 2,000 for the others, in
microseconds.

| Layout | Pixels | Whole picture, once for the settings | One change | No change | Picture buffers |
|---|---|---|---|---|---|
| Full keyboard | 1479 x 439 | 19,392 | 85 | 0.4 | 5.0 MiB |
| 60 % keyboard | 999 x 359 | 10,617 | 85 | 0.3 | 2.7 MiB |
| Gaming keys | 448 x 359 | 4,231 | 86 | 0.2 | 1.2 MiB |
| Gaming keys and mouse | 692 x 359 | 6,325 | 81 | 0.2 | 1.9 MiB |
| Mouse | 244 x 359 | 2,071 | 210 | 0.2 | 0.7 MiB |
| Gamepad A | 615 x 436 | 5,582 | 247 | 0.2 | 2.0 MiB |
| Gamepad B | 615 x 436 | 5,579 | 246 | 0.2 | 2.0 MiB |

The change is a key, the left button of the mouse, or a stick going from one side to
the other. When a key lights up while another goes out, both are drawn.

## The whole program

One source, 3,000 pictures asked by a host of ours at the other end of the pipes. The
time goes from the question to the last byte of the answer.

| Layout | Memory, working set | Private memory | A new picture | Nothing new |
|---|---|---|---|---|
| Gaming keys | 6.7 MiB | 2.6 MiB | 0.35 ms | 0.02 ms |
| Full keyboard | 9.9 MiB | 5.7 MiB | 0.86 ms | 0.03 ms |
| Gamepad A | 7.7 MiB | 2.8 MiB | 0.63 ms | 0.04 ms |

The memory OpenRecord uses for the picture is not in this table.
