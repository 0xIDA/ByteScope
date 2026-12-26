//! Fonts and icons compiled into the binary.
//!
//! The fonts are the browser workbench's own files (`web/fonts`, OFL; see
//! the license texts there). The icons are the paths of `web/index.html`
//! with the stroke attributes its stylesheet applies.

use std::borrow::Cow;

use gpui::{App, AssetSource, SharedString};

/// Icon asset paths, as passed to `gpui::svg().path(..)`.
pub mod icon {
    /// Remove a file.
    pub const REMOVE: &str = "icons/remove.svg";
    /// Collapse the file header (a chevron pointing up).
    pub const COLLAPSE: &str = "icons/collapse.svg";
    /// Expand the file header (a chevron pointing down).
    pub const EXPAND: &str = "icons/expand.svg";
}

/// Every embedded asset by path.
const ASSETS: &[(&str, &[u8])] = &[
    (icon::REMOVE, include_bytes!("../assets/icons/remove.svg")),
    (
        icon::COLLAPSE,
        include_bytes!("../assets/icons/collapse.svg"),
    ),
    (icon::EXPAND, include_bytes!("../assets/icons/expand.svg")),
];

/// DM Mono (body) and Martian Mono (display), regular and medium.
const FONTS: &[&[u8]] = &[
    include_bytes!("../../../web/fonts/dm-mono-regular.ttf"),
    include_bytes!("../../../web/fonts/dm-mono-medium.ttf"),
    include_bytes!("../../../web/fonts/martian-mono-regular.ttf"),
    include_bytes!("../../../web/fonts/martian-mono-medium.ttf"),
];

/// The application's asset source.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        Ok(ASSETS
            .iter()
            .find(|(asset_path, _)| *asset_path == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(ASSETS
            .iter()
            .filter(|(asset_path, _)| asset_path.starts_with(path))
            .map(|(asset_path, _)| SharedString::from(*asset_path))
            .collect())
    }
}

/// Register the embedded fonts with the text system.
///
/// # Errors
///
/// The platform's error when a font file cannot be loaded.
pub fn load_fonts(cx: &App) -> anyhow::Result<()> {
    let fonts = FONTS.iter().map(|bytes| Cow::Borrowed(*bytes)).collect();
    cx.text_system().add_fonts(fonts)
}
