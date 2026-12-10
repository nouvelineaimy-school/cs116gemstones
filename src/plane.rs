/// A Plane is a Shape. A Plane describes the characteristics of a
/// Plane and the hit logic of Planes.
use glam::Vec3;
use crate::material::Material;
use crate::shape::{LocalHit, Shape};
use crate::transform::Transform;

/// Struct for Plane
/// a - a point on the plane
/// n - the unit normal
/// transform - the transform on the plane
/// material - material of the plane
pub struct Plane {
    pub a: Vec3,
    pub n: Vec3,
    pub transform: Transform,
    pub material: Material,
}

impl Plane {
    /// Creates a new Plane
    /// a - a point on the plane
    /// n - the unit normal
    /// transform - the transform on the plane
    /// material - material of the plane
    pub fn new(a: Vec3, n: Vec3, transform: Transform, material: Material) -> Self {
        Plane { a, n: n.normalize(), transform, material }
    }
}

impl Shape for Plane {
    /// Getter for transform
    fn transform(&self) -> Transform {
        self.transform.clone()
    }
    ///Getter for material
    fn material(&self) -> Material {
        self.material.clone()
    }

    /// Checks if a ray hits the shape in local frame
    /// e - ray origin
    /// d - ray direction
    /// t_min - minimum hit distance
    /// t_max - maximum hit distance
    /// Returns None if it doesn't hit and Some(LocalHit) for the nearest t within range if it hits
    fn local_hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<LocalHit> {
        let denom = d.dot(self.n);
        if denom.abs() < 1e-6 { return None; } // parallel to the plane
        let t = (self.a - e).dot(self.n) / denom; // the whole solution
        if t < t_min || t > t_max { return None; } // behind us, or too far
        let n = if denom < 0.0 { self.n } else { -self.n }; // face the ray
        Some(LocalHit { t, n })
    }
}

// Generated tests
#[cfg(test)]
mod tests {
    use super::*;
 
    fn mat() -> Material {
        Material::new(Vec3::new(128.0, 128.0, 128.0), Vec3::ZERO, 1.0, Vec3::ZERO, Vec3::ZERO, 1.0)
    }
 
    fn close(a: Vec3, b: Vec3) -> bool {
        a.abs_diff_eq(b, 1e-3)
    }
 
    /// the ground: through the origin, facing up, no extra transform
    fn ground() -> Plane {
        Plane::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), Transform::identity(), mat())
    }
 
    #[test]
    fn ray_from_above_hits_with_normal_up() {
        let h = ground()
            .hit(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0), 0.001, f32::MAX)
            .expect("should hit");
        assert!((h.t - 5.0).abs() < 1e-4);
        assert!(close(h.p, Vec3::ZERO));
        assert!(close(h.n, Vec3::new(0.0, 1.0, 0.0)));
    }
 
    #[test]
    fn ray_from_below_gets_a_normal_facing_it() {
        let h = ground()
            .hit(Vec3::new(0.0, -5.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.001, f32::MAX)
            .expect("should hit");
        assert!(close(h.n, Vec3::new(0.0, -1.0, 0.0)));
    }
 
    #[test]
    fn ray_parallel_to_the_plane_misses() {
        let h = ground().hit(Vec3::new(0.0, 5.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 0.001, f32::MAX);
        assert!(h.is_none());
    }
 
    #[test]
    fn plane_behind_the_ray_misses() {
        let h = ground().hit(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.001, f32::MAX);
        assert!(h.is_none());
    }
 
    #[test]
    fn hit_past_t_max_is_ignored() {
        let h = ground().hit(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0), 0.001, 2.0);
        assert!(h.is_none());
    }
 
    #[test]
    fn hit_carries_the_planes_material() {
        let p = Plane::new(
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            Transform::identity(),
            Material::new(Vec3::new(255.0, 0.0, 0.0), Vec3::ZERO, 7.0, Vec3::ZERO, Vec3::ZERO, 1.0),
        );
        let h = p
            .hit(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0), 0.001, f32::MAX)
            .expect("should hit");
        assert_eq!(h.material.p, 7.0);
    }
 
    #[test]
    fn constructor_normalizes_the_normal() {
        let p = Plane::new(Vec3::ZERO, Vec3::new(0.0, 5.0, 0.0), Transform::identity(), mat());
        assert!((p.n.length() - 1.0).abs() < 1e-5);
    }
 
    #[test]
    fn transform_translation_moves_the_plane() {
        // local plane is y = 0; the transform lifts it to y = 2
        let p = Plane::new(
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            Transform::new(Vec3::new(0.0, 2.0, 0.0), Vec3::ZERO, Vec3::ONE),
            mat(),
        );
        let h = p
            .hit(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0), 0.001, f32::MAX)
            .expect("should hit");
        assert!((h.t - 3.0).abs() < 1e-4);
        assert!(close(h.p, Vec3::new(0.0, 2.0, 0.0)));
    }
 
    #[test]
    fn transform_rotation_tilts_the_plane() {
        // rotating y = 0 by 90 degrees about x turns it into z = 0, facing +z
        let p = Plane::new(
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            Transform::new(Vec3::ZERO, Vec3::new(90.0, 0.0, 0.0), Vec3::ONE),
            mat(),
        );
        let h = p
            .hit(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0), 0.001, f32::MAX)
            .expect("should hit");
        assert!((h.t - 5.0).abs() < 1e-3);
        assert!(close(h.p, Vec3::ZERO));
        assert!(close(h.n, Vec3::new(0.0, 0.0, 1.0)));
    }
}