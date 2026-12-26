//! Design tokens of the workbench.
//!
//! Source: the custom properties at the top of `web/workbench.css`. The
//! browser ships one theme (dark); so does the desktop. Colors are named by
//! role, as there; the raw ink, paper and cyan steps stay private.

use gpui::Rgba;

/// Pixels per `rem`. Slightly denser than the browser to leave space for the title bar.
pub const REM_PIXELS: f32 = 18.0;

/// Body font.
pub const FONT_MONO: &str = "DM Mono";
/// Display font: brand, file name, hero ISA, large numbers.
pub const FONT_DISPLAY: &str = "Martian Mono";

/// Body text size in `rem`.
pub const TEXT_BODY_REMS: f32 = 0.8125;
/// Small text size in `rem`: labels, hints, table headers.
pub const TEXT_SMALL_REMS: f32 = 0.6875;
/// Body line height as a multiple of the font size.
pub const LINE_HEIGHT: f32 = 1.5;

/// An opaque color from `0xRRGGBB`.
// Each channel is masked to 8 bits before the conversion, so it is exact.
#[allow(clippy::cast_precision_loss)]
const fn rgb(hex: u32) -> Rgba {
    Rgba {
        r: ((hex >> 16) & 0xFF) as f32 / 255.0,
        g: ((hex >> 8) & 0xFF) as f32 / 255.0,
        b: (hex & 0xFF) as f32 / 255.0,
        a: 1.0,
    }
}

const VOID: Rgba = rgb(0x00_0000);
const INK_800: Rgba = rgb(0x0c_1015);
const INK_600: Rgba = rgb(0x1c_2833);
const INK_500: Rgba = rgb(0x34_4555);
const INK_400: Rgba = rgb(0x68_7d90);
const INK_300: Rgba = rgb(0x72_889c);
const PAPER_000: Rgba = rgb(0xff_ffff);
const PAPER_100: Rgba = rgb(0xed_f3fa);
const PAPER_300: Rgba = rgb(0xba_cbdc);
const PAPER_400: Rgba = rgb(0x8c_a0b4);
const PAPER_500: Rgba = rgb(0x91_a4b7);
const CYAN_500: Rgba = rgb(0x5c_ccff);
const CYAN_900: Rgba = rgb(0x11_334a);

/// Window background.
pub const SURFACE_PAGE: Rgba = VOID;
/// Bands and panels raised above the page.
pub const SURFACE_PANEL: Rgba = INK_800;
/// Wells: the rail, the hex grid, canvases.
pub const SURFACE_INSET: Rgba = VOID;
/// Hovered controls.
pub const SURFACE_HOVER: Rgba = rgb(0x10_1820);
/// The selected file and other selected rows.
pub const SURFACE_SELECTED: Rgba = rgb(0x09_2337);

/// Primary text.
pub const TEXT_PRIMARY: Rgba = PAPER_100;
/// Secondary text: values that are not the focus.
pub const TEXT_SECONDARY: Rgba = PAPER_300;
/// Labels and hints.
pub const TEXT_MUTED: Rgba = PAPER_400;
/// Disabled text and queued states.
pub const TEXT_DISABLED: Rgba = INK_300;
/// Text on an accent background.
pub const TEXT_INVERSE: Rgba = VOID;

/// Dividers inside a panel.
pub const LINE_HAIRLINE: Rgba = INK_600;
/// Panel and region borders.
pub const LINE_DEFAULT: Rgba = INK_500;

/// The accent: selection, active tabs, links, the cursor.
pub const ACCENT: Rgba = CYAN_500;
/// A faint accent fill: active segments, selections.
pub const ACCENT_WASH: Rgba = CYAN_900;

/// Format labels and chip terminals.
pub const VIOLET: Rgba = rgb(0xc9_a0ff);
/// Done, verified, valid.
pub const SIGNAL_OK: Rgba = rgb(0x71_e697);
/// Failed, expired, rejected.
pub const SIGNAL_ERROR: Rgba = rgb(0xff_807b);
/// Hex byte classes (`web/workbench.css`, `.hex-byte.*`).
pub mod byte {
    use super::{Rgba, INK_400, PAPER_000, PAPER_100, PAPER_300, PAPER_500};

    /// `0x00`.
    pub const ZERO: Rgba = INK_400;
    /// Control bytes `0x01..=0x1F` and `0x7F`.
    pub const CONTROL: Rgba = PAPER_500;
    /// Printable ASCII.
    pub const ASCII: Rgba = PAPER_100;
    /// `0x80..=0xFE`.
    pub const HIGH: Rgba = PAPER_300;
    /// `0xFF`.
    pub const FULL: Rgba = PAPER_000;
}
