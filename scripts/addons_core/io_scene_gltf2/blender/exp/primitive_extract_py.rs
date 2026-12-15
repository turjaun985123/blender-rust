//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Primitive extraction: attribute definition, loop/dot
//! deduplication, primitive splitting, vertex-colour management,
//! position/normal/tangent conversion and bone-influence
//! selection. bpy mesh buffers and numpy structured-array
//! machinery are the named omission; the algorithms are modelled
//! over plain rows.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/primitive_extract.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1786;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy mesh/numpy buffers omitted (attribute definition, dot dedupe, primitive split, VC decisions, vector conversion and influence selection modelled over plain rows)";

pub const HOOK_ATTRIBUTE_KEEP: &str = "gather_attribute_keep";
pub const TANGENT_WARNING: &str =
    "{}: Could not calculate tangents. Please try to triangulate the mesh first.";

/// Shared vs non-shared creation (`extract_primitives`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreationMode {
    Shared,
    NotShared,
}

pub fn creation_mode(gltf_shared_accessors: bool) -> CreationMode {
    if gltf_shared_accessors {
        CreationMode::Shared
    } else {
        CreationMode::NotShared
    }
}

/// Loop/VC warning state carried across materials.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LoopData {
    pub vc_infos_index: usize,
    pub warning_already_displayed: bool,
    pub warning_already_displayed_vc_nodetree: bool,
}

/// Feature gates from `prepare_data`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrepareGates {
    pub use_normals: bool,
    pub use_tangents: bool,
    pub tex_coord_max: usize,
    pub use_morph_normals: bool,
    pub use_morph_tangents: bool,
}

pub fn prepare_gates(
    gltf_normals: bool,
    gltf_tangents: bool,
    uv_layer_count: usize,
    tangents_calculated: bool,
    gltf_texcoords: bool,
    gltf_morph_normal: bool,
    gltf_morph_tangent: bool,
) -> PrepareGates {
    let use_tangents = gltf_normals && gltf_tangents && uv_layer_count > 0 && tangents_calculated;
    let use_morph_normals = gltf_normals && gltf_morph_normal;
    PrepareGates {
        use_normals: gltf_normals,
        use_tangents,
        tex_coord_max: if gltf_texcoords { uv_layer_count } else { 0 },
        use_morph_normals,
        use_morph_tangents: use_morph_normals && use_tangents && gltf_morph_tangent,
    }
}

/// Skin gate in prepare_data: armature modifier present, not
/// bone-parented to that armature, skin actually gathered.
pub fn skin_active(
    gltf_skins: bool,
    has_armature_modifier: bool,
    bone_parented_to_armature: bool,
    skin_gathered: bool,
) -> bool {
    gltf_skins && has_armature_modifier && !bone_parented_to_armature && skin_gathered
}

/// Morph key-block gate (same GN-instance rule as obj_data).
pub fn morph_key_blocks(
    has_shape_keys: bool,
    gltf_morph: bool,
    is_evaluated: bool,
    mesh_applied_marker: bool,
) -> bool {
    has_shape_keys
        && gltf_morph
        && ((is_evaluated && mesh_applied_marker) || !is_evaluated)
}

/// Custom attribute definition (`define_attributes`): EDGE domain
/// skipped, unconvertible types skipped, attributes setting off
/// skips all, keep only _/KHR_ prefixed (hook may override),
/// upper-cased glTF name, name collisions warned + ignored.
#[derive(Debug, Clone, PartialEq)]
pub struct BlenderAttribute {
    pub name: String,
    pub domain: String,
    pub convertible: bool,
    pub hook_keep: Option<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DefinedAttribute {
    pub blender_name: String,
    pub gltf_name: String,
}

pub fn define_custom_attributes(
    attributes: &[BlenderAttribute],
    gltf_attributes: bool,
) -> (Vec<DefinedAttribute>, Vec<String>) {
    let mut defined: Vec<DefinedAttribute> = Vec::new();
    let mut warnings = Vec::new();
    for attr in attributes {
        if attr.domain == "EDGE" {
            continue;
        }
        if !attr.convertible {
            continue;
        }
        if !gltf_attributes {
            continue;
        }
        let keep = attr
            .hook_keep
            .unwrap_or_else(|| attr.name.starts_with('_') || attr.name.starts_with("KHR_"));
        if !keep {
            continue;
        }
        let gltf_name = attr.name.to_uppercase();
        if defined.iter().any(|d| d.gltf_name == gltf_name) {
            warnings.push(format!(
                "Attribute collision name: {}, ignoring one of them",
                attr.name
            ));
            continue;
        }
        defined.push(DefinedAttribute {
            blender_name: attr.name.clone(),
            gltf_name,
        });
    }
    (defined, warnings)
}

/// Built-in attribute names in definition order.
pub fn builtin_attribute_names(gates: &PrepareGates, morph_count: usize) -> Vec<String> {
    let mut names = vec!["POSITION".to_string()];
    if gates.use_normals {
        names.push("NORMAL".to_string());
    }
    for i in 0..gates.tex_coord_max {
        names.push(format!("TEXCOORD_{i}"));
    }
    if gates.use_tangents {
        names.push("TANGENT".to_string());
    }
    for i in 0..morph_count {
        names.push(format!("MORPH_POSITION_{i}"));
        if gates.use_morph_normals {
            names.push(format!("MORPH_NORMAL_{i}"));
        }
        if gates.use_morph_tangents {
            names.push(format!("MORPH_TANGENT_{i}"));
        }
    }
    names
}

/// Z-up to Y-up for rows of vec3, and normalisation.
pub fn zup2yup(rows: &mut [[f32; 3]]) {
    for r in rows.iter_mut() {
        *r = [r[0], r[2], -r[1]];
    }
}

pub fn normalize_vecs(rows: &mut [[f32; 3]]) {
    for r in rows.iter_mut() {
        let len = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        if len > 0.0 {
            r[0] /= len;
            r[1] /= len;
            r[2] /= len;
        }
    }
}

/// Apply a 4x4 matrix to vec3 rows (w=1).
pub fn apply_mat_to_all(matrix: &[[f32; 4]; 4], rows: &mut [[f32; 3]]) {
    for r in rows.iter_mut() {
        let v = [r[0], r[1], r[2], 1.0];
        *r = [
            (0..4).map(|k| matrix[0][k] * v[k]).sum(),
            (0..4).map(|k| matrix[1][k] * v[k]).sum(),
            (0..4).map(|k| matrix[2][k] * v[k]).sum(),
        ];
    }
}

/// Dot deduplication: unique loop rows in first-seen order plus
/// the index buffer mapping each loop to its dot. This is the
/// heart of create_dots/populate_dots/primitive_creation.
pub fn dedupe_dots<T: PartialEq + Clone>(loops: &[T]) -> (Vec<T>, Vec<u32>) {
    let mut dots: Vec<T> = Vec::new();
    let mut indices = Vec::with_capacity(loops.len());
    for row in loops {
        match dots.iter().position(|d| d == row) {
            Some(i) => indices.push(i as u32),
            None => {
                indices.push(dots.len() as u32);
                dots.push(row.clone());
            }
        }
    }
    (dots, indices)
}

/// Primitive split: group triangle/edge/point index ranges by
/// (material index, mode), preserving first-seen group order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrimitiveGroup {
    pub material: usize,
    pub mode: Option<u32>,
    pub start: usize,
    pub count: usize,
}

pub fn primitive_split(faces: &[(usize, Option<u32>)]) -> Vec<PrimitiveGroup> {
    let mut groups: Vec<PrimitiveGroup> = Vec::new();
    for (i, (material, mode)) in faces.iter().enumerate() {
        match groups
            .iter_mut()
            .find(|g| g.material == *material && g.mode == *mode)
        {
            Some(g) => {
                // Non-contiguous faces still count into the group;
                // start/count describe the span for reporting.
                g.count += 1;
                let _ = i;
            }
            None => groups.push(PrimitiveGroup {
                material: *material,
                mode: *mode,
                start: i,
                count: 1,
            }),
        }
    }
    groups
}

/// Vertex-colour management decision (`manage_VC`): which colour
/// attribute feeds COLOR_n, whether alpha is appended, and the
/// one-time warnings.
#[derive(Debug, Clone, PartialEq)]
pub struct VcDecision {
    pub color_name: Option<String>,
    pub alpha_name: Option<String>,
    pub add_alpha: bool,
    pub gltf_name: Option<String>,
    pub warn_no_color_attribute: bool,
    pub warn_vc_not_in_nodetree: bool,
}

pub fn manage_vc(
    vc_color: Option<&str>,
    vc_alpha: Option<&str>,
    color_type: Option<&str>,
    alpha_type: Option<&str>,
    alpha_mode: &str,
    render_color_name: Option<&str>,
    active_color_index: i64,
    for_pointcloud: bool,
    loop_data: &mut LoopData,
) -> VcDecision {
    let mut decision = VcDecision {
        color_name: None,
        alpha_name: None,
        add_alpha: false,
        gltf_name: None,
        warn_no_color_attribute: false,
        warn_vc_not_in_nodetree: false,
    };
    // Active/render colour resolves to the render colour attribute.
    let resolve = |name: Option<&str>, ty: Option<&str>| -> Option<String> {
        match ty {
            Some("active") => render_color_name.map(|s| s.to_string()),
            Some("name") => name.map(|s| s.to_string()),
            _ => None,
        }
    };
    decision.color_name = resolve(vc_color, color_type);
    decision.alpha_name = resolve(vc_alpha, alpha_type);
    if (color_type.is_some() || alpha_type.is_some())
        && decision.color_name.is_none()
        && decision.alpha_name.is_none()
        && !loop_data.warning_already_displayed
    {
        decision.warn_no_color_attribute = true;
        loop_data.warning_already_displayed = true;
    }
    if decision.color_name.is_some() || decision.alpha_name.is_some() {
        decision.add_alpha =
            decision.alpha_name.is_some() && alpha_mode != "OPAQUE";
        decision.gltf_name = Some(format!("COLOR_{}", loop_data.vc_infos_index));
        loop_data.vc_infos_index += 1;
    } else if !for_pointcloud
        && !loop_data.warning_already_displayed_vc_nodetree
        && active_color_index != -1
        && color_type.is_none()
    {
        decision.warn_vc_not_in_nodetree = true;
        loop_data.warning_already_displayed_vc_nodetree = true;
    }
    decision
}

/// UV-map attribute list: material uv_info values that are not
/// real UV layers become custom uvmap attributes.
pub fn uvmap_attribute_list(uv_info_values: &[String], uv_layers: &[String]) -> Vec<String> {
    uv_info_values
        .iter()
        .filter(|v| !uv_layers.contains(v))
        .cloned()
        .collect()
}

/// Bone influences per vertex: keep the strongest `max_influences`,
/// sorted descending, padded with (0, 0.0). Vertices with no
/// groups get a neutral-bone flag from the caller.
pub fn top_influences(
    groups: &[(u32, f32)],
    max_influences: usize,
) -> Vec<(u32, f32)> {
    let mut sorted: Vec<(u32, f32)> = groups.iter().copied().filter(|(_, w)| *w > 0.0).collect();
    sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    sorted.truncate(max_influences);
    while sorted.len() < max_influences {
        sorted.push((0, 0.0));
    }
    sorted
}

/// Tangent with bitangent sign: w = sign(dot(cross(n, t), b)).
pub fn tangent_with_sign(normal: [f32; 3], tangent: [f32; 3], bitangent: [f32; 3]) -> [f32; 4] {
    let cross = [
        normal[1] * tangent[2] - normal[2] * tangent[1],
        normal[2] * tangent[0] - normal[0] * tangent[2],
        normal[0] * tangent[1] - normal[1] * tangent[0],
    ];
    let dot = cross[0] * bitangent[0] + cross[1] * bitangent[1] + cross[2] * bitangent[2];
    [tangent[0], tangent[1], tangent[2], if dot < 0.0 { -1.0 } else { 1.0 }]
}

/// Morph position delta: shape-key position minus basis, Y-up.
pub fn morph_delta(basis: [f32; 3], key: [f32; 3]) -> [f32; 3] {
    let d = [key[0] - basis[0], key[1] - basis[1], key[2] - basis[2]];
    [d[0], d[2], -d[1]]
}

/// Single attribute extraction domain handling
/// (`single_extract_attribute_data`): POINT data as-is, CORNER
/// data taken per loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtractDomain {
    Point,
    Corner,
    Unsupported,
}

pub fn extract_domain(domain: &str) -> ExtractDomain {
    match domain {
        "POINT" => ExtractDomain::Point,
        "CORNER" => ExtractDomain::Corner,
        _ => ExtractDomain::Unsupported,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedupe_and_split() {
        let (dots, idx) = dedupe_dots(&[10, 20, 10, 30, 20]);
        assert_eq!(dots, vec![10, 20, 30]);
        assert_eq!(idx, vec![0, 1, 0, 2, 1]);
        let groups = primitive_split(&[(0, None), (1, None), (0, None), (0, Some(1))]);
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].count, 2);
    }

    #[test]
    fn attribute_definition_rules() {
        let attrs = vec![
            BlenderAttribute { name: "_id".into(), domain: "POINT".into(), convertible: true, hook_keep: None },
            BlenderAttribute { name: "position".into(), domain: "POINT".into(), convertible: true, hook_keep: None },
            BlenderAttribute { name: "_ID".into(), domain: "POINT".into(), convertible: true, hook_keep: None },
            BlenderAttribute { name: "_edge".into(), domain: "EDGE".into(), convertible: true, hook_keep: None },
        ];
        let (defined, warnings) = define_custom_attributes(&attrs, true);
        assert_eq!(defined.len(), 1);
        assert_eq!(defined[0].gltf_name, "_ID");
        assert_eq!(warnings.len(), 1);
    }

    #[test]
    fn influences_and_tangent_sign() {
        let top = top_influences(&[(1, 0.2), (2, 0.7), (3, 0.1)], 2);
        assert_eq!(top, vec![(2, 0.7), (1, 0.2)]);
        let t = tangent_with_sign([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert_eq!(t[3], 1.0);
        assert_eq!(morph_delta([0.0, 0.0, 0.0], [1.0, 2.0, 3.0]), [1.0, 3.0, -2.0]);
    }
}
