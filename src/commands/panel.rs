//! The side panels. Each has a tab in the rail at the window's right edge and opens in the
//! dock beside it, one at a time. A new one is a variant here, its command and its body in the dock.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Panel {
    Variables,
    Symbols,
}

/// The rail's tabs, top to bottom.
pub const PANELS: [Panel; 2] = [Panel::Variables, Panel::Symbols];

impl Panel {
    /// The panel open after `self` is asked for: it, or none if it already was.
    pub fn toggle(self, open: Option<Panel>) -> Option<Panel> {
        (open != Some(self)).then_some(self)
    }
}
