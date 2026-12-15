//! Surface-area compensation around a SLIM solve. When pins exist or
//! initialization is skipped, the 3D mesh is rescaled so its surface
//! area matches the pre-initialized UV map, and that map area is
//! remembered; after solving, an unpinned result is rescaled back to
//! the remembered area.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/area_compensation.cpp";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written";

/// Stand-in for `slim::SLIMData` with the fields used here:
/// `v` #V×3 mesh positions, `v_o` #V×2 UV positions, `f` #F×3
/// triangles, `b` pinned-vertex indices.
#[derive(Clone, Debug, Default)]
pub struct SlimData {
    pub valid: bool,
    pub v: Vec<[f64; 3]>,
    pub v_o: Vec<[f64; 2]>,
    pub f: Vec<[usize; 3]>,
    pub b: Vec<usize>,
    pub skip_initialization: bool,
    pub expected_surface_area_of_resulting_map: f64,
}

/// Divides all positions by `sqrt(ratio / desired_ratio)`, scaling
/// areas by `desired_ratio / ratio`.
fn correct_geometry_size<const D: usize>(
    surface_area_to_map_area_ratio: f64,
    vertex_positions: &mut [[f64; D]],
    desired_surface_area_to_map_ratio: f64,
) {
    debug_assert!(surface_area_to_map_area_ratio > 0.0);
    let sqrt_of_ratio = (surface_area_to_map_area_ratio / desired_surface_area_to_map_ratio).sqrt();
    for p in vertex_positions.iter_mut() {
        for coord in p.iter_mut() {
            *coord /= sqrt_of_ratio;
        }
    }
}

/// Total surface area: half the sum of signed (2D) or unsigned (3D)
/// double areas, matching `doublearea` upstream.
fn compute_surface_area_2d(v: &[[f64; 2]], f: &[[usize; 3]]) -> f64 {
    let doubled: f64 = f
        .iter()
        .map(|&[i0, i1, i2]| {
            let r = [v[i0][0] - v[i2][0], v[i0][1] - v[i2][1]];
            let s = [v[i1][0] - v[i2][0], v[i1][1] - v[i2][1]];
            r[0] * s[1] - r[1] * s[0]
        })
        .sum();
    doubled / 2.0
}

fn compute_surface_area_3d(v: &[[f64; 3]], f: &[[usize; 3]]) -> f64 {
    let doubled: f64 = f
        .iter()
        .map(|&[i0, i1, i2]| {
            let a = [v[i1][0] - v[i0][0], v[i1][1] - v[i0][1], v[i1][2] - v[i0][2]];
            let b = [v[i2][0] - v[i0][0], v[i2][1] - v[i0][1], v[i2][2] - v[i0][2]];
            let cross = [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ];
            cross.iter().map(|x| x * x).sum::<f64>().sqrt()
        })
        .sum();
    doubled / 2.0
}

/// After solving: only when the mesh area was corrected beforehand
/// (expected area recorded) and no vertices are pinned — with pins,
/// the pin positions already fix the scale.
pub fn correct_map_surface_area_if_necessary(slim_data: &mut SlimData) {
    if !slim_data.valid {
        return;
    }
    let mesh_surface_area_was_corrected = slim_data.expected_surface_area_of_resulting_map != 0.0;
    let no_pinned_vertices_exist = slim_data.b.is_empty();
    if !(mesh_surface_area_was_corrected && no_pinned_vertices_exist) {
        return;
    }
    let area_of_resulting_map = compute_surface_area_2d(&slim_data.v_o, &slim_data.f);
    if area_of_resulting_map == 0.0 {
        return;
    }
    let ratio = area_of_resulting_map / slim_data.expected_surface_area_of_resulting_map;
    correct_geometry_size(ratio, &mut slim_data.v_o, 1.0);
}

/// Before solving: only when initialization is skipped or pinned
/// vertices exist. Records the pre-initialized map area (absolute
/// value) as the expected result area and scales the 3D mesh to it.
pub fn correct_mesh_surface_area_if_necessary(slim_data: &mut SlimData) {
    debug_assert!(slim_data.valid);
    let pinned_vertices_exist = !slim_data.b.is_empty();
    if !(slim_data.skip_initialization || pinned_vertices_exist) {
        return;
    }
    let mut area_of_preinitialized_map = compute_surface_area_2d(&slim_data.v_o, &slim_data.f);
    if area_of_preinitialized_map == 0.0 {
        return;
    }
    if area_of_preinitialized_map < 0.0 {
        area_of_preinitialized_map *= -1.0;
    }
    slim_data.expected_surface_area_of_resulting_map = area_of_preinitialized_map;
    let surface_area_of_3d_mesh = compute_surface_area_3d(&slim_data.v, &slim_data.f);
    let ratio = surface_area_of_3d_mesh / area_of_preinitialized_map;
    correct_geometry_size(ratio, &mut slim_data.v, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data() -> SlimData {
        // 3D triangle area 2 (legs 2×2), UV triangle area 0.5.
        SlimData {
            valid: true,
            v: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]],
            v_o: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
            f: vec![[0, 1, 2]],
            b: vec![0],
            skip_initialization: false,
            expected_surface_area_of_resulting_map: 0.0,
        }
    }
    #[test]
    fn mesh_scaled_down_to_map_area() {
        let mut d = data();
        correct_mesh_surface_area_if_necessary(&mut d);
        assert_eq!(d.expected_surface_area_of_resulting_map, 0.5);
        assert!((compute_surface_area_3d(&d.v, &d.f) - 0.5).abs() < 1e-12);
    }
    #[test]
    fn no_correction_without_pins_or_skip() {
        let mut d = data();
        d.b.clear();
        correct_mesh_surface_area_if_necessary(&mut d);
        assert_eq!(d.expected_surface_area_of_resulting_map, 0.0);
        assert_eq!(d.v[1], [2.0, 0.0, 0.0]);
    }
    #[test]
    fn map_scaled_back_when_unpinned() {
        let mut d = data();
        d.b.clear();
        d.expected_surface_area_of_resulting_map = 2.0; // map area 0.5 -> scale ×2
        correct_map_surface_area_if_necessary(&mut d);
        assert_eq!(d.v_o[1], [2.0, 0.0]);
        // With pins present the map is left alone.
        let mut d = data();
        d.expected_surface_area_of_resulting_map = 2.0;
        correct_map_surface_area_if_necessary(&mut d);
        assert_eq!(d.v_o[1], [1.0, 0.0]);
    }
}
