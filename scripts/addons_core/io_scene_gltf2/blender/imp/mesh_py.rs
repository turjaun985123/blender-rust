//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Mesh and point-cloud primitive import.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/mesh.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1161;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy mesh/pointcloud datablock creation and numpy arrays omitted (primitive topology, attribute scan, material-slot, skinning, smoothing, weld and gaussian-splat logic modelled over plain data)";

use std::collections::HashMap;

pub const HOOK_MESH_BEFORE: &str = "gather_import_mesh_before_hook";
pub const HOOK_MESH_AFTER: &str = "gather_import_mesh_after_hook";
pub const HOOK_POINTCLOUD_BEFORE: &str = "gather_import_pointcloud_before_hook";
pub const HOOK_POINTCLOUD_AFTER: &str = "gather_import_pointcloud_after_hook";
pub const HOOK_MESH_OPTIONS: &str = "gather_import_mesh_options";
pub const HOOK_DECODE_PRIMITIVE: &str = "gather_import_decode_primitive";
pub const UV_MAX: usize = 8;
pub const COLOR_MAX: usize = 8;
pub const TMP_OBJECT_NAME: &str = "##gltf-import:tmp-object##";

#[derive(Debug, Clone, Copy)]
pub struct MeshOptions { pub skinning: bool, pub skin_into_bind_pose: bool }
impl Default for MeshOptions {
    fn default() -> Self { Self { skinning: true, skin_into_bind_pose: true } }
}

pub fn mesh_name(name: Option<&str>, idx: usize) -> String {
    name.map(|n| n.to_string()).unwrap_or_else(|| format!("Mesh_{idx}"))
}
pub fn pointcloud_name(name: Option<&str>, idx: usize) -> String {
    name.map(|n| n.to_string()).unwrap_or_else(|| format!("PointCloud_{idx}"))
}
pub fn uv_layer_name(i: usize) -> String {
    if i == 0 { "UVMap".into() } else { format!("UVMap.{i:03}") }
}
pub fn color_layer_name(i: usize) -> String {
    if i == 0 { "Color".into() } else { format!("Color.{i:03}") }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttributeScan {
    pub has_normals: bool,
    pub num_uvs: usize,
    pub num_cols: usize,
    pub num_joint_sets: usize,
    /// Custom attributes (leading _ or KHR_) in first-seen order.
    pub custom_attrs: Vec<String>,
}

/// Scan primitives (attribute name sets) for layer counts. Joint sets
/// only count when skinned; normals only under NORMALS shading.
pub fn scan_attributes(prim_attrs: &[Vec<String>], shading: &str,
                       skinned: bool) -> AttributeScan {
    let mut scan = AttributeScan::default();
    for attrs in prim_attrs {
        let has = |n: &str| attrs.iter().any(|a| a == n);
        if !has("POSITION") { continue; }
        if shading == "NORMALS" && has("NORMAL") { scan.has_normals = true; }
        if skinned {
            let mut i = 0;
            while has(&format!("JOINTS_{i}")) && has(&format!("WEIGHTS_{i}")) { i += 1; }
            scan.num_joint_sets = scan.num_joint_sets.max(i);
        }
        let mut i = 0;
        while i < UV_MAX && has(&format!("TEXCOORD_{i}")) { i += 1; }
        scan.num_uvs = scan.num_uvs.max(i);
        let mut i = 0;
        while i < COLOR_MAX && has(&format!("COLOR_{i}")) { i += 1; }
        scan.num_cols = scan.num_cols.max(i);
        for attr in attrs {
            if (attr.starts_with('_') || attr.starts_with("KHR_"))
                && !scan.custom_attrs.contains(attr) {
                scan.custom_attrs.push(attr.clone());
            }
        }
    }
    scan
}

/// Vertex-colour domain: POINT when any non-triangle primitive uses the
/// set, else CORNER.
pub fn color_domain(prim_modes: &[Option<i64>], prim_has_color: &[bool]) -> &'static str {
    let non_tri = prim_modes.iter().zip(prim_has_color)
        .any(|(mode, has)| *has && !matches!(mode, None | Some(4) | Some(5) | Some(6)));
    if non_tri { "POINT" } else { "CORNER" }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Topology { Points(Vec<u32>), Edges(Vec<u32>), Tris(Vec<u32>) }

/// Expand a primitive mode into points/edges/tris index lists.
pub fn points_edges_tris(mode: i64, indices: &[u32]) -> Result<Topology, String> {
    match mode {
        0 => Ok(Topology::Points(indices.to_vec())),
        1 => Ok(Topology::Edges(indices.to_vec())),
        2 => { // LINE LOOP: close the loop
            if indices.is_empty() { return Ok(Topology::Edges(vec![])); }
            let mut edges = Vec::with_capacity(2 * indices.len());
            for i in 0..indices.len() {
                edges.push(indices[i]);
                edges.push(indices[(i + 1) % indices.len()]);
            }
            Ok(Topology::Edges(edges))
        }
        3 => { // LINE STRIP
            let mut edges = Vec::new();
            for pair in indices.windows(2) { edges.extend_from_slice(pair); }
            Ok(Topology::Edges(edges))
        }
        4 => Ok(Topology::Tris(indices.to_vec())),
        5 => { // TRIANGLE STRIP with alternating winding
            let mut tris = Vec::new();
            for i in 0..indices.len().saturating_sub(2) {
                if i % 2 == 0 {
                    tris.extend_from_slice(&[indices[i], indices[i + 1], indices[i + 2]]);
                } else {
                    tris.extend_from_slice(&[indices[i], indices[i + 2], indices[i + 1]]);
                }
            }
            Ok(Topology::Tris(tris))
        }
        6 => { // TRIANGLE FAN
            let mut tris = Vec::new();
            for i in 1..indices.len().saturating_sub(1) {
                tris.extend_from_slice(&[indices[0], indices[i], indices[i + 1]]);
            }
            Ok(Topology::Tris(tris))
        }
        other => Err(format!("primitive mode unimplemented: {other}")),
    }
}

/// Sorted unique indices plus inverse mapping (np.unique semantics).
pub fn unique_inverse(indices: &[u32]) -> (Vec<u32>, Vec<u32>) {
    let mut unique = indices.to_vec();
    unique.sort_unstable();
    unique.dedup();
    let inverse = indices.iter()
        .map(|v| unique.binary_search(v).unwrap() as u32).collect();
    (unique, inverse)
}

pub fn colors_rgb_to_rgba(rgb: &[[f32; 3]]) -> Vec<[f32; 4]> {
    rgb.iter().map(|c| [c[0], c[1], c[2], 1.0]).collect()
}
pub fn uvs_gltf_to_blender(uvs: &mut [[f32; 2]]) {
    for uv in uvs.iter_mut() { uv[1] = 1.0 - uv[1]; }
}
pub fn normalize_vecs(vectors: &mut [[f32; 3]]) {
    for v in vectors.iter_mut() {
        let norm = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if norm != 0.0 { for c in v.iter_mut() { *c /= norm; } }
    }
}

/// Attribute ensure decision: reuse, or remove-and-recreate on
/// domain/type mismatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeAction { Create, Reuse, Recreate }
pub fn attribute_ensure(existing: Option<(&str, &str)>, data_type: &str,
                        domain: &str) -> AttributeAction {
    match existing {
        None => AttributeAction::Create,
        Some((t, d)) if t == data_type && d == domain => AttributeAction::Reuse,
        Some(_) => AttributeAction::Recreate,
    }
}

/// Per-vertex skinning matrices: sum over joint sets of w * joint_mat,
/// normalised by total weight. Zero-weight vertices are assigned fully
/// to the first joint (and reported), matching the original fix-up.
pub fn skinning_matrices(joint_mats: &[[[f32; 4]; 4]],
                         vert_joints: &[Vec<[u32; 4]>],
                         vert_weights: &mut [Vec<[f32; 4]>])
    -> (Vec<[[f32; 4]; 4]>, Vec<usize>) {
    let num_verts = vert_weights.first().map_or(0, |w| w.len());
    let mut zero_weight = Vec::new();
    for v in 0..num_verts {
        let sum: f32 = vert_weights.iter().map(|w| w[v].iter().sum::<f32>()).sum();
        if sum == 0.0 {
            zero_weight.push(v);
            if let Some(first) = vert_weights.first_mut() { first[v][0] = 1.0; }
        }
    }
    let mut mats = vec![[[0.0f32; 4]; 4]; num_verts];
    for v in 0..num_verts {
        let mut weight_sum = 0.0f32;
        for (js, ws) in vert_joints.iter().zip(vert_weights.iter()) {
            for i in 0..4 {
                let w = ws[v][i];
                weight_sum += w;
                if let Some(jm) = joint_mats.get(js[v][i] as usize) {
                    for r in 0..4 { for c in 0..4 { mats[v][r][c] += w * jm[r][c]; } }
                }
            }
        }
        if weight_sum != 0.0 {
            for r in 0..4 { for c in 0..4 { mats[v][r][c] /= weight_sum; } }
        }
    }
    (mats, zero_weight)
}

pub fn apply_skinning(mats: &[[[f32; 4]; 4]], locs: &mut [[f32; 3]],
                      normals: &mut [[f32; 3]]) {
    for (m, v) in mats.iter().zip(locs.iter_mut()) {
        *v = [m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2] + m[0][3],
              m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2] + m[1][3],
              m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2] + m[2][3]];
    }
    for (m, n) in mats.iter().zip(normals.iter_mut()) {
        *n = [m[0][0] * n[0] + m[0][1] * n[1] + m[0][2] * n[2],
              m[1][0] * n[0] + m[1][1] * n[1] + m[1][2] * n[2],
              m[2][0] * n[0] + m[2][1] * n[1] + m[2][2] * n[2]];
    }
    normalize_vecs(normals);
}

/// Sharp-face flags. FLAT: all sharp (shade_flat). SMOOTH: sharp only
/// where the primitive lacks NORMALs. NORMALS: sharp when every corner
/// normal matches the polygon normal (dot > 0.9999999).
pub fn poly_sharp_flags(shading: &str, prim_has_normal: &[bool],
                        prim_num_faces: &[usize],
                        poly_normals: &[[f32; 3]], vert_normals: &[[f32; 3]],
                        loop_vidxs: &[u32]) -> Vec<bool> {
    let num_polys: usize = prim_num_faces.iter().sum();
    if shading == "FLAT" { return vec![true; num_polys]; }
    let mut sharps = vec![false; num_polys];
    let mut f = 0usize;
    for (prim, &faces) in prim_num_faces.iter().enumerate() {
        if !prim_has_normal.get(prim).copied().unwrap_or(false) {
            for s in sharps.iter_mut().skip(f).take(faces) { *s = true; }
            f += faces;
            continue;
        }
        if shading == "NORMALS" {
            for face in 0..faces {
                let poly = f + face;
                let pn = poly_normals.get(poly).copied().unwrap_or([0.0; 3]);
                let smooth = (0..3).any(|corner| {
                    let vi = loop_vidxs.get(3 * poly + corner).copied().unwrap_or(0) as usize;
                    let vn = vert_normals.get(vi).copied().unwrap_or([0.0; 3]);
                    vn[0] * pn[0] + vn[1] * pn[1] + vn[2] * pn[2] <= 0.9999999
                });
                sharps[poly] = !smooth;
            }
        }
        f += faces;
    }
    sharps
}

/// Weld duplicate vertices on (position, rounded normal, joints,
/// weights, shape-key positions). Normals are truncated at 1/50000
/// granularity first. Returns (unique source indices, inverse map);
/// custom attributes keep the first occurrence's data.
pub fn merge_duplicate_verts(locs: &[[f32; 3]], normals: &[[f32; 3]],
                             joints: &[Vec<[u32; 4]>], weights: &[Vec<[f32; 4]>],
                             sk_locs: &[Vec<[f32; 3]>])
    -> (Vec<usize>, Vec<u32>) {
    let round_normal = |n: [f32; 3]| -> [u32; 3] {
        n.map(|c| (c * 50000.0).trunc().to_bits())
    };
    let mut seen: HashMap<Vec<u32>, usize> = HashMap::new();
    let mut unique_ind = Vec::new();
    let mut inverse = Vec::with_capacity(locs.len());
    for (v, loc) in locs.iter().enumerate() {
        let mut key: Vec<u32> = loc.iter().map(|c| c.to_bits()).collect();
        if let Some(n) = normals.get(v) { key.extend(round_normal(*n)); }
        for (js, ws) in joints.iter().zip(weights) {
            key.extend(js[v]);
            key.extend(ws[v].iter().map(|c| c.to_bits()));
        }
        for sk in sk_locs { key.extend(sk[v].iter().map(|c| c.to_bits())); }
        let idx = *seen.entry(key).or_insert_with(|| {
            unique_ind.push(v);
            unique_ind.len() - 1
        });
        inverse.push(idx as u32);
    }
    (unique_ind, inverse)
}

/// Gaussian-splat attribute renames and SH naming. Returns
/// (source attribute, Blender attribute) pairs plus the highest SH
/// degree present (-1 when none).
pub fn gsplat_attribute_names(attrs: &[String]) -> (Vec<(String, String)>, i32) {
    let mut specials: Vec<(String, String)> = vec![
        ("_RADIUS".into(), "radius".into()),
        ("KHR_gaussian_splatting:ROTATION".into(), "rotation".into()),
        ("KHR_gaussian_splatting:SCALE".into(), "scale".into()),
    ];
    let (mut degree, mut coeff, mut index) = (0i32, 0i32, 0i32);
    loop {
        let attr = format!("KHR_gaussian_splatting:SH_DEGREE_{degree}_COEF_{coeff}");
        if !attrs.contains(&attr) { break; }
        if degree == 0 && coeff == 0 {
            specials.push((attr, "radiance:base".into()));
        } else {
            specials.push((attr, format!("radiance:sh_{index}")));
            index += 1;
        }
        if coeff == degree * 2 { degree += 1; coeff = 0; } else { coeff += 1; }
    }
    (specials, degree - 1)
}

/// Point-cloud custom attributes: leading _/KHR_/COLOR_ names.
pub fn pointcloud_custom_attrs(attrs: &[String]) -> Vec<String> {
    attrs.iter().filter(|a| a.starts_with('_') || a.starts_with("KHR_")
                             || a.starts_with("COLOR_")).cloned().collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlotKind { Material(usize), DefaultVertexColor, Empty }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialSlotPlan {
    pub slots: Vec<SlotKind>,
    /// Slot index per primitive.
    pub prim_slot: Vec<usize>,
}

/// Material slot assignment: merge slots when allowed and the primitive
/// has no variants; gaussian-splat primitives never merge and split
/// material-less primitives into their own slots.
pub fn manage_materials_plan(prim_material: &[Option<usize>],
                             prim_has_variant: &[bool],
                             prim_gaussian: &[bool],
                             prim_has_color0: &[bool],
                             merge_slots_setting: bool) -> MaterialSlotPlan {
    let has_materials = prim_material.iter().any(|m| m.is_some())
        || prim_has_variant.iter().any(|v| *v)
        || prim_has_color0.iter().any(|c| *c);
    let any_gaussian = prim_gaussian.iter().any(|g| *g);
    let merge = merge_slots_setting && !any_gaussian;
    if !has_materials && !any_gaussian {
        return MaterialSlotPlan { slots: vec![], prim_slot: vec![] };
    }
    let mut slots: Vec<SlotKind> = Vec::new();
    let mut prim_slot = Vec::new();
    let mut default_slot: Option<usize> = None;
    let mut empty_slot: Option<usize> = None;
    for i in 0..prim_material.len() {
        let can_merge = merge && !prim_has_variant.get(i).copied().unwrap_or(false);
        // Gaussian primitives have their material cleared.
        let material = if prim_gaussian.get(i).copied().unwrap_or(false) {
            None
        } else { prim_material[i] };
        let slot = if let Some(mat) = material {
            if can_merge {
                if let Some(pos) = slots.iter().position(|s| *s == SlotKind::Material(mat)) {
                    pos
                } else { slots.push(SlotKind::Material(mat)); slots.len() - 1 }
            } else { slots.push(SlotKind::Material(mat)); slots.len() - 1 }
        } else if prim_has_color0.get(i).copied().unwrap_or(false) {
            if can_merge {
                *default_slot.get_or_insert_with(|| {
                    slots.push(SlotKind::DefaultVertexColor); slots.len() - 1
                })
            } else if default_slot.is_some() || prim_gaussian.get(i).copied().unwrap_or(false) {
                slots.push(SlotKind::DefaultVertexColor); slots.len() - 1
            } else {
                slots.push(SlotKind::DefaultVertexColor);
                default_slot = Some(slots.len() - 1);
                slots.len() - 1
            }
        } else if can_merge {
            *empty_slot.get_or_insert_with(|| {
                slots.push(SlotKind::Empty); slots.len() - 1
            })
        } else {
            slots.push(SlotKind::Empty); slots.len() - 1
        };
        prim_slot.push(slot);
    }
    MaterialSlotPlan { slots, prim_slot }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strip_and_fan_winding() {
        assert_eq!(points_edges_tris(5, &[0, 1, 2, 3, 4]),
                   Ok(Topology::Tris(vec![0, 1, 2, 1, 3, 2, 2, 3, 4])));
        assert_eq!(points_edges_tris(6, &[0, 1, 2, 3, 4]),
                   Ok(Topology::Tris(vec![0, 1, 2, 0, 2, 3, 0, 3, 4])));
        assert_eq!(points_edges_tris(2, &[0, 1, 2, 3]),
                   Ok(Topology::Edges(vec![0, 1, 1, 2, 2, 3, 3, 0])));
        assert!(points_edges_tris(7, &[]).is_err());
    }
    #[test]
    fn scan_caps_layers() {
        let attrs: Vec<String> = (0..10).map(|i| format!("TEXCOORD_{i}"))
            .chain(["POSITION".into()]).collect();
        assert_eq!(scan_attributes(&[attrs], "SMOOTH", false).num_uvs, UV_MAX);
    }
    #[test]
    fn weld_duplicates() {
        let locs = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
        let (unique, inverse) = merge_duplicate_verts(&locs, &[], &[], &[], &[]);
        assert_eq!(unique, vec![0, 1]);
        assert_eq!(inverse, vec![0, 1, 0]);
    }
    #[test]
    fn sh_naming() {
        let attrs: Vec<String> = ["KHR_gaussian_splatting:SH_DEGREE_0_COEF_0",
            "KHR_gaussian_splatting:SH_DEGREE_1_COEF_0",
            "KHR_gaussian_splatting:SH_DEGREE_1_COEF_1",
            "KHR_gaussian_splatting:SH_DEGREE_1_COEF_2"]
            .iter().map(|s| s.to_string()).collect();
        let (names, degree) = gsplat_attribute_names(&attrs);
        assert_eq!(degree, 1);
        assert!(names.contains(&("KHR_gaussian_splatting:SH_DEGREE_0_COEF_0".into(),
                                 "radiance:base".into())));
    }
}
