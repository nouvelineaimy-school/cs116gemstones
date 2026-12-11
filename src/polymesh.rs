/// A PolyMesh is a Shape. A PolyMesh describes the characteristics of a
/// PolyMesh and the hit logic of Polymeshes.
use glam::Vec3;
use crate::material::Material;
use crate::shape::{LocalHit, Shape};
use crate::transform::Transform;

const USE_BOUNDS: bool = true;

#[derive(Clone, Copy)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

/// A ray prepared for the slab test: inv_d = 1 / d, computed once per ray.
/// NOT THE SAME AS Ray from the Camera but we never import it here.
/// so it's okay
pub struct Ray {
    pub o: Vec3,
    pub d: Vec3,
    pub inv_d: Vec3,
}

impl Ray {
    pub fn new(o: Vec3, d: Vec3) -> Self {
        Ray { o, d, inv_d: Vec3::ONE / d }
    }
}

impl Aabb {
    /// The slab test
    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        let t0 = (self.min - ray.o) * ray.inv_d; // t at the three min planes
        let t1 = (self.max - ray.o) * ray.inv_d; // t at the three max planes
        let enter = t0.min(t1).max_element(); // largest of the three entries
        let exit = t0.max(t1).min_element(); // smallest of the three exits
        enter.max(t_min) <= exit.min(t_max) // within the ray's own t range
    }
}

/// The PolyMesh struct
/// vertices - The vertex table, one point per vertex in local frame
/// triangles - The index table, 3 vertex indices per triangle
/// normals - the normal table, unit vertex normals not tied to vertex numbers
/// normal_indices - 3 normal indices per triangle. normal_indices[triangle][corner]
/// transform - the transform on the mesh
/// material - the material of the mesh
pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
    pub normals: Vec<Vec3>,
    pub normal_indices: Vec<[u32; 3]>,
    pub transform: Transform,
    pub material: Material,
    pub bounds: Option<Aabb>,
}

impl Default for PolyMesh {
    /// Creates a new empty PolyMesh with no transform and white matte
    fn default() -> Self {
        PolyMesh::new(
            Transform::identity(),
            Material::new(Vec3::new(255.0, 255.0, 255.0), 
            Vec3::new(0.0, 0.0, 0.0), 1.0, Vec3::ZERO, Vec3::ZERO, 1.0),
        )
    }
}

impl PolyMesh {
    /// Creates an empty polymesh.
    /// transform - the transform on the mesh
    /// material - the material of the mesh
    pub fn new(transform: Transform, material: Material) -> Self {
        PolyMesh {
            vertices: Vec::new(),
            triangles: Vec::new(),
            normals: Vec::new(),
            normal_indices: Vec::new(),
            transform,
            material,
            bounds: None,
        }
    }

    /// Computes the local bounding box from the vertex table so rays that miss
    /// the whole mesh skip the triangle loop. Call after the vertices are set.
    pub fn update_bounds(&mut self) {
        if !USE_BOUNDS || self.vertices.is_empty() {
            self.bounds = None;
            return;
        }
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = Vec3::splat(f32::MIN);
        for v in &self.vertices {
            lo = lo.min(*v);
            hi = hi.max(*v);
        }
        // small pad so rays grazing a face are not culled by rounding
        self.bounds = Some(Aabb { min: lo - Vec3::splat(1e-4), max: hi + Vec3::splat(1e-4) });
    }

    /// The three points of triangle t
    /// t - the triangle
    pub fn corners(&self, t:usize) -> [Vec3; 3] {
        let [i, j, k] = self.triangles[t];
        [self.vertices[i as usize], self.vertices[j as usize], self.vertices[k as usize]]
    }

    /// The three normals of triangle t or None if flat shaded
    /// t - the triangle
    pub fn corner_normals(&self, t:usize) -> Option<[Vec3; 3]> {
        if self.normal_indices.is_empty() {
            return None;
        }
        let [i, j, k] = self.normal_indices[t];
        Some([self.normals[i as usize], self.normals[j as usize], self.normals[k as usize]])
    }

    /// Unit face normal of triangle t. Gives 0 for degenerate triangles.
    /// t - the triangle
    fn face_normal(&self, t: usize) -> Vec3 {
        let [a, b, c] = self.corners(t);
        (b - a).cross(c - a).normalize_or_zero() // CCW (a, b, c) -> points out
    }

    /// vertex -> the triangles that touch it
    fn vertex_map(&self) -> Vec<Vec<usize>> {
        let mut map = vec![Vec::new(); self.vertices.len()];
        for (t, tri) in self.triangles.iter().enumerate() {
            for &v in tri { map[v as usize].push(t); }
        }
        map
    }

    /// Computes vertex normals. A vertex on a crease ends up with one normal per side
    /// crease_deg - largest angle between 2 faces being smoothed together
    pub fn compute_normals(&mut self, crease_deg: f32) {
        // cosine of crease angle
        let cos_crease = crease_deg.to_radians().cos();
        // face normals normalized
        let face_n: Vec<Vec3> = (0..self.triangles.len())
        .map(|t| self.face_normal(t)).collect();
        // around holds the indices of triangles that use vertex v
        let around = self.vertex_map();
        let mut normals = Vec::new();
        let mut normal_indices = Vec::new();
        for (t, tri) in self.triangles.iter().enumerate() {
            let mut ids = [0u32; 3];
            for (corner, &v) in tri.iter().enumerate() {
                let mut n = Vec3::ZERO;
                for &f in &around[v as usize] {
                    if face_n[f].dot(face_n[t]) >= cos_crease { n += face_n[f]; }
                }
                ids[corner] = normals.len() as u32;
                normals.push(n.normalize_or_zero());
            }
            normal_indices.push(ids);
        }
        self.normals = normals;
        self.normal_indices = normal_indices;
    }

    /// Iterator for the triangles in the mesh
    pub fn iter_triangles(&self) -> impl Iterator<Item = ([Vec3; 3], Option<[Vec3; 3]>)> + '_ {
        (0..self.triangles.len()).map(move |t| (self.corners(t), self.corner_normals(t)))
    }

    /// Checks if a ray hits a triangle.
    /// t - the triangle
    /// e - ray origin
    /// d - ray direction
    /// t_min - minimum hit distance
    /// t_max - maximum hit distance
    /// Returns None if it doesn't hit and Some(LocalHit) for the nearest t within range if it hits
    fn hit_triangle(&self, tri:usize, e: Vec3, d: Vec3, t_min: f32, t_max: f32)
    -> Option<LocalHit> {
        // look up corners through index table
        let [a, b, c] = self.corners(tri);
        let e1 = b - a; // the two edge vectors
        let e2 = c - a;
        let p = d.cross(e2);
        let det = e1.dot(p); // = the determinant of the 3x3 system
        if det.abs() < 1e-8 { return None; } // ray parallel to the plane
        let inv = 1.0 / det;
        let s = e - a;
        let beta = s.dot(p) * inv; // Cramer's rule, one unknown at a time ...
        if beta < 0.0 || beta > 1.0 { return None; }
        let q = s.cross(e1);
        let gamma = d.dot(q) * inv; // ... bailing out as soon as one fails
        if gamma < 0.0 || beta + gamma > 1.0 { return None; }
        let t = e2.dot(q) * inv;
        if t < t_min || t > t_max { return None; }

        // flat triangle normal
        let flat = e1.cross(e2).normalize_or_zero();

        // average of the vertex normals
        let alpha = 1.0 - beta - gamma;
        let n = match self.corner_normals(tri) {
            Some([na, nb, nc]) => {
                let smooth = alpha * na + beta * nb + gamma * nc;
                // avoid NaN
                if smooth.length_squared() > 1e-3 {
                    smooth.normalize()
                } else {
                    flat
                }
            }
            None => flat,
        };

        /*
        // n should always face the ray so shade_pixel max(0.0) doesn't
        // throw out a neg value
        if n.dot(d) > 0.0 {
            n = -n;
        }*/

        Some(LocalHit {t, n})
    }

    
}

impl Shape for PolyMesh {
    /// Getter for transform
    fn transform(&self) -> Transform {
        self.transform.clone()
    }
    /// Getter for material 
    fn material(&self) -> Material {
        self.material.clone()
    }

    /// Checks if a ray hits the PolyMesh in local frame
    /// e - ray origin
    /// d - ray direction
    /// t_min - minimum hit distance
    /// t_max - maximum hit distance
    /// Returns None if it doesn't hit and Some(LocalHit) for the nearest t within range if it hits
    fn local_hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<LocalHit> {
        // lecture 15 (NaN slide): reject any ray whose origin or direction is not finite
        if !(e.is_finite() && d.is_finite()) {
            return None;
        }
        // lecture 15: one box test rules out every triangle if the ray misses the mesh.
        // inv_d is computed once here; no box yet means test everything.
        if let Some(b) = &self.bounds {
            let ray = Ray::new(e, d);
            if !b.hit(&ray, t_min, t_max) {
                return None;
            }
        }
        let mut best: Option<LocalHit> = None;
        let mut closest = t_max;
        // then the brute-force loop over the triangles
        for t in 0..self.triangles.len() {
            if let Some(h) = self.hit_triangle(t, e, d, t_min, closest) {
                closest = h.t; // only nearer hits from now on
                best = Some(h);
            }
        }
    best
    }
}

// Generated tests

#[cfg(test)]
mod tests {
    use super::*;

    fn one_triangle() -> PolyMesh {
        let mut m = PolyMesh::default();
        m.vertices = vec![Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)];
        m.triangles = vec![[0, 1, 2]];
        m
    }

    fn unit_box() -> Aabb {
        Aabb { min: Vec3::ZERO, max: Vec3::ONE }
    }

    #[test]
    fn bounding_box_does_not_change_which_rays_hit() {
        let rays = [
            (Vec3::new(0.25, 0.25, 5.0), Vec3::new(0.0, 0.0, -1.0)), // hits
            (Vec3::new(2.0, 2.0, 5.0), Vec3::new(0.0, 0.0, -1.0)),   // misses the box
            (Vec3::new(0.9, 0.9, 5.0), Vec3::new(0.0, 0.0, -1.0)),   // in the box, misses the triangle
        ];
        let mut m = one_triangle();
        let without: Vec<bool> = rays.iter().map(|(e, d)| m.local_hit(*e, *d, 1e-3, f32::MAX).is_some()).collect();
        m.update_bounds();
        let with: Vec<bool> = rays.iter().map(|(e, d)| m.local_hit(*e, *d, 1e-3, f32::MAX).is_some()).collect();
        assert_eq!(without, with);
        assert_eq!(with, vec![true, false, false]);
    }

    #[test]
    fn slab_test_hits_and_misses() {
        let b = unit_box();
        let hit = |o: Vec3, d: Vec3| b.hit(&Ray::new(o, d), 0.0, f32::MAX);
        assert!(hit(Vec3::new(0.5, 0.5, 5.0), Vec3::new(0.0, 0.0, -1.0)));
        assert!(!hit(Vec3::new(5.0, 5.0, 5.0), Vec3::new(0.0, 0.0, -1.0)));
        // diagonal ray through the box, and one that passes beside it
        assert!(hit(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0)));
        assert!(!hit(Vec3::new(-1.0, 2.0, 0.5), Vec3::new(1.0, 1.0, 0.0)));
    }

    #[test]
    fn slab_test_handles_rays_travelling_in_the_negative_direction() {
        // the "max" plane is crossed first: this is why the code takes min/max of each pair
        let b = unit_box();
        assert!(b.hit(&Ray::new(Vec3::new(5.0, 0.5, 0.5), Vec3::new(-1.0, 0.0, 0.0)), 0.0, f32::MAX));
    }

    #[test]
    fn slab_test_respects_the_ray_range() {
        let b = unit_box();
        let ray = Ray::new(Vec3::new(0.5, 0.5, 5.0), Vec3::new(0.0, 0.0, -1.0)); // enters at t = 4
        assert!(!b.hit(&ray, 0.0, 3.0)); // t_max stops short of the box
        assert!(!b.hit(&ray, 7.0, f32::MAX)); // t_min starts after the box
        assert!(b.hit(&ray, 0.0, 4.5));
    }

    #[test]
    fn non_finite_rays_are_rejected() {
        let mut m = one_triangle();
        m.update_bounds();
        assert!(m.local_hit(Vec3::new(f32::NAN, 0.25, 5.0), Vec3::new(0.0, 0.0, -1.0), 1e-3, f32::MAX).is_none());
        assert!(m.local_hit(Vec3::new(0.25, 0.25, 5.0), Vec3::new(0.0, f32::NAN, -1.0), 1e-3, f32::MAX).is_none());
    }
}