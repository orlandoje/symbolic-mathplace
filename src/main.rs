mod editor;
mod layout;
mod model;
mod view;

use std::borrow::Cow;

use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, font, prelude::*, px, size};
use layout::{Engine, FONT};
use view::View;

const FONT_FAMILY: &str = "STIX Two Math";

/// Under WSL, Mesa draws on the CPU unless told to use the Windows GPU through
/// Direct3D 12. Variables the user has already set are left alone.
fn use_wsl_gpu() {
    if !std::path::Path::new("/dev/dxg").exists() {
        return;
    }
    // EGL_LOG_LEVEL hides Mesa's warnings from probing drivers that WSL lacks.
    for (name, value) in [("GALLIUM_DRIVER", "d3d12"), ("EGL_LOG_LEVEL", "fatal")] {
        if std::env::var_os(name).is_none() {
            // SAFETY: called first thing in `main`, before any other thread exists.
            unsafe { std::env::set_var(name, value) };
        }
    }
}

fn main() -> anyhow::Result<()> {
    use_wsl_gpu();
    // The EGL target logs an error for a driver probe that is expected to fail.
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("warn,wgpu_hal::gles::egl=off"),
    )
    .init();
    let engine = Engine::new(FONT)?;

    gpui_platform::application().run(move |cx: &mut App| {
        if let Err(error) = cx.text_system().add_fonts(vec![Cow::Borrowed(FONT)]) {
            eprintln!("could not load the math font: {error}");
            return cx.quit();
        }
        if !cx
            .text_system()
            .all_font_names()
            .iter()
            .any(|name| name == FONT_FAMILY)
        {
            eprintln!("{FONT_FAMILY} is not registered; glyph ids would not match");
            return cx.quit();
        }
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(800.0), px(500.0)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some("Mathplace".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        cx.open_window(options, move |window, cx| {
            let font = window.text_system().resolve_font(&font(FONT_FAMILY));
            let view = cx.new(|cx| View::new(engine, font, cx));
            view.update(cx, |view, cx| view.focus(window, cx));
            view
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
    Ok(())
}
