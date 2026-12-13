pub mod files;
pub mod home;
mod search;
pub mod settings;
pub mod shell;
pub mod theme;

use eframe::egui::{self, Color32, Rect, Stroke, StrokeKind, vec2};

pub(super) fn storage_mark(painter: &egui::Painter, rect: Rect, ink: Color32) {
    let stroke = Stroke::new((rect.width() * 0.07).max(1.0), ink);
    for row in [0.32, 0.68] {
        let center = rect.left_top() + rect.size() * vec2(0.5, row);
        let tray = Rect::from_center_size(center, rect.size() * vec2(0.9, 0.28));
        painter.rect_stroke(tray, 2.0, stroke, StrokeKind::Inside);
        painter.circle_filled(
            center - vec2(rect.width() * 0.24, 0.0),
            stroke.width * 0.58,
            ink,
        );
    }
}
