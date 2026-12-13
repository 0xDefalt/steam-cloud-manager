use eframe::egui::{self, Context, Frame, Margin, Theme, Ui};

use crate::i18n::{Locale, text};
use crate::ui::theme::{CONTROL_HEIGHT, Palette, card, semibold, workspace_gutter};

pub fn show(ctx: &Context, colors: &Palette, locale: &mut Locale) {
    let current = *locale;
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(colors.background)
                .inner_margin(Margin::symmetric(workspace_gutter(ctx), 24)),
        )
        .show(ctx, |ui| {
            ui.heading(semibold(current.text(text::SETTINGS)).size(32.0));
            ui.add_space(12.0);

            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.set_max_width(680.0);
                let card = card(colors).inner_margin(20);
                card.show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.heading(semibold(current.text(text::THEME)).size(19.0));
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for (theme, label, palette) in [
                            (Theme::Light, text::LIGHT, "Latte"),
                            (Theme::Dark, text::DARK, "Mocha"),
                        ] {
                            let label = format!("{} · {palette}", current.text(label));
                            if choice(ui, colors, &label, ctx.theme() == theme) {
                                ctx.set_theme(theme);
                            }
                        }
                    });
                });
                ui.add_space(12.0);
                card.show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.heading(semibold(current.text(text::LANGUAGE)).size(19.0));
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for (language, endonym) in [
                            (Locale::English, "English"),
                            (Locale::PortugueseBrazil, "Português (Brasil)"),
                        ] {
                            if choice(ui, colors, endonym, *locale == language) {
                                *locale = language;
                                ctx.request_repaint();
                            }
                        }
                    });
                });
            });
        });
}

fn choice(ui: &mut Ui, colors: &Palette, label: &str, selected: bool) -> bool {
    let response = ui
        .add(
            egui::Button::new(label)
                .selected(selected)
                .min_size(egui::vec2(132.0, CONTROL_HEIGHT)),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::RadioButton,
            ui.is_enabled(),
            selected,
            label,
        )
    });
    if selected || response.has_focus() {
        let width: f32 = if response.has_focus() { 2.0 } else { 1.0 };
        ui.painter().rect_stroke(
            response.rect,
            8,
            egui::Stroke::new(width, colors.focus),
            egui::StrokeKind::Inside,
        );
    }
    response.clicked()
}
