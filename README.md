# Symbolic Mathplace

A desktop math editor written in Rust with [GPUI](https://github.com/zed-industries/gpui). Formulas are typed and edited in their 2D form; Enter evaluates them with [Wolfram Engine](https://www.wolfram.com/engine/), which you install and activate yourself.

## Build from source

There are no prebuilt downloads yet. With a current stable [Rust](https://rustup.rs) toolchain:

```sh
cargo run --release
```

On Linux, building also needs the development packages for xkbcommon (including `libxkbcommon-x11-dev` on Debian and Ubuntu), XCB, fontconfig and FreeType, and running needs a Vulkan or OpenGL driver. Windows and macOS builds are untested.

Run the tests with `cargo test`.

## Keys

| Type | Result |
|---|---|
| `/` `^` `_` | fraction, power, subscript |
| `(` `[` `{` | paired brackets |
| `sqrt` `int` `pi` `inf` | root, integral, π, ∞ |
| arrows, Home, End, Tab | move; Tab goes to the next empty slot |
| Shift+arrows, drag, Ctrl+A | select |
| Ctrl+Z, Ctrl+Y | undo, redo |
| Enter | evaluate |

## Meaning

Letters are single-letter variables written side by side to multiply; `e`, `i` and `π` are constants. `=` solves, `<` and `>` reduce, `d/dx` differentiates what follows, and an integral needs its `dx`. Function names such as `sin`, `log` or `ln` are recognized as you type.

The app runs `wolframscript`; set `WOLFRAM_SCRIPT` if it is not on the `PATH`.

The math font is [STIX Two Math](https://github.com/stipub/stixfonts), under the SIL Open Font License (`assets/fonts/OFL.txt`).
