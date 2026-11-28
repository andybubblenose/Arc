//! UI- and renderer-independent contracts for Arc tools.
//!
//! A tool reads immutable document/selection state, emits transient preview
//! primitives, and submits confirmed edits as reversible document commands.

use std::{
    collections::{BTreeSet, HashMap},
    fmt,
};

use arc_document::{Document, DocumentCommand, ObjectId};
use glam::{DMat4, DVec2, DVec3};

mod snap;
mod tape_measure;

pub use snap::DocumentVertexSnapService;
pub use tape_measure::{TAPE_MEASURE_ID, TapeMeasure, register_tape_measure};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ToolId(String);

impl ToolId {
    pub fn new(value: impl Into<String>) -> Result<Self, ToolRegistryError> {
        let value = value.into();
        if value.is_empty()
            || !value.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte)
            })
        {
            return Err(ToolRegistryError::InvalidMetadata(
                "tool ID must use lowercase ASCII letters, digits, '.', '_' or '-'",
            ));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ToolId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolShortcut {
    pub key: String,
    pub control: bool,
    pub shift: bool,
    pub alt: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolAvailability {
    Always,
    RequiresDocumentObjects,
    RequiresSelection,
}

impl ToolAvailability {
    pub fn is_available(self, environment: ToolEnvironment) -> bool {
        match self {
            Self::Always => true,
            Self::RequiresDocumentObjects => environment.object_count > 0,
            Self::RequiresSelection => environment.selection_count > 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToolEnvironment {
    pub object_count: usize,
    pub selection_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolDescriptor {
    id: ToolId,
    label: String,
    category: String,
    icon: String,
    hint: String,
    shortcut: Option<ToolShortcut>,
    availability: ToolAvailability,
}

impl ToolDescriptor {
    pub fn new(
        id: ToolId,
        label: impl Into<String>,
        category: impl Into<String>,
        icon: impl Into<String>,
        hint: impl Into<String>,
        shortcut: Option<ToolShortcut>,
        availability: ToolAvailability,
    ) -> Result<Self, ToolRegistryError> {
        let descriptor = Self {
            id,
            label: label.into(),
            category: category.into(),
            icon: icon.into(),
            hint: hint.into(),
            shortcut,
            availability,
        };
        for (name, value) in [
            ("label", descriptor.label.as_str()),
            ("category", descriptor.category.as_str()),
            ("icon", descriptor.icon.as_str()),
            ("hint", descriptor.hint.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(ToolRegistryError::InvalidMetadata(match name {
                    "label" => "tool label must not be empty",
                    "category" => "tool category must not be empty",
                    "icon" => "tool icon key must not be empty",
                    _ => "tool hint must not be empty",
                }));
            }
        }
        if descriptor
            .shortcut
            .as_ref()
            .is_some_and(|shortcut| shortcut.key.trim().is_empty())
        {
            return Err(ToolRegistryError::InvalidMetadata(
                "tool shortcut key must not be empty",
            ));
        }
        Ok(descriptor)
    }

    pub fn id(&self) -> &ToolId {
        &self.id
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn category(&self) -> &str {
        &self.category
    }

    pub fn icon(&self) -> &str {
        &self.icon
    }

    pub fn hint(&self) -> &str {
        &self.hint
    }

    pub fn shortcut(&self) -> Option<&ToolShortcut> {
        self.shortcut.as_ref()
    }

    pub fn availability(&self) -> ToolAvailability {
        self.availability
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ToolRegistryError {
    InvalidMetadata(&'static str),
    DuplicateId(ToolId),
    NotFound(ToolId),
}

impl fmt::Display for ToolRegistryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMetadata(message) => formatter.write_str(message),
            Self::DuplicateId(id) => write!(formatter, "tool '{id}' is already registered"),
            Self::NotFound(id) => write!(formatter, "tool '{id}' is not registered"),
        }
    }
}

impl std::error::Error for ToolRegistryError {}

struct RegisteredTool {
    descriptor: ToolDescriptor,
    factory: Box<dyn Fn() -> Box<dyn Tool>>,
}

#[derive(Default)]
pub struct ToolRegistry {
    entries: Vec<RegisteredTool>,
    indices: HashMap<ToolId, usize>,
}

impl ToolRegistry {
    pub fn register<F>(
        &mut self,
        descriptor: ToolDescriptor,
        factory: F,
    ) -> Result<(), ToolRegistryError>
    where
        F: Fn() -> Box<dyn Tool> + 'static,
    {
        if self.indices.contains_key(descriptor.id()) {
            return Err(ToolRegistryError::DuplicateId(descriptor.id().clone()));
        }
        let index = self.entries.len();
        self.indices.insert(descriptor.id().clone(), index);
        self.entries.push(RegisteredTool {
            descriptor,
            factory: Box::new(factory),
        });
        Ok(())
    }

    pub fn descriptors(&self) -> impl ExactSizeIterator<Item = &ToolDescriptor> {
        self.entries.iter().map(|entry| &entry.descriptor)
    }

    pub fn descriptor(&self, id: &ToolId) -> Option<&ToolDescriptor> {
        self.indices
            .get(id)
            .map(|index| &self.entries[*index].descriptor)
    }

    pub fn create(&self, id: &ToolId) -> Result<Box<dyn Tool>, ToolRegistryError> {
        let index = self
            .indices
            .get(id)
            .ok_or_else(|| ToolRegistryError::NotFound(id.clone()))?;
        Ok((self.entries[*index].factory)())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportRay {
    pub origin: DVec3,
    pub direction: DVec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapView {
    pub world_to_clip: DMat4,
    pub viewport_size: DVec2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputModifiers {
    pub control: bool,
    pub shift: bool,
    pub alt: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolKey {
    Escape,
    Enter,
    Delete,
    Character(char),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ToolEvent {
    PointerMoved {
        screen: DVec2,
        ray: ViewportRay,
        view: SnapView,
        include_occluded: bool,
        modifiers: InputModifiers,
    },
    PrimaryPressed {
        screen: DVec2,
        ray: ViewportRay,
        view: SnapView,
        include_occluded: bool,
        modifiers: InputModifiers,
    },
    PrimaryReleased {
        screen: DVec2,
        ray: ViewportRay,
        view: SnapView,
        include_occluded: bool,
        modifiers: InputModifiers,
    },
    KeyPressed {
        key: ToolKey,
        modifiers: InputModifiers,
    },
    FocusLost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputTarget {
    Ui,
    Navigation,
    Tool,
    Viewport,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct InputRouter;

impl InputRouter {
    pub fn pointer_target(
        ui_consumed: bool,
        navigation_active: bool,
        tool_active: bool,
    ) -> InputTarget {
        Self::target(ui_consumed, navigation_active, tool_active)
    }

    pub fn keyboard_target(
        text_editing: bool,
        navigation_active: bool,
        tool_active: bool,
    ) -> InputTarget {
        Self::target(text_editing, navigation_active, tool_active)
    }

    fn target(ui_has_priority: bool, navigation_active: bool, tool_active: bool) -> InputTarget {
        if ui_has_priority {
            InputTarget::Ui
        } else if navigation_active {
            InputTarget::Navigation
        } else if tool_active {
            InputTarget::Tool
        } else {
            InputTarget::Viewport
        }
    }
}

#[derive(Debug, Default)]
pub struct SelectionState {
    ids: BTreeSet<ObjectId>,
}

impl SelectionState {
    pub fn insert(&mut self, id: ObjectId) -> bool {
        self.ids.insert(id)
    }

    pub fn remove(&mut self, id: ObjectId) -> bool {
        self.ids.remove(&id)
    }

    pub fn contains(&self, id: ObjectId) -> bool {
        self.ids.contains(&id)
    }

    pub fn clear(&mut self) {
        self.ids.clear();
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = ObjectId> + '_ {
        self.ids.iter().copied()
    }

    pub fn prune(&mut self, document: &Document) {
        self.ids.retain(|id| document.object(*id).is_some());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapGeometryKind {
    ExactVertex,
    MeshVertex,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapRequest {
    pub screen: DVec2,
    pub ray: ViewportRay,
    pub view: SnapView,
    pub radius_logical_px: f32,
    pub include_occluded: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapCandidate {
    pub object: ObjectId,
    pub geometry_kind: SnapGeometryKind,
    pub source_index: u32,
    pub world_position: DVec3,
    pub screen_distance_logical_px: f32,
    pub depth: f64,
    pub visible: bool,
}

pub trait SnapService: fmt::Debug {
    fn snap_vertex(&self, request: &SnapRequest, document: &Document) -> Option<SnapCandidate>;
}

#[derive(Clone, Debug, PartialEq)]
pub enum PreviewPrimitive {
    Point {
        position: DVec3,
        color: [f32; 4],
        size_logical_px: f32,
    },
    Segment {
        start: DVec3,
        end: DVec3,
        color: [f32; 4],
        width_logical_px: f32,
    },
    Label {
        position: DVec3,
        text: String,
        color: [f32; 4],
    },
}

#[derive(Debug, Default)]
pub struct PreviewOverlay {
    primitives: Vec<PreviewPrimitive>,
}

impl PreviewOverlay {
    pub fn push(&mut self, primitive: PreviewPrimitive) {
        self.primitives.push(primitive);
    }

    pub fn primitives(&self) -> &[PreviewPrimitive] {
        &self.primitives
    }

    pub fn clear(&mut self) {
        self.primitives.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.primitives.is_empty()
    }
}

pub trait ToolCommandSink {
    fn submit(&mut self, command: Box<dyn DocumentCommand>) -> Result<(), ToolError>;
}

#[derive(Debug, Default)]
pub struct CommandQueue {
    commands: Vec<Box<dyn DocumentCommand>>,
}

impl CommandQueue {
    pub fn drain(&mut self) -> impl Iterator<Item = Box<dyn DocumentCommand>> + '_ {
        self.commands.drain(..)
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }
}

impl ToolCommandSink for CommandQueue {
    fn submit(&mut self, command: Box<dyn DocumentCommand>) -> Result<(), ToolError> {
        self.commands.push(command);
        Ok(())
    }
}

pub struct ToolContext<'a> {
    pub document: &'a Document,
    pub selection: &'a SelectionState,
    pub snapping: &'a dyn SnapService,
    pub preview: &'a mut PreviewOverlay,
    pub commands: &'a mut dyn ToolCommandSink,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolResponse {
    Ignored,
    Consumed,
    Finished,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ToolError(String);

impl ToolError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for ToolError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ToolError {}

pub trait Tool: fmt::Debug {
    fn activate(&mut self, _context: &mut ToolContext<'_>) -> Result<(), ToolError> {
        Ok(())
    }

    fn handle_event(
        &mut self,
        event: ToolEvent,
        context: &mut ToolContext<'_>,
    ) -> Result<ToolResponse, ToolError>;

    fn suspend_for_navigation(&mut self, _context: &mut ToolContext<'_>) -> Result<(), ToolError> {
        Ok(())
    }

    fn resume_after_navigation(&mut self, _context: &mut ToolContext<'_>) -> Result<(), ToolError> {
        Ok(())
    }

    fn cancel(&mut self, context: &mut ToolContext<'_>) -> Result<(), ToolError> {
        context.preview.clear();
        Ok(())
    }

    fn deactivate(&mut self, _context: &mut ToolContext<'_>) -> Result<(), ToolError> {
        Ok(())
    }
}

#[derive(Debug)]
struct ActiveTool {
    id: ToolId,
    tool: Box<dyn Tool>,
    suspended: bool,
}

#[derive(Debug, Default)]
pub struct ToolController {
    active: Option<ActiveTool>,
}

impl ToolController {
    pub fn active_id(&self) -> Option<&ToolId> {
        self.active.as_ref().map(|active| &active.id)
    }

    pub fn is_suspended(&self) -> bool {
        self.active.as_ref().is_some_and(|active| active.suspended)
    }

    pub fn activate(
        &mut self,
        id: &ToolId,
        registry: &ToolRegistry,
        context: &mut ToolContext<'_>,
    ) -> Result<(), ToolError> {
        self.cancel_active(context)?;
        let mut tool = registry
            .create(id)
            .map_err(|error| ToolError::new(error.to_string()))?;
        if let Err(error) = tool.activate(context) {
            let _ = tool.cancel(context);
            let _ = tool.deactivate(context);
            context.preview.clear();
            return Err(error);
        }
        self.active = Some(ActiveTool {
            id: id.clone(),
            tool,
            suspended: false,
        });
        Ok(())
    }

    pub fn handle_event(
        &mut self,
        event: ToolEvent,
        context: &mut ToolContext<'_>,
    ) -> Result<ToolResponse, ToolError> {
        let Some(active) = self.active.as_mut() else {
            return Ok(ToolResponse::Ignored);
        };
        if active.suspended {
            return Ok(ToolResponse::Ignored);
        }
        let response = match active.tool.handle_event(event, context) {
            Ok(response) => response,
            Err(error) => {
                let mut failed = self.active.take().expect("active tool was just handled");
                let _ = failed.tool.cancel(context);
                let _ = failed.tool.deactivate(context);
                context.preview.clear();
                return Err(error);
            }
        };
        if response == ToolResponse::Finished {
            let mut finished = self.active.take().expect("active tool was just handled");
            let result = finished.tool.deactivate(context);
            context.preview.clear();
            result?;
        }
        Ok(response)
    }

    pub fn begin_navigation(&mut self, context: &mut ToolContext<'_>) -> Result<(), ToolError> {
        if let Some(active) = self.active.as_mut()
            && !active.suspended
        {
            active.tool.suspend_for_navigation(context)?;
            active.suspended = true;
        }
        Ok(())
    }

    pub fn end_navigation(&mut self, context: &mut ToolContext<'_>) -> Result<(), ToolError> {
        if let Some(active) = self.active.as_mut()
            && active.suspended
        {
            active.tool.resume_after_navigation(context)?;
            active.suspended = false;
        }
        Ok(())
    }

    pub fn cancel_active(&mut self, context: &mut ToolContext<'_>) -> Result<(), ToolError> {
        let mut first_error = None;
        if let Some(mut active) = self.active.take() {
            if let Err(error) = active.tool.cancel(context) {
                first_error = Some(error);
            }
            if let Err(error) = active.tool.deactivate(context)
                && first_error.is_none()
            {
                first_error = Some(error);
            }
        }
        context.preview.clear();
        match first_error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use arc_document::{
        CommandHistory, DocumentSettings, MeshGeometry, Transform, TransformObjectCommand,
    };
    use glam::{DQuat, DVec3};

    use super::*;

    #[derive(Debug)]
    struct NoSnap;

    impl SnapService for NoSnap {
        fn snap_vertex(
            &self,
            _request: &SnapRequest,
            _document: &Document,
        ) -> Option<SnapCandidate> {
            None
        }
    }

    #[derive(Debug)]
    struct ExampleTool {
        log: Rc<RefCell<Vec<&'static str>>>,
        fail_on_event: bool,
    }

    impl Tool for ExampleTool {
        fn activate(&mut self, _context: &mut ToolContext<'_>) -> Result<(), ToolError> {
            self.log.borrow_mut().push("activate");
            Ok(())
        }

        fn handle_event(
            &mut self,
            _event: ToolEvent,
            context: &mut ToolContext<'_>,
        ) -> Result<ToolResponse, ToolError> {
            self.log.borrow_mut().push("event");
            context.preview.push(PreviewPrimitive::Segment {
                start: DVec3::ZERO,
                end: DVec3::X,
                color: [1.0, 0.0, 0.0, 1.0],
                width_logical_px: 1.0,
            });
            if self.fail_on_event {
                return Err(ToolError::new("example failure"));
            }
            Ok(ToolResponse::Consumed)
        }

        fn suspend_for_navigation(
            &mut self,
            _context: &mut ToolContext<'_>,
        ) -> Result<(), ToolError> {
            self.log.borrow_mut().push("suspend");
            Ok(())
        }

        fn resume_after_navigation(
            &mut self,
            _context: &mut ToolContext<'_>,
        ) -> Result<(), ToolError> {
            self.log.borrow_mut().push("resume");
            Ok(())
        }

        fn cancel(&mut self, context: &mut ToolContext<'_>) -> Result<(), ToolError> {
            self.log.borrow_mut().push("cancel");
            context.preview.clear();
            Ok(())
        }

        fn deactivate(&mut self, _context: &mut ToolContext<'_>) -> Result<(), ToolError> {
            self.log.borrow_mut().push("deactivate");
            Ok(())
        }
    }

    fn descriptor(id: &str) -> ToolDescriptor {
        ToolDescriptor::new(
            ToolId::new(id).unwrap(),
            "Example",
            "Tests",
            "example",
            "Example tool",
            None,
            ToolAvailability::Always,
        )
        .unwrap()
    }

    fn document() -> Document {
        Document::new(DocumentSettings::default()).unwrap()
    }

    fn mesh() -> MeshGeometry {
        MeshGeometry::new(vec![DVec3::ZERO, DVec3::X, DVec3::Y], vec![0, 1, 2], None).unwrap()
    }

    #[test]
    fn registry_preserves_metadata_order_and_rejects_duplicates() {
        let mut registry = ToolRegistry::default();
        registry
            .register(descriptor("first"), || {
                Box::new(ExampleTool {
                    log: Rc::new(RefCell::new(Vec::new())),
                    fail_on_event: false,
                })
            })
            .unwrap();
        registry
            .register(descriptor("second"), || {
                Box::new(ExampleTool {
                    log: Rc::new(RefCell::new(Vec::new())),
                    fail_on_event: false,
                })
            })
            .unwrap();
        let duplicate = registry
            .register(descriptor("first"), || {
                Box::new(ExampleTool {
                    log: Rc::new(RefCell::new(Vec::new())),
                    fail_on_event: false,
                })
            })
            .unwrap_err();

        assert_eq!(
            registry
                .descriptors()
                .map(|descriptor| descriptor.id().as_str())
                .collect::<Vec<_>>(),
            ["first", "second"]
        );
        assert!(matches!(duplicate, ToolRegistryError::DuplicateId(_)));
    }

    #[test]
    fn controller_keeps_tool_active_during_temporary_navigation() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let factory_log = Rc::clone(&log);
        let id = ToolId::new("example").unwrap();
        let mut registry = ToolRegistry::default();
        registry
            .register(descriptor("example"), move || {
                Box::new(ExampleTool {
                    log: Rc::clone(&factory_log),
                    fail_on_event: false,
                })
            })
            .unwrap();

        let document = document();
        let selection = SelectionState::default();
        let snapping = NoSnap;
        let mut preview = PreviewOverlay::default();
        let mut commands = CommandQueue::default();
        let mut context = ToolContext {
            document: &document,
            selection: &selection,
            snapping: &snapping,
            preview: &mut preview,
            commands: &mut commands,
        };
        let mut controller = ToolController::default();
        controller.activate(&id, &registry, &mut context).unwrap();
        controller.begin_navigation(&mut context).unwrap();
        assert_eq!(controller.active_id(), Some(&id));
        assert!(controller.is_suspended());
        assert_eq!(
            controller
                .handle_event(ToolEvent::FocusLost, &mut context)
                .unwrap(),
            ToolResponse::Ignored
        );
        controller.end_navigation(&mut context).unwrap();
        controller
            .handle_event(ToolEvent::FocusLost, &mut context)
            .unwrap();
        controller.cancel_active(&mut context).unwrap();

        assert_eq!(
            log.borrow().as_slice(),
            [
                "activate",
                "suspend",
                "resume",
                "event",
                "cancel",
                "deactivate"
            ]
        );
        assert!(controller.active_id().is_none());
        assert!(context.preview.is_empty());
    }

    #[test]
    fn input_priority_is_ui_then_navigation_then_tool() {
        assert_eq!(
            InputRouter::pointer_target(true, true, true),
            InputTarget::Ui
        );
        assert_eq!(
            InputRouter::pointer_target(false, true, true),
            InputTarget::Navigation
        );
        assert_eq!(
            InputRouter::keyboard_target(false, false, true),
            InputTarget::Tool
        );
        assert_eq!(
            InputRouter::keyboard_target(false, false, false),
            InputTarget::Viewport
        );
    }

    #[test]
    fn tool_error_clears_preview_and_returns_to_inactive_state() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let factory_log = Rc::clone(&log);
        let id = ToolId::new("failing").unwrap();
        let mut registry = ToolRegistry::default();
        registry
            .register(descriptor("failing"), move || {
                Box::new(ExampleTool {
                    log: Rc::clone(&factory_log),
                    fail_on_event: true,
                })
            })
            .unwrap();
        let document = document();
        let selection = SelectionState::default();
        let snapping = NoSnap;
        let mut preview = PreviewOverlay::default();
        let mut commands = CommandQueue::default();
        let mut context = ToolContext {
            document: &document,
            selection: &selection,
            snapping: &snapping,
            preview: &mut preview,
            commands: &mut commands,
        };
        let mut controller = ToolController::default();
        controller.activate(&id, &registry, &mut context).unwrap();

        let error = controller
            .handle_event(ToolEvent::FocusLost, &mut context)
            .unwrap_err();

        assert_eq!(error, ToolError::new("example failure"));
        assert!(controller.active_id().is_none());
        assert!(context.preview.is_empty());
        assert_eq!(
            log.borrow().as_slice(),
            ["activate", "event", "cancel", "deactivate"]
        );
    }

    #[test]
    fn selection_prunes_deleted_document_objects() {
        let mut document = document();
        let id = document
            .insert_mesh("Triangle", mesh(), Transform::IDENTITY, None)
            .unwrap();
        let mut selection = SelectionState::default();
        assert!(selection.insert(id));
        document.remove_object(id).unwrap();

        selection.prune(&document);
        assert!(selection.is_empty());
    }

    #[test]
    fn queued_commands_are_applied_by_document_history() {
        let mut document = document();
        let id = document
            .insert_mesh("Triangle", mesh(), Transform::IDENTITY, None)
            .unwrap();
        let moved = Transform::from_scale_rotation_translation(
            DVec3::ONE,
            DQuat::IDENTITY,
            DVec3::new(2.0, 3.0, 4.0),
        )
        .unwrap();
        let mut queue = CommandQueue::default();
        queue
            .submit(Box::new(TransformObjectCommand::new("Move", id, moved)))
            .unwrap();
        let mut history = CommandHistory::default();

        for command in queue.drain() {
            history.execute_boxed(command, &mut document).unwrap();
        }
        assert_eq!(
            document
                .object(id)
                .unwrap()
                .transform()
                .transform_point(DVec3::ZERO),
            DVec3::new(2.0, 3.0, 4.0)
        );
        assert!(history.undo(&mut document).unwrap());
        assert_eq!(
            document
                .object(id)
                .unwrap()
                .transform()
                .transform_point(DVec3::ZERO),
            DVec3::ZERO
        );
    }
}
