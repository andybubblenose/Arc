//! Arc's shared desktop theme and vector-like font icons.

use egui::{Color32, RichText, Stroke, Vec2, WidgetInfo, WidgetType};
use egui_phosphor::regular;

const ACCENT: Color32 = Color32::from_rgb(30, 82, 92);
const ACCENT_HOVER: Color32 = Color32::from_rgb(219, 234, 236);
const TOOLBAR_SURFACE: Color32 = Color32::from_rgb(245, 246, 247);

/// Installs the bundled Phosphor font and Arc's compact desktop visual tokens.
pub fn install_arc_ui(context: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    context.set_fonts(fonts);

    let mut style = (*context.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.panel_fill = TOOLBAR_SURFACE;
    style.visuals.window_fill = Color32::from_rgb(250, 250, 250);
    style.visuals.faint_bg_color = Color32::from_rgb(238, 240, 242);
    style.visuals.selection.bg_fill = ACCENT;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    style.visuals.widgets.inactive.bg_fill = TOOLBAR_SURFACE;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::TRANSPARENT);
    style.visuals.widgets.hovered.bg_fill = ACCENT_HOVER;
    style.visuals.widgets.hovered.bg_stroke =
        Stroke::new(1.0_f32, Color32::from_rgb(142, 181, 187));
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(202, 224, 227);
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    style.spacing.button_padding = Vec2::new(8.0, 5.0);
    style.spacing.item_spacing = Vec2::new(5.0, 4.0);
    context.set_style(style);
}

/// Maps stable tool metadata names to an icon. Unknown tools get a neutral tool glyph.
pub fn tool_icon(name: &str) -> &'static str {
    match name {
        "tape-measure" | "ruler" => regular::RULER,
        "orbit" => regular::ARROWS_CLOCKWISE,
        "pan" => regular::HAND,
        "zoom" => regular::MAGNIFYING_GLASS,
        "fit" | "fit-all" => regular::CORNERS_OUT,
        "views" | "model" => regular::CUBE,
        "visual-style" => regular::CIRCLE_HALF,
        "grid" => regular::GRID_FOUR,
        _ => regular::WRENCH,
    }
}

/// Standard compact toolbar button used by registered tools and viewport commands.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: &str,
    label: &str,
    selected: bool,
    size: f32,
) -> egui::Response {
    let icon_size = (size * 0.58).clamp(16.0, 22.0);
    let response = ui.add_sized(
        [size, size],
        egui::Button::new(RichText::new(icon).size(icon_size))
            .selected(selected)
            .corner_radius(3.0),
    );
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::Button, ui.is_enabled(), selected, label));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_tool_icon_mapping_has_a_generic_fallback() {
        assert_eq!(tool_icon("tape-measure"), regular::RULER);
        assert_eq!(tool_icon("unknown-extension-tool"), regular::WRENCH);
    }
}
