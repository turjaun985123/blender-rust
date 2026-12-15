//! GSplat eval cache and module declarations.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_gsplat_private.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_gsplat_private.hh";
pub const ORIGINAL_LINES: u32 = 209;
pub const STATUS: &str = "written-partial: GPU buffer filling recorded as plans";


pub const GPU_MAX_ATTR:usize=16;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GSplatEvalShader{ Ellipses, Radiance, EllipsesRadiance }
#[derive(Clone,Debug,Default)] pub struct VertBuf{ pub id:u64, pub vertex_len:usize, pub components:usize }
#[derive(Clone,Debug,Default)] pub struct IndexBuf{ pub id:u64, pub index_len:usize }
#[derive(Clone,Debug,Default)] pub struct UniformBuf{ pub id:u64, pub byte_len:usize }
#[derive(Clone,Debug,Default)] pub struct Batch{ pub id:u64, pub vertex_len:u32, pub kind:String }
#[derive(Clone,Debug,Default)] pub struct GSplatEvalCache{
    pub surface:Option<Batch>, pub surface_per_mat:Vec<Option<Batch>>,
    pub dots:Option<Batch>, pub edit_dots:Option<Batch>,
    pub shape_data_buf:Option<VertBuf>,     // packed mean/quat/scale: 4x32ui
    pub radiance_data_buf:Option<VertBuf>,  // packed opacity + SH: 16x32ui
    pub infos_buf:Option<UniformBuf>,
    pub ellipses_comp_buf:Option<VertBuf>, pub radiance_comp_buf:Option<VertBuf>,
    pub attr_viewer:Option<VertBuf>, pub attributes_buf:Vec<Option<VertBuf>>,
    pub edit_dots_indices:Option<IndexBuf>,
    pub attr_used:Vec<String>, pub attr_used_over_time:Vec<String>,
    pub last_attr_matching_time:i32, pub mat_len:i32, pub requested:Vec<String>,
}
impl GSplatEvalCache{
    pub fn new()->Self{ Self{attributes_buf:vec![None;GPU_MAX_ATTR],..Default::default()} }
    fn ensure(slot:&mut Option<VertBuf>,len:usize,comp:usize){ if slot.is_none(){*slot=Some(VertBuf{id:1,vertex_len:len,components:comp});} }
    pub fn shape_data_buf_get(&mut self)->&mut Option<VertBuf>{ self.requested.push("shape".into()); &mut self.shape_data_buf }
    pub fn radiance_data_buf_get(&mut self)->&mut Option<VertBuf>{ self.requested.push("radiance".into()); &mut self.radiance_data_buf }
    pub fn ellipses_comp_buf_get(&mut self)->&mut Option<VertBuf>{ self.requested.push("ellipses".into()); &mut self.ellipses_comp_buf }
    pub fn radiance_comp_buf_get(&mut self)->&mut Option<VertBuf>{ self.requested.push("radiance_comp".into()); &mut self.radiance_comp_buf }
    pub fn infos_buf_get(&mut self)->&mut Option<UniformBuf>{ self.requested.push("infos".into()); &mut self.infos_buf }
    pub fn attributes_get(&mut self,request_i:usize)->Option<&mut Option<VertBuf>>{ self.attributes_buf.get_mut(request_i) }
    pub fn dots_get(&mut self)->&mut Option<Batch>{ self.requested.push("dots".into()); &mut self.dots }
    pub fn edit_dots_get(&mut self)->&mut Option<Batch>{ self.requested.push("edit_dots".into()); &mut self.edit_dots }
    pub fn surface_get(&mut self)->&mut Option<Batch>{ self.requested.push("surface".into()); &mut self.surface }
    pub fn ensure_builtin_buffers(&mut self,point_count:usize){
        Self::ensure(&mut self.shape_data_buf,point_count,4);
        Self::ensure(&mut self.radiance_data_buf,point_count,16);
        if self.infos_buf.is_none(){ self.infos_buf=Some(UniformBuf{id:1,byte_len:16}); }
    }
    pub fn ensure_compute_buffers(&mut self,point_count:usize){
        Self::ensure(&mut self.ellipses_comp_buf,point_count,4);
        Self::ensure(&mut self.radiance_comp_buf,point_count,4);
    }
    pub fn ensure_edit_dots_indices(&mut self,point_count:usize){
        if self.edit_dots_indices.is_none(){ self.edit_dots_indices=Some(IndexBuf{id:1,index_len:point_count}); }
    }
    pub fn ensure_attribute(&mut self,attrib_i:usize,point_count:usize){
        if attrib_i<GPU_MAX_ATTR{ Self::ensure(&mut self.attributes_buf[attrib_i],point_count,4); }
    }
    pub fn ensure_requested(&mut self,point_count:usize,mat_len:i32){
        self.mat_len=mat_len;
        self.ensure_builtin_buffers(point_count);
        self.ensure_compute_buffers(point_count);
        if self.surface.is_none(){ self.surface=Some(Batch{id:1,vertex_len:(point_count*6) as u32,kind:"surface".into()}); }
        if self.dots.is_none(){ self.dots=Some(Batch{id:2,vertex_len:point_count as u32,kind:"dots".into()}); }
        self.surface_per_mat=(0..mat_len.max(0)).map(|i|Some(Batch{id:10+i as u64,vertex_len:(point_count*6) as u32,kind:"surface_per_mat".into()})).collect();
    }
    pub fn discard_buffers(&mut self){ let keep=self.attr_used.clone(); *self=Self::new(); self.attr_used=keep; }
    pub fn discard_attributes(&mut self){ self.attributes_buf=vec![None;GPU_MAX_ATTR]; self.attr_used.clear(); }
}
#[derive(Clone,Debug)] pub struct PassSimple{ pub name:String, pub recorded:Vec<String> }
impl PassSimple{ pub fn new(name:&str)->Self{Self{name:name.into(),recorded:Vec::new()}} }
pub fn create_dummy_vbo()->VertBuf{ VertBuf{id:1,vertex_len:1,components:4} }
pub fn create_dummy_ubo()->UniformBuf{ UniformBuf{id:1,byte_len:16} } // uint4 zero
#[derive(Clone,Debug)] pub struct GSplatModule{
    pub dummy_vbo:VertBuf, pub dummy_ubo:UniformBuf,
    pub compute_objects:Vec<u64>,
    pub compute_dummy_ps:PassSimple, pub compute_ellipses_ps:PassSimple,
    pub compute_radiance_ps:PassSimple, pub compute_ellipses_radiance_ps:PassSimple,
}
impl Default for GSplatModule{ fn default()->Self{Self{dummy_vbo:create_dummy_vbo(),dummy_ubo:create_dummy_ubo(),compute_objects:Vec::new(),
    compute_dummy_ps:PassSimple::new("GSplatPassEmpty"),compute_ellipses_ps:PassSimple::new("GSplatPassEllipses"),
    compute_radiance_ps:PassSimple::new("GSplatPassRadiance"),compute_ellipses_radiance_ps:PassSimple::new("GSplatPassEllipsesRadiance")}} }
impl GSplatModule{
    pub fn get_ps(&mut self,kind:GSplatEvalShader)->&mut PassSimple{
        match kind{ GSplatEvalShader::Ellipses=>&mut self.compute_ellipses_ps,
            GSplatEvalShader::Radiance=>&mut self.compute_radiance_ps,
            GSplatEvalShader::EllipsesRadiance=>&mut self.compute_ellipses_radiance_ps }
    }
    pub fn begin_sync(&mut self){ self.compute_objects.clear(); }
    pub fn sync_object(&mut self,object_key:u64){ if !self.compute_objects.contains(&object_key){self.compute_objects.push(object_key);} }
    pub fn update(&mut self,kind:GSplatEvalShader){ let n=self.compute_objects.len(); self.get_ps(kind).recorded.push(format!("update:{n}")); }
}
#[cfg(test)] mod tests{ use super::*; #[test] fn cache(){ let mut c=GSplatEvalCache::new(); c.ensure_requested(100,2);
 assert_eq!(c.surface.as_ref().unwrap().vertex_len,600); assert_eq!(c.surface_per_mat.len(),2);
 let mut m=GSplatModule::default(); assert_eq!(m.get_ps(GSplatEvalShader::Ellipses).name,"GSplatPassEllipses");} }

