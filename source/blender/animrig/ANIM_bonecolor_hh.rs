//! Rust port of upstream Blender file `source/blender/animrig/ANIM_bonecolor.hh` (self-contained stand-ins; no module wiring).
pub const ORIGINAL_PATH: &str = "source/blender/animrig/ANIM_bonecolor.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written-partial: theme lookup supplied as a table";

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ThemeWireColor{pub solid:[f32;3],pub select:[f32;3],pub active:[f32;3]}
pub const BONE_COLOR_DEFAULT:i32=0;
#[derive(Clone,Debug,PartialEq)]
pub struct BoneColor{pub palette_index:i32,pub custom:Option<ThemeWireColor>}
impl Default for BoneColor{fn default()->Self{Self{palette_index:BONE_COLOR_DEFAULT,custom:None}}}
impl BoneColor{
    pub fn new(palette_index:i32)->Self{Self{palette_index,custom:None}}
    pub fn effective_color<'a>(&'a self,theme:&'a [ThemeWireColor])->Option<&'a ThemeWireColor>{
        if let Some(c)=&self.custom{return Some(c);}
        if self.palette_index==BONE_COLOR_DEFAULT{return None;}
        theme.get((self.palette_index-1) as usize) }
    pub fn hash(&self)->u64{ // FNV-1a over the defining fields
        let mut h:u64=0xcbf29ce484222325;
        let mut mix=|bytes:&[u8]|for b in bytes{h^=*b as u64;h=h.wrapping_mul(0x100000001b3);};
        mix(&self.palette_index.to_le_bytes());
        if let Some(c)=&self.custom{for v in c.solid.iter().chain(&c.select).chain(&c.active){
            mix(&v.to_bits().to_le_bytes());}}
        h }
}
#[derive(Clone,Debug,PartialEq)]
pub struct PoseBoneColor{pub own:BoneColor,pub armature:BoneColor}
pub fn anim_bonecolor_posebone_get(pchan:&PoseBoneColor)->&BoneColor{
    if pchan.own.palette_index==BONE_COLOR_DEFAULT&&pchan.own.custom.is_none(){
        &pchan.armature }else{&pchan.own} }
#[cfg(test)] mod tests{use super::*;
    #[test] fn fallback_and_hash(){let p=PoseBoneColor{own:BoneColor::default(),
        armature:BoneColor::new(3)};
        assert_eq!(anim_bonecolor_posebone_get(&p).palette_index,3);
        assert_eq!(BoneColor::new(3).hash(),BoneColor::new(3).hash());
        assert_ne!(BoneColor::new(3).hash(),BoneColor::new(4).hash());}
}

