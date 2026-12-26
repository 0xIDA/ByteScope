//! The workbench window: a toolbar, the files panel, the main area and
//! a status bar, as in the browser workbench (`web/index.html`).

mod certificates_view;
mod classification;
mod empty;
mod entropy_view;
mod file_view;
mod files_panel;
mod hex_view;
mod inspection_scan;
mod json_view;
mod overview;
mod status_bar;
mod strings_view;
mod strip;
mod text_field;
mod toolbar;
pub mod widgets;

use std::path::PathBuf;

use gpui::{
    actions, div, prelude::*, relative, rems, App, Context, Entity, ExternalPaths, FocusHandle,
    Focusable, KeyBinding, PathPromptOptions, ScrollHandle, Subscription, UniformListScrollHandle,
    Window,
};

use crate::model::session::{LogTone, Session, SessionEvent};
use crate::{paths, theme};
use overview::Page;

/// Key context of the workbench root.
const KEY_CONTEXT: &str = "Workbench";

/// Where the single-letter shortcuts apply: anywhere in the workbench
/// except while a text field has focus.
const SHORTCUT_CONTEXT: &str = "Workbench && !TextField";

#[cfg(target_os = "macos")]
actions!(workbench, [CopyFilePath, ExportJson, RevealInFinder]);

actions!(
    workbench,
    [
        /// Choose files or folders to analyze.
        AddFiles,
        /// Choose a folder on platforms with a separate folder picker.
        AddFolder,
        /// Show or hide the files panel.
        ToggleFilesPanel,
        /// Switch between the file and batch views.
        ToggleBatch,
        /// Show or hide the analysis log.
        ToggleLog,
        /// Collapse the file header to one line, or expand it again.
        ToggleHeader,
        /// Select the next file in the list.
        NextFile,
        /// Select the previous file in the list.
        PreviousFile,
        /// Remove the selected file and its members.
        RemoveFile,
        /// Remove every file.
        ClearFiles,
        /// Show the classification tab.
        ShowClassification,
        /// Show the entropy tab.
        ShowEntropy,
        /// Show the hex tab.
        ShowHex,
        /// Show the hex tab and scroll the current byte into view.
        ShowHexAtCursor,
        /// Show the JSON tab.
        ShowJson,
        /// Show the strings tab.
        ShowStrings,
        /// Show the certificates tab.
        ShowCertificates,
        /// Quit the application.
        Quit,
    ]
);

/// The tabs of the file view, in display and shortcut order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// Format, ISA, members, extensions, candidates and notes.
    Classification,
    /// The entropy map and its inspector.
    Entropy,
    /// The hex grid and the data inspector.
    Hex,
    /// The detection payload as JSON.
    Json,
    /// Printable strings.
    Strings,
    /// X.509 certificates.
    Certificates,
}

impl Tab {
    /// Every tab, in order.
    pub const ALL: [Tab; 6] = [
        Tab::Classification,
        Tab::Entropy,
        Tab::Hex,
        Tab::Json,
        Tab::Strings,
        Tab::Certificates,
    ];

    /// The tab's label.
    pub fn label(self) -> &'static str {
        match self {
            Tab::Classification => "classification",
            Tab::Entropy => "entropy",
            Tab::Hex => "hex",
            Tab::Json => "json",
            Tab::Strings => "strings",
            Tab::Certificates => "certificates",
        }
    }

    /// The mode word at the left of the status bar.
    pub fn mode(self) -> &'static str {
        match self {
            Tab::Classification => "CLASSIFY",
            Tab::Entropy => "ENTROPY",
            Tab::Hex => "HEX",
            Tab::Json => "JSON",
            Tab::Strings => "STRINGS",
            Tab::Certificates => "CERTS",
        }
    }
}

/// The platform's chords for opening files and quitting: Command on macOS,
/// Control elsewhere. `KeyBinding::new` takes literal keystrokes and does
/// not resolve gpui's `secondary-` modifier.
#[cfg(target_os = "macos")]
const QUIT_CHORD: &str = "cmd-q";
#[cfg(not(target_os = "macos"))]
const OPEN_CHORD: &str = "ctrl-o";
#[cfg(not(target_os = "macos"))]
const QUIT_CHORD: &str = "ctrl-q";

/// Bind the workbench's keyboard shortcuts (`web/workbench.js`, global
/// key handler), plus the platform's open and quit chords.
pub fn bind_keys(cx: &mut App) {
    let context = Some(SHORTCUT_CONTEXT);
    hex_view::bind_keys(cx);
    cx.bind_keys([
        KeyBinding::new("o", AddFiles, context),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new(OPEN_CHORD, AddFiles, context),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-shift-o", AddFolder, context),
        KeyBinding::new("f", ToggleFilesPanel, context),
        KeyBinding::new("b", ToggleBatch, context),
        KeyBinding::new("`", ToggleLog, context),
        KeyBinding::new("j", NextFile, context),
        KeyBinding::new("k", PreviousFile, context),
        KeyBinding::new("delete", RemoveFile, context),
        KeyBinding::new("1", ShowClassification, context),
        KeyBinding::new("2", ShowEntropy, context),
        KeyBinding::new("3", ShowHex, context),
        KeyBinding::new("4", ShowJson, context),
        KeyBinding::new("5", ShowStrings, context),
        KeyBinding::new("6", ShowCertificates, context),
        KeyBinding::new(QUIT_CHORD, Quit, None),
    ]);
}

/// The root view of a workbench window.
// The flags are independent panel toggles, not states of one machine.
#[allow(clippy::struct_excessive_bools)]
pub struct Workbench {
    session: Entity<Session>,
    focus: FocusHandle,
    tab: Tab,
    page: Page,
    overview: overview::Overview,
    is_files_panel_open: bool,
    is_log_open: bool,
    /// Explicit header preference. Otherwise collapse on smaller windows.
    is_header_collapsed: Option<bool>,
    log_scroll: ScrollHandle,
    entropy_view: Entity<entropy_view::EntropyView>,
    hex_view: Entity<hex_view::HexView>,
    certificates_view: Entity<certificates_view::CertificatesView>,
    strings_view: Entity<strings_view::StringsView>,
    /// The JSON tab's text for the entry it was last shown for.
    json: Option<json_view::JsonText>,
    /// Set when the tab changed: its view takes focus on the next render.
    should_focus_tab: bool,
    file_list_scroll: UniformListScrollHandle,
    classification_scroll: ScrollHandle,
    _subscriptions: Vec<Subscription>,
}

impl Workbench {
    /// A workbench over `session`.
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let subscriptions = vec![
            cx.observe(&session, |_, _, cx| cx.notify()),
            cx.subscribe(&session, Self::on_session_event),
            #[cfg(target_os = "macos")]
            cx.observe_window_activation(window, |_, _, cx| {
                cx.set_reduce_motion(
                    objc2_app_kit::NSWorkspace::sharedWorkspace()
                        .accessibilityDisplayShouldReduceMotion(),
                );
            }),
        ];
        let entropy_view = cx.new(|cx| entropy_view::EntropyView::new(session.clone(), cx));
        let hex_view = cx.new(|cx| hex_view::HexView::new(session.clone(), cx));
        let certificates_view =
            cx.new(|cx| certificates_view::CertificatesView::new(session.clone(), cx));
        let strings_view = cx.new(|cx| strings_view::StringsView::new(session.clone(), cx));
        Self {
            session,
            focus,
            entropy_view,
            hex_view,
            certificates_view,
            strings_view,
            json: None,
            should_focus_tab: false,
            tab: Tab::Classification,
            page: Page::Workbench,
            overview: overview::Overview::default(),
            is_files_panel_open: true,
            is_log_open: false,
            is_header_collapsed: None,
            log_scroll: ScrollHandle::new(),
            file_list_scroll: UniformListScrollHandle::new(),
            classification_scroll: ScrollHandle::new(),
            _subscriptions: subscriptions,
        }
    }

    fn on_session_event(
        &mut self,
        _session: Entity<Session>,
        event: &SessionEvent,
        cx: &mut Context<Self>,
    ) {
        if *event == SessionEvent::SelectionChanged {
            self.should_focus_tab = true;
            let session = self.session.read(cx);
            let selected_row = session
                .selected_id()
                .and_then(|id| session.entries().iter().position(|entry| entry.id == id));
            if let Some(row) = selected_row {
                self.file_list_scroll
                    .scroll_to_item(row, gpui::ScrollStrategy::Center);
            }
        } else {
            self.overview.reset_scan();
        }
    }

    /// Select the same overview as the top navigation for a render check.
    #[cfg(feature = "screenshots")]
    pub fn show_overview(&mut self, name: &str, cx: &mut Context<Self>) {
        match name {
            "batch" => self.set_page(Page::Batch, cx),
            "certificates" => self.set_page(Page::Certificates, cx),
            _ => (),
        }
    }

    /// Show the entropy tab's map in the mode named `mode` at `zoom`.
    #[cfg(feature = "screenshots")]
    pub fn show_map(&mut self, mode: &str, zoom: f64, cx: &mut Context<Self>) {
        use crate::entropy::scene::MapMode;
        if let Some(mode) = MapMode::ALL.into_iter().find(|m| m.short_name() == mode) {
            self.entropy_view
                .update(cx, |view, cx| view.show(mode, zoom, cx));
        }
    }

    /// Collapse the file header, as its toggle does.
    #[cfg(feature = "screenshots")]
    pub fn collapse_header(&mut self, cx: &mut Context<Self>) {
        self.is_header_collapsed = Some(true);
        cx.notify();
    }

    /// Switch the file view to `tab`.
    pub fn show_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.tab = tab;
        self.set_page(Page::Workbench, cx);
    }

    /// Ask for files or folders and queue what the user picks.
    pub(crate) fn prompt_for_files(cx: &mut Context<Self>) {
        Self::prompt_for_paths(false, cx);
    }

    fn prompt_for_paths(folder_only: bool, cx: &mut Context<Self>) {
        // Windows switches to folders only when the directories flag is set.
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: !folder_only,
            directories: folder_only || cx.can_select_mixed_files_and_dirs(),
            multiple: true,
            prompt: None,
        });
        cx.spawn(async move |workbench, cx| {
            // A cancelled dialog and a closed window both mean: nothing to add.
            if let Ok(Ok(Some(picked))) = picked.await {
                let _ = workbench.update(cx, |workbench, cx| workbench.open_paths(picked, cx));
            }
        })
        .detach();
    }

    /// Queue dropped or picked paths. Folders are walked off the main
    /// thread; symbolic links inside them are not followed.
    pub(crate) fn open_paths(&mut self, picked: Vec<PathBuf>, cx: &mut Context<Self>) {
        let session = self.session.downgrade();
        #[cfg(target_os = "macos")]
        let recent = crate::macos::recent_candidates(&picked);
        cx.spawn(async move |_, cx| {
            let expanded = cx
                .background_executor()
                .spawn(async move { paths::expand(&picked) })
                .await;
            #[cfg(target_os = "macos")]
            crate::macos::remember_paths(recent);
            let _ = session.update(cx, |session, cx| {
                if expanded.is_truncated {
                    session.log_line(
                        LogTone::Error,
                        format!(
                            "more than {} files; the rest were not added",
                            paths::MAX_FILES_PER_ADD
                        ),
                    );
                }
                let added = session.add_files(expanded.files, cx);
                #[cfg(target_os = "macos")]
                if let Some(first) = added.first() {
                    session.select(*first, cx);
                }
                #[cfg(not(target_os = "macos"))]
                let _ = added;
            });
        })
        .detach();
    }

    /// The analysis log: what was added, analyzed and failed, newest last.
    fn render_log(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let lines: Vec<_> = self
            .session
            .read(cx)
            .log()
            .map(|line| {
                let color = match line.tone {
                    LogTone::Command => theme::ACCENT,
                    LogTone::Info => theme::TEXT_SECONDARY,
                    LogTone::Done => theme::SIGNAL_OK,
                    LogTone::Error => theme::SIGNAL_ERROR,
                };
                div()
                    .text_color(color)
                    .whitespace_nowrap()
                    .child(line.text.clone())
            })
            .collect();
        self.log_scroll.scroll_to_bottom();
        div()
            .id("analysis-log")
            .flex_none()
            .h(rems(10.0))
            .overflow_y_scroll()
            .track_scroll(&self.log_scroll)
            .px(rems(0.75))
            .py(rems(0.5))
            .bg(theme::SURFACE_INSET)
            .border_t_1()
            .border_color(theme::LINE_DEFAULT)
            .text_size(rems(theme::TEXT_SMALL_REMS))
            .when(lines.is_empty(), |log| {
                log.child(
                    div()
                        .text_color(theme::TEXT_MUTED)
                        .child("> No analysis yet"),
                )
            })
            .children(lines)
    }

    fn compact_main(&self, window: &Window) -> bool {
        window.viewport_size().height < window.rem_size() * 33.0
            || self.is_log_open
            || (window.viewport_size().width < window.rem_size() * 66.0 && self.is_files_panel_open)
    }

    fn render_main(&mut self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let has_selection = self.session.read(cx).selected().is_some();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .map(|main| match self.page {
                Page::Workbench if has_selection => main.child(self.render_file_view(compact, cx)),
                Page::Workbench => main.child(empty::empty_view(compact)),
                Page::Batch => main.child(self.render_batch(cx)),
                Page::Certificates => main.child(self.render_all_certificates(cx)),
            })
            .when(self.is_log_open, |main| main.child(self.render_log(cx)))
    }
}

impl Render for Workbench {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.should_focus_tab) {
            // Tabs without keyboard handling of their own leave focus on
            // the workbench, so its shortcuts keep working.
            let target = match self.tab {
                _ if self.page != Page::Workbench || self.session.read(cx).selected().is_none() => {
                    self.focus.clone()
                }
                Tab::Entropy => self.entropy_view.focus_handle(cx),
                Tab::Hex => self.hex_view.focus_handle(cx),
                _ => self.focus.clone(),
            };
            window.focus(&target, cx);
        }
        let session = self.session.clone();
        let root = div()
            .id("workbench")
            .role(gpui::Role::Application)
            .aria_label(crate::APP_NAME)
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::SURFACE_PAGE)
            .text_color(theme::TEXT_PRIMARY)
            .font_family(theme::FONT_MONO)
            .text_size(rems(theme::TEXT_BODY_REMS))
            .line_height(relative(theme::LINE_HEIGHT))
            .on_action(cx.listener(|_, _: &AddFiles, _, cx| Self::prompt_for_files(cx)))
            .on_action(cx.listener(|_, _: &AddFolder, _, cx| Self::prompt_for_paths(true, cx)))
            .on_action(cx.listener(|this, _: &ToggleFilesPanel, _, cx| {
                this.is_files_panel_open = !this.is_files_panel_open;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleBatch, _, cx| {
                let page = if this.page == Page::Batch {
                    Page::Workbench
                } else {
                    Page::Batch
                };
                this.set_page(page, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleHeader, window, cx| {
                this.is_header_collapsed = Some(
                    !this
                        .is_header_collapsed
                        .unwrap_or(this.compact_main(window)),
                );
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleLog, _, cx| {
                this.is_log_open = !this.is_log_open;
                cx.notify();
            }))
            .on_action({
                let session = session.clone();
                move |_: &NextFile, _, cx| session.update(cx, |s, cx| s.select_relative(1, cx))
            })
            .on_action({
                let session = session.clone();
                move |_: &PreviousFile, _, cx| session.update(cx, |s, cx| s.select_relative(-1, cx))
            })
            .on_action({
                let session = session.clone();
                move |_: &RemoveFile, _, cx| {
                    session.update(cx, |session, cx| {
                        if let Some(id) = session.selected_id() {
                            session.remove(id, cx);
                        }
                    });
                }
            })
            .on_action({
                let session = session.clone();
                move |_: &ClearFiles, _, cx| session.update(cx, Session::clear)
            })
            .on_action(cx.listener(|this, _: &ShowClassification, _, cx| {
                this.show_tab(Tab::Classification, cx);
            }))
            .on_action(cx.listener(|this, _: &ShowEntropy, _, cx| this.show_tab(Tab::Entropy, cx)))
            .on_action(cx.listener(|this, _: &ShowHex, _, cx| this.show_tab(Tab::Hex, cx)))
            .on_action(cx.listener(|this, _: &ShowHexAtCursor, _, cx| {
                this.hex_view.update(cx, hex_view::HexView::jump_to_cursor);
                this.show_tab(Tab::Hex, cx);
            }))
            .on_action(cx.listener(|this, _: &ShowJson, _, cx| this.show_tab(Tab::Json, cx)))
            .on_action(cx.listener(|this, _: &ShowStrings, _, cx| this.show_tab(Tab::Strings, cx)))
            .on_action(cx.listener(|this, _: &ShowCertificates, _, cx| {
                this.show_tab(Tab::Certificates, cx);
            }))
            .on_drop(cx.listener(|this, dropped: &ExternalPaths, _, cx| {
                this.open_paths(dropped.paths().to_vec(), cx);
            }));

        #[cfg(target_os = "macos")]
        let root = self.with_macos_actions(root, cx);

        let compact = window.viewport_size().height < window.rem_size() * 33.0 || self.is_log_open;
        let narrow = window.viewport_size().width < window.rem_size() * 66.0;
        root.child(self.render_toolbar(window, cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .p(rems(0.85))
                    .pt(rems(1.1))
                    .gap(rems(0.85))
                    .when(self.is_files_panel_open, |workspace| {
                        workspace.child(self.render_files_panel(compact, narrow, cx))
                    })
                    .child(
                        div()
                            .id("main-frame")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .border_1()
                            .border_color(theme::LINE_DEFAULT)
                            .drag_over::<ExternalPaths>(|style, _, _, _| {
                                style.border_color(theme::ACCENT)
                            })
                            .child(self.render_main(self.compact_main(window), cx))
                            .when(
                                self.page == Page::Workbench
                                    && session.read(cx).selected().is_none(),
                                |main| main.child(widgets::frame_label("binary input")),
                            ),
                    ),
            )
            .child(self.render_status_bar(cx))
            .when(cx.has_active_drag(), |root| {
                root.child(empty::drop_target())
            })
    }
}

#[cfg(target_os = "macos")]
impl Workbench {
    fn with_macos_actions(
        &self,
        root: gpui::Stateful<gpui::Div>,
        cx: &Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        use crate::macos::{CloseWindow, Minimize, ToggleFullScreen, Zoom};

        let selected = self.session.read(cx).selected();
        root.on_action(|_: &CloseWindow, window, _| window.remove_window())
            .on_action(|_: &Minimize, window, _| window.minimize_window())
            .on_action(|_: &Zoom, window, _| window.zoom_window())
            .on_action(|_: &ToggleFullScreen, window, _| window.toggle_fullscreen())
            .when(selected.is_some(), |root| {
                root.on_action(cx.listener(|this, _: &ExportJson, _, cx| this.save_json(cx)))
            })
            .when_some(
                selected.and_then(crate::model::entry::Entry::path),
                |root, path| {
                    let path = path.to_path_buf();
                    let copy = path.to_string_lossy().into_owned();
                    root.on_action(move |_: &RevealInFinder, _, cx| cx.reveal_path(&path))
                        .on_action(move |_: &CopyFilePath, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(copy.clone()));
                        })
                },
            )
    }
}
