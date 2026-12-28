//! Every sentence the app shows, as a `Msg` that is turned into text per locale.
//!
//! Code builds a `Msg` and never English text. To add a language: add a `Locale`
//! variant, write its function like `en` (the compiler lists every message it
//! must cover), and call `set_locale` at startup. Typed input is not translated:
//! the words that expand to templates (`sqrt`, `sum`, ...) are part of the
//! notation, as are key names such as Ctrl+Z.

mod commands;
mod en;
mod locale;
mod message;
#[cfg(test)]
mod tests;

pub use commands::CommandId;
pub use locale::{Locale, locale, set_locale};
pub use message::Msg;
