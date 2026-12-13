use std::sync::Arc;

use eframe::egui::{
    self, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, RichText,
    Stroke, TextStyle, Theme,
};

pub const CONTROL_HEIGHT: f32 = 40.0;
pub const ROW_HEIGHT: f32 = 40.0;
pub const GUTTER: i8 = 32;
const SANS: &str = "App Sans";
const SEMIBOLD: &str = "App Heading";

pub fn workspace_gutter(ctx: &Context) -> i8 {
    if ctx.content_rect().width() < 720.0 {
        16
    } else {
        GUTTER
    }
}

pub struct Palette {
    pub background: Color32,
    pub shell: Color32,
    pub layer: Color32,
    pub header: Color32,
    pub field: Color32,
    pub border: Color32,
    pub control_border: Color32,
    pub hover: Color32,
    pub selected: Color32,
    pub selected_hover: Color32,
    pub text: Color32,
    pub secondary_text: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub danger: Color32,
    on_danger: Color32,
    pub success: Color32,
    pub focus: Color32,
}

impl Palette {
    pub fn for_theme(theme: Theme) -> Self {
        match theme {
            Theme::Dark => Self {
                background: rgb(0x1e1e2e),
                shell: rgb(0x11111b),
                layer: rgb(0x181825),
                header: rgb(0x313244),
                field: rgb(0x313244),
                border: rgb(0x45475a),
                control_border: rgb(0x7f849c),
                hover: rgb(0x29293b),
                selected: rgb(0x3d323d),
                selected_hover: rgb(0x4a3a45),
                text: rgb(0xcdd6f4),
                secondary_text: rgb(0xa6adc8),
                accent: rgb(0xfab387),
                on_accent: rgb(0x11111b),
                danger: rgb(0xf38ba8),
                on_danger: rgb(0x11111b),
                success: rgb(0xa6e3a1),
                focus: rgb(0xfab387),
            },
            Theme::Light => Self {
                background: rgb(0xeff1f5),
                shell: rgb(0xdce0e8),
                layer: rgb(0xe6e9ef),
                header: rgb(0xccd0da),
                field: rgb(0xeff1f5),
                border: rgb(0xbcc0cc),
                control_border: rgb(0x6c6f85),
                hover: rgb(0xdce0e8),
                selected: rgb(0xf2d9cd),
                selected_hover: rgb(0xeacabb),
                text: rgb(0x4c4f69),
                secondary_text: rgb(0x54566e),
                accent: rgb(0xfe640b),
                on_accent: rgb(0x11111b),
                danger: rgb(0xba1235),
                on_danger: rgb(0xffffff),
                success: rgb(0x286819),
                focus: rgb(0x9c3700),
            },
        }
    }

    pub fn stroke(&self) -> Stroke {
        Stroke::new(1.0_f32, self.border)
    }
}

fn rgb(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

pub fn semibold(text: impl Into<String>) -> RichText {
    RichText::new(text).family(FontFamily::Name(SEMIBOLD.into()))
}

pub(super) fn card(colors: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(colors.layer)
        .stroke(colors.stroke())
        .corner_radius(14)
}

pub(super) fn control_corners(visuals: &mut egui::Visuals, radius: u8) {
    let radius = CornerRadius::same(radius);
    let widgets = &mut visuals.widgets;
    widgets.inactive.corner_radius = radius;
    widgets.hovered.corner_radius = radius;
    widgets.active.corner_radius = radius;
    widgets.open.corner_radius = radius;
}

pub fn configure(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        SANS.into(),
        Arc::new(FontData::from_static(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/ui-regular.font"
        )))),
    );
    fonts.font_data.insert(
        SEMIBOLD.into(),
        Arc::new(FontData::from_static(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/ui-heading.font"
        )))),
    );
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.insert(0, SANS.into());
    let mut semibold = proportional.clone();
    semibold.insert(0, SEMIBOLD.into());
    fonts
        .families
        .insert(FontFamily::Name(SEMIBOLD.into()), semibold);
    ctx.set_fonts(fonts);

    for theme in [Theme::Dark, Theme::Light] {
        let colors = Palette::for_theme(theme);
        ctx.style_mut_of(theme, |style| {
            style
                .text_styles
                .insert(TextStyle::Body, FontId::proportional(14.0));
            style
                .text_styles
                .insert(TextStyle::Button, FontId::proportional(14.0));
            style
                .text_styles
                .insert(TextStyle::Heading, FontId::proportional(28.0));
            style
                .text_styles
                .insert(TextStyle::Small, FontId::proportional(12.0));
            style.spacing.item_spacing = egui::vec2(8.0, 8.0);
            style.spacing.interact_size = egui::vec2(40.0, 32.0);
            style.spacing.button_padding = egui::vec2(16.0, 4.0);

            let visuals = &mut style.visuals;
            visuals.panel_fill = colors.background;
            visuals.window_fill = colors.layer;
            visuals.window_stroke = colors.stroke();
            visuals.window_corner_radius = CornerRadius::same(14);
            visuals.extreme_bg_color = colors.field;
            visuals.faint_bg_color = colors.hover;
            visuals.warn_fg_color = colors.danger;
            visuals.error_fg_color = colors.danger;
            visuals.weak_text_color = Some(colors.secondary_text);
            set_widget_style(
                &mut visuals.widgets.noninteractive,
                colors.layer,
                colors.text,
                colors.stroke(),
            );
            set_widget_style(
                &mut visuals.widgets.inactive,
                colors.layer,
                colors.text,
                Stroke::new(1.0_f32, colors.control_border),
            );
            set_widget_style(
                &mut visuals.widgets.hovered,
                colors.hover,
                colors.text,
                Stroke::new(1.0_f32, colors.control_border),
            );
            set_widget_style(
                &mut visuals.widgets.active,
                colors.selected_hover,
                colors.text,
                Stroke::new(2.0_f32, colors.focus),
            );
            set_widget_style(
                &mut visuals.widgets.open,
                colors.selected,
                colors.text,
                Stroke::new(1.0_f32, colors.control_border),
            );
            visuals.selection.bg_fill = colors.selected_hover;
            visuals.selection.stroke = Stroke::new(1.0_f32, colors.text);
            visuals.hyperlink_color = colors.focus;
            control_corners(visuals, 8);
        });
    }
}

pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(
    ui: &mut egui::Ui,
    colors: &Palette,
    kind: ButtonKind,
    label: &str,
) -> egui::Response {
    styled_button(
        ui,
        colors,
        kind,
        egui::Button::new(label).min_size(egui::vec2(0.0, CONTROL_HEIGHT)),
    )
    .response
}

pub(super) fn styled_button(
    ui: &mut egui::Ui,
    colors: &Palette,
    kind: ButtonKind,
    control: egui::Button<'_>,
) -> egui::AtomLayoutResponse {
    let (surface, ink, border) = match kind {
        ButtonKind::Primary => (colors.accent, colors.on_accent, Stroke::NONE),
        ButtonKind::Secondary => (
            colors.layer,
            colors.text,
            Stroke::new(1.0_f32, colors.control_border),
        ),
        ButtonKind::Ghost => (Color32::TRANSPARENT, colors.text, Stroke::NONE),
        ButtonKind::Danger => (colors.danger, colors.on_danger, Stroke::NONE),
    };
    let hover = match kind {
        ButtonKind::Primary | ButtonKind::Danger => surface.lerp_to_gamma(ink, 0.08),
        ButtonKind::Secondary | ButtonKind::Ghost => colors.hover,
    };
    let radius = ui.visuals().widgets.inactive.corner_radius;
    let mut button = ui
        .scope(|ui| {
            let widgets = &mut ui.visuals_mut().widgets;
            set_widget_style(&mut widgets.inactive, surface, ink, border);
            set_widget_style(&mut widgets.hovered, hover, ink, border);
            set_widget_style(
                &mut widgets.active,
                hover.lerp_to_gamma(ink, 0.08),
                ink,
                border,
            );
            control.corner_radius(radius).atom_ui(ui)
        })
        .inner;
    if button.response.has_focus() && ui.is_enabled() {
        ui.painter().rect_stroke(
            button.response.rect.expand(2.0),
            radius,
            Stroke::new(2.0_f32, colors.focus),
            egui::StrokeKind::Outside,
        );
    }
    button.response = button
        .response
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    button
}

fn set_widget_style(
    widget: &mut egui::style::WidgetVisuals,
    surface: Color32,
    ink: Color32,
    stroke: Stroke,
) {
    widget.bg_fill = surface;
    widget.weak_bg_fill = surface;
    widget.bg_stroke = stroke;
    widget.fg_stroke = Stroke::new(1.5_f32, ink);
    widget.corner_radius = CornerRadius::ZERO;
    widget.expansion = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_and_dark_use_their_official_base_and_peach() {
        let light = Palette::for_theme(Theme::Light);
        let dark = Palette::for_theme(Theme::Dark);
        assert_eq!(light.background, Color32::from_rgb(239, 241, 245));
        assert_eq!(dark.background, Color32::from_rgb(30, 30, 46));
        assert_eq!(light.accent, Color32::from_rgb(254, 100, 11));
        assert_eq!(dark.accent, Color32::from_rgb(250, 179, 135));
    }

    #[test]
    fn text_and_focus_have_enough_contrast_in_each_theme() {
        for theme in [Theme::Light, Theme::Dark] {
            let palette = Palette::for_theme(theme);
            for (role, ink, surface) in [
                ("body", palette.text, palette.background),
                ("secondary", palette.secondary_text, palette.layer),
                ("table heading", palette.text, palette.header),
                ("primary action", palette.on_accent, palette.accent),
                ("destructive action", palette.on_danger, palette.danger),
                ("error", palette.danger, palette.layer),
            ] {
                let ratio = contrast(ink, surface);
                assert!(ratio >= 4.5, "{theme:?} {role} contrast {ratio:.2}");
            }
            for surface in [palette.layer, palette.header, palette.background] {
                assert!(
                    contrast(palette.focus, surface) >= 3.0,
                    "{theme:?} focus contrast"
                );
            }
        }
    }

    fn contrast(first: Color32, second: Color32) -> f64 {
        fn luminance(color: Color32) -> f64 {
            let component = |value: u8| {
                let normalized = f64::from(value) / 255.0;
                if normalized <= 0.04045 {
                    normalized / 12.92
                } else {
                    ((normalized + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * component(color.r())
                + 0.7152 * component(color.g())
                + 0.0722 * component(color.b())
        }
        let first = luminance(first);
        let second = luminance(second);
        (first.max(second) + 0.05) / (first.min(second) + 0.05)
    }
}
