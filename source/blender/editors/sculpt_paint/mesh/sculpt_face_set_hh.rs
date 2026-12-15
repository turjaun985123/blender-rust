//! Face set queries and attribute helpers (header).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_face_set.hh";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written-partial: SubdivCCG/BMesh element access replaced by per-vert face-set lists; attribute storage held as plain Vec";
pub type Float3 = [f32; 3];
pub const FACE_SET_MIN_FADE: f32 = 0.05;
pub const FACE_SET_NONE_ID: i32 = 0;
/// Active face set id stored on the sculpt session (0 = none).
pub fn active_face_set_get(active_face_set: i32) -> i32 { active_face_set }
fn sets_of(vert_to_face_map: &[Vec<i32>], face_sets: &[i32], vert: usize) -> Vec<i32> {
    let mut out: Vec<i32> = Vec::new();
    if let Some(faces) = vert_to_face_map.get(vert) {
        for &f in faces {
            if f >= 0 {
                if let Some(&id) = face_sets.get(f as usize) {
                    if !out.contains(&id) { out.push(id); }
                }
            }
        }
    }
    out
}
pub fn vert_face_sets_get(vert_to_face_map: &[Vec<i32>], face_sets: &[i32],
    vert: usize) -> Vec<i32> {
    sets_of(vert_to_face_map, face_sets, vert)
}
/// Maximum face set id around a vert (avoid where possible upstream).
pub fn vert_face_set_max_get(vert_to_face_map: &[Vec<i32>], face_sets: &[i32],
    vert: usize) -> i32 {
    sets_of(vert_to_face_map, face_sets, vert).into_iter().max().unwrap_or(FACE_SET_NONE_ID)
}
/// Grids/BMesh variants over the face sets touching the element.
pub fn vert_face_set_get_grids(touching_face_sets: &[i32]) -> i32 {
    touching_face_sets.first().copied().unwrap_or(FACE_SET_NONE_ID)
}
pub fn vert_face_set_max_get_bmesh(touching_face_sets: &[i32]) -> i32 {
    touching_face_sets.iter().copied().max().unwrap_or(FACE_SET_NONE_ID)
}
pub fn vert_has_face_set(vert_to_face_map: &[Vec<i32>], face_sets: &[i32],
    vert: usize, face_set: i32) -> bool {
    sets_of(vert_to_face_map, face_sets, vert).contains(&face_set)
}
pub fn vert_has_any_face_set(vert_to_face_map: &[Vec<i32>], face_sets: &[i32],
    vert: usize, allowed: &[i32]) -> bool {
    sets_of(vert_to_face_map, face_sets, vert).iter().any(|id| allowed.contains(id))
}
pub fn vert_has_unique_face_set(vert_to_face_map: &[Vec<i32>], face_sets: &[i32],
    vert: usize) -> bool {
    sets_of(vert_to_face_map, face_sets, vert).len() <= 1
}
pub fn vert_has_unique_face_set_bmesh(touching_face_sets: &[i32]) -> bool {
    let mut seen: Vec<i32> = Vec::new();
    for &id in touching_face_sets {
        if !seen.contains(&id) { seen.push(id); }
    }
    seen.len() <= 1
}
pub fn coord_has_face_set(touching_face_sets: &[i32], face_set: i32) -> bool {
    touching_face_sets.contains(&face_set)
}
pub fn coord_has_any_face_set(touching_face_sets: &[i32], allowed: &[i32]) -> bool {
    touching_face_sets.iter().any(|id| allowed.contains(id))
}
/// Fill factor per face from hide + mask: hidden faces fade to the minimum,
/// masked faces scale down.
pub fn fill_factor_from_hide_and_mask(hide_poly: &[bool], face_mask: &[f32],
    face_indices: &[i32], factors: &mut [f32]) {
    for (i, factor) in factors.iter_mut().enumerate() {
        let face = face_indices.get(i).copied().unwrap_or(-1);
        if face < 0 { *factor = 0.0; continue; }
        let hidden = hide_poly.get(face as usize).copied().unwrap_or(false);
        let mask = face_mask.get(face as usize).copied().unwrap_or(0.0);
        *factor = if hidden { FACE_SET_MIN_FADE } else { (1.0 - mask).max(FACE_SET_MIN_FADE) };
    }
}
pub fn calc_face_centers(faces: &[(usize, usize)], corner_verts: &[i32],
    positions: &[Float3], face_indices: &[i32], centers: &mut [Float3]) {
    for (i, center) in centers.iter_mut().enumerate() {
        *center = [0.0; 3];
        let face = face_indices.get(i).copied().unwrap_or(-1);
        if face < 0 { continue; }
        if let Some(&(start, len)) = faces.get(face as usize) {
            let mut count = 0usize;
            for &v in corner_verts.iter().skip(start).take(len) {
                if let Some(p) = positions.get(v as usize) {
                    for a in 0..3 { center[a] += p[a]; }
                    count += 1;
                }
            }
            if count > 0 {
                for a in 0..3 { center[a] /= count as f32; }
            }
        }
    }
}
/// Base face index of each grid (grid area = verts per grid face patch).
pub fn calc_face_indices_grids(grid_face_offsets: &[i32], grids: &[i32],
    face_indices: &mut [i32]) {
    for (i, out) in face_indices.iter_mut().enumerate() {
        *out = grids.get(i).and_then(|&g| grid_face_offsets.get(g as usize)).copied().unwrap_or(-1);
    }
}
/// Create the `.sculpt_face_set` attribute if missing; true if created.
pub fn create_face_sets_mesh(face_sets: &mut Option<Vec<i32>>, face_count: usize) -> bool {
    if face_sets.is_none() {
        *face_sets = Some(vec![FACE_SET_NONE_ID; face_count]);
        true
    } else { false }
}
pub fn ensure_face_sets_mesh<'a>(face_sets: &'a mut Option<Vec<i32>>,
    face_count: usize) -> &'a mut Vec<i32> {
    create_face_sets_mesh(face_sets, face_count);
    face_sets.as_mut().expect("face sets ensured")
}
/// BMesh variant returns the custom-data layer offset (stand-in: 0).
pub fn ensure_face_sets_bmesh(has_layer: &mut bool) -> i32 {
    *has_layer = true;
    0
}
pub fn duplicate_face_sets(face_sets: &[i32]) -> Vec<i32> { face_sets.to_vec() }
pub fn gather_hidden_face_sets(hide_poly: &[bool], face_sets: &[i32]) -> Vec<i32> {
    let mut out: Vec<i32> = Vec::new();
    for (i, &id) in face_sets.iter().enumerate() {
        if hide_poly.get(i).copied().unwrap_or(false) && !out.contains(&id) {
            out.push(id);
        }
    }
    out
}
/// Zero factors of verts whose face-set uniqueness does not match `unique`.
pub fn filter_verts_with_unique_face_sets_mesh(vert_to_face_map: &[Vec<i32>],
    face_sets: &[i32], unique: bool, verts: &[i32], factors: &mut [f32]) {
    for (i, factor) in factors.iter_mut().enumerate() {
        if let Some(&v) = verts.get(i) {
            if v >= 0 && vert_has_unique_face_set(vert_to_face_map, face_sets, v as usize) != unique {
                *factor = 0.0;
            }
        }
    }
}
pub fn filter_verts_with_unique_face_sets_grids(touching: &[Vec<i32>], unique: bool,
    grids: &[i32], factors: &mut [f32]) {
    for (i, factor) in factors.iter_mut().enumerate() {
        if let Some(&g) = grids.get(i) {
            if let Some(sets) = touching.get(g as usize) {
                if vert_has_unique_face_set_bmesh(sets) != unique { *factor = 0.0; }
            }
        }
    }
}
pub fn filter_verts_with_unique_face_sets_bmesh(touching: &[Vec<i32>], unique: bool,
    verts: &[i32], factors: &mut [f32]) {
    filter_verts_with_unique_face_sets_grids(touching, unique, verts, factors);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queries_and_attribute() {
        let v2f = vec![vec![0, 1], vec![1]];
        let sets = vec![3, 5];
        assert_eq!(vert_face_set_max_get(&v2f, &sets, 0), 5);
        assert!(vert_has_face_set(&v2f, &sets, 0, 3));
        assert!(!vert_has_unique_face_set(&v2f, &sets, 0));
        assert!(vert_has_unique_face_set(&v2f, &sets, 1));
        let mut attr: Option<Vec<i32>> = None;
        assert!(create_face_sets_mesh(&mut attr, 2));
        assert!(!create_face_sets_mesh(&mut attr, 2));
        assert_eq!(gather_hidden_face_sets(&[true, false], &sets), vec![3]);
    }
}
