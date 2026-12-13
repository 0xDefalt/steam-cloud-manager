use eframe::egui::{
    self, Align2, Context, FontId, Frame, Margin, Pos2, Rect, Sense, Stroke, Ui, Vec2,
};

use crate::i18n::{Locale, text};
use crate::ui::storage_mark;
use crate::ui::theme::{Palette, semibold, workspace_gutter};

#[derive(Clone, Copy, Default, Hash, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Home,
    Settings,
}

impl Screen {
    fn label(self, locale: Locale) -> &'static str {
        locale.text(match self {
            Self::Home => text::HOME,
            Self::Settings => text::SETTINGS,
        })
    }
}

pub fn header(ctx: &Context, colors: &Palette, title: &str) {
    egui::TopBottomPanel::top("shell")
        .frame(
            Frame::new()
                .fill(colors.shell)
                .stroke(colors.stroke())
                .inner_margin(Margin::symmetric(workspace_gutter(ctx), 10)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (mark, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                ui.painter().rect_filled(mark, 8, colors.accent);
                storage_mark(ui.painter(), mark.shrink(6.0), colors.on_accent);
                ui.label(semibold(title).size(16.0));
            });
        });
}

pub fn navigation(
    ctx: &Context,
    colors: &Palette,
    locale: Locale,
    active: &mut Screen,
    enabled: bool,
) {
    let compact = ctx.content_rect().width() < 720.0;
    let width = if compact {
        56.0
    } else if ctx.content_rect().width() < 960.0 {
        152.0
    } else {
        208.0
    };
    egui::SidePanel::left("navigation")
        .resizable(false)
        .show_separator_line(false)
        .exact_width(width)
        .frame(Frame::new().fill(colors.layer).stroke(colors.stroke()))
        .show(ctx, |ui| {
            ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                node.set_role(egui::accesskit::Role::Navigation);
                node.set_label(locale.text(text::NAVIGATION));
            });
            Frame::new()
                .inner_margin(Margin::symmetric(if compact { 6 } else { 12 }, 14))
                .show(ui, |ui| {
                    ui.add_enabled_ui(enabled, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        for screen in [Screen::Home, Screen::Settings] {
                            if menu_item(ui, colors, screen, locale, screen == *active, compact) {
                                *active = screen;
                            }
                        }
                    });
                });
        });
}

fn menu_item(
    ui: &mut Ui,
    colors: &Palette,
    screen: Screen,
    locale: Locale,
    selected: bool,
    compact: bool,
) -> bool {
    let label = screen.label(locale);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
    let response = ui.interact(rect, ui.id().with(screen), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            selected,
            label,
        )
    });
    if response.hovered() || selected {
        ui.painter().rect_filled(
            rect,
            8,
            if selected {
                colors.selected
            } else {
                colors.hover
            },
        );
    }
    if selected {
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_description(locale.text(text::CURRENT_PAGE));
        });
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            8,
            Stroke::new(2.0_f32, colors.focus),
            egui::StrokeKind::Inside,
        );
    }
    let ink = if selected || response.hovered() {
        colors.text
    } else {
        colors.secondary_text
    };
    let icon = Rect::from_center_size(
        Pos2::new(
            if compact {
                rect.center().x
            } else {
                rect.left() + 18.0
            },
            rect.center().y,
        ),
        Vec2::splat(16.0),
    );
    menu_icon(ui, icon, screen, if selected { colors.focus } else { ink });
    let response = if compact {
        response.on_hover_text(label)
    } else {
        ui.painter().text(
            Pos2::new(rect.left() + 36.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(14.0),
            ink,
        );
        response
    };
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn menu_icon(ui: &Ui, rect: Rect, screen: Screen, ink: egui::Color32) {
    let stroke = Stroke::new(1.3_f32, ink);
    let painter = ui.painter();
    match screen {
        Screen::Home => {
            for (x, y) in [(1.0, 1.0), (9.0, 1.0), (1.0, 9.0), (9.0, 9.0)] {
                let tile = Rect::from_min_size(rect.min + Vec2::new(x, y), Vec2::splat(6.0));
                painter.rect_stroke(tile, 1.5, stroke, egui::StrokeKind::Inside);
            }
        }
        Screen::Settings => {
            let center = rect.center();
            let outline = (0..24)
                .map(|step| {
                    let angle = step as f32 * std::f32::consts::TAU / 24.0;
                    let radius = if step % 4 < 2 { 7.5 } else { 5.7 };
                    center + Vec2::angled(angle) * radius
                })
                .collect();
            painter.add(egui::Shape::closed_line(outline, stroke));
            painter.circle_stroke(center, 2.65, stroke);
        }
    }
}
