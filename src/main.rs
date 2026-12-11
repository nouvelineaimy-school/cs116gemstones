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
use transform::Transform;
use render::render_scene;
use gem::{brilliant, cabochon, emerald_cut, BrilliantCut, CabochonCut, EmeraldCut};
use std::time::Instant;


/// Multiplier on the dispersion values
const FIRE: f32 = 2.0;
/// Fraction of light a gem lets through to its shadow
const GEM_SHADOW_PASS: f32 = 0.25;
/// Scales every stone's absorption
const ABSORPTION_SCALE: f32 = 1.8;
/// Camera field of view (vertical, degrees)
const FOV: f32 = 30.0;


/// A clear gem material: no diffuse color, fully transmissive, white glints.
/// ior - index of refraction (for green light)
/// dispersion - half the red-to-blue spread of the index
/// absorb - Beer-Lambert absorption per world unit, per channel. A larger
///          value absorbs that color more, so (0.9, 0.45, 0.08) is a blue stone.
fn gem_material(ior: f32, dispersion: f32, absorb: Vec3) -> Material {
    Material::new(Vec3::ZERO, Vec3::splat(200.0), 200.0, Vec3::ZERO, Vec3::ONE, ior)
    .with_absorption(absorb * ABSORPTION_SCALE)
    .with_dispersion(dispersion * FIRE)
    .with_shadow_pass(GEM_SHADOW_PASS)
}

/// The stone material for a normal render, or for the "before" image.
/// The "before" image is the renderer as it was before the refraction lecture: an opaque,
/// shiny, colored surface, with no refraction, Fresnel reflection or absorption.
/// plain_color - the opaque color (0-255), used only when base_renderer is true
fn stone_material(base_renderer: bool, plain_color: Vec3, 
    ior: f32, dispersion: f32, absorb: Vec3) -> Material {
    if base_renderer {
        Material::new(plain_color, Vec3::splat(200.0), 200.0, Vec3::ZERO, Vec3::ZERO, 1.0)
    } else {
        gem_material(ior, dispersion, absorb)
    }
}

/// Places a stone: tilts it toward the camera (about x), spins it (about y), scales it.
/// pos - where the stone's pivot (culet, keel or base center) sits
fn place(pos: Vec3, tilt_deg: f32, spin_deg: f32, scale: f32) -> Transform {
    Transform::new(pos, Vec3::new(tilt_deg, spin_deg, 0.0), Vec3::splat(scale))
}

/// The studio: lights, a floor and four stones.
/// base_renderer - true makes the stones plain opaque solids (for the "before" image)
/// tri_count - store number of triangles
/// All colors here are linear light
fn build_scene(base_renderer: bool, mut tri_count: &mut usize,) -> Scene {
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

    // Sapphire, round brilliant
    let sapphire_cut = BrilliantCut { table_ratio: 0.60, crown_angle: 33.0,
        pavilion_angle: 41.5, ..BrilliantCut::ideal() };
    scene.add_mesh(&mut tri_count, brilliant(
        &sapphire_cut,
        place(Vec3::new(-4.75, 0.02, 0.5), 25.0, 10.0, 0.95),
        stone_material(base_renderer, Vec3::new(20.0, 50.0, 190.0), 1.768, 0.009, Vec3::new(0.9, 0.45, 0.08)),
    ));

    // Pink diamond, round brilliant
    scene.add_mesh(&mut tri_count, brilliant(
        &BrilliantCut::ideal(),
        place(Vec3::new(-1.95, 0.02, -0.3), 25.0, 0.0, 0.95),
        stone_material(base_renderer, Vec3::new(230.0, 90.0, 150.0), 2.410, 0.022, Vec3::new(0.03, 0.22, 0.09)),
    ));

    // Emerald, emerald cut
    scene.add_mesh(&mut tri_count, emerald_cut(
        &EmeraldCut::classic(),
        place(Vec3::new(1.18, 0.02, 0.4), 25.0, 15.0, 0.85),
        stone_material(base_renderer, Vec3::new(20.0, 150.0, 60.0), 1.58, 0.007, Vec3::new(1.05, 0.12, 0.72)),
    ));

    // Garnet, cabochon
    scene.add_mesh(&mut tri_count, cabochon(
        &CabochonCut::oval(),
        place(Vec3::new(4.55, 0.34, -0.4), 20.0, -15.0, 0.95),
        stone_material(base_renderer, Vec3::new(150.0, 20.0, 30.0), 1.730, 0.014, Vec3::new(0.12, 0.9, 0.75)),
    ));

    scene
}

/// cargo run --release ; gets 4 views of the gems
/// cargo run --release -- before ; gets same front view with base renderer
/// cargo run --release -- bug ; gets shadow acne
fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();

    let width = 1280;
    let height = 640;
    let aspect = width as f32 / height as f32;

    let target = Vec3::new(0.0, 0.7, 0.0);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let front = Vec3::new(0.0, 3.8, 12.5);
    let mut tri_count = 0;

    // before: opaque shiny stones, no refraction, Fresnel or absorption
    if mode == "before" {
        
        let scene = build_scene(true, &mut tri_count);
        let camera = Camera::new(front, target, up, FOV, aspect);
        let start = Instant::now();
        let mut film = render_scene(&camera, &scene, width, height);
        let secs = start.elapsed().as_secs_f32();
        println!("render: {secs:.2} s, {} threads, {tri_count} triangles", rayon::current_num_threads());
        film.save("before.png");
        println!("wrote before.png");
        return;
    }

    // bug: shadow rays start exactly on the surface, so the surface shadows itself
    // (floating-point error puts the hit point a hair inside it). The fix, used in
    // every other render, is to start the shadow ray a small distance away.
    if mode == "bug" {
        let mut scene = build_scene(false, &mut tri_count);
        scene.shadow_epsilon = 0.0;
        let camera = Camera::new(front, target, up, FOV, aspect);
        let start = Instant::now();
        let mut film = render_scene(&camera, &scene, width, height);
        let secs = start.elapsed().as_secs_f32();
        println!("render: {secs:.2} s, {} threads, {tri_count} triangles", rayon::current_num_threads());
        film.save("bug_shadow_acne.png");
        println!("wrote bug_shadow_acne.png");
        return;
    }

    // Normal run: four views
    let scene = build_scene(false, &mut tri_count);

    // 1. Front
    let camera = Camera::new(front, target, up, FOV, aspect);
    let start = Instant::now();
    let mut film = render_scene(&camera, &scene, width, height);
    let secs = start.elapsed().as_secs_f32();
    println!("render: {secs:.2} s, {} threads, {tri_count} triangles", rayon::current_num_threads());
    film.save("gems.png");
    println!("wrote gems.png");

    // 2. Left
    let camera = Camera::new(Vec3::new(-7.2, 3.8, 10.2), target, up, FOV, aspect);
    let start = Instant::now();
    let mut film = render_scene(&camera, &scene, width, height);
    let secs = start.elapsed().as_secs_f32();
    println!("render: {secs:.2} s, {} threads, {tri_count} triangles", rayon::current_num_threads());
    film.save("gems_left.png");
    println!("wrote gems_left.png");

    // 3. Right
    let camera = Camera::new(Vec3::new(7.2, 3.8, 10.2), target, up, FOV, aspect);
    let start = Instant::now();
    let mut film = render_scene(&camera, &scene, width, height);
    let secs = start.elapsed().as_secs_f32();
    println!("render: {secs:.2} s, {} threads, {tri_count} triangles", rayon::current_num_threads());
    film.save("gems_right.png");
    println!("wrote gems_right.png");

    // 4. High
    let camera = Camera::new(Vec3::new(0.0, 5.1, 12.0), target, up, FOV, aspect);
    let start = Instant::now();
    let mut film = render_scene(&camera, &scene, width, height);
    let secs = start.elapsed().as_secs_f32();
    println!("render: {secs:.2} s, {} threads, {tri_count} triangles", rayon::current_num_threads());
    film.save("gems_high.png");
    println!("wrote gems_high.png");
}