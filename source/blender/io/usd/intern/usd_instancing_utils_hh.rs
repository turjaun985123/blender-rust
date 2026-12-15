//! Rust counterpart of upstream `usd_instancing_utils.hh`: declaration of
//! the scene-graph-instancing prototype rewrite.
//!
//! The rewrite turns defined prototype prims into abstract (`class`)
//! prototypes: instances that referenced `/root/proto_001/Plane_0` are
//! repointed at a copy under `/root/prototypes/Plane_0`, and the original
//! prototype prim itself becomes an instance of that copy.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_instancing_utils.hh";
pub const ORIGINAL_LINES: u32 = 87;
pub const STATUS: &str = "written";

use std::collections::BTreeMap;

/// Prim specifier in the stand-in stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Specifier {
    Def,
    Over,
    Class,
}

/// One prim in the stand-in stage.
#[derive(Debug, Clone, PartialEq)]
pub struct StagePrim {
    pub path: String,
    pub type_name: String,
    pub specifier: Specifier,
    pub instanceable: bool,
    /// Internal reference target paths, in authored order.
    pub references: Vec<String>,
    pub documentation: String,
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
        }
    }
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }
    pub fn parent_path(&self) -> String {
        match self.path.rfind('/') {
            Some(0) | None => "/".into(),
            Some(i) => self.path[..i].into(),
        }
    }
}

/// Stand-in stage: prims keyed by path, insertion-ordered by BTreeMap.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stage {
    pub prims: BTreeMap<String, StagePrim>,
}

impl Stage {
    pub fn get(&self, path: &str) -> Option<&StagePrim> {
        self.prims.get(path)
    }
    pub fn children_of(&self, path: &str) -> Vec<String> {
        let prefix = format!("{path}/");
        self.prims
            .keys()
            .filter(|p| {
                p.starts_with(&prefix) && !p[prefix.len()..].contains('/')
            })
            .cloned()
            .collect()
    }
    /// First unused path at or after `path` (`_001`, `_002`, ... suffixes),
    /// mirroring the exporter's unique-path helper.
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
}

/// Parameters consulted by the rewrite.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InstancingExportParams {
    pub root_prim_path: String,
}

/// Interface declared by the upstream header; body in the `_cc` counterpart.
/// Returns log messages (errors/warnings) produced during processing.
pub trait SceneGraphInstancing {
    fn process_scene_graph_instances(
        &self,
        params: &InstancingExportParams,
        stage: &mut Stage,
    ) -> Vec<String>;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stage_helpers() {
        let mut stage = Stage::default();
        stage.prims.insert("/root".into(), StagePrim::new("/root", "Xform"));
        stage.prims.insert("/root/Cube".into(), StagePrim::new("/root/Cube", "Mesh"));
        stage.prims.insert("/root/Cube/sub".into(), StagePrim::new("/root/Cube/sub", "Mesh"));
        assert_eq!(stage.children_of("/root"), vec!["/root/Cube".to_string()]);
        assert_eq!(stage.unique_path("/root/Cube"), "/root/Cube_001");
        assert_eq!(stage.get("/root/Cube").unwrap().parent_path(), "/root");
    }
}
