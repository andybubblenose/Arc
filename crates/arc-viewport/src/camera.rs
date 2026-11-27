use arc_scene::Bounds;
use glam::{DMat4, DQuat, DVec2, DVec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandardView {
    Top,
    Front,
    Right,
    Iso,
}
impl StandardView {
    pub const ALL: [Self; 4] = [Self::Top, Self::Front, Self::Right, Self::Iso];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Top => "Top",
            Self::Front => "Front",
            Self::Right => "Right",
            Self::Iso => "Iso",
        }
    }

    fn eye_direction(self) -> DVec3 {
        match self {
            Self::Top => DVec3::Z,
            Self::Front => -DVec3::Y,
            Self::Right => DVec3::X,
            Self::Iso => DVec3::new(1.0, -1.0, 1.0).normalize(),
        }
    }

    fn up(self) -> DVec3 {
        match self {
            Self::Top => DVec3::Y,
            Self::Front | Self::Right | Self::Iso => DVec3::Z,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Camera {
    pub eye: DVec3,
    pub target: DVec3,
    pub focal_mm: f64,
    pub orthographic: bool,
    pub ortho_height: f64,
    orbit_pivot: DVec3,
    view_up: DVec3,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            eye: DVec3::new(1.4, -1.8, 1.3),
            target: DVec3::new(0.0, 0.0, 0.25),
            focal_mm: 35.0,
            orthographic: false,
            ortho_height: 1.5,
            orbit_pivot: DVec3::ZERO,
            view_up: DVec3::Z,
        }
    }
}
impl Camera {
    pub fn forward(&self) -> DVec3 {
        (self.target - self.eye).normalize()
    }
    pub fn right(&self) -> DVec3 {
        self.forward()
            .cross(self.view_up)
            .try_normalize()
            .unwrap_or_else(|| self.forward().cross(DVec3::Y).normalize_or(DVec3::X))
    }
    pub fn up(&self) -> DVec3 {
        self.right().cross(self.forward()).normalize()
    }
    pub fn horizontal_fov(&self) -> f64 {
        2.0 * (18.0 / self.focal_mm).atan()
    }
    pub fn vertical_fov(&self, aspect: f64) -> f64 {
        2.0 * (18.0 / self.focal_mm / aspect.max(0.01)).atan()
    }
    pub fn set_focal_length(&mut self, mm: f64) {
        if mm.is_finite() {
            self.focal_mm = mm.clamp(5.0, 1000.0);
        }
    }
    pub fn fit(&mut self, bounds: Bounds, aspect: f64) {
        let radius = bounds.radius().max(0.01);
        let angle = self.vertical_fov(aspect).min(self.horizontal_fov()) * 0.5;
        let distance = radius / angle.sin() * 1.25;
        let backward = -self.forward();
        self.target = bounds.center();
        self.eye = self.target + backward * distance;
        self.orbit_pivot = self.target;
        self.ortho_height = radius * 2.5 / aspect.clamp(0.01, 1.0);
    }
    pub fn fit_optional(&mut self, bounds: Option<Bounds>, aspect: f64) {
        if let Some(bounds) = bounds {
            self.fit(bounds, aspect);
        } else {
            *self = Self::default();
        }
    }
    pub fn set_standard_view(&mut self, view: StandardView, bounds: Bounds, aspect: f64) {
        let center = bounds.center();
        self.target = center;
        self.eye = center + view.eye_direction();
        self.view_up = view.up();
        self.orbit_pivot = center;
        self.fit(bounds, aspect);
    }
    pub fn begin_orbit(&mut self, pivot: DVec3) {
        self.orbit_pivot = pivot;
    }
    pub fn orbit(&mut self, delta: DVec2) {
        let elevation = (-self.forward().z).asin();
        let pitch = (elevation + delta.y * 0.006).clamp(-1.553, 1.553) - elevation;
        let yaw = DQuat::from_axis_angle(DVec3::Z, -delta.x * 0.006);
        let pitch_rotation = DQuat::from_axis_angle(self.right(), -pitch);
        let rotation = yaw * pitch_rotation;
        self.eye = self.orbit_pivot + rotation * (self.eye - self.orbit_pivot);
        self.target = self.orbit_pivot + rotation * (self.target - self.orbit_pivot);
        if self.forward().cross(DVec3::Z).length_squared() > 1e-10 {
            self.view_up = DVec3::Z;
        }
    }
    pub fn pan(&mut self, delta: DVec2, viewport: DVec2) {
        let height = if self.orthographic {
            self.ortho_height
        } else {
            2.0 * self.eye.distance(self.target)
                * (self.vertical_fov(viewport.x / viewport.y) * 0.5).tan()
        };
        let translation =
            (-self.right() * delta.x + self.up() * delta.y) * height / viewport.y.max(1.0);
        self.eye += translation;
        self.target += translation;
        self.orbit_pivot += translation;
    }
    pub fn zoom(&mut self, delta: f64, anchor: DVec3) {
        let old_distance = self.eye.distance(self.target).max(1e-8);
        let requested = (-delta * 0.002).exp();
        let factor = (old_distance * requested).clamp(1e-4, 1e8) / old_distance;
        if self.orthographic {
            let old_height = self.ortho_height;
            self.ortho_height = (old_height * requested).clamp(1e-4, 1e8);
            let shift = (anchor - self.target) * (1.0 - self.ortho_height / old_height);
            let shift = shift - self.forward() * shift.dot(self.forward());
            self.eye += shift;
            self.target += shift;
        } else {
            self.eye = anchor + (self.eye - anchor) * factor;
            self.target = anchor + (self.target - anchor) * factor;
        }
    }
    pub fn matrix(&self, aspect: f64, bounds: Bounds) -> DMat4 {
        let depth = (bounds.center() - self.eye).dot(self.forward());
        let radius = bounds.radius().max(0.01);
        let far = (depth + radius * 4.0)
            .max(self.eye.distance(self.target) * 2.0)
            .max(1.0);
        let near = ((depth - radius * 1.5).max(far * 1e-6))
            .min(far * 0.5)
            .max(1e-6);
        let projection = if self.orthographic {
            let y = self.ortho_height * 0.5;
            DMat4::orthographic_rh(-y * aspect, y * aspect, -y, y, near, far)
        } else {
            DMat4::perspective_rh(self.vertical_fov(aspect), aspect, near, far)
        };
        projection * DMat4::look_at_rh(self.eye, self.target, self.up())
    }
    /// Pointer coordinates and viewport size are both in logical pixels, origin at top left.
    pub fn ray(&self, pointer: DVec2, viewport: DVec2, bounds: Bounds) -> (DVec3, DVec3) {
        let ndc = DVec2::new(
            2.0 * pointer.x / viewport.x - 1.0,
            1.0 - 2.0 * pointer.y / viewport.y,
        );
        let inverse = self.matrix(viewport.x / viewport.y, bounds).inverse();
        let near = inverse.project_point3(ndc.extend(0.0));
        let far = inverse.project_point3(ndc.extend(1.0));
        (
            if self.orthographic { near } else { self.eye },
            (far - near).normalize(),
        )
    }
    pub fn target_plane_anchor(&self, origin: DVec3, direction: DVec3) -> DVec3 {
        let denominator = direction.dot(self.forward());
        if denominator.abs() < 1e-8 {
            return self.target;
        }
        let distance = (self.target - origin).dot(self.forward()) / denominator;
        if distance > 0.0 {
            origin + direction * distance
        } else {
            self.target
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bounds() -> Bounds {
        Bounds {
            min: DVec3::new(-0.25, -0.25, 0.0),
            max: DVec3::new(0.25, 0.25, 0.5),
        }
    }
    #[test]
    fn focal_length_changes_projection_not_pose() {
        let mut c = Camera::default();
        let eye = c.eye;
        let target = c.target;
        let before = c.horizontal_fov();
        c.set_focal_length(70.0);
        assert!(c.horizontal_fov() < before);
        assert_eq!(eye, c.eye);
        assert_eq!(target, c.target);
        c.set_focal_length(f64::NAN);
        assert_eq!(c.focal_mm, 70.0);
    }
    #[test]
    fn fit_frames_all_corners_in_wide_and_tall_viewports() {
        for aspect in [0.3, 1.0, 3.0] {
            let mut c = Camera::default();
            c.fit(bounds(), aspect);
            for x in [-0.25, 0.25] {
                for y in [-0.25, 0.25] {
                    for z in [0.0, 0.5] {
                        let p = c
                            .matrix(aspect, bounds())
                            .project_point3(DVec3::new(x, y, z));
                        assert!(
                            p.x.abs() < 1.0 && p.y.abs() < 1.0 && (0.0..=1.0).contains(&p.z),
                            "{p:?}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn cursor_zoom_keeps_anchor_screen_position() {
        let mut c = Camera::default();
        let anchor = DVec3::new(0.2, 0.0, 0.2);
        let before = c.matrix(1.5, bounds()).project_point3(anchor);
        c.zoom(120.0, anchor);
        let after = c.matrix(1.5, bounds()).project_point3(anchor);
        assert!(before.truncate().distance(after.truncate()) < 1e-10);
    }
    #[test]
    fn orbit_pivot_does_not_jump_and_pan_preserves_direction() {
        let mut c = Camera::default();
        let eye = c.eye;
        c.begin_orbit(DVec3::new(0.25, 0.25, 0.5));
        assert_eq!(c.eye, eye);
        let distance = c.eye.distance(c.orbit_pivot);
        c.orbit(DVec2::new(50.0, 20.0));
        assert!((c.eye.distance(c.orbit_pivot) - distance).abs() < 1e-10);
        let direction = c.forward();
        c.pan(DVec2::new(30.0, -12.0), DVec2::new(900.0, 600.0));
        assert!(c.forward().distance(direction) < 1e-12);
    }
    #[test]
    fn orbit_at_poles_and_extreme_zoom_remains_finite() {
        let mut c = Camera::default();
        c.begin_orbit(c.target);
        for _ in 0..100 {
            c.orbit(DVec2::new(10.0, 100.0));
        }
        c.zoom(10000.0, c.target);
        assert!(c.matrix(1.0, bounds()).is_finite());
        let (o, d) = c.ray(DVec2::splat(300.0), DVec2::splat(600.0), bounds());
        assert!(o.is_finite() && d.is_finite());
    }
    #[test]
    fn standard_views_frame_the_model_and_keep_projection_mode() {
        for orthographic in [false, true] {
            for view in StandardView::ALL {
                let mut c = Camera {
                    orthographic,
                    ..Default::default()
                };
                c.set_standard_view(view, bounds(), 1.6);
                assert_eq!(c.orthographic, orthographic);
                assert!(c.matrix(1.6, bounds()).is_finite(), "{view:?}");
                assert!(c.right().is_finite() && c.up().is_finite(), "{view:?}");
                assert!(c.target.distance(bounds().center()) < 1e-12);
            }
        }
    }
    #[test]
    fn fit_handles_empty_and_distant_scenes() {
        let mut c = Camera::default();
        c.zoom(500.0, c.target);
        c.fit_optional(None, 1.0);
        assert_eq!(c.eye, Camera::default().eye);
        assert_eq!(c.target, Camera::default().target);

        let distant = Bounds {
            min: DVec3::new(1.0e9 - 0.25, -1.0e9 - 0.25, 2.0e9),
            max: DVec3::new(1.0e9 + 0.25, -1.0e9 + 0.25, 2.0e9 + 0.5),
        };
        c.fit(distant, 1.0);
        assert!(c.eye.is_finite() && c.target.is_finite());
        for corner in [distant.min, distant.max] {
            let projected = c.matrix(1.0, distant).project_point3(corner);
            assert!(projected.is_finite());
            assert!(projected.x.abs() < 1.0 && projected.y.abs() < 1.0);
        }
    }
}
