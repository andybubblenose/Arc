//! Shared application UI and command identifiers.
//!
//! Menu items and keyboard shortcuts emit the same `AppCommand`; the host
//! decides how an available command changes application state.

use egui::{Color32, Key, RichText};

mod panels;
mod status_bar;
mod theme;
mod toolbar;

pub use panels::{
    PanelCatalogItem, PanelEditorState, PanelId, PanelLayout, PanelSide, show_panel_editor,
    show_panels,
};
pub use status_bar::{OperationProgress, StatusBarContent, StatusBarResult, show_status_bar};
pub use theme::{icon_button, install_arc_ui, tool_icon};

pub use toolbar::{
    DockSide, ToolCatalogItem, ToolbarDragOrigin, ToolbarDragPayload, ToolbarEditorState,
    ToolbarError, ToolbarId, ToolbarLayout, ToolbarOptions, ToolbarPlacement, ToolbarUiResult,
    show_toolbar_editor, show_toolbars,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum AppCommand {
    New,
    Open,
    Save,
    SaveAs,
    Import,
    Export,
    Undo,
    Redo,
    Copy,
    Cut,
    Paste,
    PasteInPlace,
    Preferences,
    EditToolbars,
    EditPanels,
    NavigationHelp,
    About,
}

impl AppCommand {
    const COUNT: usize = 17;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandAvailability {
    enabled: [bool; AppCommand::COUNT],
}

impl Default for CommandAvailability {
    fn default() -> Self {
        Self {
            enabled: [false; AppCommand::COUNT],
        }
    }
}

impl CommandAvailability {
    pub fn enable(&mut self, command: AppCommand, enabled: bool) {
        self.enabled[command as usize] = enabled;
    }

    pub fn is_enabled(&self, command: AppCommand) -> bool {
        self.enabled[command as usize]
    }
}

pub fn format_project_title(name: &str, dirty: bool) -> String {
    let name = if name.trim().is_empty() {
        "Untitled"
    } else {
        name.trim()
    };
    if dirty {
        format!("{name} *")
    } else {
        name.to_owned()
    }
}

pub fn show_application_menu(
    context: &egui::Context,
    project_name: &str,
    dirty: bool,
    availability: &CommandAvailability,
    toolbar_layout: &mut ToolbarLayout,
) -> Option<AppCommand> {
    let mut selected = None;
    egui::TopBottomPanel::top("application-menu")
        .exact_height(34.0)
        .show(context, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(
                    RichText::new("ARC")
                        .size(20.0)
                        .strong()
                        .color(Color32::from_rgb(30, 61, 69)),
                );
                ui.separator();
                ui.label(RichText::new(format_project_title(project_name, dirty)).strong());
                ui.separator();
                ui.menu_button("File", |ui| {
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::New,
                        "New",
                        "Ctrl+N",
                    );
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::Open,
                        "Open…",
                        "Ctrl+O",
                    );
                    ui.separator();
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::Save,
                        "Save",
                        "Ctrl+S",
                    );
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::SaveAs,
                        "Save As…",
                        "Ctrl+Shift+S",
                    );
                    ui.separator();
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::Import,
                        "Import…",
                        "",
                    );
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::Export,
                        "Export…",
                        "",
                    );
                });
                ui.menu_button("Edit", |ui| {
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::Undo,
                        "Undo",
                        "Ctrl+Z",
                    );
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::Redo,
                        "Redo",
                        "Ctrl+Y",
                    );
                    ui.separator();
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::Copy,
                        "Copy",
                        "Ctrl+C",
                    );
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::Cut,
                        "Cut",
                        "Ctrl+X",
                    );
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::Paste,
                        "Paste",
                        "Ctrl+V",
                    );
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::PasteInPlace,
                        "Paste in Place",
                        "Ctrl+Shift+V",
                    );
                    ui.separator();
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::Preferences,
                        "Preferences…",
                        "",
                    );
                });
                ui.menu_button("Toolbars", |ui| {
                    let toolbars = toolbar_layout.toolbars().cloned().collect::<Vec<_>>();
                    for toolbar in toolbars {
                        let mut visible = toolbar.visible();
                        if ui.checkbox(&mut visible, toolbar.name()).changed() {
                            let _ = toolbar_layout.set_visible(toolbar.id(), visible);
                            ui.close();
                        }
                    }
                    ui.separator();
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::EditToolbars,
                        "Edit Toolbars…",
                        "",
                    );
                });
                ui.menu_button("Panels", |ui| {
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::EditPanels,
                        "Edit Panels…",
                        "",
                    );
                });
                ui.menu_button("Help", |ui| {
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::NavigationHelp,
                        "Navigation Help",
                        "",
                    );
                    menu_item(
                        ui,
                        &mut selected,
                        availability,
                        AppCommand::About,
                        "About Arc",
                        "",
                    );
                });
            });
        });
    selected
}

fn menu_item(
    ui: &mut egui::Ui,
    selected: &mut Option<AppCommand>,
    availability: &CommandAvailability,
    command: AppCommand,
    label: &str,
    shortcut: &str,
) {
    let text = if shortcut.is_empty() {
        label.to_owned()
    } else {
        format!("{label}    {shortcut}")
    };
    let response = ui
        .add_enabled(availability.is_enabled(command), egui::Button::new(text))
        .on_disabled_hover_text("Not available in this build");
    if response.clicked() {
        *selected = Some(command);
        ui.close();
    }
}

pub fn keyboard_command(
    context: &egui::Context,
    availability: &CommandAvailability,
) -> Option<AppCommand> {
    let text_editing = context.wants_keyboard_input();
    let command = context.input(|input| {
        let ctrl = input.modifiers.ctrl;
        let shift = input.modifiers.shift;
        let alt = input.modifiers.alt;
        resolve_shortcut(ShortcutInput {
            text_editing,
            ctrl,
            shift,
            alt,
            n: input.key_pressed(Key::N),
            o: input.key_pressed(Key::O),
            s: input.key_pressed(Key::S),
            z: input.key_pressed(Key::Z),
            y: input.key_pressed(Key::Y),
            c: input.key_pressed(Key::C),
            x: input.key_pressed(Key::X),
            v: input.key_pressed(Key::V),
        })
    });
    command.filter(|command| availability.is_enabled(*command))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ShortcutInput {
    text_editing: bool,
    ctrl: bool,
    shift: bool,
    alt: bool,
    n: bool,
    o: bool,
    s: bool,
    z: bool,
    y: bool,
    c: bool,
    x: bool,
    v: bool,
}

fn resolve_shortcut(input: ShortcutInput) -> Option<AppCommand> {
    if input.text_editing || !input.ctrl || input.alt {
        return None;
    }
    if input.n && !input.shift {
        Some(AppCommand::New)
    } else if input.o && !input.shift {
        Some(AppCommand::Open)
    } else if input.s {
        Some(if input.shift {
            AppCommand::SaveAs
        } else {
            AppCommand::Save
        })
    } else if input.z {
        Some(if input.shift {
            AppCommand::Redo
        } else {
            AppCommand::Undo
        })
    } else if input.y && !input.shift {
        Some(AppCommand::Redo)
    } else if input.c && !input.shift {
        Some(AppCommand::Copy)
    } else if input.x && !input.shift {
        Some(AppCommand::Cut)
    } else if input.v {
        Some(if input.shift {
            AppCommand::PasteInPlace
        } else {
            AppCommand::Paste
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_title_marks_unsaved_changes() {
        assert_eq!(format_project_title("Untitled", false), "Untitled");
        assert_eq!(format_project_title("House", true), "House *");
        assert_eq!(format_project_title("  ", true), "Untitled *");
    }

    #[test]
    fn shortcuts_share_commands_and_respect_text_focus() {
        assert_eq!(
            resolve_shortcut(ShortcutInput {
                ctrl: true,
                n: true,
                ..Default::default()
            }),
            Some(AppCommand::New)
        );
        assert_eq!(
            resolve_shortcut(ShortcutInput {
                ctrl: true,
                shift: true,
                s: true,
                ..Default::default()
            }),
            Some(AppCommand::SaveAs)
        );
        assert_eq!(
            resolve_shortcut(ShortcutInput {
                text_editing: true,
                ctrl: true,
                z: true,
                ..Default::default()
            }),
            None
        );
    }

    #[test]
    fn availability_is_explicit_and_disabled_by_default() {
        let mut availability = CommandAvailability::default();
        assert!(!availability.is_enabled(AppCommand::Open));
        availability.enable(AppCommand::New, true);
        assert!(availability.is_enabled(AppCommand::New));
        assert!(!availability.is_enabled(AppCommand::Save));
    }

    #[test]
    fn menu_layout_renders_at_common_scale_factors() {
        for scale in [1.0, 1.5, 2.0] {
            let context = egui::Context::default();
            context.set_pixels_per_point(scale);
            let mut availability = CommandAvailability::default();
            availability.enable(AppCommand::New, true);
            let output = context.run(egui::RawInput::default(), |context| {
                let mut toolbar_layout = ToolbarLayout::default();
                show_application_menu(
                    context,
                    "Untitled",
                    true,
                    &availability,
                    &mut toolbar_layout,
                );
            });
            assert!(!output.shapes.is_empty());
        }
    }
}
