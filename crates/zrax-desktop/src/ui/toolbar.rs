//! `ByteScope` navigation and session controls from `web/index.html`.

use gpui::{div, prelude::*, px, rems, Context, FontWeight, Window, WindowControlArea};

use super::widgets::{bar, small, spacer, text_button};
use super::{AddFiles, Page, ToggleFilesPanel, ToggleLog, Workbench};
use crate::{theme, APP_NAME};

impl Workbench {
    pub(super) fn render_toolbar(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let width = window.viewport_size().width;
        let wide = width >= px(1200.0);
        let counts = self.session.read(cx).counts();
        let pending = counts.files - counts.done - counts.failed;
        let brand = div()
            .flex()
            .items_center()
            .gap(rems(0.55))
            .h_full()
            .window_control_area(WindowControlArea::Drag)
            .child(
                div()
                    .text_color(theme::ACCENT)
                    .font_family(if cfg!(windows) {
                        "Segoe UI Symbol"
                    } else {
                        "Menlo"
                    })
                    .text_size(rems(1.15))
                    .child("▞▞"),
            )
            .child(
                div()
                    .text_size(rems(1.0))
                    .font_weight(FontWeight::MEDIUM)
                    .child(APP_NAME),
            )
            .when(wide, |brand| {
                brand.child(
                    small()
                        .text_color(theme::TEXT_MUTED)
                        .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
                )
            });
        bar()
            .h(px(54.0))
            .when(
                cfg!(target_os = "macos") && !window.is_fullscreen(),
                |bar| bar.pl(px(92.0)),
            )
            .when(!wide, |bar| bar.gap(rems(0.25)).text_size(rems(0.75)))
            .child(brand)
            .children(
                [
                    (Page::Workbench, "Workbench"),
                    (Page::Batch, "Batch"),
                    (Page::Certificates, "Certificates"),
                ]
                .into_iter()
                .map(|(page, label)| {
                    let selected = self.page == page;
                    let name = if selected {
                        format!("[ {label} ]")
                    } else {
                        label.to_string()
                    };
                    text_button(label, name)
                        .aria_label(label)
                        .aria_toggled(selected.into())
                        .py(rems(0.32))
                        .text_color(theme::TEXT_SECONDARY)
                        .when(selected, |button| {
                            button.bg(theme::SURFACE_SELECTED).text_color(theme::ACCENT)
                        })
                        .on_click(cx.listener(move |this, _, _, cx| this.set_page(page, cx)))
                }),
            )
            .child(
                spacer()
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .when(wide, |bar| {
                bar.child(
                    small()
                        .text_color(if pending == 0 {
                            theme::SIGNAL_OK
                        } else {
                            theme::ACCENT
                        })
                        .child(if pending == 0 {
                            "● Engine ready".into()
                        } else {
                            format!("◌ {pending} pending")
                        }),
                )
            })
            .child(
                text_button("toggle-files", if wide { "[f] Files" } else { "Files" })
                    .aria_expanded(self.is_files_panel_open)
                    .when(self.is_files_panel_open, |button| {
                        button.text_color(theme::ACCENT)
                    })
                    .on_click(|_, window, cx| {
                        window.dispatch_action(Box::new(ToggleFilesPanel), cx);
                    }),
            )
            .child(
                text_button("toggle-log", if wide { "[`] Log" } else { "Log" })
                    .aria_expanded(self.is_log_open)
                    .when(self.is_log_open, |button| button.text_color(theme::ACCENT))
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(ToggleLog), cx)),
            )
            .child(
                text_button("add-files", if wide { "+ Open files" } else { "+ Open" })
                    .aria_label("Open files")
                    .border_1()
                    .border_color(theme::LINE_DEFAULT)
                    .py(rems(0.3))
                    .px(rems(0.7))
                    .text_color(theme::ACCENT)
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(AddFiles), cx)),
            )
    }
}
