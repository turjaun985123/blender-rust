//! Curves GPU evaluation: refine dispatch, attribute binding, sub-pass setup.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_curves.cc` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_curves.cc";
pub const ORIGINAL_LINES: u32 = 568;
pub const STATUS: &str = "written-partial: GPU refine/bind recorded as pass plan";


pub const CURVES_PER_THREADGROUP:i64=64;
pub const POINTS_BY_CURVES_SLOT:u32=0; pub const CURVE_TYPE_SLOT:u32=1;
pub const CURVE_RESOLUTION_SLOT:u32=2; pub const EVALUATED_POINT_SLOT:u32=3;
pub const CURVE_CYCLIC_SLOT:u32=4; pub const POINT_POSITIONS_SLOT:u32=8;
pub const POINT_RADII_SLOT:u32=9; pub const EVALUATED_POS_RAD_SLOT:u32=10;
pub const POINT_ATTR_SLOT:u32=8; pub const EVALUATED_ATTR_SLOT:u32=9;
pub const EVALUATED_TIME_SLOT:u32=8; pub const CURVES_LENGTH_SLOT:u32=9;
pub const SCE_HAIR_SHAPE_STRAND:i32=0; pub const SCE_HAIR_SHAPE_CYLINDER:i32=1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum CurvesEvalShader{ Position=0, Float=1, Float2=2, Float3=3, Float4=4, LengthIntercept=5 }
impl CurvesEvalShader{ pub fn pass_name(&self)->&'static str{ match self{
    Self::Position=>"Position",Self::Float=>"Float Attribute",Self::Float2=>"Float2 Attribute",
    Self::Float3=>"Float3 Attribute",Self::Float4=>"Float4 Attribute",Self::LengthIntercept=>"Length-Intercept Attributes"} } }
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct CurvesInfos{
    pub is_point_attribute:u32, pub half_cylinder_face_count:i32, pub vertex_per_segment:i32 }
#[derive(Clone,Debug,Default)] pub struct CurvesInfosBuf{ pub data:CurvesInfos, pub push_updates:u64 }
impl CurvesInfosBuf{ pub fn push_update(&mut self){self.push_updates+=1;} }
#[derive(Clone,Debug,Default)] pub struct CurvesUniformBufPool{ pub ubos:Vec<CurvesInfosBuf>, pub used:usize }
impl CurvesUniformBufPool{
    pub fn alloc(&mut self)->usize{
        // Upstream bug-compatible note: when growing, `used` is not incremented
        // for the appended buffer in the original; we keep the simple correct
        // pool semantics (zeroed data, sequential reuse).
        if self.used>=self.ubos.len(){ self.ubos.push(CurvesInfosBuf::default()); }
        let idx=self.used; self.used+=1; self.ubos[idx].data=CurvesInfos::default(); idx
    }
    pub fn reset(&mut self){ self.used=0; let i=self.alloc(); self.ubos[i].push_update(); }
}
#[derive(Clone,Debug,Default)] pub struct VertBuf{ pub id:u64, pub vertex_len:usize, pub components:usize }
pub fn ensure_dummy_vbo()->VertBuf{ VertBuf{id:1,vertex_len:1,components:4} }
#[derive(Clone,Debug,Default)] pub struct SubPass{ pub name:String, pub plan:Vec<String> }
impl SubPass{
    pub fn new(name:&str)->Self{Self{name:name.into(),plan:Vec::new()}}
    pub fn bind_ssbo(&mut self,slot:u32,buf:&str){ self.plan.push(format!("bind_ssbo[{slot}]:{buf}")); }
    pub fn bind_texture(&mut self,name:&str,buf:&str){ self.plan.push(format!("bind_texture:{name}={buf}")); }
    pub fn push_constant(&mut self,name:&str,value:String){ self.plan.push(format!("push_constant:{name}={value}")); }
}
#[derive(Clone,Debug,Default)] pub struct CurvesEvalCache{
    pub evaluated_pos_rad_len:usize, pub attr_used:Vec<String>,
    pub attributes_point_domain:Vec<bool>, pub evaluated_attributes:Vec<Option<usize>>,
    pub curve_attributes:Vec<Option<usize>>, pub has_control_weights:bool,
}
#[derive(Clone,Debug)] pub struct CurvesModule{
    pub ubo_pool:CurvesUniformBufPool, pub refine:Vec<SubPass>,
    pub transient_buffers:Vec<VertBuf>, pub dummy_vbo:VertBuf, pub max_work_group_count:i64,
}
impl Default for CurvesModule{ fn default()->Self{Self{ubo_pool:CurvesUniformBufPool::default(),refine:Vec::new(),
    transient_buffers:Vec::new(),dummy_vbo:ensure_dummy_vbo(),max_work_group_count:65535}} }
impl CurvesModule{
    pub fn init(&mut self){ self.ubo_pool.reset(); self.refine.clear(); }
    pub fn dispatch(&self,curve_count:i32,pass:&mut SubPass){
        let max_strands=self.max_work_group_count*CURVES_PER_THREADGROUP;
        let mut start=0i64;
        while start<curve_count as i64{
            let len=(curve_count as i64-start).min(max_strands);
            pass.push_constant("curves_start",start.to_string());
            pass.push_constant("curves_count",len.to_string());
            let groups=(len as u64).div_ceil(CURVES_PER_THREADGROUP as u64);
            pass.plan.push(format!("dispatch:{groups}"));
            start+=len;
        }
    }
    pub fn evaluate_topology_indirection(&mut self,curve_count:i32,point_count:i32,is_ribbon:bool,has_cyclic:bool)->VertBuf{
        let mut element_count=if is_ribbon{point_count+curve_count}else{point_count-curve_count};
        if has_cyclic{ element_count+=curve_count; }
        let mut pass=SubPass::new("Topology");
        pass.plan.push("shader:curves_topology".into());
        pass.bind_ssbo(0,"evaluated_offsets_buf"); pass.bind_ssbo(1,"curves_cyclic_buf"); pass.bind_ssbo(2,"indirection_buf");
        pass.push_constant("is_ribbon_topology",is_ribbon.to_string());
        pass.push_constant("use_cyclic",has_cyclic.to_string());
        self.dispatch(curve_count,&mut pass);
        self.refine.push(pass);
        VertBuf{id:2,vertex_len:element_count.max(0) as usize,components:1}
    }
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate_curve_attribute(&mut self,has_catmull:bool,has_bezier:bool,has_poly:bool,has_nurbs:bool,
        has_cyclic:bool,curve_count:i32,cache:&CurvesEvalCache,shader_type:CurvesEvalShader,input_len:usize){
        let mut pass=SubPass::new(shader_type.pass_name());
        pass.bind_ssbo(POINTS_BY_CURVES_SLOT,"points_by_curve_buf");
        pass.bind_ssbo(CURVE_TYPE_SLOT,"curves_type_buf");
        pass.bind_ssbo(CURVE_CYCLIC_SLOT,"curves_cyclic_buf");
        pass.bind_ssbo(CURVE_RESOLUTION_SLOT,"curves_resolution_buf");
        pass.bind_ssbo(EVALUATED_POINT_SLOT,"evaluated_points_by_curve_buf");
        match shader_type{
            CurvesEvalShader::Position=>{
                pass.bind_ssbo(POINT_POSITIONS_SLOT,"input_pos");
                pass.bind_ssbo(POINT_RADII_SLOT,"input_rad");
                pass.bind_ssbo(EVALUATED_POS_RAD_SLOT,"evaluated_pos_rad_buf");
            }
            CurvesEvalShader::Float|CurvesEvalShader::Float2|CurvesEvalShader::Float3|CurvesEvalShader::Float4=>{
                pass.bind_ssbo(POINT_ATTR_SLOT,"input_attr");
                pass.bind_ssbo(EVALUATED_ATTR_SLOT,"output_attr");
            }
            CurvesEvalShader::LengthIntercept=>{
                pass.bind_ssbo(EVALUATED_POS_RAD_SLOT,"evaluated_pos_rad_buf");
                pass.bind_ssbo(EVALUATED_TIME_SLOT,"evaluated_time_buf");
                pass.bind_ssbo(CURVES_LENGTH_SLOT,"curves_length_buf");
                pass.plan.push("barrier:shader_storage".into());
            }
        }
        // Per-curve-type sub-passes with specialization constant evaluated_type.
        // Curve type ids: catmull-rom / bezier / nurbs / poly (stand-in ordering).
        for (present,name,type_id,handles) in [
            (has_catmull,"Catmull-Rom",0,["dummy","dummy","dummy"]),
            (has_bezier,"Bezier",1,["handles_left","handles_right","bezier_offsets"]),
            (has_nurbs,"Nurbs",2,["basis_cache",if cache.has_control_weights{"control_weights"}else{"basis_cache"},"basis_cache_offset"]),
            (has_poly,"Poly",3,["dummy","dummy","dummy"]),
        ]{
            if !present{ continue; }
            let mut sub=SubPass::new(name);
            sub.plan.push(format!("specialize:evaluated_type={type_id}"));
            sub.plan.push(format!("shader:curves_refine:{shader_type:?}"));
            sub.bind_ssbo(5,handles[0]); sub.bind_ssbo(6,handles[1]); sub.bind_ssbo(7,handles[2]);
            if name=="Nurbs"{ sub.push_constant("use_point_weight",cache.has_control_weights.to_string()); }
            sub.push_constant("transform","identity".into());
            sub.push_constant("use_cyclic",has_cyclic.to_string());
            self.dispatch(curve_count,&mut sub);
            pass.plan.extend(sub.plan);
        }
        self.transient_buffers.push(VertBuf{id:3,vertex_len:input_len,components:4});
        self.refine.push(pass);
    }
    pub fn evaluate_curve_length_intercept(&mut self,has_cyclic:bool,curve_count:i32){
        let mut pass=SubPass::new("Length-Intercept Attributes");
        pass.plan.push("shader:curves_refine:LengthIntercept".into());
        pass.bind_ssbo(POINTS_BY_CURVES_SLOT,"points_by_curve_buf");
        pass.bind_ssbo(CURVE_TYPE_SLOT,"curves_type_buf");
        pass.bind_ssbo(CURVE_CYCLIC_SLOT,"curves_cyclic_buf");
        pass.bind_ssbo(CURVE_RESOLUTION_SLOT,"curves_resolution_buf");
        pass.bind_ssbo(EVALUATED_POINT_SLOT,"evaluated_points_by_curve_buf");
        pass.bind_ssbo(EVALUATED_POS_RAD_SLOT,"evaluated_pos_rad_buf");
        pass.bind_ssbo(EVALUATED_TIME_SLOT,"evaluated_time_buf");
        pass.bind_ssbo(CURVES_LENGTH_SLOT,"curves_length_buf");
        pass.plan.push("barrier:shader_storage".into());
        pass.push_constant("use_cyclic",has_cyclic.to_string());
        self.dispatch(curve_count,&mut pass);
        self.refine.push(pass);
    }
}
#[derive(Clone,Debug,Default)] pub struct DrwData{ pub curves_module:Option<CurvesModule> }
pub fn drw_curves_init(data:&mut DrwData){ if data.curves_module.is_none(){ data.curves_module=Some(CurvesModule::default()); } }
pub fn drw_curves_begin_sync(data:&mut DrwData){ if let Some(m)=&mut data.curves_module{ m.init(); } }
pub fn drw_curves_module_free(data:&mut DrwData){ data.curves_module=None; }
pub fn drw_curves_update(module:&mut CurvesModule,plan:&mut Vec<String>){
    plan.push("submission_start".into());
    plan.push(format!("submit:refine({} subpasses)",module.refine.len()));
    plan.push("memory_barrier:shader_storage".into());
    module.transient_buffers.clear();
    module.refine.clear(); // refine.init(): do not subdivide same data twice
    plan.push("submission_end".into());
}
#[derive(Clone,Debug,Default)] pub struct MaterialAttr{ pub name:String, pub input_name:String, pub is_hair_length:bool, pub is_hair_intercept:bool }
pub fn attribute_index_in_material(attrs:Option<&[MaterialAttr]>,name:&str,is_curve_length:bool,is_curve_intercept:bool)->i32{
    let Some(attrs)=attrs else{return -1};
    for (index,attr) in attrs.iter().enumerate(){
        if is_curve_length{ if attr.is_hair_length{ return index as i32; } }
        else if is_curve_intercept{ if attr.is_hair_intercept{ return index as i32; } }
        else if !attr.is_hair_intercept && !attr.is_hair_length && attr.name==name{ return index as i32; }
    }
    -1
}
pub fn get_first_uv_name(attributes:&[(String,&str)])->Option<String>{
    attributes.iter().find(|(_,ty)|*ty=="float2").map(|(n,_)|n.clone())
}
fn set_attribute_type(attrs:Option<&[MaterialAttr]>,name:&str,infos:&mut CurvesInfos,is_point_domain:bool)->bool{
    let index=attribute_index_in_material(attrs,name,false,false);
    if index==-1{ return false; }
    if is_point_domain{ infos.is_point_attribute|=1<<index; } else { infos.is_point_attribute&=!(1<<index); }
    true
}
pub fn attribute_sampler_name(layer_name:&str)->String{ let mut s=format!("a_{layer_name}"); s.truncate(31); s }
pub fn curves_bind_resources(sub:&mut SubPass,module:&mut CurvesModule,cache:&CurvesEvalCache,
                             face_per_segment:i32,material:Option<&[MaterialAttr]>,uv_name:Option<&str>){
    for name in ["u","au","a","c","ac","l","i"]{ sub.bind_texture(name,"dummy_vbo"); }
    if let Some(attrs)=material{ for attr in attrs{ sub.bind_texture(&attr.input_name,"dummy_vbo"); } }
    let infos_idx=module.ubo_pool.alloc();
    let mut infos=CurvesInfos::default();
    let length_index=attribute_index_in_material(material,"",true,false);
    if length_index!=-1{ sub.bind_texture("l","curves_length_buf"); infos.is_point_attribute&=!(1<<length_index); }
    let intercept_index=attribute_index_in_material(material,"",false,true);
    if intercept_index!=-1{ sub.bind_texture("i","evaluated_time_buf"); infos.is_point_attribute|=1<<intercept_index; }
    for (i,name) in cache.attr_used.iter().enumerate(){
        let sampler=attribute_sampler_name(name);
        let point_domain=cache.attributes_point_domain.get(i).copied().unwrap_or(false);
        let present=if point_domain{cache.evaluated_attributes.get(i).copied().flatten().is_some()}
                    else{cache.curve_attributes.get(i).copied().flatten().is_some()};
        if !present{ continue; }
        let buf=if point_domain{"evaluated_attr"}else{"curve_attr"};
        if set_attribute_type(material,name,&mut infos,point_domain){ sub.bind_texture(&sampler,buf); }
        if Some(name.as_str())==uv_name && set_attribute_type(material,"",&mut infos,point_domain){
            sub.bind_texture("a",buf);
        }
    }
    infos.half_cylinder_face_count=face_per_segment;
    infos.vertex_per_segment=if face_per_segment<2{face_per_segment+1}else{(face_per_segment+1)*2+1};
    module.ubo_pool.ubos[infos_idx].data=infos;
    module.ubo_pool.ubos[infos_idx].push_update();
    sub.plan.push("bind_ubo:drw_curves".into());
    sub.bind_texture("curves_pos_rad_buf","evaluated_pos_rad_buf");
    sub.bind_texture("curves_indirection_buf","indirection_buf");
}
#[derive(Clone,Debug,Default)] pub struct Batch{ pub vertex_len:u32, pub face_per_segment:i32 }
pub fn face_per_segment_for_hair_type(hair_type:i32)->i32{
    if hair_type==SCE_HAIR_SHAPE_STRAND{0}else if hair_type==SCE_HAIR_SHAPE_CYLINDER{3}else{1}
}
#[allow(clippy::too_many_arguments)]
pub fn curves_sub_pass_setup(sub:&mut SubPass,module:&mut CurvesModule,cache:&CurvesEvalCache,hair_type:i32,
    curves_num:i32,evaluated_points:i32,has_cyclic:bool,material:Option<&[MaterialAttr]>,
    uv_name:Option<&str>)->Result<Batch,String>{
    let face=face_per_segment_for_hair_type(hair_type);
    if curves_num==0{ return Ok(Batch{vertex_len:0,face_per_segment:face}); }
    curves_bind_resources(sub,module,cache,face,material,uv_name);
    let segments=(evaluated_points-curves_num).max(0) as i64;
    if segments>(1<<28){
        return Err("Error: Curves object contains too many points. Reduce curve resolution or curve count to fix this issue.\n".into());
    }
    let _=has_cyclic;
    let verts=if face==0{evaluated_points}else{(segments as i32)*face*2};
    Ok(Batch{vertex_len:verts.max(0) as u32,face_per_segment:face})
}
pub fn curves_pos_buffer_get(evaluated_points:usize)->VertBuf{ VertBuf{id:4,vertex_len:evaluated_points,components:4} }
#[cfg(test)] mod tests{ use super::*; #[test] fn eval_and_bind(){
 let mut module=CurvesModule::default(); module.init();
 let cache=CurvesEvalCache::default();
 module.evaluate_curve_attribute(true,true,false,false,false,128,&cache,CurvesEvalShader::Position,100);
 assert_eq!(module.refine.len(),1);
 assert!(module.refine[0].plan.iter().any(|s|s=="dispatch:2"));
 let topo=module.evaluate_topology_indirection(10,100,true,false);
 assert_eq!(topo.vertex_len,110);
 let attrs=vec![MaterialAttr{name:"".into(),input_name:"l".into(),is_hair_length:true,is_hair_intercept:false}];
 assert_eq!(attribute_index_in_material(Some(&attrs),"",true,false),0);
 let mut sub=SubPass::new("main");
 let batch=curves_sub_pass_setup(&mut sub,&mut module,&cache,SCE_HAIR_SHAPE_CYLINDER,10,100,false,Some(&attrs),None).unwrap();
 assert_eq!(batch.face_per_segment,3); assert_eq!(batch.vertex_len,540);} }

