/// Scene represents a scene containing lights, background, ambient color,
/// and shapes.
use glam::Vec3;
use crate::light::Light;
use crate::shape::{Hit, Shape};
use crate::film::Color;

/// The Scene struct
/// shapes - a vector of various Shapes in the Scene
/// lights - a vector of various Lights in the Scene
/// ambient - the ambient color
/// background - the background color
pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<Light>,
    pub ambient: Color,
    pub background: Color,
}

impl Scene {
    pub fn new(background: Color, ambient: Color) -> Self {
        Scene { 
            shapes: Vec::new(), 
            lights: Vec::new(), 
            ambient: ambient / 255.0, 
            background: background / 255.0,
        }
    }

    /// Adds a shape into the shapes vector
    /// shape - the shape to be added
    pub fn add(&mut self, shape: Box<dyn Shape>) { 
        self.shapes.push(shape);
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
}