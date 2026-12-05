/// A Sphere is a Shape. A Sphere describes the characteristics of a
/// Sphere and the hit logic of Spheres.
use glam::Vec3;
use crate::material::Material;
use crate::shape::{LocalHit, Shape};
use crate::transform::Transform;

/// The Sphere struct
/// c - where the center is, and the position of the sphere
/// r - radius
/// transform - the transform on the sphere
/// material - the material of the sphere
pub struct Sphere {
    pub c: Vec3,
    pub r: f32,
    pub transform: Transform,
    pub material: Material,
}


impl Sphere {
    /// Creates a sphere.
    /// center - center point
    /// radius - radius
    /// transform - transform of a sphere
    /// material - material of the sphere
    /// Returns a Sphere
    pub fn new(center: Vec3, radius: f32, transform: Transform, material: Material) -> Self {
        Sphere {
            c: center,
            r: radius,
            transform,
            material,
        }
    }
}

impl Shape for Sphere {
    fn transform(&self) -> Transform {
        self.transform.clone()
    }
    fn material(&self) -> Material {
        self.material.clone()
    }
    /// Checks if a ray hits the sphere in local frame
    /// e - ray origin
    /// d - ray direction
    /// t_min - minimum hit distance
    /// t_max - maximum hit distance
    /// Returns None if it doesn't hit and Some(LocalHit) for the nearest t within range if it hits
    fn local_hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<LocalHit> {
        let ec = e - self.c;
        let a = d.dot(d); // A
        let b = 2.0 * d.dot(ec); // B
        let c = ec.dot(ec) - self.r * self.r;  // C
        let disc = b * b - 4.0 * a * c;
        // the ray misses
        if disc < 0.0 { 
            return None; 
        } 
        let sq = disc.sqrt();
        let mut t = (-b - sq) / (2.0 * a); // near root first
        if t < t_min || t > t_max {
            t = (-b + sq) / (2.0 * a); // else the far root
            if t < t_min || t > t_max { 
                return None; 
            }
        }

        let p = e + t * d;
        
        Some(LocalHit { 
            t, 
            n: (p - self.c) / self.r 
        })
    }
}
