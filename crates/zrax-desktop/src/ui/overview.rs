//! Session-wide tables for `ByteScope`. Each row opens its original entry by ID.

use std::collections::HashSet;
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use gpui::{div, prelude::*, rems, uniform_list, Context, Div, SharedString};
use zrax::certificates::{Certificate, MAX_CERTIFICATES};
use zrax::workbench::Engine;

use super::certificates_view::{scan_certificates, subject, DER_BUDGET_BYTES};
use super::files_panel::status_color;
use super::inspection_scan::{self, message, Report, Scan};
use super::widgets::{bar, small, spacer, text_button};
use super::{Tab, Workbench};
use crate::model::entry::{Entry, EntryId, Status};
use crate::{format, theme};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Workbench,
    Batch,
    Certificates,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Filter {
    #[default]
    All,
    Done,
    Failed,
    Pending,
}

impl Filter {
    fn matches(self, status: Status) -> bool {
        match self {
            Self::All => true,
            Self::Done => status == Status::Done,
            Self::Failed => status == Status::Failed,
            Self::Pending => matches!(status, Status::Queued | Status::Analyzing),
        }
    }
}

struct Source {
    id: EntryId,
    name: String,
    engine: Engine,
}

#[derive(serde::Serialize)]
struct Occurrence {
    entry: u64,
    file: Arc<str>,
    certificate: Certificate,
}

#[derive(Default, serde::Serialize)]
struct Certificates {
    rows: Vec<Occurrence>,
    truncated: bool,
}

fn collect_certificates(files: Vec<Source>, stop: &AtomicBool) -> Report<Certificates> {
    let mut data = Certificates::default();
    let mut budget = DER_BUDGET_BYTES;
    'files: for file in files {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let report = scan_certificates(file.engine.data(), stop);
        let name: Arc<str> = file.name.into();
        data.truncated |= report.truncated;
        for certificate in report.certificates {
            if data.rows.len() == MAX_CERTIFICATES || certificate.der.len() > budget {
                data.truncated = true;
                break 'files;
            }
            budget -= certificate.der.len();
            data.rows.push(Occurrence {
                entry: file.id.0,
                file: name.clone(),
                certificate,
            });
        }
    }
    Report {
        data,
        regions: Vec::new(),
    }
}

pub(super) struct Overview {
    filter: Filter,
    certificates: Scan<Certificates>,
}

impl Default for Overview {
    fn default() -> Self {
        Self {
            filter: Filter::All,
            certificates: Scan::Idle,
        }
    }
}

impl Overview {
    pub(super) fn reset_scan(&mut self) {
        self.certificates = Scan::Idle;
    }
}

fn row() -> Div {
    small()
        .flex()
        .items_center()
        .h(rems(2.15))
        .w_full()
        .gap(rems(0.6))
        .px(rems(0.8))
        .border_b_1()
        .border_color(theme::LINE_HAIRLINE)
        .whitespace_nowrap()
}

fn column(value: impl Into<SharedString>) -> Div {
    div().flex_1().min_w_0().truncate().child(value.into())
}

fn entropy(entry: &Entry) -> String {
    entry
        .analysis
        .as_ref()
        .and_then(|a| a.mean_entropy)
        .map_or_else(|| "—".into(), |value| format!("{value:.3}"))
}

fn csv_text(text: &str) -> String {
    let prefix = if text.starts_with(['=', '+', '-', '@', '\t', '\r', '\n']) {
        "'"
    } else {
        ""
    };
    format!("\"{prefix}{}\"", text.replace('"', "\"\""))
}

impl Workbench {
    pub(super) fn set_page(&mut self, page: Page, cx: &mut Context<Self>) {
        if page != Page::Certificates {
            self.overview.reset_scan();
        }
        self.page = page;
        self.should_focus_tab = true;
        cx.notify();
    }

    fn export_batch(&self, extension: &'static str, cx: &Context<Self>) {
        let entries = self.session.read(cx).entries();
        let selected = entries
            .iter()
            .filter(|entry| self.overview.filter.matches(entry.status));
        let contents = if extension == "csv" {
            let mut csv = String::from("file,status,size_bytes,classification,entropy\r\n");
            for entry in selected {
                use std::fmt::Write as _;
                write!(
                    csv,
                    "{},{},{},{},{}\r\n",
                    csv_text(&entry.name),
                    entry.status.label(),
                    entry.size,
                    csv_text(&entry.summary()),
                    entropy(entry)
                )
                .expect("write to string");
            }
            csv
        } else {
            let rows: Vec<_> = selected.map(|entry| serde_json::json!({
                "file": entry.name.as_str(), "status": entry.status.label(), "size": entry.size,
                "error": entry.error_message(), "classification": entry.payload(),
                "mean_entropy": entry.analysis.as_ref().and_then(|a| a.mean_entropy)
            })).collect();
            serde_json::Value::Array(rows).to_string()
        };
        inspection_scan::export(
            &self.session,
            None,
            &format!("ByteScope.{extension}"),
            move |file| file.write_all(contents.as_bytes()),
            cx,
        );
    }

    pub(super) fn render_batch(&self, cx: &Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let counts = session.counts();
        let filters = [
            (Filter::All, "all", counts.files),
            (Filter::Done, "done", counts.done),
            (Filter::Failed, "failed", counts.failed),
            (
                Filter::Pending,
                "pending",
                counts.files - counts.done - counts.failed,
            ),
        ];
        let header = bar()
            .flex_wrap()
            .gap(rems(0.25))
            .text_size(rems(theme::TEXT_SMALL_REMS))
            .children(filters.into_iter().map(|(filter, label, count)| {
                text_button(label, format!("{label} {count}"))
                    .aria_toggled((filter == self.overview.filter).into())
                    .when(filter == self.overview.filter, |tab| {
                        tab.bg(theme::SURFACE_SELECTED).text_color(theme::ACCENT)
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.overview.filter = filter;
                        cx.notify();
                    }))
            }))
            .child(spacer())
            .children(["csv", "json"].into_iter().map(|extension| {
                text_button(extension, format!("↓ {extension}"))
                    .text_color(theme::ACCENT)
                    .on_click(cx.listener(move |this, _, _, cx| this.export_batch(extension, cx)))
            }));
        let rows: Vec<_> = session
            .entries()
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| {
                self.overview.filter.matches(entry.status).then_some(index)
            })
            .collect();
        let body = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(header)
            .child(
                row()
                    .text_color(theme::TEXT_MUTED)
                    .child(div().w(rems(4.25)).child("status"))
                    .child(column("file"))
                    .child(column("classification").flex_grow(1.7))
                    .child(div().w(rems(4.75)).text_right().child("size"))
                    .child(div().w(rems(4.0)).text_right().child("entropy")),
            );
        if rows.is_empty() {
            return body.child(message(if counts.files == 0 {
                "Open or drop files to compare them."
            } else {
                "No matching files"
            }));
        }
        body.child(
            uniform_list(
                "batch-rows",
                rows.len(),
                cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                    let session = this.session.read(cx);
                    rows[range]
                        .iter()
                        .filter_map(|&index| {
                            let entry = session.entries().get(index)?;
                            let id = entry.id;
                            Some(
                                row()
                                    .id(("batch", id.0))
                                    .role(gpui::Role::Button)
                                    .aria_label(format!("{} · {}", entry.name, entry.summary()))
                                    .cursor_pointer()
                                    .hover(|style| style.bg(theme::SURFACE_HOVER))
                                    .child(
                                        div()
                                            .w(rems(4.25))
                                            .text_color(status_color(entry.status))
                                            .child(entry.status.label()),
                                    )
                                    .child(column(entry.name.clone()).text_color(theme::ACCENT))
                                    .child(column(entry.summary()).flex_grow(1.7))
                                    .child(
                                        div()
                                            .w(rems(4.75))
                                            .text_right()
                                            .child(format::size(entry.size)),
                                    )
                                    .child(div().w(rems(4.0)).text_right().child(entropy(entry)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.session
                                            .update(cx, |session, cx| session.select(id, cx));
                                        this.show_tab(Tab::Classification, cx);
                                    })),
                            )
                        })
                        .collect()
                }),
            )
            .flex_1()
            .min_h_0(),
        )
    }

    pub(super) fn render_all_certificates(&mut self, cx: &Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let counts = session.counts();
        let body = div().flex().flex_col().flex_1().min_h_0();
        if counts.files == 0 {
            return body.child(message(
                "Open or drop files to inspect their X.509 certificates.",
            ));
        }
        if counts.files > counts.done + counts.failed {
            return body.child(message("Waiting for file analysis…"));
        }
        let files = session.entries().iter().filter_map(|entry| {
            Some(Source {
                id: entry.id,
                name: entry.name.to_string(),
                engine: entry.analysis.as_ref()?.engine.clone(),
            })
        });
        if self.overview.certificates.is_idle() {
            let files = files.collect();
            self.overview.certificates = Scan::run(
                move |stop| collect_certificates(files, stop),
                |workbench| &mut workbench.overview.certificates,
                cx,
            );
        }
        let report = match &self.overview.certificates {
            Scan::Ready(Ok(report)) => report.clone(),
            Scan::Ready(Err(error)) => return body.child(message(*error)),
            _ => return body.child(message("Scanning files for X.509 certificates…")),
        };
        let count = report.data.rows.len();
        let unreadable = session
            .entries()
            .iter()
            .filter(|entry| entry.analysis.is_none())
            .count();
        let limit = if report.data.truncated {
            " · truncated"
        } else {
            ""
        };
        let header = bar()
            .flex_wrap()
            .child(format!("{}{limit}", format::count(count, "certificate")))
            .when(unreadable > 0, |header| {
                header.child(
                    small()
                        .text_color(theme::SIGNAL_ERROR)
                        .child(format!("{unreadable} unreadable")),
                )
            })
            .child(spacer())
            .children(["pem", "json"].into_iter().map(|extension| {
                let report = report.clone();
                text_button(extension, format!("↓ {extension}"))
                    .text_color(theme::ACCENT)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let report = report.clone();
                        inspection_scan::export(
                            &this.session,
                            None,
                            &format!("certificates.{extension}"),
                            move |file| {
                                if extension == "json" {
                                    return serde_json::to_writer(file, &report.data)
                                        .map_err(std::io::Error::other);
                                }
                                let mut seen = HashSet::new();
                                for row in &report.data.rows {
                                    if seen.insert(&row.certificate.sha256) {
                                        file.write_all(row.certificate.pem.as_bytes())?;
                                    }
                                }
                                Ok(())
                            },
                            cx,
                        );
                    }))
            }));
        let body = body.child(header).child(
            row()
                .text_color(theme::TEXT_MUTED)
                .child(column("file"))
                .child(div().w(rems(6.0)).child("offset"))
                .child(column("subject")),
        );
        if count == 0 {
            return body.child(message(
                "No DER or PEM certificates found in readable files",
            ));
        }
        body.child(
            uniform_list(
                "all-certificates",
                count,
                cx.processor(move |_, range: std::ops::Range<usize>, _, cx| {
                    range
                        .map(|index| {
                            let occurrence = &report.data.rows[index];
                            let id = EntryId(occurrence.entry);
                            let certificate = &occurrence.certificate;
                            let selected = certificate.index;
                            row()
                                .id(("occurrence", index))
                                .role(gpui::Role::Button)
                                .aria_label(format!(
                                    "{} · {} · {}",
                                    occurrence.file,
                                    format::offset(certificate.offset),
                                    subject(certificate)
                                ))
                                .cursor_pointer()
                                .hover(|style| style.bg(theme::SURFACE_HOVER))
                                .child(
                                    column(occurrence.file.to_string()).text_color(theme::ACCENT),
                                )
                                .child(div().w(rems(6.0)).child(format::offset(certificate.offset)))
                                .child(column(subject(certificate).to_string()))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.session
                                        .update(cx, |session, cx| session.select(id, cx));
                                    this.show_tab(Tab::Certificates, cx);
                                    let view = this.certificates_view.clone();
                                    cx.defer(move |cx| {
                                        view.update(cx, |view, cx| view.select(selected, cx));
                                    });
                                }))
                        })
                        .collect()
                }),
            )
            .flex_1()
            .min_h_0(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn certificate_sources_remain_distinct_for_duplicate_names() {
        let der = include_bytes!("../../../../tests/fixtures/certificates/leaf.der");
        let files = [1, 2].map(|id| Source {
            id: EntryId(id),
            name: "same.der".into(),
            engine: Engine::new(Arc::from(der.as_slice())),
        });
        let report = collect_certificates(files.into(), &AtomicBool::new(false));
        let rows = report.data.rows;
        assert_eq!(rows.len(), 2);
        assert_ne!(rows[0].entry, rows[1].entry);
        assert_eq!(rows[0].certificate.sha256, rows[1].certificate.sha256);
    }

    #[test]
    fn batch_filters_and_quoted_file_names() {
        assert!(Filter::Pending.matches(Status::Analyzing));
        assert!(!Filter::Failed.matches(Status::Queued));
        assert_eq!(csv_text("=10,\"a\""), "\"'=10,\"\"a\"\"\"");
    }
}
