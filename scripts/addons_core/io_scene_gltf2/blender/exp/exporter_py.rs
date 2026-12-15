//! GlTF2Exporter: assembling the final glTF document.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/exporter.py";
pub const ORIGINAL_LINES: u32 = 653;
pub const STATUS: &str = "written-partial: bpy object graph, buffer/image file writing and draco/meshopt encoding omitted; index management, traversal and instancing planning implemented";

use std::collections::HashMap;
#[derive(Debug, Default, Clone, PartialEq)]
pub struct AdditionalData { pub textures:Vec<String>, pub images:Vec<String> }
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GltfDocument { pub asset_version:String, pub generator:String,
    pub scenes:Vec<String>, pub nodes:Vec<String>, pub meshes:Vec<String>,
    pub materials:Vec<String>, pub animations:Vec<String>,
    pub extensions_used:Vec<String>, pub extensions_required:Vec<String> }
#[derive(Debug)]
pub struct GlTF2Exporter { pub document:GltfDocument, pub finalized:bool,
    pub active_scene:Option<usize>, pub additional:AdditionalData,
    buffer:Vec<u8>, image_names:Vec<String> }
impl GlTF2Exporter {
    pub fn new(version:&str, copyright:Option<&str>) -> Self {
        Self{document:GltfDocument{asset_version:"2.0".into(),
            generator:format!("Khronos glTF Blender I/O v{version}{}",
                copyright.map(|c| format!(" ({c})")).unwrap_or_default()),
            ..Default::default()},
            finalized:false,active_scene:None,
            additional:AdditionalData::default(),buffer:Vec::new(),image_names:Vec::new()} }
    pub fn gltf(&self) -> Result<&GltfDocument,String> {
        if !self.finalized {
            return Err("glTF requested, but buffers are not finalized yet".into()); }
        Ok(&self.document) }
    pub fn add_scene(&mut self, scene:&str, active:bool) -> Result<usize,String> {
        if self.finalized { return Err("Tried to add scene to finalized glTF file".into()); }
        self.document.scenes.push(scene.into());
        let idx=self.document.scenes.len()-1;
        if active { self.active_scene=Some(idx); }
        Ok(idx) }
    pub fn add_animation(&mut self, animation:&str) -> Result<usize,String> {
        if self.finalized { return Err("Tried to add animation to finalized glTF file".into()); }
        self.document.animations.push(animation.into());
        Ok(self.document.animations.len()-1) }
    pub fn add_draco_extension(&mut self) { self.add_extension("KHR_draco_mesh_compression"); }
    pub fn add_meshopt_extension(&mut self) { self.add_extension("EXT_meshopt_compression"); }
    fn add_extension(&mut self, name:&str) {
        if !self.document.extensions_used.contains(&name.to_string()) {
            self.document.extensions_used.push(name.into()); }
        if !self.document.extensions_required.contains(&name.to_string()) {
            self.document.extensions_required.push(name.into()); } }
    /// Append bytes to the binary buffer, 4-byte aligned; returns
    /// (byte_offset, byte_length).
    pub fn append_buffer(&mut self, data:&[u8]) -> (usize,usize) {
        while self.buffer.len()%4!=0 { self.buffer.push(0); }
        let offset=self.buffer.len();
        self.buffer.extend_from_slice(data);
        (offset,data.len()) }
    pub fn finalize_buffer(&mut self) -> Result<usize,String> {
        if self.finalized {
            return Err("Tried to finalize buffers for finalized glTF file".into()); }
        while self.buffer.len()%4!=0 { self.buffer.push(0); }
        self.finalized=true;
        Ok(self.buffer.len()) }
    pub fn finalize_images(&mut self) -> Vec<String> {
        let mut out=self.image_names.clone(); out.sort(); out.dedup(); out }
    pub fn add_image(&mut self, name:&str) -> usize {
        append_unique_and_get_index(&mut self.image_names,name) }
    pub fn traverse_additional_textures(&self) -> &[String] { &self.additional.textures }
    pub fn traverse_additional_images(&self) -> &[String] { &self.additional.images }
    pub fn traverse_unused_skins(&self, skins:&[String], used:&[usize]) -> Vec<String> {
        skins.iter().enumerate().filter(|(i,_)| !used.contains(i))
            .map(|(_,s)| s.clone()).collect() }
}
pub fn append_unique_and_get_index(target:&mut Vec<String>, obj:&str) -> usize {
    if let Some(i)=target.iter().position(|x| x==obj) { i }
    else { target.push(obj.into()); target.len()-1 } }
/// Remap node indices after removing nodes (recursive slide).
pub fn recursive_slide_node_idx(children:&[usize], old_to_new:&HashMap<usize,usize>)
        -> Vec<usize> {
    children.iter().filter_map(|c| old_to_new.get(c).copied()).collect() }
pub fn slide_map(removed:&[usize], total:usize) -> HashMap<usize,usize> {
    let mut map=HashMap::new(); let mut next=0;
    for i in 0..total { if !removed.contains(&i) { map.insert(i,next); next+=1; } }
    map }
/// GPU instancing: group nodes sharing a mesh; groups of 2+ become
/// EXT_mesh_gpu_instancing with TRANSLATION/ROTATION/SCALE attributes.
#[derive(Debug, Clone, PartialEq)]
pub struct InstancingGroup { pub mesh:usize, pub nodes:Vec<usize>,
    pub attributes:Vec<&'static str> }
pub fn manage_gpu_instancing(node_meshes:&[(usize,usize)], enabled:bool)
        -> Vec<InstancingGroup> {
    if !enabled { return Vec::new(); }
    let mut by_mesh:HashMap<usize,Vec<usize>>=HashMap::new();
    for (node,mesh) in node_meshes { by_mesh.entry(*mesh).or_default().push(*node); }
    let mut groups:Vec<InstancingGroup>=by_mesh.into_iter()
        .filter(|(_,nodes)| nodes.len()>=2)
        .map(|(mesh,nodes)| InstancingGroup{mesh,nodes,
            attributes:vec!["TRANSLATION","ROTATION","SCALE"]}).collect();
    groups.sort_by_key(|g| g.mesh); groups }
pub fn to_reference(index:usize) -> usize { index }
/// Traverse a nested property tree collecting extension names.
#[derive(Debug, Clone, PartialEq)]
pub enum Property { Leaf, Object(Vec<(String,Property)>), Array(Vec<Property>) }
pub fn traverse_extensions(root:&Property) -> Vec<String> {
    let mut out=Vec::new(); traverse_property(root,&mut out); out }
fn traverse_property(node:&Property, out:&mut Vec<String>) {
    match node {
        Property::Object(entries)=>for (k,v) in entries {
            if k=="extensions" { if let Property::Object(exts)=v {
                for (name,_) in exts { if !out.contains(name) { out.push(name.clone()); } } } }
            traverse_property(v,out); },
        Property::Array(items)=>for i in items { traverse_property(i,out); },
        Property::Leaf=>{} } }
pub fn get_key_path<'a>(map:&'a HashMap<String,String>, keypath:&str,
        default:&'a str) -> &'a str { map.get(keypath).map(|s| s.as_str()).unwrap_or(default) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lifecycle_and_instancing() {
        let mut e=GlTF2Exporter::new("4.0",None);
        assert!(e.gltf().is_err());
        e.add_scene("Scene",true).unwrap();
        assert_eq!(e.append_buffer(&[1,2,3]),(0,3));
        assert_eq!(e.finalize_buffer().unwrap(),4);
        assert!(e.add_animation("A").is_err());
        let g=manage_gpu_instancing(&[(0,5),(1,5),(2,6)],true);
        assert_eq!(g.len(),1); assert_eq!(g[0].nodes,vec![0,1]);
    } }

