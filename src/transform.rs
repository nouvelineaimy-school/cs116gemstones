/// Transform describes how a Shape is transformed, through translation,
/// rotation, and scaling.
use glam::{Mat4, Vec3};

/// Transform struct
/// translate - where the shape is
/// rotate - rotation about the x, y, z axes, in degrees
/// scale - stretch along x, y, z
#[derive(Clone)]
pub struct Transform {
    pub translate: Vec3,
    pub rotate: Vec3,
    pub scale: Vec3,
    matrix: Mat4,
    inv: Mat4,
}

impl Transform {
    /// The Struct for Transform
    // Includes the model matrix (frame to world):
    //  scale first, then rotate, then translate
    pub fn new(translate: Vec3, rotate: Vec3, scale: Vec3) -> Self {
        let t = Mat4::from_translation(translate);
        let rx = Mat4::from_rotation_x(rotate.x.to_radians());
        let ry = Mat4::from_rotation_y(rotate.y.to_radians());
        let rz = Mat4::from_rotation_z(rotate.z.to_radians());
        let s = Mat4::from_scale(scale);
        let matrix = t * rz * ry * rx * s;
        Transform{ translate, rotate, scale, matrix, inv: matrix.inverse() }
    }

    /// Identity transformation that does nothing.
    /// Translates by 0, rotates by 0 degrees, and scales by 1.
    pub fn identity() -> Transform {
        Self::new(Vec3::new(0.0, 0.0, 0.0), 
        Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0))
    }

    /// Getter for the model matrix
    pub fn matrix(&self) -> Mat4 {
        self.matrix
    }

    /// Getter for the inverse
    pub fn inverse(&self) -> Mat4 {
        self.inv
    }

    /// Moves a point (like a ray origin) into local frame
    /// p - the point
    /// Returns the point in the local frame
    pub fn worldp_local(&self, p: Vec3) -> Vec3 {
        self.inverse().transform_point3(p)
    }

    /// Moves a direction (like a ray direction) into local frame
    /// v - the vector
    /// Returns the vector in the local frame
    pub fn worldv_local(&self, v: Vec3) -> Vec3 {
        self.inverse().transform_vector3(v)
    }

    /// local normal -> world normal
    /// n - the normal
    /// Returns n as the world normal
    pub fn normal_to_world(&self, n: Vec3) -> Vec3 {
        self.inverse().transpose().transform_vector3(n).normalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: Vec3) -> bool {
        a.abs_diff_eq(b, 1e-3)
    }

    #[test]
    fn identity_changes_nothing() {
        let t = Transform::identity();
        let p = Vec3::new(1.0, -2.0, 3.0);
        assert!(close(t.worldp_local(p), p));
        assert!(close(t.worldv_local(p), p));
        assert!(close(t.normal_to_world(Vec3::new(0.0, 1.0, 0.0)), Vec3::new(0.0, 1.0, 0.0)));
    }

    #[test]
    fn translation_moves_points_but_not_directions() {
        let t = Transform::new(Vec3::new(1.0, 2.0, 3.0), Vec3::ZERO, Vec3::ONE);
        // the shape's origin sits at (1,2,3), so that world point is (0,0,0) locally
        assert!(close(t.worldp_local(Vec3::new(1.0, 2.0, 3.0)), Vec3::ZERO));
        assert!(close(t.worldp_local(Vec3::new(2.0, 2.0, 3.0)), Vec3::new(1.0, 0.0, 0.0)));
        // directions ignore translation
        assert!(close(t.worldv_local(Vec3::new(1.0, 2.0, 3.0)), Vec3::new(1.0, 2.0, 3.0)));
    }

    #[test]
    fn scale_shrinks_points_and_directions_into_local_frame() {
        let t = Transform::new(Vec3::ZERO, Vec3::ZERO, Vec3::new(2.0, 2.0, 2.0));
        assert!(close(t.worldp_local(Vec3::new(2.0, 4.0, 6.0)), Vec3::new(1.0, 2.0, 3.0)));
        assert!(close(t.worldv_local(Vec3::new(2.0, 0.0, 0.0)), Vec3::new(1.0, 0.0, 0.0)));
    }

    #[test]
    fn rotation_is_in_degrees_and_undone_by_the_inverse() {
        // rotating 90 degrees about z sends local (1,0,0) to world (0,1,0)
        let rz = Transform::new(Vec3::ZERO, Vec3::new(0.0, 0.0, 90.0), Vec3::ONE);
        assert!(close(rz.worldp_local(Vec3::new(0.0, 1.0, 0.0)), Vec3::new(1.0, 0.0, 0.0)));

        // rotating 90 degrees about x sends local (0,1,0) to world (0,0,1)
        let rx = Transform::new(Vec3::ZERO, Vec3::new(90.0, 0.0, 0.0), Vec3::ONE);
        assert!(close(rx.worldv_local(Vec3::new(0.0, 0.0, 1.0)), Vec3::new(0.0, 1.0, 0.0)));
    }

    #[test]
    fn model_matrix_scales_then_rotates_then_translates() {
        let t = Transform::new(
            Vec3::new(10.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 90.0),
            Vec3::new(2.0, 1.0, 1.0),
        );
        // (1,0,0) -> scale -> (2,0,0) -> rotate z 90 -> (0,2,0) -> translate -> (10,2,0)
        let world = t.matrix().transform_point3(Vec3::new(1.0, 0.0, 0.0));
        assert!(close(world, Vec3::new(10.0, 2.0, 0.0)));
        // and the inverse takes it back
        assert!(close(t.worldp_local(world), Vec3::new(1.0, 0.0, 0.0)));
    }

    #[test]
    fn matrix_times_inverse_is_identity() {
        let t = Transform::new(
            Vec3::new(1.0, -2.0, 3.0),
            Vec3::new(30.0, 45.0, 60.0),
            Vec3::new(2.0, 0.5, 3.0),
        );
        assert!((t.matrix() * t.inverse()).abs_diff_eq(Mat4::IDENTITY, 1e-4));
    }

    #[test]
    fn point_round_trips_through_a_general_transform() {
        let t = Transform::new(
            Vec3::new(1.0, -2.0, 3.0),
            Vec3::new(30.0, 45.0, 60.0),
            Vec3::new(2.0, 0.5, 3.0),
        );
        let p = Vec3::new(0.3, -1.2, 4.4);
        let world = t.matrix().transform_point3(p);
        assert!(close(t.worldp_local(world), p));
    }

    #[test]
    fn normal_stays_perpendicular_under_non_uniform_scale() {
        // surface tangent (1,-1,0) with normal (1,1,0) in the local frame
        let t = Transform::new(Vec3::ZERO, Vec3::ZERO, Vec3::new(2.0, 1.0, 1.0));
        let tangent_world = t.matrix().transform_vector3(Vec3::new(1.0, -1.0, 0.0));
        let normal_world = t.normal_to_world(Vec3::new(1.0, 1.0, 0.0).normalize());
        // the world normal must still be perpendicular to the world tangent
        assert!(normal_world.dot(tangent_world).abs() < 1e-4);
    }

    #[test]
    fn world_normal_is_unit_length() {
        let t = Transform::new(
            Vec3::new(5.0, 0.0, 0.0),
            Vec3::new(10.0, 20.0, 30.0),
            Vec3::new(3.0, 0.2, 1.5),
        );
        let n = t.normal_to_world(Vec3::new(0.3, 0.8, -0.5));
        assert!((n.length() - 1.0).abs() < 1e-4);
    }
}