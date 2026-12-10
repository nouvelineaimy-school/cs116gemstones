/// Procedural gemstone meshes. Every facet is a flat triangle (or two
/// coplanar triangles), so the meshes carry no vertex normals.
use std::f32::consts::{FRAC_PI_2, PI, SQRT_2};
use glam::Vec3;
use crate::material::Material;
use crate::polymesh::PolyMesh;
use crate::transform::Transform;
use std::f32::consts::TAU;

/// Proportions of a round brilliant cut.
/// folds - rotational symmetry (8 for the classic brilliant)
/// table_ratio - table diameter / average girdle diameter
/// crown_angle - angle of the bezel (main crown) facets above the girdle plane, degrees
/// pavilion_angle - angle of the pavilion main facets below the girdle plane, degrees
/// girdle - girdle thickness as a fraction of the girdle radius
/// star_frac - how far the star points reach from the table edge toward the girdle (0-1)
/// lower_girdle_frac - how far down the pavilion the lower girdle facets reach (0-1)
#[derive(Clone)]
pub struct BrilliantCut {
    pub folds: usize,
    pub table_ratio: f32,
    pub crown_angle: f32,
    pub pavilion_angle: f32,
    pub girdle: f32,
    pub star_frac: f32,
    pub lower_girdle_frac: f32,
}

impl BrilliantCut {
    /// GIA-based ideal proportions
    pub fn ideal() -> Self {
        BrilliantCut {
            folds: 8,
            table_ratio: 0.56,
            crown_angle: 34.5,
            pavilion_angle: 40.8,
            girdle: 0.03,
            star_frac: 0.5,
            lower_girdle_frac: 0.75,
        }
    }

    /// Height from culet to table, in the stone's local frame
    pub fn total_height(&self) -> f32 {
        let tan_c = self.crown_angle.to_radians().tan();
        let tan_p = self.pavilion_angle.to_radians().tan();
        tan_p + self.girdle + (1.0 - self.table_ratio) * tan_c
    }
}

/// (AI-assisted) Builds a round brilliant PolyMesh from the cut proportions.
/// cut - the proportions
/// transform - placement and such of the stone
/// material - the material of the stone
///
/// Facets (n = folds): table (n-gon), n star, n bezel kites, 2n upper girdle,
/// 2n girdle band, 2n lower girdle, n pavilion mains, 1 culet point.
/// The kites are split into two coplanar triangles, and every vertex height is
/// chosen so each facet really is a plane at the requested angle.
pub fn brilliant(cut: &BrilliantCut, transform: Transform, material: Material) -> PolyMesh {
    let n = cut.folds;
    let dphi = 2.0 * PI / n as f32;
    let cos_h = (dphi / 2.0).cos();
    let tan_c = cut.crown_angle.to_radians().tan();
    let tan_p = cut.pavilion_angle.to_radians().tan();

    let r_table = cut.table_ratio;
    let r_star = r_table + cut.star_frac * (1.0 - r_table);
    let r_tip = 1.0 - cut.lower_girdle_frac; // radius of the lower girdle tips

    // heights, culet at y = 0
    let y_gb = tan_p; // girdle bottom
    let y_gt = y_gb + cut.girdle; // girdle top
    let y_table = y_gt + (1.0 - r_table) * tan_c;
    // a star point sits on the planes of both neighboring bezels
    let y_star = y_gt + (1.0 - r_star * cos_h) * tan_c;
    // a lower girdle tip sits on the planes of both neighboring pavilion mains
    let y_tip = r_tip * cos_h * tan_p;

    let pt = |r: f32, ang: f32, y: f32| Vec3::new(r * ang.cos(), y, r * ang.sin());

    // vertex layout
    //T [0, n) - table corners, angle i*dphi
    // S [n, 2n) - star points, angle (i+1/2)*dphi
    // Gt [2n, 4n) - girdle top ring, 2n points (even = bezel tip, odd = between)
    // Gb [4n, 6n) - girdle bottom ring
    // P [6n, 7n) - lower girdle tips, angle (i+1/2)*dphi
    // C  7n - culet
    let t = |i: usize| (i % n) as u32;
    let s = |i: usize| (n + i % n) as u32;
    let gt = |k: usize| (2 * n + k % (2 * n)) as u32;
    let gb = |k: usize| (4 * n + k % (2 * n)) as u32;
    let p = |i: usize| (6 * n + i % n) as u32;
    let c = (7 * n) as u32;

    let mut vertices = Vec::with_capacity(7 * n + 1);
    for i in 0..n { vertices.push(pt(r_table, i as f32 * dphi, y_table)); }
    for i in 0..n { vertices.push(pt(r_star, (i as f32 + 0.5) * dphi, y_star)); }
    for k in 0..2 * n { vertices.push(pt(1.0, k as f32 * dphi / 2.0, y_gt)); }
    for k in 0..2 * n { vertices.push(pt(1.0, k as f32 * dphi / 2.0, y_gb)); }
    for i in 0..n { vertices.push(pt(r_tip, (i as f32 + 0.5) * dphi, y_tip)); }
    vertices.push(Vec3::ZERO);

    // triangles, in any winding; fixed below
    let mut tris: Vec<[u32; 3]> = Vec::new();
    // table
    for i in 1..n - 1 { tris.push([t(0), t(i), t(i + 1)]); }
    for i in 0..n {
        let (prev, next) = (i + n - 1, i + 1);
        // star
        tris.push([t(i), t(next), s(i)]);
        // bezel kite: T_i, S_prev, B_i, S_i
        tris.push([t(i), s(prev), gt(2 * i)]);
        tris.push([t(i), gt(2 * i), s(i)]);
        // upper girdle: S_i with B_i, U_i, B_next
        tris.push([s(i), gt(2 * i), gt(2 * i + 1)]);
        tris.push([s(i), gt(2 * i + 1), gt(2 * next)]);
        // lower girdle: P_i with M_i, L_i, M_next
        tris.push([p(i), gb(2 * i), gb(2 * i + 1)]);
        tris.push([p(i), gb(2 * i + 1), gb(2 * next)]);
        // pavilion main kite: C, P_prev, M_i, P_i
        tris.push([c, p(prev), gb(2 * i)]);
        tris.push([c, gb(2 * i), p(i)]);
    }
    // girdle band
    for k in 0..2 * n {
        tris.push([gt(k), gt(k + 1), gb(k + 1)]);
        tris.push([gt(k), gb(k + 1), gb(k)]);
    }

    // the stone is convex, so an interior point tells us which way is out:
    // flip any triangle whose normal points toward the inside
    let inside = vertices.iter().fold(Vec3::ZERO, |a, v| a + *v) / vertices.len() as f32;
    for tri in tris.iter_mut() {
        let [a, b, cc] = [vertices[tri[0] as usize], vertices[tri[1] as usize], vertices[tri[2] as usize]];
        let normal = (b - a).cross(cc - a);
        let centroid = (a + b + cc) / 3.0;
        if normal.dot(centroid - inside) < 0.0 {
            tri.swap(1, 2);
        }
    }

    let mut mesh = PolyMesh::new(transform, material);
    mesh.vertices = vertices;
    mesh.triangles = tris;
    mesh.update_bounds();
    // normals / normal_indices stay empty: flat shaded facets
    mesh
}

/// (Generated) Convex hull of a point set as outward-wound triangles. Points that lie in the
/// same supporting plane are merged into 1 polygon facet (then fan-triangulated),
/// so every facet of the result is a true plane. Points that are not on the hull
/// are simply left out.
fn convex_hull(points: &[Vec3]) -> Vec<[u32; 3]> {
    const EPS: f32 = 1e-4;
    let n = points.len();
    let centroid = points.iter().fold(Vec3::ZERO, |a, p| a + *p) / n as f32;
    let mut planes: Vec<(Vec3, f32)> = Vec::new(); // (outward normal, offset) already done
    let mut tris: Vec<[u32; 3]> = Vec::new();

    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let nrm = (points[j] - points[i]).cross(points[k] - points[i]);
                if nrm.length() < 1e-6 {
                    continue; // collinear
                }
                let mut nrm = nrm.normalize();
                let mut d = nrm.dot(points[i]);

                // a supporting plane has every point on one side of it
                let (mut above, mut below) = (false, false);
                for p in points {
                    let s = nrm.dot(*p) - d;
                    if s > EPS { above = true; } else if s < -EPS { below = true; }
                }
                if above && below {
                    continue;
                }
                // orient outward: the centroid is inside, so it must be behind the plane
                if nrm.dot(centroid) - d > 0.0 {
                    nrm = -nrm;
                    d = -d;
                }
                // skip planes already handled through another triple of its points
                if planes.iter().any(|(pn, pd)| pn.abs_diff_eq(nrm, 1e-4) && (pd - d).abs() < 1e-4) {
                    continue;
                }
                planes.push((nrm, d));

                // all points in this plane form one convex polygon: sort them
                // counterclockwise around the normal and fan-triangulate
                let mut members: Vec<usize> = (0..n)
                    .filter(|&m| (nrm.dot(points[m]) - d).abs() <= EPS)
                    .collect();
                let c = members.iter().fold(Vec3::ZERO, |a, &m| a + points[m]) / members.len() as f32;
                let mut u = points[members[0]] - c;
                if u.length() < 1e-6 {
                    u = points[members[1]] - c;
                }
                let u = u.normalize();
                let v = nrm.cross(u);
                members.sort_by(|&a, &b| {
                    let (pa, pb) = (points[a] - c, points[b] - c);
                    let aa = pa.dot(v).atan2(pa.dot(u));
                    let ab = pb.dot(v).atan2(pb.dot(u));
                    aa.partial_cmp(&ab).unwrap()
                });
                for m in 1..members.len() - 1 {
                    tris.push([members[0] as u32, members[m] as u32, members[m + 1] as u32]);
                }
            }
        }
    }
    tris
}

/// Proportions of an emerald (step) cut: a rectangle with truncated corners,
/// stepped facets on the crown and pavilion, and a keel line instead of a culet.
/// The stone is built with half-width 1 (along z), keel along x on the ground,
/// table up (+y).
///
/// aspect - length / width
/// corner_cut - size of the truncated corners, as a fraction of the half-width
/// table_ratio - table width / girdle width
/// crown_angle - angle of the topmost crown step, degrees (lower steps are steeper)
/// pavilion_angle - angle of the bottom pavilion facets, degrees (upper steps are steeper)
/// girdle - girdle thickness as a fraction of the half-width
/// steps - number of step rings on the crown and on the pavilion
/// pavilion_inset - how far in (fraction of half-width) the last pavilion step ends
#[derive(Clone)]
pub struct EmeraldCut {
    pub aspect: f32,
    pub corner_cut: f32,
    pub table_ratio: f32,
    pub crown_angle: f32,
    pub pavilion_angle: f32,
    pub girdle: f32,
    pub steps: usize,
    pub pavilion_inset: f32,
}

impl EmeraldCut {
    /// Classic emerald-cut proportions.
    pub fn classic() -> Self {
        EmeraldCut {
            aspect: 1.35,
            corner_cut: 0.40,
            table_ratio: 0.64,
            crown_angle: 20.0,
            pavilion_angle: 42.0,
            girdle: 0.03,
            steps: 2,
            pavilion_inset: 0.5,
        }
    }
}

/// Insetting a truncated rectangle by `o` on every side shrinks its corner cut
/// by (2 - sqrt 2) * o, so all edges stay parallel to the originals.
const INSET_CUT: f32 = 2.0 - SQRT_2;
/// How much steeper each step is than the one above it on the crown (or below it
/// on the pavilion). Angles must get flatter toward the table and toward the
/// keel for the stone to stay convex.
const STEP_BIAS: f32 = 8.0;
/// The eight corners of a truncated rectangle at height y.
/// hx, hz - half-length and half-width
/// cut - how much of each corner is cut off
fn octagon(hx: f32, hz: f32, cut: f32, y: f32) -> [Vec3; 8] {
    [
        Vec3::new(hx - cut, y, hz),
        Vec3::new(-(hx - cut), y, hz),
        Vec3::new(-hx, y, hz - cut),
        Vec3::new(-hx, y, -(hz - cut)),
        Vec3::new(-(hx - cut), y, -hz),
        Vec3::new(hx - cut, y, -hz),
        Vec3::new(hx, y, -(hz - cut)),
        Vec3::new(hx, y, hz - cut),
    ]
}

/// (AI-assisted) Builds an emerald-cut PolyMesh. The vertices are stacked octagon rings (each
/// inset ring keeps every edge parallel to the one below, so each step facet is
/// planar) plus the two ends of the keel; the convex hull turns them into facets.
/// cut - the proportions
/// transform - placement of the stone (pivot on the keel)
/// material - the material of the stone
pub fn emerald_cut(cut: &EmeraldCut, transform: Transform, material: Material) -> PolyMesh {
    let (hx, hz) = (cut.aspect, 1.0);
    let steps = cut.steps;
    let mut pts: Vec<Vec3> = Vec::new();

    // girdle (girdle top at y = 0 for now; everything is shifted up at the end)
    pts.extend(octagon(hx, hz, cut.corner_cut, -cut.girdle));
    pts.extend(octagon(hx, hz, cut.corner_cut, 0.0));

    // crown steps, rising from the girdle to the table
    let step_in = (1.0 - cut.table_ratio) * hz / steps as f32;
    let mut y = 0.0;
    for k in 1..=steps {
        let angle = cut.crown_angle + STEP_BIAS * (steps - k) as f32;
        y += step_in * angle.to_radians().tan();
        let o = k as f32 * step_in;
        let c = cut.corner_cut - INSET_CUT * o;
        assert!(c > 0.02, "corner_cut is too small for this table_ratio");
        pts.extend(octagon(hx - o, hz - o, c, y));
    }

    // pavilion steps, descending from the girdle bottom
    let step_in = cut.pavilion_inset * hz / steps as f32;
    let mut y = -cut.girdle;
    for k in 1..=steps {
        let angle = cut.pavilion_angle + STEP_BIAS * (steps - k + 1) as f32;
        y -= step_in * angle.to_radians().tan();
        let o = k as f32 * step_in;
        let c = cut.corner_cut - INSET_CUT * o;
        assert!(c > 0.02, "corner_cut is too small for this pavilion_inset");
        pts.extend(octagon(hx - o, hz - o, c, y));
    }

    // keel: a ridge as long as the last ring's length minus its width, so that the
    // end facets and the long facets all slope at the same pavilion angle
    let o = cut.pavilion_inset * hz;
    let (hx_l, hz_l) = (hx - o, hz - o);
    let y_keel = y - hz_l * cut.pavilion_angle.to_radians().tan();
    pts.push(Vec3::new(hx_l - hz_l, y_keel, 0.0));
    pts.push(Vec3::new(-(hx_l - hz_l), y_keel, 0.0));

    // put the keel on y = 0
    for p in pts.iter_mut() {
        p.y -= y_keel;
    }

    let triangles = convex_hull(&pts);
    let mut mesh = PolyMesh::new(transform, material);
    mesh.vertices = pts;
    mesh.triangles = triangles;
    mesh.update_bounds();
    mesh
}


/// Proportions of a cabochon: a smooth dome over a flat base. The dome is a
/// fine mesh of flat triangles with smoothed vertex normals (the base keeps its
/// sharp edge). Built with half-width 1 (along z), base on y = 0, dome up.
///
/// segments - triangles around the dome
/// rings - bands from the base edge to the top
/// aspect - length / width of the oval base (1.0 = round)
/// height - dome height as a fraction of the half-width
#[derive(Clone)]
pub struct CabochonCut {
    pub segments: usize,
    pub rings: usize,
    pub aspect: f32,
    pub height: f32,
}

impl CabochonCut {
    /// An oval cabochon.
    pub fn oval() -> Self {
        CabochonCut { segments: 48, rings: 12, aspect: 1.25, height: 0.75 }
    }
}

/// (AI-assisted) Builds a cabochon PolyMesh.
/// cut - the proportions
/// transform - placement of the stone (pivot at the center of the base)
/// material - the material of the stone
pub fn cabochon(cut: &CabochonCut, transform: Transform, material: Material) -> PolyMesh {
    let (n, m) = (cut.segments, cut.rings);
    let (rx, rz, h) = (cut.aspect, 1.0, cut.height);

    // ring k sits at latitude theta = 90 deg * k / m (k = 0 is the base edge)
    // after the last ring comes the pole, then the center of the base
    let mut vertices = Vec::with_capacity(n * m + 2);
    for k in 0..m {
        let theta = FRAC_PI_2 * k as f32 / m as f32;
        for i in 0..n {
            let phi = 2.0 * PI * i as f32 / n as f32;
            vertices.push(Vec3::new(
                rx * theta.cos() * phi.cos(),
                h * theta.sin(),
                rz * theta.cos() * phi.sin(),
            ));
        }
    }
    let pole = vertices.len() as u32;
    vertices.push(Vec3::new(0.0, h, 0.0));
    let center = vertices.len() as u32;
    vertices.push(Vec3::ZERO);

    let ring = |k: usize, i: usize| (k * n + i % n) as u32;
    let mut tris: Vec<[u32; 3]> = Vec::new();
    for k in 0..m - 1 {
        for i in 0..n {
            tris.push([ring(k, i), ring(k, i + 1), ring(k + 1, i + 1)]);
            tris.push([ring(k, i), ring(k + 1, i + 1), ring(k + 1, i)]);
        }
    }
    for i in 0..n {
        tris.push([ring(m - 1, i), ring(m - 1, i + 1), pole]); // cap
        tris.push([center, ring(0, i), ring(0, i + 1)]); // flat base
    }

    // convex, so an interior point tells us which way is out
    let inside = Vec3::new(0.0, 0.4 * h, 0.0);
    for tri in tris.iter_mut() {
        let [a, b, c] = [vertices[tri[0] as usize], vertices[tri[1] as usize], vertices[tri[2] as usize]];
        if (b - a).cross(c - a).dot((a + b + c) / 3.0 - inside) < 0.0 {
            tri.swap(1, 2);
        }
    }

    let mut mesh = PolyMesh::new(transform, material);
    mesh.vertices = vertices;
    mesh.triangles = tris;
    // smooth the dome; the 90-degree edge at the base is far over the crease angle
    mesh.compute_normals(30.0);
    mesh.update_bounds();
    mesh
}

// generated tests
#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::Shape;

    fn mat() -> Material {
        Material::new(Vec3::ZERO, Vec3::ZERO, 1.0, Vec3::ZERO, Vec3::ZERO, 1.0)
    }

    fn stone() -> PolyMesh {
        brilliant(&BrilliantCut::ideal(), Transform::identity(), mat())
    }

    #[test]
    fn counts_match_the_facet_layout() {
        let m = stone();
        let n = 8;
        assert_eq!(m.vertices.len(), 7 * n + 1);
        assert_eq!(m.triangles.len(), 14 * n - 2);
        assert!(m.normal_indices.is_empty()); // flat shaded
    }

    #[test]
    fn every_face_normal_points_away_from_the_inside() {
        let m = stone();
        let inside = m.vertices.iter().fold(Vec3::ZERO, |a, v| a + *v) / m.vertices.len() as f32;
        for t in 0..m.triangles.len() {
            let [a, b, c] = m.corners(t);
            let n = (b - a).cross(c - a).normalize();
            assert!(n.dot((a + b + c) / 3.0 - inside) > 0.0, "triangle {} faces inward", t);
        }
    }

    #[test]
    fn stone_is_convex() {
        // every vertex lies on or behind the plane of every face
        let m = stone();
        for t in 0..m.triangles.len() {
            let [a, b, c] = m.corners(t);
            let n = (b - a).cross(c - a).normalize();
            for v in &m.vertices {
                assert!((*v - a).dot(n) < 1e-4, "triangle {} is not a supporting plane", t);
            }
        }
    }

    #[test]
    fn mesh_is_watertight() {
        // every edge is shared by exactly two triangles
        use std::collections::HashMap;
        let m = stone();
        let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
        for tri in &m.triangles {
            for k in 0..3 {
                let (a, b) = (tri[k], tri[(k + 1) % 3]);
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|&c| c == 2));
    }

    #[test]
    fn ray_from_above_hits_the_table() {
        let cut = BrilliantCut::ideal();
        let m = brilliant(&cut, Transform::identity(), mat());
        let h = m
            .hit(Vec3::new(0.1, 5.0, 0.05), Vec3::new(0.0, -1.0, 0.0), 0.001, f32::MAX)
            .expect("should hit the table");
        assert!((h.p.y - cut.total_height()).abs() < 1e-4);
        assert!(h.facing_front);
        assert!((h.n - Vec3::Y).length() < 1e-4);
    }

    #[test]
    fn ray_from_inside_is_a_back_face_hit() {
        let m = stone();
        let h = m
            .hit(Vec3::new(0.1, 0.5, 0.05), Vec3::new(0.0, 1.0, 0.0), 0.001, f32::MAX)
            .expect("should hit the table from below");
        assert!(!h.facing_front);
        assert!(h.n.y < 0.0); // flipped to face the ray
    }
    // ---------- emerald cut ----------

    fn emerald() -> PolyMesh {
        emerald_cut(&EmeraldCut::classic(), Transform::identity(), mat())
    }

    #[test]
    fn emerald_cut_uses_every_vertex() {
        // if a ring vertex is not on the hull, the design is not convex and a
        // step has silently disappeared
        let m = emerald();
        let mut used = vec![false; m.vertices.len()];
        for tri in &m.triangles {
            for &v in tri { used[v as usize] = true; }
        }
        assert!(used.iter().all(|&u| u));
    }

    #[test]
    fn emerald_cut_is_outward_convex_and_watertight() {
        use std::collections::HashMap;
        let m = emerald();
        let inside = m.vertices.iter().fold(Vec3::ZERO, |a, v| a + *v) / m.vertices.len() as f32;
        let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
        for (t, tri) in m.triangles.iter().enumerate() {
            let [a, b, c] = m.corners(t);
            let n = (b - a).cross(c - a).normalize();
            assert!(n.dot((a + b + c) / 3.0 - inside) > 0.0, "triangle {} faces inward", t);
            for v in &m.vertices {
                assert!((*v - a).dot(n) < 1e-3, "triangle {} is not a supporting plane", t);
            }
            for k in 0..3 {
                let (p, q) = (tri[k], tri[(k + 1) % 3]);
                *edges.entry((p.min(q), p.max(q))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|&c| c == 2));
    }

    #[test]
    fn emerald_cut_sits_on_its_keel() {
        let m = emerald();
        let lowest = m.vertices.iter().map(|v| v.y).fold(f32::MAX, f32::min);
        assert!(lowest.abs() < 1e-5);
        let highest = m.vertices.iter().map(|v| v.y).fold(f32::MIN, f32::max);
        let h = m
            .hit(Vec3::new(0.1, 9.0, 0.05), Vec3::new(0.0, -1.0, 0.0), 0.001, f32::MAX)
            .expect("should hit the table");
        assert!((h.p.y - highest).abs() < 1e-4);
        assert!(h.facing_front);
    }

    // ---------- cabochon ----------

    fn dome() -> PolyMesh {
        cabochon(&CabochonCut::oval(), Transform::identity(), mat())
    }

    #[test]
    fn cabochon_is_outward_and_watertight() {
        use std::collections::HashMap;
        let m = dome();
        assert_eq!(m.triangles.len(), 2 * 48 * 12);
        let inside = Vec3::new(0.0, 0.3, 0.0);
        let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
        for (t, tri) in m.triangles.iter().enumerate() {
            let [a, b, c] = m.corners(t);
            let n = (b - a).cross(c - a).normalize();
            assert!(n.dot((a + b + c) / 3.0 - inside) > 0.0, "triangle {} faces inward", t);
            for k in 0..3 {
                let (p, q) = (tri[k], tri[(k + 1) % 3]);
                *edges.entry((p.min(q), p.max(q))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|&c| c == 2));
    }

    #[test]
    fn cabochon_dome_is_smooth_but_the_base_is_flat() {
        let m = dome();
        assert_eq!(m.normal_indices.len(), m.triangles.len());
        // ray from below hits the flat base with a straight-down normal
        let h = m
            .hit(Vec3::new(0.2, -5.0, 0.1), Vec3::new(0.0, 1.0, 0.0), 0.001, f32::MAX)
            .expect("should hit the base");
        assert!(h.p.y.abs() < 1e-4);
        assert!((h.n - Vec3::NEG_Y).length() < 1e-3);
        // ray from above hits near the top of the dome
        let h = m
            .hit(Vec3::new(0.01, 5.0, 0.01), Vec3::new(0.0, -1.0, 0.0), 0.001, f32::MAX)
            .expect("should hit the dome");
        assert!((h.p.y - 0.75).abs() < 0.02);
        assert!(h.facing_front);
    }
}