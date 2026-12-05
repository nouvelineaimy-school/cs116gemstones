/// Render renders a scene, shading parts of an image based on hits

use glam::Vec3;
use crate::camera::Camera;
use crate::film::Film;
use crate::material::shade_pixel;
use crate::scene::Scene;

/// Renders a Scene.
/// Create a render loop and fire a single camera ray through each pixel
//  in the image. 
// If there is an intersection, fill the pixel with the shape's color.
//  if there is no intersection, fill it with the background color. 
/// camera - the camera object with angles, position, and everything
/// scene - the scene with all its shapes
/// width - width in pixels
/// height - height in pixels
pub fn render_scene(camera: &Camera, scene: &Scene, width: u32, height: u32) -> Film {
    let mut film = Film::new(width, height);

    for y in 0..height {
        for x in 0..width {
            // normalize s and t for the 3D camera [0,1] coords
            let (s, t) = pixel_to_uv(x, y, width, height);
            let ray = camera.get_ray(s, t); // primary ray

            let color = match scene.hit(ray.origin, ray.direction, 0.001, f32::MAX) {
                Some(hit) => shade_pixel(&hit, &ray, scene),
                None => scene.background, // if it didn't hit, set as bg color
            };
                
            film.set_pixel(x, y, color.clamp(Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 1.0, 1.0)) * 255.0);
        }
    }
    film
}

/// Helper function that normalizes points to [0, 1] coords
// note: film row 0 is at the top while camera puts 0 at the bottom
fn pixel_to_uv(x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
    let s = x as f32 / (width - 1) as f32; // calculate dist from left
    let t = (height - 1 - y) as f32 / (height - 1) as f32; // calculate dist from bottom
    (s, t)
}