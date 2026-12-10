/// Camera for ray tracing along with a Ray struct
use glam::Vec3; 

/// Ray struct
/// origin - where the ray starts
/// direction - directional vector
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

/// Camera struct
/// origin - where the camera is
/// lower_left - the lower left corner where the bottom left of the viewport plane is
/// horizontal - width of the viewport
/// vertical - height of the viewport
pub struct Camera {
    pub origin: Vec3,
    pub lower_left: Vec3,
    pub horizontal: Vec3,
    pub vertical: Vec3,
}

impl Camera {
    /// Creates a new Camera.
    /// eye - point where the camera is
    /// target - point where the camera is pointing
    /// up - the up direction
    /// vfov_deg - vertical field of view in degrees
    /// aspect - aspect ratio 
    pub fn new(eye: Vec3, target: Vec3, up: Vec3,
         vfov_deg: f32, aspect: f32) -> Self {
        let theta = vfov_deg.to_radians();
        let h = (theta / 2.0).tan();
        let viewport_h = 2.0 * h;
        let viewport_w = aspect * viewport_h;

        // right-handed basis; the camera looks down -w
        let w = (eye - target).normalize();      // backward
        let u = up.cross(w).normalize();         // right
        let v = w.cross(u);                      // true up

        let horizontal = viewport_w * u;
        let vertical = viewport_h * v;
        let lower_left = eye - horizontal * 0.5 - vertical * 0.5 - w;

        Camera {
            origin: eye,
            lower_left,
            horizontal,
            vertical,
        }
    }

    /// Generates a ray passing through screen coordinates
    /// s - horizontal fraction across viewport
    /// t - vertical fraction across viewport
    pub fn get_ray(&self, s: f32, t: f32) -> Ray {
        // point on the viewport this pixel looks through
        let p = self.lower_left
        + s * self.horizontal
        + t * self.vertical;
        // perspective: every ray leaves the eye
        Ray { origin: self.origin, direction: p - self.origin }
        // origin                  direction (not normalized)
    }
}

// Generated tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_camera_ray_direction() {
        let eye = Vec3::new(0.0, 0.0, 0.0);
        let target = Vec3::new(0.0, 0.0, -1.0);
        let up = Vec3::new(0.0, 1.0, 0.0);
        let cam = Camera::new(eye, target, up, 90.0, 1.0); // + degree and aspect

        let center_ray = cam.get_ray(0.5, 0.5); // center of screen
        // should point at -z axis
        assert!((center_ray.direction.z - (-1.0)).abs() < 1e-5);
    }
}
