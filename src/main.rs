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
pub mod gem;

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
use gem::{brilliant, cabochon, emerald_cut, BrilliantCut, CabochonCut, EmeraldCut};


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

/// Multiplier on the dispersion values.
const FIRE: f32 = 2.0;
/// Fraction of light a gem lets through to its shadow. A faceted stone traps most of
/// the light it catches, so its shadow is dark (but still tinted by its color).
const GEM_SHADOW_PASS: f32 = 0.25;
/// Scales every stone's absorption. Gamma lifts dark values, which desaturates
/// deep colors, so a little extra absorption keeps the stones rich.
const ABSORPTION_SCALE: f32 = 1.8;

/// A clear gem material: k_d = 0, fully transmissive, white specular for glints.
/// ior - index of refraction (green)
/// dispersion - half the red-to-blue spread of the index
/// absorb - Beer-Lambert absorption per world unit, per channel
fn gem_material(ior: f32, dispersion: f32, absorb: Vec3) -> Material {
    Material::new(Vec3::ZERO, Vec3::splat(200.0), 200.0, Vec3::ZERO, Vec3::ONE, ior)
        .with_absorption(absorb * ABSORPTION_SCALE)
        .with_dispersion(dispersion * FIRE)
        .with_shadow_pass(GEM_SHADOW_PASS)
}

/// Places a stone. Tilts about x (toward the camera), then spins about y.
/// pos - where the stone's pivot (culet, keel or base center) sits
/// tilt - degrees about the x axis
/// spin - degrees about the vertical axis
/// scale - uniform size
fn place(pos: Vec3, tilt: f32, spin: f32, scale: f32) -> Transform {
    Transform::new(pos, Vec3::new(tilt, spin, 0.0), Vec3::splat(scale))
}

fn main() {
    // wide frame: a row of stones fits a 2:1 strip better than 4:3
    let width = 1280;
    let height = 640;
    let aspect = width as f32 / height as f32;

    let camera = Camera::new(
        Vec3::new(0.0, 3.8, 12.5), // eye
        Vec3::new(0.0, 0.7, 0.0),  // target
        Vec3::new(0.0, 1.0, 0.0),  // up
        30.0,
        aspect,
    );

    let mut scene = Scene::new(Vec3::new(2.0, 2.5, 3.5), Vec3::new(6.0, 6.0, 8.0));
    // one strong key light, low and off to the side, so the stones cast long shadows
    // that the camera can see; the others only fill in
    scene.add_light(Light::new(Vec3::new(7.0, 4.5, 3.0), Vec3::splat(255.0))); // key
    scene.add_light(Light::new(Vec3::new(-6.0, 5.0, 5.0), Vec3::splat(20.0))); // fill
    scene.add_light(Light::new(Vec3::new(0.0, 6.0, -6.0), Vec3::splat(25.0))); // back

    // floor: dark and slightly glossy so the stones get a faint reflection
    scene.add(Box::new(Plane::new(
        Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), Transform::identity(),
        Material::new(Vec3::new(30.0, 30.0, 34.0), Vec3::splat(12.0), 50.0,
                      Vec3::splat(0.14), Vec3::ZERO, 1.0),
    )));

    // blue sapphire, round brilliant. Paper, section 6.1: n = 1.768 +- 0.009. Its
    // e-ray absorbance is only "light blue" and rendered gray, so the absorption
    // is hand-tuned to a deeper blue (per world unit).
    let sapphire_cut = BrilliantCut { table_ratio: 0.60, crown_angle: 33.0,
                                      pavilion_angle: 41.5, ..BrilliantCut::ideal() };
    scene.add(Box::new(brilliant(
        &sapphire_cut,
        place(Vec3::new(-4.75, 0.02, 0.5), 25.0, 10.0, 0.95),
        gem_material(1.768, 0.009, Vec3::new(0.9, 0.45, 0.08)),
    )));

    // pink diamond, round brilliant. Paper: diamond n = 2.410 +- 0.022. The paper
    // has no pink stone, so the tint (absorbs green most) is hand-tuned.
    scene.add(Box::new(brilliant(
        &BrilliantCut::ideal(),
        place(Vec3::new(-1.95, 0.02, -0.3), 25.0, 0.0, 0.95),
        gem_material(2.410, 0.022, Vec3::new(0.03, 0.22, 0.09)),
    )));

    // emerald, emerald cut. Not in the paper: n = 1.58, dispersion ~0.007 are typical
    // values, and the absorption (absorbs red and blue) is hand-tuned; it is a little
    // stronger than before so the table does not wash out pale.
    scene.add(Box::new(emerald_cut(
        &EmeraldCut::classic(),
        place(Vec3::new(1.18, 0.02, 0.4), 25.0, 15.0, 0.85),
        gem_material(1.58, 0.007, Vec3::new(1.05, 0.12, 0.72)),
    )));

    // garnet, oval cabochon. Paper: garnet n = 1.730 +- 0.014. Its absorbance is nearly
    // flat and would look gray, so the absorption is hand-tuned to a deep red.
    // The dome is tilted toward the camera and lifted so its base edge just touches
    // the floor.
    scene.add(Box::new(cabochon(
        &CabochonCut::oval(),
        place(Vec3::new(4.55, 0.34, -0.4), 20.0, -15.0, 0.95),
        gem_material(1.730, 0.014, Vec3::new(0.12, 0.9, 0.75)),
    )));

    let mut film = render_scene(&camera, &scene, width, height);
    film.save("gems.png");
}