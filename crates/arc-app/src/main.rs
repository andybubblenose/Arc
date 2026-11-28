use arc_scene::Scene;
use arc_viewport::{
    camera::{Camera, StandardView},
    navigation::{Buttons, CameraAction, NavigationTool, SketchUpProfile},
    renderer::{ViewportRenderer, VisualStyle},
};
use eframe::egui::{self, Color32, Key, PointerButton, RichText};
use glam::DVec2;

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
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals = egui::Visuals::light();
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
        cc.egui_ctx.set_style(style);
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
                self.fit();
            }
            Err(e) => self.error = Some(e.to_string()),
        }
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
            }
            return;
        }
        if !has_text_focus {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                if let Some(gesture) = self.gesture.take() {
                    self.camera = gesture.before;
                }
                self.tool = NavigationTool::None;
            }
            if ctx.input(|i| i.key_pressed(Key::Z) && i.modifiers.shift) {
                self.fit();
            } else if ctx.input(|i| i.key_pressed(Key::Z)) {
                self.tool = NavigationTool::Zoom;
            }
            if ctx.input(|i| i.key_pressed(Key::O)) {
                self.tool = NavigationTool::Orbit;
            }
            if ctx.input(|i| i.key_pressed(Key::H)) {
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
        }
        if let Some(gesture) = &mut self.gesture {
            if !ctx.input(|i| i.pointer.button_down(gesture.button)) {
                self.gesture = None;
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
        }
    }
}
impl eframe::App for ArcApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("ARC")
                        .size(24.0)
                        .strong()
                        .color(Color32::from_rgb(30, 61, 69)),
                );
                ui.separator();
                ui.label("Design workspace");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.toggle_value(&mut self.show_help, "Navigation help");
                    ui.label(
                        RichText::new("EARLY PREVIEW  /  0.1")
                            .small()
                            .color(Color32::GRAY),
                    );
                });
            });
            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                for (tool, label) in [
                    (NavigationTool::Orbit, "Orbit  O"),
                    (NavigationTool::Pan, "Pan  H"),
                    (NavigationTool::Zoom, "Zoom  Z"),
                ] {
                    if ui.selectable_label(self.tool == tool, label).clicked() {
                        self.tool = tool;
                    }
                }
                if ui.button("Fit All").on_hover_text("Shift+Z").clicked() {
                    self.fit();
                }
                let mut requested_view = None;
                ui.menu_button("Views", |ui| {
                    for view in StandardView::ALL {
                        if ui.button(view.label()).clicked() {
                            requested_view = Some(view);
                            ui.close();
                        }
                    }
                });
                if let Some(view) = requested_view {
                    self.standard_view(view);
                }
                ui.separator();
                ui.add_enabled_ui(!self.camera.orthographic, |ui| {
                    ui.label("Focal Length");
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
                ui.checkbox(&mut self.camera.orthographic, "Orthographic");
                ui.checkbox(&mut self.show_grid, "Grid");
                egui::ComboBox::from_id_salt("visual-style")
                    .selected_text(self.visual_style.label())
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
            });
            ui.add_space(4.0);
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Meters");
                ui.separator();
                ui.label("Z up");
                ui.separator();
                ui.label(self.visual_style.label());
                ui.separator();
                ui.label(format!(
                    "{} vertices · {} triangles",
                    self.scene.source_shape().vertices().len(),
                    self.scene.triangles.len() / 3
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("MMB Orbit   ·   Shift+MMB Pan   ·   Wheel Zoom");
                });
            });
        });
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
                    ui.label("This preview contains camera navigation and two test scenes.");
                    ui.label("Model editing, measurement and file exchange follow later.");
                });
        }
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
