use std::num::NonZeroU32;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use eframe::egui::{self, Align, Color32, Context, Frame, Id, Layout, Margin};

use crate::i18n::{Locale, text};
use crate::store::{self, Game};
use crate::ui::theme::{
    ButtonKind, CONTROL_HEIGHT, Palette, button, card, semibold, styled_button,
};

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
            .frame(card(colors).inner_margin(24))
            .backdrop_color(Color32::from_black_alpha(135))
            .show(ctx, |ui| {
                ui.set_width(484.0_f32.min((ctx.content_rect().width() - 64.0).max(0.0)));
                let heading =
                    ui.heading(semibold(locale.text(text::STORE_SEARCH_TITLE)).size(24.0));
                ui.add_space(4.0);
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
                                    .desired_width((ui.available_width() - 144.0).max(0.0))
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
                                search_button(ui, colors, locale.text(text::SEARCH), busy)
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
                    ctx.request_repaint();
                }

                let mut selection = None;
                match &self.state {
                    SearchState::Idle | SearchState::Pending(_) => {}
                    SearchState::Failed => {
                        ui.colored_label(colors.danger, locale.text(text::STORE_SEARCH_FAILED));
                    }
                    SearchState::Results(games) if games.is_empty() => {
                        ui.label(locale.text(text::STORE_NO_RESULTS));
                    }
                    SearchState::Results(games) => {
                        Frame::new()
                            .fill(colors.background)
                            .stroke(colors.stroke())
                            .corner_radius(10)
                            .inner_margin(6)
                            .show(ui, |ui| {
                                egui::ScrollArea::vertical()
                                    .max_height(240.0_f32.min(ctx.content_rect().height() * 0.42))
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| {
                                        ui.spacing_mut().item_spacing.y = 4.0;
                                        for game in games {
                                            let label =
                                                format!("{} · App ID {}", game.name, game.id);
                                            if ui
                                                .add_sized(
                                                    [ui.available_width(), CONTROL_HEIGHT],
                                                    egui::Button::new(&label)
                                                        .frame_when_inactive(false)
                                                        .truncate(),
                                                )
                                                .on_hover_text(&label)
                                                .clicked()
                                            {
                                                selection = Some(game.id);
                                            }
                                        }
                                    });
                            });
                    }
                }
                ui.add_space(8.0);
                let cancel = ui
                    .with_layout(Layout::right_to_left(Align::Center), |ui| {
                        button(ui, colors, ButtonKind::Secondary, locale.text(text::CANCEL))
                    })
                    .inner;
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

fn search_button(ui: &mut egui::Ui, colors: &Palette, label: &str, busy: bool) -> egui::Response {
    let spinner_id = Id::new("search_spinner");
    let mut contents = egui::Atoms::new(label);
    if busy {
        contents.push_left(egui::Atom::custom(spinner_id, egui::Vec2::splat(16.0)));
    }
    let button = styled_button(
        ui,
        colors,
        ButtonKind::Primary,
        egui::Button::new(contents).min_size(egui::vec2(104.0, CONTROL_HEIGHT)),
    );
    if busy {
        ui.ctx()
            .accesskit_node_builder(button.response.id, |node| node.set_busy());
        if let Some(rect) = button.rect(spinner_id) {
            egui::Spinner::new()
                .color(colors.on_accent)
                .paint_at(ui, rect);
        }
    }
    button.response
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::accesskit::Role;

    #[test]
    fn pending_search_is_reported_on_the_disabled_button() {
        let ctx = Context::default();
        ctx.enable_accesskit();
        crate::ui::theme::configure(&ctx);
        let colors = Palette::for_theme(egui::Theme::Dark);
        let (_sender, reply) = mpsc::channel();
        let mut dialog = SearchDialog {
            opener: Some(Id::new("open_search")),
            focus_query: false,
            query: "Portal 2".into(),
            state: SearchState::Pending(reply),
        };
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            assert!(dialog.show(ctx, &colors, Locale::English).is_none());
        });
        let nodes = output.platform_output.accesskit_update.unwrap().nodes;
        let search = nodes
            .iter()
            .map(|(_, node)| node)
            .find(|node| node.role() == Role::Button && node.label() == Some("Search"))
            .expect("the Search button stays in the dialog while loading");
        assert!(search.is_disabled());
        assert!(search.is_busy());
        assert!(
            !nodes
                .iter()
                .any(|(_, node)| node.role() == Role::ProgressIndicator)
        );
    }
}
