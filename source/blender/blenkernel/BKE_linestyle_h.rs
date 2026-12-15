//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_linestyle.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA FreestyleLineStyle/modifier structs and shader creation; modifier list operations modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_linestyle.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 95;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
pub const LS_MODIFIER_TYPE_COLOR: i32=1; pub const LS_MODIFIER_TYPE_ALPHA: i32=2;
pub const LS_MODIFIER_TYPE_THICKNESS: i32=3; pub const LS_MODIFIER_TYPE_GEOMETRY: i32=4;
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum LineStyleModifierKind { Color, Alpha, Thickness, Geometry }
impl LineStyleModifierKind { pub fn type_code(self)->i32{ match self{ Self::Color=>LS_MODIFIER_TYPE_COLOR,
    Self::Alpha=>LS_MODIFIER_TYPE_ALPHA, Self::Thickness=>LS_MODIFIER_TYPE_THICKNESS,
    Self::Geometry=>LS_MODIFIER_TYPE_GEOMETRY } } }
#[derive(Clone,Debug,PartialEq)]
pub struct LineStyleModifier { pub name:String, pub kind:LineStyleModifierKind,
    pub modifier_type:i32, pub has_color_ramp:bool }
#[derive(Clone,Debug,Default)]
pub struct FreestyleLineStyle { pub name:String, pub modifiers:Vec<LineStyleModifier>,
    pub use_nodes:bool, pub thickness:f32 }
impl FreestyleLineStyle {
    /// `BKE_linestyle_init`
    pub fn init(&mut self){ self.thickness=1.0; }
    fn add(&mut self,kind:LineStyleModifierKind,modifier_type:i32)->&mut LineStyleModifier{
        let name=format!("{:?} {}",kind,self.modifiers.iter().filter(|m|m.kind==kind).count()+1);
        self.modifiers.push(LineStyleModifier{ name, kind, modifier_type, has_color_ramp:false });
        self.modifiers.last_mut().unwrap() }
    pub fn color_modifier_add(&mut self,t:i32)->&mut LineStyleModifier{ self.add(LineStyleModifierKind::Color,t) }
    pub fn alpha_modifier_add(&mut self,t:i32)->&mut LineStyleModifier{ self.add(LineStyleModifierKind::Alpha,t) }
    pub fn thickness_modifier_add(&mut self,t:i32)->&mut LineStyleModifier{ self.add(LineStyleModifierKind::Thickness,t) }
    pub fn geometry_modifier_add(&mut self,t:i32)->&mut LineStyleModifier{ self.add(LineStyleModifierKind::Geometry,t) }
    fn copy_kind(&mut self,kind:LineStyleModifierKind)->Option<LineStyleModifier>{
        let src=self.modifiers.iter().rev().find(|m|m.kind==kind)?.clone();
        self.modifiers.push(src.clone()); Some(src) }
    pub fn color_modifier_copy(&mut self)->Option<LineStyleModifier>{ self.copy_kind(LineStyleModifierKind::Color) }
    pub fn alpha_modifier_copy(&mut self)->Option<LineStyleModifier>{ self.copy_kind(LineStyleModifierKind::Alpha) }
    pub fn thickness_modifier_copy(&mut self)->Option<LineStyleModifier>{ self.copy_kind(LineStyleModifierKind::Thickness) }
    pub fn geometry_modifier_copy(&mut self)->Option<LineStyleModifier>{ self.copy_kind(LineStyleModifierKind::Geometry) }
    fn remove_kind(&mut self,kind:LineStyleModifierKind,name:&str)->i32{
        if let Some(i)=self.modifiers.iter().position(|m|m.kind==kind&&m.name==name){
            self.modifiers.remove(i); 1 } else { 0 } }
    pub fn color_modifier_remove(&mut self,name:&str)->i32{ self.remove_kind(LineStyleModifierKind::Color,name) }
    pub fn alpha_modifier_remove(&mut self,name:&str)->i32{ self.remove_kind(LineStyleModifierKind::Alpha,name) }
    pub fn thickness_modifier_remove(&mut self,name:&str)->i32{ self.remove_kind(LineStyleModifierKind::Thickness,name) }
    pub fn geometry_modifier_remove(&mut self,name:&str)->i32{ self.remove_kind(LineStyleModifierKind::Geometry,name) }
    /// Move the last modifier of `kind` by `direction` within its kind run.
    fn move_kind(&mut self,kind:LineStyleModifierKind,direction:i32)->bool{
        let idx:Vec<usize>=self.modifiers.iter().enumerate()
            .filter(|(_,m)|m.kind==kind).map(|(i,_)|i).collect();
        if idx.len()<2 { return false; }
        let (a,b)=if direction<0 { (idx[idx.len()-1],idx[idx.len()-2]) } else { (idx[0],idx[1]) };
        self.modifiers.swap(a,b); true }
    pub fn color_modifier_move(&mut self,d:i32)->bool{ self.move_kind(LineStyleModifierKind::Color,d) }
    pub fn alpha_modifier_move(&mut self,d:i32)->bool{ self.move_kind(LineStyleModifierKind::Alpha,d) }
    pub fn thickness_modifier_move(&mut self,d:i32)->bool{ self.move_kind(LineStyleModifierKind::Thickness,d) }
    pub fn geometry_modifier_move(&mut self,d:i32)->bool{ self.move_kind(LineStyleModifierKind::Geometry,d) }
    /// Names of modifiers carrying a color ramp (`..._modifier_list_color_ramps`).
    pub fn modifier_list_color_ramps(&self)->Vec<&str>{
        self.modifiers.iter().filter(|m|m.has_color_ramp).map(|m|m.name.as_str()).collect() }
    pub fn use_textures(&self,use_shading_nodes:bool)->bool{
        use_shading_nodes && self.use_nodes
            || self.modifiers.iter().any(|m|m.kind==LineStyleModifierKind::Color) }
}
pub fn bke_linestyle_new(name:&str)->FreestyleLineStyle{
    let mut s=FreestyleLineStyle{ name:name.to_string(), ..Default::default() }; s.init(); s }
#[cfg(test)] mod tests { use super::*;
    #[test] fn modifiers(){ let mut s=bke_linestyle_new("Lines");
        s.color_modifier_add(1); s.color_modifier_add(2); s.alpha_modifier_add(1);
        assert_eq!(s.modifiers.len(),3); assert!(s.color_modifier_move(-1));
        assert_eq!(s.color_modifier_remove("Color 1"),1);
        assert_eq!(s.alpha_modifier_remove("Color 2"),0); } }
