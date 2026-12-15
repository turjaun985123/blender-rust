//! Planning scene-level animations across objects, armatures and data.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/scene_animation.py";
pub const ORIGINAL_LINES: u32 = 273;
pub const STATUS: &str = "written-partial: bpy scene/action/NLA traversal and per-object gather calls omitted; animation planning implemented";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimKind { Object, Armature, ShapeKeys, Material, Light, Camera, Extras }
#[derive(Debug, Clone, PartialEq)]
pub struct AnimSource { pub name:String, pub kind:AnimKind, pub action:Option<String>,
    pub range:(f64,f64), pub split_object:bool }
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedAnimation { pub name:String, pub sources:Vec<String>,
    pub start:f64, pub end:f64, pub slide_to_zero:bool }
/// Merge sources into animations: split-per-object keeps each source
/// separate, otherwise sources sharing an action merge into one
/// animation spanning the union range. GN instances and removed
/// armature objects are excluded by the caller via `excluded`.
pub fn gather_scene_animations(sources:&[AnimSource], excluded:&[&str],
        slide_to_zero:bool, morph_anim:bool) -> Vec<PlannedAnimation> {
    let mut out:Vec<PlannedAnimation>=Vec::new();
    for s in sources {
        if excluded.contains(&s.name.as_str()) { continue; }
        if s.kind==AnimKind::ShapeKeys && !morph_anim { continue; }
        let key = if s.split_object { s.name.clone() }
                  else { s.action.clone().unwrap_or_else(|| s.name.clone()) };
        if let Some(p)=out.iter_mut().find(|p| p.name==key) {
            p.sources.push(s.name.clone());
            p.start=p.start.min(s.range.0); p.end=p.end.max(s.range.1);
        } else {
            out.push(PlannedAnimation{name:key,sources:vec![s.name.clone()],
                start:s.range.0,end:s.range.1,slide_to_zero});
        }
    }
    out.retain(|p| p.end>=p.start);
    out
}
pub fn extra_animation_name(action:&str) -> String { format!("Extra {action}") }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn merge_by_action() {
        let s=vec![AnimSource{name:"Cube".into(),kind:AnimKind::Object,action:Some("Walk".into()),range:(0.0,10.0),split_object:false},
                   AnimSource{name:"Arm".into(),kind:AnimKind::Armature,action:Some("Walk".into()),range:(5.0,20.0),split_object:false},
                   AnimSource{name:"GN Instance".into(),kind:AnimKind::Object,action:Some("Walk".into()),range:(0.0,1.0),split_object:false}];
        let p=gather_scene_animations(&s,&["GN Instance"],true,true);
        assert_eq!(p.len(),1); assert_eq!((p[0].start,p[0].end),(0.0,20.0));
    } }

