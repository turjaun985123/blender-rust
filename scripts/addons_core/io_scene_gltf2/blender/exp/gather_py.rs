//! Top-level glTF gathering: scene, nodes and animations.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/gather.py";
pub const ORIGINAL_LINES: u32 = 182;
pub const STATUS: &str = "written-partial: bpy scene/vtree construction and filtering omitted; scene assembly planning implemented";

#[derive(Debug, Clone, PartialEq)]
pub struct SceneObject { pub name:String, pub kind:String, pub parent:Option<String>,
    pub is_bone:bool, pub is_instance:bool }
#[derive(Debug, Clone, PartialEq)]
pub struct GatheredScene { pub name:String, pub roots:Vec<String>,
    pub cameras:Vec<String>, pub lights:Vec<String>, pub meshes:Vec<String>,
    pub materials:Vec<String>, pub center_offset:[f64;3] }
pub const CENTER_MODES: &[&str] = &["WORLD_ORIGIN","CENTER_MASS","OBJECT_POSITION","INSTANCE_OFFSET"];
pub fn collection_center(mode:&str, positions:&[[f64;3]], object_pos:[f64;3]) -> [f64;3] {
    match mode {
        "CENTER_MASS" if !positions.is_empty() => {
            let n=positions.len() as f64;
            [positions.iter().map(|p|p[0]).sum::<f64>()/n,
             positions.iter().map(|p|p[1]).sum::<f64>()/n,
             positions.iter().map(|p|p[2]).sum::<f64>()/n] }
        "OBJECT_POSITION"|"INSTANCE_OFFSET" => object_pos,
        _ => [0.0,0.0,0.0],
    } }
/// Roots after optional hierarchy flattening; armature-object removal
/// promotes bones to roots.
pub fn gather_scene(name:&str, objects:&[SceneObject], flatten_obj:bool,
        flatten_bones:bool, armature_remove:bool, center_mode:&str,
        positions:&[[f64;3]], center_object:[f64;3]) -> GatheredScene {
    let roots=objects.iter().filter(|o| {
        o.parent.is_none() || flatten_obj
            || (o.is_bone && (flatten_bones||armature_remove))
    }).map(|o| o.name.clone()).collect();
    let pick=|kind:&str| objects.iter().filter(|o| o.kind==kind)
        .map(|o| o.name.clone()).collect::<Vec<_>>();
    GatheredScene{name:name.into(),roots,cameras:pick("CAMERA"),lights:pick("LIGHT"),
        meshes:pick("MESH"),materials:pick("MATERIAL"),
        center_offset:collection_center(center_mode,positions,center_object)} }
pub fn gather_gltf2(active_scene:&str, scenes:&[GatheredScene]) -> Option<&GatheredScene> {
    scenes.iter().find(|s| s.name==active_scene).or_else(|| scenes.first()) }
pub fn gather_name(scene:&GatheredScene) -> &str { &scene.name }
pub fn gather_extras(enabled:bool, extras:Option<String>) -> Option<String> {
    if enabled {extras} else {None} }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn center_mass() {
        assert_eq!(collection_center("CENTER_MASS",&[[0.0,0.0,0.0],[2.0,4.0,6.0]],[9.0;3]),
                   [1.0,2.0,3.0]); } }

