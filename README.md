# Symbolic Mathplace

A desktop math editor written in Rust with [GPUI](https://github.com/zed-industries/gpui). Formulas are typed and edited in their 2D form; evaluation with Wolfram Engine is not wired up yet.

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

The math font is [STIX Two Math](https://github.com/stipub/stixfonts), under the SIL Open Font License (`assets/fonts/OFL.txt`).
