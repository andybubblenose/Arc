use glam::DVec3;

use crate::{
    DocumentVertexSnapService, PreviewPrimitive, SnapCandidate, SnapRequest, Tool,
    ToolAvailability, ToolContext, ToolDescriptor, ToolError, ToolEvent, ToolId, ToolKey,
    ToolRegistry, ToolRegistryError, ToolResponse, ToolShortcut,
};

pub const TAPE_MEASURE_ID: &str = "measure.tape";
const SNAP_RADIUS_LOGICAL_PX: f32 = 10.0;
const ACTIVE_COLOR: [f32; 4] = [0.0, 0.45, 0.95, 1.0];
const HOVER_COLOR: [f32; 4] = [0.95, 0.25, 0.05, 1.0];

pub fn register_tape_measure(registry: &mut ToolRegistry) -> Result<ToolId, ToolRegistryError> {
    let id = ToolId::new(TAPE_MEASURE_ID)?;
    registry.register(
        ToolDescriptor::new(
            id.clone(),
            "Tape Measure",
            "Measure",
            "tape-measure",
            "Select two vertices to measure their distance",
            Some(ToolShortcut {
                key: "M".into(),
                control: false,
                shift: false,
                alt: false,
            }),
            ToolAvailability::RequiresDocumentObjects,
        )?,
        || Box::<TapeMeasure>::default(),
    )?;
    Ok(id)
}

#[derive(Debug, Default)]
pub struct TapeMeasure {
    first: Option<SnapCandidate>,
    second: Option<SnapCandidate>,
    hover: Option<SnapCandidate>,
}

impl TapeMeasure {
    fn revalidate(&mut self, context: &ToolContext<'_>) {
        self.first = self.first.and_then(|candidate| {
            DocumentVertexSnapService::resolve_candidate(candidate, context.document)
        });
        self.second = self.second.and_then(|candidate| {
            DocumentVertexSnapService::resolve_candidate(candidate, context.document)
        });
        self.hover = self.hover.and_then(|candidate| {
            DocumentVertexSnapService::resolve_candidate(candidate, context.document)
        });
    }

    fn reset(&mut self, context: &mut ToolContext<'_>) {
        self.first = None;
        self.second = None;
        self.hover = None;
        context.preview.clear();
    }

    fn snap(
        &self,
        screen: glam::DVec2,
        ray: crate::ViewportRay,
        view: crate::SnapView,
        include_occluded: bool,
        context: &ToolContext<'_>,
    ) -> Option<SnapCandidate> {
        context.snapping.snap_vertex(
            &SnapRequest {
                screen,
                ray,
                view,
                radius_logical_px: SNAP_RADIUS_LOGICAL_PX,
                include_occluded,
            },
            context.document,
        )
    }

    fn rebuild_preview(&self, context: &mut ToolContext<'_>) {
        context.preview.clear();
        if let Some(first) = self.first {
            point(context, first.world_position, ACTIVE_COLOR, 8.0);
        }
        if let Some(second) = self.second {
            point(context, second.world_position, ACTIVE_COLOR, 8.0);
        }
        if let Some(hover) = self.hover
            && self.second.is_none()
        {
            point(context, hover.world_position, HOVER_COLOR, 10.0);
        }

        let end = self.second.or(self.hover).filter(|_| self.first.is_some());
        if let (Some(first), Some(end)) = (self.first, end) {
            context.preview.push(PreviewPrimitive::Segment {
                start: first.world_position,
                end: end.world_position,
                color: ACTIVE_COLOR,
                width_logical_px: 2.0,
            });
            context.preview.push(PreviewPrimitive::Label {
                position: (first.world_position + end.world_position) * 0.5,
                text: format_distance(
                    first.world_position.distance(end.world_position),
                    context.document.settings().display.decimal_places,
                ),
                color: ACTIVE_COLOR,
            });
        }
    }

    fn pointer(
        &mut self,
        pressed: bool,
        screen: glam::DVec2,
        ray: crate::ViewportRay,
        view: crate::SnapView,
        include_occluded: bool,
        context: &mut ToolContext<'_>,
    ) -> ToolResponse {
        let candidate = self.snap(screen, ray, view, include_occluded, context);
        self.hover = candidate;
        if pressed && let Some(candidate) = candidate {
            if self.first.is_none() || self.second.is_some() {
                self.first = Some(candidate);
                self.second = None;
            } else {
                self.second = Some(candidate);
            }
        }
        self.rebuild_preview(context);
        ToolResponse::Consumed
    }
}

impl Tool for TapeMeasure {
    fn handle_event(
        &mut self,
        event: ToolEvent,
        context: &mut ToolContext<'_>,
    ) -> Result<ToolResponse, ToolError> {
        self.revalidate(context);
        let response = match event {
            ToolEvent::PointerMoved {
                screen,
                ray,
                view,
                include_occluded,
                ..
            } => self.pointer(false, screen, ray, view, include_occluded, context),
            ToolEvent::PrimaryPressed {
                screen,
                ray,
                view,
                include_occluded,
                ..
            } => self.pointer(true, screen, ray, view, include_occluded, context),
            ToolEvent::KeyPressed {
                key: ToolKey::Escape,
                ..
            }
            | ToolEvent::FocusLost => {
                self.reset(context);
                ToolResponse::Consumed
            }
            ToolEvent::PrimaryReleased { .. } | ToolEvent::KeyPressed { .. } => {
                ToolResponse::Ignored
            }
        };
        Ok(response)
    }

    fn suspend_for_navigation(&mut self, context: &mut ToolContext<'_>) -> Result<(), ToolError> {
        self.hover = None;
        self.rebuild_preview(context);
        Ok(())
    }

    fn cancel(&mut self, context: &mut ToolContext<'_>) -> Result<(), ToolError> {
        self.reset(context);
        Ok(())
    }
}

fn point(context: &mut ToolContext<'_>, position: DVec3, color: [f32; 4], size: f32) {
    context.preview.push(PreviewPrimitive::Point {
        position,
        color,
        size_logical_px: size,
    });
}

fn format_distance(distance_m: f64, decimal_places: u8) -> String {
    format!("{:.*} m", usize::from(decimal_places), distance_m)
}

#[cfg(test)]
mod tests {
    use arc_document::{Document, MeshGeometry, Transform};
    use glam::{DMat4, DVec2};

    use crate::{
        CommandQueue, DocumentVertexSnapService, InputModifiers, PreviewOverlay, SelectionState,
        SnapView, ToolController, ToolRegistry, ViewportRay,
    };

    use super::*;

    fn fixture() -> (Document, SnapView) {
        let mut document = Document::default();
        let mesh = MeshGeometry::new(
            vec![DVec3::ZERO, DVec3::new(0.5, 0.0, 0.0), DVec3::Y],
            vec![0, 1, 2],
            None,
        )
        .unwrap();
        document
            .insert_mesh("Fixture", mesh, Transform::IDENTITY, None)
            .unwrap();
        let view = SnapView {
            world_to_clip: DMat4::orthographic_rh(-1.0, 1.0, -1.0, 1.0, 0.1, 10.0)
                * DMat4::look_at_rh(DVec3::new(0.0, -2.0, 1.0), DVec3::ZERO, DVec3::Z),
            viewport_size: DVec2::splat(800.0),
        };
        (document, view)
    }

    fn screen(position: DVec3, view: SnapView) -> DVec2 {
        let ndc = view.world_to_clip.project_point3(position);
        DVec2::new(
            (ndc.x + 1.0) * 0.5 * view.viewport_size.x,
            (1.0 - ndc.y) * 0.5 * view.viewport_size.y,
        )
    }

    fn event(position: DVec3, view: SnapView) -> ToolEvent {
        let screen = screen(position, view);
        ToolEvent::PrimaryPressed {
            screen,
            ray: ViewportRay {
                origin: DVec3::new(position.x, -2.0, 1.0),
                direction: DVec3::Y,
            },
            view,
            include_occluded: false,
            modifiers: InputModifiers::default(),
        }
    }

    #[test]
    fn measures_half_meter_and_survives_temporary_navigation() {
        let (document, view) = fixture();
        let snapping = DocumentVertexSnapService;
        let selection = SelectionState::default();
        let mut preview = PreviewOverlay::default();
        let mut commands = CommandQueue::default();
        let mut context = ToolContext {
            document: &document,
            selection: &selection,
            snapping: &snapping,
            preview: &mut preview,
            commands: &mut commands,
        };
        let mut registry = ToolRegistry::default();
        let id = register_tape_measure(&mut registry).unwrap();
        let mut controller = ToolController::default();
        controller.activate(&id, &registry, &mut context).unwrap();
        controller
            .handle_event(event(DVec3::ZERO, view), &mut context)
            .unwrap();
        controller.begin_navigation(&mut context).unwrap();
        controller.end_navigation(&mut context).unwrap();
        controller
            .handle_event(event(DVec3::new(0.5, 0.0, 0.0), view), &mut context)
            .unwrap();

        assert!(context.preview.primitives().iter().any(|primitive| {
            matches!(primitive, PreviewPrimitive::Label { text, .. } if text == "0.500 m")
        }));
        assert!(context.preview.primitives().iter().any(|primitive| {
            matches!(primitive, PreviewPrimitive::Segment { start, end, .. }
                if start.distance(*end) == 0.5)
        }));
        assert_eq!(controller.active_id(), Some(&id));
        assert!(commands.is_empty());
    }

    #[test]
    fn escape_clears_measurement_without_document_change() {
        let (document, view) = fixture();
        let revision = document.revision();
        let snapping = DocumentVertexSnapService;
        let selection = SelectionState::default();
        let mut preview = PreviewOverlay::default();
        let mut commands = CommandQueue::default();
        let mut context = ToolContext {
            document: &document,
            selection: &selection,
            snapping: &snapping,
            preview: &mut preview,
            commands: &mut commands,
        };
        let mut tool = TapeMeasure::default();
        tool.handle_event(event(DVec3::ZERO, view), &mut context)
            .unwrap();
        tool.handle_event(
            ToolEvent::KeyPressed {
                key: ToolKey::Escape,
                modifiers: InputModifiers::default(),
            },
            &mut context,
        )
        .unwrap();

        assert!(context.preview.is_empty());
        assert_eq!(document.revision(), revision);
        assert!(commands.is_empty());
    }

    #[test]
    fn distance_format_covers_cube_diagonal_and_zero() {
        assert_eq!(format_distance(0.0, 3), "0.000 m");
        assert_eq!(format_distance(0.75_f64.sqrt(), 3), "0.866 m");
    }
}
