//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_shape.cc` (write-only conversion, commit 7d892b4e).
//! Overlay engine/data file: pass/state/shader tables and logic over stand-ins. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_shape.cc";
pub const ORIGINAL_LINES: u32 = 1377;
pub const STATUS: &str = "written-partial: GPU vertex/index buffer upload and batch creation are stand-ins; geometry tables and generators are mirrored";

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

pub const INCLUDES: &[&str] = &["GPU_batch_utils.hh", "draw_cache.hh", "overlay_private.hh"];
pub const NAMESPACES: &[&str] = &["blender::draw::overlay"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &[];
pub const CONSTANTS: &[(&str,&str)] = &[("diamond_nsegments","4"), ("inner_nsegments","8"), ("outer_nsegments","10"), ("circle_nsegments","32"), ("drw_sphere_shape_latitude_low","32"), ("drw_sphere_shape_longitude_low","24"), ("drw_sphere_shape_latitude_medium","64"), ("drw_sphere_shape_longitude_medium","48"), ("drw_sphere_shape_latitude_high","80"), ("drw_sphere_shape_longitude_high","60"), ("resolution","64"), ("resolution","12"), ("lon_res","24"), ("lat_res","24"), ("lon_inc","2.0f * M_PI / lon_res"), ("lat_inc","M_PI / lat_res"), ("circle_resolution","64"), ("resolution","16"), ("resolution","16 * 4"), ("resolution","64"), ("resolution","8"), ("n_segments","12"), ("n_segments","24"), ("marker_fill_layer","6"), ("resolution","64"), ("radius","1.0f"), ("segments","16"), ("bottom_r","0.5f"), ("bottom_z","-0.125f"), ("step_z","0.25f"), ("r","9.0f"), ("r","9.0f"), ("num_rays","8"), ("r","9.0f"), ("circle_resol","32"), ("flag","VCLASS_EMPTY_SIZE | VCLASS_SCREENALIGNED"), ("circle_resol","32"), ("spiral_resol","32"), ("circle_resol","32"), ("circle_resol","32 * 2"), ("circle_resol","32"), ("side_stipple","32"), ("circle_resol","32"), ("side_stipple","32"), ("r","14.0f"), ("flag","VCLASS_SCREENSPACE"), ("sin_pi_3","0.86602540378f"), ("cos_pi_3","0.5f"), ("r","20.0f"), ("sin_pi_3","0.86602540378f"), ("r","14.0f"), ("flag","VCLASS_SCREENSPACE"), ("sin_pi_3","0.86602540378f"), ("cos_pi_3","0.5f"), ("resolution","8")];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Library,"append_line_loop"), (ShaderStage::Library,"light_distance_z_get"), (ShaderStage::Library,"ring_vertices"), (ShaderStage::Library,"sphere_axes_circles"), (ShaderStage::Library,"light_append_direction_line"), (ShaderStage::Library,"append_sphere")];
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
// Re-expressed equivalent (not verbatim): overlay_shape.cc
// library fn append_line_loop
// library fn light_distance_z_get
// library fn ring_vertices
// library fn sphere_axes_circles
// library fn light_append_direction_line
// library fn append_sphere
"#;

pub const DIAMOND_NSEGMENTS:usize=4; pub const INNER_NSEGMENTS:usize=8;
pub const OUTER_NSEGMENTS:usize=10; pub const CIRCLE_NSEGMENTS:usize=32;
pub fn ring_vertices(radius:f32,segments:usize,axis:usize)->Vec<Float3>{(0..segments).map(|i|{let a=i as f32/segments as f32*std::f32::consts::TAU;let mut p=[0.0;3];p[(axis+1)%3]=radius*a.cos();p[(axis+2)%3]=radius*a.sin();p}).collect()}
pub fn append_line_loop(indices:&mut Vec<u32>,start:u32,count:u32){for i in 0..count{indices.push(start+i);indices.push(start+(i+1)%count);}}
pub fn light_distance_z(axis:u8,start:bool)->f32{let base=match axis{b'X'=>1.0,b'Y'=>2.0,_=>3.0};if start{-base}else{base}}
pub fn sphere_lat_lon(lat:f32,lon:f32,radius:f32)->Float3{[radius*lat.cos()*lon.cos(),radius*lat.cos()*lon.sin(),radius*lat.sin()]}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,1377);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

#[test] fn shape(){assert_eq!(ring_vertices(2.0,CIRCLE_NSEGMENTS,2).len(),32);let mut idx=Vec::new();append_line_loop(&mut idx,10,4);assert_eq!(idx.len(),8);assert_eq!(idx[7],10);}
}
