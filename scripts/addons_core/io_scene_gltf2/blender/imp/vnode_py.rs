//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Virtual node tree construction passes.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/vnode.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 675;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy collection/scene creation and mathutils types omitted (full vnode tree passes modelled over plain data with own vec/quat/matrix math)";

use std::collections::HashMap;

pub type Vec3 = [f64; 3];
/// Quaternion in Blender order (w, x, y, z).
pub type Quat = [f64; 4];
pub type Mat4 = [[f64; 4]; 4];
pub const IDENTITY_QUAT: Quat = [1.0, 0.0, 0.0, 0.0];
pub const MIN_BONE_LENGTH: f64 = 0.004;
pub const ROOT_ID: &str = "root";

pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
     a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
     a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
     a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0]]
}
pub fn quat_conjugate(q: Quat) -> Quat { [q[0], -q[1], -q[2], -q[3]] }
pub fn quat_rotate(q: Quat, v: Vec3) -> Vec3 {
    let u = [q[1], q[2], q[3]];
    let cross = |a: Vec3, b: Vec3| [a[1] * b[2] - a[2] * b[1],
                                     a[2] * b[0] - a[0] * b[2],
                                     a[0] * b[1] - a[1] * b[0]];
    let t = cross(u, v).map(|c| 2.0 * c);
    let c2 = cross(u, t);
    [v[0] + q[0] * t[0] + c2[0], v[1] + q[0] * t[1] + c2[1],
     v[2] + q[0] * t[2] + c2[2]]
}
pub fn vec_len(v: Vec3) -> f64 { (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() }

/// Signed-permutation scale swap induced by a rotation-before: for
/// axis-aligned rotations this permutes scale components. Modelled by
/// rotating the basis vectors and taking absolute components.
pub fn scale_rot_swap(rot: Quat, scale: Vec3) -> Vec3 {
    let mut out = [0.0; 3];
    for i in 0..3 {
        let mut basis = [0.0; 3];
        basis[i] = scale[i];
        let rotated = quat_rotate(rot, basis);
        for j in 0..3 { out[j] += rotated[j].abs(); }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VNodeKind { Object = 0, Bone = 1, DummyRoot = 2, Inst = 3 }

#[derive(Debug, Clone)]
pub struct VNode {
    pub name: Option<String>,
    pub default_name: String,
    pub children: Vec<String>,
    pub parent: Option<String>,
    pub kind: VNodeKind,
    pub is_arma: bool,
    pub arma_name: Option<String>,
    pub bone_arma: Option<String>,
    pub base_trs: (Vec3, Quat, Vec3),
    pub rotation_after: Quat,
    pub rotation_before: Quat,
    pub mesh_node_idx: Option<usize>,
    pub mesh_idx: Option<usize>,
    pub camera_node_idx: Option<usize>,
    pub light_node_idx: Option<usize>,
    pub scenes: Vec<usize>,
    pub visibility: bool,
    pub bind_trans: Vec3,
    pub bind_rot: Quat,
    pub editbone_trans: Vec3,
    pub editbone_rot: Quat,
    pub bone_length: f64,
    pub bind_arma_mat: Mat4,
    pub editbone_arma_mat: Mat4,
}
impl Default for VNode {
    fn default() -> Self {
        Self { name: None, default_name: "Node".into(), children: vec![],
               parent: None, kind: VNodeKind::Object, is_arma: false,
               arma_name: None, bone_arma: None,
               base_trs: ([0.0; 3], IDENTITY_QUAT, [1.0; 3]),
               rotation_after: IDENTITY_QUAT, rotation_before: IDENTITY_QUAT,
               mesh_node_idx: None, mesh_idx: None, camera_node_idx: None,
               light_node_idx: None, scenes: vec![], visibility: true,
               bind_trans: [0.0; 3], bind_rot: IDENTITY_QUAT,
               editbone_trans: [0.0; 3], editbone_rot: IDENTITY_QUAT,
               bone_length: 0.0, bind_arma_mat: identity_mat(),
               editbone_arma_mat: identity_mat() }
    }
}
impl VNode {
    /// Final TRS = rotation_after * base TRS * rotation_before.
    pub fn trs(&self) -> (Vec3, Quat, Vec3) {
        let (t, r, s) = self.base_trs;
        (quat_rotate(self.rotation_after, t),
         quat_mul(quat_mul(self.rotation_after, r), self.rotation_before),
         scale_rot_swap(self.rotation_before, s))
    }
    pub fn base_locs_to_final(&self, locs: &[Vec3]) -> Vec<Vec3> {
        locs.iter().map(|l| quat_rotate(self.rotation_after, *l)).collect()
    }
    pub fn base_rots_to_final(&self, rots: &[Quat]) -> Vec<Quat> {
        rots.iter().map(|r| quat_mul(quat_mul(self.rotation_after, *r),
                                     self.rotation_before)).collect()
    }
    pub fn base_scales_to_final(&self, scales: &[Vec3]) -> Vec<Vec3> {
        scales.iter().map(|s| scale_rot_swap(self.rotation_before, *s)).collect()
    }
}

pub fn identity_mat() -> Mat4 {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
     [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn mat_mul(a: Mat4, b: Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 { for j in 0..4 {
        out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
    } }
    out
}
pub fn loc_rot_mat(t: Vec3, q: Quat) -> Mat4 {
    let (w, x, y, z) = (q[0], q[1], q[2], q[3]);
    [[1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w), t[0]],
     [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w), t[1]],
     [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y), t[2]],
     [0.0, 0.0, 0.0, 1.0]]
}

pub type VNodeTree = HashMap<String, VNode>;

/// Append a local rotation to a vnode's world transform without moving
/// its children (inverse rotation prepended to each child).
pub fn local_rotation(tree: &mut VNodeTree, id: &str, rot: Quat) {
    let children = match tree.get_mut(id) {
        Some(node) => {
            node.rotation_before = quat_mul(node.rotation_before, rot);
            node.children.clone()
        }
        None => return,
    };
    let inv = quat_conjugate(rot);
    for child in children {
        if let Some(node) = tree.get_mut(&child) {
            node.rotation_after = quat_mul(inv, node.rotation_after);
        }
    }
}

pub fn path_from_root(tree: &VNodeTree, id: &str) -> Vec<String> {
    let mut path = Vec::new();
    let mut current = Some(id.to_string());
    while let Some(cur) = current {
        path.push(cur.clone());
        current = tree.get(&cur).and_then(|n| n.parent.clone());
    }
    path.reverse();
    path
}
pub fn longest_common_prefix(a: &[String], b: &[String]) -> Vec<String> {
    a.iter().zip(b).take_while(|(x, y)| x == y).map(|(x, _)| x.clone()).collect()
}
pub fn deepest_common_ancestor(tree: &VNodeTree, ids: &[String]) -> Option<String> {
    let mut prefix: Vec<String> = Vec::new();
    for id in ids {
        let path = path_from_root(tree, id);
        prefix = if prefix.is_empty() { path }
                 else { longest_common_prefix(&path, &prefix) };
    }
    prefix.last().cloned()
}

pub fn reparent(tree: &mut VNodeTree, id: &str, new_parent: &str) {
    let old_parent = tree.get(id).and_then(|n| n.parent.clone());
    if old_parent.as_deref() == Some(new_parent) { return; }
    if let Some(old) = old_parent {
        if let Some(parent) = tree.get_mut(&old) {
            parent.children.retain(|c| c != id);
        }
    }
    if let Some(node) = tree.get_mut(id) { node.parent = Some(new_parent.into()); }
    if let Some(parent) = tree.get_mut(new_parent) {
        parent.children.push(id.to_string());
    }
}

/// Mark armatures/bones from skins: armature is the deepest common
/// ancestor of joints (+skeleton), lifted to its parent if it is itself
/// a joint; everything between armature and joint becomes a bone.
pub fn mark_bones_and_armas(tree: &mut VNodeTree,
                            skins: &[(Vec<String>, Option<String>, Option<String>)]) {
    for (joints, skeleton, skin_name) in skins {
        let mut descendants = joints.clone();
        if let Some(skel) = skeleton { descendants.push(skel.clone()); }
        let Some(mut arma_id) = deepest_common_ancestor(tree, &descendants)
            else { continue };
        if joints.contains(&arma_id) {
            arma_id = tree.get(&arma_id).and_then(|n| n.parent.clone())
                .unwrap_or(arma_id);
        }
        let arma_is_bone = tree.get(&arma_id).map(|n| n.kind) == Some(VNodeKind::Bone);
        if !arma_is_bone {
            let scenes: Vec<usize> = {
                let mut all: Vec<usize> = joints.iter()
                    .flat_map(|j| tree.get(j).map(|n| n.scenes.clone()).unwrap_or_default())
                    .collect();
                all.sort_unstable();
                all.dedup();
                all
            };
            if let Some(arma) = tree.get_mut(&arma_id) {
                arma.kind = VNodeKind::Object;
                arma.is_arma = true;
                arma.arma_name = Some(skin_name.clone().unwrap_or_else(|| "Armature".into()));
                arma.scenes = scenes;
            }
        }
        for joint in joints {
            let mut cur = joint.clone();
            while cur != arma_id {
                let parent = tree.get(&cur).and_then(|n| n.parent.clone());
                if let Some(node) = tree.get_mut(&cur) {
                    node.kind = VNodeKind::Bone;
                    node.is_arma = false;
                }
                match parent { Some(p) => cur = p, None => break }
            }
        }
    }
    // Record each bone's armature by depth-first walk from the root.
    fn visit(tree: &mut VNodeTree, id: &str, cur_arma: Option<String>) {
        let (children, next_arma) = match tree.get_mut(id) {
            Some(node) => {
                let next = if node.is_arma {
                    Some(id.to_string())
                } else if node.kind == VNodeKind::Bone {
                    node.bone_arma = cur_arma.clone();
                    cur_arma
                } else { None };
                (node.children.clone(), next)
            }
            None => return,
        };
        for child in children { visit(tree, &child, next_arma.clone()); }
    }
    visit(tree, ROOT_ID, None);
}

/// Move skinned meshes under their armature (identity TRS), or split
/// the mesh onto a new `<id>.skinned` child when the node itself must
/// stay (animated, has children, camera/light, armature, non-object).
pub fn move_skinned_meshes(tree: &mut VNodeTree,
                           mesh_skin_arma: &HashMap<usize, String>,
                           animated_nodes: &[usize]) {
    let ids: Vec<String> = tree.keys().cloned().collect();
    for id in ids {
        let (mesh_node, ok_to_move) = match tree.get(&id) {
            Some(node) => {
                let Some(mesh_node) = node.mesh_node_idx else { continue };
                let is_animated = id.parse::<usize>()
                    .map(|i| animated_nodes.contains(&i)).unwrap_or(false);
                (mesh_node, !is_animated && node.kind == VNodeKind::Object
                    && !node.is_arma && node.children.is_empty()
                    && node.camera_node_idx.is_none()
                    && node.light_node_idx.is_none())
            }
            None => continue,
        };
        let Some(arma) = mesh_skin_arma.get(&mesh_node).cloned() else { continue };
        if ok_to_move {
            reparent(tree, &id, &arma);
            if let Some(node) = tree.get_mut(&id) {
                node.base_trs = ([0.0; 3], IDENTITY_QUAT, [1.0; 3]);
            }
        } else {
            let new_id = format!("{id}.skinned");
            let scenes = tree.get(&id).map(|n| n.scenes.clone()).unwrap_or_default();
            let mut new_node = VNode::default();
            new_node.parent = Some(arma.clone());
            new_node.mesh_node_idx = Some(mesh_node);
            new_node.scenes = scenes;
            tree.insert(new_id.clone(), new_node);
            if let Some(arma_node) = tree.get_mut(&arma) {
                arma_node.children.push(new_id);
            }
            if let Some(node) = tree.get_mut(&id) { node.mesh_node_idx = None; }
        }
    }
}

/// Split multi-type nodes: mesh/camera/light move onto new children
/// (`<id>.mesh` etc.) when the node already carries another type.
pub fn fixup_multitype_nodes(tree: &mut VNodeTree) {
    let ids: Vec<String> = tree.keys().cloned().collect();
    for id in ids {
        let (mut needs_move, mesh, camera, light, scenes) = match tree.get(&id) {
            Some(n) => (n.is_arma || n.kind == VNodeKind::Bone,
                        n.mesh_node_idx, n.camera_node_idx, n.light_node_idx,
                        n.scenes.clone()),
            None => continue,
        };
        for (value, suffix) in [(mesh, "mesh"), (camera, "camera"), (light, "light")] {
            let Some(idx) = value else { continue };
            if needs_move {
                let new_id = format!("{id}.{suffix}");
                let mut new_node = VNode::default();
                new_node.parent = Some(id.clone());
                new_node.scenes = scenes.clone();
                match suffix {
                    "mesh" => new_node.mesh_node_idx = Some(idx),
                    "camera" => new_node.camera_node_idx = Some(idx),
                    _ => new_node.light_node_idx = Some(idx),
                }
                tree.insert(new_id.clone(), new_node);
                if let Some(node) = tree.get_mut(&id) {
                    node.children.push(new_id);
                    match suffix {
                        "mesh" => node.mesh_node_idx = None,
                        "camera" => node.camera_node_idx = None,
                        _ => node.light_node_idx = None,
                    }
                }
            }
            needs_move = true;
        }
    }
}

pub fn correct_cameras_and_lights(tree: &mut VNodeTree, correction: Option<Quat>) {
    let Some(rot) = correction else { return };
    let ids: Vec<String> = tree.iter()
        .filter(|(_, n)| n.camera_node_idx.is_some() || n.light_node_idx.is_some())
        .map(|(id, _)| id.clone()).collect();
    for id in ids { local_rotation(tree, &id, rot); }
}

/// Bind pose: base TRS by default; optionally guessed from inverse
/// bind matrices (bind_local = parent_inv * inv^-1, decomposed by the
/// caller into `guessed`).
pub fn pick_bind_pose(tree: &mut VNodeTree,
                      guessed: &HashMap<String, (Vec3, Quat)>) {
    for (id, node) in tree.iter_mut() {
        if node.kind != VNodeKind::Bone { continue; }
        node.bind_trans = node.base_trs.0;
        node.bind_rot = node.base_trs.1;
        if let Some((t, r)) = guessed.get(id) {
            node.bind_trans = *t;
            node.bind_rot = *r;
        }
        node.editbone_trans = node.bind_trans;
        node.editbone_rot = node.bind_rot;
    }
}

pub fn pick_bone_length(tree: &VNodeTree, bone_id: &str) -> f64 {
    let Some(node) = tree.get(bone_id) else { return 1.0 };
    let child_lens: Vec<f64> = node.children.iter()
        .filter_map(|c| tree.get(c))
        .filter(|c| c.kind == VNodeKind::Bone)
        .map(|c| vec_len(c.editbone_trans))
        .filter(|l| *l > MIN_BONE_LENGTH).collect();
    if let Some(min) = child_lens.iter().copied().reduce(f64::min) {
        return min;
    }
    if let Some(parent) = node.parent.as_ref().and_then(|p| tree.get(p)) {
        if parent.kind == VNodeKind::Bone { return parent.bone_length; }
    }
    let own = vec_len(node.editbone_trans);
    if own > MIN_BONE_LENGTH { own } else { 1.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoneHeuristic { Blender, Temperance, Fortune, Other }
pub fn pick_bone_rotation(tree: &VNodeTree, bone_id: &str,
                          parent_rot: Option<Quat>, heuristic: BoneHeuristic,
                          debug_no_convert: bool) -> Option<Quat> {
    if debug_no_convert { return None; }
    match heuristic {
        BoneHeuristic::Blender => {
            let h = std::f64::consts::FRAC_1_SQRT_2;
            Some([h, h, 0.0, 0.0])
        }
        BoneHeuristic::Temperance | BoneHeuristic::Fortune =>
            temperance(tree, bone_id, parent_rot, heuristic == BoneHeuristic::Temperance),
        BoneHeuristic::Other => None,
    }
}

/// Aim the bone tip (+Y) at the centroid of bone children; TEMPERANCE
/// snaps to a signed permutation (caller-supplied snap), FORTUNE does
/// not. Falls back to the parent rotation.
pub fn temperance(tree: &VNodeTree, bone_id: &str, parent_rot: Option<Quat>,
                  snap: bool) -> Option<Quat> {
    let node = tree.get(bone_id)?;
    let child_locs: Vec<Vec3> = node.children.iter()
        .filter_map(|c| tree.get(c))
        .filter(|c| c.kind == VNodeKind::Bone)
        .map(|c| c.editbone_trans)
        .filter(|l| vec_len(*l) > MIN_BONE_LENGTH).collect();
    if child_locs.is_empty() { return parent_rot; }
    let centroid = child_locs.iter().fold([0.0; 3], |acc, l| {
        [acc[0] + l[0], acc[1] + l[1], acc[2] + l[2]]
    });
    let rot = rotation_difference([0.0, 1.0, 0.0], centroid);
    Some(if snap { nearby_signed_perm_quat(rot) } else { rot })
}

pub fn rotation_difference(from: Vec3, to: Vec3) -> Quat {
    let (a, b) = (normalize(from), normalize(to));
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    if dot < -0.999999 {
        // Opposite vectors: 180 degrees about any perpendicular axis.
        let axis = if a[0].abs() < 0.9 { [0.0, -a[2], a[1]] } else { [-a[1], a[0], 0.0] };
        let axis = normalize(axis);
        return [0.0, axis[0], axis[1], axis[2]];
    }
    let cross = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2],
                 a[0] * b[1] - a[1] * b[0]];
    let q = [1.0 + dot, cross[0], cross[1], cross[2]];
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    q.map(|c| c / n)
}
fn normalize(v: Vec3) -> Vec3 {
    let l = vec_len(v);
    if l == 0.0 { v } else { v.map(|c| c / l) }
}
/// Snap a rotation to the nearest signed axis permutation by rounding
/// its matrix entries to -1/0/1 (adequate for the temperance use).
pub fn nearby_signed_perm_quat(q: Quat) -> Quat {
    let m = loc_rot_mat([0.0; 3], q);
    let mut snapped = [[0.0; 3]; 3];
    for i in 0..3 {
        let mut best = 0usize;
        for j in 1..3 { if m[i][j].abs() > m[i][best].abs() { best = j; } }
        snapped[i][best] = m[i][best].signum();
    }
    mat3_to_quat(snapped)
}
fn mat3_to_quat(m: [[f64; 3]; 3]) -> Quat {
    let trace = m[0][0] + m[1][1] + m[2][2];
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s / 4.0, (m[2][1] - m[1][2]) / s, (m[0][2] - m[2][0]) / s,
         (m[1][0] - m[0][1]) / s]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).sqrt() * 2.0;
        [(m[2][1] - m[1][2]) / s, s / 4.0, (m[0][1] + m[1][0]) / s,
         (m[0][2] + m[2][0]) / s]
    } else if m[1][1] > m[2][2] {
        let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).sqrt() * 2.0;
        [(m[0][2] - m[2][0]) / s, (m[0][1] + m[1][0]) / s, s / 4.0,
         (m[1][2] + m[2][1]) / s]
    } else {
        let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).sqrt() * 2.0;
        [(m[1][0] - m[0][1]) / s, (m[0][2] + m[2][0]) / s,
         (m[1][2] + m[2][1]) / s, s / 4.0]
    }
}

pub fn rotate_edit_bone(tree: &mut VNodeTree, bone_id: &str, rot: Quat) {
    let children = match tree.get_mut(bone_id) {
        Some(node) => {
            node.editbone_rot = quat_mul(node.editbone_rot, rot);
            node.children.clone()
        }
        None => return,
    };
    let inv = quat_conjugate(rot);
    for child in children {
        if let Some(node) = tree.get_mut(&child) {
            if node.kind == VNodeKind::Bone {
                node.editbone_trans = quat_rotate(inv, node.editbone_trans);
                node.editbone_rot = quat_mul(inv, node.editbone_rot);
            }
        }
    }
    local_rotation(tree, bone_id, rot);
}

pub fn prettify_bones(tree: &mut VNodeTree, heuristic: BoneHeuristic,
                      debug_no_convert: bool) {
    fn visit(tree: &mut VNodeTree, id: &str, parent_rot: Option<Quat>,
             heuristic: BoneHeuristic, debug: bool) {
        let (kind, children) = match tree.get(id) {
            Some(n) => (n.kind, n.children.clone()),
            None => return,
        };
        let mut rot = None;
        if kind == VNodeKind::Bone {
            let length = pick_bone_length(tree, id);
            if let Some(node) = tree.get_mut(id) { node.bone_length = length; }
            rot = pick_bone_rotation(tree, id, parent_rot, heuristic, debug);
            if let Some(r) = rot { rotate_edit_bone(tree, id, r); }
        }
        for child in children { visit(tree, &child, rot, heuristic, debug); }
    }
    visit(tree, ROOT_ID, None, heuristic, debug_no_convert);
}

/// Bind/editbone matrices in armature space, depth-first from root.
pub fn calc_bone_matrices(tree: &mut VNodeTree) {
    fn visit(tree: &mut VNodeTree, id: &str) {
        let (kind, children, parent) = match tree.get(id) {
            Some(n) => (n.kind, n.children.clone(), n.parent.clone()),
            None => return,
        };
        if kind == VNodeKind::Bone {
            let (parent_bind, parent_edit) = parent.as_ref()
                .and_then(|p| tree.get(p))
                .filter(|p| p.kind == VNodeKind::Bone)
                .map(|p| (p.bind_arma_mat, p.editbone_arma_mat))
                .unwrap_or((identity_mat(), identity_mat()));
            if let Some(node) = tree.get_mut(id) {
                node.bind_arma_mat = mat_mul(parent_bind,
                    loc_rot_mat(node.bind_trans, node.bind_rot));
                node.editbone_arma_mat = mat_mul(parent_edit,
                    loc_rot_mat(node.editbone_trans, node.editbone_rot));
            }
        }
        for child in children { visit(tree, &child); }
    }
    visit(tree, ROOT_ID);
}

/// GPU instancing instance ids and defaults.
pub fn instance_id(node_idx: usize, inst: usize) -> String {
    format!("{node_idx}.{inst}")
}
pub fn instance_count(trans: Option<usize>, rot: Option<usize>,
                      scale: Option<usize>) -> Option<usize> {
    // First available attribute decides; empty means no instances.
    trans.or(rot).or(scale).filter(|n| *n > 0)
}

/// Scene assignment with inherited invisibility, depth-first.
pub fn add_nodes_to_scene(tree: &mut VNodeTree, scene_idx: usize,
                          roots: &[String]) {
    fn visit(tree: &mut VNodeTree, id: &str, scene_idx: usize, visibility: bool) {
        let (children, own_visibility) = match tree.get_mut(id) {
            Some(node) => {
                node.scenes.push(scene_idx);
                if !visibility { node.visibility = false; }
                (node.children.clone(), node.visibility)
            }
            None => return,
        };
        for child in children { visit(tree, &child, scene_idx, own_visibility); }
    }
    for root in roots {
        let visibility = tree.get(root).map(|n| n.visibility).unwrap_or(true);
        visit(tree, root, scene_idx, visibility);
    }
}

/// Pass order of compute_vnodes.
pub const COMPUTE_PASSES: &[&str] = &[
    "init_vnodes", "mark_bones_and_armas", "move_skinned_meshes",
    "fixup_multitype_nodes", "correct_cameras_and_lights",
    "pick_bind_pose", "prettify_bones", "calc_bone_matrices",
];

#[cfg(test)]
mod tests {
    use super::*;
    fn tree_with(ids: &[(&str, Option<&str>)]) -> VNodeTree {
        let mut tree = VNodeTree::new();
        for (id, parent) in ids {
            let mut node = VNode::default();
            node.parent = parent.map(|p| p.to_string());
            tree.insert(id.to_string(), node);
        }
        for (id, parent) in ids {
            if let Some(p) = parent {
                tree.get_mut(*p).unwrap().children.push(id.to_string());
            }
        }
        tree
    }
    #[test]
    fn ancestor_and_path() {
        let tree = tree_with(&[("root", None), ("a", Some("root")),
                               ("b", Some("a")), ("c", Some("a"))]);
        assert_eq!(path_from_root(&tree, "b"), vec!["root", "a", "b"]);
        assert_eq!(deepest_common_ancestor(&tree, &["b".into(), "c".into()]),
                   Some("a".into()));
    }
    #[test]
    fn local_rotation_cancels_for_children() {
        let mut tree = tree_with(&[("root", None), ("a", Some("root")),
                                   ("b", Some("a"))]);
        let h = std::f64::consts::FRAC_1_SQRT_2;
        local_rotation(&mut tree, "a", [h, h, 0.0, 0.0]);
        // Child world rotation unchanged: after * (parent before) = identity
        // in the composed sense checked via trs of b with base identity.
        let b = &tree["b"];
        let composed = quat_mul(b.rotation_after, tree["a"].rotation_before);
        assert!((composed[0] - 1.0).abs() < 1e-12);
    }
    #[test]
    fn bone_length_heuristic() {
        let mut tree = tree_with(&[("root", None), ("a", Some("root")),
                                   ("b", Some("a"))]);
        tree.get_mut("a").unwrap().kind = VNodeKind::Bone;
        tree.get_mut("b").unwrap().kind = VNodeKind::Bone;
        tree.get_mut("b").unwrap().editbone_trans = [0.0, 2.0, 0.0];
        assert_eq!(pick_bone_length(&tree, "a"), 2.0);
        assert_eq!(pick_bone_length(&tree, "b"), 0.0); // parent length unset
    }
}
