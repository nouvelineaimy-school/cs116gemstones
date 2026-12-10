/// Render renders a scene, shading parts of an image based on hits

use std::f32::consts::{TAU, PI};
use glam::Vec3;
use rayon::prelude::*;
use crate::camera::{Camera, Ray};
use crate::film::{Color, Film};
use crate::material::{shade_pixel, transmittance};
use crate::scene::Scene;

/// How many times the ray bounces (for reflection + refraction)
const MAX_DEPTH: u32 = 16;
/// If a branch contributes MIN_WEIGHT of a pixel then abandon it
const MIN_WEIGHT: f32 = 0.005;
/// Epsilon offset for secondary rays so they don't re-hit a surface they just left
const EPSILON: f32 = 1e-3;
/// Antialiasing grid. My code traces AA_GRID x AA_GRID per pixel.
const AA_GRID: u32 = 2;
/// Tone mapping controls
const EXPOSURE: f32 = 1.0;
const KNEE: f32 = 0.6;
/// Brightest value one sample may contribute
const SAMPLE_CLAMP: f32 = 8.0;
/// Panel grid of the studio environment
const PANELS_U: i32 = 28;
const PANELS_V: i32 = 12;
/// Distance fog on camera rays only
const FOG_START: f32 = 14.0;
const FOG_DENSITY: f32 = 0.12;

/// Mirror reflection of direction d about unit normal n
fn reflect(d: Vec3, n: Vec3) -> Vec3 {
    d - 2.0 * d.dot(n) * n
}

/// Refract unit direction `d` through the unit normal `n` (which faces the
/// side `d` comes from). `eta` = n / n_t. None: total internal reflection.
fn refract(d: Vec3, n: Vec3, eta: f32) -> Option<Vec3> {
    let cos_theta = -d.dot(n); // > 0 for a ray coming in
    let k = 1.0 - eta * eta * (1.0 - cos_theta * cos_theta);
    if k < 0.0 {
        return None; // sin(phi) > 1
    }
    let tangent = eta * (d + cos_theta * n); // scaled tangent part
    Some(tangent - k.sqrt() * n) // minus cos(phi) n
}

// Schlick's approximation of the Fresnel reflectance R(theta).
/// `cos_theta`- cosine of the angle on the AIR side (0..1); `n_t`: IOR of the glass.
fn schlick(cos_theta: f32, n_t: f32) -> f32 {
let r0 = ((n_t - 1.0) / (n_t + 1.0)).powi(2); // head-on reflectance: 0.04 for glass
r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}
// glass: schlick(cos 0°) = 0.04 (cos 60°) = 0.07 (cos 80°) = 0.41 (cos 90°) = 1.00

/// Which cosine to feed Schlick: going IN, the incident angle theta;
/// going OUT, the angle of the REFRACTED ray t (that is the air side).
/// d - unit incoming direction
/// t - unit refracted direction
/// n_f - unit normal facing the incoming ray
/// entering - true if the ray is entering the glass
fn fresnel_cos(d: Vec3, t: Vec3, n_f: Vec3, entering: bool) -> f32 {
if entering { -d.dot(n_f) } else { -t.dot(n_f) }
}

/// Tone curve for one value (see KNEE)
fn tone(x: f32) -> f32 {
    let x = x.max(0.0);
    if x <= KNEE {
        x
    } else {
        KNEE + (1.0 - KNEE) * (1.0 - (-(x - KNEE) / (1.0 - KNEE)).exp())
    }
}

/// At the horizon, create a glow at the edge of the floor
fn horizon(scene: &Scene) -> Color {
    scene.background * 2.0
}

/// If a camera ray misses everything then it sees the glow at
/// the horizon fading into darkness.
fn sky(d: Vec3, scene: &Scene) -> Color {
    let k = (d.normalize().y / 0.5).clamp(0.0, 1.0);
    horizon(scene) * (1.0 - k) + scene.background * 0.6 * k
}

/// (Generated) Cheap deterministic hash of two integers to [0, 1]
fn hash2(a: i32, b: i32) -> f32 {
    let mut h = (a as u32).wrapping_mul(374761393) ^ (b as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    (h & 0xFFFF) as f32 / 65535.0
}

/// (Generated) Linear light to sRGB-encoded values (0 to 1). Image files and monitors
/// aren't linear. Linear values written directly will look too dark, so apply
/// an inverse curve before saving.
fn srgb_encode(c: Vec3) -> Vec3 {
    // defines a small closure that encodes one channel
    let f = |x: f32| {
        let x = x.clamp(0.0, 1.0); // guard out of range
        // handle very dark values with a straight line
        if x <= 0.0031308 { 
            12.92 * x 
        } else { 
            // for anything else, raise to camera gamma (1/2.2) to undo screen's curve
            1.055 * x.powf(1.0 / 2.2) - 0.055
         }
    };
    Vec3::new(f(c.x), f(c.y), f(c.z))
}

/// Hue-preserving tone mapping. The whole color is compressed by its brightest
/// channel, so bright colored light stays colored instead of washing out to
/// white (per-channel compression would push every bright color toward white).
fn tone_color(c: Vec3) -> Vec3 {
    let c = c.max(Vec3::ZERO) * EXPOSURE;
    let m = c.max_element();
    if m <= KNEE { c } else { c * (tone(m) / m) }
}

/// Caps one sample's brightness, keeping its hue (scale by the brightest channel).
fn limit_sample(c: Vec3) -> Vec3 {
    let c = c.max(Vec3::ZERO);
    let m = c.max_element();
    if m > SAMPLE_CLAMP { c * (SAMPLE_CLAMP / m) } else { c }
}

/// Direction to uv
/// d - unit direction
fn direction_to_uv(d: Vec3) -> (f32, f32) {
    let phi = d.x.atan2(-d.z); // -pi..=pi
    let u = phi / TAU + 0.5; // 0..=1
    let theta = d.y.clamp(-1.0, 1.0).acos(); // clamp: rounding can push d.y past 1 -> NaN
    (u, theta / PI)
}

/// (Generated) What a secondary ray sees when it escapes the scene.
/// Creates sparkle effect on the gems due to the gems reflecting a dark room
/// with random patches of bright rectangles and circles here and there.
/// d - ray direction
fn environment(d: Vec3, scene: &Scene) -> Color {
    let d = d.normalize();
    let mut c = scene.background * (1.0 + 2.0 * d.y.max(0.0));

    // Panel grid over the sphere of directions, but only high in the sky. The glossy
    // floor mirrors the sky up to (camera pitch + half the vertical field of view),
    // and panels inside that range show up as bright shapes on the floor. So the
    // cutoff below must stay above sin(that angle); with the current camera it is
    // about 29 degrees, and the cutoff is 38.
    if d.y > 0.62 {
        let (su, sv) = direction_to_uv(d);
        let u = su * PANELS_U as f32;
        let v = sv * PANELS_V as f32;
        // wrap the column index like a REPEAT texture 
        let h = hash2((u.floor() as i32).rem_euclid(PANELS_U), v.floor() as i32);
        // soft edges: each panel fades to dark at its border, like a softbox grid
        let edge = |f: f32| ((f.min(1.0 - f)) / 0.2).clamp(0.0, 1.0);
        let w = edge(u - u.floor()) * edge(v - v.floor());
        let w = w * w * (3.0 - 2.0 * w);
        if h < 0.25 {
            c += Vec3::splat(1.7 * w); // bright panel
        } else if h < 0.4 {
            c += Vec3::new(0.8, 0.75, 0.6) * w; // dimmer, slightly warm panel
        }
    }

    // large softboxes, high overhead: (direction, cosine where the box starts to fade
    // in, cosine where it is full). Their lowest edge must also stay above the
    // floor's reflected range.
    let boxes = [
        (Vec3::new(0.3, 0.9, 0.3), 0.92, 0.95),
        (Vec3::new(-0.5, 1.0, 0.2), 0.92, 0.95),
        (Vec3::new(0.0, 1.0, 0.0), 0.92, 0.96),
    ];
    for (dir, c0, c1) in boxes {
        let k = ((d.dot(dir.normalize()) - c0) / (c1 - c0)).clamp(0.0, 1.0);
        c += Vec3::splat(1.8 * k);
    }
    c
}

/// (Generated) Traces a secondary ray, skipping it if its contribution is negligible.
/// coeff - how much of the ray's color reaches the surface (k_t * R, etc.)
/// weight - product of the coefficients so far along this path
/// ch - which wavelength (0 = red, 1 = green, 2 = blue) this path is tracing
fn spawn(origin: Vec3, dir: Vec3, coeff: Vec3, scene: &Scene, depth: u32, weight: f32, ch: usize) -> Color {
    let w = weight * coeff.max_element();
    if w < MIN_WEIGHT {
        return Vec3::ZERO;
    }
    coeff * color(&Ray { origin, direction: dir }, scene, depth + 1, w, ch)
}

/// Recursive shading for each ray with mirror, dielectric, dispersion and absorption.
/// ray - the ray to trace
/// scene - the scene
/// depth - current recursion depth
/// weight - how much this ray can still matter to the pixel (1.0 for camera rays)
/// ch - the wavelength being traced
pub fn color(ray: &Ray, scene: &Scene, depth: u32, weight: f32, ch: usize) -> Color {
    if depth > MAX_DEPTH {
        // a trapped ray will eventually escape
        return environment(ray.direction, scene);
    }
    let hit = match scene.hit(ray.origin, ray.direction, EPSILON, f32::MAX) {
        Some(h) => h,
        None => {
            // on a miss, camera rays of depth 0 see the plain sky while bounced
            // rays see the bright environment
            return if depth == 0 { sky(ray.direction, scene) } 
            else { environment(ray.direction, scene) };
        }
    };
    let p = hit.p;
    let m = &hit.material;
    let d = ray.direction.normalize();

    // L = m.k_a*I_a + (diffuse + specular) for each unblocked light
    let mut l = if hit.facing_front || m.k_t == Vec3::ZERO {
        shade_pixel(&hit, ray, scene)
    } else {
        Vec3::ZERO
    };

    if m.k_m != Vec3::ZERO {
        // mirror reflection
        let r = reflect(d, hit.n);
        l += spawn(p + EPSILON * r, r, m.k_m, scene, depth, weight, ch);
    }

    if m.k_t != Vec3::ZERO {
        // dielectric
        let entering = hit.facing_front;
        let n_f = hit.n;
        let ior = m.ior + (ch as f32 - 1.0) * m.dispersion;
        let (n_i, n_t) = if entering { (1.0, ior) } else { (ior, 1.0) };
        let eta = n_i / n_t;

        let r = reflect(d, n_f);
        let t = refract(d, n_f, eta); // None on TIR
        let big_r = match t {
            None => 1.0, // all of it reflects
            Some(t) => schlick(fresnel_cos(d, t, n_f, entering), ior),
        };

        l += spawn(p + EPSILON * r, r, m.k_t * big_r, scene, depth, weight, ch);
        if let Some(t) = t {
            l += spawn(p + EPSILON * t, t, m.k_t * (1.0 - big_r), scene, depth, weight, ch);
        }
    }

    // Beer Lambert absorption
    //  a hit on a back face means this ray just travelled through
    // the material, so everything it brings back is dimmed by the distance.
    if !hit.facing_front && m.absorb != Vec3::ZERO {
        l *= transmittance(m.absorb, hit.t * ray.direction.length());
    }

    // distance fog, camera rays only: the far floor melts into the horizon glow
    if depth == 0 {
        let dist = hit.t * ray.direction.length();
        let fog = 1.0 - (-(dist - FOG_START).max(0.0) * FOG_DENSITY).exp();
        l = l * (1.0 - fog) + horizon(scene) * fog;
    }
    l
}

/// Traces one camera ray and tone-maps the result (linear light, 0 to 1).
/// If any material is dispersive, red, green and blue are traced separately
/// (each with its own index of refraction); otherwise one trace is enough.
/// s, t - horizontal / vertical fraction across the viewport (t = 0 is the bottom)
fn trace_sample(camera: &Camera, scene: &Scene, s: f32, t: f32, dispersive: bool) -> Color {
    let ray = camera.get_ray(s, t); // primary ray

    let c = if dispersive {
        let mut c = Vec3::ZERO;
        for ch in 0..3 {
            c[ch] = color(&ray, scene, 0, 1.0, ch)[ch];
        }
        c
    } else {
        color(&ray, scene, 0, 1.0, 1)
    };
    limit_sample(c)
}

/// Renders one pixel with stratified jittered supersampling: the pixel is cut
/// into AA_GRID x AA_GRID cells and one randomly placed ray is traced in each.
/// Samples are tone-mapped BEFORE averaging, so a single blazing sparkle sample
/// cannot swamp the pixel. The average is taken in linear light and only then
/// gamma-encoded (sRGB) to 0-255, which is the correct order for antialiasing.
fn render_pixel(camera: &Camera, scene: &Scene, x: u32, y: u32,
                width: u32, height: u32, dispersive: bool) -> Color {
    let n = AA_GRID;
    let mut sum = Vec3::ZERO;
    for sy in 0..n {
        for sx in 0..n {
            let (u, v) = if n == 1 {
                (0.5, 0.5) // no antialiasing: sample the pixel center
            } else {
                let kx = (x * n + sx) as i32;
                let ky = (y * n + sy) as i32;
                (
                    (sx as f32 + hash2(kx, ky)) / n as f32,
                    (sy as f32 + hash2(kx + 100_003, ky + 7)) / n as f32,
                )
            };
            // film row 0 is the top while the camera puts t = 0 at the bottom
            let s = (x as f32 + u) / width as f32;
            let t = 1.0 - (y as f32 + v) / height as f32;
            sum += trace_sample(camera, scene, s, t, dispersive);
        }
    }
    srgb_encode(tone_color(sum / (n * n) as f32)) * 255.0
}

/// Renders a Scene, one row per parallel task.
/// camera - the camera object with angles, position, and everything
/// scene - the scene with all its shapes
/// width - width in pixels
/// height - height in pixels
pub fn render_scene(camera: &Camera, scene: &Scene, width: u32, height: u32) -> Film {
    let dispersive = scene.has_dispersion();

    //lend each row of one image buffer to one task. No row has two
    // writers and the scene is only read, so no locks are needed.
    let w = width as usize;
    let mut pixels = vec![Vec3::ZERO; w * height as usize];
    pixels
        .par_chunks_mut(w)
        .enumerate()
        .for_each(|(y, row)| {
            for (x, pixel) in row.iter_mut().enumerate() {
                *pixel = render_pixel(camera, scene, x as u32, y as u32, width, height, dispersive);
            }
        });

    let mut film = Film::new(width, height);
    for (i, c) in pixels.iter().enumerate() {
        film.set_pixel((i % w) as u32, (i / w) as u32, *c);
    }
    film
}

// Generated tests
#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: Vec3) -> bool {
        a.abs_diff_eq(b, 1e-3)
    }

    #[test]
    fn srgb_keeps_black_and_white() {
        assert!(close(srgb_encode(Vec3::ZERO), Vec3::ZERO));
        assert!(close(srgb_encode(Vec3::ONE), Vec3::ONE));
    }

    #[test]
    fn srgb_brightens_midtones() {
        // linear 0.5 is about 0.735 on screen; linear 0.2 is about 0.484
        assert!(close(srgb_encode(Vec3::splat(0.5)), Vec3::splat(0.7354)));
        assert!(close(srgb_encode(Vec3::splat(0.2)), Vec3::splat(0.4845)));
    }

    #[test]
    fn tone_mapping_leaves_dim_colors_alone() {
        let c = Vec3::new(0.5, 0.3, 0.1);
        assert!(close(tone_color(c), c));
    }

    #[test]
    fn tone_mapping_compresses_bright_colors_but_keeps_their_hue() {
        let c = Vec3::new(4.0, 2.0, 1.0);
        let t = tone_color(c);
        assert!(t.max_element() <= 1.0);
        // same ratios between channels as before
        assert!((t.x / t.y - 2.0).abs() < 1e-3);
        assert!((t.y / t.z - 2.0).abs() < 1e-3);
    }
}