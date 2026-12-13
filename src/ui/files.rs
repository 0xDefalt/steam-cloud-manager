use std::collections::BTreeSet;

use chrono::{DateTime, Local, Utc};
use eframe::egui::{self, Align, Frame, Label, Layout, RichText, Sense, Ui};
use egui_extras::{Column, TableBuilder};

use crate::cloud::Snapshot;
use crate::i18n::{Locale, text};
use crate::ui::cloud_icon;
use crate::ui::theme::{ButtonKind, CONTROL_HEIGHT, Palette, ROW_HEIGHT, button, semibold};

pub enum FileAction {
    Refresh,
    Download,
    Delete(egui::Id),
    ClearSelection,
}

pub fn toolbar(
    ui: &mut Ui,
    colors: &Palette,
    locale: Locale,
    snapshot: Option<&Snapshot>,
    selected: usize,
) -> Option<FileAction> {
    Frame::new()
        .fill(if selected > 0 {
            colors.selected
        } else {
            colors.layer
        })
        .stroke(colors.stroke())
        .inner_margin(egui::Margin::symmetric(16, 8))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if selected == 0 {
                    ui.label(semibold(locale.text(text::FILES)).size(20.0));
                    if let Some(snapshot) = snapshot {
                        let count = snapshot.files.len();
                        ui.label(
                            RichText::new(locale.files(count))
                                .small()
                                .color(colors.secondary_text),
                        );
                    }
                    return ui
                        .with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add_enabled_ui(snapshot.is_some(), |ui| {
                                button(ui, colors, ButtonKind::Ghost, locale.text(text::REFRESH))
                            })
                            .inner
                            .clicked()
                            .then_some(FileAction::Refresh)
                        })
                        .inner;
                }

                let noun = if selected == 1 {
                    locale.choose("selected", "selecionado")
                } else {
                    locale.choose("selected", "selecionados")
                };
                ui.label(semibold(format!("{selected} {noun}")));
                let [download_label, delete_label, clear_label] =
                    [text::DOWNLOAD, text::DELETE, text::CLEAR_SELECTION]
                        .map(|label| locale.text(label));
                let font = egui::TextStyle::Button.resolve(ui.style());
                let padding = ui.spacing().button_padding.x * 2.0;
                let actions_width = [download_label, delete_label, clear_label]
                    .into_iter()
                    .map(|label| {
                        let text =
                            ui.painter()
                                .layout_no_wrap(label.into(), font.clone(), colors.text);
                        (text.size().x.ceil() + padding).max(ui.spacing().interact_size.x)
                    })
                    .sum::<f32>()
                    + ui.spacing().item_spacing.x * 2.0;
                let actions = |ui: &mut Ui| {
                    let download = ui
                        .add_enabled_ui(selected == 1, |ui| {
                            button(ui, colors, ButtonKind::Secondary, download_label)
                        })
                        .inner;
                    let can_delete = snapshot.is_some_and(|snapshot| snapshot.cloud_enabled);
                    let delete = ui
                        .add_enabled_ui(can_delete, |ui| {
                            button(ui, colors, ButtonKind::Ghost, delete_label)
                        })
                        .inner;
                    let clear = button(ui, colors, ButtonKind::Ghost, clear_label);
                    if download.clicked() {
                        Some(FileAction::Download)
                    } else if delete.clicked() {
                        Some(FileAction::Delete(delete.id))
                    } else {
                        clear.clicked().then_some(FileAction::ClearSelection)
                    }
                };
                if ui.available_width() < actions_width {
                    ui.end_row();
                    ui.horizontal_wrapped(actions).inner
                } else {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.allocate_ui_with_layout(
                            egui::vec2(actions_width, CONTROL_HEIGHT),
                            Layout::left_to_right(Align::Center),
                            actions,
                        )
                        .inner
                    })
                    .inner
                }
            })
            .inner
        })
        .inner
}

pub fn table(
    ui: &mut Ui,
    colors: &Palette,
    locale: Locale,
    snapshot: Option<&Snapshot>,
    selected: &mut BTreeSet<usize>,
) {
    let files = snapshot.map_or(&[][..], |snapshot| snapshot.files.as_slice());
    let min_height = ui.available_height();
    let compact = ui.available_width() < 540.0;
    let show_modified = ui.available_width() >= 430.0;
    Frame::new()
        .fill(colors.layer)
        .stroke(colors.stroke())
        .show(ui, |ui| {
            ui.set_min_height((min_height - 2.0).max(ROW_HEIGHT));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                ui.visuals_mut().selection.bg_fill = colors.selected;
                ui.visuals_mut().widgets.hovered.weak_bg_fill = colors.hover;
                let number_width = if compact { 88.0 } else { 104.0 };
                let builder = TableBuilder::new(ui)
                    .id_salt(snapshot.map(|snapshot| snapshot.app_id))
                    .cell_layout(Layout::left_to_right(Align::Center))
                    .sense(Sense::hover())
                    .auto_shrink([false, files.is_empty()])
                    .min_scrolled_height(0.0)
                    .column(Column::exact(48.0))
                    .column(Column::remainder().clip(true))
                    .column(Column::exact(number_width).clip(true));
                let builder = if show_modified {
                    builder.column(Column::exact(if compact { 128.0 } else { 156.0 }).clip(true))
                } else {
                    builder
                };
                builder
                    .column(Column::exact(number_width).clip(true))
                    .header(ROW_HEIGHT, |mut header| {
                        header.col(|ui| {
                            ui.painter().rect_filled(ui.max_rect(), 0.0, colors.header);
                            ui.add_space(16.0);
                            let mut all_checked =
                                !files.is_empty() && selected.len() == files.len();
                            let partial = !selected.is_empty() && !all_checked;
                            let checkbox = ui.add_enabled(
                                !files.is_empty(),
                                egui::Checkbox::new(&mut all_checked, "").indeterminate(partial),
                            );
                            let label = locale.text(text::SELECT_ALL_FILES);
                            ui.ctx().accesskit_node_builder(checkbox.id, |node| {
                                node.set_label(label);
                                if partial {
                                    node.set_toggled(if all_checked {
                                        egui::accesskit::Toggled::True
                                    } else {
                                        egui::accesskit::Toggled::Mixed
                                    });
                                }
                            });
                            let checkbox = checkbox.on_hover_text(label);
                            if checkbox.changed() {
                                selected.clear();
                                if all_checked {
                                    selected.extend(0..files.len());
                                }
                                ui.ctx().request_repaint();
                            }
                        });
                        let titles = [
                            Some(text::FILENAME),
                            Some(text::SIZE),
                            show_modified.then_some(text::MODIFIED),
                            Some(text::IN_CLOUD),
                        ]
                        .into_iter()
                        .flatten()
                        .map(|title| locale.text(title));
                        for title in titles {
                            header.col(|ui| {
                                ui.painter().rect_filled(ui.max_rect(), 0.0, colors.header);
                                ui.add_space(8.0);
                                ui.add(Label::new(semibold(title)).truncate());
                            });
                        }
                    })
                    .body(|body| {
                        body.rows(ROW_HEIGHT, files.len(), |mut row| {
                            let index = row.index();
                            let file = &files[index];
                            let modified = format_timestamp(file.modified_at, locale);
                            let mut checked = selected.contains(&index);
                            row.set_selected(checked);
                            row.col(|ui| {
                                ui.add_space(16.0);
                                let checkbox = ui.checkbox(&mut checked, "");
                                ui.ctx().accesskit_node_builder(checkbox.id, |node| {
                                    node.set_label(file.name.as_str());
                                    if !show_modified {
                                        node.set_description(format!(
                                            "{}: {modified}",
                                            locale.text(text::MODIFIED)
                                        ));
                                    }
                                });
                                if checkbox.changed() {
                                    if checked {
                                        selected.insert(index);
                                    } else {
                                        selected.remove(&index);
                                    }
                                }
                            });
                            row.col(|ui| {
                                let name = cell(ui, &file.name);
                                if show_modified {
                                    name.on_hover_text(&file.name);
                                } else {
                                    name.on_hover_text(format!(
                                        "{}\n{}: {modified}",
                                        file.name,
                                        locale.text(text::MODIFIED)
                                    ));
                                }
                            });
                            row.col(|ui| {
                                cell(ui, format_size(file.size as u64, locale));
                            });
                            if show_modified {
                                row.col(|ui| {
                                    cell(ui, &modified).on_hover_text(&modified);
                                });
                            }
                            row.col(|ui| {
                                let status = if file.persisted { text::YES } else { text::NO };
                                cell(ui, locale.text(status))
                                    .on_hover_text(locale.text(text::PERSISTED_HELP));
                            });
                        });
                    });

                if files.is_empty() {
                    empty_state(ui, colors, locale, snapshot.is_some());
                }
            });
        });
}

fn cell(ui: &mut Ui, text: impl Into<egui::WidgetText>) -> egui::Response {
    ui.add_space(8.0);
    ui.add(Label::new(text).truncate())
}

fn empty_state(ui: &mut Ui, colors: &Palette, locale: Locale, connected: bool) {
    let (title, description) = if connected {
        (text::NO_FILES, text::NO_FILES_HELP)
    } else {
        (text::CONNECT_GAME, text::CONNECT_GAME_HELP)
    };
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() * 0.16).clamp(12.0, 52.0));
        let (icon, _) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), Sense::hover());
        ui.painter().rect_filled(icon, 0.0, colors.selected);
        cloud_icon(ui.painter(), icon.shrink(10.0), colors.focus);
        ui.add_space(16.0);
        ui.label(semibold(locale.text(title)).size(20.0));
        ui.add_space(6.0);
        ui.label(RichText::new(locale.text(description)).color(colors.secondary_text));
        ui.add_space(16.0);
    });
}

pub fn format_size(bytes: u64, locale: Locale) -> String {
    for (unit, size) in [("GiB", 1_u64 << 30), ("MiB", 1 << 20), ("KiB", 1 << 10)] {
        if bytes >= size {
            let number = format!("{:.1} {unit}", bytes as f64 / size as f64);
            return if locale == Locale::PortugueseBrazil {
                number.replace('.', ",")
            } else {
                number
            };
        }
    }
    format!("{bytes} B")
}

fn format_timestamp(timestamp: i64, locale: Locale) -> String {
    let format = locale.choose("%m/%d/%Y %H:%M", "%d/%m/%Y %H:%M");
    DateTime::<Utc>::from_timestamp(timestamp, 0)
        .filter(|_| timestamp > 0)
        .map(|time| time.with_timezone(&Local).format(format).to_string())
        .unwrap_or_else(|| "—".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud::CloudFile;
    use egui::accesskit::{Action, ActionRequest, Role};

    #[test]
    fn assistive_technology_can_select_one_file_or_toggle_all_files() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        crate::ui::theme::configure(&ctx);
        ctx.set_theme(egui::Theme::Dark);
        let colors = Palette::for_theme(egui::Theme::Dark);
        let snapshot = Snapshot {
            app_id: 480_u32.try_into().unwrap(),
            files: ["slot-1.sav", "slot-2.sav"]
                .into_iter()
                .map(|name| CloudFile {
                    name: name.into(),
                    size: 512,
                    modified_at: 1_700_000_000,
                    persisted: true,
                })
                .collect(),
            quota: None,
            cloud_enabled: true,
        };
        let mut selected = BTreeSet::new();
        let render = |selected: &mut BTreeSet<usize>, events| {
            ctx.run(
                egui::RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400.0, 480.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        table(ui, &colors, Locale::English, Some(&snapshot), selected)
                    });
                },
            )
        };
        let nodes = render(&mut selected, Vec::new())
            .platform_output
            .accesskit_update
            .unwrap()
            .nodes;
        let mut rows: Vec<_> = nodes
            .iter()
            .filter(|(_, node)| {
                node.role() == Role::CheckBox
                    && node.label().is_some_and(|label| label.ends_with(".sav"))
            })
            .collect();
        assert_eq!(rows.len(), 2);
        rows.sort_unstable_by(|(_, left), (_, right)| {
            left.bounds()
                .unwrap()
                .y0
                .total_cmp(&right.bounds().unwrap().y0)
        });
        assert_eq!(rows[0].1.label(), Some("slot-1.sav"));
        assert_eq!(rows[1].1.label(), Some("slot-2.sav"));
        assert!(
            rows[1]
                .1
                .description()
                .unwrap()
                .starts_with("Last modified:")
        );
        let click = |target| {
            vec![egui::Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                target,
                data: None,
            })]
        };
        render(&mut selected, click(rows[1].0));
        assert_eq!(selected, BTreeSet::from([1]));

        let (select_all, _) = nodes
            .iter()
            .find(|(_, node)| {
                node.role() == Role::CheckBox && node.label() == Some("Select all files")
            })
            .expect("the table header has a Select all files checkbox");
        render(&mut selected, click(*select_all));
        assert_eq!(selected, BTreeSet::from([0, 1]));
        render(&mut selected, click(*select_all));
        assert!(selected.is_empty());
    }
}
