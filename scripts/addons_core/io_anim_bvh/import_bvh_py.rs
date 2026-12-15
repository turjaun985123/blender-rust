//! BVH importer core: hierarchy/motion parsing into nodes with channel
//! maps and per-frame animation, tail inference, and the object/armature
//! keyframe planning (location/rotation conversion, time axis, scene
//! FPS/duration updates) over plain stand-ins.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::collections::BTreeMap;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_anim_bvh/import_bvh.py";
pub const ORIGINAL_LINES: u32 = 798;
pub const STATUS: &str = "written-partial: bpy object/armature/action creation, edit-bone handling, mathutils matrices and scene mutation are caller responsibilities; parsing and keyframe math are logic here";

pub type Vec3 = [f64; 3];
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f64) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn length(a: Vec3) -> f64 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }

/// Euler order lookup keyed by rotation-channel axis order; the
/// all-None entry is the dummy for channel-less nodes.
pub fn rot_order_str(rot_order: [Option<usize>; 3]) -> &'static str {
    match rot_order {
        [Some(0), Some(1), Some(2)] => "XYZ",
        [Some(0), Some(2), Some(1)] => "XZY",
        [Some(1), Some(0), Some(2)] => "YXZ",
        [Some(1), Some(2), Some(0)] => "YZX",
        [Some(2), Some(0), Some(1)] => "ZXY",
        [Some(2), Some(1), Some(0)] => "ZYX",
        _ => "XYZ",
    }
}

#[derive(Clone, Debug)]
pub struct BvhNode {
    pub name: String,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub rest_head_world: Vec3,
    pub rest_head_local: Vec3,
    pub rest_tail_world: Option<Vec3>,
    pub rest_tail_local: Option<Vec3>,
    /// 6 channel indices into a motion row (loc xyz, rot xyz); -1 unused.
    pub channels: [i32; 6],
    pub rot_order: [Option<usize>; 3],
    pub rot_order_str: &'static str,
    /// Per frame (lx, ly, lz, rx, ry, rz); rotations in radians, XYZ
    /// storage order. Frame 0 is the zero rest frame prepended by the
    /// original.
    pub anim_data: Vec<[f64; 6]>,
    pub has_loc: bool,
    pub has_rot: bool,
    pub index: usize,
}
impl BvhNode {
    pub fn repr(&self) -> String {
        // The original prints rest_head_world twice (head and "tail").
        format!("BVH name: '{}', rest_loc:({:.3},{:.3},{:.3}), rest_tail:({:.3},{:.3},{:.3})",
            self.name,
            self.rest_head_world[0], self.rest_head_world[1], self.rest_head_world[2],
            self.rest_head_world[0], self.rest_head_world[1], self.rest_head_world[2])
    }
}

#[derive(Clone, Debug, Default)]
pub struct BvhData {
    pub nodes: Vec<BvhNode>,
    pub by_name: BTreeMap<String, usize>,
    pub frame_time: Option<f64>,
    pub frame_count: Option<i64>,
}
impl BvhData {
    /// `sorted_nodes`: nodes ordered by file index.
    pub fn sorted_nodes(&self) -> Vec<usize> {
        let mut idx: Vec<usize> = (0..self.nodes.len()).collect();
        idx.sort_by_key(|&i| self.nodes[i].index);
        idx
    }
}

fn parse_f64(s: &str) -> Result<f64, String> {
    s.parse::<f64>().map_err(|_| format!("invalid float {s:?}"))
}

/// `read_bvh` over file text. `rotate_mode` is accepted for signature
/// parity; the original parser does not use it while reading.
pub fn read_bvh(text: &str, _rotate_mode: &str, global_scale: f64) -> Result<BvhData, String> {
    // Non-standard carriage returns: a single line is split on '\r'.
    let raw_lines: Vec<String> = if text.lines().count() <= 1 && text.contains('\r') {
        text.split('\r').map(|s| s.to_string()).collect()
    } else {
        text.lines().map(|s| s.to_string()).collect()
    };
    let mut file_lines: Vec<Vec<String>> = raw_lines.iter()
        .map(|l| l.split_whitespace().map(|s| s.to_string()).collect::<Vec<_>>())
        .filter(|l| !l.is_empty()).collect();
    if file_lines.is_empty() || file_lines[0][0].to_lowercase() != "hierarchy" {
        return Err("This is not a BVH file".to_string());
    }

    let mut data = BvhData::default();
    // Stack of open nodes; None entries mirror the original's sentinels
    // (root parent and End Site placeholders).
    let mut serial: Vec<Option<usize>> = vec![None];
    let mut channel_index: i32 = -1;
    let mut line_idx = 0usize;
    let mut motion_start: Option<usize> = None;

    while line_idx + 1 < file_lines.len() {
        let head = file_lines[line_idx][0].to_lowercase();
        if head == "root" || head == "joint" {
            if file_lines[line_idx].len() > 2 {
                let joined = file_lines[line_idx][1..].join("_");
                file_lines[line_idx] = vec![file_lines[line_idx][0].clone(), joined];
            }
            let mut name = file_lines[line_idx][1].clone();
            if data.by_name.contains_key(&name) {
                let orig = name.clone();
                let mut n = 1;
                loop {
                    name = format!("{orig}.{n:03}");
                    if !data.by_name.contains_key(&name) { break; }
                    n += 1;
                }
            }
            line_idx += 2; // OFFSET line
            let off = &file_lines[line_idx];
            let rest_head_local = scale([parse_f64(&off[1])?, parse_f64(&off[2])?, parse_f64(&off[3])?], global_scale);
            line_idx += 1; // CHANNELS line
            let mut my_channel = [-1i32; 6];
            let mut my_rot_order: [Option<usize>; 3] = [None; 3];
            let mut rot_count = 0;
            for channel in file_lines[line_idx][2..].to_vec() {
                channel_index += 1;
                match channel.to_lowercase().as_str() {
                    "xposition" => my_channel[0] = channel_index,
                    "yposition" => my_channel[1] = channel_index,
                    "zposition" => my_channel[2] = channel_index,
                    "xrotation" => { my_channel[3] = channel_index; my_rot_order[rot_count] = Some(0); rot_count += 1; }
                    "yrotation" => { my_channel[4] = channel_index; my_rot_order[rot_count] = Some(1); rot_count += 1; }
                    "zrotation" => { my_channel[5] = channel_index; my_rot_order[rot_count] = Some(2); rot_count += 1; }
                    _ => {}
                }
            }
            let parent = *serial.last().unwrap();
            let rest_head_world = match parent {
                None => rest_head_local,
                Some(p) => add(data.nodes[p].rest_head_world, rest_head_local),
            };
            let index = data.nodes.len();
            let node = BvhNode {
                name: name.clone(), parent, children: Vec::new(),
                rest_head_world, rest_head_local,
                rest_tail_world: None, rest_tail_local: None,
                channels: my_channel, rot_order: my_rot_order,
                rot_order_str: rot_order_str(my_rot_order),
                anim_data: vec![[0.0; 6]],
                has_loc: my_channel[0] != -1 || my_channel[1] != -1 || my_channel[2] != -1,
                has_rot: my_channel[3] != -1 || my_channel[4] != -1 || my_channel[5] != -1,
                index,
            };
            data.by_name.insert(name, index);
            data.nodes.push(node);
            serial.push(Some(index));
        }
        if file_lines[line_idx].len() >= 2
            && file_lines[line_idx][0].to_lowercase() == "end"
            && file_lines[line_idx][1].to_lowercase() == "site" {
            line_idx += 2;
            let off = &file_lines[line_idx];
            let rest_tail = scale([parse_f64(&off[1])?, parse_f64(&off[2])?, parse_f64(&off[3])?], global_scale);
            if let Some(Some(top)) = serial.last() {
                let top = *top;
                data.nodes[top].rest_tail_world = Some(add(data.nodes[top].rest_head_world, rest_tail));
                data.nodes[top].rest_tail_local = Some(add(data.nodes[top].rest_head_local, rest_tail));
            }
            serial.push(None);
        }
        if file_lines[line_idx].len() == 1 && file_lines[line_idx][0] == "}" {
            serial.pop();
        }
        if file_lines[line_idx].len() == 1 && file_lines[line_idx][0].to_lowercase() == "motion" {
            line_idx += 1;
            if file_lines[line_idx].len() == 2 && file_lines[line_idx][0].to_lowercase() == "frames:" {
                data.frame_count = file_lines[line_idx][1].parse::<i64>().ok();
            }
            line_idx += 1;
            if file_lines[line_idx].len() == 3
                && file_lines[line_idx][0].to_lowercase() == "frame"
                && file_lines[line_idx][1].to_lowercase() == "time:" {
                data.frame_time = file_lines[line_idx][2].parse::<f64>().ok();
            }
            line_idx += 1;
            motion_start = Some(line_idx);
            break;
        }
        line_idx += 1;
    }

    // Motion rows.
    if let Some(start) = motion_start {
        let order = data.sorted_nodes();
        for line in &file_lines[start..] {
            for &ni in &order {
                let ch = data.nodes[ni].channels;
                let get = |i: i32| -> Result<f64, String> {
                    // Unused rotation channels read the appended zero in
                    // the original; here a -1 index yields 0 directly.
                    if i < 0 { Ok(0.0) } else { parse_f64(&line[i as usize]) }
                };
                let (mut lx, mut ly, mut lz) = (0.0, 0.0, 0.0);
                if ch[0] != -1 { lx = global_scale * get(ch[0])?; }
                if ch[1] != -1 { ly = global_scale * get(ch[1])?; }
                if ch[2] != -1 { lz = global_scale * get(ch[2])?; }
                let (mut rx, mut ry, mut rz) = (0.0, 0.0, 0.0);
                if ch[3] != -1 || ch[4] != -1 || ch[5] != -1 {
                    rx = get(ch[3])?.to_radians();
                    ry = get(ch[4])?.to_radians();
                    rz = get(ch[5])?.to_radians();
                }
                data.nodes[ni].anim_data.push([lx, ly, lz, rx, ry, rz]);
            }
        }
    }

    // Children lists.
    for i in 0..data.nodes.len() {
        if let Some(p) = data.nodes[i].parent { data.nodes[p].children.push(i); }
    }
    // Tail inference + zero-length fix.
    for i in 0..data.nodes.len() {
        if data.nodes[i].rest_tail_world.is_none() {
            let children = data.nodes[i].children.clone();
            if children.is_empty() {
                data.nodes[i].rest_tail_world = Some(data.nodes[i].rest_head_world);
                data.nodes[i].rest_tail_local = Some(data.nodes[i].rest_head_local);
            } else if children.len() == 1 {
                let c = children[0];
                data.nodes[i].rest_tail_world = Some(data.nodes[c].rest_head_world);
                data.nodes[i].rest_tail_local =
                    Some(add(data.nodes[i].rest_head_local, data.nodes[c].rest_head_local));
            } else {
                let mut tw = [0.0; 3];
                let mut tl = [0.0; 3];
                for c in &children {
                    tw = add(tw, data.nodes[*c].rest_head_world);
                    tl = add(tl, data.nodes[*c].rest_head_local);
                }
                let inv = 1.0 / children.len() as f64;
                data.nodes[i].rest_tail_world = Some(scale(tw, inv));
                data.nodes[i].rest_tail_local = Some(add(data.nodes[i].rest_head_local, scale(tl, inv)));
            }
        }
        let head_local = data.nodes[i].rest_head_local;
        let tail_local = data.nodes[i].rest_tail_local.unwrap();
        if length(sub(tail_local, head_local)) <= 0.001 * global_scale {
            let mut tl = tail_local;
            tl[1] += global_scale / 10.0;
            data.nodes[i].rest_tail_local = Some(tl);
            let mut tw = data.nodes[i].rest_tail_world.unwrap();
            tw[1] += global_scale / 10.0;
            data.nodes[i].rest_tail_world = Some(tw);
        }
    }
    Ok(data)
}

/// Average non-zero bone length, 0.1 when every bone is zero-length.
pub fn average_bone_length(data: &BvhData) -> f64 {
    let mut total = 0.0;
    let mut count = 0;
    for n in &data.nodes {
        let l = length(sub(n.rest_head_local, n.rest_tail_local.unwrap_or(n.rest_head_local)));
        if l != 0.0 { total += l; count += 1; }
    }
    if total == 0.0 { 0.1 } else { total / count as f64 }
}

/// Edit-bone head/tail after the zero-length correction, and whether the
/// bone counts as zero-area. `parent_tail_local`/`parent_head_local` are
/// the parent's rest values when a parent exists.
pub fn edit_bone_head_tail(node: &BvhNode, parent: Option<&BvhNode>, avg_len: f64) -> (Vec3, Vec3, bool) {
    let head = node.rest_head_world;
    let mut tail = node.rest_tail_world.unwrap_or(head);
    if length(sub(head, tail)) >= 0.001 { return (head, tail, false); }
    match parent {
        Some(p) => {
            let ofs = sub(p.rest_head_local, p.rest_tail_local.unwrap_or(p.rest_head_local));
            if length(ofs) != 0.0 { tail = sub(tail, ofs); } else { tail[1] += avg_len; }
        }
        None => tail[1] += avg_len,
    }
    (head, tail, true)
}

/// `use_connect` decision for a child bone.
pub fn use_connect(child: &BvhNode, parent: &BvhNode, parent_is_zero_area: bool) -> bool {
    !child.has_loc && !parent_is_zero_area
        && parent.rest_tail_local == Some(child.rest_head_local)
}

// --- Object-target planning -------------------------------------------------
#[derive(Clone, Debug)]
pub struct ObjectPlan {
    pub name: String,
    pub parent_name: Option<String>,
    pub location: Vec3,
    pub rotation_mode: String,
    pub empty_display_type: &'static str,
    pub empty_display_size: f64,
    /// (frame, delta_location) keyframes.
    pub delta_location_keys: Vec<(i32, Vec3)>,
    /// (frame, delta_rotation_euler) keyframes.
    pub delta_rotation_keys: Vec<(i32, Vec3)>,
}
/// `bvh_node_dict2objects` as data: one empty per node (rotation mode is
/// the reversed order string), `_end` empties for childless nodes, and
/// delta keyframes for every frame including frame 0.
pub fn plan_objects(data: &BvhData, frame_start: i32) -> Vec<ObjectPlan> {
    let frame_start = frame_start.max(1);
    let mut plans = Vec::new();
    for node in &data.nodes {
        let mut plan = ObjectPlan {
            name: node.name.clone(),
            parent_name: node.parent.map(|p| data.nodes[p].name.clone()),
            location: node.rest_head_local,
            rotation_mode: node.rot_order_str.chars().rev().collect(),
            empty_display_type: "CUBE", empty_display_size: 0.1,
            delta_location_keys: Vec::new(), delta_rotation_keys: Vec::new(),
        };
        for (frame, anim) in node.anim_data.iter().enumerate() {
            if node.has_loc {
                plan.delta_location_keys.push((
                    frame_start + frame as i32,
                    sub([anim[0], anim[1], anim[2]], node.rest_head_world),
                ));
            }
            if node.has_rot {
                plan.delta_rotation_keys.push((
                    frame_start + frame as i32, [anim[3], anim[4], anim[5]],
                ));
            }
        }
        plans.push(plan);
        if node.children.is_empty() {
            plans.push(ObjectPlan {
                name: format!("{}_end", node.name),
                parent_name: Some(node.name.clone()),
                location: sub(node.rest_tail_world.unwrap_or(node.rest_head_world), node.rest_head_world),
                rotation_mode: node.rot_order_str.chars().rev().collect(),
                empty_display_type: "CUBE", empty_display_size: 0.1,
                delta_location_keys: Vec::new(), delta_rotation_keys: Vec::new(),
            });
        }
    }
    plans
}

// --- Armature-target planning ----------------------------------------------
/// Shared time axis: frame 0 (rest) and frame 1 are skipped via
/// `skip_frame = 1`; with FPS scaling the step is `scene_fps * frame_time`.
pub fn armature_time_axis(num_anim_frames: usize, frame_start: i32,
                          use_fps_scale: bool, scene_fps: f64, bvh_frame_time: f64) -> (usize, Vec<f64>) {
    let frame_start = frame_start.max(1);
    let skip_frame = 1usize;
    let mut num_frame = num_anim_frames;
    if num_frame > skip_frame { num_frame -= skip_frame; }
    let mut time = vec![frame_start as f64; num_frame];
    let dt = if use_fps_scale { scene_fps * bvh_frame_time } else { 1.0 };
    for i in 1..num_frame { time[i] += i as f64 * dt; }
    (skip_frame, time)
}

/// Pose-bone rotation mode per node for each rotate mode; QUATERNION
/// leaves the default (represented by "QUATERNION").
pub fn pose_rotation_mode(rotate_mode: &str, node: &BvhNode) -> String {
    match rotate_mode {
        "NATIVE" => node.rot_order_str.to_string(),
        "QUATERNION" => "QUATERNION".to_string(),
        other => other.to_string(),
    }
}
pub fn location_data_path(pose_bone_name: &str) -> String {
    format!("pose.bones[\"{}\"].location", escape_identifier(pose_bone_name))
}
pub fn rotation_data_path(pose_bone_name: &str, quaternion: bool) -> String {
    format!("pose.bones[\"{}\"].{}", escape_identifier(pose_bone_name),
            if quaternion { "rotation_quaternion" } else { "rotation_euler" })
}
/// Approximation of `bpy.utils.escape_identifier` for data paths.
pub fn escape_identifier(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}
/// Keyframe interpolation applied to every curve.
pub const KEYFRAME_INTERPOLATION: &str = "LINEAR";
pub const ACTION_SLOT_NAME: &str = "Slot";

// --- load() scene updates ----------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneTiming { pub fps: i32, pub fps_base: f64, pub frame_end: i32 }
#[derive(Clone, Debug, PartialEq)]
pub enum LoadWarning { MissingFrameTime, ZeroFrameTime, MissingFrameCount, InvalidTarget(String) }
pub const WARN_MISSING_FRAME_TIME: &str =
    "The BVH file does not contain frame duration in its MOTION section, assuming the BVH and Blender scene have the same frame rate";
pub const WARN_ZERO_FRAME_TIME: &str =
    "Unable to update scene frame rate, as the BVH file contains a zero frame duration in its MOTION section";
pub const WARN_MISSING_FRAME_COUNT: &str =
    "Unable to extend the scene duration, as the BVH file does not contain the number of frames in its MOTION section";

/// Resolve frame time in `load`: missing time assumes scene rate and
/// disables FPS scaling.
pub fn resolve_frame_time(frame_time: Option<f64>, scene: &SceneTiming, use_fps_scale: bool)
    -> (f64, bool, Option<LoadWarning>) {
    match frame_time {
        Some(t) => (t, use_fps_scale, None),
        None => (scene.fps_base / scene.fps as f64, false, Some(LoadWarning::MissingFrameTime)),
    }
}
/// `_update_scene_fps`: fps = round(1/dt), fps_base keeps the exact rate.
pub fn update_scene_fps(scene: &mut SceneTiming, bvh_frame_time: f64) -> Option<LoadWarning> {
    if bvh_frame_time == 0.0 { return Some(LoadWarning::ZeroFrameTime); }
    let new_fps = 1.0 / bvh_frame_time;
    scene.fps = new_fps.round() as i32;
    scene.fps_base = scene.fps as f64 / new_fps;
    None
}
/// `_update_scene_duration`: extend only, never shorten; last frame is
/// inclusive so one is subtracted.
pub fn update_scene_duration(scene: &mut SceneTiming, frame_count: Option<i64>,
                             frame_time: f64, frame_start: i32, use_fps_scale: bool)
    -> Option<LoadWarning> {
    let Some(count) = frame_count else { return Some(LoadWarning::MissingFrameCount) };
    if count == 0 { return None; }
    let mut last = if use_fps_scale {
        let scene_fps = scene.fps as f64 / scene.fps_base;
        frame_start + (count as f64 * frame_time * scene_fps).ceil() as i32
    } else {
        frame_start + count as i32
    };
    last -= 1;
    if scene.frame_end < last { scene.frame_end = last; }
    None
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoadTarget { Armature, Object }
pub fn load_target(target: &str) -> Result<LoadTarget, LoadWarning> {
    match target {
        "ARMATURE" => Ok(LoadTarget::Armature),
        "OBJECT" => Ok(LoadTarget::Object),
        other => Err(LoadWarning::InvalidTarget(other.to_string())),
    }
}
pub fn invalid_target_message(target: &str) -> String {
    format!("Invalid target {target:?} (must be 'ARMATURE' or 'OBJECT')")
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = "HIERARCHY\nROOT Hips\n{\n OFFSET 0 0 0\n CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation\n JOINT Spine\n {\n  OFFSET 0 10 0\n  CHANNELS 3 Xrotation Yrotation Zrotation\n  End Site\n  {\n   OFFSET 0 5 0\n  }\n }\n}\nMOTION\nFrames: 2\nFrame Time: 0.033333\n1 2 3 90 0 0 10 20 30\n4 5 6 0 90 0 0 0 0\n";
    #[test]
    fn parses_hierarchy_and_motion() {
        let data = read_bvh(SAMPLE, "NATIVE", 1.0).unwrap();
        assert_eq!(data.nodes.len(), 2);
        assert_eq!(data.frame_count, Some(2));
        let hips = &data.nodes[0];
        assert_eq!(hips.rot_order_str, "ZXY");
        assert!(hips.has_loc && hips.has_rot);
        assert_eq!(hips.anim_data.len(), 3); // rest + 2 frames
        assert_eq!(hips.anim_data[1][0], 1.0);
        assert!((hips.anim_data[1][5] - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        let spine = &data.nodes[1];
        assert_eq!(spine.rest_head_world, [0.0, 10.0, 0.0]);
        assert_eq!(spine.rest_tail_world, Some([0.0, 15.0, 0.0]));
        assert_eq!(hips.rest_tail_world, Some([0.0, 10.0, 0.0]));
    }
    #[test]
    fn duplicate_names_get_suffixes() {
        let text = SAMPLE.replace("JOINT Spine", "JOINT Hips");
        let data = read_bvh(&text, "XYZ", 2.0).unwrap();
        assert!(data.by_name.contains_key("Hips.001"));
        assert_eq!(data.nodes[1].rest_head_local, [0.0, 20.0, 0.0]);
    }
    #[test]
    fn scene_timing_updates() {
        let mut scene = SceneTiming { fps: 24, fps_base: 1.0, frame_end: 250 };
        assert_eq!(update_scene_fps(&mut scene, 0.0), Some(LoadWarning::ZeroFrameTime));
        update_scene_fps(&mut scene, 1.0 / 30.0);
        assert_eq!(scene.fps, 30);
        update_scene_duration(&mut scene, Some(100), 0.033, 1, false);
        assert_eq!(scene.frame_end, 250); // never shortens
        update_scene_duration(&mut scene, Some(1000), 0.033, 1, false);
        assert_eq!(scene.frame_end, 1000);
    }
}
