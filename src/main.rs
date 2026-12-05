pub mod camera;
pub mod film;
pub mod light;
pub mod material;
pub mod plane;
pub mod render;
pub mod scene;
pub mod shape;
pub mod sphere;
pub mod transform;
pub mod polymesh;

use camera::Camera;
use glam::Vec3;
use light::Light;
use material::Material;
use plane::Plane;
use scene::Scene;
use sphere::Sphere;
use transform::Transform;
use polymesh::PolyMesh;
use render::render_scene;


/// Simplified obj reader
/// text - contents of .obj file
fn load_obj(text: &str) -> PolyMesh {
    let mut mesh = PolyMesh::default();
    for line in text.lines() {
        let mut w = line.split_whitespace();
        match w.next() {
        Some("v") => {
            let p: Vec<f32> = w.map(|s| s.parse().unwrap()).collect();
            mesh.vertices.push(Vec3::new(p[0], p[1], p[2]));
        }
        Some ("vn") => {
            // push normalized normals to mesh.normals
            let p: Vec<f32> = w.map(|s| s.parse().unwrap()).collect();
            mesh.normals.push(Vec3::new(p[0], p[1], p[2]).normalize_or_zero()); // prevent NaN
        }
        Some("f") => {
            let idx: Vec<u32> = w.clone().map(|s| s.split('/').next().unwrap() // "7/3/2" -> "7"
            .parse::<u32>().unwrap() - 1) // 1-based -> 0-based
            .collect();

            // normal indices; take the 3rd piece of each corner that has a normal
            // otherwise drop the corner
            let nidx: Vec<u32> = w.filter_map(|s| s.split('/').nth(2))
            .map(|s| s.parse::<u32>().unwrap() - 1)
            .collect();
            // turn face into triangles
            for i in 1..idx.len() - 1 { // fan: polygon -> triangles
                mesh.triangles.push([idx[0], idx[i], idx[i + 1]]);
                if nidx.len() == idx.len() {
                    mesh.normal_indices.push([nidx[0], nidx[i], nidx[i + 1]]);
                }
            }
        }
        _ => {} // vt, vn, #, g, usemtl ... ignored for now
        }
    }
    // if not every triangle comes with 3 normals, compute normals with crease angle 30
    if mesh.normal_indices.len() != mesh.triangles.len() {
        mesh.compute_normals(30.0);
    }
    mesh
}

fn main() {
    let width = 1024;
    let height = 768;
    let aspect_ratio = width as f32 / height as f32;
    let vfov = 45.0;
    let up = Vec3::new(0.0, 1.0, 0.0);

    let white = Vec3::new(230.0, 230.0, 230.0);
    let grey = Vec3::new(179.0, 179.0, 179.0);
    let red = Vec3::new(205.0, 0.0, 0.0);
    let green = Vec3::new(0.0, 158.0, 0.0);
    let blue = Vec3::new(0.0, 0.0, 171.0);
    let yellow = Vec3::new(230.0, 217.0, 49.0);
    let pink = Vec3::new(242.0, 154.0, 214.0);
    let light_blue = Vec3::new(154.0, 234.0, 242.0);
    let black = Vec3::new(0.0, 0.0, 0.0);
    let orange = Vec3::new(247.0, 143.0, 55.0);
    let cool_ambient = Vec3::new(62.0, 80.0, 122.0);
    let warm_ambient = Vec3::new(107.0, 44.0, 44.0);
     
    
}
