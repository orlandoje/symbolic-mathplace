mod chrome;
mod commands;
mod editor;
mod i18n;
mod kernel;
mod layout;
mod meaning;
mod model;
mod view;

use std::borrow::Cow;

use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, font, prelude::*, px, size};
use layout::{Engine, FONT};
use view::View;

const FONT_FAMILY: &str = "STIX Two Math";

fn main() -> anyhow::Result<()> {
    // The EGL target logs an error for a driver probe that is expected to fail.
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("warn,wgpu_hal::gles::egl=off"),
    )
    .init();
    i18n::set_locale(i18n::Locale::default());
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
                size(px(1200.0), px(800.0)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some(i18n::Msg::AppName.text().into()),
                ..Default::default()
            }),
            window_min_size: Some(size(px(400.0), px(300.0))),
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
