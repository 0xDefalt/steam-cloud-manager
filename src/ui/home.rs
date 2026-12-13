use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::PathBuf;
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

use defalts_steam_cloud_manager::{download_file_name, parse_app_id};
use eframe::egui::{self, Align, Color32, Context, Frame, Layout, Margin, RichText, Ui};

use crate::cloud::{CloudError, Snapshot};
use crate::i18n::{Locale, Text, text};
use crate::ui::files::{self, FileAction, format_size};
use crate::ui::search::{SearchAction, SearchDialog};
use crate::ui::theme::{
    ButtonKind, CONTROL_HEIGHT, Palette, button, card, semibold, workspace_gutter,
};
use crate::worker::{Change, Request, Worker};

pub struct Home {
    worker: Worker,
    input: String,
    invalid_app_id: bool,
    snapshot: Option<Snapshot>,
    selected: BTreeSet<usize>,
    delete_dialog: Option<DeleteDialog>,
    search_dialog: SearchDialog,
    connect_button: Option<egui::Id>,
    restore_focus: Option<egui::Id>,
    pending: Option<Text>,
    status: Notice,
}

struct DeleteDialog {
    opener: egui::Id,
    focus_cancel: bool,
}

enum Notice {
    None,
    Message(Text),
    WorkerClosed,
    CloudError(CloudError),
    Downloaded(PathBuf),
    Deleted {
        count: usize,
        failures: Vec<(String, CloudError)>,
        refresh_error: Option<CloudError>,
    },
}

impl Notice {
    fn describe(&self, locale: Locale) -> (Cow<'static, str>, bool) {
        match self {
            Self::None => ("".into(), false),
            Self::Message(message) => (locale.text(*message).into(), false),
            Self::WorkerClosed => (locale.text(text::WORKER_CLOSED).into(), true),
            Self::CloudError(error) => (locale.cloud_error(error), true),
            Self::Downloaded(path) => {
                let prefix = locale.choose("File saved to", "Arquivo salvo em");
                (format!("{prefix} {}", path.display()).into(), false)
            }
            Self::Deleted {
                count,
                failures,
                refresh_error,
            } => {
                let files = locale.files(*count);
                let deleted = if *count == 1 {
                    locale.choose("deleted", "excluído")
                } else {
                    locale.choose("deleted", "excluídos")
                };
                let sync = locale.choose(
                    "Steam handles synchronization.",
                    "A Steam gerencia a sincronização.",
                );
                let mut message = format!("{files} {deleted}. {sync}");
                for (filename, error) in failures {
                    let _ = write!(message, "\n{filename} — {}", locale.cloud_error(error));
                }
                if let Some(error) = refresh_error {
                    let _ = write!(
                        message,
                        "\n{} {}",
                        locale.text(text::REFRESH_FAILED),
                        locale.cloud_error(error)
                    );
                }
                (
                    message.into(),
                    !failures.is_empty() || refresh_error.is_some(),
                )
            }
        }
    }
}

impl Home {
    pub fn new(worker: Worker) -> Self {
        Self {
            worker,
            input: String::new(),
            invalid_app_id: false,
            snapshot: None,
            selected: BTreeSet::new(),
            delete_dialog: None,
            search_dialog: SearchDialog::default(),
            connect_button: None,
            restore_focus: None,
            pending: None,
            status: Notice::None,
        }
    }

    fn submit(&mut self, request: Request, progress: Text) {
        if matches!(request, Request::Connect(_)) {
            self.snapshot = None;
            self.selected.clear();
        }
        if self.worker.requests.send(request).is_ok() {
            self.pending = Some(progress);
            self.status = Notice::None;
        } else {
            self.status = Notice::WorkerClosed;
        }
    }

    fn receive(&mut self) {
        if self.pending.is_none() {
            return;
        }
        let result = match self.worker.replies.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.pending = None;
                self.status = Notice::WorkerClosed;
                return;
            }
        };
        self.pending = None;
        self.status = match result {
            Ok(Change::Connected(snapshot) | Change::Refreshed(snapshot)) => {
                self.snapshot = Some(snapshot);
                self.selected.clear();
                Notice::Message(text::LIST_UPDATED)
            }
            Ok(Change::Disconnected) => {
                self.snapshot = None;
                self.selected.clear();
                Notice::Message(text::SESSION_ENDED)
            }
            Ok(Change::Downloaded(path)) => Notice::Downloaded(path),
            Ok(Change::Deleted {
                count,
                failures,
                snapshot,
            }) => {
                self.selected.clear();
                let refresh_error = match snapshot {
                    Ok(snapshot) => {
                        self.snapshot = Some(snapshot);
                        None
                    }
                    Err(error) => {
                        // Keep the App ID available for refresh, discarding the stale listing.
                        if let Some(snapshot) = &mut self.snapshot {
                            snapshot.files.clear();
                            snapshot.quota = None;
                        }
                        Some(error)
                    }
                };
                Notice::Deleted {
                    count,
                    failures,
                    refresh_error,
                }
            }
            Err(error) => Notice::CloudError(error),
        };
    }

    fn connection_controls(
        &mut self,
        ui: &mut Ui,
        colors: &Palette,
        locale: Locale,
        vertical_padding: i8,
    ) {
        card(colors)
            .inner_margin(Margin::symmetric(20, vertical_padding))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.heading(semibold(locale.text(text::STEAM_CONNECTION)).size(19.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        self.session_tag(ui, colors, locale)
                    });
                });
                ui.add_space(4.0);
                let field_label = ui.label(semibold(locale.text(text::APP_ID)).size(13.0));
                ui.horizontal_wrapped(|ui| {
                    let input = ui
                        .add_sized(
                            [200.0, CONTROL_HEIGHT],
                            egui::TextEdit::singleline(&mut self.input)
                                .hint_text(locale.text(text::APP_ID_EXAMPLE))
                                .background_color(colors.field)
                                .vertical_align(Align::Center)
                                .margin(Margin::symmetric(12, 8))
                                .char_limit(32),
                        )
                        .labelled_by(field_label.id);
                    if input.changed() {
                        self.invalid_app_id = false;
                    }
                    let entered = input.enabled()
                        && input.lost_focus()
                        && ui.input(|input| {
                            input.events.iter().any(|event| {
                                matches!(
                                    event,
                                    egui::Event::Key {
                                        key: egui::Key::Enter,
                                        pressed: true,
                                        repeat: false,
                                        ..
                                    }
                                )
                            })
                        });
                    let connect =
                        button(ui, colors, ButtonKind::Primary, locale.text(text::CONNECT));
                    self.connect_button = Some(connect.id);
                    // Holding the key that chose a search result must not also connect.
                    let repeating_activation = connect.has_focus()
                        && ui.input(|input| {
                            input.events.iter().any(|event| {
                                matches!(
                                    event,
                                    egui::Event::Key {
                                        key: egui::Key::Enter | egui::Key::Space,
                                        pressed: true,
                                        repeat: true,
                                        ..
                                    }
                                )
                            })
                        });
                    if entered
                        || connect.clicked_by(egui::PointerButton::Primary)
                        || (connect.clicked() && !repeating_activation)
                    {
                        if let Some(app_id) = parse_app_id(&self.input) {
                            self.invalid_app_id = false;
                            self.submit(Request::Connect(app_id), text::CONNECTING);
                        } else {
                            self.invalid_app_id = true;
                            input.request_focus();
                        }
                    }
                    let find = button(
                        ui,
                        colors,
                        ButtonKind::Secondary,
                        locale.text(text::FIND_GAME),
                    );
                    if find.clicked() {
                        self.search_dialog.open(find.id);
                    }
                    if self.snapshot.is_some()
                        && button(ui, colors, ButtonKind::Ghost, locale.text(text::DISCONNECT))
                            .clicked()
                    {
                        self.submit(Request::Disconnect, text::DISCONNECTING);
                    }
                    if self.invalid_app_id {
                        ui.painter().rect_stroke(
                            input.rect,
                            8.0,
                            egui::Stroke::new(1.0_f32, colors.danger),
                            egui::StrokeKind::Inside,
                        );
                    }
                });
                if self.invalid_app_id {
                    ui.colored_label(colors.danger, locale.text(text::INVALID_APP_ID));
                } else {
                    ui.hyperlink_to(
                        RichText::new(locale.text(text::APP_ID_HELP))
                            .small()
                            .underline(),
                        "https://steamdb.info/",
                    );
                }
            });
    }

    fn file_toolbar(
        &mut self,
        ui: &mut Ui,
        frame: &eframe::Frame,
        colors: &Palette,
        locale: Locale,
    ) {
        match files::toolbar(
            ui,
            colors,
            locale,
            self.snapshot.as_ref(),
            self.selected.len(),
        ) {
            Some(FileAction::Refresh) => self.submit(Request::Refresh, text::REFRESHING),
            Some(FileAction::Download) => self.download_selected(frame, locale),
            Some(FileAction::Delete(opener)) => {
                self.delete_dialog = Some(DeleteDialog {
                    opener,
                    focus_cancel: true,
                });
            }
            Some(FileAction::ClearSelection) => self.selected.clear(),
            None => {}
        }
    }

    fn download_selected(&mut self, frame: &eframe::Frame, locale: Locale) {
        let Some(file) = self
            .selected
            .first()
            .and_then(|&i| self.snapshot.as_ref()?.files.get(i))
        else {
            return;
        };
        let destination = rfd::FileDialog::new()
            .set_parent(frame)
            .set_title(locale.text(text::SAVE_DIALOG))
            .set_file_name(download_file_name(&file.name))
            .save_file();
        if let Some(destination) = destination {
            self.submit(
                Request::Download(file.clone(), destination),
                text::DOWNLOADING,
            );
        }
    }

    fn show_delete_dialog(&mut self, ctx: &Context, colors: &Palette, locale: Locale) {
        let (Some(dialog), Some(snapshot)) = (&mut self.delete_dialog, &self.snapshot) else {
            return;
        };
        let response = egui::Modal::new(egui::Id::new("confirm_delete"))
            .frame(card(colors).inner_margin(24))
            .backdrop_color(Color32::from_black_alpha(135))
            .show(ctx, |ui| {
                ui.set_width(432.0);
                ui.label(semibold(locale.text(text::DELETE_CONFIRMATION)).size(24.0));
                ui.label(
                    RichText::new(format!(
                        "{} · App ID {}",
                        locale.files(self.selected.len()),
                        snapshot.app_id
                    ))
                    .color(colors.secondary_text),
                );
                Frame::new()
                    .fill(colors.background)
                    .stroke(colors.stroke())
                    .corner_radius(8)
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        egui::ScrollArea::vertical()
                            .max_height(120.0)
                            .show(ui, |ui| {
                                for file in
                                    self.selected.iter().filter_map(|&i| snapshot.files.get(i))
                                {
                                    ui.label(RichText::new(&file.name).monospace());
                                }
                            });
                    });
                ui.add_space(8.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let delete = button(
                        ui,
                        colors,
                        ButtonKind::Danger,
                        locale.text(text::DELETE_FILES),
                    );
                    let cancel =
                        button(ui, colors, ButtonKind::Secondary, locale.text(text::CANCEL));
                    if dialog.focus_cancel && ui.is_rect_visible(cancel.rect) {
                        cancel.request_focus();
                        dialog.focus_cancel = false;
                    }
                    (cancel.clicked(), delete.clicked())
                })
                .inner
            });
        let (cancel, confirm) = response.inner;
        if confirm {
            let files = self
                .selected
                .iter()
                .filter_map(|&i| snapshot.files.get(i).cloned())
                .collect();
            self.delete_dialog = None;
            self.submit(Request::Delete(files), text::DELETING);
        } else if cancel || response.should_close() {
            self.restore_focus = Some(dialog.opener);
            self.delete_dialog = None;
            ctx.request_repaint();
        }
    }

    fn status_bar(&self, ctx: &Context, colors: &Palette, locale: Locale) {
        let quota = self
            .snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.quota)
            .map(|(used, total)| {
                format!(
                    "{}  {} / {}",
                    locale.text(text::QUOTA_USED),
                    format_size(used, locale),
                    format_size(total, locale)
                )
            });
        let (message, error) = self.status.describe(locale);
        let ink = if error {
            colors.danger
        } else {
            colors.secondary_text
        };
        let message = message.as_ref();
        if self.pending.is_none() && message.is_empty() && quota.is_none() {
            return;
        }
        egui::TopBottomPanel::bottom("status")
            .frame(
                Frame::new()
                    .fill(colors.shell)
                    .stroke(colors.stroke())
                    .inner_margin(Margin::symmetric(workspace_gutter(ctx), 8)),
            )
            .show(ctx, |ui| {
                if let Some(progress) = self.pending {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(locale.text(progress));
                    });
                } else {
                    ui.horizontal(|ui| {
                        let reserved = quota.as_ref().map_or(0.0, |label| {
                            let font = egui::TextStyle::Body.resolve(ui.style());
                            ui.painter()
                                .layout_no_wrap(label.clone(), font, colors.text)
                                .size()
                                .x
                                .ceil()
                                + ui.spacing().item_spacing.x
                        });
                        let message_width = (ui.available_width() - reserved).max(0.0);
                        ui.allocate_ui_with_layout(
                            egui::vec2(message_width, 20.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.set_width(message_width);
                                let label = egui::Label::new(RichText::new(message).color(ink));
                                if message.contains('\n') {
                                    egui::ScrollArea::vertical()
                                        .max_height(44.0)
                                        .show(ui, |ui| {
                                            ui.add(label.wrap());
                                        });
                                } else {
                                    ui.add(label.truncate()).on_hover_text(message);
                                }
                            },
                        );
                        if let Some(quota) = &quota {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(quota);
                            });
                        }
                    });
                }
            });
    }
}

impl Home {
    pub fn dialog_is_open(&self) -> bool {
        self.delete_dialog.is_some() || self.search_dialog.is_open()
    }

    pub fn poll(&mut self, ctx: &Context) {
        self.receive();
        self.search_dialog.poll();
        if self.pending.is_some() && ctx.input(|input| input.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        if self.pending.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    pub fn show(&mut self, ctx: &Context, frame: &eframe::Frame, colors: &Palette, locale: Locale) {
        let compact = ctx.content_rect().height() < 560.0;
        self.status_bar(ctx, colors, locale);
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(colors.background)
                    .inner_margin(Margin::symmetric(
                        workspace_gutter(ctx),
                        if compact { 12 } else { 24 },
                    )),
            )
            .show(ctx, |ui| {
                ui.heading(semibold(locale.text(text::CLOUD_FILES)).size(32.0));
                ui.add_space(if compact { 4.0 } else { 12.0 });
                ui.add_enabled_ui(self.pending.is_none() && !self.dialog_is_open(), |ui| {
                    self.connection_controls(ui, colors, locale, if compact { 12 } else { 16 });
                });
                if self
                    .snapshot
                    .as_ref()
                    .is_some_and(|snapshot| !snapshot.cloud_enabled)
                {
                    ui.colored_label(colors.danger, locale.text(text::CLOUD_DISABLED));
                }
                ui.add_space(if compact { 4.0 } else { 12.0 });
                card(colors).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add_enabled_ui(self.pending.is_none() && !self.dialog_is_open(), |ui| {
                        self.file_toolbar(ui, frame, colors, locale);
                        files::table(
                            ui,
                            colors,
                            locale,
                            self.snapshot.as_ref(),
                            &mut self.selected,
                        );
                    });
                });
            });
        if let Some(opener) = self.restore_focus.take() {
            // Egui still considers the modal active during its closing frame.
            ctx.memory_mut(|memory| memory.request_focus(opener));
            ctx.request_repaint();
        }
        self.show_delete_dialog(ctx, colors, locale);
        if let Some(action) = self.search_dialog.show(ctx, colors, locale) {
            self.restore_focus = match action {
                SearchAction::Close(opener) => Some(opener),
                SearchAction::Choose(id) => {
                    self.input = id.to_string();
                    self.invalid_app_id = false;
                    self.connect_button
                }
            };
            ctx.request_repaint();
        }
    }
}

impl Home {
    fn session_tag(&self, ui: &mut Ui, colors: &Palette, locale: Locale) {
        let (label, dot) = match &self.snapshot {
            Some(snapshot) => (
                format!("{} · {}", locale.text(text::CONNECTED), snapshot.app_id),
                colors.success,
            ),
            None if self.pending.is_some() => {
                (locale.text(text::AWAITING_STEAM).into(), colors.focus)
            }
            None => (
                locale.text(text::DISCONNECTED).into(),
                colors.secondary_text,
            ),
        };
        Frame::new()
            .fill(colors.background)
            .stroke(colors.stroke())
            .corner_radius(16)
            .inner_margin(Margin::symmetric(10, 4))
            .show(ui, |ui| {
                ui.spacing_mut().interact_size.y = 0.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(semibold(label).small().color(colors.secondary_text));
                    let (mark, _) =
                        ui.allocate_exact_size(egui::Vec2::splat(7.0), egui::Sense::hover());
                    ui.painter().circle_filled(mark.center(), 3.0, dot);
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holding_enter_during_focus_transfer_does_not_activate_connect() {
        let ctx = Context::default();
        crate::ui::theme::configure(&ctx);
        let colors = Palette::for_theme(egui::Theme::Dark);
        let mut home = Home::new(Worker::start(ctx.clone()).unwrap());
        let render = |home: &mut Home, events| {
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        home.connection_controls(ui, &colors, Locale::English, 16);
                    });
                },
            );
        };
        let enter = |pressed| egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };

        render(&mut home, vec![enter(true)]);
        ctx.memory_mut(|memory| memory.request_focus(home.connect_button.unwrap()));
        render(&mut home, vec![enter(true)]);
        assert!(!home.invalid_app_id);

        render(&mut home, vec![enter(false)]);
        render(&mut home, vec![enter(true)]);
        assert!(home.invalid_app_id);
    }
}
