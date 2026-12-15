//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_texture_util.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_texture_util.mm";
pub const ORIGINAL_LINES: u32 = 717;
pub const STATUS: &str = "written-partial: native compute-kernel compilation/dispatch for texture update/read recorded as actions; MSL kernel sources not reproduced";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum DepthMode{Float,Int24,Int32}
impl DepthMode{pub fn from_data_format(f:&str)->Option<Self>{match f{"float"=>Some(Self::Float),"uint24_8"=>Some(Self::Int24),"uint"=>Some(Self::Int32),_=>None}}}
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
pub struct Specialization{pub input_type:String,pub output_type:String,pub components_in:i32,pub components_out:i32,pub tex_type:String,pub is_clear:bool}
impl Specialization{
    pub fn defines(&self)->Vec<(String,String)>{vec![
        ("INPUT_DATA_TYPE".into(),self.input_type.clone()),("OUTPUT_DATA_TYPE".into(),self.output_type.clone()),
        ("COMPONENT_COUNT_INPUT".into(),self.components_in.to_string()),("COMPONENT_COUNT_OUTPUT".into(),self.components_out.to_string()),
        ("TEX_TYPE".into(),self.tex_type.clone()),("IS_TEXTURE_CLEAR".into(),if self.is_clear{"1".into()}else{"0".into()})]}
    pub fn cache_key(&self)->String{self.defines().iter().map(|(k,v)|format!("{}={}",k,v)).collect::<Vec<_>>().join(";")}}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{CompileKernel{name:String,defines:Vec<(String,String)>},Dispatch{name:String,groups:[u32;3]},DepthUpdate{mode:DepthMode},FullscreenBlit,ReadDispatch{name:String,groups:[u32;3]}}
pub fn dispatch_groups(extent:[i32;3],threads:[u32;3])->[u32;3]{
    let mut g=[1u32;3];for i in 0..3{let e=extent[i].max(1)as u32;let t=threads[i].max(1);g[i]=(e+t-1)/t;}g}
#[derive(Clone,Debug,Default)]
pub struct TextureUtil{pub kernel_cache:Vec<String>,pub actions:Vec<Action>}
impl TextureUtil{
    pub fn new()->Self{Self::default()}
    fn kernel(&mut self,name:&str,spec:&Specialization)->String{
        let key=format!("{}:{}",name,spec.cache_key());
        if !self.kernel_cache.contains(&key){self.kernel_cache.push(key.clone());self.actions.push(Action::CompileKernel{name:name.into(),defines:spec.defines()});}
        key}
    pub fn texture_update_1d_get_kernel(&mut self,s:&Specialization)->String{self.kernel("compute_texture_update_1d",s)}
    pub fn texture_update_1d_array_get_kernel(&mut self,s:&Specialization)->String{self.kernel("compute_texture_update_1d_array",s)}
    pub fn texture_update_2d_get_kernel(&mut self,s:&Specialization)->String{self.kernel("compute_texture_update_2d",s)}
    pub fn texture_update_2d_array_get_kernel(&mut self,s:&Specialization)->String{self.kernel("compute_texture_update_2d_array",s)}
    pub fn texture_update_3d_get_kernel(&mut self,s:&Specialization)->String{self.kernel("compute_texture_update_3d",s)}
    pub fn texture_read_2d_get_kernel(&mut self,s:&Specialization)->String{self.kernel("compute_texture_read_2d",s)}
    pub fn texture_read_2d_array_get_kernel(&mut self,s:&Specialization)->String{self.kernel("compute_texture_read_2d_array",s)}
    pub fn texture_read_1d_get_kernel(&mut self,s:&Specialization)->String{self.kernel("compute_texture_read_1d",s)}
    pub fn texture_read_1d_array_get_kernel(&mut self,s:&Specialization)->String{self.kernel("compute_texture_read_1d_array",s)}
    pub fn texture_read_3d_get_kernel(&mut self,s:&Specialization)->String{self.kernel("compute_texture_read_3d",s)}
    pub fn depth_2d_update_sh_get(&mut self,mode:DepthMode)->String{self.actions.push(Action::DepthUpdate{mode});format!("depth_update_{:?}",mode)}
    pub fn fullscreen_blit_sh_get(&mut self)->String{self.actions.push(Action::FullscreenBlit);"fullscreen_blit".into()}
    pub fn mtl_texture_update_impl(&mut self,tex_type:&str,spec:&Specialization,extent:[i32;3])->Result<(),String>{
        let name=match tex_type{"1d"=>self.texture_update_1d_get_kernel(spec),"1d_array"=>self.texture_update_1d_array_get_kernel(spec),
            "2d"=>self.texture_update_2d_get_kernel(spec),"2d_array"=>self.texture_update_2d_array_get_kernel(spec),
            "3d"=>self.texture_update_3d_get_kernel(spec),_=>return Err(format!("Unrecognised GPU pixel format / tex type {}",tex_type))};
        self.actions.push(Action::Dispatch{name,groups:dispatch_groups(extent,[8,8,1])});Ok(())}
    pub fn mtl_texture_read_impl(&mut self,tex_type:&str,spec:&Specialization,extent:[i32;3])->Result<(),String>{
        let name=match tex_type{"1d"=>self.texture_read_1d_get_kernel(spec),"1d_array"=>self.texture_read_1d_array_get_kernel(spec),
            "2d"=>self.texture_read_2d_get_kernel(spec),"2d_array"=>self.texture_read_2d_array_get_kernel(spec),
            "3d"=>self.texture_read_3d_get_kernel(spec),_=>return Err("Unrecognised GPU pixel format".into())};
        self.actions.push(Action::ReadDispatch{name,groups:dispatch_groups(extent,[8,8,1])});Ok(())}
    pub fn update_sub_depth_2d(&mut self,format:&str)->Result<(),String>{
        let mode=DepthMode::from_data_format(format).ok_or("Unrecognised GPU pixel format")?;
        self.depth_2d_update_sh_get(mode);Ok(())}
}
#[cfg(test)]mod tests{use super::*;
fn spec()->Specialization{Specialization{input_type:"float".into(),output_type:"float".into(),components_in:4,components_out:4,tex_type:"texture2d".into(),is_clear:false}}
#[test]fn kernel_cached(){let mut u=TextureUtil::new();u.mtl_texture_update_impl("2d",&spec(),[16,16,1]).unwrap();u.mtl_texture_update_impl("2d",&spec(),[16,16,1]).unwrap();assert_eq!(u.kernel_cache.len(),1);}
#[test]fn groups_round_up(){assert_eq!(dispatch_groups([17,8,1],[8,8,1]),[3,1,1]);}
#[test]fn depth_modes(){assert_eq!(DepthMode::from_data_format("uint24_8"),Some(DepthMode::Int24));}}
