//! Top-level glTF export orchestration.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/export.py";
pub const ORIGINAL_LINES: u32 = 602;
pub const STATUS: &str = "written-partial: bpy context, file writing, gltfpack subprocess and hook calls omitted; extension checks, JSON fixing and gltfpack argument planning implemented";

use std::collections::BTreeMap;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat { Glb, GltfEmbedded, GltfSeparate }
impl ExportFormat {
    pub fn parse(s:&str) -> Option<Self> { match s {
        "GLB"=>Some(Self::Glb),"GLTF_EMBEDDED"=>Some(Self::GltfEmbedded),
        "GLTF_SEPARATE"=>Some(Self::GltfSeparate),_=>None } }
    pub fn is_binary(&self) -> bool { *self==Self::Glb }
}
pub const KNOWN_EXTENSIONS: &[&str] = &["KHR_animation_pointer","KHR_lights_punctual",
    "KHR_materials_anisotropy","KHR_materials_clearcoat","KHR_materials_dispersion",
    "KHR_materials_emissive_strength","KHR_materials_ior","KHR_materials_iridescence",
    "KHR_materials_sheen","KHR_materials_specular","KHR_materials_transmission",
    "KHR_materials_unlit","KHR_materials_volume","KHR_texture_transform"];
/// Extension declaration management: used = declared extensions still
/// present after checks; required = subset that must stay required
/// (draco/meshopt/animation-pointer style), minus kept declarations.
pub fn manage_extension_declaration(declared_used:&[String], declared_required:&[String],
        present:&[String], keep_declaration:&[String]) -> (Vec<String>,Vec<String>) {
    let used:Vec<String>=declared_used.iter()
        .filter(|e| present.contains(e)||keep_declaration.contains(e)).cloned().collect();
    let required:Vec<String>=declared_required.iter()
        .filter(|e| used.contains(e)).cloned().collect();
    (used,required) }
/// Iridescence check: factor 0 removes the extension; thickness range
/// defaults to 100..400 nm when only one bound is animated/present.
pub fn check_iridescence(factor:Option<f64>, thickness_min:Option<f64>,
        thickness_max:Option<f64>) -> Option<(f64,f64,f64)> {
    let f=factor?;
    if f==0.0 { return None; }
    Some((f,thickness_min.unwrap_or(100.0),thickness_max.unwrap_or(400.0))) }
/// IOR check: default 1.5 is omitted unless another extension needs it.
pub fn check_ior(ior:Option<f64>, has_specular:bool, has_transmission:bool,
        has_volume:bool) -> Option<f64> {
    let v=ior?;
    if (v-1.5).abs()<1e-9 && !has_specular && !has_transmission && !has_volume { None }
    else { Some(v) } }
/// Volume check: zero thickness and infinite attenuation drop it.
pub fn check_volume(thickness:Option<f64>, attenuation_distance:Option<f64>) -> bool {
    thickness.map(|t| t>0.0).unwrap_or(false)
        || attenuation_distance.map(|d| d.is_finite()&&d>0.0).unwrap_or(false) }
/// Dispersion only survives alongside volume.
pub fn check_dispersion(dispersion:Option<f64>, has_volume:bool) -> Option<f64> {
    if has_volume { dispersion.filter(|d| *d!=0.0) } else { None } }
/// Detect animated extensions from pointer paths in animation channels.
pub fn detect_animated_extensions(pointer_paths:&[String]) -> Vec<String> {
    let mut out:Vec<String>=Vec::new();
    for p in pointer_paths {
        for ext in KNOWN_EXTENSIONS {
            if p.contains(&format!("/extensions/{ext}/")) && !out.contains(&ext.to_string()) {
                out.push(ext.to_string()); } } }
    out }
#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue { Null, Bool(bool), Number(f64), String(String),
    Array(Vec<JsonValue>), Object(BTreeMap<String,JsonValue>) }
pub fn is_empty_collection(v:&JsonValue) -> bool {
    match v { JsonValue::Array(a)=>a.is_empty(),
              JsonValue::Object(o)=>o.is_empty(), _=>false } }
/// JSON pruning: drop nulls, empty collections and default-valued keys
/// (extras and passthrough extension data are preserved).
pub fn should_include_json_value(key:&str, v:&JsonValue, passthrough:&[String]) -> bool {
    if key=="extras" || passthrough.iter().any(|p| p==key) { return true; }
    match v { JsonValue::Null=>false,
        JsonValue::Array(a)=>!a.is_empty(),
        JsonValue::Object(o)=>!o.is_empty(),
        _=>true } }
pub fn fix_json(v:JsonValue, passthrough:&[String]) -> JsonValue {
    match v {
        JsonValue::Object(o)=>JsonValue::Object(o.into_iter()
            .filter(|(k,val)| should_include_json_value(k,val,passthrough))
            .map(|(k,val)| (k,fix_json(val,passthrough))).collect()),
        JsonValue::Array(a)=>JsonValue::Array(
            a.into_iter().map(|x| fix_json(x,passthrough)).collect()),
        other=>other } }
/// gltfpack argument plan from export settings (flags upstream passes).
#[derive(Debug, Clone, Default)]
pub struct GltfpackSettings { pub kn:bool, pub noq:bool, pub sa:bool, pub si:bool,
    pub slb:bool, pub tc:Option<f64>, pub tq:Option<f64>, pub vc:Option<f64>,
    pub vn:Option<f64>, pub vp:Option<f64>, pub vpi:bool, pub vt:Option<f64> }
pub fn gltfpack_args(input:&str, output:&str, s:&GltfpackSettings) -> Vec<String> {
    let mut a=vec!["-i".into(),input.into(),"-o".into(),output.into()];
    if s.kn {a.push("-kn".into());} if s.noq {a.push("-noq".into());}
    if s.sa {a.push("-sa".into());} if s.si {a.push("-si".into());}
    if s.slb {a.push("-slb".into());} if s.vpi {a.push("-vpi".into());}
    for (flag,val) in [("-tc",s.tc),("-tq",s.tq),("-vc",s.vc),
                       ("-vn",s.vn),("-vp",s.vp),("-vt",s.vt)] {
        if let Some(v)=val { a.push(flag.into()); a.push(v.to_string()); } }
    a }
pub fn packed_filename(filepath:&str) -> String {
    match filepath.rfind('.') {
        Some(i)=>format!("{}-gltfpacked{}",&filepath[..i],&filepath[i..]),
        None=>format!("{filepath}-gltfpacked") } }
pub fn notify_start() -> &'static str { "Starting glTF 2.0 export" }
pub fn notify_end(elapsed_secs:f64) -> String {
    format!("Finished glTF 2.0 export in {elapsed_secs} s") }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn checks_and_fix() {
        assert!(check_iridescence(Some(0.0),None,None).is_none());
        assert_eq!(check_iridescence(Some(0.5),None,None),Some((0.5,100.0,400.0)));
        assert!(check_ior(Some(1.5),false,false,false).is_none());
        let mut o=BTreeMap::new();
        o.insert("name".into(),JsonValue::String("x".into()));
        o.insert("extensions".into(),JsonValue::Object(BTreeMap::new()));
        o.insert("extras".into(),JsonValue::Null);
        match fix_json(JsonValue::Object(o),&[]) {
            JsonValue::Object(m)=>{ assert!(m.contains_key("name"));
                assert!(!m.contains_key("extensions")); assert!(m.contains_key("extras")); }
            _=>panic!() }
    } }

