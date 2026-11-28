//! UI- and GPU-independent source document for Arc.
//!
//! Exact OCCT shapes and imported polygon meshes remain distinct authoritative
//! geometry types. Display tessellation is always derived from one of them.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

use arc_geometry::Shape;
use glam::{DAffine3, DQuat, DVec3};

mod commands;
pub use commands::{
    CommandError, CommandHistory, DeleteObjectsCommand, DocumentCommand, InsertObjectsCommand,
    TransformObjectCommand,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthUnit {
    Meter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handedness {
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpAxis {
    Z,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldConvention {
    pub length_unit: LengthUnit,
    pub handedness: Handedness,
    pub up_axis: UpAxis,
}

pub const WORLD_CONVENTION: WorldConvention = WorldConvention {
    length_unit: LengthUnit::Meter,
    handedness: Handedness::Right,
    up_axis: UpAxis::Z,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeometrySettings {
    /// Modeling comparison/operation tolerance. This is not UI rounding.
    pub tolerance_m: f64,
    /// Maximum display tessellation chord error requested from a backend.
    pub tessellation_chord_m: f64,
}

impl Default for GeometrySettings {
    fn default() -> Self {
        Self {
            tolerance_m: 1.0e-7,
            tessellation_chord_m: 1.0e-3,
        }
    }
}

impl GeometrySettings {
    pub fn validate(self) -> Result<Self, DocumentError> {
        if !self.tolerance_m.is_finite() || self.tolerance_m <= 0.0 {
            return Err(DocumentError::InvalidSettings(
                "geometry tolerance must be finite and positive",
            ));
        }
        if !self.tessellation_chord_m.is_finite() || self.tessellation_chord_m <= 0.0 {
            return Err(DocumentError::InvalidSettings(
                "tessellation chord tolerance must be finite and positive",
            ));
        }
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplaySettings {
    /// Decimal places used by the UI. It never changes geometric comparisons.
    pub decimal_places: u8,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self { decimal_places: 3 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DocumentSettings {
    pub geometry: GeometrySettings,
    pub display: DisplaySettings,
}

impl DocumentSettings {
    pub fn validate(self) -> Result<Self, DocumentError> {
        self.geometry.validate()?;
        if self.display.decimal_places > 12 {
            return Err(DocumentError::InvalidSettings(
                "display precision must be at most 12 decimal places",
            ));
        }
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform(DAffine3);

impl Transform {
    pub const IDENTITY: Self = Self(DAffine3::IDENTITY);

    pub fn from_affine(value: DAffine3) -> Result<Self, DocumentError> {
        let values = value.to_cols_array();
        if !values.iter().all(|value| value.is_finite()) {
            return Err(DocumentError::InvalidTransform(
                "transform components must be finite",
            ));
        }
        let determinant = value.matrix3.determinant();
        if !determinant.is_finite() || determinant.abs() <= 1.0e-15 {
            return Err(DocumentError::InvalidTransform(
                "transform must be invertible",
            ));
        }
        Ok(Self(value))
    }

    pub fn from_scale_rotation_translation(
        scale: DVec3,
        rotation: DQuat,
        translation: DVec3,
    ) -> Result<Self, DocumentError> {
        Self::from_affine(DAffine3::from_scale_rotation_translation(
            scale,
            rotation,
            translation,
        ))
    }

    pub fn affine(self) -> DAffine3 {
        self.0
    }

    pub fn transform_point(self, point: DVec3) -> DVec3 {
        self.0.transform_point3(point)
    }

    pub fn inverse(self) -> Self {
        Self(self.0.inverse())
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearRgba {
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
}

impl LinearRgba {
    pub const WHITE: Self = Self {
        red: 1.0,
        green: 1.0,
        blue: 1.0,
        alpha: 1.0,
    };

    pub fn new(red: f32, green: f32, blue: f32, alpha: f32) -> Result<Self, DocumentError> {
        let result = Self {
            red,
            green,
            blue,
            alpha,
        };
        result.validate()?;
        Ok(result)
    }

    pub fn to_array(self) -> [f32; 4] {
        [self.red, self.green, self.blue, self.alpha]
    }

    fn validate(self) -> Result<(), DocumentError> {
        let values = self.to_array();
        if values
            .iter()
            .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
        {
            return Err(DocumentError::InvalidMaterial(
                "linear color components must be finite and in 0..=1",
            ));
        }
        if self.alpha < 1.0 {
            return Err(DocumentError::InvalidMaterial(
                "M1 materials must be opaque",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub name: String,
    pub base_color: LinearRgba,
}

impl Material {
    pub fn opaque(name: impl Into<String>, base_color: LinearRgba) -> Self {
        Self {
            name: name.into(),
            base_color,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId(u64);

impl ObjectId {
    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MaterialId(u64);

impl MaterialId {
    pub fn get(self) -> u64 {
        self.0
    }
}

pub struct ExactGeometry {
    shape: Shape,
}

impl ExactGeometry {
    pub fn new(shape: Shape) -> Self {
        Self { shape }
    }

    pub fn shape(&self) -> &Shape {
        &self.shape
    }
}

impl fmt::Debug for ExactGeometry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ExactGeometry")
            .field("vertices", &self.shape.vertices().len())
            .field("triangle_points", &self.shape.triangle_points().len())
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MeshGeometry {
    positions: Vec<DVec3>,
    triangle_indices: Vec<u32>,
    normals: Option<Vec<DVec3>>,
}

impl MeshGeometry {
    pub fn new(
        positions: Vec<DVec3>,
        triangle_indices: Vec<u32>,
        normals: Option<Vec<DVec3>>,
    ) -> Result<Self, DocumentError> {
        if positions.is_empty() || !positions.iter().all(|point| point.is_finite()) {
            return Err(DocumentError::InvalidMesh(
                "mesh positions must be non-empty and finite",
            ));
        }
        if triangle_indices.is_empty() || !triangle_indices.len().is_multiple_of(3) {
            return Err(DocumentError::InvalidMesh(
                "mesh indices must contain complete triangles",
            ));
        }
        if triangle_indices
            .iter()
            .any(|index| *index as usize >= positions.len())
        {
            return Err(DocumentError::InvalidMesh(
                "mesh index is outside the position array",
            ));
        }
        if let Some(normals) = &normals
            && (normals.len() != positions.len()
                || !normals.iter().all(|normal| normal.is_finite()))
        {
            return Err(DocumentError::InvalidMesh(
                "mesh normals must be finite and match the position count",
            ));
        }
        Ok(Self {
            positions,
            triangle_indices,
            normals,
        })
    }

    pub fn positions(&self) -> &[DVec3] {
        &self.positions
    }

    pub fn triangle_indices(&self) -> &[u32] {
        &self.triangle_indices
    }

    pub fn normals(&self) -> Option<&[DVec3]> {
        self.normals.as_deref()
    }
}

#[derive(Debug)]
pub enum Geometry {
    Exact(ExactGeometry),
    Mesh(MeshGeometry),
}

#[derive(Debug)]
pub struct PendingObject {
    name: String,
    geometry: Geometry,
    transform: Transform,
    material: Option<MaterialId>,
}

impl PendingObject {
    pub fn exact(
        name: impl Into<String>,
        shape: Shape,
        transform: Transform,
        material: Option<MaterialId>,
    ) -> Result<Self, DocumentError> {
        Self::new(
            name,
            Geometry::Exact(ExactGeometry::new(shape)),
            transform,
            material,
        )
    }

    pub fn mesh(
        name: impl Into<String>,
        mesh: MeshGeometry,
        transform: Transform,
        material: Option<MaterialId>,
    ) -> Result<Self, DocumentError> {
        Self::new(name, Geometry::Mesh(mesh), transform, material)
    }

    fn new(
        name: impl Into<String>,
        geometry: Geometry,
        transform: Transform,
        material: Option<MaterialId>,
    ) -> Result<Self, DocumentError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(DocumentError::InvalidObject(
                "object name must not be empty",
            ));
        }
        Ok(Self {
            name,
            geometry,
            transform,
            material,
        })
    }
}

impl Geometry {
    pub fn exact(&self) -> Option<&ExactGeometry> {
        match self {
            Self::Exact(exact) => Some(exact),
            Self::Mesh(_) => None,
        }
    }

    pub fn mesh(&self) -> Option<&MeshGeometry> {
        match self {
            Self::Exact(_) => None,
            Self::Mesh(mesh) => Some(mesh),
        }
    }

    /// Build an untransformed display mesh without replacing source geometry.
    pub fn derive_display_mesh(&self) -> DerivedMesh {
        match self {
            Self::Exact(exact) => {
                let positions = exact
                    .shape()
                    .triangle_points()
                    .iter()
                    .map(|point| DVec3::new(point.x, point.y, point.z))
                    .collect::<Vec<_>>();
                let triangle_indices = (0..positions.len() as u32).collect();
                DerivedMesh {
                    positions,
                    triangle_indices,
                }
            }
            Self::Mesh(mesh) => DerivedMesh {
                positions: mesh.positions.clone(),
                triangle_indices: mesh.triangle_indices.clone(),
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DerivedMesh {
    pub positions: Vec<DVec3>,
    pub triangle_indices: Vec<u32>,
}

#[derive(Debug)]
pub struct Object {
    id: ObjectId,
    revision: u64,
    name: String,
    geometry: Geometry,
    transform: Transform,
    material: Option<MaterialId>,
}

impl Object {
    pub fn id(&self) -> ObjectId {
        self.id
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn geometry(&self) -> &Geometry {
        &self.geometry
    }

    pub fn transform(&self) -> Transform {
        self.transform
    }

    pub fn material_id(&self) -> Option<MaterialId> {
        self.material
    }

    pub fn source_vertices_world(&self) -> Vec<DVec3> {
        match &self.geometry {
            Geometry::Exact(exact) => exact
                .shape()
                .vertices()
                .iter()
                .map(|point| {
                    self.transform
                        .transform_point(DVec3::new(point.x, point.y, point.z))
                })
                .collect(),
            Geometry::Mesh(mesh) => mesh
                .positions
                .iter()
                .map(|point| self.transform.transform_point(*point))
                .collect(),
        }
    }
}

#[derive(Debug)]
pub struct Document {
    settings: DocumentSettings,
    objects: BTreeMap<ObjectId, Object>,
    materials: BTreeMap<MaterialId, Material>,
    next_object_id: u64,
    next_material_id: u64,
    revision: u64,
}

impl Document {
    pub fn new(settings: DocumentSettings) -> Result<Self, DocumentError> {
        Ok(Self {
            settings: settings.validate()?,
            objects: BTreeMap::new(),
            materials: BTreeMap::new(),
            next_object_id: 1,
            next_material_id: 1,
            revision: 0,
        })
    }

    pub fn settings(&self) -> DocumentSettings {
        self.settings
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn objects(&self) -> impl ExactSizeIterator<Item = &Object> {
        self.objects.values()
    }

    pub fn materials(&self) -> impl ExactSizeIterator<Item = (MaterialId, &Material)> {
        self.materials.iter().map(|(id, material)| (*id, material))
    }

    pub fn object(&self, id: ObjectId) -> Option<&Object> {
        self.objects.get(&id)
    }

    pub fn material(&self, id: MaterialId) -> Option<&Material> {
        self.materials.get(&id)
    }

    pub fn insert_material(&mut self, material: Material) -> Result<MaterialId, DocumentError> {
        if material.name.trim().is_empty() {
            return Err(DocumentError::InvalidMaterial(
                "material name must not be empty",
            ));
        }
        material.base_color.validate()?;
        let id = MaterialId(self.next_material_id);
        let next_material_id = self
            .next_material_id
            .checked_add(1)
            .ok_or(DocumentError::IdExhausted)?;
        let revision = self.next_revision()?;
        self.materials.insert(id, material);
        self.next_material_id = next_material_id;
        self.revision = revision;
        Ok(id)
    }

    pub fn insert_exact(
        &mut self,
        name: impl Into<String>,
        shape: Shape,
        transform: Transform,
        material: Option<MaterialId>,
    ) -> Result<ObjectId, DocumentError> {
        let pending = PendingObject::exact(name, shape, transform, material)?;
        Ok(self.insert_pending_batch(vec![pending])?[0])
    }

    pub fn insert_mesh(
        &mut self,
        name: impl Into<String>,
        mesh: MeshGeometry,
        transform: Transform,
        material: Option<MaterialId>,
    ) -> Result<ObjectId, DocumentError> {
        let pending = PendingObject::mesh(name, mesh, transform, material)?;
        Ok(self.insert_pending_batch(vec![pending])?[0])
    }

    pub fn insert_pending_batch(
        &mut self,
        pending: Vec<PendingObject>,
    ) -> Result<Vec<ObjectId>, DocumentError> {
        self.validate_pending_batch(&pending)?;
        Ok(self.insert_pending_batch_validated(pending))
    }

    pub(crate) fn validate_pending_batch(
        &self,
        pending: &[PendingObject],
    ) -> Result<(), DocumentError> {
        if pending.is_empty() {
            return Err(DocumentError::EmptyObjectBatch);
        }
        for object in pending {
            if object.name.trim().is_empty() {
                return Err(DocumentError::InvalidObject(
                    "object name must not be empty",
                ));
            }
            self.validate_material_reference(object.material)?;
        }
        let count = u64::try_from(pending.len()).map_err(|_| DocumentError::IdExhausted)?;
        self.next_object_id
            .checked_add(count)
            .ok_or(DocumentError::IdExhausted)?;
        self.next_revision()?;
        Ok(())
    }

    pub(crate) fn insert_pending_batch_validated(
        &mut self,
        pending: Vec<PendingObject>,
    ) -> Vec<ObjectId> {
        let mut ids = Vec::with_capacity(pending.len());
        for pending_object in pending {
            let id = ObjectId(self.next_object_id);
            self.next_object_id += 1;
            let previous = self.objects.insert(
                id,
                Object {
                    id,
                    revision: 0,
                    name: pending_object.name,
                    geometry: pending_object.geometry,
                    transform: pending_object.transform,
                    material: pending_object.material,
                },
            );
            debug_assert!(previous.is_none());
            ids.push(id);
        }
        self.revision += 1;
        ids
    }

    pub fn set_transform(
        &mut self,
        id: ObjectId,
        transform: Transform,
    ) -> Result<(), DocumentError> {
        let object_revision = self
            .objects
            .get(&id)
            .ok_or(DocumentError::ObjectNotFound(id))?
            .revision
            .checked_add(1)
            .ok_or(DocumentError::RevisionExhausted)?;
        let revision = self.next_revision()?;
        let object = self
            .objects
            .get_mut(&id)
            .expect("object existence was validated");
        object.transform = transform;
        object.revision = object_revision;
        self.revision = revision;
        Ok(())
    }

    pub fn set_material(
        &mut self,
        id: ObjectId,
        material: Option<MaterialId>,
    ) -> Result<(), DocumentError> {
        self.validate_material_reference(material)?;
        let object_revision = self
            .objects
            .get(&id)
            .ok_or(DocumentError::ObjectNotFound(id))?
            .revision
            .checked_add(1)
            .ok_or(DocumentError::RevisionExhausted)?;
        let revision = self.next_revision()?;
        let object = self
            .objects
            .get_mut(&id)
            .expect("object existence was validated");
        object.material = material;
        object.revision = object_revision;
        self.revision = revision;
        Ok(())
    }

    pub fn remove_object(&mut self, id: ObjectId) -> Result<Object, DocumentError> {
        Ok(self
            .remove_objects(&[id])?
            .pop()
            .expect("one ID was removed"))
    }

    pub(crate) fn validate_remove_objects(&self, ids: &[ObjectId]) -> Result<(), DocumentError> {
        if ids.is_empty() {
            return Err(DocumentError::EmptyObjectBatch);
        }
        let unique = ids.iter().copied().collect::<BTreeSet<_>>();
        if unique.len() != ids.len() {
            return Err(DocumentError::DuplicateObjectId);
        }
        for id in ids {
            if !self.objects.contains_key(id) {
                return Err(DocumentError::ObjectNotFound(*id));
            }
        }
        self.next_revision()?;
        Ok(())
    }

    pub(crate) fn remove_objects(
        &mut self,
        ids: &[ObjectId],
    ) -> Result<Vec<Object>, DocumentError> {
        self.validate_remove_objects(ids)?;
        let objects = ids
            .iter()
            .map(|id| {
                self.objects
                    .remove(id)
                    .expect("all object IDs were validated")
            })
            .collect();
        self.revision += 1;
        Ok(objects)
    }

    pub(crate) fn validate_restore_objects(&self, objects: &[Object]) -> Result<(), DocumentError> {
        if objects.is_empty() {
            return Err(DocumentError::EmptyObjectBatch);
        }
        let mut unique = BTreeSet::new();
        for object in objects {
            if !unique.insert(object.id) {
                return Err(DocumentError::DuplicateObjectId);
            }
            if self.objects.contains_key(&object.id) {
                return Err(DocumentError::ObjectAlreadyExists(object.id));
            }
            self.validate_material_reference(object.material)?;
            object
                .revision
                .checked_add(1)
                .ok_or(DocumentError::RevisionExhausted)?;
            object
                .id
                .get()
                .checked_add(1)
                .ok_or(DocumentError::IdExhausted)?;
        }
        self.next_revision()?;
        Ok(())
    }

    pub(crate) fn restore_objects_validated(&mut self, mut objects: Vec<Object>) {
        for object in &mut objects {
            object.revision += 1;
            self.next_object_id = self.next_object_id.max(object.id.get() + 1);
        }
        for object in objects {
            let previous = self.objects.insert(object.id, object);
            debug_assert!(previous.is_none());
        }
        self.revision += 1;
    }

    fn validate_material_reference(
        &self,
        material: Option<MaterialId>,
    ) -> Result<(), DocumentError> {
        if let Some(id) = material
            && !self.materials.contains_key(&id)
        {
            return Err(DocumentError::MaterialNotFound(id));
        }
        Ok(())
    }

    fn next_revision(&self) -> Result<u64, DocumentError> {
        self.revision
            .checked_add(1)
            .ok_or(DocumentError::RevisionExhausted)
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new(DocumentSettings::default()).expect("default document settings are valid")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DocumentError {
    InvalidSettings(&'static str),
    InvalidTransform(&'static str),
    InvalidMaterial(&'static str),
    InvalidMesh(&'static str),
    InvalidObject(&'static str),
    EmptyObjectBatch,
    DuplicateObjectId,
    ObjectNotFound(ObjectId),
    ObjectAlreadyExists(ObjectId),
    MaterialNotFound(MaterialId),
    IdExhausted,
    RevisionExhausted,
}

impl fmt::Display for DocumentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSettings(message)
            | Self::InvalidTransform(message)
            | Self::InvalidMaterial(message)
            | Self::InvalidMesh(message)
            | Self::InvalidObject(message) => formatter.write_str(message),
            Self::EmptyObjectBatch => formatter.write_str("object batch must not be empty"),
            Self::DuplicateObjectId => formatter.write_str("object batch contains a duplicate ID"),
            Self::ObjectNotFound(id) => write!(formatter, "object {} was not found", id.get()),
            Self::ObjectAlreadyExists(id) => {
                write!(formatter, "object {} already exists", id.get())
            }
            Self::MaterialNotFound(id) => write!(formatter, "material {} was not found", id.get()),
            Self::IdExhausted => formatter.write_str("document ID space is exhausted"),
            Self::RevisionExhausted => formatter.write_str("document revision space is exhausted"),
        }
    }
}

impl std::error::Error for DocumentError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangle_mesh() -> MeshGeometry {
        MeshGeometry::new(vec![DVec3::ZERO, DVec3::X, DVec3::Y], vec![0, 1, 2], None).unwrap()
    }

    #[test]
    fn stable_ids_are_monotonic_and_never_reused() {
        let mut document = Document::default();
        let first = document
            .insert_mesh("First", triangle_mesh(), Transform::IDENTITY, None)
            .unwrap();
        document.remove_object(first).unwrap();
        let second = document
            .insert_mesh("Second", triangle_mesh(), Transform::IDENTITY, None)
            .unwrap();
        assert!(second.get() > first.get());
        assert!(document.object(first).is_none());
    }

    #[test]
    fn exact_and_mesh_geometry_remain_distinct() {
        let mut document = Document::default();
        let exact_id = document
            .insert_exact(
                "Exact cube",
                Shape::cube(0.5).unwrap(),
                Transform::IDENTITY,
                None,
            )
            .unwrap();
        let mesh_id = document
            .insert_mesh("Mesh", triangle_mesh(), Transform::IDENTITY, None)
            .unwrap();
        assert!(
            document
                .object(exact_id)
                .unwrap()
                .geometry()
                .exact()
                .is_some()
        );
        assert!(
            document
                .object(mesh_id)
                .unwrap()
                .geometry()
                .mesh()
                .is_some()
        );
    }

    #[test]
    fn transforms_and_materials_preserve_source_geometry() {
        let mut document = Document::default();
        let white = document
            .insert_material(Material::opaque("White", LinearRgba::WHITE))
            .unwrap();
        let id = document
            .insert_exact(
                "Cube",
                Shape::cube(0.5).unwrap(),
                Transform::IDENTITY,
                Some(white),
            )
            .unwrap();
        let transform = Transform::from_scale_rotation_translation(
            DVec3::new(2.0, 3.0, 4.0),
            DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2),
            DVec3::new(10.0, -2.0, 1.0),
        )
        .unwrap();
        document.set_transform(id, transform).unwrap();
        let object = document.object(id).unwrap();
        assert_eq!(object.material_id(), Some(white));
        let vertices = object.source_vertices_world();
        assert_eq!(vertices.len(), 8);
        let min = vertices
            .iter()
            .copied()
            .fold(DVec3::splat(f64::INFINITY), DVec3::min);
        let max = vertices
            .iter()
            .copied()
            .fold(DVec3::splat(f64::NEG_INFINITY), DVec3::max);
        assert!((max - min).distance(DVec3::new(1.5, 1.0, 2.0)) < 1e-12);
        assert!(
            (object.geometry().exact().unwrap().shape().volume().unwrap() - 0.125).abs() < 1e-12
        );
    }

    #[test]
    fn display_mesh_derivation_does_not_replace_exact_source() {
        let mut document = Document::default();
        let id = document
            .insert_exact("Cube", Shape::cube(0.5).unwrap(), Transform::IDENTITY, None)
            .unwrap();
        let revision = document.object(id).unwrap().revision();
        let first = document
            .object(id)
            .unwrap()
            .geometry()
            .derive_display_mesh();
        let second = document
            .object(id)
            .unwrap()
            .geometry()
            .derive_display_mesh();
        assert_eq!(first, second);
        let object = document.object(id).unwrap();
        assert_eq!(object.id(), id);
        assert_eq!(object.revision(), revision);
        assert!(
            (object.geometry().exact().unwrap().shape().volume().unwrap() - 0.125).abs() < 1e-12
        );
    }

    #[test]
    fn invalid_meshes_transforms_and_references_are_rejected() {
        assert!(MeshGeometry::new(vec![DVec3::ZERO], vec![1, 0, 0], None).is_err());
        assert!(
            Transform::from_scale_rotation_translation(
                DVec3::new(1.0, 0.0, 1.0),
                DQuat::IDENTITY,
                DVec3::ZERO,
            )
            .is_err()
        );
        let mut document = Document::default();
        let missing = MaterialId(42);
        assert_eq!(
            document.insert_mesh("Mesh", triangle_mesh(), Transform::IDENTITY, Some(missing)),
            Err(DocumentError::MaterialNotFound(missing))
        );
    }

    #[test]
    fn geometry_tolerance_is_independent_from_ui_rounding() {
        let document = Document::new(DocumentSettings {
            geometry: GeometrySettings {
                tolerance_m: 1.0e-8,
                tessellation_chord_m: 2.0e-4,
            },
            display: DisplaySettings { decimal_places: 2 },
        })
        .unwrap();
        assert_eq!(document.settings().geometry.tolerance_m, 1.0e-8);
        assert_eq!(document.settings().display.decimal_places, 2);
        assert_eq!(WORLD_CONVENTION.length_unit, LengthUnit::Meter);
        assert_eq!(WORLD_CONVENTION.handedness, Handedness::Right);
        assert_eq!(WORLD_CONVENTION.up_axis, UpAxis::Z);
    }
}
