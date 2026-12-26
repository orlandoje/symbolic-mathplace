# Symbolic Mathplace

A desktop math editor written in Rust with [GPUI](https://github.com/zed-industries/gpui). Formulas are typed and edited in their 2D form; evaluation with Wolfram Engine is not wired up yet.

## Run

```sh
cargo run
cargo test
```

Developed under WSL, where it asks Mesa for the Windows GPU. Only the Wayland backend is enabled.

## Keys

| Type | Result |
|---|---|
| `/` `^` `_` | fraction, power, subscript |
| `(` `[` `{` | paired brackets |
| `sqrt` `int` `pi` `inf` | root, integral, π, ∞ |
| arrows, Home, End, Tab | move; Tab goes to the next empty slot |
| Shift+arrows, drag, Ctrl+A | select |
| Ctrl+Z, Ctrl+Y | undo, redo |

The math font is [STIX Two Math](https://github.com/stipub/stixfonts), under the SIL Open Font License (`assets/fonts/OFL.txt`).
