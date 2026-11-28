//! Derived CPU display scene. No windowing or GPU dependencies.
use arc_document::{Document, Geometry, ObjectId, Transform};
use arc_geometry::{GeometryError, Point3, Shape};
use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub min: DVec3,
    pub max: DVec3,
}
impl Bounds {
    pub fn center(self) -> DVec3 {
        (self.min + self.max) * 0.5
    }
    pub fn radius(self) -> f64 {
        (self.max - self.min).length() * 0.5
    }
}
pub struct Scene {
    pub document: Document,
    source_object: ObjectId,
    pub triangles: Vec<DVec3>,
    /// OCCT nodal normals parallel to `triangles`, smooth within each CAD face.
    pub triangle_normals: Vec<DVec3>,
    /// Consecutive pairs sampled from exact topological edges for display only.
    pub edge_lines: Vec<DVec3>,
    pub bounds: Bounds,
}
impl Scene {
    pub fn cube() -> Result<Self, GeometryError> {
        Self::from_shape(Shape::cube(0.5)?)
    }
    pub fn nurbs_patch() -> Result<Self, GeometryError> {
        Self::from_shape(Shape::nurbs_patch()?)
    }
    fn from_shape(shape: Shape) -> Result<Self, GeometryError> {
        let mut document = Document::default();
        let source_object = document
            .insert_exact("Prototype geometry", shape, Transform::IDENTITY, None)
            .map_err(|error| GeometryError(error.to_string()))?;
        let exact = document
            .object(source_object)
            .and_then(|object| object.geometry().exact())
            .ok_or_else(|| GeometryError("Prototype exact geometry is missing".into()))?;
        let triangles: Vec<_> = exact
            .shape()
            .triangle_points()
            .iter()
            .map(|Point3 { x, y, z }| DVec3::new(*x, *y, *z))
            .collect();
        let triangle_normals = exact
            .shape()
            .triangle_normals()
            .iter()
            .map(|Point3 { x, y, z }| DVec3::new(*x, *y, *z))
            .collect::<Vec<_>>();
        if triangle_normals.len() != triangles.len() {
            return Err(GeometryError(
                "Triangle positions and surface normals are not parallel".into(),
            ));
        }
        let edge_lines = exact
            .shape()
            .edge_line_points()
            .iter()
            .map(|Point3 { x, y, z }| DVec3::new(*x, *y, *z))
            .collect();
        let min = triangles
            .iter()
            .copied()
            .fold(DVec3::splat(f64::INFINITY), DVec3::min);
        let max = triangles
            .iter()
            .copied()
            .fold(DVec3::splat(f64::NEG_INFINITY), DVec3::max);
        if !min.is_finite() || !max.is_finite() {
            return Err(GeometryError("Non-finite bounds".into()));
        }
        Ok(Self {
            document,
            source_object,
            triangles,
            triangle_normals,
            edge_lines,
            bounds: Bounds { min, max },
        })
    }
    pub fn source_shape(&self) -> &Shape {
        match self
            .document
            .object(self.source_object)
            .expect("scene source object remains in its document")
            .geometry()
        {
            Geometry::Exact(exact) => exact.shape(),
            Geometry::Mesh(_) => unreachable!("prototype scene is backed by exact geometry"),
        }
    }
    /// Render-mesh intersection is used only to navigate, never for exact CAD measurements.
    pub fn pick(&self, origin: DVec3, direction: DVec3) -> Option<DVec3> {
        self.triangles
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(|t| ray_triangle(origin, direction, t[0], t[1], t[2]))
            .min_by(f64::total_cmp)
            .map(|distance| origin + direction * distance)
    }
    /// Visible topological edge portions classified by OCCT for this view.
    pub fn visible_edge_lines(
        &self,
        eye: DVec3,
        target: DVec3,
        up: DVec3,
        perspective: bool,
    ) -> Result<Vec<DVec3>, GeometryError> {
        let to_point = |point: DVec3| Point3 {
            x: point.x,
            y: point.y,
            z: point.z,
        };
        self.source_shape()
            .visible_edge_line_points(to_point(eye), to_point(target), to_point(up), perspective)
            .map(|points| {
                points
                    .into_iter()
                    .map(|point| DVec3::new(point.x, point.y, point.z))
                    .collect()
            })
    }
}
fn ray_triangle(origin: DVec3, direction: DVec3, a: DVec3, b: DVec3, c: DVec3) -> Option<f64> {
    let e1 = b - a;
    let e2 = c - a;
    let p = direction.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let t = origin - a;
    let u = t.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = t.cross(e1);
    let v = direction.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let distance = e2.dot(q) * inv;
    (distance > 1e-9).then_some(distance)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_ray_selects_nearest_cube_face() {
        let scene = Scene::cube().unwrap();
        assert_eq!(scene.edge_lines.len(), 24);
        assert_eq!(scene.document.objects().len(), 1);
        assert_eq!(scene.source_shape().vertices().len(), 8);
        let hit = scene.pick(DVec3::new(0.0, -2.0, 0.25), DVec3::Y).unwrap();
        assert!(hit.distance(DVec3::new(0.0, -0.25, 0.25)) < 1e-10);
        assert!(scene.pick(DVec3::splat(2.0), DVec3::Z).is_none());
    }
}
