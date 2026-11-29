use std::{fmt, sync::Arc};

use egui::{Color32, DragAndDrop, Frame, Id, Pos2, Rect, RichText, Vec2};
use serde::{Deserialize, Serialize};

pub const TOOL_BUTTON_SIZE: f32 = 34.0;
const DOCK_SNAP_DISTANCE: f32 = 48.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ToolbarId(u64);

impl ToolbarId {
    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockSide {
    Top,
    Bottom,
    Left,
    Right,
}

impl DockSide {
    pub const ALL: [Self; 4] = [Self::Top, Self::Bottom, Self::Left, Self::Right];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Top => "Top",
            Self::Bottom => "Bottom",
            Self::Left => "Left",
            Self::Right => "Right",
        }
    }

    fn vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum ToolbarPlacement {
    Docked(DockSide),
    Floating { x: f32, y: f32 },
}

impl Default for ToolbarPlacement {
    fn default() -> Self {
        Self::Docked(DockSide::Top)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserToolbar {
    id: ToolbarId,
    name: String,
    visible: bool,
    placement: ToolbarPlacement,
    tools: Vec<String>,
}

impl UserToolbar {
    pub fn id(&self) -> ToolbarId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn visible(&self) -> bool {
        self.visible
    }

    pub fn placement(&self) -> ToolbarPlacement {
        self.placement
    }

    pub fn tools(&self) -> &[String] {
        &self.tools
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ToolbarError {
    InvalidName,
    DuplicateName,
    IdExhausted,
    ToolbarNotFound(ToolbarId),
    InvalidToolId,
    InvalidToolIndex,
}

impl fmt::Display for ToolbarError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName => formatter.write_str("toolbar name must not be empty"),
            Self::DuplicateName => formatter.write_str("toolbar name must be unique"),
            Self::IdExhausted => formatter.write_str("toolbar ID space is exhausted"),
            Self::ToolbarNotFound(id) => write!(formatter, "toolbar {} was not found", id.get()),
            Self::InvalidToolId => formatter.write_str("tool ID must not be empty"),
            Self::InvalidToolIndex => formatter.write_str("tool position is outside the toolbar"),
        }
    }
}

impl std::error::Error for ToolbarError {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolbarLayout {
    toolbars: Vec<UserToolbar>,
    #[serde(skip, default = "default_next_toolbar_id")]
    next_id: u64,
}

const fn default_next_toolbar_id() -> u64 {
    1
}

impl Default for ToolbarLayout {
    fn default() -> Self {
        let mut layout = Self {
            toolbars: Vec::new(),
            next_id: 1,
        };
        layout.reset();
        layout
    }
}

impl ToolbarLayout {
    pub fn toolbars(&self) -> impl ExactSizeIterator<Item = &UserToolbar> {
        self.toolbars.iter()
    }

    pub fn toolbar(&self, id: ToolbarId) -> Option<&UserToolbar> {
        self.toolbars.iter().find(|toolbar| toolbar.id == id)
    }

    pub fn create(&mut self, name: impl Into<String>) -> Result<ToolbarId, ToolbarError> {
        let name = normalize_name(name.into())?;
        self.validate_unique_name(&name, None)?;
        let id = self.allocate_id()?;
        self.toolbars.push(UserToolbar {
            id,
            name,
            visible: true,
            placement: ToolbarPlacement::Docked(DockSide::Top),
            tools: Vec::new(),
        });
        Ok(id)
    }

    pub fn repair_after_restore(&mut self) {
        let mut ids = Vec::new();
        let mut names = Vec::<String>::new();
        self.toolbars.retain_mut(|toolbar| {
            let Ok(name) = normalize_name(std::mem::take(&mut toolbar.name)) else {
                return false;
            };
            if toolbar.id.get() == 0
                || ids.contains(&toolbar.id)
                || names.iter().any(|known| known.eq_ignore_ascii_case(&name))
            {
                return false;
            }
            toolbar.name = name;
            if let ToolbarPlacement::Floating { x, y } = toolbar.placement
                && (!x.is_finite() || !y.is_finite())
            {
                toolbar.placement = ToolbarPlacement::default();
            }
            toolbar.tools.retain(|tool| !tool.trim().is_empty());
            ids.push(toolbar.id);
            names.push(toolbar.name.clone());
            true
        });
        self.next_id = default_next_toolbar_id();
        if self.toolbars.is_empty() {
            self.reset();
        }
    }

    pub fn rename(&mut self, id: ToolbarId, name: impl Into<String>) -> Result<(), ToolbarError> {
        let name = normalize_name(name.into())?;
        self.validate_unique_name(&name, Some(id))?;
        self.toolbar_mut(id)?.name = name;
        Ok(())
    }

    pub fn delete(&mut self, id: ToolbarId) -> Result<(), ToolbarError> {
        let index = self
            .toolbars
            .iter()
            .position(|toolbar| toolbar.id == id)
            .ok_or(ToolbarError::ToolbarNotFound(id))?;
        self.toolbars.remove(index);
        Ok(())
    }

    pub fn set_visible(&mut self, id: ToolbarId, visible: bool) -> Result<(), ToolbarError> {
        self.toolbar_mut(id)?.visible = visible;
        Ok(())
    }

    pub fn set_placement(
        &mut self,
        id: ToolbarId,
        placement: ToolbarPlacement,
    ) -> Result<(), ToolbarError> {
        self.toolbar_mut(id)?.placement = placement;
        Ok(())
    }

    pub fn reset(&mut self) {
        self.toolbars.clear();
        let _ = self.create("Tools");
    }

    pub fn drop_tool(
        &mut self,
        target: ToolbarId,
        target_index: usize,
        payload: &ToolbarDragPayload,
    ) -> Result<(), ToolbarError> {
        if payload.tool_id.trim().is_empty() {
            return Err(ToolbarError::InvalidToolId);
        }
        let target_len = self
            .toolbar(target)
            .ok_or(ToolbarError::ToolbarNotFound(target))?
            .tools
            .len();
        if target_index > target_len {
            return Err(ToolbarError::InvalidToolIndex);
        }
        let mut insert_at = target_index;
        if let ToolbarDragOrigin::User { toolbar, index } = payload.origin {
            let source = self.toolbar_mut(toolbar)?;
            if index >= source.tools.len() || source.tools[index] != payload.tool_id {
                return Err(ToolbarError::InvalidToolIndex);
            }
            source.tools.remove(index);
            if toolbar == target && index < insert_at {
                insert_at -= 1;
            }
        }
        let target = self.toolbar_mut(target)?;
        insert_at = insert_at.min(target.tools.len());
        target.tools.insert(insert_at, payload.tool_id.clone());
        Ok(())
    }

    pub fn drop_outside(&mut self, payload: &ToolbarDragPayload) -> Result<(), ToolbarError> {
        let ToolbarDragOrigin::User { toolbar, index } = payload.origin else {
            return Ok(());
        };
        let source = self.toolbar_mut(toolbar)?;
        if index >= source.tools.len() || source.tools[index] != payload.tool_id {
            return Err(ToolbarError::InvalidToolIndex);
        }
        source.tools.remove(index);
        Ok(())
    }

    pub fn remove_missing_tools(&mut self, registered: &[String]) {
        for toolbar in &mut self.toolbars {
            toolbar
                .tools
                .retain(|tool| registered.iter().any(|registered| registered == tool));
        }
    }

    fn toolbar_mut(&mut self, id: ToolbarId) -> Result<&mut UserToolbar, ToolbarError> {
        self.toolbars
            .iter_mut()
            .find(|toolbar| toolbar.id == id)
            .ok_or(ToolbarError::ToolbarNotFound(id))
    }

    fn allocate_id(&mut self) -> Result<ToolbarId, ToolbarError> {
        let start = self.next_id.max(1);
        let mut candidate = start;
        loop {
            let id = ToolbarId(candidate);
            if self.toolbar(id).is_none() {
                self.next_id = candidate.wrapping_add(1).max(1);
                return Ok(id);
            }
            candidate = candidate.wrapping_add(1).max(1);
            if candidate == start {
                return Err(ToolbarError::IdExhausted);
            }
        }
    }

    fn validate_unique_name(
        &self,
        name: &str,
        except: Option<ToolbarId>,
    ) -> Result<(), ToolbarError> {
        if self
            .toolbars
            .iter()
            .any(|toolbar| Some(toolbar.id) != except && toolbar.name.eq_ignore_ascii_case(name))
        {
            Err(ToolbarError::DuplicateName)
        } else {
            Ok(())
        }
    }
}

fn normalize_name(name: String) -> Result<String, ToolbarError> {
    let name = name.trim();
    if name.is_empty() {
        Err(ToolbarError::InvalidName)
    } else {
        Ok(name.to_owned())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolbarDragOrigin {
    Main,
    User { toolbar: ToolbarId, index: usize },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolbarDragPayload {
    pub tool_id: String,
    pub origin: ToolbarDragOrigin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ToolbarMovePayload {
    toolbar: ToolbarId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolCatalogItem {
    pub id: String,
    pub label: String,
    pub category: String,
    pub shortcut: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ToolbarEditorState {
    pub open: bool,
    new_name: String,
    error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolbarUiResult {
    pub activate_tool: Option<String>,
}

pub fn show_toolbars(
    context: &egui::Context,
    layout: &mut ToolbarLayout,
    catalog: &[ToolCatalogItem],
    active_tool: Option<&str>,
) -> ToolbarUiResult {
    let registered = catalog
        .iter()
        .map(|item| item.id.clone())
        .collect::<Vec<_>>();
    layout.remove_missing_tools(&registered);
    let mut result = ToolbarUiResult::default();
    show_main_toolbar(context, catalog, active_tool, &mut result);

    let snapshots = layout
        .toolbars()
        .filter(|toolbar| toolbar.visible)
        .cloned()
        .collect::<Vec<_>>();
    let mut drops = Vec::new();
    let mut floating_updates = Vec::new();
    let mut hidden = Vec::new();
    for toolbar in snapshots {
        let vertical =
            matches!(toolbar.placement, ToolbarPlacement::Docked(side) if side.vertical());
        match toolbar.placement {
            ToolbarPlacement::Docked(DockSide::Top) => {
                egui::TopBottomPanel::top(Id::new(("user-toolbar-top", toolbar.id.get()))).show(
                    context,
                    |ui| {
                        toolbar_row(
                            ui,
                            &toolbar,
                            catalog,
                            active_tool,
                            vertical,
                            &mut result,
                            &mut drops,
                        )
                    },
                );
            }
            ToolbarPlacement::Docked(DockSide::Bottom) => {
                egui::TopBottomPanel::bottom(Id::new(("user-toolbar-bottom", toolbar.id.get())))
                    .show(context, |ui| {
                        toolbar_row(
                            ui,
                            &toolbar,
                            catalog,
                            active_tool,
                            vertical,
                            &mut result,
                            &mut drops,
                        )
                    });
            }
            ToolbarPlacement::Docked(DockSide::Left) => {
                egui::SidePanel::left(Id::new(("user-toolbar-left", toolbar.id.get())))
                    .resizable(false)
                    .show(context, |ui| {
                        toolbar_row(
                            ui,
                            &toolbar,
                            catalog,
                            active_tool,
                            vertical,
                            &mut result,
                            &mut drops,
                        )
                    });
            }
            ToolbarPlacement::Docked(DockSide::Right) => {
                egui::SidePanel::right(Id::new(("user-toolbar-right", toolbar.id.get())))
                    .resizable(false)
                    .show(context, |ui| {
                        toolbar_row(
                            ui,
                            &toolbar,
                            catalog,
                            active_tool,
                            vertical,
                            &mut result,
                            &mut drops,
                        )
                    });
            }
            ToolbarPlacement::Floating { x, y } => {
                let mut open = true;
                if let Some(inner) = egui::Window::new(toolbar.name.clone())
                    .id(Id::new(("user-toolbar-floating", toolbar.id.get())))
                    .default_pos(egui::pos2(x, y))
                    .resizable(false)
                    .collapsible(false)
                    .open(&mut open)
                    .show(context, |ui| {
                        toolbar_row(
                            ui,
                            &toolbar,
                            catalog,
                            active_tool,
                            false,
                            &mut result,
                            &mut drops,
                        )
                    })
                {
                    floating_updates.push((toolbar.id, inner.response.rect.min));
                }
                if !open {
                    hidden.push(toolbar.id);
                }
            }
        }
    }

    for (toolbar, index, payload) in drops {
        let _ = layout.drop_tool(toolbar, index, &payload);
    }
    for (toolbar, position) in floating_updates {
        let _ = layout.set_placement(
            toolbar,
            ToolbarPlacement::Floating {
                x: position.x,
                y: position.y,
            },
        );
    }
    for toolbar in hidden {
        let _ = layout.set_visible(toolbar, false);
    }
    if context.input(|input| input.pointer.any_released()) {
        if let Some(payload) = DragAndDrop::take_payload::<ToolbarMovePayload>(context)
            && let Some(position) = context.pointer_interact_pos()
        {
            let placement = placement_for_drop(context.content_rect(), position);
            let _ = layout.set_placement(payload.toolbar, placement);
        }
        if let Some(payload) = DragAndDrop::take_payload::<ToolbarDragPayload>(context) {
            let _ = layout.drop_outside(&payload);
        }
    }
    result
}

fn show_main_toolbar(
    context: &egui::Context,
    catalog: &[ToolCatalogItem],
    active_tool: Option<&str>,
    result: &mut ToolbarUiResult,
) {
    egui::TopBottomPanel::top("main-toolbar").show(context, |ui| {
        egui::ScrollArea::horizontal().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Main").strong());
                ui.separator();
                let mut category = None;
                for item in catalog {
                    if category != Some(item.category.as_str()) {
                        if category.is_some() {
                            ui.separator();
                        }
                        ui.label(RichText::new(&item.category).small().color(Color32::GRAY));
                        category = Some(item.category.as_str());
                    }
                    let drag = ui.dnd_drag_source(
                        Id::new(("main-tool", &item.id)),
                        ToolbarDragPayload {
                            tool_id: item.id.clone(),
                            origin: ToolbarDragOrigin::Main,
                        },
                        |ui| tool_button(ui, item, active_tool == Some(item.id.as_str())),
                    );
                    if drag.inner.clicked() {
                        result.activate_tool = Some(item.id.clone());
                    }
                }
            });
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn toolbar_row(
    ui: &mut egui::Ui,
    toolbar: &UserToolbar,
    catalog: &[ToolCatalogItem],
    active_tool: Option<&str>,
    vertical: bool,
    result: &mut ToolbarUiResult,
    drops: &mut Vec<(ToolbarId, usize, Arc<ToolbarDragPayload>)>,
) {
    let add = |ui: &mut egui::Ui,
               result: &mut ToolbarUiResult,
               drops: &mut Vec<(ToolbarId, usize, Arc<ToolbarDragPayload>)>| {
        ui.dnd_drag_source(
            Id::new(("toolbar-move-handle", toolbar.id.get())),
            ToolbarMovePayload {
                toolbar: toolbar.id,
            },
            |ui| {
                ui.label(RichText::new("⠿").strong())
                    .on_hover_text("Drag toolbar to dock or float");
            },
        );
        ui.label(RichText::new(&toolbar.name).small());
        for index in 0..=toolbar.tools.len() {
            let slot_size = if vertical {
                Vec2::new(TOOL_BUTTON_SIZE, 6.0)
            } else {
                Vec2::new(6.0, TOOL_BUTTON_SIZE)
            };
            let (_, payload) = ui.dnd_drop_zone::<ToolbarDragPayload, _>(Frame::new(), |ui| {
                ui.allocate_space(slot_size);
            });
            if let Some(payload) = payload {
                drops.push((toolbar.id, index, payload));
            }
            if let Some(tool_id) = toolbar.tools.get(index) {
                let item = catalog.iter().find(|item| item.id == *tool_id);
                let drag = ui.dnd_drag_source(
                    Id::new(("user-tool", toolbar.id.get(), index)),
                    ToolbarDragPayload {
                        tool_id: tool_id.clone(),
                        origin: ToolbarDragOrigin::User {
                            toolbar: toolbar.id,
                            index,
                        },
                    },
                    |ui| match item {
                        Some(item) => tool_button(ui, item, active_tool == Some(item.id.as_str())),
                        None => ui
                            .add_sized([TOOL_BUTTON_SIZE; 2], egui::Button::new("?"))
                            .on_hover_text("Missing tool"),
                    },
                );
                if drag.inner.clicked() {
                    result.activate_tool = Some(tool_id.clone());
                }
            }
        }
    };

    if vertical {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.vertical(|ui| add(ui, result, drops));
        });
    } else {
        egui::ScrollArea::horizontal().show(ui, |ui| {
            ui.horizontal(|ui| add(ui, result, drops));
        });
    }
}

fn placement_for_drop(window: Rect, position: Pos2) -> ToolbarPlacement {
    let edges = [
        ((position.y - window.top()).abs(), DockSide::Top),
        ((position.y - window.bottom()).abs(), DockSide::Bottom),
        ((position.x - window.left()).abs(), DockSide::Left),
        ((position.x - window.right()).abs(), DockSide::Right),
    ];
    let (distance, side) = edges
        .into_iter()
        .min_by(|left, right| left.0.total_cmp(&right.0))
        .expect("four window edges are always available");
    if distance <= DOCK_SNAP_DISTANCE {
        ToolbarPlacement::Docked(side)
    } else {
        ToolbarPlacement::Floating {
            x: (position.x - TOOL_BUTTON_SIZE).clamp(window.left(), window.right()),
            y: (position.y - TOOL_BUTTON_SIZE / 2.0).clamp(window.top(), window.bottom()),
        }
    }
}

fn tool_button(ui: &mut egui::Ui, item: &ToolCatalogItem, active: bool) -> egui::Response {
    let icon = item
        .label
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .collect::<String>();
    let tooltip = match &item.shortcut {
        Some(shortcut) => format!("{} ({shortcut})", item.label),
        None => item.label.clone(),
    };
    ui.add_sized(
        [TOOL_BUTTON_SIZE; 2],
        egui::Button::new(icon).selected(active),
    )
    .on_hover_text(tooltip)
}

pub fn show_toolbar_editor(
    context: &egui::Context,
    layout: &mut ToolbarLayout,
    state: &mut ToolbarEditorState,
) {
    if !state.open {
        return;
    }
    let mut open = state.open;
    egui::Window::new("Edit Toolbars")
        .open(&mut open)
        .default_width(420.0)
        .show(context, |ui| {
            ui.horizontal(|ui| {
                ui.label("New toolbar");
                ui.text_edit_singleline(&mut state.new_name);
                if ui.button("Create").clicked() {
                    match layout.create(&state.new_name) {
                        Ok(_) => {
                            state.new_name.clear();
                            state.error = None;
                        }
                        Err(error) => state.error = Some(error.to_string()),
                    }
                }
                if ui.button("Reset Layout").clicked() {
                    layout.reset();
                    state.error = None;
                }
            });
            if let Some(error) = &state.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.separator();

            let snapshots = layout.toolbars().cloned().collect::<Vec<_>>();
            for toolbar in snapshots {
                let mut name = toolbar.name.clone();
                let mut visible = toolbar.visible;
                let mut placement = toolbar.placement;
                let mut delete = false;
                ui.horizontal(|ui| {
                    ui.checkbox(&mut visible, "");
                    let rename = ui.text_edit_singleline(&mut name);
                    egui::ComboBox::from_id_salt(("toolbar-placement", toolbar.id.get()))
                        .selected_text(placement_label(placement))
                        .show_ui(ui, |ui| {
                            for side in DockSide::ALL {
                                ui.selectable_value(
                                    &mut placement,
                                    ToolbarPlacement::Docked(side),
                                    side.label(),
                                );
                            }
                            ui.selectable_value(
                                &mut placement,
                                ToolbarPlacement::Floating { x: 220.0, y: 140.0 },
                                "Floating",
                            );
                        });
                    delete = ui.button("Delete").clicked();
                    if rename.lost_focus() && name != toolbar.name {
                        if let Err(error) = layout.rename(toolbar.id, &name) {
                            state.error = Some(error.to_string());
                        } else {
                            state.error = None;
                        }
                    }
                });
                if visible != toolbar.visible {
                    let _ = layout.set_visible(toolbar.id, visible);
                }
                if placement != toolbar.placement {
                    let _ = layout.set_placement(toolbar.id, placement);
                }
                if delete {
                    let _ = layout.delete(toolbar.id);
                }
            }
            ui.separator();
            ui.label("Drag a tool from Main to a user toolbar. Drag outside to remove it.");
        });
    state.open = open;
}

fn placement_label(placement: ToolbarPlacement) -> &'static str {
    match placement {
        ToolbarPlacement::Docked(side) => side.label(),
        ToolbarPlacement::Floating { .. } => "Floating",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn main_payload(tool: &str) -> ToolbarDragPayload {
        ToolbarDragPayload {
            tool_id: tool.into(),
            origin: ToolbarDragOrigin::Main,
        }
    }

    #[test]
    fn create_rename_delete_visibility_and_reset_are_validated() {
        let mut layout = ToolbarLayout::default();
        let tools = layout.toolbars().next().unwrap().id();
        let custom = layout.create("Custom").unwrap();
        assert_eq!(layout.create("custom"), Err(ToolbarError::DuplicateName));
        layout.rename(custom, "Modeling").unwrap();
        layout.set_visible(custom, false).unwrap();
        layout
            .set_placement(custom, ToolbarPlacement::Docked(DockSide::Left))
            .unwrap();
        assert!(!layout.toolbar(custom).unwrap().visible());
        assert_eq!(
            layout.toolbar(custom).unwrap().placement(),
            ToolbarPlacement::Docked(DockSide::Left)
        );
        layout.delete(tools).unwrap();
        layout.reset();
        assert_eq!(layout.toolbars().len(), 1);
        assert_eq!(layout.toolbars().next().unwrap().name(), "Tools");
    }

    #[test]
    fn main_drop_copies_and_user_drop_moves_and_reorders() {
        let mut layout = ToolbarLayout::default();
        let first = layout.toolbars().next().unwrap().id();
        let second = layout.create("Second").unwrap();
        layout
            .drop_tool(first, 0, &main_payload("measure.tape"))
            .unwrap();
        layout
            .drop_tool(first, 1, &main_payload("edit.move"))
            .unwrap();
        let moved = ToolbarDragPayload {
            tool_id: "measure.tape".into(),
            origin: ToolbarDragOrigin::User {
                toolbar: first,
                index: 0,
            },
        };
        layout.drop_tool(second, 0, &moved).unwrap();
        assert_eq!(layout.toolbar(first).unwrap().tools(), ["edit.move"]);
        assert_eq!(layout.toolbar(second).unwrap().tools(), ["measure.tape"]);

        layout
            .drop_tool(second, 1, &main_payload("edit.move"))
            .unwrap();
        let reorder = ToolbarDragPayload {
            tool_id: "measure.tape".into(),
            origin: ToolbarDragOrigin::User {
                toolbar: second,
                index: 0,
            },
        };
        layout.drop_tool(second, 2, &reorder).unwrap();
        assert_eq!(
            layout.toolbar(second).unwrap().tools(),
            ["edit.move", "measure.tape"]
        );
    }

    #[test]
    fn dropping_user_tool_outside_removes_it_but_main_payload_is_immutable() {
        let mut layout = ToolbarLayout::default();
        let toolbar = layout.toolbars().next().unwrap().id();
        layout
            .drop_tool(toolbar, 0, &main_payload("measure.tape"))
            .unwrap();
        layout.drop_outside(&main_payload("measure.tape")).unwrap();
        assert_eq!(layout.toolbar(toolbar).unwrap().tools().len(), 1);
        layout
            .drop_outside(&ToolbarDragPayload {
                tool_id: "measure.tape".into(),
                origin: ToolbarDragOrigin::User { toolbar, index: 0 },
            })
            .unwrap();
        assert!(layout.toolbar(toolbar).unwrap().tools().is_empty());
    }

    #[test]
    fn missing_registered_tools_are_removed_safely() {
        let mut layout = ToolbarLayout::default();
        let toolbar = layout.toolbars().next().unwrap().id();
        layout
            .drop_tool(toolbar, 0, &main_payload("known"))
            .unwrap();
        layout
            .drop_tool(toolbar, 1, &main_payload("missing"))
            .unwrap();
        layout.remove_missing_tools(&["known".into()]);
        assert_eq!(layout.toolbar(toolbar).unwrap().tools(), ["known"]);
    }

    #[test]
    fn restored_layout_repairs_invalid_entries_and_allocates_fresh_ids() {
        let mut layout = ToolbarLayout {
            toolbars: vec![
                UserToolbar {
                    id: ToolbarId(7),
                    name: "  Modeling  ".into(),
                    visible: true,
                    placement: ToolbarPlacement::Floating {
                        x: f32::NAN,
                        y: 20.0,
                    },
                    tools: vec!["measure.tape".into(), " ".into()],
                },
                UserToolbar {
                    id: ToolbarId(7),
                    name: "Duplicate".into(),
                    visible: true,
                    placement: ToolbarPlacement::default(),
                    tools: Vec::new(),
                },
            ],
            next_id: 7,
        };
        layout.repair_after_restore();
        let restored = layout.toolbars().next().unwrap();
        assert_eq!(restored.name(), "Modeling");
        assert_eq!(restored.placement(), ToolbarPlacement::default());
        assert_eq!(restored.tools(), ["measure.tape"]);
        let restored_id = restored.id();
        let created = layout.create("New").unwrap();
        assert_ne!(created, restored_id);
    }

    #[test]
    fn toolbar_drop_snaps_to_each_edge_and_floats_in_the_center() {
        let window = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1000.0, 700.0));
        assert_eq!(
            placement_for_drop(window, Pos2::new(500.0, 20.0)),
            ToolbarPlacement::Docked(DockSide::Top)
        );
        assert_eq!(
            placement_for_drop(window, Pos2::new(500.0, 680.0)),
            ToolbarPlacement::Docked(DockSide::Bottom)
        );
        assert_eq!(
            placement_for_drop(window, Pos2::new(20.0, 350.0)),
            ToolbarPlacement::Docked(DockSide::Left)
        );
        assert_eq!(
            placement_for_drop(window, Pos2::new(980.0, 350.0)),
            ToolbarPlacement::Docked(DockSide::Right)
        );
        assert_eq!(
            placement_for_drop(window, Pos2::new(500.0, 350.0)),
            ToolbarPlacement::Floating { x: 466.0, y: 333.0 }
        );
    }
}
