//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_gizmo_light.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_gizmo_light.cc";
pub const ORIGINAL_LINES: u32 = 693;
pub const STATUS: &str = "written-partial: theme colors, RNA foreach-prop binding and constraint target lookup omitted";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0], self.0[1]+o.0[1], self.0[2]+o.0[2]]) }
    pub fn sub(self, o: Self) -> Self { Self([self.0[0]-o.0[0], self.0[1]-o.0[1], self.0[2]-o.0[2]]) }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2] }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self { let l=self.length(); if l>1e-8 { self.scale(1.0/l) } else { Self::ZERO } }
    pub fn distance(self, o: Self) -> f32 { self.sub(o).length() }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal, PassThrough }
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str, pub description: &'static str, pub flags: u32, pub poll: &'static str }
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_INTERNAL: u32 = 1 << 2;
#[derive(Clone, Copy, Debug)]
pub struct GizmoGroupDef { pub idname: &'static str, pub name: &'static str, pub flags: u32, pub space: &'static str, pub region: &'static str }
pub const GGT_PERSISTENT: u32 = 1 << 0;
pub const GGT_3D: u32 = 1 << 1;
pub const GGT_DEPTH_3D: u32 = 1 << 2;
pub const GGT_SCALE: u32 = 1 << 3;
pub const GGT_TOOL_FALLBACK_KEYMAP: u32 = 1 << 4;
#[derive(Clone, Debug)]
pub struct Gizmo { pub type_idname: &'static str, pub location: Vec3, pub scale_basis: f32, pub hidden: bool, pub needs_undo: bool, pub color: [f32;4], pub color_hi: [f32;4], pub line_width: f32, pub draw_style: i32, pub transform_flags: i32, pub operator_idname: Option<&'static str> }
impl Gizmo {
    pub fn new(type_idname: &'static str) -> Self { Self { type_idname, location: Vec3::ZERO, scale_basis: 1.0, hidden: false, needs_undo: false, color: [0.0,0.0,0.0,1.0], color_hi: [1.0,1.0,1.0,1.0], line_width: 1.0, draw_style: 0, transform_flags: 0, operator_idname: None } }
}
pub fn clamp(v: f32, lo: f32, hi: f32) -> f32 { v.max(lo).min(hi) }

pub const SPOT_GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_light_spot",name:"Spot Light Widgets",flags:GGT_PERSISTENT|GGT_3D|GGT_DEPTH_3D,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
pub const POINT_GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_light_point",name:"Point Light Widgets",flags:GGT_PERSISTENT|GGT_3D|GGT_DEPTH_3D,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
pub const AREA_GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_light_area",name:"Area Light Widgets",flags:GGT_PERSISTENT|GGT_3D|GGT_DEPTH_3D,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
pub const TARGET_GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_light_target",name:"Target Light Widgets",flags:GGT_PERSISTENT|GGT_3D,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum LightType { Point, Sun, Spot, Area }
#[derive(Clone,Debug)]
pub struct LightData { pub light_type: LightType, pub location: Vec3, pub direction: Vec3, pub spot_size: f32, pub spot_blend: f32, pub shadow_soft_size: f32, pub area_size: [f32;2], pub area_shape: i32, pub selected: bool, pub show_cone: bool }
impl Default for LightData { fn default()->Self{ Self{light_type:LightType::Spot,location:Vec3::ZERO,direction:Vec3([0.0,0.0,-1.0]),spot_size:0.785,spot_blend:0.15,shadow_soft_size:0.25,area_size:[1.0,1.0],area_shape:0,selected:true,show_cone:true} } }
pub fn spot_radius_at(l:&LightData, dist:f32)->f32{ dist*(l.spot_size*0.5).tan() }
pub fn spot_blend_radius(l:&LightData, dist:f32)->f32{ spot_radius_at(l,dist)*(1.0-clamp(l.spot_blend,0.0,1.0)) }
/// Blend cage matrix <-> spot_blend in [0,1].
pub fn spot_blend_get(l:&LightData)->f32{ l.spot_blend }
pub fn spot_blend_set(l:&mut LightData, v:f32){ l.spot_blend=clamp(v,0.0,1.0); }
pub fn spot_size_set(l:&mut LightData, v:f32){ l.spot_size=clamp(v,0.0,std::f32::consts::PI); }
pub fn light_radius_get(l:&LightData)->f32{ l.shadow_soft_size }
pub fn light_radius_set(l:&mut LightData, v:f32){ l.shadow_soft_size=v.max(0.0); }
pub fn area_size_set(l:&mut LightData, size:[f32;2]){ l.area_size=[size[0].max(0.001),size[1].max(0.001)]; }
#[derive(Clone,Debug,Default)] pub struct SpotGroup { pub angle: Option<Gizmo>, pub blend: Option<Gizmo>, pub distance: Option<Gizmo> }
impl SpotGroup {
    pub fn setup(&mut self){ for slot in [&mut self.angle,&mut self.blend] { let mut gz=Gizmo::new("GIZMO_GT_cage_2d"); gz.draw_style=2; gz.needs_undo=true; *slot=Some(gz); }
        let mut d=Gizmo::new("GIZMO_GT_arrow_3d"); d.transform_flags=2; d.needs_undo=true; self.distance=Some(d); }
    pub fn refresh(&mut self, l:&LightData){ let show=l.selected&&l.light_type==LightType::Spot;
        for gz in [&mut self.angle,&mut self.blend,&mut self.distance].into_iter().flatten() { gz.hidden=!show; gz.location=l.location; } }
    pub fn draw_prepare(&mut self, l:&LightData, dist:f32){
        if let Some(gz)=&mut self.angle { gz.scale_basis=spot_radius_at(l,dist); }
        if let Some(gz)=&mut self.blend { gz.scale_basis=spot_blend_radius(l,dist); } }
}
pub fn spot_poll(active:LightType)->bool{ active==LightType::Spot }
#[derive(Clone,Debug,Default)] pub struct PointGroup { pub radius: Option<Gizmo> }
impl PointGroup {
    pub fn setup(&mut self){ let mut gz=Gizmo::new("GIZMO_GT_cage_2d"); gz.draw_style=2; gz.needs_undo=true; self.radius=Some(gz); }
    pub fn draw_prepare(&mut self, l:&LightData){ if let Some(gz)=&mut self.radius { gz.hidden=!(l.selected&&l.light_type==LightType::Point); gz.location=l.location; gz.scale_basis=l.shadow_soft_size.max(0.001); } }
}
pub fn point_poll(active:LightType)->bool{ active==LightType::Point }
#[derive(Clone,Debug,Default)] pub struct AreaGroup { pub cage: Option<Gizmo> }
impl AreaGroup {
    pub fn setup(&mut self){ let mut gz=Gizmo::new("GIZMO_GT_cage_3d"); gz.transform_flags=1; gz.needs_undo=true; self.cage=Some(gz); }
    pub fn refresh(&mut self, l:&LightData){ if let Some(gz)=&mut self.cage { gz.hidden=!(l.selected&&l.light_type==LightType::Area); gz.location=l.location; gz.scale_basis=l.area_size[0].max(l.area_size[1]); } }
}
pub fn area_poll(active:LightType)->bool{ active==LightType::Area }
#[derive(Clone,Debug,Default)] pub struct TargetGroup { pub target: Option<Gizmo> }
impl TargetGroup {
    pub fn setup(&mut self){ let mut gz=Gizmo::new("GIZMO_GT_move_3d"); gz.scale_basis=0.06; gz.needs_undo=true; gz.operator_idname=Some("TRANSFORM_OT_translate"); self.target=Some(gz); }
    pub fn draw_prepare(&mut self, l:&LightData, target:Vec3){ if let Some(gz)=&mut self.target { gz.hidden=!l.selected; gz.location=target; } }
}
pub fn target_poll(has_light_target_constraint:bool)->bool{ has_light_target_constraint }
#[cfg(test)] mod tests { use super::*;
 #[test] fn spot_math(){ let l=LightData::default(); assert!(spot_radius_at(&l,2.0)>0.8); assert!(spot_blend_radius(&l,2.0)<spot_radius_at(&l,2.0)); }
 #[test] fn clamps(){ let mut l=LightData::default(); spot_blend_set(&mut l,2.0); assert_eq!(l.spot_blend,1.0); }
}
