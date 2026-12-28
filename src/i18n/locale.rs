//! Which language is in use.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Locale {
    #[default]
    En,
}

impl Locale {
    /// Every locale in the order of its stored number.
    const ALL: [Locale; 1] = [Locale::En];

    fn number(self) -> u8 {
        Self::ALL.iter().position(|l| *l == self).unwrap_or(0) as u8
    }
}

static LOCALE: AtomicU8 = AtomicU8::new(0);

pub fn set_locale(locale: Locale) {
    LOCALE.store(locale.number(), Ordering::Relaxed);
}

pub fn locale() -> Locale {
    Locale::ALL
        .get(usize::from(LOCALE.load(Ordering::Relaxed)))
        .copied()
        .unwrap_or_default()
}
