//! Colors (Catppuccin Mocha) and sizes shared by the app's parts.

/// The interface font: IBM Plex Sans, bundled so the look does not depend on the system.
pub const UI_FONT: &[u8] = include_bytes!("../../assets/fonts/IBMPlexSans-Regular.ttf");
pub const UI_FONT_FAMILY: &str = "IBM Plex Sans";

pub(super) const FONT_SIZE: f32 = 48.0;

// Catppuccin Mocha.
pub(super) const BASE: u32 = 0x1e1e2e;
pub(super) const TEXT: u32 = 0xcdd6f4;
pub(super) const ROSEWATER: u32 = 0xf5e0dc;
pub(super) const SURFACE0: u32 = 0x313244;
pub(super) const SURFACE2: u32 = 0x585b70;
pub(super) const SUBTEXT: u32 = 0xa6adc8;
pub(super) const RED: u32 = 0xf38ba8;
pub(super) const MANTLE: u32 = 0x181825;
pub(super) const BLUE: u32 = 0x89b4fa;

/// Commands shown at once in the palette.
pub(super) const PALETTE_ROWS: usize = 5;
pub(super) const ROW_HEIGHT: f32 = 36.0;
pub(super) const TOOLBAR_HEIGHT: f32 = 48.0;
pub(super) const BUTTON_HEIGHT: f32 = 36.0;
pub(super) const BUTTON_WIDTH: f32 = 44.0;
/// The width of Evaluate, and of Stop in its place.
pub(super) const EVALUATE_WIDTH: f32 = 88.0;
pub(super) const PICKER_CELL: f32 = 22.0;
/// Eight cells and their gaps, and the padding either side.
pub(super) const PICKER_WIDTH: f32 = 8.0 * PICKER_CELL + 7.0 * 3.0 + 24.0 + 2.0;
/// The box with a full list: the query row, five rows and the padding.
pub(super) const PALETTE_HEIGHT: f32 = 240.0;
pub(super) const MENU_WIDTH: f32 = 220.0;
pub(super) const PREVIEW_WIDTH: f32 = 64.0;
pub(super) const PREVIEW_SIZE: f32 = 22.0;

/// The rail, its tab text and the space above and below it.
pub(super) const RAIL_WIDTH: f32 = 28.0;
pub(super) const TAB_TEXT: f32 = 14.0;
pub(super) const TAB_PADDING: f32 = 10.0;
/// Five buttons and their gaps, and the padding either side.
pub(super) const DOCK_WIDTH: f32 = 5.0 * 36.0 + 4.0 * 2.0 + 16.0 + 2.0;

/// The variables panel, wide enough for a name and a value side by side.
pub(super) const VARIABLES_WIDTH: f32 = 280.0;
pub(super) const NAME_WIDTH: f32 = 64.0;
pub(super) const FIELD_SIZE: f32 = 22.0;
pub(super) const FIELD_PADDING: f32 = 4.0;
pub(super) const SWITCH_WIDTH: f32 = 28.0;
pub(super) const SWITCH_HEIGHT: f32 = 16.0;

/// Space between the formula and its result.
pub(super) const GAP: f32 = 56.0;
