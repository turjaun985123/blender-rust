//! GSplat compute prepasses and draw sub-pass setup.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_gsplat.cc` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_gsplat.cc";
pub const ORIGINAL_LINES: u32 = 255;
pub const STATUS: &str = "written-partial: GPU compute/draw recorded as pass plan";


use std::collections::HashSet;
pub const DRW_GSPLAT_GROUP_SIZE:i64=128;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GSplatEvalShader{ Ellipses, Radiance, EllipsesRadiance }
#[derive(Clone,Debug,Default)] pub struct SubPass{ pub name:String, pub plan:Vec<String> }
impl SubPass{
    pub fn new(name:&str)->Self{Self{name:name.into(),plan:Vec::new()}}
    pub fn bind(&mut self,kind:&str,name:&str,buf:&str){ self.plan.push(format!("bind_{kind}:{name}={buf}")); }
    pub fn push_constant(&mut self,name:&str,value:String){ self.plan.push(format!("push_constant:{name}={value}")); }
}
#[derive(Clone,Debug,Default)] pub struct Batch{ pub vertex_len:u32 }
#[derive(Clone,Debug)] pub struct PassSimple{ pub name:String, pub shader:Option<String>, pub state_no_draw:bool, pub subs:Vec<SubPass> }
impl PassSimple{ pub fn new(name:&str)->Self{Self{name:name.into(),shader:None,state_no_draw:false,subs:Vec::new()}}
    pub fn init(&mut self){ self.subs.clear(); } }
pub fn batched_dispatch(invocs_count:i32,max_work_group_count:i64,pass:&mut SubPass){
    let max_per_dispatch=max_work_group_count*DRW_GSPLAT_GROUP_SIZE;
    let mut start=0i64;
    while start<invocs_count as i64{
        let num=(invocs_count as i64-start).min(max_per_dispatch);
        pass.push_constant("invocs_start",start.to_string());
        pass.push_constant("invocs_count",invocs_count.to_string());
        let groups=(num as u64).div_ceil(DRW_GSPLAT_GROUP_SIZE as u64);
        pass.plan.push(format!("dispatch:{groups}"));
        start+=num;
    }
}
#[derive(Clone,Debug,Default)] pub struct ObjectRef{ pub object:u64, pub is_range:bool, pub point_count:i32, pub is_gsplat_type:bool }
pub fn compute_pass_setup(pass:&mut PassSimple,ob:&ObjectRef,resource_id:i32,viewport_size:[f32;2],max_work_group_count:i64){
    let mut sub=SubPass::new("GSplatSubPass");
    sub.bind("ubo","infos","infos_buf");
    sub.bind("ssbo","shape_data","shape_data_buf");
    sub.bind("ssbo","radiance_data","radiance_data_buf");
    sub.bind("ssbo","ellipses_comp","ellipses_comp_buf");
    sub.bind("ssbo","radiance_comp","radiance_comp_buf");
    sub.push_constant("viewport_size",format!("{viewport_size:?}"));
    sub.push_constant("resource_id",resource_id.to_string());
    batched_dispatch(ob.point_count,max_work_group_count,&mut sub);
    pass.subs.push(sub);
}
#[derive(Clone,Debug)]
pub struct GSplatModule{
    pub compute_objects:HashSet<u64>,
    pub compute_ellipses_ps:PassSimple, pub compute_radiance_ps:PassSimple,
    pub compute_ellipses_radiance_ps:PassSimple, pub max_work_group_count:i64,
}
impl Default for GSplatModule{ fn default()->Self{Self{compute_objects:HashSet::new(),
    compute_ellipses_ps:PassSimple::new("GSplatPassEllipses"),
    compute_radiance_ps:PassSimple::new("GSplatPassRadiance"),
    compute_ellipses_radiance_ps:PassSimple::new("GSplatPassEllipsesRadiance"),
    max_work_group_count:65535}} }
impl GSplatModule{
    pub fn get_ps(&mut self,kind:GSplatEvalShader)->&mut PassSimple{
        match kind{ GSplatEvalShader::Ellipses=>&mut self.compute_ellipses_ps,
            GSplatEvalShader::Radiance=>&mut self.compute_radiance_ps,
            GSplatEvalShader::EllipsesRadiance=>&mut self.compute_ellipses_radiance_ps }
    }
    pub fn begin_sync(&mut self){
        self.compute_objects.clear();
        for pass in [&mut self.compute_ellipses_ps,&mut self.compute_radiance_ps,&mut self.compute_ellipses_radiance_ps]{
            pass.init(); pass.state_no_draw=true;
        }
    }
    pub fn sync_object(&mut self,ob:&ObjectRef,object_key:u64,resource_id:i32,viewport_size:[f32;2]){
        if self.compute_objects.contains(&object_key){ return; }
        if self.compute_objects.is_empty(){
            self.compute_ellipses_ps.shader=Some("gsplat_compute:Ellipses".into());
            self.compute_radiance_ps.shader=Some("gsplat_compute:Radiance".into());
            self.compute_ellipses_radiance_ps.shader=Some("gsplat_compute:EllipsesRadiance".into());
        }
        self.compute_objects.insert(object_key);
        let max=self.max_work_group_count;
        compute_pass_setup(&mut self.compute_ellipses_ps,ob,resource_id,viewport_size,max);
        compute_pass_setup(&mut self.compute_radiance_ps,ob,resource_id,viewport_size,max);
        compute_pass_setup(&mut self.compute_ellipses_radiance_ps,ob,resource_id,viewport_size,max);
    }
    pub fn update(&mut self,kind:GSplatEvalShader,plan:&mut Vec<String>){
        if self.compute_objects.is_empty(){ return; }
        plan.push(format!("submit:{} view",self.get_ps(kind).name));
    }
}
#[derive(Clone,Debug,Default)] pub struct DrwData{ pub gsplat_module:Option<GSplatModule> }
pub fn drw_gsplat_init(data:&mut DrwData){ if data.gsplat_module.is_none(){ data.gsplat_module=Some(GSplatModule::default()); } }
pub fn drw_gsplat_module_free(data:&mut DrwData){ data.gsplat_module=None; }
pub fn drw_gsplat_begin_sync(module:&mut GSplatModule){ module.begin_sync(); }
pub fn drw_gsplat_ensure_ellipses(module:&mut GSplatModule,plan:&mut Vec<String>){ module.update(GSplatEvalShader::Ellipses,plan); }
pub fn drw_gsplat_ensure_radiance(module:&mut GSplatModule,plan:&mut Vec<String>){ module.update(GSplatEvalShader::Radiance,plan); }
pub fn drw_gsplat_ensure_ellipses_radiance(module:&mut GSplatModule,plan:&mut Vec<String>){ module.update(GSplatEvalShader::EllipsesRadiance,plan); }
pub fn pointcloud_is_gsplat(is_pointcloud_type:bool,pointcloud_is_gsplat_type:bool)->bool{
    is_pointcloud_type && pointcloud_is_gsplat_type
}
pub fn attribute_sampler_name(name:&str)->String{ let mut s=format!("a_{name}"); s.truncate(31); s }
pub fn gsplat_sub_pass_setup(sub:&mut SubPass,module:&mut GSplatModule,ob:&ObjectRef,object_key:u64,
    resource_id:i32,viewport_size:[f32;2],material_attrs:Option<&[String]>)->Option<Batch>{
    if !ob.is_gsplat_type{ return None; }
    let is_empty=ob.point_count==0;
    if !is_empty{ module.sync_object(ob,object_key,resource_id,viewport_size); }
    for name in ["u","au","a","c","ac"]{ sub.bind("texture",name,"dummy_vbo"); }
    sub.bind("ubo","infos",if is_empty{"dummy_ubo"}else{"infos_buf"});
    sub.bind("texture","shape_data_tx",if is_empty{"dummy_vbo"}else{"shape_data_buf"});
    sub.bind("texture","ellipses_comp_tx",if is_empty{"dummy_vbo"}else{"ellipses_comp_buf"});
    sub.bind("texture","radiance_comp_tx",if is_empty{"dummy_vbo"}else{"radiance_comp_buf"});
    if let Some(attrs)=material_attrs{
        for name in attrs{
            let sampler=attribute_sampler_name(name);
            let buf=if name=="radiance" && !is_empty{"radiance_comp_buf"}else if is_empty{"dummy_vbo"}else{"attribute_buf"};
            sub.bind("texture",&sampler,buf);
        }
    }
    Some(Batch{vertex_len:(ob.point_count.max(0) as u32)*6})
}
#[cfg(test)] mod tests{ use super::*; #[test] fn gsplat_flow(){
 let mut module=GSplatModule::default(); module.begin_sync();
 let ob=ObjectRef{object:1,point_count:1000,is_gsplat_type:true,..Default::default()};
 let mut sub=SubPass::new("main");
 let batch=gsplat_sub_pass_setup(&mut sub,&mut module,&ob,42,1,[800.0,600.0],Some(&["radiance".to_string()])).unwrap();
 assert_eq!(batch.vertex_len,6000);
 assert_eq!(module.compute_ellipses_ps.subs.len(),1);
 // Second sync of same object is a no-op.
 module.sync_object(&ob,42,1,[800.0,600.0]);
 assert_eq!(module.compute_ellipses_ps.subs.len(),1);
 let mut plan=Vec::new(); drw_gsplat_ensure_ellipses(&mut module,&mut plan);
 assert_eq!(plan.len(),1);
 assert!(pointcloud_is_gsplat(true,true)); assert!(!pointcloud_is_gsplat(false,true));} }

