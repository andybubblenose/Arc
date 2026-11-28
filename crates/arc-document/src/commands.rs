use std::fmt;

use super::{Document, DocumentError, Object, ObjectId, PendingObject, Transform};

#[derive(Debug, PartialEq, Eq)]
pub enum CommandError {
    Document(DocumentError),
    InvalidState(&'static str),
}

impl fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Document(error) => error.fmt(formatter),
            Self::InvalidState(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for CommandError {}

impl From<DocumentError> for CommandError {
    fn from(value: DocumentError) -> Self {
        Self::Document(value)
    }
}

/// A reversible, already-confirmed document change.
///
/// Interactive tools keep previews outside the document and submit a command
/// only on confirmation, so cancellation does not need a compensating edit.
pub trait DocumentCommand: fmt::Debug {
    fn label(&self) -> &str;
    fn execute(&mut self, document: &mut Document) -> Result<(), CommandError>;
    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError>;
}

#[derive(Debug, Default)]
pub struct CommandHistory {
    undo: Vec<Box<dyn DocumentCommand>>,
    redo: Vec<Box<dyn DocumentCommand>>,
}

impl CommandHistory {
    pub fn execute(
        &mut self,
        command: impl DocumentCommand + 'static,
        document: &mut Document,
    ) -> Result<(), CommandError> {
        self.execute_boxed(Box::new(command), document)
    }

    pub fn execute_boxed(
        &mut self,
        mut command: Box<dyn DocumentCommand>,
        document: &mut Document,
    ) -> Result<(), CommandError> {
        command.execute(document)?;
        self.undo.push(command);
        self.redo.clear();
        Ok(())
    }

    pub fn undo(&mut self, document: &mut Document) -> Result<bool, CommandError> {
        let Some(mut command) = self.undo.pop() else {
            return Ok(false);
        };
        if let Err(error) = command.undo(document) {
            self.undo.push(command);
            return Err(error);
        }
        self.redo.push(command);
        Ok(true)
    }

    pub fn redo(&mut self, document: &mut Document) -> Result<bool, CommandError> {
        let Some(mut command) = self.redo.pop() else {
            return Ok(false);
        };
        if let Err(error) = command.execute(document) {
            self.redo.push(command);
            return Err(error);
        }
        self.undo.push(command);
        Ok(true)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|command| command.label())
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|command| command.label())
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

#[derive(Debug)]
pub struct TransformObjectCommand {
    label: String,
    object: ObjectId,
    before: Option<Transform>,
    after: Transform,
    applied: bool,
}

impl TransformObjectCommand {
    pub fn new(label: impl Into<String>, object: ObjectId, after: Transform) -> Self {
        Self {
            label: label.into(),
            object,
            before: None,
            after,
            applied: false,
        }
    }
}

impl DocumentCommand for TransformObjectCommand {
    fn label(&self) -> &str {
        &self.label
    }

    fn execute(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if self.applied {
            return Err(CommandError::InvalidState(
                "transform command is already applied",
            ));
        }
        if self.before.is_none() {
            self.before = Some(
                document
                    .object(self.object)
                    .ok_or(DocumentError::ObjectNotFound(self.object))?
                    .transform(),
            );
        }
        document.set_transform(self.object, self.after)?;
        self.applied = true;
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if !self.applied {
            return Err(CommandError::InvalidState(
                "transform command is not applied",
            ));
        }
        let before = self.before.ok_or(CommandError::InvalidState(
            "transform command has no original value",
        ))?;
        document.set_transform(self.object, before)?;
        self.applied = false;
        Ok(())
    }
}

#[derive(Debug)]
pub struct DeleteObjectsCommand {
    label: String,
    ids: Vec<ObjectId>,
    removed: Option<Vec<Object>>,
    applied: bool,
}

impl DeleteObjectsCommand {
    pub fn new(label: impl Into<String>, ids: Vec<ObjectId>) -> Self {
        Self {
            label: label.into(),
            ids,
            removed: None,
            applied: false,
        }
    }
}

impl DocumentCommand for DeleteObjectsCommand {
    fn label(&self) -> &str {
        &self.label
    }

    fn execute(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if self.applied || self.removed.is_some() {
            return Err(CommandError::InvalidState(
                "delete command is already applied",
            ));
        }
        self.removed = Some(document.remove_objects(&self.ids)?);
        self.applied = true;
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if !self.applied {
            return Err(CommandError::InvalidState("delete command is not applied"));
        }
        let objects = self.removed.as_ref().ok_or(CommandError::InvalidState(
            "delete command has no removed objects",
        ))?;
        document.validate_restore_objects(objects)?;
        let objects = self.removed.take().expect("removed objects were validated");
        document.restore_objects_validated(objects);
        self.applied = false;
        Ok(())
    }
}

#[derive(Debug)]
pub struct InsertObjectsCommand {
    label: String,
    pending: Option<Vec<PendingObject>>,
    ids: Vec<ObjectId>,
    detached: Option<Vec<Object>>,
    applied: bool,
}

impl InsertObjectsCommand {
    pub fn new(label: impl Into<String>, pending: Vec<PendingObject>) -> Self {
        Self {
            label: label.into(),
            pending: Some(pending),
            ids: Vec::new(),
            detached: None,
            applied: false,
        }
    }

    pub fn object_ids(&self) -> &[ObjectId] {
        &self.ids
    }
}

impl DocumentCommand for InsertObjectsCommand {
    fn label(&self) -> &str {
        &self.label
    }

    fn execute(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if self.applied {
            return Err(CommandError::InvalidState(
                "insert command is already applied",
            ));
        }
        if let Some(pending) = self.pending.as_ref() {
            document.validate_pending_batch(pending)?;
            let pending = self.pending.take().expect("pending objects were validated");
            self.ids = document.insert_pending_batch_validated(pending);
        } else if let Some(objects) = self.detached.as_ref() {
            document.validate_restore_objects(objects)?;
            let objects = self
                .detached
                .take()
                .expect("detached objects were validated");
            document.restore_objects_validated(objects);
        } else {
            return Err(CommandError::InvalidState(
                "insert command has no objects to apply",
            ));
        }
        self.applied = true;
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if !self.applied {
            return Err(CommandError::InvalidState("insert command is not applied"));
        }
        self.detached = Some(document.remove_objects(&self.ids)?);
        self.applied = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use arc_geometry::Shape;
    use glam::{DQuat, DVec3};

    use super::*;
    use crate::{Geometry, MeshGeometry};

    fn triangle_mesh(offset: f64) -> MeshGeometry {
        MeshGeometry::new(
            vec![
                DVec3::new(offset, 0.0, 0.0),
                DVec3::new(offset + 1.0, 0.0, 0.0),
                DVec3::new(offset, 1.0, 0.0),
            ],
            vec![0, 1, 2],
            None,
        )
        .unwrap()
    }

    #[test]
    fn transform_command_round_trips_through_undo_and_redo() {
        let mut document = Document::default();
        let id = document
            .insert_mesh("Mesh", triangle_mesh(0.0), Transform::IDENTITY, None)
            .unwrap();
        let moved = Transform::from_scale_rotation_translation(
            DVec3::ONE,
            DQuat::IDENTITY,
            DVec3::new(2.0, 3.0, 4.0),
        )
        .unwrap();
        let mut history = CommandHistory::default();
        history
            .execute(
                TransformObjectCommand::new("Move", id, moved),
                &mut document,
            )
            .unwrap();
        assert_eq!(document.object(id).unwrap().transform(), moved);
        assert_eq!(history.undo_label(), Some("Move"));
        assert!(history.undo(&mut document).unwrap());
        assert_eq!(
            document.object(id).unwrap().transform(),
            Transform::IDENTITY
        );
        assert_eq!(history.redo_label(), Some("Move"));
        assert!(history.redo(&mut document).unwrap());
        assert_eq!(document.object(id).unwrap().transform(), moved);
    }

    #[test]
    fn delete_is_atomic_and_restores_original_ids() {
        let mut document = Document::default();
        let first = document
            .insert_mesh("First", triangle_mesh(0.0), Transform::IDENTITY, None)
            .unwrap();
        let second = document
            .insert_mesh("Second", triangle_mesh(2.0), Transform::IDENTITY, None)
            .unwrap();
        let mut history = CommandHistory::default();
        history
            .execute(
                DeleteObjectsCommand::new("Delete", vec![first, second]),
                &mut document,
            )
            .unwrap();
        assert_eq!(document.objects().len(), 0);
        history.undo(&mut document).unwrap();
        assert!(document.object(first).is_some());
        assert!(document.object(second).is_some());
        history.redo(&mut document).unwrap();
        assert_eq!(document.objects().len(), 0);
    }

    #[test]
    fn import_batch_is_one_undo_step_and_preserves_exact_geometry() {
        let pending = vec![
            PendingObject::exact("Cube", Shape::cube(0.5).unwrap(), Transform::IDENTITY, None)
                .unwrap(),
            PendingObject::mesh("Mesh", triangle_mesh(2.0), Transform::IDENTITY, None).unwrap(),
        ];
        let mut document = Document::default();
        let mut history = CommandHistory::default();
        history
            .execute(InsertObjectsCommand::new("Import", pending), &mut document)
            .unwrap();
        let ids = document.objects().map(Object::id).collect::<Vec<_>>();
        assert_eq!(ids.len(), 2);
        assert!(history.undo(&mut document).unwrap());
        assert_eq!(document.objects().len(), 0);
        assert!(history.redo(&mut document).unwrap());
        assert_eq!(document.objects().map(Object::id).collect::<Vec<_>>(), ids);
        let exact = document
            .object(ids[0])
            .and_then(|object| match object.geometry() {
                Geometry::Exact(exact) => Some(exact),
                Geometry::Mesh(_) => None,
            })
            .unwrap();
        assert!((exact.shape().volume().unwrap() - 0.125).abs() < 1.0e-12);
    }

    #[test]
    fn failed_command_and_cancelled_preview_leave_document_unchanged() {
        let mut document = Document::default();
        let existing = document
            .insert_mesh("Mesh", triangle_mesh(0.0), Transform::IDENTITY, None)
            .unwrap();
        let revision = document.revision();
        let count = document.objects().len();
        let mut history = CommandHistory::default();
        let error = history
            .execute(
                DeleteObjectsCommand::new("Delete", vec![existing, ObjectId(999)]),
                &mut document,
            )
            .unwrap_err();
        assert_eq!(
            error,
            CommandError::Document(DocumentError::ObjectNotFound(ObjectId(999)))
        );
        assert_eq!(document.revision(), revision);
        assert_eq!(document.objects().len(), count);
        assert!(!history.can_undo());

        let preview_only = TransformObjectCommand::new("Move", existing, Transform::IDENTITY);
        drop(preview_only);
        assert_eq!(document.revision(), revision);
        assert_eq!(
            document.object(existing).unwrap().transform(),
            Transform::IDENTITY
        );
    }

    #[test]
    fn new_command_after_undo_clears_redo_stack() {
        let mut document = Document::default();
        let id = document
            .insert_mesh("Mesh", triangle_mesh(0.0), Transform::IDENTITY, None)
            .unwrap();
        let mut history = CommandHistory::default();
        history
            .execute(
                TransformObjectCommand::new("Move", id, Transform::IDENTITY),
                &mut document,
            )
            .unwrap();
        history.undo(&mut document).unwrap();
        assert!(history.can_redo());
        history
            .execute(DeleteObjectsCommand::new("Delete", vec![id]), &mut document)
            .unwrap();
        assert!(!history.can_redo());
    }
}
