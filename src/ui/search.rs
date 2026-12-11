use std::num::NonZeroU32;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use eframe::egui::{self, Align, Color32, Context, Frame, Id, Margin};

use crate::i18n::{Locale, text};
use crate::store::{self, Game};
use crate::ui::theme::{ButtonKind, CONTROL_HEIGHT, Palette, button, semibold};

#[derive(Default)]
enum SearchState {
    #[default]
    Idle,
    Pending(Receiver<reqwest::Result<Vec<Game>>>),
    Results(Vec<Game>),
    Failed,
}

#[derive(Default)]
pub(super) struct SearchDialog {
    opener: Option<Id>,
    focus_query: bool,
    query: String,
    state: SearchState,
}

pub(super) enum SearchAction {
    Close(Id),
    Choose(NonZeroU32),
}

impl SearchDialog {
    pub fn open(&mut self, opener: Id) {
        self.opener = Some(opener);
        self.focus_query = true;
    }

    pub fn is_open(&self) -> bool {
        self.opener.is_some()
    }

    pub fn poll(&mut self) {
        let SearchState::Pending(reply) = &self.state else {
            return;
        };
        self.state = match reply.try_recv() {
            Ok(Ok(games)) => SearchState::Results(games),
            Ok(Err(_)) | Err(TryRecvError::Disconnected) => SearchState::Failed,
            Err(TryRecvError::Empty) => return,
        };
        self.focus_query = self.is_open();
    }

    fn submit(&mut self, ctx: &Context, locale: Locale) {
        let query = self.query.trim().to_owned();
        let ctx = ctx.clone();
        let (send, receive) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("steam-store-search".into())
            .spawn(move || {
                let _ = send.send(store::search(&query, locale));
                ctx.request_repaint();
            });
        self.state = if worker.is_ok() {
            SearchState::Pending(receive)
        } else {
            SearchState::Failed
        };
    }

    pub fn show(
        &mut self,
        ctx: &Context,
        colors: &Palette,
        locale: Locale,
    ) -> Option<SearchAction> {
        let opener = self.opener?;
        let busy = matches!(self.state, SearchState::Pending(_));
        let response = egui::Modal::new(Id::new("steam_store_search"))
            .frame(
                Frame::new()
                    .fill(colors.layer)
                    .stroke(colors.stroke())
                    .inner_margin(24),
            )
            .backdrop_color(Color32::from_black_alpha(155))
            .show(ctx, |ui| {
                ui.set_width(432.0_f32.min((ctx.content_rect().width() - 64.0).max(0.0)));
                let heading = ui.label(semibold(locale.text(text::STORE_SEARCH_TITLE)).size(24.0));
                let submit = ui
                    .horizontal(|ui| {
                        let input = ui
                            .add_enabled(
                                !busy,
                                egui::TextEdit::singleline(&mut self.query)
                                    .hint_text(locale.text(text::GAME_NAME_EXAMPLE))
                                    .background_color(colors.field)
                                    .vertical_align(Align::Center)
                                    .margin(Margin::symmetric(12, 8))
                                    .desired_width((ui.available_width() - 110.0).max(0.0))
                                    .min_size(egui::vec2(0.0, CONTROL_HEIGHT))
                                    .char_limit(120),
                            )
                            .labelled_by(heading.id);
                        if self.focus_query && !busy && ui.is_rect_visible(input.rect) {
                            input.request_focus();
                            self.focus_query = false;
                        }
                        if input.changed() {
                            self.state = SearchState::Idle;
                        }
                        let search = ui
                            .add_enabled_ui(!busy && !self.query.trim().is_empty(), |ui| {
                                button(ui, colors, ButtonKind::Primary, locale.text(text::SEARCH))
                            });
                        search.inner.clicked()
                            || (!busy
                                && !self.query.trim().is_empty()
                                && input.lost_focus()
                                && ui.input(|input| input.key_pressed(egui::Key::Enter)))
                    })
                    .inner;
                if submit {
                    self.submit(ctx, locale);
                }

                let mut selection = None;
                match &self.state {
                    SearchState::Idle => {}
                    SearchState::Pending(_) => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(locale.text(text::SEARCHING_STORE));
                        });
                        ctx.request_repaint_after(std::time::Duration::from_millis(250));
                    }
                    SearchState::Failed => {
                        ui.colored_label(colors.danger, locale.text(text::STORE_SEARCH_FAILED));
                    }
                    SearchState::Results(games) if games.is_empty() => {
                        ui.label(locale.text(text::STORE_NO_RESULTS));
                    }
                    SearchState::Results(games) => {
                        egui::ScrollArea::vertical()
                            .max_height(240.0_f32.min(ctx.content_rect().height() * 0.45))
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                for game in games {
                                    let label = format!("{} · App ID {}", game.name, game.id);
                                    if ui
                                        .add_sized(
                                            [ui.available_width(), CONTROL_HEIGHT],
                                            egui::Button::new(&label).truncate(),
                                        )
                                        .on_hover_text(&label)
                                        .clicked()
                                    {
                                        selection = Some(game.id);
                                    }
                                }
                            });
                    }
                }
                ui.add_space(8.0);
                let cancel = button(ui, colors, ButtonKind::Secondary, locale.text(text::CANCEL));
                (selection, cancel.clicked())
            });
        let (selection, cancel) = response.inner;
        let action = if let Some(id) = selection {
            SearchAction::Choose(id)
        } else if cancel || response.should_close() {
            SearchAction::Close(opener)
        } else {
            return None;
        };
        self.opener = None;
        Some(action)
    }
}
