pub mod files;
pub mod home;
mod search;
pub mod settings;
pub mod shell;
pub mod theme;

use eframe::egui::{self, Color32, Rect, Stroke, epaint::CubicBezierShape, pos2};

pub fn cloud_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    // The path uses a 24-point grid so the shell and empty state share the same mark.
    let at = |x: f32, y: f32| {
        pos2(
            rect.left() + rect.width() * x / 24.0,
            rect.top() + rect.height() * y / 24.0,
        )
    };
    let stroke = Stroke::new((rect.width() / 15.0).max(1.0), color);
    for points in [
        [at(6.5, 18.0), at(1.5, 18.0), at(1.0, 11.0), at(6.5, 10.5)],
        [at(6.5, 10.5), at(7.0, 4.5), at(15.5, 3.5), at(17.0, 10.0)],
        [
            at(17.0, 10.0),
            at(23.5, 9.5),
            at(24.0, 18.0),
            at(18.0, 18.0),
        ],
    ] {
        painter.add(CubicBezierShape::from_points_stroke(
            points,
            false,
            Color32::TRANSPARENT,
            stroke,
        ));
    }
    painter.line_segment([at(6.5, 18.0), at(18.0, 18.0)], stroke);
}
