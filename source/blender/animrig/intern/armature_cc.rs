//! Rust equivalent of upstream `armature.cc`: pose-bone descendant iterators.
//! Stand-ins: bones form a name-keyed tree; pose channels are looked up by
//! name through a hash built on demand.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/armature.cc";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written";

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Bone { pub name: String, pub children: Vec<String> }

#[derive(Clone, Debug)]
pub struct PoseChannel { pub name: String }

#[derive(Default, Debug)]
pub struct PoseObject {
    pub bones: Vec<Bone>,
    pub channels: Vec<PoseChannel>,
    channel_hash: Option<HashMap<String, usize>>,
}

impl PoseObject {
    pub fn new(bones: Vec<Bone>) -> Self {
        let channels = bones.iter().map(|b| PoseChannel { name: b.name.clone() }).collect();
        Self { bones, channels, channel_hash: None }
    }
    fn ensure_channel_hash(&mut self) {
        if self.channel_hash.is_none() {
            self.channel_hash = Some(
                self.channels.iter().enumerate().map(|(i, c)| (c.name.clone(), i)).collect());
        }
    }
    fn has_channel(&self, name: &str) -> bool {
        match &self.channel_hash {
            Some(hash) => hash.contains_key(name),
            None => self.channels.iter().any(|c| c.name == name),
        }
    }
    fn bone(&self, name: &str) -> Option<Bone> {
        self.bones.iter().find(|b| b.name == name).cloned()
    }
}

/// Breadth-first visit of `root` and all descendants; children without a
/// pose channel (pose not rebuilt) are skipped.
pub fn pose_bone_descendent_iterator<F: FnMut(&str)>(
    object: &mut PoseObject, root: &str, mut callback: F,
) {
    object.ensure_channel_hash();
    let mut queue: Vec<String> = vec![root.to_string()];
    let mut i = 0;
    while i < queue.len() {
        let name = queue[i].clone();
        i += 1;
        callback(&name);
        if let Some(bone) = object.bone(&name) {
            for child in &bone.children {
                if object.has_channel(child) { queue.push(child.clone()); }
            }
        }
    }
}

fn depth_recursive<F: FnMut(&str) -> bool>(object: &PoseObject, name: &str, callback: &mut F) -> bool {
    if !callback(name) { return false; }
    let mut success = true;
    if let Some(bone) = object.bone(name) {
        for child in &bone.children {
            if !object.has_channel(child) {
                success = false;
                continue;
            }
            let child_ok = depth_recursive(object, child, callback);
            success = success && child_ok;
        }
    }
    success
}

/// Depth-first visit; callback `false` prunes that subtree and fails the
/// overall result. Missing child channels also fail.
pub fn pose_bone_descendent_depth_iterator<F: FnMut(&str) -> bool>(
    object: &mut PoseObject, root: &str, mut callback: F,
) -> bool {
    object.ensure_channel_hash();
    depth_recursive(object, root, &mut callback)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rig() -> PoseObject {
        PoseObject::new(vec![
            Bone { name: "root".into(), children: vec!["spine".into(), "leg".into()] },
            Bone { name: "spine".into(), children: vec!["head".into()] },
            Bone { name: "head".into(), children: vec![] },
            Bone { name: "leg".into(), children: vec!["foot".into()] },
            Bone { name: "foot".into(), children: vec![] },
        ])
    }
    #[test]
    fn breadth_first_order() {
        let mut ob = rig();
        let mut seen = Vec::new();
        pose_bone_descendent_iterator(&mut ob, "root", |n| seen.push(n.to_string()));
        assert_eq!(seen, ["root", "spine", "leg", "head", "foot"]);
    }
    #[test]
    fn depth_first_order_and_pruning() {
        let mut ob = rig();
        let mut seen = Vec::new();
        let ok = pose_bone_descendent_depth_iterator(&mut ob, "root", |n| {
            seen.push(n.to_string());
            n != "spine"
        });
        assert!(!ok);
        assert_eq!(seen, ["root", "spine", "leg", "foot"]);
    }
    #[test]
    fn missing_channel_skipped_bfs_fails_dfs() {
        let mut ob = rig();
        ob.channels.retain(|c| c.name != "head");
        let mut seen = Vec::new();
        pose_bone_descendent_iterator(&mut ob, "root", |n| seen.push(n.to_string()));
        assert!(!seen.iter().any(|n| n == "head"));
        assert!(!pose_bone_descendent_depth_iterator(&mut ob, "root", |_| true));
    }
}
