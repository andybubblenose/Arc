//! Constrained left/right application Panels backed by `egui_dock`.

use std::collections::HashSet;

use egui::{Id, WidgetText};
use egui_dock::{AllowedSplits, DockArea, DockState, TabViewer};
use serde::{Deserialize, Serialize};

const DEFAULT_PANEL_WIDTH: f32 = 260.0;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PanelId(String);

impl PanelId {
    pub fn new(value: impl Into<String>) -> Option<Self> {
        let value = value.into();
        (!value.trim().is_empty()).then_some(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PanelSide {
    #[default]
    Left,
    Right,
}

impl PanelSide {
    pub const ALL: [Self; 2] = [Self::Left, Self::Right];

    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelCatalogItem {
    pub id: PanelId,
    pub title: String,
    pub default_side: PanelSide,
}

#[derive(Serialize, Deserialize)]
pub struct PanelLayout {
    left: DockState<PanelId>,
    right: DockState<PanelId>,
    left_width: f32,
    right_width: f32,
}

impl Default for PanelLayout {
    fn default() -> Self {
        Self {
            left: DockState::new(Vec::new()),
            right: DockState::new(Vec::new()),
            left_width: DEFAULT_PANEL_WIDTH,
            right_width: DEFAULT_PANEL_WIDTH,
        }
    }
}

impl PanelLayout {
    pub fn reset(&mut self, catalog: &[PanelCatalogItem]) {
        *self = Self::default();
        for panel in catalog {
            self.state_mut(panel.default_side)
                .push_to_focused_leaf(panel.id.clone());
        }
    }

    pub fn repair_after_restore(&mut self, catalog: &[PanelCatalogItem]) {
        let registered = catalog
            .iter()
            .map(|panel| panel.id.clone())
            .collect::<HashSet<_>>();
        let mut seen = HashSet::new();
        self.left
            .retain_tabs(|id| registered.contains(id) && seen.insert(id.clone()));
        self.right
            .retain_tabs(|id| registered.contains(id) && seen.insert(id.clone()));
        self.left_width = valid_width(self.left_width);
        self.right_width = valid_width(self.right_width);
    }

    pub fn is_visible(&self, id: &PanelId) -> bool {
        self.side_of(id).is_some()
    }

    pub fn side_of(&self, id: &PanelId) -> Option<PanelSide> {
        if self.left.find_tab(id).is_some() {
            Some(PanelSide::Left)
        } else if self.right.find_tab(id).is_some() {
            Some(PanelSide::Right)
        } else {
            None
        }
    }

    pub fn set_visible(&mut self, id: &PanelId, visible: bool, default_side: PanelSide) {
        if visible && !self.is_visible(id) {
            self.state_mut(default_side)
                .push_to_focused_leaf(id.clone());
        } else if !visible {
            self.remove(id);
        }
    }

    pub fn move_to(&mut self, id: &PanelId, side: PanelSide) {
        if self.side_of(id) == Some(side) {
            return;
        }
        let was_visible = self.is_visible(id);
        self.remove(id);
        if was_visible {
            self.state_mut(side).push_to_focused_leaf(id.clone());
        }
    }

    fn remove(&mut self, id: &PanelId) {
        self.left.retain_tabs(|candidate| candidate != id);
        self.right.retain_tabs(|candidate| candidate != id);
    }

    fn state_mut(&mut self, side: PanelSide) -> &mut DockState<PanelId> {
        match side {
            PanelSide::Left => &mut self.left,
            PanelSide::Right => &mut self.right,
        }
    }
}

fn valid_width(width: f32) -> f32 {
    if width.is_finite() {
        width.clamp(180.0, 480.0)
    } else {
        DEFAULT_PANEL_WIDTH
    }
}

struct ArcPanelViewer<'a, F> {
    catalog: &'a [PanelCatalogItem],
    render: F,
}

impl<F> TabViewer for ArcPanelViewer<'_, F>
where
    F: FnMut(&mut egui::Ui, &PanelId),
{
    type Tab = PanelId;

    fn title(&mut self, tab: &mut Self::Tab) -> WidgetText {
        self.catalog
            .iter()
            .find(|item| item.id == *tab)
            .map_or_else(|| "Missing Panel".into(), |item| item.title.clone().into())
    }

    fn id(&mut self, tab: &mut Self::Tab) -> Id {
        Id::new(("arc-panel", tab.as_str()))
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Self::Tab) {
        (self.render)(ui, tab);
    }

    fn allowed_in_windows(&self, _tab: &mut Self::Tab) -> bool {
        true
    }
}

pub fn show_panels<F>(
    context: &egui::Context,
    layout: &mut PanelLayout,
    catalog: &[PanelCatalogItem],
    mut render: F,
) where
    F: FnMut(&mut egui::Ui, &PanelId),
{
    if layout.left.iter_all_tabs().next().is_some() {
        let response = egui::SidePanel::left("application-panels-left")
            .default_width(layout.left_width)
            .width_range(180.0..=480.0)
            .resizable(true)
            .show(context, |ui| {
                let mut viewer = ArcPanelViewer {
                    catalog,
                    render: &mut render,
                };
                DockArea::new(&mut layout.left)
                    .id(Id::new("left-panel-dock"))
                    .allowed_splits(AllowedSplits::TopBottomOnly)
                    .show_add_buttons(false)
                    .show_close_buttons(true)
                    .show_tab_name_on_hover(true)
                    .show_inside(ui, &mut viewer);
            });
        layout.left_width = valid_width(response.response.rect.width());
    }
    if layout.right.iter_all_tabs().next().is_some() {
        let response = egui::SidePanel::right("application-panels-right")
            .default_width(layout.right_width)
            .width_range(180.0..=480.0)
            .resizable(true)
            .show(context, |ui| {
                let mut viewer = ArcPanelViewer {
                    catalog,
                    render: &mut render,
                };
                DockArea::new(&mut layout.right)
                    .id(Id::new("right-panel-dock"))
                    .allowed_splits(AllowedSplits::TopBottomOnly)
                    .show_add_buttons(false)
                    .show_close_buttons(true)
                    .show_tab_name_on_hover(true)
                    .show_inside(ui, &mut viewer);
            });
        layout.right_width = valid_width(response.response.rect.width());
    }
}

#[derive(Default)]
pub struct PanelEditorState {
    pub open: bool,
}

pub fn show_panel_editor(
    context: &egui::Context,
    layout: &mut PanelLayout,
    state: &mut PanelEditorState,
    catalog: &[PanelCatalogItem],
) {
    if !state.open {
        return;
    }
    let mut open = state.open;
    egui::Window::new("Edit Panels")
        .open(&mut open)
        .default_width(360.0)
        .show(context, |ui| {
            ui.label("Show, hide, or move application Panels.");
            ui.separator();
            for panel in catalog {
                ui.horizontal(|ui| {
                    let mut visible = layout.is_visible(&panel.id);
                    if ui.checkbox(&mut visible, &panel.title).changed() {
                        layout.set_visible(&panel.id, visible, panel.default_side);
                    }
                    if visible {
                        let mut side = layout.side_of(&panel.id).unwrap_or(panel.default_side);
                        egui::ComboBox::from_id_salt(("panel-side", panel.id.as_str()))
                            .selected_text(side.label())
                            .show_ui(ui, |ui| {
                                for candidate in PanelSide::ALL {
                                    ui.selectable_value(&mut side, candidate, candidate.label());
                                }
                            });
                        layout.move_to(&panel.id, side);
                    }
                });
            }
            ui.separator();
            if ui.button("Reset Layout").clicked() {
                layout.reset(catalog);
            }
        });
    state.open = open;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Vec<PanelCatalogItem> {
        vec![
            PanelCatalogItem {
                id: PanelId::new("model").unwrap(),
                title: "Model".into(),
                default_side: PanelSide::Left,
            },
            PanelCatalogItem {
                id: PanelId::new("properties").unwrap(),
                title: "Properties".into(),
                default_side: PanelSide::Right,
            },
        ]
    }

    #[test]
    fn visibility_side_move_reset_and_restore_repair_are_constrained() {
        let catalog = catalog();
        let mut layout = PanelLayout::default();
        layout.reset(&catalog);
        assert_eq!(layout.side_of(&catalog[0].id), Some(PanelSide::Left));
        assert_eq!(layout.side_of(&catalog[1].id), Some(PanelSide::Right));

        layout.move_to(&catalog[0].id, PanelSide::Right);
        assert_eq!(layout.side_of(&catalog[0].id), Some(PanelSide::Right));
        layout.set_visible(&catalog[0].id, false, PanelSide::Left);
        assert!(!layout.is_visible(&catalog[0].id));

        layout.left_width = f32::NAN;
        layout.right.push_to_focused_leaf(catalog[1].id.clone());
        layout
            .right
            .push_to_focused_leaf(PanelId::new("missing").unwrap());
        layout.repair_after_restore(&catalog);
        assert_eq!(layout.left_width, DEFAULT_PANEL_WIDTH);
        assert_eq!(
            layout
                .right
                .iter_all_tabs()
                .filter(|(_, id)| **id == catalog[1].id)
                .count(),
            1
        );
        assert!(
            layout
                .right
                .find_tab(&PanelId::new("missing").unwrap())
                .is_none()
        );
    }
}
