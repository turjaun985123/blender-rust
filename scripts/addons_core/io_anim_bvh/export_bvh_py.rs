//! BVH exporter core: hierarchy serialization (roots, dummy root, channel
//! selection, end sites), decorated-bone rest/pose matrix conversion and
//! motion-row generation over plain armature stand-ins.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::collections::BTreeMap;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_anim_bvh/export_bvh.py";
pub const ORIGINAL_LINES: u32 = 298;
pub const STATUS: &str = "written-partial: bpy armature/pose-bone access and scene frame_set are caller responsibilities; mathutils Euler compatibility is approximated by nearest-equivalent-angle selection";

pub type Vec3 = [f64; 3];
pub type Mat4 = [[f64; 4]; 4];
pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 { for j in 0..4 { for k in 0..4 { out[i][j] += a[i][k] * b[k][j]; } } }
    out
}
pub fn mat_translation(t: Vec3) -> Mat4 {
    let mut m = IDENTITY;
    m[0][3] = t[0]; m[1][3] = t[1]; m[2][3] = t[2];
    m
}
pub fn mat_to_translation(m: &Mat4) -> Vec3 { [m[0][3], m[1][3], m[2][3]] }
/// General 4x4 inverse (Gauss-Jordan); identity on singular input.
pub fn mat_inverted(m: &Mat4) -> Mat4 {
    let mut a = [[0.0; 8]; 4];
    for i in 0..4 { for j in 0..4 { a[i][j] = m[i][j]; } a[i][4 + i] = 1.0; }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap());
        let Some(pivot) = pivot.filter(|&p| a[p][col].abs() > 1e-12) else { return IDENTITY };
        a.swap(col, pivot);
        let d = a[col][col];
        for j in 0..8 { a[col][j] /= d; }
        for row in 0..4 {
            if row != col {
                let f = a[row][col];
                for j in 0..8 { let v = a[col][j] * f; a[row][j] -= v; }
            }
        }
    }
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 { for j in 0..4 { out[i][j] = a[i][4 + j]; } }
    out
}

fn axis_index(c: char) -> usize { match c { 'X' => 0, 'Y' => 1, _ => 2 } }
/// Extract Euler angles (stored XYZ) from a rotation matrix for the
/// given order string, choosing the equivalent solution nearest to
/// `prev` (the original's `to_euler(order, prev_euler)` compatibility).
pub fn mat_to_euler(m: &Mat4, order: &str, prev: Vec3) -> Vec3 {
    let chars: Vec<char> = order.chars().collect();
    if chars.len() != 3 { return [0.0; 3]; }
    let (i, j, k) = (axis_index(chars[0]), axis_index(chars[1]), axis_index(chars[2]));
    // Permutation parity of (i, j, k).
    let inversions = [(i, j), (i, k), (j, k)].iter().filter(|(a, b)| a > b).count();
    let s = if inversions % 2 == 0 { 1.0 } else { -1.0 };
    let b = (s * m[i][k]).clamp(-1.0, 1.0).asin();
    let a = (-s * m[j][k]).atan2(m[k][k]);
    let c = (-s * m[i][j]).atan2(m[i][i]);
    let mut cand = [0.0; 3];
    cand[i] = a; cand[j] = b; cand[k] = c;
    // Alternative equivalent solution.
    let mut alt = [0.0; 3];
    alt[i] = a + std::f64::consts::PI;
    alt[j] = std::f64::consts::PI - b;
    alt[k] = c + std::f64::consts::PI;
    let near = |mut e: Vec3| -> Vec3 {
        for axis in 0..3 {
            while e[axis] - prev[axis] > std::f64::consts::PI { e[axis] -= 2.0 * std::f64::consts::PI; }
            while e[axis] - prev[axis] < -std::f64::consts::PI { e[axis] += 2.0 * std::f64::consts::PI; }
        }
        e
    };
    let cand = near(cand);
    let alt = near(alt);
    let dist = |e: Vec3| (0..3).map(|x| (e[x] - prev[x]).powi(2)).sum::<f64>();
    if dist(alt) < dist(cand) { alt } else { cand }
}

/// `ensure_rot_order`: anything that is not a permutation of XYZ
/// (quaternion/axis-angle modes) falls back to "XYZ".
pub fn ensure_rot_order(rot_order_str: &str) -> String {
    let mut chars: Vec<char> = rot_order_str.chars().collect();
    chars.sort_unstable();
    if chars == vec!['X', 'Y', 'Z'] { rot_order_str.to_string() } else { "XYZ".to_string() }
}
pub fn eul_order_lookup(order: &str) -> [usize; 3] {
    match order {
        "XYZ" => [0, 1, 2], "XZY" => [0, 2, 1], "YXZ" => [1, 0, 2],
        "YZX" => [1, 2, 0], "ZXY" => [2, 0, 1], "ZYX" => [2, 1, 0],
        _ => [0, 1, 2],
    }
}

/// Stand-in for one armature bone + pose bone pair.
#[derive(Clone, Debug)]
pub struct BoneInput {
    pub name: String,
    pub parent: Option<String>,
    pub head_local: Vec3,
    pub tail_local: Vec3,
    /// Rest head in bone-local terms (`rest_bone.head` in the original,
    /// used for root motion translation).
    pub head: Vec3,
    pub use_connect: bool,
    pub rotation_mode: String,
    pub rest_arm_mat: Mat4,   // matrix_local
    pub rest_local_mat: Mat4, // bone.matrix
}
#[derive(Clone, Debug)]
pub struct ExportOptions {
    pub frame_start: i32, pub frame_end: i32, pub global_scale: f64,
    pub rotate_mode: String, pub root_transform_only: bool,
    pub sort_children_by_names: bool,
    /// Scene frame rate already divided by fps_base.
    pub fps: f64,
}
impl Default for ExportOptions {
    fn default() -> Self {
        Self { frame_start: 0, frame_end: 0, global_scale: 1.0,
               rotate_mode: "NATIVE".into(), root_transform_only: false,
               sort_children_by_names: false, fps: 24.0 }
    }
}

/// Children map preserving bone creation order (or sorted by name).
pub fn children_map(bones: &[BoneInput], sort: bool) -> BTreeMap<Option<String>, Vec<String>> {
    let mut children: BTreeMap<Option<String>, Vec<String>> = BTreeMap::new();
    children.insert(None, Vec::new());
    for b in bones { children.insert(Some(b.name.clone()), Vec::new()); }
    for b in bones { children.get_mut(&b.parent).unwrap().push(b.name.clone()); }
    if sort { for v in children.values_mut() { v.sort(); } }
    children
}

/// Dummy root key `__N` guaranteed unused by any bone.
pub fn dummy_root_name(children: &BTreeMap<Option<String>, Vec<String>>) -> String {
    let mut i = 0;
    loop {
        let key = format!("__{i}");
        if !children.contains_key(&Some(key.clone())) { return key; }
        i += 1;
    }
}

struct DecoratedBone {
    name: String,
    parent: Option<usize>,
    rest_arm_mat: Mat4,
    rest_arm_imat: Mat4,
    #[allow(dead_code)]
    rest_local_mat: Mat4,
    #[allow(dead_code)]
    rest_local_imat: Mat4,
    prev_euler: Vec3,
    skip_position: bool,
    rot_order: [usize; 3],
    rot_order_str_reverse: String,
}
impl DecoratedBone {
    fn repr(&self, parent_name: Option<&str>) -> String {
        match parent_name {
            Some(p) => format!("[\"{}\" child on \"{}\"]\n", self.name, p),
            None => format!("[\"{}\" root bone]\n", self.name),
        }
    }
}

/// `write_armature` as text generation. `pose_mats[frame][bone_index]`
/// supplies each pose bone matrix per exported frame, in `bones` order;
/// frames beyond the supplied rows reuse the last row.
pub fn write_armature(bones: &[BoneInput], pose_mats: &[Vec<Mat4>], opts: &ExportOptions) -> String {
    let by_name: BTreeMap<&str, usize> = bones.iter().enumerate().map(|(i, b)| (b.name.as_str(), i)).collect();
    let children = children_map(bones, opts.sort_children_by_names);
    let mut out = String::from("HIERARCHY\n");
    let mut serialized: Vec<String> = Vec::new();
    let mut node_locations: BTreeMap<String, Vec3> = BTreeMap::new();

    fn write_node(name: &str, indent: usize, bones: &[BoneInput],
                  by_name: &BTreeMap<&str, usize>,
                  children: &BTreeMap<Option<String>, Vec<String>>,
                  opts: &ExportOptions, out: &mut String,
                  serialized: &mut Vec<String>,
                  node_locations: &mut BTreeMap<String, Vec3>) {
        let bone = &bones[by_name[name]];
        let indent_str = "\t".repeat(indent);
        let mut loc = bone.head_local;
        node_locations.insert(name.to_string(), loc);
        let rot_order_str = if opts.rotate_mode == "NATIVE" {
            ensure_rot_order(&bone.rotation_mode)
        } else { opts.rotate_mode.clone() };
        if let Some(parent) = &bone.parent {
            let p = node_locations[parent.as_str()];
            loc = [loc[0] - p[0], loc[1] - p[1], loc[2] - p[2]];
        }
        if indent > 0 {
            out.push_str(&format!("{indent_str}JOINT {name}\n"));
        } else {
            out.push_str(&format!("{indent_str}ROOT {name}\n"));
        }
        out.push_str(&format!("{indent_str}{{\n"));
        out.push_str(&format!("{indent_str}\tOFFSET {:.6} {:.6} {:.6}\n",
            loc[0] * opts.global_scale, loc[1] * opts.global_scale, loc[2] * opts.global_scale));
        let r: Vec<char> = rot_order_str.chars().collect();
        if (bone.use_connect || opts.root_transform_only) && bone.parent.is_some() {
            out.push_str(&format!("{indent_str}\tCHANNELS 3 {}rotation {}rotation {}rotation\n", r[0], r[1], r[2]));
        } else {
            out.push_str(&format!(
                "{indent_str}\tCHANNELS 6 Xposition Yposition Zposition {}rotation {}rotation {}rotation\n",
                r[0], r[1], r[2]));
        }
        let my_children = &children[&Some(name.to_string())];
        if !my_children.is_empty() {
            for child in my_children.clone() {
                serialized.push(child.clone());
                write_node(&child, indent + 1, bones, by_name, children, opts, out, serialized, node_locations);
            }
        } else {
            out.push_str(&format!("{indent_str}\tEnd Site\n{indent_str}\t{{\n"));
            let base = node_locations[name];
            let end = [bone.tail_local[0] - base[0], bone.tail_local[1] - base[1], bone.tail_local[2] - base[2]];
            out.push_str(&format!("{indent_str}\t\tOFFSET {:.6} {:.6} {:.6}\n",
                end[0] * opts.global_scale, end[1] * opts.global_scale, end[2] * opts.global_scale));
            out.push_str(&format!("{indent_str}\t}}\n"));
        }
        out.push_str(&format!("{indent_str}}}\n"));
    }

    let roots = children[&None].clone();
    if roots.len() == 1 {
        serialized.push(roots[0].clone());
        write_node(&roots[0], 0, bones, &by_name, &children, opts, &mut out, &mut serialized, &mut node_locations);
    } else {
        let key = dummy_root_name(&children);
        out.push_str(&format!("ROOT {key}\n{{\n\tOFFSET 0.0 0.0 0.0\n\tCHANNELS 0\n"));
        for child in &roots {
            serialized.push(child.clone());
            write_node(child, 1, bones, &by_name, &children, opts, &mut out, &mut serialized, &mut node_locations);
        }
        out.push_str("}\n");
    }

    // Decorated bones in serialized order.
    let mut decorated: Vec<DecoratedBone> = serialized.iter().map(|name| {
        let bone = &bones[by_name[name.as_str()]];
        let rot_order_str = if opts.rotate_mode == "NATIVE" {
            ensure_rot_order(&bone.rotation_mode)
        } else { opts.rotate_mode.clone() };
        DecoratedBone {
            name: name.clone(), parent: None,
            rest_arm_mat: bone.rest_arm_mat,
            rest_arm_imat: mat_inverted(&bone.rest_arm_mat),
            rest_local_mat: bone.rest_local_mat,
            rest_local_imat: mat_inverted(&bone.rest_local_mat),
            prev_euler: [0.0; 3],
            skip_position: (bone.use_connect || opts.root_transform_only) && bone.parent.is_some(),
            rot_order: eul_order_lookup(&rot_order_str),
            rot_order_str_reverse: rot_order_str.chars().rev().collect(),
        }
    }).collect();
    let dec_index: BTreeMap<String, usize> = decorated.iter().enumerate()
        .map(|(i, d)| (d.name.clone(), i)).collect();
    for i in 0..decorated.len() {
        let bone = &bones[by_name[decorated[i].name.as_str()]];
        if let Some(parent) = &bone.parent {
            decorated[i].parent = dec_index.get(parent).copied();
        }
        let _ = decorated[i].repr(bone.parent.as_deref());
    }

    out.push_str("MOTION\n");
    out.push_str(&format!("Frames: {}\n", opts.frame_end - opts.frame_start + 1));
    out.push_str(&format!("Frame Time: {:.6}\n", 1.0 / opts.fps));

    for frame in opts.frame_start..=opts.frame_end {
        let frame_row = if pose_mats.is_empty() { None } else {
            let idx = ((frame - opts.frame_start).max(0) as usize).min(pose_mats.len() - 1);
            Some(&pose_mats[idx])
        };
        let pose_of = |name: &str| -> Mat4 {
            match frame_row {
                Some(row) => row.get(by_name[name]).copied().unwrap_or(IDENTITY),
                None => IDENTITY,
            }
        };
        for di in 0..decorated.len() {
            let (name, parent, rest_arm_imat, rot_order, rev, prev, skip) = {
                let d = &decorated[di];
                (d.name.clone(), d.parent, d.rest_arm_imat, d.rot_order,
                 d.rot_order_str_reverse.clone(), d.prev_euler, d.skip_position)
            };
            let bone = &bones[by_name[name.as_str()]];
            let pose_mat = pose_of(&name);
            let trans = mat_translation(bone.head_local);
            let itrans = mat_translation([-bone.head_local[0], -bone.head_local[1], -bone.head_local[2]]);
            let (mat_final, loc) = if let Some(pi) = parent {
                let parent_bone = &bones[by_name[decorated[pi].name.as_str()]];
                let parent_pose_imat = mat_inverted(&pose_of(&decorated[pi].name));
                let m = mat_mul(&mat_mul(&mat_mul(&decorated[pi].rest_arm_mat, &parent_pose_imat), &pose_mat), &rest_arm_imat);
                let m = mat_mul(&mat_mul(&itrans, &m), &trans);
                let t = mat_to_translation(&m);
                let loc = [t[0] + bone.head_local[0] - parent_bone.head_local[0],
                           t[1] + bone.head_local[1] - parent_bone.head_local[1],
                           t[2] + bone.head_local[2] - parent_bone.head_local[2]];
                (m, loc)
            } else {
                let m = mat_mul(&pose_mat, &rest_arm_imat);
                let m = mat_mul(&mat_mul(&itrans, &m), &trans);
                let t = mat_to_translation(&m);
                (m, [t[0] + bone.head[0], t[1] + bone.head[1], t[2] + bone.head[2]])
            };
            let rot = mat_to_euler(&mat_final, &rev, prev);
            if !skip {
                out.push_str(&format!("{:.6} {:.6} {:.6} ",
                    loc[0] * opts.global_scale, loc[1] * opts.global_scale, loc[2] * opts.global_scale));
            }
            out.push_str(&format!("{:.6} {:.6} {:.6} ",
                rot[rot_order[0]].to_degrees(), rot[rot_order[1]].to_degrees(), rot[rot_order[2]].to_degrees()));
            decorated[di].prev_euler = rot;
        }
        out.push('\n');
    }
    out
}

/// `save`: write the generated text to `filepath`, returning FINISHED.
pub fn save(bones: &[BoneInput], pose_mats: &[Vec<Mat4>], opts: &ExportOptions,
            filepath: &str) -> Result<&'static str, String> {
    let text = write_armature(bones, pose_mats, opts);
    std::fs::write(filepath, text).map_err(|e| e.to_string())?;
    Ok("FINISHED")
}
pub fn exported_message(filepath: &str, frame_start: i32, frame_end: i32) -> String {
    format!("BVH Exported: {} frames:{}\n", filepath, frame_end - frame_start + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bone(name: &str, parent: Option<&str>, head: Vec3, tail: Vec3) -> BoneInput {
        BoneInput { name: name.into(), parent: parent.map(|s| s.into()),
            head_local: head, tail_local: tail, head, use_connect: false,
            rotation_mode: "XYZ".into(),
            rest_arm_mat: mat_translation(head), rest_local_mat: IDENTITY }
    }
    #[test]
    fn writes_hierarchy_and_motion() {
        let bones = vec![
            bone("Hips", None, [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            bone("Spine", Some("Hips"), [0.0, 1.0, 0.0], [0.0, 2.0, 0.0]),
        ];
        let opts = ExportOptions { frame_start: 1, frame_end: 2, fps: 30.0, ..Default::default() };
        let text = write_armature(&bones, &[], &opts);
        assert!(text.starts_with("HIERARCHY\nROOT Hips\n"));
        assert!(text.contains("\tJOINT Spine\n"));
        assert!(text.contains("End Site"));
        assert!(text.contains("MOTION\nFrames: 2\nFrame Time: 0.033333\n"));
        assert_eq!(text.lines().filter(|l| l.contains("0.000000")).count() > 2, true);
    }
    #[test]
    fn dummy_root_for_multiple_roots() {
        let bones = vec![
            bone("A", None, [0.0; 3], [0.0, 1.0, 0.0]),
            bone("__0", None, [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]),
        ];
        let text = write_armature(&bones, &[], &ExportOptions::default());
        assert!(text.contains("ROOT __1\n"));
        assert!(text.contains("CHANNELS 0"));
    }
    #[test]
    fn rot_order_fallback() {
        assert_eq!(ensure_rot_order("QUATERNION"), "XYZ");
        assert_eq!(ensure_rot_order("ZYX"), "ZYX");
    }
}
