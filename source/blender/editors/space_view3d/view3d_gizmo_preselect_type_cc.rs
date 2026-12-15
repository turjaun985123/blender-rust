// Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_gizmo_preselect_type.cc` (write-only conversion).
// Self-contained: local stand-in types model the operator/gizmo logic;
// live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_gizmo_preselect_type.cc";
pub const ORIGINAL_LINES: u32 = 614;
pub const STATUS: &str = "written-partial: GPU drawing, mesh raycast picking and tool-settings lookup omitted";

#[derive(Clone, Copy, Debug, PartialEq, Default)]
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

pub const ELEM_TYPE: &str = "GIZMO_GT_mesh_preselect_elem_3d";
pub const EDGERING_TYPE: &str = "GIZMO_GT_mesh_preselect_edgering_3d";
/// RNA properties (int, default -1, range -1..INT_MAX).
pub const ELEM_PROPS: &[&str] = &["object_index","vert_index","edge_index","face_index"];
pub const EDGERING_PROPS: &[&str] = &["object_index","edge_index"];
#[derive(Clone,Debug,Default)]
pub struct MeshElemGizmo3D { pub object_index:i32, pub vert_index:i32, pub edge_index:i32, pub face_index:i32, pub center:Vec3, pub radius:f32 }
impl MeshElemGizmo3D {
    pub fn new()->Self{ Self{object_index:-1,vert_index:-1,edge_index:-1,face_index:-1,center:Vec3::ZERO,radius:0.0} }
    pub fn clear(&mut self){ *self=Self::new(); }
    pub fn is_active(&self)->bool{ self.object_index>=0 && (self.vert_index>=0||self.edge_index>=0||self.face_index>=0) }
    pub fn poll_for_draw(&self, edit_mesh:bool)->bool{ edit_mesh && self.is_active() }
    pub fn test_select(&self, mval:[f32;2], center_screen:[f32;2])->i32{
        if !self.is_active(){return -1;}
        let d=((mval[0]-center_screen[0]).powi(2)+(mval[1]-center_screen[1]).powi(2)).sqrt();
        if d<=self.radius.max(6.0) {0} else {-1} }
    pub fn invoke(&self)->OpStatus{ if self.is_active(){OpStatus::Finished}else{OpStatus::Cancelled} }
}
#[derive(Clone,Debug,Default)]
pub struct MeshEdgeRingGizmo3D { pub object_index:i32, pub edge_index:i32, pub ring:Vec<Vec3>, pub cuts:i32 }
impl MeshEdgeRingGizmo3D {
    pub fn new()->Self{ Self{object_index:-1,edge_index:-1,ring:Vec::new(),cuts:1} }
    pub fn clear(&mut self){ *self=Self::new(); }
    pub fn is_active(&self)->bool{ self.object_index>=0 && self.edge_index>=0 }
    pub fn preview_cuts(&self, tool_cuts:i32)->i32{ tool_cuts.max(1) }
    pub fn test_select(&self, mval:[f32;2], ring_screen:&[[f32;2]])->i32{
        if !self.is_active(){return -1;}
        for (i,p) in ring_screen.iter().enumerate() {
            let d=((mval[0]-p[0]).powi(2)+(mval[1]-p[1]).powi(2)).sqrt();
            if d<=8.0 { return i as i32; }
        } -1 }
    pub fn invoke(&self)->OpStatus{ if self.is_active(){OpStatus::Finished}else{OpStatus::Cancelled} }
}
pub fn loopcut_preview_cuts(toolsettings_cuts:i32)->i32{ toolsettings_cuts.clamp(1,1000) }
pub fn gizmotypes()->[&'static str;2]{ [ELEM_TYPE,EDGERING_TYPE] }
pub fn get_active(elem:&MeshElemGizmo3D)->(i32,i32,i32,i32){ (elem.object_index,elem.vert_index,elem.edge_index,elem.face_index) }
pub fn clear_active(elem:&mut MeshElemGizmo3D){ elem.clear(); }
#[cfg(test)] mod tests { use super::*;
 #[test] fn elem_state(){ let mut g=MeshElemGizmo3D::new(); assert!(!g.is_active()); g.object_index=0; g.vert_index=3; assert!(g.poll_for_draw(true)); clear_active(&mut g); assert!(!g.is_active()); }
 #[test] fn cuts(){ assert_eq!(loopcut_preview_cuts(0),1); }
}
