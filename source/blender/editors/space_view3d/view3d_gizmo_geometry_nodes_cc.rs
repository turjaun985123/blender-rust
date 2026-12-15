//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_gizmo_geometry_nodes.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_gizmo_geometry_nodes.cc";
pub const ORIGINAL_LINES: u32 = 1138;
pub const STATUS: &str = "written-partial: evaluated geometry set traversal, node-tree write-back and theme lookup omitted";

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

pub const GROUP: GizmoGroupDef = GizmoGroupDef{idname:"VIEW3D_GGT_geometry_nodes",name:"Geometry Nodes Widgets",flags:GGT_PERSISTENT|GGT_3D,space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW"};
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GizmoKind { Float, Int, Vector, Transform, Dial, Arrow, Move }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GizmoColor { Primary, Secondary, X, Y, Z }
pub fn theme_color_id(c:GizmoColor)->&'static str{ match c {GizmoColor::Primary=>"TH_GIZMO_PRIMARY",GizmoColor::Secondary=>"TH_GIZMO_SECONDARY",GizmoColor::X=>"TH_AXIS_X",GizmoColor::Y=>"TH_AXIS_Y",GizmoColor::Z=>"TH_AXIS_Z"} }
pub fn axis_theme_color_id(axis:usize)->&'static str{ ["TH_AXIS_X","TH_AXIS_Y","TH_AXIS_Z"][axis.min(2)] }
pub fn axis_colors(axis:usize)->([f32;4],[f32;4]){
    let base=[[0.9,0.2,0.2],[0.2,0.8,0.2],[0.2,0.4,0.9]][axis.min(2)];
    ([base[0],base[1],base[2],0.6],[base[0],base[1],base[2],1.0]) }
#[derive(Clone,Debug)]
pub struct NodeGizmoStorage { pub kind: GizmoKind, pub color_id: GizmoColor, pub draw_style: i32, pub screen_space: bool, pub value_float: f32, pub value_int: i32, pub value_vec: Vec3, pub transform: [[f32;4];4], pub used: [bool;3] }
impl Default for NodeGizmoStorage { fn default()->Self{ Self{kind:GizmoKind::Float,color_id:GizmoColor::Primary,draw_style:0,screen_space:false,value_float:0.0,value_int:0,value_vec:Vec3::ZERO,transform:identity(),used:[true;3]} } }
pub fn identity()->[[f32;4];4]{ [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]] }
pub fn matrix_location(m:&[[f32;4];4])->Vec3{ Vec3([m[3][0],m[3][1],m[3][2]]) }
/// Orthonormalize rotation columns while keeping the Z axis direction.
pub fn make_orthonormal_keep_z(m:&mut [[f32;4];4]){
    let z=Vec3([m[2][0],m[2][1],m[2][2]]).normalized();
    let x_raw=Vec3([m[0][0],m[0][1],m[0][2]]);
    let x=x_raw.sub(z.scale(x_raw.dot(z))).normalized();
    let y=Vec3([z.0[1]*x.0[2]-z.0[2]*x.0[1], z.0[2]*x.0[0]-z.0[0]*x.0[2], z.0[0]*x.0[1]-z.0[1]*x.0[0]]);
    for i in 0..3 { m[0][i]=x.0[i]; m[1][i]=y.0[i]; m[2][i]=z.0[i]; } }
#[derive(Clone,Debug,Default)]
pub struct GeometryNodesGroup { pub gizmos: Vec<Gizmo>, pub storages: Vec<NodeGizmoStorage>, pub interacting: Option<usize> }
pub fn poll(has_evaluated_geometry_nodes:bool, gizmos_enabled:bool)->bool{ has_evaluated_geometry_nodes&&gizmos_enabled }
impl GeometryNodesGroup {
    pub fn setup(&mut self){ self.gizmos.clear(); self.storages.clear(); }
    pub fn is_interacting(&self, index:usize)->bool{ self.interacting==Some(index) }
    /// Rebuild gizmos from evaluated node storage. Transform gizmos expand
    /// to per-axis translation/rotation/scale handles honoring used flags.
    pub fn refresh(&mut self, storages:&[NodeGizmoStorage]){
        self.gizmos.clear(); self.storages=storages.to_vec();
        for s in storages {
            match s.kind {
                GizmoKind::Transform=>{
                    for axis in 0..3 {
                        for (kind,lw) in [("GIZMO_GT_arrow_3d",2.0f32),("GIZMO_GT_dial_3d",3.0),("GIZMO_GT_arrow_3d",2.0)] {
                            let mut gz=Gizmo::new(kind); gz.hidden=!s.used[axis]; gz.line_width=lw;
                            let (c,hi)=axis_colors(axis); gz.color=c; gz.color_hi=hi;
                            gz.location=matrix_location(&s.transform); self.gizmos.push(gz);
                        }
                    }
                }
                GizmoKind::Float|GizmoKind::Int=>{
                    let mut gz=Gizmo::new("GIZMO_GT_arrow_3d"); gz.draw_style=s.draw_style; gz.line_width=1.0;
                    gz.location=matrix_location(&s.transform); self.gizmos.push(gz); }
                GizmoKind::Vector=>{
                    let mut gz=Gizmo::new("GIZMO_GT_move_3d"); gz.line_width=2.0;
                    gz.location=matrix_location(&s.transform).add(s.value_vec); self.gizmos.push(gz); }
                GizmoKind::Dial=>{
                    let mut gz=Gizmo::new("GIZMO_GT_dial_3d"); gz.line_width=2.0;
                    gz.location=matrix_location(&s.transform); self.gizmos.push(gz); }
                GizmoKind::Arrow|GizmoKind::Move=>{
                    let mut gz=Gizmo::new(if s.kind==GizmoKind::Arrow {"GIZMO_GT_arrow_3d"} else {"GIZMO_GT_move_3d"});
                    gz.draw_style=s.draw_style; gz.location=matrix_location(&s.transform); self.gizmos.push(gz); }
            }
        }
    }
    pub fn draw_prepare(&mut self){ for gz in &mut self.gizmos { if gz.hidden { gz.color[3]=0.0; } } }
}
/// Offset property write-back into node storage values.
pub fn offset_set(s:&mut NodeGizmoStorage, v:f32){
    match s.kind { GizmoKind::Int=>s.value_int=v.round() as i32, GizmoKind::Float=>s.value_float=v, _=>{} } }
pub fn offset_get(s:&NodeGizmoStorage)->f32{ match s.kind { GizmoKind::Int=>s.value_int as f32, _=>s.value_float } }
pub fn find_direct_transform<'a>(storages:&'a [NodeGizmoStorage], index:usize)->Option<&'a [[f32;4];4]>{
    storages.get(index).map(|s|&s.transform) }
pub fn has_nested_transform(storages:&[NodeGizmoStorage])->bool{ storages.len()>1 }
#[cfg(test)] mod tests { use super::*;
 #[test] fn transform_expands(){ let mut g=GeometryNodesGroup::default(); let s=NodeGizmoStorage{kind:GizmoKind::Transform,used:[true,false,true],..Default::default()}; g.refresh(&[s]); assert_eq!(g.gizmos.len(),9); assert_eq!(g.gizmos.iter().filter(|z|z.hidden).count(),3); }
 #[test] fn orthonormal(){ let mut m=identity(); m[0]=[2.0,0.5,0.0,0.0]; make_orthonormal_keep_z(&mut m); let x=Vec3([m[0][0],m[0][1],m[0][2]]); assert!((x.length()-1.0).abs()<1e-5); }
}
