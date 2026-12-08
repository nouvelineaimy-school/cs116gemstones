/// Shape architecture including Hit and LocalHit structs.
use glam::Vec3;
use crate::material::Material;
use crate::transform::Transform;

/// The Hit Struct (pertaining to world space)
/// t - ray parameter at the hit
/// p - hit point = e + t * d
/// n - unit surface normal at p, facing the ray
/// facing_front - true if ray is entering surface from outside;
///                 false if leaving from inside
/// material - material of the shape that was hit
pub struct Hit {
    pub t: f32,
    pub p: Vec3,
    pub n: Vec3,
    pub facing_front: bool,
    pub material: Material,
}

/// The Local Hit struct (pertaining to local space)
/// t - ray parameter at the hit
/// n - local space normal
pub struct LocalHit {
    pub t: f32,
    pub n: Vec3,
}

pub trait Shape : Sync {
    /// Getter for transform
    fn transform(&self) -> Transform;
    /// Getter for material
    fn material(&self) -> Material;

    /// Checks if a ray hits the shape in local frame
    /// e - ray origin
    /// d - ray direction
    /// t_min - minimum hit distance
    /// t_max - maximum hit distance
    /// Returns None if it doesn't hit and Some(LocalHit) for the nearest t within range if it hits
    fn local_hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<LocalHit>;

    /// Checks if a ray hits the shape by moving the world ray into 
    // the local frame, calling local_hit, and getting the result
    /// re - the world ray origin
    /// rd - the world ray direction
    /// t_min - minimum hit distance
    /// t_max - maximum hit distance
    fn hit(&self, re: Vec3, rd: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let trans = self.transform();
        let e = trans.worldp_local(re);
        let d = trans.worldv_local(rd);
        let lh = self.local_hit(e, d, t_min, t_max)?;

        let n_out = trans.normal_to_world(lh.n);
        let facing_front = rd.dot(n_out) < 0.0;
        let n = if facing_front { n_out } else { -n_out };

        Some(Hit {
            t: lh.t,
            p: re + lh.t * rd,
            n,
            facing_front,
            material: self.material(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sphere::Sphere;
 
    fn mat() -> Material {
        Material::new(Vec3::new(255.0, 0.0, 0.0), Vec3::ZERO, 33.0, Vec3::ZERO, Vec3::ZERO, 1.0)
    }
 
    /// radius 2 sphere centered at (0, 0, -5), no extra transform
    fn sphere() -> Sphere {
        Sphere::new(Vec3::new(0.0, 0.0, -5.0), 2.0, Transform::identity(), mat())
    }
 
    #[test]
    fn ray_down_the_center_hits_the_front() {
        let h = sphere()
            .hit(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), 0.001, f32::MAX)
            .expect("should hit");
        assert!((h.t - 3.0).abs() < 1e-4);
        assert!((h.p.z + 3.0).abs() < 1e-4);
        assert!((h.n.z - 1.0).abs() < 1e-4); // normal points back at the camera
    }
 
    #[test]
    fn ray_that_misses_returns_none() {
        let d = Vec3::new(1.0, 1.0, 0.0).normalize();
        assert!(sphere().hit(Vec3::ZERO, d, 0.001, f32::MAX).is_none());
    }
 
    #[test]
    fn sphere_behind_the_ray_returns_none() {
        let d = Vec3::new(0.0, 0.0, 1.0); // pointing away from the sphere
        assert!(sphere().hit(Vec3::ZERO, d, 0.001, f32::MAX).is_none());
    }
 
    #[test]
    fn hit_past_t_max_is_ignored() {
        let d = Vec3::new(0.0, 0.0, -1.0);
        assert!(sphere().hit(Vec3::ZERO, d, 0.001, 2.0).is_none());
    }
 
    #[test]
    fn ray_from_inside_hits_the_far_wall() {
        let h = sphere()
            .hit(Vec3::new(0.0, 0.0, -5.0), Vec3::new(0.0, 0.0, -1.0), 0.001, f32::MAX)
            .expect("inside hit");
        assert!((h.t - 2.0).abs() < 1e-4);
    }
 
    #[test]
    fn t_is_measured_in_units_of_the_direction_length() {
        // direction twice as long, so it reaches the sphere in half the t
        let h = sphere()
            .hit(Vec3::ZERO, Vec3::new(0.0, 0.0, -2.0), 0.001, f32::MAX)
            .expect("should hit");
        assert!((h.t - 1.5).abs() < 1e-4);
        assert!((h.p.z + 3.0).abs() < 1e-4); // same world point as before
    }
 
    #[test]
    fn hit_carries_the_spheres_material() {
        let h = sphere()
            .hit(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), 0.001, f32::MAX)
            .expect("should hit");
        assert_eq!(h.material.p, 33.0);
    }
 
    #[test]
    fn transform_translation_moves_the_sphere() {
        // center at the origin, but the transform moves it to z = -5
        let s = Sphere::new(
            Vec3::ZERO,
            1.0,
            Transform::new(Vec3::new(0.0, 0.0, -5.0), Vec3::ZERO, Vec3::ONE),
            mat(),
        );
        let h = s
            .hit(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), 0.001, f32::MAX)
            .expect("should hit");
        assert!((h.t - 4.0).abs() < 1e-4);
        assert!((h.p.z + 4.0).abs() < 1e-4);
    }
 
    #[test]
    fn non_uniform_scale_makes_an_ellipsoid() {
        // unit sphere stretched to twice the width along x
        let s = Sphere::new(
            Vec3::ZERO,
            1.0,
            Transform::new(Vec3::ZERO, Vec3::ZERO, Vec3::new(2.0, 1.0, 1.0)),
            mat(),
        );
 
        // along x the surface is at x = -2
        let h = s
            .hit(Vec3::new(-10.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 0.001, f32::MAX)
            .expect("should hit along x");
        assert!((h.t - 8.0).abs() < 1e-3);
        assert!((h.p.x + 2.0).abs() < 1e-3);
        assert!((h.n.x + 1.0).abs() < 1e-3); // normal points along -x
 
        // along y it is still at y = -1
        let h = s
            .hit(Vec3::new(0.0, -10.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.001, f32::MAX)
            .expect("should hit along y");
        assert!((h.p.y + 1.0).abs() < 1e-3);
    }
}
 