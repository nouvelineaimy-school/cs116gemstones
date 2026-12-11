/// Scene represents a scene containing lights, background, ambient color,
/// and shapes.
use glam::Vec3;
use crate::light::Light;
use crate::shape::{Hit, Shape};
use crate::film::Color;
use crate::material::transmittance;
use crate::polymesh::PolyMesh;

/// The Scene struct
/// shapes - a vector of various Shapes in the Scene
/// lights - a vector of various Lights in the Scene
/// ambient - the ambient color
/// background - the background color
/// shadow_epsilon - how far from a surface a shadow ray starts (too small gives shadow acne)
pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<Light>,
    pub ambient: Color,
    pub background: Color,
    pub shadow_epsilon: f32,
}

impl Scene {
    pub fn new(background: Color, ambient: Color) -> Self {
        Scene { 
            shapes: Vec::new(), 
            lights: Vec::new(), 
            ambient: ambient / 255.0, 
            background: background / 255.0,
            shadow_epsilon: 1e-3,
        }
    }

    /// Adds a shape into the shapes vector
    /// shape - the shape to be added
    pub fn add(&mut self, shape: Box<dyn Shape>) { 
        self.shapes.push(shape);
     }


    /// Adds a mesh into the scene, counting the triangles
    pub fn add_mesh(&mut self, total: &mut usize, mesh: PolyMesh) {
        *total += mesh.triangles.len();
        self.add(Box::new(mesh));
    }

     /// Adds a light into the lights vector
     /// light - the light to be added
    pub fn add_light(&mut self, light: Light) { 
        self.lights.push(light);
     }

    /// Closest hit along the ray, if it hits.
    /// e - ray origin
    /// d - ray direction
    /// t_min - minimum hit distance
    /// t_max - maximum hit distance
    pub fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut closest = t_max;
        let mut best: Option<Hit> = None;
        for shape in &self.shapes {
            if let Some(h) = shape.hit(e, d, t_min, closest) {
                closest = h.t;
                best = Some(h);
            }
        }
        best
    }

    /// True if any shape in the scene has a dispersive material.
    /// (Lets the renderer skip the three-wavelength tracing when it isn't needed.)
    pub fn has_dispersion(&self) -> bool {
        self.shapes.iter().any(|s| s.material().dispersion != 0.0)
    }

    /// Shadow test: any hit with epsilon < t < tlight will be skipped
    /// e - ray origin
    /// d - ray direction
    /// max_dist - the max distance to look for a blocker
    /// Returns true or false if something is blocking the light
    pub fn shadow_test(&self, e: Vec3, d: Vec3, max_dist: f32) -> bool {
        for shape in &self.shapes {
            if let Some(_hit) = shape.hit(e, d, 1e-3, max_dist) {
                return true; // something blocks the light
            }
        }
        false // nothing blocks the light
    }


    /// How much of a light reaches a point: 1 per channel if nothing is in the way,
    /// 0 if an opaque shape blocks it. Transparent shapes (gems) let light through,
    /// dimmed by Fresnel at each surface and tinted by absorption along the path
    /// inside. The shadow ray is not bent by refraction, which is an approximation.
    /// e - ray origin
    /// d - unit ray direction
    /// max_dist - the max distance to look for a blocker
    pub fn shadow_transmittance(&self, e: Vec3, d: Vec3, max_dist: f32) -> Vec3 {
        let mut light = Vec3::ONE;
        let mut t_start = self.shadow_epsilon;
        let mut enter_t = 0.0;
        while let Some(h) = self.hit(e, d, t_start, max_dist) {
            let m = &h.material;
            if m.k_t == Vec3::ZERO {
                return Vec3::ZERO; // opaque blocker
            }
            // light that gets through this surface: k_t * (1 - head-on reflectance)
            let r0 = ((m.ior - 1.0) / (m.ior + 1.0)).powi(2);
            light *= m.k_t * (1.0 - r0);
            if h.facing_front {
                light *= m.shadow_pass; // a gem keeps much of the light it catches
                enter_t = h.t; // entering the stone
            } else {
                // leaving the stone: dim by what it absorbed along the way
                light *= transmittance(m.absorb, (h.t - enter_t) * d.length());
            }
            if light.max_element() < 0.01 {
                return Vec3::ZERO;
            }
            t_start = h.t + 1e-3;
        }
        light
    }
}