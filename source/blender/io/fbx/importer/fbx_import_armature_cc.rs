//! Rust equivalent of upstream Blender file `source/blender/io/fbx/importer/fbx_import_armature.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/importer/fbx_import_armature.cc";
pub const ORIGINAL_LINES: u32 = 1069;
pub const STATUS: &str = "written-partial: ufbx node/skin/bind-pose records and Blender armature/edit-bone/pose storage replaced by stand-in records behind ArmatureProvider trait; auto bone orientation, bind-matrix resolution and bone creation logic preserved";

use std::collections::{HashMap, HashSet};

pub const AUTO_ORIENT_MIN_LENGTH: f64 = 1.0e-5;
pub type Mat4 = [[f64; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}
pub fn mat4_invert(m: &Mat4) -> Mat4 {
    let mut a = [[0.0f64; 8]; 4];
    for row in 0..4 {
        for col in 0..4 { a[row][col] = m[col][row]; }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4)
            .max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs())).unwrap();
        if a[pivot][col].abs() < 1e-15 { return MAT4_IDENTITY; }
        a.swap(col, pivot);
        let div = a[col][col];
        for v in &mut a[col] { *v /= div; }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                for k in 0..8 { let sub = factor * a[col][k]; a[row][k] -= sub; }
            }
        }
    }
    let mut out = MAT4_IDENTITY;
    for row in 0..4 {
        for col in 0..4 { out[col][row] = a[row][4 + col]; }
    }
    out
}
pub fn mat4_translation(m: &Mat4) -> [f64; 3] { [m[3][0], m[3][1], m[3][2]] }
pub fn mat4_column(m: &Mat4, col: usize) -> [f64; 3] { [m[col][0], m[col][1], m[col][2]] }
pub fn transform_point(m: &Mat4, p: [f64; 3]) -> [f64; 3] {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = m[0][row] * p[0] + m[1][row] * p[1] + m[2][row] * p[2] + m[3][row];
    }
    out
}
pub fn vec_len(v: [f64; 3]) -> f64 { (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() }
pub fn vec_normalize(v: [f64; 3]) -> [f64; 3] {
    let len = vec_len(v);
    if len == 0.0 { [0.0; 3] } else { [v[0] / len, v[1] / len, v[2] / len] }
}
pub fn vec_dot(a: [f64; 3], b: [f64; 3]) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn vec_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn vec_sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn vec_add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn vec_scale(v: [f64; 3], s: f64) -> [f64; 3] { [v[0] * s, v[1] * s, v[2] * s] }
fn normalize_columns(m: &Mat4) -> Mat4 {
    let mut out = *m;
    for col in 0..3 {
        let n = vec_normalize(mat4_column(m, col));
        out[col][0] = n[0];
        out[col][1] = n[1];
        out[col][2] = n[2];
    }
    out
}
fn rotation_axis_angle(axis: [f64; 3], angle: f64) -> Mat4 {
    let [x, y, z] = vec_normalize(axis);
    let (s, c) = angle.sin_cos();
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y + s * z, t * x * z - s * y, 0.0],
        [t * x * y - s * z, t * y * y + c, t * y * z + s * x, 0.0],
        [t * x * z + s * y, t * y * z - s * x, t * z * z + c, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

#[derive(Clone, Debug, Default)]
pub struct FbxNode {
    pub element: u64,
    pub name: String,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub is_root: bool,
    pub is_bone: bool,
    pub has_mesh: bool,
    pub has_skin_deformer: bool,
    pub is_geometry_transform_helper: bool,
    pub parent_name: String,
    pub local_transform: Mat4,
    pub local_translation: [f64; 3],
    pub local_scale: [f64; 3],
    pub node_to_world: Mat4,
    pub has_bind_matrix: bool,
    pub bind_matrix: Mat4,
    pub ignore_parent_scale: bool,
    pub depth: usize,
}
#[derive(Clone, Debug, Default)]
pub struct SkinCluster {
    pub bone: usize,
    pub bind_to_world: Mat4,
    pub geometry_to_bone: Mat4,
    pub num_weights: usize,
}
#[derive(Clone, Debug, Default)]
pub struct Skin {
    pub clusters: Vec<SkinCluster>,
}
#[derive(Clone, Debug, Default)]
pub struct TransformAnimKey {
    pub time: f64,
    pub translation: [f64; 3],
    pub scale: [f64; 3],
}
#[derive(Clone, Debug, Default)]
pub struct TransformAnim {
    pub node: usize,
    pub layer: u64,
    pub keys: Vec<TransformAnimKey>,
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub nodes: Vec<FbxNode>,
    pub root: usize,
    pub skins: Vec<Skin>,
    pub bind_pose_bones: HashMap<usize, Mat4>,
    pub geometry_scale: f64,
    pub transform_anims: Vec<TransformAnim>,
}
impl Scene {
    pub fn file_length(&self, length: f64) -> f64 {
        length * if self.geometry_scale > 0.0 { self.geometry_scale } else { 1.0 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Mapping {
    pub node_to_name: HashMap<u64, String>,
    pub blender_bones: HashSet<u64>,
    pub bone_to_armature: HashMap<u64, u64>,
    pub bone_to_bind_matrix: HashMap<u64, Mat4>,
    pub bone_corrections: HashMap<u64, Mat4>,
    pub skinned_bones: HashSet<u64>,
    pub el_to_object: HashMap<u64, u64>,
    pub imported_objects: Vec<u64>,
    pub armature_world_to_arm_node_matrix: HashMap<u64, Mat4>,
    pub armature_world_to_arm_pose_matrix: HashMap<u64, Mat4>,
}
#[derive(Clone, Debug, Default)]
pub struct ArmatureContext {
    pub auto_bone_lengths: HashMap<u64, f64>,
    pub typical_bone_length: f64,
    pub transform_anims: HashMap<usize, Vec<TransformAnim>>,
}
#[derive(Clone, Debug)]
pub struct FbxImportParams {
    pub use_anim: bool,
    pub use_custom_props: bool,
    pub props_enum_as_string: bool,
    pub auto_bone_orientation: bool,
    pub ignore_leaf_bones: bool,
    pub bake_space_transform: bool,
    pub bake_matrix: Mat4,
    pub global_conversion_matrix: Mat4,
}
impl Default for FbxImportParams {
    fn default() -> Self {
        Self {
            use_anim: true, use_custom_props: true, props_enum_as_string: true,
            auto_bone_orientation: true, ignore_leaf_bones: false,
            bake_space_transform: false, bake_matrix: MAT4_IDENTITY,
            global_conversion_matrix: MAT4_IDENTITY,
        }
    }
}
pub trait ArmatureProvider {
    fn create_armature_object(&mut self, name: &str) -> u64;
    fn add_edit_bone(
        &mut self, armature: u64, name: &str, parent: Option<&str>,
        matrix: &Mat4, tail: [f64; 3], connected: bool, inherit_scale_none: bool);
    fn transform_edit_armature(&mut self, armature: u64, matrix: &Mat4);
    fn set_pose_bone_matrix(&mut self, armature: u64, bone: &str, matrix: &Mat4);
    fn read_custom_properties(&mut self, element: u64, target: u64, enums_as_strings: bool);
    fn read_pose_bone_custom_properties(
        &mut self, armature: u64, bone: &str, element: u64, enums_as_strings: bool);
    fn node_matrix_to_obj(&mut self, node: u64, object: u64);
}

fn parent_world_matrix(scene: &Scene, node: usize) -> Mat4 {
    scene.nodes[node].parent
        .map(|p| {
            let parent = &scene.nodes[p];
            if parent.has_bind_matrix { parent.bind_matrix } else { parent.node_to_world }
        })
        .unwrap_or(MAT4_IDENTITY)
}
fn local_matrix(scene: &Scene, node: usize) -> Mat4 {
    let n = &scene.nodes[node];
    if n.has_bind_matrix {
        mat4_mul(&mat4_invert(&parent_world_matrix(scene, node)), &n.bind_matrix)
    } else {
        n.local_transform
    }
}
pub fn child_local_position(scene: &Scene, node: usize) -> [f64; 3] {
    let n = &scene.nodes[node];
    if n.has_bind_matrix {
        mat4_translation(&local_matrix(scene, node))
    } else {
        n.local_translation
    }
}
/// Direction from this joint toward its parent; zero when coincident.
pub fn incoming_direction(scene: &Scene, node: usize) -> [f64; 3] {
    let local = local_matrix(scene, node);
    if vec_len(mat4_translation(&local)) < scene.file_length(AUTO_ORIENT_MIN_LENGTH) {
        return [0.0; 3];
    }
    let inverse = mat4_invert(&local);
    vec_normalize(vec_scale(mat4_translation(&inverse), -1.0))
}
/// Rotation taking bone Y onto the chosen signed axis, in 90-degree
/// steps, keeping Z (or X for the Z axis) as the reference.
pub fn bone_correction_matrix(axis: usize, sign: f64) -> Mat4 {
    let mut y = [0.0; 3];
    y[axis] = sign;
    let (x, z) = if axis != 2 {
        let z = [0.0, 0.0, 1.0];
        (vec_cross(y, z), z)
    } else {
        let x = [1.0, 0.0, 0.0];
        (x, vec_cross(x, y))
    };
    [
        [x[0], x[1], x[2], 0.0],
        [y[0], y[1], y[2], 0.0],
        [z[0], z[1], z[2], 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}
fn is_bone_child(scene: &Scene, node: usize) -> bool {
    scene.nodes[node].is_bone || scene.nodes[node].has_skin_deformer
}
fn leads_to_bone(scene: &Scene, node: usize) -> bool {
    is_bone_child(scene, node)
        || scene.nodes[node].children.iter().any(|&c| leads_to_bone(scene, c))
}

struct BoneDirection {
    node: usize,
    direction: [f64; 3],
    length: f64,
    aim: bool,
    is_leaf: bool,
}
/// Decide each bone's direction/length, vote the dominant axis,
/// assign signed corrections, then exact-aim unambiguous bones.
pub fn auto_orient_bones(
    scene: &Scene,
    mapping: &mut Mapping,
    context: &mut ArmatureContext,
    armature_root_children: &[usize],
    world_to_arm: &Mat4,
) {
    const COINCIDENT_RELATIVE: f64 = 1e-3;
    const SAME_DIRECTION_COSINE: f64 = 0.996;
    const SCORE_TOLERANCE: f64 = 1e-3;
    fn collect(scene: &Scene, node: usize, out: &mut Vec<usize>) {
        if is_bone_child(scene, node) { out.push(node); }
        for &child in &scene.nodes[node].children {
            collect(scene, child, out);
        }
    }
    let mut bones: Vec<usize> = Vec::new();
    for &child in armature_root_children {
        collect(scene, child, &mut bones);
    }
    if bones.is_empty() { return; }
    let mut centre = [0.0; 3];
    for &bone in &bones {
        let head = transform_point(
            world_to_arm, mat4_translation(&scene.nodes[bone].node_to_world));
        centre = vec_add(centre, head);
    }
    centre = vec_scale(centre, 1.0 / bones.len() as f64);
    let min_length = scene.file_length(AUTO_ORIENT_MIN_LENGTH);
    let mut directions: Vec<BoneDirection> = Vec::new();
    for &bone in &bones {
        let incoming = incoming_direction(scene, bone);
        let children: Vec<usize> = scene.nodes[bone].children.iter()
            .copied().filter(|&c| is_bone_child(scene, c)).collect();
        let max_child_len = children.iter()
            .map(|&c| vec_len(child_local_position(scene, c)))
            .fold(0.0f64, f64::max);
        let reference = if context.typical_bone_length > 0.0 {
            max_child_len.min(context.typical_bone_length)
        } else {
            max_child_len
        };
        let coincident = min_length.max(reference * COINCIDENT_RELATIVE);
        // (node, position, length, score)
        let mut candidates: Vec<(usize, [f64; 3], f64, f64)> = Vec::new();
        for &child in &children {
            let pos = child_local_position(scene, child);
            let len = vec_len(pos);
            if len < coincident { continue; }
            let score = if vec_len(incoming) == 0.0 {
                len
            } else {
                vec_dot(vec_normalize(pos), incoming)
            };
            candidates.push((child, pos, len, score));
        }
        if candidates.is_empty() {
            if children.is_empty() {
                let mut direction = incoming;
                if vec_len(direction) == 0.0 {
                    let head = transform_point(
                        world_to_arm,
                        mat4_translation(&scene.nodes[bone].node_to_world));
                    let away = vec_sub(head, centre);
                    direction = if vec_len(away) > min_length {
                        vec_normalize(away)
                    } else {
                        [0.0, 1.0, 0.0]
                    };
                }
                let length = if context.typical_bone_length > 0.0 {
                    context.typical_bone_length
                } else {
                    scene.file_length(1.0)
                };
                directions.push(BoneDirection {
                    node: bone, direction, length, aim: false, is_leaf: true,
                });
            } else {
                directions.push(BoneDirection {
                    node: bone,
                    direction: if vec_len(incoming) == 0.0 {
                        [0.0, 1.0, 0.0]
                    } else {
                        incoming
                    },
                    length: 0.0, aim: false, is_leaf: false,
                });
            }
            continue;
        }
        let mut sorted = candidates.clone();
        sorted.sort_by(|a, b| {
            b.3.total_cmp(&a.3)
                .then(b.2.total_cmp(&a.2))
                .then(a.1[0].total_cmp(&b.1[0]))
                .then(a.1[1].total_cmp(&b.1[1]))
                .then(a.1[2].total_cmp(&b.1[2]))
        });
        let best = sorted[0].clone();
        let tied: Vec<_> = sorted.iter().filter(|c| {
            vec_dot(vec_normalize(c.1), vec_normalize(best.1)) > SAME_DIRECTION_COSINE
                || (c.3 - best.3).abs() <= SCORE_TOLERANCE
        }).cloned().collect();
        let ambiguous = tied.iter().any(|c| {
            vec_dot(vec_normalize(c.1), vec_normalize(best.1)) <= SAME_DIRECTION_COSINE
        });
        if ambiguous {
            let mut midpoint = [0.0; 3];
            for c in &tied { midpoint = vec_add(midpoint, c.1); }
            midpoint = vec_scale(midpoint, 1.0 / tied.len() as f64);
            directions.push(BoneDirection {
                node: bone,
                direction: vec_normalize(midpoint),
                length: vec_len(midpoint),
                aim: false, is_leaf: false,
            });
        } else {
            let in_chain = tied.iter().find(|c| {
                scene.nodes[c.0].children.iter().any(|&g| is_bone_child(scene, g))
            });
            let chosen = in_chain.unwrap_or(&best);
            let aim = (in_chain.is_some() || candidates.len() == 1)
                && vec_dot(vec_normalize(chosen.1), incoming) > 0.0;
            directions.push(BoneDirection {
                node: bone,
                direction: vec_normalize(chosen.1),
                length: chosen.2,
                aim, is_leaf: false,
            });
        }
    }
    for dir in &directions {
        context.auto_bone_lengths.insert(scene.nodes[dir.node].element, dir.length);
    }
    // Dominant axis vote: single-child bones preferred.
    let single_child: Vec<&BoneDirection> = directions.iter()
        .filter(|d| !d.is_leaf && scene.nodes[d.node].children.iter()
            .filter(|&&c| is_bone_child(scene, c)).count() == 1)
        .collect();
    let voters: Vec<&BoneDirection> = if single_child.is_empty() {
        directions.iter().filter(|d| !d.is_leaf).collect()
    } else {
        single_child
    };
    let mut votes = [0usize; 3];
    for voter in &voters {
        let axis = (0..3).max_by(|&a, &b| {
            voter.direction[a].abs().total_cmp(&voter.direction[b].abs())
        }).unwrap();
        votes[axis] += 1;
    }
    // Tie preference Y, then X only if strictly greater than Z.
    let dominant_axis = if votes[1] >= votes[0] && votes[1] >= votes[2] {
        1
    } else if votes[0] > votes[2] {
        0
    } else {
        2
    };
    let dir_by_node: HashMap<usize, &BoneDirection> =
        directions.iter().map(|d| (d.node, d)).collect();
    let mut outliers: Vec<usize> = Vec::new();
    let mut any_correction = false;
    #[allow(clippy::too_many_arguments)]
    fn traverse(
        scene: &Scene,
        node: usize,
        parent_sign: f64,
        dominant_axis: usize,
        dir_by_node: &HashMap<usize, &BoneDirection>,
        mapping: &mut Mapping,
        outliers: &mut Vec<usize>,
        any_correction: &mut bool,
    ) {
        let mut sign = parent_sign;
        if let Some(dir) = dir_by_node.get(&node) {
            let along = dir.direction[dominant_axis];
            if along.abs() >= 0.5 {
                sign = if along >= 0.0 { 1.0 } else { -1.0 };
            }
            let own_y = mat4_column(&scene.nodes[node].local_transform, 1);
            let leaf_keeps_y = dir.is_leaf
                && vec_dot(vec_normalize(own_y), dir.direction).abs() >= 0.5;
            if !leaf_keeps_y {
                if dominant_axis == 1 && sign > 0.0 {
                    mapping.bone_corrections.remove(&scene.nodes[node].element);
                } else {
                    mapping.bone_corrections.insert(
                        scene.nodes[node].element,
                        bone_correction_matrix(dominant_axis, sign));
                    *any_correction = true;
                }
            }
            let near_axis = (0..3).any(|axis| dir.direction[axis].abs() >= 0.866);
            if !dir.is_leaf || near_axis {
                let axis = (0..3).max_by(|&a, &b| {
                    dir.direction[a].abs().total_cmp(&dir.direction[b].abs())
                }).unwrap();
                if axis != dominant_axis {
                    outliers.push(node);
                }
            }
        }
        for &child in &scene.nodes[node].children {
            traverse(scene, child, sign, dominant_axis, dir_by_node,
                     mapping, outliers, any_correction);
        }
    }
    for &child in armature_root_children {
        traverse(scene, child, 1.0, dominant_axis, &dir_by_node,
                 mapping, &mut outliers, &mut any_correction);
    }
    if !any_correction {
        outliers.clear(); // Already +Y convention.
    }
    for node in outliers {
        if dominant_axis == 1 {
            mapping.bone_corrections.remove(&scene.nodes[node].element);
        } else {
            mapping.bone_corrections.insert(
                scene.nodes[node].element, bone_correction_matrix(dominant_axis, 1.0));
        }
    }
    // Exact aim: smallest rotation from corrected Y to direction.
    for dir in &directions {
        if !dir.aim { continue; }
        let element = scene.nodes[dir.node].element;
        let correction = mapping.bone_corrections.get(&element).copied()
            .unwrap_or(MAT4_IDENTITY);
        let current_y = vec_normalize(mat4_column(&correction, 1));
        let cosine = vec_dot(current_y, dir.direction);
        if !(0.5..=0.99996).contains(&cosine) { continue; }
        let scale = scene.nodes[dir.node].local_scale;
        if (scale[0] - scale[1]).abs() > 1e-6 || (scale[1] - scale[2]).abs() > 1e-6 {
            continue;
        }
        let axis = vec_cross(current_y, dir.direction);
        if vec_len(axis) == 0.0 { continue; }
        let aim = rotation_axis_angle(axis, cosine.clamp(-1.0, 1.0).acos());
        mapping.bone_corrections.insert(element, mat4_mul(&aim, &correction));
    }
}

pub fn gather_node_transform_anims(scene: &Scene, context: &mut ArmatureContext) {
    // Only Lcl Translation/Rotation/Scaling props reach this record.
    for anim in &scene.transform_anims {
        context.transform_anims.entry(anim.node).or_default().push(anim.clone());
    }
}
pub fn is_translation_animated(scene: &Scene, context: &ArmatureContext, node: usize) -> bool {
    let Some(anims) = context.transform_anims.get(&node) else { return false };
    let current = scene.nodes[node].local_translation;
    for anim in anims {
        for key in &anim.keys {
            for axis in 0..3 {
                let threshold = 1e-4 * scene.file_length(1.0).max(current[axis].abs());
                if (key.translation[axis] - current[axis]).abs() > threshold {
                    return true;
                }
            }
        }
    }
    false
}
fn scale_is_uniform(scale: [f64; 3]) -> bool {
    let max = scale[0].max(scale[1]).max(scale[2]);
    let min = scale[0].min(scale[1]).min(scale[2]);
    max - min <= 1e-3 * max
}
fn matrix_scales(m: &Mat4) -> [f64; 3] {
    [
        vec_len(mat4_column(m, 0)),
        vec_len(mat4_column(m, 1)),
        vec_len(mat4_column(m, 2)),
    ]
}
pub fn has_uniform_scale(scene: &Scene, context: &ArmatureContext, node: usize) -> bool {
    let n = &scene.nodes[node];
    if n.has_bind_matrix && !scale_is_uniform(matrix_scales(&n.bind_matrix)) {
        return false;
    }
    if let Some(parent) = n.parent {
        let p = &scene.nodes[parent];
        if p.has_bind_matrix && !scale_is_uniform(matrix_scales(&p.bind_matrix)) {
            return false;
        }
    }
    if !scale_is_uniform(n.local_scale) { return false; }
    if let Some(anims) = context.transform_anims.get(&node) {
        for anim in anims {
            for key in &anim.keys {
                if !scale_is_uniform(key.scale) { return false; }
            }
        }
    }
    true
}

pub fn create_armature<P: ArmatureProvider>(
    provider: &mut P,
    scene: &Scene,
    mapping: &mut Mapping,
    node: usize,
    params: &FbxImportParams,
) -> u64 {
    let n = &scene.nodes[node];
    let name = if n.name.is_empty() { "Armature" } else { n.name.as_str() };
    let armature = provider.create_armature_object(name);
    if !n.is_root {
        mapping.el_to_object.insert(n.element, armature);
        mapping.imported_objects.push(armature);
        if params.use_custom_props {
            provider.read_custom_properties(n.element, armature, params.props_enum_as_string);
        }
        provider.node_matrix_to_obj(n.element, armature);
        let world_to_arm = mat4_invert(&n.node_to_world);
        mapping.armature_world_to_arm_node_matrix.insert(armature, world_to_arm);
        let pose_matrix = scene.bind_pose_bones.get(&node)
            .map(|bind| mat4_invert(bind))
            .unwrap_or(world_to_arm);
        mapping.armature_world_to_arm_pose_matrix.insert(armature, pose_matrix);
    } else {
        let world_to_arm = mat4_invert(&params.global_conversion_matrix);
        mapping.armature_world_to_arm_node_matrix.insert(armature, world_to_arm);
        mapping.armature_world_to_arm_pose_matrix.insert(armature, world_to_arm);
    }
    armature
}

struct CreatedBone {
    node: usize,
    name: String,
    depth: usize,
}
#[allow(clippy::too_many_arguments)]
fn create_bones<P: ArmatureProvider>(
    provider: &mut P,
    scene: &Scene,
    mapping: &mut Mapping,
    context: &ArmatureContext,
    armature: u64,
    node: usize,
    parent_bone: Option<&str>,
    parent_matrix: &Mat4,
    parent_corrected: &Mat4,
    parent_size: f64,
    depth: usize,
    world_to_arm: &Mat4,
    params: &FbxImportParams,
    created: &mut Vec<CreatedBone>,
) {
    let n = scene.nodes[node].clone();
    let name = if n.is_geometry_transform_helper {
        format!("{}_GeomAdjust", n.parent_name)
    } else if n.name.is_empty() {
        "Bone".to_string()
    } else {
        n.name.clone()
    };
    mapping.node_to_name.insert(n.element, name.clone());
    mapping.blender_bones.insert(n.element);
    mapping.bone_to_armature.insert(n.element, armature);
    let bone_matrix = if n.has_bind_matrix {
        normalize_columns(&mat4_mul(world_to_arm, &n.bind_matrix))
    } else if depth <= 1 {
        normalize_columns(&mat4_mul(world_to_arm, &n.node_to_world))
    } else {
        normalize_columns(&mat4_mul(parent_matrix, &n.local_transform))
    };
    let bone_children: Vec<usize> = n.children.iter()
        .copied().filter(|&c| is_bone_child(scene, c)).collect();
    let bone_size = if let Some(&auto) = context.auto_bone_lengths.get(&n.element) {
        auto
    } else if !bone_children.is_empty() {
        let total: f64 = bone_children.iter()
            .map(|&c| vec_len(child_local_position(scene, c))).sum();
        total / bone_children.len() as f64
    } else {
        let mut size = parent_size;
        if context.typical_bone_length > 0.0 {
            size = size.min(context.typical_bone_length);
        }
        size
    };
    let bone_size = bone_size.max(scene.file_length(0.01));
    let correction = mapping.bone_corrections.get(&n.element).copied()
        .unwrap_or(MAT4_IDENTITY);
    let corrected = mat4_mul(&bone_matrix, &correction);
    let head = mat4_translation(&bone_matrix);
    let parent_tail = transform_point(parent_corrected, [0.0, parent_size, 0.0]);
    let threshold = scene.file_length(1e-4);
    let delta = vec_sub(head, parent_tail);
    let connected = parent_bone.is_some()
        && vec_dot(delta, delta) < threshold * threshold
        && !is_translation_animated(scene, context, node);
    provider.add_edit_bone(
        armature, &name, parent_bone, &corrected,
        [0.0, bone_size, 0.0], connected, n.ignore_parent_scale);
    created.push(CreatedBone { node, name: name.clone(), depth });
    for &child in &n.children {
        if !leads_to_bone(scene, child) { continue; }
        if params.ignore_leaf_bones
            && n.children.len() == 1
            && scene.nodes[child].children.is_empty()
            && !mapping.skinned_bones.contains(&scene.nodes[child].element)
        {
            mapping.blender_bones.insert(scene.nodes[child].element);
            mapping.node_to_name.insert(
                scene.nodes[child].element, scene.nodes[child].name.clone());
            continue;
        }
        create_bones(
            provider, scene, mapping, context, armature, child,
            Some(&name), &bone_matrix, &corrected, bone_size,
            depth + 1, world_to_arm, params, created);
    }
}
fn needs_armature(scene: &Scene, node: usize) -> bool {
    let n = &scene.nodes[node];
    if n.is_bone && n.parent.map(|p| scene.nodes[p].is_root).unwrap_or(false) {
        return true;
    }
    n.children.iter().any(|&child| {
        let c = &scene.nodes[child];
        (c.is_bone && !c.is_root)
            || (c.has_skin_deformer && !c.is_bone && !n.has_skin_deformer)
    })
}
fn typical_bone_length(scene: &Scene, root_children: &[usize]) -> f64 {
    let min_length = scene.file_length(AUTO_ORIENT_MIN_LENGTH);
    fn visit(scene: &Scene, node: usize, min_length: f64, out: &mut Vec<f64>) {
        let farthest = scene.nodes[node].children.iter()
            .filter(|&&c| !scene.nodes[c].is_geometry_transform_helper)
            .map(|&c| vec_len(child_local_position(scene, c)))
            .filter(|l| *l > min_length && l.is_finite())
            .fold(0.0f64, f64::max);
        if farthest > 0.0 { out.push(farthest); }
        for &child in &scene.nodes[node].children {
            visit(scene, child, min_length, out);
        }
    }
    let mut lengths: Vec<f64> = Vec::new();
    for &child in root_children {
        visit(scene, child, min_length, &mut lengths);
    }
    if lengths.is_empty() { return 0.0; }
    lengths.sort_by(|a, b| a.total_cmp(b));
    let mid = lengths.len() / 2;
    if lengths.len() % 2 == 1 {
        lengths[mid]
    } else {
        (lengths[mid - 1] + lengths[mid]) / 2.0
    }
}
fn find_armatures<P: ArmatureProvider>(
    provider: &mut P,
    scene: &Scene,
    mapping: &mut Mapping,
    context: &mut ArmatureContext,
    node: usize,
    params: &FbxImportParams,
) {
    if needs_armature(scene, node) {
        let armature = create_armature(provider, scene, mapping, node, params);
        let world_to_arm = mapping.armature_world_to_arm_node_matrix
            .get(&armature).copied().unwrap_or(MAT4_IDENTITY);
        let root_children: Vec<usize> = scene.nodes[node].children.iter()
            .copied().filter(|&c| leads_to_bone(scene, c)).collect();
        context.typical_bone_length = typical_bone_length(scene, &root_children);
        if params.auto_bone_orientation {
            auto_orient_bones(scene, mapping, context, &root_children, &world_to_arm);
        }
        let standalone = if context.typical_bone_length > 0.0 {
            context.typical_bone_length
        } else {
            scene.file_length(1.0)
        };
        let mut created: Vec<CreatedBone> = Vec::new();
        for &child in &root_children {
            create_bones(
                provider, scene, mapping, context, armature, child,
                None, &MAT4_IDENTITY, &MAT4_IDENTITY, standalone,
                1, &world_to_arm, params, &mut created);
        }
        if params.bake_space_transform {
            provider.transform_edit_armature(armature, &params.bake_matrix);
        }
        for bone in &created {
            let n = &scene.nodes[bone.node];
            if params.use_custom_props {
                provider.read_pose_bone_custom_properties(
                    armature, &bone.name, n.element, params.props_enum_as_string);
            }
            let correction = mapping.bone_corrections.get(&n.element).copied()
                .unwrap_or(MAT4_IDENTITY);
            let pose = if bone.depth <= 1 {
                mat4_mul(&world_to_arm, &n.node_to_world)
            } else {
                mat4_mul(&local_matrix(scene, bone.node), &mat4_invert(&correction))
            };
            provider.set_pose_bone_matrix(armature, &bone.name, &pose);
        }
        for &child in &scene.nodes[node].children {
            if !leads_to_bone(scene, child) {
                find_armatures(provider, scene, mapping, context, child, params);
            }
        }
    } else {
        for &child in &scene.nodes[node].children {
            find_armatures(provider, scene, mapping, context, child, params);
        }
    }
}

/// Resolve one coherent bind pose: bind-pose bones first, then skin
/// clusters depth-first, anchored to already-resolved bones of the
/// same skin and scored by scale uniformity, anchor depth and
/// distance to the current pose.
pub fn calc_bind_matrices(scene: &mut Scene, mapping: &mut Mapping) {
    for (&node, &matrix) in &scene.bind_pose_bones.clone() {
        scene.nodes[node].has_bind_matrix = true;
        scene.nodes[node].bind_matrix = matrix;
        mapping.bone_to_bind_matrix.insert(scene.nodes[node].element, matrix);
    }
    fn visit(scene: &Scene, node: usize, out: &mut Vec<usize>) {
        out.push(node);
        for &child in &scene.nodes[node].children {
            visit(scene, child, out);
        }
    }
    let mut order: Vec<usize> = Vec::new();
    visit(scene, scene.root, &mut order);
    let mut resolved: HashMap<usize, HashSet<usize>> = HashMap::new();
    for &node in &order {
        let mut best: Option<(bool, usize, f64, Mat4)> = None;
        for (skin_index, skin) in scene.skins.iter().enumerate() {
            let Some(cluster) = skin.clusters.iter().find(|c| c.bone == node) else {
                continue;
            };
            mapping.skinned_bones.insert(scene.nodes[node].element);
            let mut anchor: Option<(usize, usize)> = None;
            if let Some(nodes) = resolved.get(&skin_index) {
                for &other in nodes {
                    let depth = common_ancestor_depth(scene, node, other);
                    if anchor.map(|(d, _)| depth > d).unwrap_or(true) {
                        anchor = Some((depth, other));
                    }
                }
            }
            let (anchor_depth, bind) = match anchor {
                Some((depth, anchor_node)) => {
                    let anchor_cluster = skin.clusters.iter()
                        .find(|c| c.bone == anchor_node).unwrap();
                    let offset = mat4_mul(
                        &scene.nodes[anchor_node].bind_matrix,
                        &mat4_invert(&anchor_cluster.bind_to_world));
                    (depth, mat4_mul(&offset, &cluster.bind_to_world))
                }
                None => (0, cluster.bind_to_world),
            };
            let uniform = scale_is_uniform(matrix_scales(&bind));
            let current = scene.nodes[node].node_to_world;
            let mut distance =
                vec_len(vec_sub(mat4_translation(&bind), mat4_translation(&current)));
            let to_bind = mat4_mul(&bind, &mat4_invert(&current));
            for &child in &scene.nodes[node].children {
                let child_pos = mat4_translation(&scene.nodes[child].node_to_world);
                distance +=
                    vec_len(vec_sub(transform_point(&to_bind, child_pos), child_pos));
            }
            let candidate = (uniform, anchor_depth, -distance, bind);
            let better = match &best {
                None => true,
                Some((u, d, neg, _)) => {
                    (candidate.0, candidate.1, candidate.2) > (*u, *d, *neg)
                }
            };
            if better { best = Some(candidate); }
        }
        if let Some((_, _, _, bind)) = best {
            scene.nodes[node].has_bind_matrix = true;
            scene.nodes[node].bind_matrix = bind;
            mapping.bone_to_bind_matrix.insert(scene.nodes[node].element, bind);
            for (skin_index, skin) in scene.skins.iter().enumerate() {
                if skin.clusters.iter().any(|c| c.bone == node) {
                    resolved.entry(skin_index).or_default().insert(node);
                }
            }
        }
    }
}
fn common_ancestor_depth(scene: &Scene, a: usize, b: usize) -> usize {
    let mut ancestors = HashSet::new();
    let mut current = Some(a);
    while let Some(node) = current {
        ancestors.insert(node);
        current = scene.nodes[node].parent;
    }
    let mut current = Some(b);
    while let Some(node) = current {
        if ancestors.contains(&node) {
            return scene.nodes[node].depth;
        }
        current = scene.nodes[node].parent;
    }
    0
}
pub fn import_armatures<P: ArmatureProvider>(
    provider: &mut P,
    scene: &mut Scene,
    mapping: &mut Mapping,
    params: &FbxImportParams,
) {
    calc_bind_matrices(scene, mapping);
    let mut context = ArmatureContext::default();
    if params.use_anim {
        gather_node_transform_anims(scene, &mut context);
    }
    let root = scene.root;
    find_armatures(provider, scene, mapping, &mut context, root, params);
}
