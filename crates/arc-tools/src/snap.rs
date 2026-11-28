use arc_document::{Document, Geometry};
use glam::{DVec2, DVec3};

use crate::{SnapCandidate, SnapGeometryKind, SnapRequest, SnapService, SnapView, ViewportRay};

/// Stateless source-vertex snapping for exact CAD and imported mesh objects.
///
/// Source vertices determine the measured point. Derived triangles are used
/// only to reject vertices hidden behind an opaque surface.
#[derive(Clone, Copy, Debug, Default)]
pub struct DocumentVertexSnapService;

impl DocumentVertexSnapService {
    pub fn resolve_candidate(
        candidate: SnapCandidate,
        document: &Document,
    ) -> Option<SnapCandidate> {
        let object = document.object(candidate.object)?;
        let geometry_kind = match object.geometry() {
            Geometry::Exact(_) => SnapGeometryKind::ExactVertex,
            Geometry::Mesh(_) => SnapGeometryKind::MeshVertex,
        };
        if geometry_kind != candidate.geometry_kind {
            return None;
        }
        let world_position = object
            .source_vertices_world()
            .get(candidate.source_index as usize)
            .copied()?;
        Some(SnapCandidate {
            world_position,
            ..candidate
        })
    }
}

impl SnapService for DocumentVertexSnapService {
    fn snap_vertex(&self, request: &SnapRequest, document: &Document) -> Option<SnapCandidate> {
        if !request.screen.is_finite()
            || !request.ray.origin.is_finite()
            || !request.ray.direction.is_finite()
            || !request.view.world_to_clip.is_finite()
            || !valid_viewport(request.view.viewport_size)
            || !request.radius_logical_px.is_finite()
            || request.radius_logical_px < 0.0
        {
            return None;
        }

        let mut best = None;
        for object in document.objects() {
            let geometry_kind = match object.geometry() {
                Geometry::Exact(_) => SnapGeometryKind::ExactVertex,
                Geometry::Mesh(_) => SnapGeometryKind::MeshVertex,
            };
            for (source_index, world_position) in
                object.source_vertices_world().into_iter().enumerate()
            {
                let Some((screen, depth)) = project(world_position, request.view) else {
                    continue;
                };
                let screen_distance = screen.distance(request.screen);
                if screen_distance > f64::from(request.radius_logical_px) {
                    continue;
                }
                let visible = vertex_is_visible(world_position, screen, request.view, document);
                if !visible && !request.include_occluded {
                    continue;
                }
                let Ok(source_index) = u32::try_from(source_index) else {
                    continue;
                };
                let candidate = SnapCandidate {
                    object: object.id(),
                    geometry_kind,
                    source_index,
                    world_position,
                    screen_distance_logical_px: screen_distance as f32,
                    depth,
                    visible,
                };
                if is_better(candidate, best) {
                    best = Some(candidate);
                }
            }
        }
        best
    }
}

fn valid_viewport(viewport: DVec2) -> bool {
    viewport.is_finite() && viewport.x > 0.0 && viewport.y > 0.0
}

fn project(position: DVec3, view: SnapView) -> Option<(DVec2, f64)> {
    let clip = view.world_to_clip.project_point3(position);
    if !clip.is_finite() || !(0.0..=1.0).contains(&clip.z) {
        return None;
    }
    let screen = DVec2::new(
        (clip.x + 1.0) * 0.5 * view.viewport_size.x,
        (1.0 - clip.y) * 0.5 * view.viewport_size.y,
    );
    screen.is_finite().then_some((screen, clip.z))
}

fn ray_for_screen(screen: DVec2, view: SnapView) -> Option<ViewportRay> {
    let ndc = DVec2::new(
        2.0 * screen.x / view.viewport_size.x - 1.0,
        1.0 - 2.0 * screen.y / view.viewport_size.y,
    );
    let inverse = view.world_to_clip.inverse();
    if !inverse.is_finite() {
        return None;
    }
    let near = inverse.project_point3(ndc.extend(0.0));
    let far = inverse.project_point3(ndc.extend(1.0));
    let direction = (far - near).try_normalize()?;
    (near.is_finite() && far.is_finite()).then_some(ViewportRay {
        origin: near,
        direction,
    })
}

fn vertex_is_visible(position: DVec3, screen: DVec2, view: SnapView, document: &Document) -> bool {
    let Some(ray) = ray_for_screen(screen, view) else {
        return false;
    };
    let vertex_distance = (position - ray.origin).dot(ray.direction);
    if vertex_distance < 0.0 {
        return false;
    }
    let tolerance = (vertex_distance.abs() * 1.0e-8).max(1.0e-7);
    for object in document.objects() {
        let mesh = object.geometry().derive_display_mesh();
        let transform = object.transform();
        for indices in mesh.triangle_indices.as_chunks::<3>().0 {
            let a = transform.transform_point(mesh.positions[indices[0] as usize]);
            let b = transform.transform_point(mesh.positions[indices[1] as usize]);
            let c = transform.transform_point(mesh.positions[indices[2] as usize]);
            if let Some(distance) = ray_triangle(ray, a, b, c)
                && distance < vertex_distance - tolerance
            {
                return false;
            }
        }
    }
    true
}

fn ray_triangle(ray: ViewportRay, a: DVec3, b: DVec3, c: DVec3) -> Option<f64> {
    let edge_ab = b - a;
    let edge_ac = c - a;
    let cross = ray.direction.cross(edge_ac);
    let determinant = edge_ab.dot(cross);
    if determinant.abs() < 1.0e-12 {
        return None;
    }
    let inverse = determinant.recip();
    let relative = ray.origin - a;
    let u = relative.dot(cross) * inverse;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let side = relative.cross(edge_ab);
    let v = ray.direction.dot(side) * inverse;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let distance = edge_ac.dot(side) * inverse;
    (distance > 1.0e-9).then_some(distance)
}

fn is_better(candidate: SnapCandidate, current: Option<SnapCandidate>) -> bool {
    let Some(current) = current else {
        return true;
    };
    candidate
        .screen_distance_logical_px
        .total_cmp(&current.screen_distance_logical_px)
        .then_with(|| current.visible.cmp(&candidate.visible))
        .then_with(|| candidate.depth.total_cmp(&current.depth))
        .is_lt()
}

#[cfg(test)]
mod tests {
    use arc_document::{Document, MeshGeometry, Transform};
    use arc_geometry::Shape;
    use glam::{DAffine3, DMat4, DQuat};

    use super::*;

    fn front_view() -> SnapView {
        SnapView {
            world_to_clip: DMat4::orthographic_rh(-1.0, 1.0, -1.0, 1.0, 0.1, 10.0)
                * DMat4::look_at_rh(
                    DVec3::new(0.0, -2.0, 0.25),
                    DVec3::new(0.0, 0.0, 0.25),
                    DVec3::Z,
                ),
            viewport_size: DVec2::splat(800.0),
        }
    }

    fn request(screen: DVec2, include_occluded: bool) -> SnapRequest {
        SnapRequest {
            screen,
            ray: ray_for_screen(screen, front_view()).unwrap(),
            view: front_view(),
            radius_logical_px: 12.0,
            include_occluded,
        }
    }

    #[test]
    fn exact_snap_uses_world_transform_and_rejects_occluded_back_vertex() {
        let mut document = Document::default();
        let transform = Transform::from_affine(DAffine3::from_scale_rotation_translation(
            DVec3::new(2.0, 1.0, 1.0),
            DQuat::IDENTITY,
            DVec3::X,
        ))
        .unwrap();
        let object = document
            .insert_exact("Cube", Shape::cube(0.5).unwrap(), transform, None)
            .unwrap();
        let front = DVec3::new(0.5, -0.25, 0.0);
        let screen = project(front, front_view()).unwrap().0;

        let candidate = DocumentVertexSnapService
            .snap_vertex(&request(screen, false), &document)
            .unwrap();

        assert_eq!(candidate.object, object);
        assert_eq!(candidate.geometry_kind, SnapGeometryKind::ExactVertex);
        assert!(candidate.visible);
        assert!(candidate.world_position.distance(front) < 1.0e-12);
    }

    #[test]
    fn back_vertex_is_occluded_by_front_surface() {
        let mut document = Document::default();
        document
            .insert_exact("Cube", Shape::cube(0.5).unwrap(), Transform::IDENTITY, None)
            .unwrap();
        let back = DVec3::new(-0.25, 0.25, 0.0);
        let screen = project(back, front_view()).unwrap().0;
        assert!(!vertex_is_visible(back, screen, front_view(), &document));
        let visible = DocumentVertexSnapService
            .snap_vertex(&request(screen, false), &document)
            .unwrap();

        assert!(visible.visible);
        assert_eq!(visible.world_position.y, -0.25);
    }

    #[test]
    fn occluded_candidate_is_available_only_when_requested() {
        let mut document = Document::default();
        let occluder = MeshGeometry::new(
            vec![
                DVec3::new(-1.0, -0.25, -1.0),
                DVec3::new(1.0, -0.25, -1.0),
                DVec3::new(0.0, -0.25, 1.0),
            ],
            vec![0, 1, 2],
            None,
        )
        .unwrap();
        document
            .insert_mesh("Occluder", occluder, Transform::IDENTITY, None)
            .unwrap();
        let hidden = DVec3::new(0.0, 0.25, 0.25);
        let hidden_mesh = MeshGeometry::new(
            vec![hidden, hidden + DVec3::X * 0.2, hidden + DVec3::Z * 0.2],
            vec![0, 1, 2],
            None,
        )
        .unwrap();
        document
            .insert_mesh("Hidden", hidden_mesh, Transform::IDENTITY, None)
            .unwrap();
        let screen = project(hidden, front_view()).unwrap().0;

        assert!(
            DocumentVertexSnapService
                .snap_vertex(&request(screen, false), &document)
                .is_none()
        );
        let candidate = DocumentVertexSnapService
            .snap_vertex(&request(screen, true), &document)
            .unwrap();
        assert!(!candidate.visible);
        assert_eq!(candidate.world_position, hidden);
    }

    #[test]
    fn mesh_snap_uses_source_vertices_not_triangle_samples() {
        let mut document = Document::default();
        let source = DVec3::new(0.125, -0.1, 0.2);
        let mesh = MeshGeometry::new(
            vec![source, source + DVec3::X * 0.2, source + DVec3::Z * 0.2],
            vec![0, 1, 2],
            None,
        )
        .unwrap();
        document
            .insert_mesh("Mesh", mesh, Transform::IDENTITY, None)
            .unwrap();
        let screen = project(source, front_view()).unwrap().0;

        let candidate = DocumentVertexSnapService
            .snap_vertex(&request(screen, false), &document)
            .unwrap();

        assert_eq!(candidate.geometry_kind, SnapGeometryKind::MeshVertex);
        assert_eq!(candidate.source_index, 0);
        assert_eq!(candidate.world_position, source);
    }

    #[test]
    fn candidate_revalidation_tracks_transform_and_deletion() {
        let mut document = Document::default();
        let source = DVec3::new(0.125, -0.1, 0.2);
        let mesh = MeshGeometry::new(
            vec![source, source + DVec3::X * 0.2, source + DVec3::Z * 0.2],
            vec![0, 1, 2],
            None,
        )
        .unwrap();
        let object = document
            .insert_mesh("Mesh", mesh, Transform::IDENTITY, None)
            .unwrap();
        let screen = project(source, front_view()).unwrap().0;
        let candidate = DocumentVertexSnapService
            .snap_vertex(&request(screen, false), &document)
            .unwrap();
        let moved = Transform::from_affine(DAffine3::from_translation(DVec3::X)).unwrap();
        document.set_transform(object, moved).unwrap();

        let resolved = DocumentVertexSnapService::resolve_candidate(candidate, &document).unwrap();
        assert_eq!(resolved.world_position, source + DVec3::X);

        document.remove_object(object).unwrap();
        assert!(DocumentVertexSnapService::resolve_candidate(candidate, &document).is_none());
    }
}
