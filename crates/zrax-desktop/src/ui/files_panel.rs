//! File tree, queue totals and shortcuts, as in `web/index.html`.

use gpui::{
    div, prelude::*, rems, uniform_list, Animation, AnimationExt as _, Context, Div, Stateful,
};

use super::widgets::{bar, frame_label, small, spacer, text_button};
use super::{AddFiles, ClearFiles, Page, Workbench};
use crate::model::entry::{Entry, Status};
use crate::model::session::Session;
use crate::{format, theme};

/// Indent per nesting level of an extracted member, in `rem`.
const DEPTH_INDENT_REMS: f32 = 0.75;

pub(super) fn status_color(status: Status) -> gpui::Rgba {
    match status {
        Status::Queued => theme::TEXT_DISABLED,
        Status::Analyzing => theme::ACCENT,
        Status::Done => theme::SIGNAL_OK,
        Status::Failed => theme::SIGNAL_ERROR,
    }
}

/// One row of the list: status glyph, name over summary, size.
fn file_row(entry: &Entry, is_selected: bool) -> Stateful<Div> {
    // Depth is at most MAX_SUBFILE_DEPTH, exact in f32.
    #[allow(clippy::cast_precision_loss)]
    let indent = 0.625 + DEPTH_INDENT_REMS * entry.depth as f32;
    let name_color = if is_selected {
        theme::TEXT_PRIMARY
    } else {
        theme::TEXT_SECONDARY
    };
    div()
        .id(("file", entry.id.0))
        .flex()
        .gap(rems(0.5))
        .w_full()
        .pl(rems(indent))
        .pr(rems(0.75))
        .py(rems(0.375))
        .border_l_2()
        .border_b_1()
        .border_color(theme::LINE_HAIRLINE)
        .line_height(rems(1.25))
        .cursor_pointer()
        .map(|row| {
            if is_selected {
                row.bg(theme::SURFACE_SELECTED).border_color(theme::ACCENT)
            } else {
                row.hover(|style| style.bg(theme::SURFACE_HOVER))
            }
        })
        .child(
            small()
                .w(rems(1.5))
                .flex_none()
                .line_height(rems(1.25))
                .text_color(status_color(entry.status))
                .child(entry.status.glyph()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .text_color(name_color)
                        .child(entry.name.clone()),
                )
                .child(
                    small()
                        .truncate()
                        .line_height(rems(1.0))
                        .text_color(theme::TEXT_MUTED)
                        .child(entry.summary()),
                ),
        )
        .child(
            small()
                .flex_none()
                .line_height(rems(1.25))
                .text_color(theme::TEXT_MUTED)
                .child(format::size(entry.size)),
        )
}

fn shortcuts() -> Div {
    let keys = [
        ("Open files", "[o]"),
        #[cfg(not(target_os = "macos"))]
        ("Open folder", "[ctrl shift o]"),
        ("Toggle files", "[f]"),
        ("Batch view", "[b]"),
        ("Analysis log", "[`]"),
        ("Select file", "[j] [k]"),
        ("Switch tab", "[1]–[6]"),
    ];
    small()
        .flex()
        .flex_col()
        .flex_none()
        .gap(rems(0.42))
        .border_1()
        .border_color(theme::LINE_DEFAULT)
        .p(rems(0.9))
        .pt(rems(1.2))
        .child(frame_label("shortcuts"))
        .children(keys.into_iter().map(|(name, keys)| {
            div()
                .flex()
                .justify_between()
                .text_color(theme::TEXT_SECONDARY)
                .child(name)
                .child(div().text_color(theme::ACCENT).child(keys))
        }))
}

impl Workbench {
    pub(super) fn render_files_panel(
        &self,
        compact: bool,
        narrow: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let session = self.session.read(cx);
        let counts = session.counts();
        let heading_counts = format!("{} done · {} failed", counts.done, counts.failed);
        let drop_target = text_button("dropzone", "▾  ~/session/")
            .aria_label("Add files to this session")
            .flex()
            .items_center()
            .px(rems(0.85))
            .py(rems(0.55))
            .text_color(theme::ACCENT)
            .child(spacer())
            .child("+")
            .on_click(|_, window, cx| window.dispatch_action(Box::new(AddFiles), cx));
        let list = uniform_list(
            "file-list",
            counts.files,
            cx.processor(|this, range: std::ops::Range<usize>, _window, cx| {
                let session: &Session = this.session.read(cx);
                let selected = session.selected_id();
                session.entries()[range]
                    .iter()
                    .map(|entry| {
                        let id = entry.id;
                        file_row(entry, selected == Some(id))
                            .role(gpui::Role::Button)
                            .aria_label(entry.name.clone())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.session
                                    .update(cx, |session, cx| session.select(id, cx));
                                this.set_page(Page::Workbench, cx);
                            }))
                    })
                    .collect()
            }),
        )
        .track_scroll(&self.file_list_scroll)
        .flex_1()
        .min_h_0();
        let footer = bar()
            .border_b_0()
            .border_t_1()
            .px(rems(0.6))
            .text_size(rems(theme::TEXT_SMALL_REMS))
            .text_color(theme::TEXT_MUTED)
            .child(heading_counts)
            .child(spacer())
            .child(
                text_button("clear-files", "clear")
                    .px_0()
                    .when(counts.files == 0, |button| {
                        button.text_color(theme::TEXT_DISABLED)
                    })
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(ClearFiles), cx)),
            );
        let queue = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .pt(rems(0.6))
            .border_1()
            .border_color(theme::LINE_DEFAULT)
            .child(frame_label(format!("files {}", counts.files)))
            .child(drop_target)
            .when(counts.files == 0, |panel| {
                panel.child(
                    div()
                        .px(rems(1.0))
                        .text_color(theme::TEXT_MUTED)
                        .child("└── No files yet"),
                )
            })
            .child(list)
            .child(footer);
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(rems(1.25))
            .w(rems(if narrow { 13.0 } else { 15.0 }))
            .min_h_0()
            .child(queue)
            .when(!compact, |panel| panel.child(shortcuts()))
            .with_animation(
                "files-enter",
                Animation::new(std::time::Duration::from_millis(160)),
                |panel, progress| panel.opacity(0.35 + progress * 0.65),
            )
    }
}
