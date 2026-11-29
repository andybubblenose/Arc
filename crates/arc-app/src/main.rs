use arc_document::CommandHistory;
use arc_scene::Scene;
use arc_tools::{
    CommandQueue, DocumentVertexSnapService, InputModifiers, InputRouter, InputTarget,
    PreviewOverlay, PreviewPrimitive, SelectionState, SnapView, ToolContext, ToolController,
    ToolEvent, ToolId, ToolKey, ToolRegistry, ViewportRay, register_tape_measure,
};
use arc_ui::{
    AppCommand, CommandAvailability, PanelCatalogItem, PanelEditorState, PanelId, PanelLayout,
    PanelSide, StatusBarContent, ToolCatalogItem, ToolbarEditorState, ToolbarLayout,
    format_project_title, icon_button, install_arc_ui, keyboard_command, show_application_menu,
    show_panel_editor, show_panels, show_status_bar, show_toolbar_editor, show_toolbars, tool_icon,
};
use arc_viewport::{
    camera::{Camera, StandardView},
    navigation::{Buttons, CameraAction, NavigationTool, SketchUpProfile},
    renderer::{ViewportRenderer, VisualStyle},
};
use eframe::egui::{self, Color32, Key, PointerButton, RichText};
use glam::{DVec2, DVec3};

const TOOLBAR_LAYOUT_STORAGE_KEY: &str = "arc.toolbar-layout.v1";
const PANEL_LAYOUT_STORAGE_KEY: &str = "arc.panel-layout.v1";

#[derive(Clone, Copy, PartialEq)]
enum Demo {
    Cube,
    Nurbs,
}
struct Gesture {
    button: PointerButton,
    last_action: CameraAction,
    before: Camera,
}
struct ArcApp {
    scene: Scene,
    renderer: ViewportRenderer,
    camera: Camera,
    profile: SketchUpProfile,
    tool: NavigationTool,
    gesture: Option<Gesture>,
    demo: Demo,
    show_grid: bool,
    visual_style: VisualStyle,
    show_help: bool,
    viewport_size: DVec2,
    first_frame: bool,
    error: Option<String>,
    tool_registry: ToolRegistry,
    tool_controller: ToolController,
    tape_measure_id: ToolId,
    selection: SelectionState,
    preview: PreviewOverlay,
    command_queue: CommandQueue,
    command_history: CommandHistory,
    snapping: DocumentVertexSnapService,
    project_name: String,
    project_dirty: bool,
    show_about: bool,
    toolbar_layout: ToolbarLayout,
    toolbar_editor: ToolbarEditorState,
    panel_layout: PanelLayout,
    panel_editor: PanelEditorState,
}
impl ArcApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let scene = Scene::cube()?;
        let state = cc
            .wgpu_render_state
            .clone()
            .ok_or("wgpu render state unavailable")?;
        eprintln!(
            "Arc: OCCT {}, GPU {} ({:?})",
            arc_geometry::kernel_version(),
            state.adapter.get_info().name,
            state.adapter.get_info().backend
        );
        let renderer = ViewportRenderer::new(state, &scene);
        install_arc_ui(&cc.egui_ctx);
        let mut tool_registry = ToolRegistry::default();
        let tape_measure_id = register_tape_measure(&mut tool_registry)?;
        let toolbar_layout = load_toolbar_layout(cc.storage);
        let panel_catalog = Self::panel_catalog();
        let panel_layout = load_panel_layout(cc.storage, &panel_catalog);
        Ok(Self {
            scene,
            renderer,
            camera: Camera::default(),
            profile: SketchUpProfile,
            tool: NavigationTool::None,
            gesture: None,
            demo: Demo::Cube,
            show_grid: true,
            visual_style: VisualStyle::Shading,
            show_help: false,
            viewport_size: DVec2::new(1200.0, 700.0),
            first_frame: true,
            error: None,
            tool_registry,
            tool_controller: ToolController::default(),
            tape_measure_id,
            selection: SelectionState::default(),
            preview: PreviewOverlay::default(),
            command_queue: CommandQueue::default(),
            command_history: CommandHistory::default(),
            snapping: DocumentVertexSnapService,
            project_name: "Untitled".into(),
            project_dirty: false,
            show_about: false,
            toolbar_layout,
            toolbar_editor: ToolbarEditorState::default(),
            panel_layout,
            panel_editor: PanelEditorState::default(),
        })
    }
    fn fit(&mut self) {
        self.camera.fit(
            self.scene.bounds,
            self.viewport_size.x / self.viewport_size.y,
        );
    }
    fn standard_view(&mut self, view: StandardView) {
        self.camera.set_standard_view(
            view,
            self.scene.bounds,
            self.viewport_size.x / self.viewport_size.y,
        );
    }
    fn switch_demo(&mut self, demo: Demo) {
        self.cancel_active_tool();
        let result = match demo {
            Demo::Cube => Scene::cube(),
            Demo::Nurbs => Scene::nurbs_patch(),
        };
        match result {
            Ok(scene) => {
                self.scene = scene;
                self.demo = demo;
                self.renderer.set_scene(&self.scene);
                self.gesture = None;
                self.selection.clear();
                self.command_queue.drain().for_each(drop);
                self.command_history.clear();
                self.project_dirty = true;
                self.fit();
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn new_project(&mut self) {
        self.switch_demo(Demo::Cube);
        if self.demo == Demo::Cube {
            self.project_name = "Untitled".into();
            self.project_dirty = false;
        }
    }

    fn command_availability(&self) -> CommandAvailability {
        let mut availability = CommandAvailability::default();
        availability.enable(AppCommand::New, true);
        availability.enable(AppCommand::EditToolbars, true);
        availability.enable(AppCommand::EditPanels, true);
        availability.enable(AppCommand::NavigationHelp, true);
        availability.enable(AppCommand::About, true);
        availability
    }

    fn dispatch_app_command(&mut self, command: AppCommand) {
        match command {
            AppCommand::New => self.new_project(),
            AppCommand::NavigationHelp => self.show_help = true,
            AppCommand::About => self.show_about = true,
            AppCommand::EditToolbars => self.toolbar_editor.open = true,
            AppCommand::EditPanels => self.panel_editor.open = true,
            AppCommand::Open
            | AppCommand::Save
            | AppCommand::SaveAs
            | AppCommand::Import
            | AppCommand::Export
            | AppCommand::Undo
            | AppCommand::Redo
            | AppCommand::Copy
            | AppCommand::Cut
            | AppCommand::Paste
            | AppCommand::PasteInPlace
            | AppCommand::Preferences => {
                debug_assert!(false, "disabled application command was dispatched");
            }
        }
    }

    fn panel_catalog() -> Vec<PanelCatalogItem> {
        vec![
            PanelCatalogItem {
                id: PanelId::new("model").expect("static panel ID is valid"),
                title: "Model".into(),
                default_side: PanelSide::Left,
            },
            PanelCatalogItem {
                id: PanelId::new("entity-info").expect("static panel ID is valid"),
                title: "Entity Info".into(),
                default_side: PanelSide::Right,
            },
        ]
    }

    fn tool_catalog(&self) -> Vec<ToolCatalogItem> {
        self.tool_registry
            .descriptors()
            .map(|descriptor| ToolCatalogItem {
                id: descriptor.id().as_str().to_owned(),
                label: descriptor.label().to_owned(),
                category: descriptor.category().to_owned(),
                icon: descriptor.icon().to_owned(),
                shortcut: descriptor.shortcut().map(|shortcut| {
                    let mut value = String::new();
                    if shortcut.control {
                        value.push_str("Ctrl+");
                    }
                    if shortcut.shift {
                        value.push_str("Shift+");
                    }
                    if shortcut.alt {
                        value.push_str("Alt+");
                    }
                    value.push_str(&shortcut.key);
                    value
                }),
            })
            .collect()
    }

    fn status_bar_content(&self) -> StatusBarContent {
        let (active_tool, hint) = self
            .tool_controller
            .active_id()
            .and_then(|id| self.tool_registry.descriptor(id))
            .map_or_else(
                || {
                    (
                        "Navigation".to_owned(),
                        "MMB Orbit · Shift+MMB Pan · Wheel Zoom".to_owned(),
                    )
                },
                |descriptor| {
                    (
                        descriptor.label().to_owned(),
                        format!("{} · Esc Cancel", descriptor.hint()),
                    )
                },
            );
        let measurement = self
            .preview
            .primitives()
            .iter()
            .rev()
            .find_map(|primitive| match primitive {
                PreviewPrimitive::Label { text, .. } => Some(text.clone()),
                PreviewPrimitive::Point { .. } | PreviewPrimitive::Segment { .. } => None,
            });
        StatusBarContent {
            active_tool,
            hint,
            measurement,
            error: self.error.clone(),
        }
    }

    fn activate_tool(&mut self, id: ToolId) {
        let mut context = ToolContext {
            document: &self.scene.document,
            selection: &self.selection,
            snapping: &self.snapping,
            preview: &mut self.preview,
            commands: &mut self.command_queue,
        };
        if let Err(error) = self
            .tool_controller
            .activate(&id, &self.tool_registry, &mut context)
        {
            self.error = Some(error.to_string());
        } else {
            self.tool = NavigationTool::None;
        }
    }

    fn dispatch_tool_event(&mut self, event: ToolEvent) {
        let mut context = ToolContext {
            document: &self.scene.document,
            selection: &self.selection,
            snapping: &self.snapping,
            preview: &mut self.preview,
            commands: &mut self.command_queue,
        };
        if let Err(error) = self.tool_controller.handle_event(event, &mut context) {
            self.error = Some(error.to_string());
        }
        self.apply_tool_commands();
    }

    fn apply_tool_commands(&mut self) {
        for command in self.command_queue.drain() {
            if let Err(error) = self
                .command_history
                .execute_boxed(command, &mut self.scene.document)
            {
                self.error = Some(error.to_string());
                break;
            }
        }
    }

    fn begin_tool_navigation(&mut self) {
        let mut context = ToolContext {
            document: &self.scene.document,
            selection: &self.selection,
            snapping: &self.snapping,
            preview: &mut self.preview,
            commands: &mut self.command_queue,
        };
        if let Err(error) = self.tool_controller.begin_navigation(&mut context) {
            self.error = Some(error.to_string());
        }
    }

    fn end_tool_navigation(&mut self) {
        let mut context = ToolContext {
            document: &self.scene.document,
            selection: &self.selection,
            snapping: &self.snapping,
            preview: &mut self.preview,
            commands: &mut self.command_queue,
        };
        if let Err(error) = self.tool_controller.end_navigation(&mut context) {
            self.error = Some(error.to_string());
        }
    }

    fn cancel_active_tool(&mut self) {
        let mut context = ToolContext {
            document: &self.scene.document,
            selection: &self.selection,
            snapping: &self.snapping,
            preview: &mut self.preview,
            commands: &mut self.command_queue,
        };
        if let Err(error) = self.tool_controller.cancel_active(&mut context) {
            self.error = Some(error.to_string());
        }
    }

    fn snap_view(&self) -> SnapView {
        SnapView {
            world_to_clip: self.camera.matrix(
                self.viewport_size.x / self.viewport_size.y,
                self.scene.bounds,
            ),
            viewport_size: self.viewport_size,
        }
    }

    fn pointer_tool_event(
        &self,
        screen: DVec2,
        primary_pressed: bool,
        modifiers: InputModifiers,
    ) -> ToolEvent {
        let (origin, direction) = self
            .camera
            .ray(screen, self.viewport_size, self.scene.bounds);
        let ray = ViewportRay { origin, direction };
        let view = self.snap_view();
        let include_occluded = self.visual_style == VisualStyle::Wireframe;
        if primary_pressed {
            ToolEvent::PrimaryPressed {
                screen,
                ray,
                view,
                include_occluded,
                modifiers,
            }
        } else {
            ToolEvent::PointerMoved {
                screen,
                ray,
                view,
                include_occluded,
                modifiers,
            }
        }
    }

    fn paint_tool_preview(&self, ui: &egui::Ui, rect: egui::Rect) {
        for primitive in self.preview.primitives() {
            match primitive {
                PreviewPrimitive::Point {
                    position,
                    color,
                    size_logical_px,
                } => {
                    if let Some(point) = self.project_to_screen(*position, rect) {
                        let color = preview_color(*color);
                        ui.painter()
                            .circle_filled(point, *size_logical_px * 0.5, color);
                        ui.painter().circle_stroke(
                            point,
                            *size_logical_px * 0.5 + 1.0,
                            egui::Stroke::new(1.0_f32, Color32::WHITE),
                        );
                    }
                }
                PreviewPrimitive::Segment {
                    start,
                    end,
                    color,
                    width_logical_px,
                } => {
                    if let (Some(start), Some(end)) = (
                        self.project_to_screen(*start, rect),
                        self.project_to_screen(*end, rect),
                    ) {
                        ui.painter().line_segment(
                            [start, end],
                            egui::Stroke::new(*width_logical_px, preview_color(*color)),
                        );
                    }
                }
                PreviewPrimitive::Label {
                    position,
                    text,
                    color,
                } => {
                    if let Some(point) = self.project_to_screen(*position, rect) {
                        let point = point + egui::vec2(8.0, -8.0);
                        let galley = ui.painter().layout_no_wrap(
                            text.clone(),
                            egui::FontId::proportional(13.0),
                            preview_color(*color),
                        );
                        let background = egui::Rect::from_min_size(
                            point - egui::vec2(4.0, 3.0),
                            galley.size() + egui::vec2(8.0, 6.0),
                        );
                        ui.painter()
                            .rect_filled(background, 3.0, Color32::from_white_alpha(235));
                        ui.painter().galley(point, galley, preview_color(*color));
                    }
                }
            }
        }
    }

    fn project_to_screen(&self, position: DVec3, rect: egui::Rect) -> Option<egui::Pos2> {
        let ndc = self.snap_view().world_to_clip.project_point3(position);
        if !ndc.is_finite() || !(0.0..=1.0).contains(&ndc.z) {
            return None;
        }
        Some(egui::pos2(
            rect.left() + ((ndc.x + 1.0) * 0.5 * f64::from(rect.width())) as f32,
            rect.top() + ((1.0 - ndc.y) * 0.5 * f64::from(rect.height())) as f32,
        ))
    }

    fn input(&mut self, ctx: &egui::Context, response: &egui::Response) {
        let rect = response.rect;
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let hovered = pointer.is_some_and(|p| rect.contains(p)) && !ctx.is_pointer_over_area();
        // CentralPanel is not an overlay area; response.hovered also accounts for windows above it.
        let hovered = hovered || response.hovered();
        let has_text_focus = ctx.wants_keyboard_input();
        if !ctx.input(|i| i.focused) {
            if let Some(gesture) = self.gesture.take() {
                self.camera = gesture.before;
                self.end_tool_navigation();
            }
            self.dispatch_tool_event(ToolEvent::FocusLost);
            return;
        }
        if !has_text_focus {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                if let Some(gesture) = self.gesture.take() {
                    self.camera = gesture.before;
                    self.end_tool_navigation();
                }
                self.tool = NavigationTool::None;
                self.dispatch_tool_event(ToolEvent::KeyPressed {
                    key: ToolKey::Escape,
                    modifiers: InputModifiers::default(),
                });
            }
            if ctx.input(|i| i.key_pressed(Key::M) && i.modifiers.is_none()) {
                self.activate_tool(self.tape_measure_id.clone());
            }
            if ctx.input(|i| i.key_pressed(Key::Z) && i.modifiers.shift) {
                self.fit();
            } else if ctx.input(|i| i.key_pressed(Key::Z)) {
                self.cancel_active_tool();
                self.tool = NavigationTool::Zoom;
            }
            if ctx.input(|i| i.key_pressed(Key::O)) {
                self.cancel_active_tool();
                self.tool = NavigationTool::Orbit;
            }
            if ctx.input(|i| i.key_pressed(Key::H)) {
                self.cancel_active_tool();
                self.tool = NavigationTool::Pan;
            }
        }
        let buttons = ctx.input(|i| Buttons {
            primary: i.pointer.primary_down(),
            middle: i.pointer.middle_down(),
            shift: i.modifiers.shift,
        });
        let action = self.profile.drag_action(buttons, self.tool);
        let clicked = ctx.input(|i| {
            i.pointer.button_pressed(PointerButton::Middle)
                || i.pointer.button_pressed(PointerButton::Primary)
        });
        if self.gesture.is_none()
            && hovered
            && clicked
            && let Some(action) = action
        {
            let before = self.camera.clone();
            let local = pointer
                .map(|p| DVec2::new((p.x - rect.left()) as f64, (p.y - rect.top()) as f64))
                .unwrap_or(self.viewport_size * 0.5);
            let (origin, direction) = self
                .camera
                .ray(local, self.viewport_size, self.scene.bounds);
            let pivot = self
                .scene
                .pick(origin, direction)
                .unwrap_or(self.camera.target);
            self.camera.begin_orbit(pivot);
            self.gesture = Some(Gesture {
                button: if buttons.middle {
                    PointerButton::Middle
                } else {
                    PointerButton::Primary
                },
                last_action: action,
                before,
            });
            self.begin_tool_navigation();
        }
        let mut navigation_ended = false;
        if let Some(gesture) = &mut self.gesture {
            if !ctx.input(|i| i.pointer.button_down(gesture.button)) {
                self.gesture = None;
                navigation_ended = true;
            } else if let Some(action) = action {
                let delta = ctx.input(|i| i.pointer.delta());
                let delta = DVec2::new(delta.x as f64, delta.y as f64);
                gesture.last_action = action;
                match action {
                    CameraAction::Orbit => self.camera.orbit(delta),
                    CameraAction::Pan => self.camera.pan(delta, self.viewport_size),
                    CameraAction::Zoom => self.camera.zoom(-delta.y * 4.0, self.camera.target),
                    CameraAction::FocalLength => {
                        if !self.camera.orthographic {
                            self.camera
                                .set_focal_length(self.camera.focal_mm * (delta.y * 0.01).exp());
                        }
                    }
                }
            }
        }
        if navigation_ended {
            self.end_tool_navigation();
        }
        if hovered && !has_text_focus {
            let scroll = ctx.input(|i| i.raw_scroll_delta.y as f64);
            if scroll != 0.0
                && let Some(pointer) = pointer
            {
                let local = DVec2::new(
                    (pointer.x - rect.left()) as f64,
                    (pointer.y - rect.top()) as f64,
                );
                let (origin, direction) =
                    self.camera
                        .ray(local, self.viewport_size, self.scene.bounds);
                let anchor = self
                    .scene
                    .pick(origin, direction)
                    .unwrap_or_else(|| self.camera.target_plane_anchor(origin, direction));
                self.camera.zoom(scroll, anchor);
            }
        }
        if self.gesture.is_some() {
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if let Some(pointer) = pointer {
            let target = InputRouter::pointer_target(
                !hovered || has_text_focus,
                false,
                self.tool_controller.active_id().is_some(),
            );
            if target == InputTarget::Tool {
                let local = DVec2::new(
                    (pointer.x - rect.left()) as f64,
                    (pointer.y - rect.top()) as f64,
                );
                let (primary_pressed, modifiers) = ctx.input(|input| {
                    (
                        input.pointer.button_pressed(PointerButton::Primary),
                        InputModifiers {
                            control: input.modifiers.ctrl,
                            shift: input.modifiers.shift,
                            alt: input.modifiers.alt,
                        },
                    )
                });
                let event = self.pointer_tool_event(local, primary_pressed, modifiers);
                self.dispatch_tool_event(event);
                ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
            }
        }
    }
}
impl eframe::App for ArcApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let availability = self.command_availability();
        let requested = show_application_menu(
            ctx,
            &self.project_name,
            self.project_dirty,
            &availability,
            &mut self.toolbar_layout,
        )
        .or_else(|| keyboard_command(ctx, &availability));
        if let Some(command) = requested {
            self.dispatch_app_command(command);
        }
        let project_title = format_project_title(&self.project_name, self.project_dirty);
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
            "Arc — {project_title}"
        )));

        let catalog = self.tool_catalog();
        let active_tool = self
            .tool_controller
            .active_id()
            .map(|id| id.as_str().to_owned());
        let toolbar_result = show_toolbars(
            ctx,
            &mut self.toolbar_layout,
            &catalog,
            active_tool.as_deref(),
        );
        if let Some(id) = toolbar_result.activate_tool {
            match ToolId::new(id) {
                Ok(id) => self.activate_tool(id),
                Err(error) => self.error = Some(error.to_string()),
            }
        }

        egui::TopBottomPanel::top("viewport-command-bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (tool, icon, tooltip) in [
                    (NavigationTool::Orbit, tool_icon("orbit"), "Orbit (O) · MMB"),
                    (NavigationTool::Pan, tool_icon("pan"), "Pan (H) · Shift+MMB"),
                    (NavigationTool::Zoom, tool_icon("zoom"), "Zoom (Z) · Wheel"),
                ] {
                    if icon_button(ui, icon, tooltip, self.tool == tool, 32.0)
                        .on_hover_text(tooltip)
                        .clicked()
                    {
                        self.cancel_active_tool();
                        self.tool = tool;
                    }
                }
                if icon_button(ui, tool_icon("fit-all"), "Fit All", false, 32.0)
                    .on_hover_text("Fit All (Shift+Z)")
                    .clicked()
                {
                    self.fit();
                }
                let mut requested_view = None;
                ui.menu_button(RichText::new(tool_icon("views")).size(18.0), |ui| {
                    for view in StandardView::ALL {
                        if ui.button(view.label()).clicked() {
                            requested_view = Some(view);
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text("Standard Views");
                if let Some(view) = requested_view {
                    self.standard_view(view);
                }
                ui.separator();
                ui.add_enabled_ui(!self.camera.orthographic, |ui| {
                    ui.label(RichText::new("Lens").small().color(Color32::DARK_GRAY));
                    let mut focal = self.camera.focal_mm;
                    if ui
                        .add(
                            egui::DragValue::new(&mut focal)
                                .range(5.0..=1000.0)
                                .speed(0.5)
                                .suffix(" mm"),
                        )
                        .changed()
                    {
                        self.camera.set_focal_length(focal);
                    }
                    ui.label(
                        RichText::new(format!("{:.1}°", self.camera.horizontal_fov().to_degrees()))
                            .small(),
                    );
                });
                ui.toggle_value(&mut self.camera.orthographic, "Orthographic")
                    .on_hover_text("Toggle perspective / orthographic projection");
                if icon_button(ui, tool_icon("grid"), "Grid", self.show_grid, 32.0)
                    .on_hover_text("Toggle Grid")
                    .clicked()
                {
                    self.show_grid = !self.show_grid;
                }
                egui::ComboBox::from_id_salt("visual-style")
                    .selected_text(format!(
                        "{}  {}",
                        tool_icon("visual-style"),
                        self.visual_style.label()
                    ))
                    .show_ui(ui, |ui| {
                        for style in VisualStyle::ALL {
                            ui.selectable_value(&mut self.visual_style, style, style.label());
                        }
                    });
                ui.separator();
                let mut demo = self.demo;
                egui::ComboBox::from_id_salt("demo")
                    .selected_text(match demo {
                        Demo::Cube => "Cube · 0.5 m",
                        Demo::Nurbs => "NURBS surface",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut demo, Demo::Cube, "Cube · 0.5 m");
                        ui.selectable_value(&mut demo, Demo::Nurbs, "NURBS surface");
                    });
                if demo != self.demo {
                    self.switch_demo(demo);
                }
                ui.separator();
                ui.label(
                    RichText::new("EARLY PREVIEW  /  0.1")
                        .small()
                        .color(Color32::GRAY),
                );
            });
            ui.add_space(4.0);
        });
        show_status_bar(ctx, &self.status_bar_content(), None);
        let panel_catalog = Self::panel_catalog();
        let panel_project = format_project_title(&self.project_name, self.project_dirty);
        let panel_demo = match self.demo {
            Demo::Cube => "Cube · 0.5 m",
            Demo::Nurbs => "NURBS surface",
        };
        let object_count = self.scene.document.objects().len();
        let triangle_count = self.scene.triangles.len() / 3;
        let edge_count = self.scene.edge_lines.len() / 2;
        let selected_count = self.selection.len();
        show_panels(
            ctx,
            &mut self.panel_layout,
            &panel_catalog,
            |ui, panel| match panel.as_str() {
                "model" => {
                    ui.heading("Model");
                    ui.label(panel_project.as_str());
                    ui.separator();
                    egui::Grid::new("model-panel-summary")
                        .num_columns(2)
                        .show(ui, |ui| {
                            ui.label("Scene");
                            ui.label(panel_demo);
                            ui.end_row();
                            ui.label("Objects");
                            ui.label(object_count.to_string());
                            ui.end_row();
                            ui.label("Triangles");
                            ui.label(triangle_count.to_string());
                            ui.end_row();
                            ui.label("Edges");
                            ui.label(edge_count.to_string());
                            ui.end_row();
                        });
                }
                "entity-info" => {
                    ui.heading("Entity Info");
                    if selected_count == 0 {
                        ui.label("No selection");
                        ui.label(
                            RichText::new("Select an object to inspect its properties.")
                                .small()
                                .color(Color32::GRAY),
                        );
                    } else {
                        ui.label(format!("Selected objects: {selected_count}"));
                    }
                }
                _ => {
                    ui.label("Panel is unavailable in this build.");
                }
            },
        );
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let size = ui.available_size().max(egui::vec2(1.0, 1.0));
                self.viewport_size = DVec2::new(size.x as f64, size.y as f64);
                if self.first_frame {
                    self.fit();
                    self.first_frame = false;
                    eprintln!(
                        "Arc viewport: {:.0}x{:.0} logical px, initial scene rendered",
                        size.x, size.y
                    );
                }
                let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
                self.input(ctx, &response);
                let scale = ctx.pixels_per_point();
                let id = self.renderer.render(
                    &self.camera,
                    &self.scene,
                    [
                        (size.x * scale).round() as u32,
                        (size.y * scale).round() as u32,
                    ],
                    self.visual_style,
                    self.show_grid,
                );
                ui.painter().image(
                    id,
                    rect,
                    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                ui.painter().text(
                    rect.left_top() + egui::vec2(20.0, 18.0),
                    egui::Align2::LEFT_TOP,
                    if self.camera.orthographic {
                        "ORTHOGRAPHIC"
                    } else {
                        "PERSPECTIVE"
                    },
                    egui::FontId::proportional(11.0),
                    Color32::from_gray(95),
                );
                self.paint_tool_preview(ui, rect);
            });
        if self.show_help {
            egui::Window::new("Navigation")
                .open(&mut self.show_help)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("Orbit: middle mouse button");
                    ui.label("Pan: Shift + middle mouse button");
                    ui.label("Zoom: scroll wheel toward pointer");
                    ui.label("O / H / Z: activate a navigation tool");
                    ui.label("Shift + Z: frame the complete model");
                    ui.label("Views: Top / Front / Right / Iso");
                    ui.label("Zoom tool + Shift-drag: change focal length");
                    ui.label("Esc: cancel gesture and leave active tool");
                    ui.separator();
                    ui.label("M: activate Tape Measure");
                    ui.label("Tape Measure: select two visible source vertices");
                    ui.label("Model editing and file exchange follow later.");
                });
        }
        if self.show_about {
            egui::Window::new("About Arc")
                .open(&mut self.show_about)
                .resizable(false)
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label(RichText::new("Arc").size(22.0).strong());
                    ui.label("Architectural and object design environment");
                    ui.label("Early preview 0.1 · Apache-2.0");
                });
        }
        show_toolbar_editor(ctx, &mut self.toolbar_layout, &mut self.toolbar_editor);
        show_panel_editor(
            ctx,
            &mut self.panel_layout,
            &mut self.panel_editor,
            &panel_catalog,
        );
        if let Some(error) = self.error.clone() {
            egui::Window::new("Geometry error")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label(error);
                    if ui.button("Close").clicked() {
                        self.error = None;
                    }
                });
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, TOOLBAR_LAYOUT_STORAGE_KEY, &self.toolbar_layout);
        eframe::set_value(storage, PANEL_LAYOUT_STORAGE_KEY, &self.panel_layout);
    }
}

fn load_toolbar_layout(storage: Option<&dyn eframe::Storage>) -> ToolbarLayout {
    let mut layout: ToolbarLayout = storage
        .and_then(|storage| eframe::get_value(storage, TOOLBAR_LAYOUT_STORAGE_KEY))
        .unwrap_or_default();
    layout.repair_after_restore();
    layout
}

fn load_panel_layout(
    storage: Option<&dyn eframe::Storage>,
    catalog: &[PanelCatalogItem],
) -> PanelLayout {
    let restored = storage.and_then(|storage| eframe::get_value(storage, PANEL_LAYOUT_STORAGE_KEY));
    let mut layout = restored.unwrap_or_else(|| {
        let mut layout = PanelLayout::default();
        layout.reset(catalog);
        layout
    });
    layout.repair_after_restore(catalog);
    layout
}

fn preview_color(color: [f32; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(
        (color[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (color[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (color[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        (color[3].clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([720.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Arc — Design workspace",
        options,
        Box::new(|cc| Ok(Box::new(ArcApp::new(cc)?))),
    )
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use arc_ui::{DockSide, ToolbarOptions, ToolbarPlacement};
    use eframe::Storage;

    #[derive(Default)]
    struct MemoryStorage(HashMap<String, String>);

    impl eframe::Storage for MemoryStorage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }

        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.to_owned(), value);
        }

        fn flush(&mut self) {}
    }

    #[test]
    fn toolbar_layout_round_trips_through_eframe_storage() {
        let mut expected = ToolbarLayout::default();
        let custom = expected.create("Modeling").unwrap();
        expected
            .set_placement(custom, ToolbarPlacement::Docked(DockSide::Left))
            .unwrap();
        expected.set_options(ToolbarOptions {
            show_tooltips: false,
            large_buttons: false,
        });
        let mut storage = MemoryStorage::default();
        eframe::set_value(&mut storage, TOOLBAR_LAYOUT_STORAGE_KEY, &expected);

        let restored = load_toolbar_layout(Some(&storage));
        let restored_custom = restored
            .toolbars()
            .find(|toolbar| toolbar.name() == "Modeling")
            .unwrap();
        assert_eq!(
            restored_custom.placement(),
            ToolbarPlacement::Docked(DockSide::Left)
        );
        assert_eq!(
            restored.options(),
            ToolbarOptions {
                show_tooltips: false,
                large_buttons: false,
            }
        );
    }

    #[test]
    fn invalid_persisted_toolbar_layout_falls_back_to_defaults() {
        let mut storage = MemoryStorage::default();
        storage.set_string(TOOLBAR_LAYOUT_STORAGE_KEY, "invalid RON".into());
        let restored = load_toolbar_layout(Some(&storage));
        assert_eq!(restored.toolbars().len(), 1);
        assert_eq!(restored.toolbars().next().unwrap().name(), "Tools");
    }

    #[test]
    fn panel_layout_round_trips_and_invalid_storage_uses_defaults() {
        let catalog = ArcApp::panel_catalog();
        let model = catalog
            .iter()
            .find(|panel| panel.id.as_str() == "model")
            .unwrap();
        let mut expected = PanelLayout::default();
        expected.reset(&catalog);
        expected.move_to(&model.id, PanelSide::Right);

        let mut storage = MemoryStorage::default();
        eframe::set_value(&mut storage, PANEL_LAYOUT_STORAGE_KEY, &expected);
        let restored = load_panel_layout(Some(&storage), &catalog);
        assert_eq!(restored.side_of(&model.id), Some(PanelSide::Right));

        storage.set_string(PANEL_LAYOUT_STORAGE_KEY, "invalid RON".into());
        let fallback = load_panel_layout(Some(&storage), &catalog);
        assert_eq!(fallback.side_of(&model.id), Some(PanelSide::Left));
    }
}
