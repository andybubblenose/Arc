use egui::{Color32, RichText};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperationProgress {
    pub label: String,
    pub fraction: f32,
    pub cancellable: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusBarContent {
    pub active_tool: String,
    pub hint: String,
    pub measurement: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatusBarResult {
    pub cancel_requested: bool,
}

pub fn show_status_bar(
    context: &egui::Context,
    content: &StatusBarContent,
    progress: Option<&OperationProgress>,
) -> StatusBarResult {
    let mut result = StatusBarResult::default();
    egui::TopBottomPanel::bottom("application-status-bar")
        .exact_height(30.0)
        .show(context, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(RichText::new(&content.active_tool).strong());
                ui.separator();
                if let Some(error) = &content.error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                } else {
                    ui.label(&content.hint);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::Frame::new()
                        .fill(Color32::from_gray(248))
                        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                        .inner_margin(egui::Margin::symmetric(8, 2))
                        .show(ui, |ui| {
                            ui.set_min_width(104.0);
                            ui.label(content.measurement.as_deref().unwrap_or("—"));
                        });
                    ui.label("Measurements");
                    if let Some(progress) = progress {
                        if progress.cancellable && ui.small_button("Cancel").clicked() {
                            result.cancel_requested = true;
                        }
                        ui.add(
                            egui::ProgressBar::new(progress.fraction.clamp(0.0, 1.0))
                                .desired_width(120.0)
                                .text(&progress.label),
                        );
                    }
                });
            });
        });
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_bar_renders_hints_measurements_errors_and_progress() {
        for scale in [1.0, 1.5, 2.0] {
            let context = egui::Context::default();
            context.set_pixels_per_point(scale);
            let output = context.run(egui::RawInput::default(), |context| {
                show_status_bar(
                    context,
                    &StatusBarContent {
                        active_tool: "Tape Measure".into(),
                        hint: "Select two vertices".into(),
                        measurement: Some("0.500 m".into()),
                        error: None,
                    },
                    Some(&OperationProgress {
                        label: "Importing".into(),
                        fraction: 0.5,
                        cancellable: true,
                    }),
                );
            });
            assert!(!output.shapes.is_empty());
        }

        let context = egui::Context::default();
        let output = context.run(egui::RawInput::default(), |context| {
            show_status_bar(
                context,
                &StatusBarContent {
                    active_tool: "Navigation".into(),
                    error: Some("Import failed".into()),
                    ..Default::default()
                },
                None,
            );
        });
        assert!(!output.shapes.is_empty());
    }
}
