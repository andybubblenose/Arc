//! Owned exact OCCT shapes behind a narrow, exception-safe C ABI.
use std::{
    ffi::{CStr, c_char, c_void},
    marker::PhantomData,
    ptr::NonNull,
    rc::Rc,
};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

unsafe extern "C" {
    fn arc_occt_version() -> *const c_char;
    fn arc_last_error() -> *const c_char;
    fn arc_make_box(side: f64) -> *mut c_void;
    fn arc_make_nurbs_patch() -> *mut c_void;
    fn arc_visible_edge_lines(
        shape: *const c_void,
        eye_x: f64,
        eye_y: f64,
        eye_z: f64,
        target_x: f64,
        target_y: f64,
        target_z: f64,
        up_x: f64,
        up_y: f64,
        up_z: f64,
        perspective: bool,
    ) -> *mut c_void;
    fn arc_shape_free(shape: *mut c_void);
    fn arc_line_set_free(lines: *mut c_void);
    fn arc_line_set_point_count(lines: *const c_void) -> usize;
    fn arc_line_set_points(lines: *const c_void) -> *const Point3;
    fn arc_triangle_point_count(shape: *const c_void) -> usize;
    fn arc_triangle_points(shape: *const c_void) -> *const Point3;
    fn arc_triangle_normal_count(shape: *const c_void) -> usize;
    fn arc_triangle_normals(shape: *const c_void) -> *const Point3;
    fn arc_edge_line_point_count(shape: *const c_void) -> usize;
    fn arc_edge_line_points(shape: *const c_void) -> *const Point3;
    fn arc_vertex_count(shape: *const c_void) -> usize;
    fn arc_vertices(shape: *const c_void) -> *const Point3;
    fn arc_volume(shape: *const c_void) -> f64;
}

#[derive(Debug)]
pub struct GeometryError(pub String);
impl std::fmt::Display for GeometryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for GeometryError {}

/// The exact shape and its derived tessellation share one lifetime. Not Send/Sync:
/// future background workers must own their kernel handles on their worker thread.
pub struct Shape {
    handle: NonNull<c_void>,
    _thread_bound: PhantomData<Rc<()>>,
}

fn last_error() -> GeometryError {
    // SAFETY: the bridge returns a thread-local NUL-terminated buffer, copied immediately.
    GeometryError(
        unsafe { CStr::from_ptr(arc_last_error()) }
            .to_string_lossy()
            .into_owned(),
    )
}
pub fn kernel_version() -> &'static str {
    // SAFETY: the version is an immutable static NUL-terminated string.
    unsafe { CStr::from_ptr(arc_occt_version()) }
        .to_str()
        .unwrap_or("unknown")
}
impl Shape {
    fn from_raw(raw: *mut c_void) -> Result<Self, GeometryError> {
        NonNull::new(raw)
            .map(|handle| Self {
                handle,
                _thread_bound: PhantomData,
            })
            .ok_or_else(last_error)
    }
    pub fn cube(side_m: f64) -> Result<Self, GeometryError> {
        // SAFETY: the bridge validates all inputs and returns a unique owned handle or null.
        Self::from_raw(unsafe { arc_make_box(side_m) })
    }
    pub fn nurbs_patch() -> Result<Self, GeometryError> {
        // SAFETY: the bridge returns a unique owned handle or null, containing all exceptions.
        Self::from_raw(unsafe { arc_make_nurbs_patch() })
    }
    pub fn triangle_points(&self) -> &[Point3] {
        // SAFETY: a successfully constructed handle has a non-empty immutable vector;
        // its allocation is owned by self and cannot change while borrowed.
        unsafe {
            std::slice::from_raw_parts(
                arc_triangle_points(self.handle.as_ptr()),
                arc_triangle_point_count(self.handle.as_ptr()),
            )
        }
    }
    /// Smooth nodal normals parallel to `triangle_points`. OCCT computes them
    /// within each CAD face, so hard topological face boundaries stay split.
    pub fn triangle_normals(&self) -> &[Point3] {
        // SAFETY: the normal vector is immutable, owned by self, and populated
        // in lockstep with the triangle-point vector during construction.
        unsafe {
            std::slice::from_raw_parts(
                arc_triangle_normals(self.handle.as_ptr()),
                arc_triangle_normal_count(self.handle.as_ptr()),
            )
        }
    }
    /// Consecutive point pairs representing only OCCT topological edges.
    pub fn edge_line_points(&self) -> &[Point3] {
        // SAFETY: a successfully constructed handle has a non-empty immutable vector;
        // its allocation is owned by self and cannot change while borrowed.
        unsafe {
            std::slice::from_raw_parts(
                arc_edge_line_points(self.handle.as_ptr()),
                arc_edge_line_point_count(self.handle.as_ptr()),
            )
        }
    }
    pub fn vertices(&self) -> &[Point3] {
        // SAFETY: bridge access uses a live handle. Zero length is handled separately
        // because an empty C++ vector is allowed to have a null data pointer.
        unsafe {
            let len = arc_vertex_count(self.handle.as_ptr());
            if len == 0 {
                &[]
            } else {
                std::slice::from_raw_parts(arc_vertices(self.handle.as_ptr()), len)
            }
        }
    }
    pub fn volume(&self) -> Result<f64, GeometryError> {
        // SAFETY: live immutable handle; exceptions become a NaN sentinel.
        let result = unsafe { arc_volume(self.handle.as_ptr()) };
        if result.is_finite() {
            Ok(result)
        } else {
            Err(last_error())
        }
    }
    /// Visible portions of topological edges, classified by OCCT's polygonal
    /// hidden-line-removal algorithm for the supplied camera.
    pub fn visible_edge_line_points(
        &self,
        eye: Point3,
        target: Point3,
        up: Point3,
        perspective: bool,
    ) -> Result<Vec<Point3>, GeometryError> {
        // SAFETY: all values are copied into OCCT. The returned allocation has
        // a matching destroy function and is copied before it is released.
        let raw = unsafe {
            arc_visible_edge_lines(
                self.handle.as_ptr(),
                eye.x,
                eye.y,
                eye.z,
                target.x,
                target.y,
                target.z,
                up.x,
                up.y,
                up.z,
                perspective,
            )
        };
        let handle = NonNull::new(raw).ok_or_else(last_error)?;
        let len = unsafe { arc_line_set_point_count(handle.as_ptr()) };
        let points = unsafe {
            std::slice::from_raw_parts(arc_line_set_points(handle.as_ptr()), len).to_vec()
        };
        unsafe { arc_line_set_free(handle.as_ptr()) };
        Ok(points)
    }
}
impl Drop for Shape {
    fn drop(&mut self) {
        // SAFETY: the handle is unique and freed exactly once by its matching allocator.
        unsafe { arc_shape_free(self.handle.as_ptr()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_cube_has_expected_topology_volume_and_bounds() {
        let cube = Shape::cube(0.5).unwrap();
        assert_eq!(cube.vertices().len(), 8);
        assert_eq!(cube.triangle_points().len(), 36);
        assert_eq!(cube.triangle_normals().len(), 36);
        for normals in cube.triangle_normals().as_chunks::<3>().0 {
            let first = normals[0];
            assert!(normals[1..].iter().all(|normal| {
                (normal.x - first.x).abs() + (normal.y - first.y).abs() + (normal.z - first.z).abs()
                    < 1.0e-6
            }));
            let components = [first.x.abs(), first.y.abs(), first.z.abs()];
            assert_eq!(
                components
                    .iter()
                    .filter(|component| (**component - 1.0).abs() < 1.0e-6)
                    .count(),
                1,
                "cube normals must retain hard axis-aligned face boundaries"
            );
        }
        assert_eq!(cube.edge_line_points().len(), 24);
        assert!((cube.volume().unwrap() - 0.125).abs() < 1e-12);
        for p in cube.vertices() {
            assert!((p.x.abs() - 0.25).abs() < 1e-12);
            assert!((p.y.abs() - 0.25).abs() < 1e-12);
            assert!(p.z.abs() < 1e-12 || (p.z - 0.5).abs() < 1e-12);
        }
    }
    #[test]
    fn invalid_dimensions_return_errors_without_crossing_abi() {
        for side in [0.0, -0.5, f64::NAN, f64::INFINITY, 1e10] {
            assert!(Shape::cube(side).is_err());
        }
        assert!(Shape::cube(0.5).is_ok());
    }
    #[test]
    fn rational_surface_tessellates_and_retains_curvature() {
        let patch = Shape::nurbs_patch().unwrap();
        assert_eq!(patch.vertices().len(), 4);
        assert!(patch.triangle_points().len() > 6);
        assert!(patch.edge_line_points().len() >= 8);
        assert_eq!(patch.edge_line_points().len() % 2, 0);
        assert!(
            patch
                .triangle_points()
                .iter()
                .all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite())
        );
        assert!(patch.triangle_points().iter().any(|p| p.z > 0.1));
        assert_eq!(
            patch.triangle_normals().len(),
            patch.triangle_points().len()
        );
        assert!(
            patch
                .triangle_normals()
                .as_chunks::<3>()
                .0
                .iter()
                .any(|triangle| {
                    let a = triangle[0];
                    triangle[1..].iter().any(|normal| {
                        (normal.x - a.x).abs() + (normal.y - a.y).abs() + (normal.z - a.z).abs()
                            > 1.0e-4
                    })
                })
        );
    }
    #[test]
    fn occt_hlr_returns_visible_cube_edge_segments() {
        let cube = Shape::cube(0.5).unwrap();
        let front = cube
            .visible_edge_line_points(
                Point3 {
                    x: 0.0,
                    y: -2.0,
                    z: 0.25,
                },
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.25,
                },
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                true,
            )
            .unwrap();
        assert_eq!(front.len(), 8, "only the four front edges are visible");
        assert!(
            front.iter().all(|point| (point.y + 0.25).abs() < 1e-12),
            "HLR must return the face nearest the camera, not the back face: {front:?}"
        );
        let lines = cube
            .visible_edge_line_points(
                Point3 {
                    x: 1.4,
                    y: -1.8,
                    z: 1.3,
                },
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.25,
                },
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                true,
            )
            .unwrap();
        assert!(!lines.is_empty());
        assert_eq!(lines.len() % 2, 0);
        assert!(
            lines
                .iter()
                .all(|point| { point.x.is_finite() && point.y.is_finite() && point.z.is_finite() })
        );
        assert!(lines.len() < cube.edge_line_points().len());
    }
}
