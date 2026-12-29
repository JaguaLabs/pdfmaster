//! Swiss Minimal design system tokens and theme helpers for PdfCraft.
//!
//! Light: #FFFFFF, #F5F5F3, #E5E5E2, #2563EB, #17191C
//! Dark:  #17191C, #22252A, #34383E, #3B82F6, #F4F4F2

use egui::{Color32, CornerRadius, Stroke};

#[derive(Clone, Copy, Debug)]
pub(crate) struct SwissPalette {
    pub bg_base: Color32,
    pub bg_surface: Color32,
    pub bg_elevated: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_subtle: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub danger: Color32,
    pub success: Color32,
}

impl SwissPalette {
    pub(crate) const LIGHT: Self = Self {
        bg_base: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        bg_surface: Color32::from_rgb(0xF5, 0xF5, 0xF3),
        bg_elevated: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        border: Color32::from_rgb(0xE5, 0xE5, 0xE2),
        accent: Color32::from_rgb(0xDC, 0x26, 0x26),
        accent_hover: Color32::from_rgb(0xB9, 0x1C, 0x1C),
        accent_subtle: Color32::from_rgba_premultiplied(0xDC, 0x26, 0x26, 0x1A),
        text_primary: Color32::from_rgb(0x17, 0x19, 0x1C),
        text_secondary: Color32::from_rgb(0x52, 0x56, 0x5E),
        text_muted: Color32::from_rgb(0x84, 0x89, 0x92),
        danger: Color32::from_rgb(0xDC, 0x26, 0x26),
        success: Color32::from_rgb(0x16, 0xA3, 0x4A),
    };

    pub(crate) const DARK: Self = Self {
        bg_base: Color32::from_rgb(0x17, 0x19, 0x1C),
        bg_surface: Color32::from_rgb(0x22, 0x25, 0x2A),
        bg_elevated: Color32::from_rgb(0x2A, 0x2E, 0x34),
        border: Color32::from_rgb(0x34, 0x38, 0x3E),
        accent: Color32::from_rgb(0xEF, 0x44, 0x44),
        accent_hover: Color32::from_rgb(0xDC, 0x26, 0x26),
        accent_subtle: Color32::from_rgba_premultiplied(0xEF, 0x44, 0x44, 0x26),
        text_primary: Color32::from_rgb(0xF4, 0xF4, 0xF2),
        text_secondary: Color32::from_rgb(0xA8, 0xAE, 0xB8),
        text_muted: Color32::from_rgb(0x6E, 0x74, 0x7E),
        danger: Color32::from_rgb(0xEF, 0x44, 0x44),
        success: Color32::from_rgb(0x22, 0xC5, 0x5E),
    };

    pub(crate) fn for_ui(ui: &egui::Ui) -> Self {
        if ui.visuals().dark_mode { Self::DARK } else { Self::LIGHT }
    }

    pub(crate) fn for_ctx(ctx: &egui::Context) -> Self {
        match ctx.theme() {
            egui::Theme::Dark => Self::DARK,
            egui::Theme::Light => Self::LIGHT,
        }
    }
}

/// Apply Swiss Minimal visuals to an `egui::Context` after `craft::ui` sets its base theme.
pub(crate) fn apply_visuals(ctx: &egui::Context) {
    for (theme, p) in [(egui::Theme::Light, SwissPalette::LIGHT), (egui::Theme::Dark, SwissPalette::DARK)] {
        ctx.style_mut_of(theme, |style| {
        style.visuals.window_fill = p.bg_base;
        style.visuals.panel_fill = p.bg_surface;
        style.visuals.faint_bg_color = p.bg_surface;
        style.visuals.extreme_bg_color = p.bg_base;
        style.visuals.widgets.noninteractive.bg_fill = p.bg_surface;
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
        style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_primary);
        style.visuals.widgets.inactive.bg_fill = p.bg_elevated;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent);
        style.visuals.widgets.active.bg_fill = p.accent;
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        style.visuals.selection.bg_fill = p.accent;
        style.visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        style.visuals.window_stroke = Stroke::new(1.0, p.border);
        style.visuals.window_corner_radius = CornerRadius::same(8);
        style.visuals.menu_corner_radius = CornerRadius::same(8);
        });
    }
}

pub(crate) fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let p = SwissPalette::for_ui(ui);
    let btn = egui::Button::new(egui::RichText::new(label).color(Color32::WHITE).strong())
        .fill(p.accent)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(6))
        .min_size(egui::vec2(0.0, 32.0));
    ui.add(btn)
}

pub(crate) fn secondary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let p = SwissPalette::for_ui(ui);
    let btn = egui::Button::new(egui::RichText::new(label).color(p.text_primary))
        .fill(p.bg_elevated)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(6))
        .min_size(egui::vec2(0.0, 32.0));
    ui.add(btn)
}

pub(crate) fn ghost_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let p = SwissPalette::for_ui(ui);
    let btn = egui::Button::new(egui::RichText::new(label).color(p.text_secondary))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(6))
        .min_size(egui::vec2(0.0, 30.0));
    ui.add(btn)
}
