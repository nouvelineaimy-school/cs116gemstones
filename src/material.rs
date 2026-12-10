/// Surface material based on Blinn-Phong shading.
use glam::Vec3;
use crate::camera::Ray;
use crate::scene::Scene;
use crate::shape::Hit;
use crate::film::Color;

/// k_d - diffuse term; the surface color (its reflectance)
/// k_s - specular coefficient; color and strength of the highlight
/// p - the Phong exponent; how tight the highlight is
/// k_m - the mirror coefficient (0 if not a mirror)
/// k_t - the transparency (0 if opaque)
/// ior - index of refraction (1.0 for air)
/// absorb - Beer-Lambert absorption per unit distance, per channel (0 = clear)
/// shadow_pass - fraction of light a transparent object lets through to what lies
///               behind it (1 = a clear window, less = a darker shadow)
/// dispersion - half the red-to-blue spread of the index: red sees ior - dispersion,
///              green ior, blue ior + dispersion (0 = no dispersion)
#[derive(Clone)]
pub struct Material {
    pub k_d: Vec3,
    pub k_s: Vec3,
    pub p: f32,
    pub k_m: Vec3,
    pub k_t: Vec3,
    pub ior: f32,
    pub absorb: Vec3,
    pub dispersion: f32,
    pub shadow_pass: f32,
}

impl Material {
    /// Creates a new Material.
    /// kd - diffuse term; the surface color (its reflectance)
    /// ks - specular coefficient; color and strength of the highlight
    /// p - the Phong exponent (how tight the highlight is)
    /// k_m - mirror coefficient, 0-1 per channel
    /// k_t - transparency, 0-1 per channel
    /// ior - index of refraction
    /// Returns a material
    pub fn new(kd: Vec3, ks: Vec3, p: f32, k_m: Vec3, k_t: Vec3, ior: f32) -> Self {
        Material { 
            k_d: kd / 255.0,
            k_s: ks / 255.0,
            p,
            k_m,
            k_t,
            ior,
            absorb: Vec3::ZERO,
            dispersion: 0.0,
            shadow_pass: 1.0,
        }
    }

    /// Builder: tint the inside of a transparent material (Beer-Lambert).
    /// A ray travelling distance d through the material is multiplied by
    /// exp(-absorb * d) per channel, so a LARGER value absorbs that channel MORE.
    pub fn with_absorption(mut self, absorb: Vec3) -> Self {
        self.absorb = absorb;
        self
    }

    /// Builder: give the material dispersion (colored fire).
    /// dispersion - half the red-to-blue spread of the index of refraction
    pub fn with_dispersion(mut self, dispersion: f32) -> Self {
        self.dispersion = dispersion;
        self
    }

     /// Builder: how much light a transparent object lets through to its shadow.
    /// A faceted gem sends most of the light it catches into internal reflections
    /// and fire, so its shadow is much darker than a window's.
    /// shadow_pass - 1.0 = clear window, smaller = darker shadow
    pub fn with_shadow_pass(mut self, shadow_pass: f32) -> Self {
        self.shadow_pass = shadow_pass;
        self
    }
}


/// Beer-Lambert transmittance exp(-sigma * dist), per channel
/// sigma - absorption per unit distance
/// dist - distance travelled through the material
pub fn transmittance(sigma: Vec3, dist: f32) -> Vec3 {
    Vec3::new((-sigma.x * dist).exp(), (-sigma.y * dist).exp(), (-sigma.z * dist).exp())
}

/// Shading a pixel with Blinn-Phong shading
/// L = ka*Ia + Summation_i[ kd*Ii*max(0, n.lj) + ks*Ii*max(0, n.h)^p ]
/// Light doesn't go through if something is blocking the way
/// hit - details on the hit point in the world space
/// ray - the ray hitting the material
/// scene - the scene and the components in it
/// Returns a Color
pub fn shade_pixel(hit: &Hit, ray: &Ray, scene: &Scene) -> Color {
    let m = &hit.material; // material of what's being hit
    let n = hit.n; // unit surface normal at hit point p
    let v = (-ray.direction).normalize(); // toward the eye

    let k_a = m.k_d; // ambient coefficient
    let ia = scene.ambient; // Ia - a small constant "light from everywhere"
    let mut color: Color = ia * k_a;

    // For each light in the scene:
    for light in &scene.lights {
        // compute the unit vector l from p toward the light
        let toward_light = light.position - hit.p;
        let dist = toward_light.length();
        let l = toward_light / dist; // unit vector l

        // shadow ray: p + tl
        // anything between the point and the light blocks it
         let visible = scene.shadow_transmittance(hit.p, l, dist);
        if visible == Vec3::ZERO { continue; }

        let h = (l + v).normalize(); // half vector
        let incoming = light.intensity * visible;
        let diffuse = m.k_d * incoming * n.dot(l).max(0.0);
        let specular = m.k_s * incoming * n.dot(h).max(0.0).powf(m.p);
        color += diffuse + specular;
    }
    color
}

// Generated tests
#[cfg(test)]
mod tests {
    use super::*;
    use crate::light::Light;
    use crate::plane::Plane;
    use crate::sphere::Sphere;
    use crate::transform::Transform;
 
    fn close(a: Vec3, b: Vec3) -> bool {
        a.abs_diff_eq(b, 1e-3)
    }
 
    /// a fully diffuse white surface (no highlight)
    fn matte_white() -> Material {
        Material::new(Vec3::splat(255.0), Vec3::ZERO, 1.0, Vec3::ZERO, Vec3::ZERO, 1.0)
    }
 
    /// A scene with just the ground plane (y = 0, facing up) with material m.
    /// No lights, no ambient.
    fn plane_scene(m: Material) -> Scene {
        let mut scene = Scene::new(Vec3::ZERO, Vec3::ZERO);
        scene.add(Box::new(Plane::new(
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            Transform::identity(),
            m,
        )));
        scene
    }
 
    fn light_at(position: Vec3, intensity: Vec3) -> Light {
        Light { position, intensity }
    }
 
    /// Fires a ray, finds the hit, and shades it.
    fn shade_at(scene: &Scene, origin: Vec3, direction: Vec3) -> Vec3 {
        let ray = Ray { origin, direction };
        let hit = scene
            .hit(ray.origin, ray.direction, 0.001, f32::MAX)
            .expect("ray should hit the plane");
        shade_pixel(&hit, &ray, scene)
    }
 
    // ---------- Material ----------
 
    #[test]
    fn new_converts_rgb_to_the_unit_range() {
        let m = Material::new(Vec3::new(255.0, 127.5, 0.0), Vec3::new(51.0, 51.0, 51.0), 10.0, Vec3::ZERO, Vec3::ZERO, 1.0);
        assert!(close(m.k_d, Vec3::new(1.0, 0.5, 0.0)));
        assert!(close(m.k_s, Vec3::new(0.2, 0.2, 0.2)));
        assert_eq!(m.p, 10.0);
    }
 
    // ---------- shade_pixel ----------
 
    #[test]
    fn no_lights_gives_only_ambient() {
        let mut scene = plane_scene(Material::new(Vec3::new(255.0, 0.0, 0.0), Vec3::ZERO, 1.0, Vec3::ZERO, Vec3::ZERO, 1.0));
        scene.ambient = Vec3::new(0.2, 0.2, 0.2);
        let c = shade_at(&scene, Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        assert!(close(c, Vec3::new(0.2, 0.0, 0.0))); // ambient * kd
    }
 
    #[test]
    fn light_straight_above_gives_full_diffuse() {
        let mut scene = plane_scene(matte_white());
        scene.add_light(light_at(Vec3::new(0.0, 10.0, 0.0), Vec3::splat(1.0)));
        let c = shade_at(&scene, Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        assert!(close(c, Vec3::splat(1.0))); // n.l = 1
    }
 
    #[test]
    fn diffuse_follows_lamberts_cosine_law() {
        // light at 45 degrees: n.l = cos(45) ~ 0.7071
        let mut scene = plane_scene(matte_white());
        scene.add_light(light_at(Vec3::new(10.0, 10.0, 0.0), Vec3::splat(1.0)));
        let c = shade_at(&scene, Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        assert!(close(c, Vec3::splat(0.7071)));
    }
 
    #[test]
    fn light_color_tints_the_surface() {
        let mut scene = plane_scene(matte_white());
        scene.add_light(light_at(Vec3::new(0.0, 10.0, 0.0), Vec3::new(1.0, 0.0, 0.0)));
        let c = shade_at(&scene, Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        assert!(close(c, Vec3::new(1.0, 0.0, 0.0)));
    }
 
    #[test]
    fn two_lights_add_together() {
        let mut scene = plane_scene(matte_white());
        scene.add_light(light_at(Vec3::new(0.0, 10.0, 0.0), Vec3::splat(0.3)));
        scene.add_light(light_at(Vec3::new(0.0, 20.0, 0.0), Vec3::splat(0.3)));
        let c = shade_at(&scene, Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        assert!(close(c, Vec3::splat(0.6)));
    }
 
    #[test]
    fn light_below_the_surface_adds_nothing() {
        let mut scene = plane_scene(matte_white());
        scene.add_light(light_at(Vec3::new(0.0, -10.0, 0.0), Vec3::splat(1.0)));
        // slightly tilted ray that still lands on the origin
        let c = shade_at(&scene, Vec3::new(1.0, 5.0, 0.0), Vec3::new(-0.2, -1.0, 0.0));
        assert!(close(c, Vec3::ZERO));
    }
 
    #[test]
    fn blocked_light_leaves_the_point_in_shadow() {
        let mut scene = plane_scene(matte_white());
        // a sphere sitting between the light and the point on the ground
        scene.add(Box::new(Sphere::new(
            Vec3::new(0.0, 5.0, 0.0),
            1.0,
            Transform::identity(),
            matte_white(),
        )));
        scene.add_light(light_at(Vec3::new(0.0, 10.0, 0.0), Vec3::splat(1.0)));
        // the camera ray starts below the sphere, so it only sees the ground
        let c = shade_at(&scene, Vec3::new(0.0, 3.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        assert!(close(c, Vec3::ZERO));
    }
 
    #[test]
    fn light_beyond_the_blocker_distance_does_not_cast_a_shadow() {
        // the sphere is past the light, so it can't block it
        let mut scene = plane_scene(matte_white());
        scene.add(Box::new(Sphere::new(
            Vec3::new(0.0, 20.0, 0.0),
            1.0,
            Transform::identity(),
            matte_white(),
        )));
        scene.add_light(light_at(Vec3::new(0.0, 10.0, 0.0), Vec3::splat(1.0)));
        let c = shade_at(&scene, Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
        assert!(close(c, Vec3::splat(1.0)));
    }
 
    #[test]
    fn specular_peaks_when_the_half_vector_matches_the_normal() {
        // eye and light mirror each other about the normal, so n.h = 1.
        // kd = 0 so only the highlight contributes.
        let m = Material::new(Vec3::ZERO, Vec3::splat(255.0), 50.0, Vec3::ZERO, Vec3::ZERO, 1.0);
        let mut scene = plane_scene(m);
        scene.add_light(light_at(Vec3::new(10.0, 10.0, 0.0), Vec3::splat(1.0)));
        let c = shade_at(&scene, Vec3::new(-5.0, 5.0, 0.0), Vec3::new(1.0, -1.0, 0.0));
        assert!(close(c, Vec3::splat(1.0)));
    }
 
    #[test]
    fn higher_shininess_gives_a_tighter_highlight() {
        // light is off the mirror direction, so the highlight is falling off
        let shade_with = |p: f32| {
            let m = Material::new(Vec3::ZERO, Vec3::splat(255.0), p, Vec3::ZERO, Vec3::ZERO, 1.0);
            let mut scene = plane_scene(m);
            scene.add_light(light_at(Vec3::new(10.0, 2.0, 0.0), Vec3::splat(1.0)));
            shade_at(&scene, Vec3::new(-5.0, 5.0, 0.0), Vec3::new(1.0, -1.0, 0.0))
        };
        let broad = shade_with(10.0);
        let tight = shade_with(100.0);
        assert!(broad.x > 0.0);
        assert!(tight.x < broad.x);
    }
}