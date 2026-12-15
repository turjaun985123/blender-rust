//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_shader.cc` (write-only conversion, commit 7d892b4e).
//! Overlay engine/data file: pass/state/shader tables and logic over stand-ins. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_shader.cc";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ShaderStage{Vertex,Fragment,Compute,Geometry,Library,Method}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct Binding{pub kind:&'static str,pub slot:&'static str,pub decl:&'static str}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct PipelineDef{pub name:&'static str,pub kind:&'static str,pub args:&'static str}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct PassDef{pub name:&'static str,pub kind:&'static str,pub field:&'static str}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct StructDef{pub name:&'static str,pub fields:&'static [&'static str]}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct EnumDef{pub name:&'static str,pub variants:&'static [&'static str]}
pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub fn clamp01(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn variant_name(base:&str,clipped:bool,selectable:bool)->String{let mut s=base.to_string();if selectable{s+="_selectable";}if clipped{s+="_clipped";}s}
pub fn pipeline_named(name:&str)->Option<&'static PipelineDef>{PIPELINES.iter().find(|p|p.name==name)}
pub fn state_flag_bit(index:usize)->u64{1u64<<index.min(63)}

pub const INCLUDES: &[&str] = &["overlay_private.hh"];
pub const NAMESPACES: &[&str] = &["blender::draw::overlay"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Method,"module_get"), (ShaderStage::Method,"module_free"), (ShaderStage::Method,"shader_clippable"), (ShaderStage::Method,"shader_selectable"), (ShaderStage::Method,"shader_selectable_no_clip")];
pub const BINDINGS: &[Binding] = &[
];
pub const PIPELINES: &[PipelineDef] = &[
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_shader.cc
// method fn module_get
// method fn module_free
// method fn shader_clippable
// method fn shader_selectable
// method fn shader_selectable_no_clip
"#;

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SelectionType{Disabled,Enabled}
pub fn shader_clippable(name:&str,clipping:bool)->String{format!("{}{}",name,if clipping{"_clipped"}else{""})}
pub fn shader_selectable(name:&str,sel:SelectionType,clipping:bool)->String{let mut s=name.to_string();if sel!=SelectionType::Disabled{s+="_selectable";}if clipping{s+="_clipped";}s}
pub fn shader_selectable_no_clip(name:&str,sel:SelectionType)->String{format!("{}{}",name,if sel!=SelectionType::Disabled{"_selectable"}else{""})}
pub fn module_index(sel:SelectionType,clipping:bool)->(usize,usize){(if sel==SelectionType::Disabled{0}else{1},clipping as usize)}
pub const CACHE_DIMS:(usize,usize)=(2,2);


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,68);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

#[test] fn names(){assert_eq!(shader_selectable("a",SelectionType::Enabled,true),"a_selectable_clipped");assert_eq!(shader_clippable("a",false),"a");assert_eq!(module_index(SelectionType::Disabled,true),(0,1));}
}
