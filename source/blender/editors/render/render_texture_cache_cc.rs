//! Cycles texture-cache generation/clearing: image gathering, .tx paths, job progress.
//!
//! Original: `source/blender/editors/render/render_texture_cache.cc` (502 lines, upstream commit 7d892b4e).
//! Self-contained Rust re-implementation over stand-in types; no upstream
//! code copied. Host integration (DNA/RNA/window-manager/GPU) is modelled
//! by the plain data types below so the logic is testable in isolation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/render/render_texture_cache.cc";
pub const ORIGINAL_LINES: u32 = 502;
pub const STATUS: &str = "written-partial: Cycles .tx conversion and filesystem deletion omitted; gather/job/clear planning logic over stand-ins";

/// Static operator definition mirroring the upstream `wmOperatorType` setup:
/// identity, callbacks (by name, resolved by the host), flags and RNA props.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub exec: Option<&'static str>, pub poll: Option<&'static str>,
    pub invoke: Option<&'static str>, pub modal: Option<&'static str>,
    pub cancel: Option<&'static str>, pub ui: Option<&'static str>,
    pub flags: &'static [&'static str],
    pub properties: &'static [(&'static str, &'static str)],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "RENDER_OT_generate_texture_cache", name: "Generate Texture Cache",
        description: "Generate Cycles texture cache files for all images used in shader nodes", exec: Some("generate_texture_cache_exec"), poll: None,
        invoke: Some("generate_texture_cache_invoke"), modal: None, cancel: Some("generate_texture_cache_cancel"), ui: Some("generate_texture_cache_ui"),
        flags: &["OPTYPE_REGISTER"], properties: &[("generate_sequences", "bool")] },
    OperatorDef { idname: "RENDER_OT_clear_texture_cache", name: "Clear Texture Cache",
        description: "Delete Cycles texture cache files from disk", exec: Some("clear_texture_cache_exec"), poll: None,
        invoke: Some("clear_texture_cache_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER"], properties: &[] },
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}
pub fn operator_ids() -> Vec<&'static str> { OPERATORS.iter().map(|op| op.idname).collect() }

use std::collections::BTreeSet;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheImage { pub name: String, pub filepath: String, pub packed: bool,
    pub in_shader_nodes: bool, pub is_udim: bool }
/// Only unpacked file-backed shader-node images need a `.tx` cache.
pub fn gather_cache_images(images: &[CacheImage]) -> Vec<&CacheImage> {
    images.iter().filter(|i| i.in_shader_nodes && !i.packed && !i.filepath.is_empty()).collect()
}
pub fn tx_filepath(filepath: &str) -> String { format!("{filepath}.tx") }
pub fn is_tx_file(path: &str) -> bool { path.ends_with(".tx") }
pub fn gather_cache_filepaths(images: &[CacheImage]) -> Vec<String> {
    gather_cache_images(images).iter().map(|i| tx_filepath(&i.filepath))
        .collect::<BTreeSet<_>>().into_iter().collect()
}
/// Existing `.tx` files belonging to gathered images only.
pub fn gather_clear_tx_files(images: &[CacheImage], existing: &[String]) -> Vec<String> {
    let wanted: BTreeSet<String> = gather_cache_filepaths(images).into_iter().collect();
    existing.iter().filter(|p| wanted.contains(*p)).cloned().collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheJobPhase { Idle, Running, Done, Cancelled }
#[derive(Clone, Debug)]
pub struct GenerateTextureCacheJob { pub queue: Vec<String>, pub done: Vec<String>,
    pub failed: Vec<String>, pub phase: CacheJobPhase, pub generate_sequences: bool }
impl GenerateTextureCacheJob {
    pub fn new(images: &[CacheImage], generate_sequences: bool) -> Self {
        Self{queue:gather_cache_filepaths(images),done:Vec::new(),failed:Vec::new(),
             phase:CacheJobPhase::Idle,generate_sequences}
    }
    pub fn start(&mut self) {
        self.phase = if self.queue.is_empty() { CacheJobPhase::Done } else { CacheJobPhase::Running };
    }
    pub fn step(&mut self, ok: bool) -> bool {
        if self.phase != CacheJobPhase::Running || self.queue.is_empty() { return false; }
        let path = self.queue.remove(0);
        if ok { self.done.push(path); } else { self.failed.push(path); }
        if self.queue.is_empty() { self.phase = CacheJobPhase::Done; }
        self.phase == CacheJobPhase::Running
    }
    pub fn cancel(&mut self) {
        if self.phase == CacheJobPhase::Running { self.phase = CacheJobPhase::Cancelled; }
        self.queue.clear();
    }
    pub fn progress(&self) -> f32 {
        let total = self.done.len() + self.failed.len() + self.queue.len();
        if total == 0 { 1.0 } else { (self.done.len() + self.failed.len()) as f32 / total as f32 }
    }
    pub fn ui_label(&self) -> String {
        match self.phase {
            CacheJobPhase::Idle => "Generate Texture Cache".into(),
            CacheJobPhase::Running => format!("Generating texture cache: {} remaining", self.queue.len()),
            CacheJobPhase::Done => format!("Texture cache: {} generated, {} failed", self.done.len(), self.failed.len()),
            CacheJobPhase::Cancelled => "Texture cache generation cancelled".into(),
        }
    }
}
pub fn clear_texture_cache_plan(images: &[CacheImage], existing: &[String]) -> Vec<String> {
    let mut f = gather_clear_tx_files(images, existing); f.sort(); f.dedup(); f
}
#[cfg(test)]
mod tests {
    use super::*;
    fn img(name: &str, path: &str, packed: bool) -> CacheImage {
        CacheImage{name:name.into(),filepath:path.into(),packed,in_shader_nodes:true,is_udim:false}
    }
    #[test] fn gather_clear_job() {
        let images = vec![img("a","/t/a.png",false), img("b","/t/b.png",true), img("a2","/t/a.png",false)];
        assert_eq!(gather_cache_filepaths(&images), vec!["/t/a.png.tx"]);
        let existing = vec!["/t/a.png.tx".to_string(), "/t/other.png.tx".to_string()];
        assert_eq!(clear_texture_cache_plan(&images, &existing), vec!["/t/a.png.tx"]);
        let mut job = GenerateTextureCacheJob::new(&[img("a","/t/a.png",false), img("b","/t/b.exr",false)], false);
        job.start(); assert!(job.step(true)); assert!(!job.step(false));
        assert_eq!(job.phase, CacheJobPhase::Done);
        assert_eq!(operator_by_idname("RENDER_OT_clear_texture_cache").unwrap().name, "Clear Texture Cache");
    }
}
