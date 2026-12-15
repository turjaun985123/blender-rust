//! Rust counterpart of upstream `usd_instancing_utils.cc`: rewrites
//! scene-graph instancing prototypes into abstract class prims.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_instancing_utils.cc";
pub const ORIGINAL_LINES: u32 = 191;
pub const STATUS: &str = "written";

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Specifier {
    Def,
    Over,
    Class,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StagePrim {
    pub path: String,
    pub type_name: String,
    pub specifier: Specifier,
    pub instanceable: bool,
    pub references: Vec<String>,
    pub documentation: String,
    /// Opaque authored payload copied with the prim spec.
    pub payload: String,
}

impl StagePrim {
    pub fn new(path: &str, type_name: &str) -> Self {
        Self {
            path: path.into(),
            type_name: type_name.into(),
            specifier: Specifier::Def,
            instanceable: false,
            references: Vec::new(),
            documentation: String::new(),
            payload: String::new(),
        }
    }
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stage {
    pub prims: BTreeMap<String, StagePrim>,
}

impl Stage {
    pub fn children_of(&self, path: &str) -> Vec<String> {
        let prefix = format!("{path}/");
        self.prims
            .keys()
            .filter(|p| p.starts_with(&prefix) && !p[prefix.len()..].contains('/'))
            .cloned()
            .collect()
    }
    pub fn descendants_of(&self, path: &str) -> Vec<String> {
        let prefix = format!("{path}/");
        self.prims.keys().filter(|p| p.starts_with(&prefix)).cloned().collect()
    }
    pub fn unique_path(&self, path: &str) -> String {
        if !self.prims.contains_key(path) {
            return path.into();
        }
        for i in 1.. {
            let candidate = format!("{path}_{i:03}");
            if !self.prims.contains_key(&candidate) {
                return candidate;
            }
        }
        unreachable!()
    }
    fn remove_subtree(&mut self, path: &str) {
        for descendant in self.descendants_of(path) {
            self.prims.remove(&descendant);
        }
        self.prims.remove(path);
    }
    /// Deep-copy the prim subtree at `src` to `dst` (spec copy). The
    /// destination placeholder prim is overwritten by the copy.
    fn copy_spec(&mut self, src: &str, dst: &str) -> bool {
        if !self.prims.contains_key(src) {
            return false;
        }
        let mut copies: Vec<StagePrim> = Vec::new();
        let mut root = self.prims[src].clone();
        root.path = dst.to_string();
        copies.push(root);
        for descendant in self.descendants_of(src) {
            let mut prim = self.prims[&descendant].clone();
            prim.path = format!("{dst}{}", &descendant[src.len()..]);
            copies.push(prim);
        }
        for prim in copies {
            self.prims.insert(prim.path.clone(), prim);
        }
        true
    }
}

/// Delete a prototype's children and make it an instanceable reference
/// to the copied abstract prim.
fn convert_proto_to_instance(
    stage: &mut Stage,
    proto_path: &str,
    ref_path: &str,
    log: &mut Vec<String>,
) {
    if !stage.prims.contains_key(proto_path) {
        log.push(format!("Couldn't find prototype prim {proto_path}"));
        return;
    }
    for child in stage.children_of(proto_path) {
        stage.remove_subtree(&child);
    }
    let prim = stage.prims.get_mut(proto_path).expect("checked above");
    prim.references.push(ref_path.to_string());
    prim.instanceable = true;
}

/// Main entry point. `root_prim_path` locates the `prototypes` class
/// prim; returns log messages.
pub fn process_scene_graph_instances(root_prim_path: &str, stage: &mut Stage) -> Vec<String> {
    let mut log = Vec::new();

    // Collect instanceable prims, the prototypes they reference, and the
    // per-instance reference lists.
    let mut protos: BTreeSet<String> = BTreeSet::new();
    let mut references_map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for prim in stage.prims.values() {
        if prim.instanceable {
            for target in &prim.references {
                protos.insert(target.clone());
            }
            references_map.insert(prim.path.clone(), prim.references.clone());
        }
    }
    if protos.is_empty() {
        return log;
    }

    // Abstract root under which prototypes are copied.
    let protos_root = stage.unique_path(&format!("{root_prim_path}/prototypes"));
    let mut class_prim = StagePrim::new(&protos_root, "");
    class_prim.specifier = Specifier::Class;
    stage.prims.insert(protos_root.clone(), class_prim);

    // Placeholder Xform per prototype at its copy destination.
    let mut proto_to_copy: BTreeMap<String, String> = BTreeMap::new();
    for proto_path in &protos {
        let name = proto_path.rsplit('/').next().unwrap_or(proto_path);
        let copy_path = stage.unique_path(&format!("{protos_root}/{name}"));
        stage.prims.insert(copy_path.clone(), StagePrim::new(&copy_path, "Xform"));
        proto_to_copy.insert(proto_path.clone(), copy_path);
    }

    // Repoint every instance reference at the new prototype locations.
    for (inst_path, targets) in &references_map {
        let new_targets: Vec<String> =
            targets.iter().filter_map(|t| proto_to_copy.get(t).cloned()).collect();
        if new_targets.is_empty() {
            continue;
        }
        match stage.prims.get_mut(inst_path) {
            Some(prim) => prim.references = new_targets,
            None => log.push(format!("Couldn't get prim for instance {inst_path}.")),
        }
    }

    // Copy prototypes deepest-first (reverse sorted order) so nested
    // prototypes are copied before their parents are converted.
    let pairs: Vec<(String, String)> = proto_to_copy.into_iter().collect();
    for (src, dst) in pairs.iter().rev() {
        if !stage.copy_spec(src, dst) {
            log.push(format!("Couldn't copy prim {src} to {dst}"));
            continue;
        }
        convert_proto_to_instance(stage, src, dst, &mut log);
    }
    log
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prim(stage: &mut Stage, path: &str, type_name: &str) {
        stage.prims.insert(path.into(), StagePrim::new(path, type_name));
    }

    #[test]
    fn prototypes_become_abstract() {
        let mut stage = Stage::default();
        prim(&mut stage, "/root", "Xform");
        prim(&mut stage, "/root/proto_001", "Xform");
        prim(&mut stage, "/root/proto_001/Plane_0", "Xform");
        prim(&mut stage, "/root/proto_001/Plane_0/Plane", "Mesh");
        prim(&mut stage, "/root/proto", "Xform");
        let mut instance = StagePrim::new("/root/proto/Plane_0", "Xform");
        instance.instanceable = true;
        instance.references = vec!["/root/proto_001/Plane_0".into()];
        stage.prims.insert(instance.path.clone(), instance);

        let log = process_scene_graph_instances("/root", &mut stage);
        assert!(log.is_empty(), "{log:?}");

        let class = &stage.prims["/root/prototypes"];
        assert_eq!(class.specifier, Specifier::Class);
        // Copy carries the mesh child.
        assert_eq!(stage.prims["/root/prototypes/Plane_0/Plane"].type_name, "Mesh");
        // Instance and original prototype both reference the copy.
        assert_eq!(
            stage.prims["/root/proto/Plane_0"].references,
            vec!["/root/prototypes/Plane_0".to_string()]
        );
        let original = &stage.prims["/root/proto_001/Plane_0"];
        assert!(original.instanceable);
        assert_eq!(original.references, vec!["/root/prototypes/Plane_0".to_string()]);
        // Original children were deleted.
        assert!(!stage.prims.contains_key("/root/proto_001/Plane_0/Plane"));
    }

    #[test]
    fn no_instances_no_change() {
        let mut stage = Stage::default();
        prim(&mut stage, "/root", "Xform");
        let before = stage.clone();
        assert!(process_scene_graph_instances("/root", &mut stage).is_empty());
        assert_eq!(stage, before);
    }
}
