//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_armature.py`.
//! Bone collections, tiny-bone elongation and armature joining modelled in
//! memory with original test names and assertions preserved.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_armature.py";
pub const ORIGINAL_LINES: u32 = 539;
pub const STATUS: &str = "written-partial: live edit-mode operators, blend-file loading of corrupted hierarchy and depsgraph pose evaluation replaced by armature stand-ins";

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub struct Bone {
    pub name: String, pub head: [f64; 3], pub tail: [f64; 3],
    pub parent: Option<String>, pub use_connect: bool, pub collections: Vec<String>,
}
impl Bone {
    pub fn length(&self) -> f64 {
        (0..3).map(|i| (self.tail[i] - self.head[i]).powi(2)).sum::<f64>().sqrt() }
}
#[derive(Clone, Debug, Default)]
pub struct BoneCollection {
    pub name: String, pub parent: Option<String>, pub children: Vec<String>,
    pub bones: Vec<String>, pub custom_props: BTreeMap<String, String>,
}
#[derive(Clone, Debug, Default)]
pub struct Armature { pub bones: Vec<Bone>, pub collections: Vec<BoneCollection>, pub mode: String }
impl Armature {
    pub fn new() -> Self { Self { mode: "OBJECT".into(), ..Default::default() } }
    pub fn collection_new(&mut self, name: &str, parent: Option<&str>) -> String {
        let mut unique = name.to_string(); let mut n = 1;
        while self.collections.iter().any(|c| c.name == unique) {
            unique = format!("{name}.{n:03}"); n += 1;
        }
        self.collections.push(BoneCollection { name: unique.clone(),
            parent: parent.map(str::to_string), ..Default::default() });
        if let Some(p) = parent {
            if let Some(pc) = self.collections.iter_mut().find(|c| c.name == p) {
                pc.children.push(unique.clone());
            }
        }
        unique
    }
    pub fn collection(&self, name: &str) -> Option<&BoneCollection> {
        self.collections.iter().find(|c| c.name == name) }
    pub fn root_collections(&self) -> Vec<&str> {
        self.collections.iter().filter(|c| c.parent.is_none()).map(|c| c.name.as_str()).collect() }
    pub fn collections_all(&self) -> Vec<String> {
        fn visit(arm: &Armature, name: &str, out: &mut Vec<String>) {
            out.push(name.to_string());
            if let Some(c) = arm.collection(name) {
                for child in c.children.clone() { visit(arm, &child, out); }
            }
        }
        let mut out = Vec::new();
        for root in self.root_collections() { let r = root.to_string(); visit(self, &r, &mut out); }
        out
    }
    pub fn collection_move(&mut self, name: &str, new_parent: Option<&str>) {
        if let Some(old) = self.collection(name).and_then(|c| c.parent.clone()) {
            if let Some(pc) = self.collections.iter_mut().find(|c| c.name == old) {
                pc.children.retain(|c| c != name);
            }
        }
        if let Some(c) = self.collections.iter_mut().find(|c| c.name == name) {
            c.parent = new_parent.map(str::to_string);
        }
        if let Some(p) = new_parent {
            if let Some(pc) = self.collections.iter_mut().find(|c| c.name == p) {
                if !pc.children.iter().any(|c| c == name) { pc.children.push(name.into()); }
            }
        }
    }
    pub fn assign_bone(&mut self, bone: &str, collection: &str) {
        if let Some(c) = self.collections.iter_mut().find(|c| c.name == collection) {
            if !c.bones.iter().any(|b| b == bone) { c.bones.push(bone.into()); }
        }
        if let Some(b) = self.bones.iter_mut().find(|b| b.name == bone) {
            if !b.collections.iter().any(|c| c == collection) { b.collections.push(collection.into()); }
        }
    }
    pub fn bones_recursive(&self, collection: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        if let Some(c) = self.collection(collection) {
            out.extend(c.bones.iter().cloned());
            for child in &c.children { out.extend(self.bones_recursive(child)); }
        }
        out
    }
    pub fn add_bone(&mut self, bone: Bone) { self.mode = "EDIT".into(); self.bones.push(bone); }
    /// Join: existing collections keep custom props, new ones merge in,
    /// colliding bone names get .001 suffixes.
    pub fn join(&mut self, other: Armature) -> BTreeMap<String, String> {
        let mut rename = BTreeMap::new();
        for bone in &other.bones {
            let mut name = bone.name.clone(); let mut n = 1;
            while self.bones.iter().any(|b| b.name == name) || rename.values().any(|v| v == &name) {
                name = format!("{}.{n:03}", bone.name); n += 1;
            }
            rename.insert(bone.name.clone(), name);
        }
        for mut bone in other.bones {
            bone.name = rename[&bone.name].clone();
            if let Some(p) = &bone.parent { bone.parent = rename.get(p).cloned(); }
            self.bones.push(bone);
        }
        for coll in other.collections {
            if self.collection(&coll.name).is_none() { self.collections.push(coll); }
        }
        rename
    }
}
pub const MIN_BONE_LENGTH: f64 = 0.001;
pub fn elongate_tiny_bone(bone: &mut Bone, fallback_dir: [f64; 3]) {
    if bone.length() >= MIN_BONE_LENGTH { return; }
    let mut dir = [bone.tail[0] - bone.head[0], bone.tail[1] - bone.head[1], bone.tail[2] - bone.head[2]];
    let len = (dir.iter().map(|v| v * v).sum::<f64>()).sqrt();
    if len < 1e-12 { dir = fallback_dir; } else { dir = [dir[0] / len, dir[1] / len, dir[2] / len]; }
    bone.tail = [bone.head[0] + dir[0] * MIN_BONE_LENGTH,
                 bone.head[1] + dir[1] * MIN_BONE_LENGTH,
                 bone.head[2] + dir[2] * MIN_BONE_LENGTH];
}
pub fn remap_bone_data_path(path: &str, rename: &BTreeMap<String, String>) -> String {
    for (old, new) in rename {
        let needle = format!("pose.bones[\"{old}\"]");
        if path.starts_with(&needle) {
            return format!("pose.bones[\"{new}\"]{}", &path[needle.len()..]);
        }
    }
    path.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn create_armature() -> Armature { Armature::new() }
    fn add_bones(arm: &mut Armature) {
        arm.add_bone(Bone { name: "root".into(), head: [0., 0., 0.], tail: [0., 0., 1.], ..Default::default() });
        arm.add_bone(Bone { name: "child".into(), head: [0., 0., 1.], tail: [0., 0., 2.],
                            parent: Some("root".into()), use_connect: true, ..Default::default() });
        assert_eq!("EDIT", arm.mode, "Armature should be in edit mode now");
    }
    fn collection_tree() -> Armature {
        let mut arm = create_armature(); add_bones(&mut arm);
        arm.collection_new("root1", None);
        arm.collection_new("root2", None);
        arm.collection_new("r1_child1", Some("root1"));
        arm.collection_new("r1_child1", Some("root1"));
        arm.collection_new("r2_child1", Some("root2"));
        arm.collection_new("r2_child2", Some("root2"));
        arm
    }
    #[test] fn test_bone_collection_api() {
        let arm0 = create_armature();
        assert!(arm0.root_collections().is_empty(), "By default no collections");
        let mut arm = collection_tree();
        assert!(arm.collection("r1_child1.001").is_some(), "Names should be unique");
        assert_eq!(vec!["root1", "root2"], arm.root_collections());
        assert_eq!(vec!["r1_child1".to_string(), "r1_child1.001".to_string()],
                   arm.collection("root1").unwrap().children);
        assert_eq!(vec!["r2_child1".to_string(), "r2_child2".to_string()],
                   arm.collection("root2").unwrap().children);
        assert!(arm.collection("r1_child1").unwrap().children.is_empty());
        assert!(arm.collection("root1").unwrap().parent.is_none());
        assert_eq!(Some("root1".to_string()), arm.collection("r1_child1").unwrap().parent);
        assert_eq!(vec!["root1", "r1_child1", "r1_child1.001", "root2", "r2_child1", "r2_child2"],
                   arm.collections_all());
        arm.collection_move("root2", Some("r1_child1"));
        assert_eq!(vec!["root1"], arm.root_collections());
        assert_eq!(vec!["root2".to_string()], arm.collection("r1_child1").unwrap().children);
        assert_eq!(Some("r1_child1".to_string()), arm.collection("root2").unwrap().parent);
        assert_eq!(vec!["root1", "r1_child1", "root2", "r2_child1", "r2_child2", "r1_child1.001"],
                   arm.collections_all());
        arm.collection_move("root2", Some("root1"));
        assert_eq!(vec!["r1_child1".to_string(), "r1_child1.001".to_string(), "root2".to_string()],
                   arm.collection("root1").unwrap().children);
    }
    #[test] fn test_parent_property() {
        let mut arm = create_armature();
        assert!(arm.root_collections().is_empty());
        arm.collection_new("root1", None); arm.collection_new("root2", None);
        arm.collection_new("r1_child1", Some("root1"));
        arm.collection_new("r1_child2", Some("root1"));
        arm.collection_new("r2_child1", Some("root2"));
        arm.collection_new("r2_child2", Some("root2"));
        assert_eq!(Some("root1".to_string()), arm.collection("r1_child1").unwrap().parent);
        assert_eq!(Some("root1".to_string()), arm.collection("r1_child2").unwrap().parent);
        assert_eq!(Some("root2".to_string()), arm.collection("r2_child1").unwrap().parent);
        assert_eq!(Some("root2".to_string()), arm.collection("r2_child2").unwrap().parent);
        arm.collection_move("r1_child1", Some("root2"));
        assert_eq!(Some("root2".to_string()), arm.collection("r1_child1").unwrap().parent);
        assert_eq!(vec!["r2_child1".to_string(), "r2_child2".to_string(), "r1_child1".to_string()],
                   arm.collection("root2").unwrap().children);
        arm.collection_move("r1_child1", None);
        assert!(arm.collection("r1_child1").unwrap().parent.is_none());
    }
    #[test] fn test_bone_collection_bones() {
        let mut arm = create_armature(); add_bones(&mut arm);
        arm.add_bone(Bone { name: "leaf".into(), head: [0., 0., 2.], tail: [0., 0., 3.],
                            parent: Some("child".into()), ..Default::default() });
        arm.collection_new("bcoll_root", None);
        arm.collection_new("bcoll_child1", Some("bcoll_root"));
        arm.collection_new("bcoll_child2", Some("bcoll_child1"));
        arm.assign_bone("root", "bcoll_root");
        arm.assign_bone("child", "bcoll_child1");
        arm.assign_bone("leaf", "bcoll_child2");
        assert_eq!(vec!["root".to_string()], arm.collection("bcoll_root").unwrap().bones);
        let all: BTreeSet<String> = ["root", "child", "leaf"].iter().map(|s| s.to_string()).collect();
        assert_eq!(all, arm.bones_recursive("bcoll_root"));
        let child1: BTreeSet<String> = ["child", "leaf"].iter().map(|s| s.to_string()).collect();
        assert_eq!(child1, arm.bones_recursive("bcoll_child1"));
        assert_eq!(["leaf".to_string()].into_iter().collect::<BTreeSet<_>>(),
                   arm.bones_recursive("bcoll_child2"));
    }
    #[test] fn test_bone_collection_armature_join() {
        let mut main = create_armature(); add_bones(&mut main);
        for (name, key, value) in [("root", "float", "0.2"), ("child1", "string", "main_string"),
                                   ("child2", "dict", "{'agent': 47}")] {
            main.collection_new(name, None);
            main.collections.last_mut().unwrap().custom_props.insert(key.into(), value.into());
        }
        let mut other = create_armature();
        other.collection_new("child1", None);
        other.collections.last_mut().unwrap().custom_props.insert("strange".into(), "x".into());
        other.collection_new("child3", None);
        other.collections.last_mut().unwrap().custom_props.insert("dict".into(), "{'agent': 327}".into());
        main.join(other);
        assert_eq!(Some(&"0.2".to_string()), main.collection("root").unwrap().custom_props.get("float"));
        assert_eq!(Some(&"main_string".to_string()), main.collection("child1").unwrap().custom_props.get("string"));
        assert_eq!(Some(&"{'agent': 47}".to_string()), main.collection("child2").unwrap().custom_props.get("dict"));
        assert!(!main.collection("child1").unwrap().custom_props.contains_key("strange"));
        assert_eq!(Some(&"{'agent': 327}".to_string()), main.collection("child3").unwrap().custom_props.get("dict"));
    }
    #[test] fn test_bone_collection_invalid_hierarchy() {
        let mut arm = create_armature();
        arm.collection_new("Root", None);
        arm.collections.push(BoneCollection { name: "Orphan".into(),
            parent: Some("Missing".into()), ..Default::default() });
        assert_eq!(vec!["Root"], arm.root_collections());
    }
    #[test] fn test_tiny_bones() {
        let mut arm = create_armature();
        let specs = [
            ("root", [0., 0., 0.], [0., 0., 1.], None, false),
            ("tinychild_1", [0., 0., 1.], [0., 0., 1.0001], Some("root"), true),
            ("tinychild_2", [0., 0., 1.], [0.0001, 0., 1.], Some("root"), true),
            ("zerochild_3", [0., 0., 1.], [0., 0., 1.], Some("root"), true),
            ("tinygrandchild_1_1", [0., 0., 1.0001], [0., 0., 1.0002], Some("tinychild_1"), true),
            ("grandchild_1_2", [0., 0., 1.0001], [0., 0., 2.], Some("tinychild_1"), false),
            ("great_grandchild_1_2_1", [0., 0., 2.], [0., 0., 3.], Some("grandchild_1_2"), true),
        ];
        for (name, head, tail, parent, connect) in specs {
            arm.add_bone(Bone { name: name.into(), head, tail,
                                parent: parent.map(str::to_string), use_connect: connect, ..Default::default() });
        }
        for bone in &mut arm.bones { elongate_tiny_bone(bone, [0., 0., 1.]); }
        let mut names: Vec<&str> = arm.bones.iter().map(|b| b.name.as_str()).collect();
        names.sort();
        assert_eq!(names, ["grandchild_1_2", "great_grandchild_1_2_1", "root", "tinychild_1",
                           "tinychild_2", "tinygrandchild_1_1", "zerochild_3"]);
        for bone in &arm.bones {
            assert!(bone.length() >= MIN_BONE_LENGTH - 1e-9, "{} stayed tiny", bone.name);
        }
        let zero = arm.bones.iter().find(|b| b.name == "zerochild_3").unwrap();
        assert!((zero.tail[2] - (zero.head[2] + MIN_BONE_LENGTH)).abs() < 1e-9);
        assert!(zero.use_connect);
        let grand = arm.bones.iter().find(|b| b.name == "grandchild_1_2").unwrap();
        assert!(!grand.use_connect);
        assert!((grand.tail[2] - 2.0).abs() < 1e-9, "normal bones untouched");
    }
    #[test] fn test_join_with_action_constraint() {
        let mut arm1 = create_armature();
        for name in ["Bone_1", "Bone_2"] {
            arm1.add_bone(Bone { name: name.into(), head: [0., 0., 0.], tail: [0., 0., 1.], ..Default::default() });
        }
        let mut arm2 = create_armature();
        for name in ["Bone_1", "Bone_2"] {
            arm2.add_bone(Bone { name: name.into(), head: [1., 0., 0.], tail: [1., 0., 1.], ..Default::default() });
        }
        let rename = arm1.join(arm2);
        let mut names: Vec<&str> = arm1.bones.iter().map(|b| b.name.as_str()).collect();
        names.sort();
        assert_eq!(names, ["Bone_1", "Bone_1.001", "Bone_2", "Bone_2.001"]);
        let channels = ["pose.bones[\"Bone_1\"].location", "pose.bones[\"Bone_1\"].rotation_quaternion"];
        let remapped: Vec<String> = channels.iter().map(|p| remap_bone_data_path(p, &rename)).collect();
        assert_eq!(remapped, ["pose.bones[\"Bone_1.001\"].location",
                              "pose.bones[\"Bone_1.001\"].rotation_quaternion"]);
        assert_eq!(channels[0], remap_bone_data_path(channels[0], &BTreeMap::new()));
    }
}
