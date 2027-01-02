# Symbolic Mathplace

A desktop math editor written in Rust with [GPUI](https://github.com/zed-industries/gpui). Formulas are typed and edited in their 2D form; Enter evaluates them with [Wolfram Engine](https://www.wolfram.com/engine/), which you install and activate yourself.

## Build from source

Downloads for Windows, macOS (Apple Silicon) and Linux are on the [releases page](https://github.com/orlandoje/symbolic-mathplace/releases); they are not signed, so Windows and macOS warn on first run. To build from source, with a current stable [Rust](https://rustup.rs) toolchain:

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
| `sqrt` `root` `int` `pi` `inf` | square root, n-th root, integral, π, ∞ |
| `vec` `dot` `cross` | symbolic vector (arrow box), ·, × (`*` also gives · between vectors) |
| `\|` | bars: length of a vector, absolute value |
| arrows, Home, End, Tab | move; Tab goes to the next empty slot |
| Shift+arrows, drag, Ctrl+A | select |
| Ctrl+Z, Ctrl+Y | undo, redo |
| Ctrl+X, Ctrl+C, Ctrl+V, right-click | cut, copy, paste |
| `:=` | define a variable: `a := 2`, then Enter |
| Enter | evaluate, or define |

## Meaning

Letters are single-letter variables written side by side to multiply; `e`, `i` and `π` are constants. A subscript of letters, digits and commas is part of the name (`a_0`, `f_x,y`). `=` solves, `<` and `>` reduce, `d/dx` differentiates what follows, and an integral needs its `dx`. Function names such as `sin`, `log` or `ln` are recognized as you type. A vector is `vec` and a letter, or components: `(1, 2, 3)` or a one-column matrix. `dot` (or `*`) and `cross` multiply vectors; otherwise `*` is ordinary multiplication. Matrices side by side or joined with `*` are multiplied as matrices.

## Variables

The Variables panel, on the rail at the right, lists each `name := value` with a switch to turn it off. `name := value` in the formula line adds one or replaces its value. Values are live and may use other variables, in any order. A variable that a derivative, integral, sum, product or limit is about stays a symbol there. The panel has its own undo history, and variables last until the app closes.

The app runs `wolframscript`; set `WOLFRAM_SCRIPT` if it is not on the `PATH`.

The math font is [STIX Two Math](https://github.com/stipub/stixfonts), under the SIL Open Font License (`assets/fonts/OFL.txt`). The interface font is [IBM Plex Sans](https://github.com/IBM/plex), also under the SIL Open Font License (`assets/fonts/IBMPlexSans-OFL.txt`).

## Desktop icon
The window sets its own icon on X11. On Wayland (and WSLg) the desktop finds it through a launcher entry: copy `packaging/linux/symbolic-mathplace.desktop` to `~/.local/share/applications/` (with `Exec=` set to the full path of the binary) and `assets/icon/symbolic-mathplace.png` to `~/.local/share/icons/hicolor/256x256/apps/`.
