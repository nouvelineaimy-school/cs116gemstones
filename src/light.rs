/// Light represents a light source.

use glam::Vec3;

/// The Light struct
/// position - where the light is
/// intensity - the intensity of the light
pub struct Light {
    pub position: Vec3,
    pub intensity: Vec3,
}

impl Light {
    pub fn new(position: Vec3, intensity: Vec3) -> Self {
        Light {
            position, 
            intensity: intensity / 255.0,
        }
    }
}