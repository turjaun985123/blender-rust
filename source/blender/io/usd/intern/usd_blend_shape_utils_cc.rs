//! Blend shapes: offsets from basis, joint index/weight primvars, dummy skeleton with copied weight samples, multi-mesh weight merging with unique names, basis mesh extraction.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_blend_shape_utils.cc";
pub const ORIGINAL_LINES: u32 = 461;
pub const STATUS: &str = "written-partial: USD stage prims modeled as records; offsets, weights and merge logic preserved";

use std::collections::HashSet;

pub const TEMP_BLEND_SHAPE_WEIGHTS_PRIMVAR: &str = "temp:weights";
pub const ANIM_TOKEN: &str = "Anim";
pub const JOINT1_TOKEN: &str = "joint1";
pub const SKEL_TOKEN: &str = "Skel";

#[derive(Debug, Clone, Default)]
pub struct KeyBlock {
    pub name: String,
    pub curval: f32,
    pub positions: Vec<[f32; 3]>,
}

#[derive(Debug, Clone, Default)]
pub struct ShapeKey {
    pub blocks: Vec<KeyBlock>,
    pub relative: bool,
}

#[derive(Debug, Clone, Default)]
pub struct MeshObject {
    pub id: usize,
    pub name: String,
    pub is_mesh: bool,
    pub verts_num: usize,
    pub positions: Vec<[f32; 3]>,
    pub shape_key: Option<ShapeKey>,
}

pub fn make_safe_name(name: &str, allow_unicode: bool) -> String {
    name.chars().map(|c| {
        if c.is_ascii_alphanumeric() || c == '_' || (allow_unicode && !c.is_ascii()) {
            c
        } else {
            '_'
        }
    }).collect()
}

pub fn add_unique_name(names: &mut HashSet<String>, name: &str) -> String {
    let mut unique_name = name.to_string();
    let mut suffix = 2;
    while names.contains(&unique_name) {
        unique_name = format!("{name}{suffix}");
        suffix += 1;
    }
    names.insert(unique_name.clone());
    unique_name
}

use std::collections::HashMap;

pub fn get_mesh_shape_key(object: &MeshObject) -> Option<&ShapeKey> {
    if !object.is_mesh { return None; }
    object.shape_key.as_ref()
}

pub fn is_mesh_with_shape_keys(object: &MeshObject) -> bool {
    match get_mesh_shape_key(object) {
        Some(key) => !key.blocks.is_empty() && key.relative,
        None => false,
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlendShapePrim {
    pub name: String,
    pub path: String,
    pub offsets: Vec<[f32; 3]>,
    pub point_indices: Vec<i32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlendShapeBinding {
    pub blend_shape_names: Vec<String>,
    pub blend_shape_targets: Vec<String>,
    pub joint_indices: Option<Vec<i32>>,
    pub joint_weights: Option<Vec<f32>>,
}

pub fn create_blend_shapes(
    object: &MeshObject,
    mesh_prim_path: &str,
    allow_unicode: bool,
    existing_joint_indices: bool,
    existing_joint_weights: bool,
) -> Option<(Vec<BlendShapePrim>, BlendShapeBinding)> {
    let key = get_mesh_shape_key(object)?;
    let basis = key.blocks.first()?;
    let basis_totelem = basis.positions.len();
    let mut prims = Vec::new();
    let mut binding = BlendShapeBinding::default();
    for block in key.blocks.iter().skip(1) {
        let name = make_safe_name(&block.name, allow_unicode);
        let path = format!("{mesh_prim_path}/{name}");
        binding.blend_shape_names.push(name.clone());
        binding.blend_shape_targets.push(path.clone());
        let offsets: Vec<[f32; 3]> = block.positions.iter()
            .zip(basis.positions.iter())
            .map(|(pos, basis_pos)| [
                pos[0] - basis_pos[0],
                pos[1] - basis_pos[1],
                pos[2] - basis_pos[2],
            ])
            .collect();
        // Point indices are always authored; some DCCs require them.
        let point_indices: Vec<i32> = (0..block.positions.len() as i32).collect();
        prims.push(BlendShapePrim { name, path, offsets, point_indices });
    }
    if !existing_joint_indices {
        binding.joint_indices = Some(vec![0; basis_totelem]);
    }
    if !existing_joint_weights {
        binding.joint_weights = Some(vec![1.0; basis_totelem]);
    }
    Some((prims, binding))
}

pub fn get_blendshape_weights(key: &ShapeKey) -> Vec<f32> {
    key.blocks.iter().skip(1).map(|block| block.curval).collect()
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SkeletonPrim {
    pub path: String,
    pub joints: Vec<String>,
    pub bind_transforms_identity: usize,
    pub rest_transforms_identity: usize,
    pub animation_source: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SkelAnimation {
    pub path: String,
    pub blend_shapes: Vec<String>,
    pub weight_samples: Vec<(f64, Vec<f32>)>,
}

pub fn ensure_blend_shape_skeleton(
    mesh_prim_path: &str,
    existing_skeleton: Option<SkeletonPrim>,
    blend_shape_names: &[String],
    temp_weight_samples: Option<&[(f64, Vec<f32>)]>,
) -> (Option<SkeletonPrim>, Option<SkelAnimation>, Vec<String>) {
    let mut warnings = Vec::new();
    let parent = mesh_prim_path.rsplit_once('/')
        .map(|(parent, _)| parent.to_string())
        .unwrap_or_default();
    let skeleton = match existing_skeleton {
        Some(skeleton) => skeleton,
        None => SkeletonPrim {
            path: format!("{parent}/{SKEL_TOKEN}"),
            joints: vec![JOINT1_TOKEN.to_string()],
            bind_transforms_identity: 1,
            rest_transforms_identity: 1,
            animation_source: None,
        },
    };
    let Some(samples) = temp_weight_samples else {
        // No temp weights: no animation needed.
        return (Some(skeleton), None, warnings);
    };
    let anim = SkelAnimation {
        path: format!("{}/{ANIM_TOKEN}", skeleton.path),
        blend_shapes: blend_shape_names.to_vec(),
        weight_samples: samples.to_vec(),
    };
    let mut skeleton = skeleton;
    skeleton.animation_source = Some(ANIM_TOKEN.to_string());
    // The temp primvar is removed after copying.
    (Some(skeleton), Some(anim), warnings)
}

#[derive(Debug, Clone, Default)]
pub struct MeshBlendShapeAnim {
    pub mesh_path: String,
    pub blend_shape_names: Vec<String>,
    pub temp_weight_samples: Option<Vec<(f64, Vec<f32>)>>,
}

pub fn remap_blend_shape_anim(
    skel_path: &str,
    meshes: &mut [MeshBlendShapeAnim],
) -> Option<SkelAnimation> {
    let mut merged_names: HashSet<String> = HashSet::new();
    let mut merge_info: Vec<(Vec<String>, Vec<(f64, Vec<f32>)>)> = Vec::new();
    for mesh in meshes.iter_mut() {
        if mesh.blend_shape_names.is_empty() { continue; }
        let unique_names: Vec<String> = mesh.blend_shape_names.iter()
            .map(|name| add_unique_name(&mut merged_names, name))
            .collect();
        mesh.blend_shape_names = unique_names.clone();
        let samples = mesh.temp_weight_samples.clone()?;
        merge_info.push((unique_names, samples));
    }
    if merged_names.is_empty() { return None; }
    // Merged name order follows first-seen order of the unique names.
    let mut skel_names: Vec<String> = Vec::new();
    for (names, _) in &merge_info {
        for name in names {
            if !skel_names.contains(name) {
                skel_names.push(name.clone());
            }
        }
    }
    let index_of: HashMap<&str, usize> = skel_names.iter().enumerate()
        .map(|(i, name)| (name.as_str(), i)).collect();
    let mut times: Vec<f64> = merge_info.first()
        .map(|(_, samples)| samples.iter().map(|(t, _)| *t).collect())
        .unwrap_or_default();
    if times.is_empty() {
        times.push(f64::NAN); // Default time code.
    }
    let mut weight_samples = Vec::new();
    for time in times {
        let mut dst_weights = vec![0.0f32; skel_names.len()];
        for (names, samples) in &merge_info {
            let sample = samples.iter()
                .find(|(t, _)| *t == time || (t.is_nan() && time.is_nan()))
                .or_else(|| samples.first());
            if let Some((_, weights)) = sample {
                for (name, weight) in names.iter().zip(weights.iter()) {
                    dst_weights[index_of[name.as_str()]] = *weight;
                }
            }
        }
        weight_samples.push((time, dst_weights));
    }
    Some(SkelAnimation {
        path: format!("{skel_path}/{ANIM_TOKEN}"),
        blend_shapes: skel_names,
        weight_samples,
    })
}

pub fn get_shape_key_basis_mesh(
    object: &MeshObject, warnings: &mut Vec<String>,
) -> Option<Vec<[f32; 3]>> {
    if !object.is_mesh { return None; }
    let key = object.shape_key.as_ref()?;
    let basis = key.blocks.first()?;
    if object.verts_num != basis.positions.len() {
        warnings.push(format!(
            "Vertex and shape key element count mismatch for mesh {}",
            object.name));
        return None;
    }
    Some(basis.positions.clone())
}
