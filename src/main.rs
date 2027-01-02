#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod commands;
mod editor;
mod i18n;
mod icon;
mod kernel;
mod layout;
mod meaning;
mod model;
mod plain;
mod symbols;
mod variables;
mod vertical_text;

use std::borrow::Cow;

use app::{UI_FONT, UI_FONT_FAMILY, View};
use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, font, prelude::*, px, size};
use layout::{Engine, FONT};

const FONT_FAMILY: &str = "STIX Two Math";

fn main() -> anyhow::Result<()> {
    // The EGL target logs an error for a driver probe that is expected to fail, and GPUI
    // warns that it has no system UI font, which the bundled interface font replaces.
    env_logger::Builder::from_env(
        env_logger::Env::default()
            .default_filter_or("warn,wgpu_hal::gles::egl=off,gpui::text_system=error"),
    )
    .init();
    i18n::set_locale(i18n::Locale::default());
    let engine = Engine::new(FONT)?;

    gpui_platform::application().run(move |cx: &mut App| {
        let fonts = vec![Cow::Borrowed(FONT), Cow::Borrowed(UI_FONT)];
        if let Err(error) = cx.text_system().add_fonts(fonts) {
            eprintln!("could not load the fonts: {error}");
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
        // Not fatal, unlike the math font: the interface still works in another font.
        if !cx
            .text_system()
            .all_font_names()
            .iter()
            .any(|name| name == UI_FONT_FAMILY)
        {
            eprintln!("{UI_FONT_FAMILY} is not registered; the interface font will differ");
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
            icon: icon::render(256).map(std::sync::Arc::new),
            app_id: Some(icon::APP_ID.into()),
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
