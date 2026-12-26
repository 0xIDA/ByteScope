//! `ByteScope`'s animated terminal chip, based on the block lettering in `web/index.html`.

use std::time::Duration;

use gpui::{
    canvas, div, fill, point, prelude::*, px, rems, rgb, size, Animation, AnimationExt as _,
    Bounds, ExternalPaths, FontWeight, Pixels, Rgba, Window,
};

use super::widgets::{small, text_button};
use super::AddFiles;
use crate::theme;

const LOGO: [&str; 5] = [
    "█████▄ ██  ██ ██████ ██████ ▄█████ ▄█████ ▄████▄ █████▄ ██████",
    "██  ██ ▀█▄▄█▀   ██   ██     ██     ██     ██  ██ ██  ██ ██    ",
    "█████▀   ██     ██   █████  ▀████▄ ██     ██  ██ █████▀ █████ ",
    "██  ██   ██     ██   ██         ██ ██     ██  ██ ██     ██    ",
    "█████▀   ██     ██   ██████ █████▀ ▀█████ ▀████▀ ██     ██████",
];

fn scan_color(distance: f32) -> Rgba {
    let edge = (1.0 - distance.abs() / 9.0).max(0.0);
    let core = (1.0 - distance.abs() / 3.0).max(0.0);
    theme::ACCENT
        .blend(rgb(0x7e_ffe1).alpha(edge))
        .blend(rgb(0xec_ffff).alpha(core))
}

// The artwork occupies 94 columns and 11 rows, so all grid indices fit exactly in f32.
#[allow(clippy::cast_precision_loss)]
fn paint_chip(bounds: Bounds<Pixels>, phase: f32, window: &mut Window) {
    let cell = (f32::from(bounds.size.width) / 94.0).min(f32::from(bounds.size.height) / 18.0);
    let center = bounds.center();
    let mut block = |x: f32, y: f32, width: f32, height: f32, color: Rgba| {
        let origin = point(center.x + px(x * cell), center.y + px(y * cell));
        let extent = size(px(width * cell), px(height * cell));
        window.paint_quad(fill(Bounds::new(origin, extent), color));
    };
    let trace = rgb(0x35_789a);
    let pulse = 0.75 + 0.25 * (phase * std::f32::consts::TAU * 2.0).cos();
    for side in [-1.0, 1.0] {
        for edge in [6.45, 6.8] {
            let width = 34.5 + edge - 6.8;
            block(-width, side * edge, width * 2.0, 0.12, trace);
            block(side * width, -edge, 0.12, edge * 2.0, trace);
        }
        for index in 0..20 {
            block(
                index as f32 * 3.0 - 28.5,
                if side < 0.0 { -8.45 } else { 6.8 },
                0.12,
                1.65,
                trace,
            );
        }
        let mut wire = |start: f32, end: f32, y: f32, color| {
            block(
                if side < 0.0 { -end } else { start },
                y,
                end - start,
                0.14,
                color,
            );
        };
        wire(34.5, 46.2, -1.5, trace);
        wire(34.5, 38.5, -3.2, trace);
        wire(38.5, 43.5, -4.9, trace);
        wire(34.5, 40.0, 0.1, trace);
        wire(40.0, 44.4, 1.8, trace);
        wire(34.5, 37.5, 1.8, trace);
        wire(37.5, 46.2, 3.5, trace);
        let signal = if side < 0.0 {
            11.0 - phase * 44.0
        } else {
            (phase - 0.75) * 44.0
        };
        if (0.0..=10.0).contains(&signal) {
            wire(34.6 + signal, 36.1 + signal, -1.6, theme::SIGNAL_OK);
        }
        for (x, y) in [(38.5, -4.9), (40.0, 0.1), (37.5, 1.8)] {
            block(side * x - 0.06, y, 0.14, 1.8, trace);
        }
        for (x, y) in [(43.5, -4.9), (44.4, 1.8)] {
            block(
                side * x - 0.5,
                y - 0.45,
                1.0,
                1.0,
                theme::VIOLET.alpha(1.5 - pulse),
            );
            block(side * x - 0.33, y - 0.28, 0.66, 0.66, theme::SURFACE_PAGE);
        }
        for y in [-1.5, 3.5] {
            block(
                side * 46.2 - 0.42,
                y - 0.36,
                0.84,
                0.84,
                theme::SIGNAL_OK.alpha(pulse),
            );
        }
        block(side * 33.0 - 0.33, -5.55, 0.66, 0.66, trace);
        block(side * 33.0 - 0.33, 4.89, 0.66, 0.66, trace);
    }

    for (row, line) in LOGO.iter().enumerate() {
        let y = row as f32 * 1.66 - 4.15;
        for (column, glyph) in line.chars().enumerate() {
            if glyph == ' ' {
                continue;
            }
            let x = column as f32 - 31.0;
            let top = if glyph == '▄' { y + 0.83 } else { y };
            let height = if glyph == '█' { 1.66 } else { 0.83 };
            let color = scan_color(x + y * 0.55 - (phase - 0.5) * 160.0);
            block(x, top, 1.025, height + 0.02, color);
        }
    }
}

pub(super) fn drop_target() -> impl IntoElement {
    let arrow = div()
        .text_size(rems(1.6))
        .text_color(theme::ACCENT)
        .child("↓↓↓")
        .with_animation(
            "receive",
            Animation::new(Duration::from_millis(1000))
                .repeat()
                .with_max_fps(12.0),
            |arrow, phase| {
                arrow
                    .relative()
                    .top(rems(phase * 0.65))
                    .opacity(1.0 - phase)
            },
        );
    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .bg(theme::SURFACE_PAGE.alpha(0.94))
        .border_2()
        .border_color(theme::ACCENT)
        .child(arrow)
        .child(
            div()
                .text_color(theme::ACCENT)
                .text_size(rems(1.5))
                .child("╰─────╯"),
        )
        .child(
            div()
                .mt(rems(0.5))
                .child("Drop files or folders to analyze"),
        )
}

pub(super) fn empty_view(compact: bool) -> impl IntoElement {
    let grid = canvas(
        |_, _, _| (),
        |bounds, (), window, _| {
            let mut x = bounds.left() + px(6.0);
            while x < bounds.right() {
                let mut y = bounds.top() + px(6.0);
                while y < bounds.bottom() {
                    window.paint_quad(fill(
                        Bounds::new(point(x, y), size(px(1.5), px(1.5))),
                        rgb(0x17_2532),
                    ));
                    y += px(18.0);
                }
                x += px(18.0);
            }
        },
    )
    .absolute()
    .size_full();
    let chip = div()
        .w_full()
        .max_w(rems(54.0))
        .h(rems(if compact { 6.7 } else { 10.0 }))
        .mb(rems(if compact { 0.55 } else { 1.25 }))
        .with_animation(
            "chip",
            Animation::new(Duration::from_secs(4))
                .repeat()
                .with_max_fps(24.0),
            |panel, phase| {
                panel.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            paint_chip(bounds, phase, window);
                        },
                    )
                    .size_full(),
                )
            },
        );
    let cursor = div()
        .w(rems(0.52))
        .h(rems(1.15))
        .bg(theme::ACCENT)
        .with_animation(
            "cursor",
            Animation::new(Duration::from_millis(1200))
                .repeat()
                .with_max_fps(2.0),
            |cursor, phase| cursor.opacity(if phase < 0.5 { 1.0 } else { 0.0 }),
        );
    let title = div()
        .flex()
        .gap(rems(0.4))
        .items_center()
        .text_size(rems(1.25))
        .font_weight(FontWeight::MEDIUM)
        .child("Binary analysis workbench")
        .child(cursor);
    let open = text_button("empty-drop", "Open files  [o]")
        .aria_label("Open files")
        .aria_keyshortcuts("O")
        .bg(theme::ACCENT)
        .text_color(theme::TEXT_INVERSE)
        .font_weight(FontWeight::MEDIUM)
        .py(rems(0.7))
        .px(rems(1.4))
        .mt(rems(if compact { 0.65 } else { 1.55 }))
        .hover(|style| style.bg(rgb(0x96_e1ff)))
        .on_click(|_, window, cx| window.dispatch_action(Box::new(AddFiles), cx));
    let welcome = div()
        .flex()
        .flex_col()
        .items_center()
        .px(rems(1.4))
        .py(rems(1.5))
        .w_full()
        .child(chip)
        .child(title)
        .child(
            div()
                .mt(rems(0.4))
                .text_color(theme::TEXT_MUTED)
                .child("ELF · PE · Mach-O · Firmware · Raw"),
        )
        .child(open)
        .child(
            div()
                .mt(rems(0.55))
                .text_color(theme::TEXT_MUTED)
                .child("or drop binaries anywhere"),
        )
        .with_animation(
            "boot",
            Animation::new(Duration::from_millis(280)),
            gpui::Styled::opacity,
        );
    div()
        .id("binary-input")
        .relative()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .overflow_hidden()
        .drag_over::<ExternalPaths>(|style, _, _, _| style.bg(theme::SURFACE_SELECTED))
        .child(grid)
        .child(
            div()
                .id("welcome")
                .flex()
                .flex_col()
                .size_full()
                .overflow_y_scroll()
                .child(div().my_auto().flex_none().child(welcome))
                .when(!compact, |panel| {
                    panel.child(
                        small()
                            .flex_none()
                            .text_center()
                            .pb(rems(0.9))
                            .text_color(theme::TEXT_MUTED)
                            .child("Files stay on this device. Nothing is uploaded."),
                    )
                }),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_crosses_fixed_width_glyphs_and_returns_to_cyan() {
        for line in LOGO {
            assert_eq!(line.chars().count(), 62);
        }
        assert_eq!(scan_color(0.0), rgb(0xec_ffff));
        assert_eq!(scan_color(-10.0), theme::ACCENT);
        assert_eq!(scan_color(10.0), theme::ACCENT);
    }
}
