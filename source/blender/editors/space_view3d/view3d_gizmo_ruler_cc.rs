//! Rust equivalent of upstream `source/blender/editors/space_view3d/view3d_gizmo_ruler.cc` (write-only conversion).
//! Self-contained: local stand-in types model the operator/gizmo logic;
//! live context, RNA and GPU integration are named in STATUS omissions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_gizmo_ruler.cc";
pub const ORIGINAL_LINES: u32 = 1499;
pub const STATUS: &str = "written-partial: GPU/BLF drawing, snap raycasting, annotation (gpencil) storage and modal event handling omitted";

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

pub const GROUP_ID: &str = "VIEW3D_GGT_ruler";
pub const ITEM_TYPE: &str = "VIEW3D_GT_ruler_item";
pub const OPERATORS: &[OperatorDef] = &[
 OperatorDef{idname:"VIEW3D_OT_ruler_add",name:"Ruler Add",description:"Add ruler",flags:0,poll:"view3d_ruler"},
 OperatorDef{idname:"VIEW3D_OT_ruler_remove",name:"Ruler Remove",description:"Remove ruler",flags:0,poll:"view3d_ruler"},
];
pub const MVAL_MAX_PX_DIST: f32 = 12.0;
pub const RULER_PICK_DIST: f32 = 12.0;
pub const PART_LINE: i32 = 0xff;
pub const RULERITEM_USE_ANGLE: u32 = 1<<0;
pub const RULERITEM_USE_ANGLE_ACTIVE: u32 = 1<<1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum RulerState { Normal=0, Drag=1 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ConstrainAxis { None=-1, X=0, Y=1, Z=2 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ConstrainMode { Off=0, Mode1=1, Mode2=2 }
#[derive(Clone,Debug)]
pub struct RulerItem { pub co:[Vec3;3], pub flag:u32, pub raycast_dir:i32, pub snap_type:[i32;3] }
impl RulerItem {
    pub fn new(a:Vec3,b:Vec3)->Self{ Self{co:[a,b,b],flag:0,raycast_dir:0,snap_type:[0;3]} }
    pub fn use_angle(&self)->bool{ self.flag&RULERITEM_USE_ANGLE!=0 }
    pub fn length(&self)->f32{ self.co[0].distance(self.co[2]) }
    pub fn angle(&self)->f32{
        let a=self.co[0].sub(self.co[1]).normalized(); let b=self.co[2].sub(self.co[1]).normalized();
        clamp(a.dot(b),-1.0,1.0).acos() }
    pub fn as_string(&self, prec:usize, unit_system_none:bool)->String{
        if self.use_angle() { let deg=self.angle().to_degrees(); if unit_system_none { format!("{:.*}\u{b0}",prec,deg) } else { format!("{:.*} deg",prec,deg) } }
        else if unit_system_none { format!("{:.*}",prec,self.length()) } else { format!("{:.*} m",prec,self.length()) } }
}
#[derive(Clone,Debug)]
pub struct RulerInfo { pub items:Vec<RulerItem>, pub active:Option<usize>, pub state:RulerState, pub constrain_axis:ConstrainAxis, pub constrain_mode:ConstrainMode, pub snap:bool }
impl Default for RulerInfo { fn default()->Self{ Self{items:Vec::new(),active:None,state:RulerState::Normal,constrain_axis:ConstrainAxis::None,constrain_mode:ConstrainMode::Off,snap:false} } }
impl RulerInfo {
    pub fn add(&mut self, a:Vec3, b:Vec3)->usize{ self.items.push(RulerItem::new(a,b)); self.active=Some(self.items.len()-1); self.items.len()-1 }
    pub fn remove(&mut self, index:usize)->bool{ if index>=self.items.len(){return false;} self.items.remove(index);
        self.active=match self.active { Some(a) if a==index=>None, Some(a) if a>index=>Some(a-1), other=>other }; true }
    pub fn state_set(&mut self, s:RulerState){ self.state=s; }
    pub fn check_for_operator(&self)->bool{ self.active.is_some() }
    /// Pick nearest point within RULER_PICK_DIST px of projected coords.
    pub fn pick(&self, projected:&[[[f32;2];3]], mval:[f32;2])->Option<(usize,i32)>{
        let mut best:Option<(usize,i32)>=None; let mut best_d=RULER_PICK_DIST*RULER_PICK_DIST;
        for (i,item) in self.items.iter().enumerate() {
            let n=if item.use_angle(){3}else{2};
            let idxs:[usize;3]=if item.use_angle(){[0,1,2]}else{[0,2,2]};
            for k in 0..n { let p=projected[i][idxs[k]];
                let d=(p[0]-mval[0]).powi(2)+(p[1]-mval[1]).powi(2);
                if d<best_d { best_d=d; best=Some((i,idxs[k] as i32)); } }
        } best }
    pub fn to_gpencil(&self)->Vec<[Vec3;3]>{ self.items.iter().map(|i|i.co).collect() }
    pub fn from_gpencil(&mut self, strokes:&[[Vec3;3]]){ self.items=strokes.iter().map(|s|{let mut it=RulerItem::new(s[0],s[2]); it.co=*s; it}).collect(); }
    pub fn remove_by_layer(&mut self){ self.items.clear(); self.active=None; }
}
#[derive(Clone,Debug)] pub struct RulerInteraction { pub co_index:i32, pub drag_start:Vec3 }
pub fn constrain_point(start:Vec3, current:Vec3, axis:ConstrainAxis)->Vec3{
    match axis { ConstrainAxis::None=>current,
        ConstrainAxis::X=>Vec3([current.0[0],start.0[1],start.0[2]]),
        ConstrainAxis::Y=>Vec3([start.0[0],current.0[1],start.0[2]]),
        ConstrainAxis::Z=>Vec3([start.0[0],start.0[1],current.0[2]]) } }
pub fn cycle_constrain(mode:ConstrainMode)->ConstrainMode{ match mode {ConstrainMode::Off=>ConstrainMode::Mode1,ConstrainMode::Mode1=>ConstrainMode::Mode2,ConstrainMode::Mode2=>ConstrainMode::Off} }
pub fn cursor_get(dragging:bool)->&'static str{ if dragging {"CURSOR_CROSSHAIR"} else {"CURSOR_DEFAULT"} }
pub fn poll(region_active:bool)->bool{ region_active }
pub fn add_invoke(info:&mut RulerInfo, a:Vec3, b:Vec3)->OpStatus{ info.add(a,b); info.state_set(RulerState::Drag); OpStatus::RunningModal }
pub fn remove_invoke(info:&mut RulerInfo)->OpStatus{ match info.active { Some(i)=>{info.remove(i); OpStatus::Finished}, None=>OpStatus::Cancelled } }
pub fn modal(info:&mut RulerInfo, confirm:bool, cancel:bool)->OpStatus{
    if cancel { if let Some(i)=info.active { info.remove(i); } info.state_set(RulerState::Normal); return OpStatus::Cancelled; }
    if confirm { info.state_set(RulerState::Normal); return OpStatus::Finished; }
    OpStatus::RunningModal }
#[cfg(test)] mod tests { use super::*;
 #[test] fn measure(){ let mut it=RulerItem::new(Vec3::ZERO,Vec3([3.0,4.0,0.0])); assert_eq!(it.length(),5.0); it.co[1]=Vec3::ZERO; it.flag=RULERITEM_USE_ANGLE; assert!(it.angle()>0.0); }
 #[test] fn pick_and_remove(){ let mut r=RulerInfo::default(); r.add(Vec3::ZERO,Vec3([1.0,0.0,0.0])); let proj=[[[0.0,0.0],[50.0,0.0],[100.0,0.0]]]; assert_eq!(r.pick(&proj,[2.0,1.0]),Some((0,0))); assert_eq!(remove_invoke(&mut r),OpStatus::Finished); }
}
