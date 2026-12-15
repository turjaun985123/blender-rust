//! Widget creation/reuse/mirror decisions, registry, geometry generators.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/widgets.py";
pub const ORIGINAL_LINES: u32 = 531;
pub const STATUS: &str = "written-partial: bpy mesh/object creation, collections, subsurf modifier";
use std::collections::BTreeMap;
pub const WGT_PREFIX:&str="WGT-";
pub const WGT_GROUP_PREFIX:&str="WGTS_";
pub type Vec3=[f64;3];
#[derive(Debug,Clone,PartialEq,Default)]
pub struct GeometryData{pub verts:Vec<Vec3>,pub edges:Vec<(usize,usize)>,pub faces:Vec<Vec<usize>>}
fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
fn scale(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
/// obj_to_bone scale computation; error in edit mode.
pub fn obj_to_bone_scale(mode:&str,custom_scale:Vec3,use_bone_size:bool,bone_length:f64)
    ->Result<Vec3,String>{
    if mode=="EDIT_ARMATURE"{
        return Err("obj_to_bone(): does not work while in edit mode".into()); }
    Ok(if use_bone_size{scale(custom_scale,bone_length)}else{custom_scale})
}
pub fn widget_object_name(rig_name:&str,bone_name:&str,widget_name:Option<&str>)->String{
    widget_name.map(|s|s.into()).unwrap_or_else(||format!("{}{}_{}",WGT_PREFIX,rig_name,bone_name)) }
pub fn widget_collection_name(rig_name:&str)->String{ format!("{}{}",WGT_GROUP_PREFIX,rig_name) }
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum CreateWidgetOutcome{
    AlreadyGenerated, ReuseExisting(String), ReuseMesh(String),
    CreateNew{mesh_name:String,mirror_of:Option<String>},
}
#[derive(Debug,Clone,Default)]
pub struct CreateWidgetState{
    pub force_new:bool, pub has_generator:bool, pub use_mirror:bool,
    pub bone_name:String, pub bone_mid_name:String,
    pub in_new_table:bool, pub old_widget:Option<String>,
    pub scene_widget:Option<String>, pub scene_widget_library:bool,
    pub local_scene_widget:Option<String>,
    pub metarig_custom_shape_mesh:Option<String>,
    pub mirror_mesh:Option<String>, pub obj_name:String,
}
pub fn create_widget_decision(s:&CreateWidgetState)->CreateWidgetOutcome{
    if !s.force_new{
        if s.has_generator&&s.in_new_table{ return CreateWidgetOutcome::AlreadyGenerated; }
        let mut obj=s.old_widget.clone();
        if obj.is_none(){
            obj=s.scene_widget.clone();
            if obj.is_some()&&s.scene_widget_library{ obj=s.local_scene_widget.clone(); }
        }
        if let Some(o)=obj{ return CreateWidgetOutcome::ReuseExisting(o); }
        if let Some(mesh)=&s.metarig_custom_shape_mesh{
            return CreateWidgetOutcome::ReuseMesh(mesh.clone()); }
        if s.use_mirror&&s.bone_mid_name!=s.bone_name{
            if let Some(mesh)=&s.mirror_mesh{
                return CreateWidgetOutcome::ReuseMesh(mesh.clone()); } }
    }
    if s.use_mirror&&s.bone_mid_name!=s.bone_name&&!s.force_new{
        // new mesh named with side stripped, remembered for mirror
        return CreateWidgetOutcome::CreateNew{
            mesh_name:strip_side(&s.obj_name),mirror_of:Some(s.bone_mid_name.clone())};
    }
    CreateWidgetOutcome::CreateNew{mesh_name:s.obj_name.clone(),mirror_of:None}
}
fn strip_side(name:&str)->String{
    for suf in [".L",".R","_L","_R"]{ if let Some(s)=name.strip_suffix(suf){return s.into();} }
    name.into() }
/// Scale-x flip rules for mirrored widgets.
pub fn flip_scale_x_on_reuse(obj_scale_x:f64,bone_scale_x:f64)->f64{
    if obj_scale_x<0.0&&bone_scale_x>0.0{-bone_scale_x}else{bone_scale_x} }
pub fn flip_scale_x_on_create(use_mirror:bool,is_right:bool,bone_scale_x:f64)->f64{
    if use_mirror&&is_right&&bone_scale_x>0.0{-bone_scale_x}else{bone_scale_x} }
#[derive(Debug,Clone,PartialEq,Default)]
pub struct RegisteredWidget{pub name:String,pub valid_args:Vec<String>,
    pub default_args:BTreeMap<String,String>}
#[derive(Debug,Default)]
pub struct WidgetRegistry{pub widgets:BTreeMap<String,RegisteredWidget>}
impl WidgetRegistry{
    pub fn register(&mut self,name:&str,valid_args:Vec<String>,defaults:BTreeMap<String,String>){
        self.widgets.insert(name.into(),RegisteredWidget{name:name.into(),valid_args,default_args:defaults}); }
    pub fn sorted_names(&self)->Vec<String>{ self.widgets.keys().cloned().collect() }
    /// create_registered_widget arg filtering + size<->radius conversion.
    pub fn resolve_args(&self,widget_id:&str,kwargs:&BTreeMap<String,f64>)
        ->Result<BTreeMap<String,f64>,String>{
        let w=self.widgets.get(widget_id)
            .ok_or_else(||format!("Unknown widget name: {}",widget_id))?;
        let mut kw=kwargs.clone();
        if kw.get("size").copied().unwrap_or(0.0)!=0.0&&!w.valid_args.iter().any(|a|a=="size"){
            if w.valid_args.iter().any(|a|a=="radius")&&kw.get("radius").copied().unwrap_or(0.0)==0.0{
                kw.insert("radius".into(),kw["size"]/2.0); } }
        else if kw.get("radius").copied().unwrap_or(0.0)!=0.0&&!w.valid_args.iter().any(|a|a=="radius"){
            if w.valid_args.iter().any(|a|a=="size")&&kw.get("size").copied().unwrap_or(0.0)==0.0{
                kw.insert("size".into(),kw["radius"]*2.0); } }
        let mut args:BTreeMap<String,f64>=w.default_args.iter()
            .filter_map(|(k,v)|v.parse().ok().map(|n|(k.clone(),n))).collect();
        args.extend(kw);
        Ok(args.into_iter().filter(|(k,_)|w.valid_args.contains(k)).collect())
    }
}
pub fn generate_lines_geometry(geom:&mut GeometryData,points:&[Vec3],
    matrix:Option<[[f64;3];3]>,closed_loop:bool)->Result<(),String>{
    if points.len()<2{return Err("need at least 2 points".into());}
    let base=geom.verts.len();
    for (i,p) in points.iter().enumerate(){
        let point=match matrix{ Some(m)=>[
            m[0][0]*p[0]+m[0][1]*p[1]+m[0][2]*p[2],
            m[1][0]*p[0]+m[1][1]*p[1]+m[1][2]*p[2],
            m[2][0]*p[0]+m[2][1]*p[1]+m[2][2]*p[2]], None=>*p };
        geom.verts.push(point);
        if i>0{ geom.edges.push((base+i-1,base+i)); }
    }
    if closed_loop{ geom.edges.push((geom.verts.len()-1,base)); }
    Ok(())
}
pub fn generate_circle_geometry(geom:&mut GeometryData,center:Vec3,radius:f64,
    matrix:Option<[[f64;3];3]>,angle_range:Option<(f64,f64)>,steps:usize,
    radius_x:Option<f64>,depth_x:f64)->Result<(),String>{
    if steps<3{return Err("steps>=3".into());}
    let mut start=0.0; let mut delta=std::f64::consts::TAU/steps as f64;
    let mut steps=steps;
    if let Some((s,e))=angle_range{
        start=s;
        if s==e{ steps=1; }
        else{ steps=((e-s).abs()/delta).ceil() as usize+1; steps=steps.max(3);
            delta=(e-s)/(steps-1) as f64; }
    }
    let radius_x=radius_x.unwrap_or(radius);
    let mut points=vec![];
    for i in 0..steps{
        let angle=start+delta*i as f64;
        let (x,y)=(angle.cos(),angle.sin());
        points.push(add(center,[x*radius_x,y*radius,x*x*depth_x]));
    }
    if points.len()<2{ // degenerate arc: single point, no edges (original would assert in lines)
        if let Some(p)=points.first(){ geom.verts.push(*p); }
        return Ok(());
    }
    generate_lines_geometry(geom,&points,matrix,angle_range.is_none())
}
pub fn generate_circle_hull_geometry(geom:&mut GeometryData,points:&[[f64;2]],
    radius:f64,gap:f64,matrix:Option<[[f64;3];3]>,steps:usize)->Result<(),String>{
    if radius<gap{return Err("radius>=gap".into());}
    if points.len()<=1{
        if let Some(p)=points.first(){
            generate_circle_geometry(geom,[p[0],p[1],0.0],radius,matrix,None,steps,None,0.0)?; }
        return Ok(());
    }
    let base=geom.verts.len();
    let angle_gap=(gap/radius).asin();
    let n=points.len();
    for i in 0..n{
        let prev=points[(i+n-1)%n]; let cur=points[i]; let next=points[(i+1)%n];
        let vp=[prev[0]-cur[0],prev[1]-cur[1]];
        let vn=[next[0]-cur[0],next[1]-cur[1]];
        let mut angle_prev=vp[1].atan2(vp[0]);
        let mut angle_next=vn[1].atan2(vn[0]);
        if angle_next<=angle_prev{ angle_next+=std::f64::consts::TAU; }
        let lp=(vp[0]*vp[0]+vp[1]*vp[1]).sqrt();
        let ln=(vn[0]*vn[0]+vn[1]*vn[1]).sqrt();
        angle_prev+=angle_gap.max((lp/radius/2.0).min(1.0).acos());
        angle_next-=angle_gap.max((ln/radius/2.0).min(1.0).acos());
        if angle_next>angle_prev{
            if geom.verts.len()>base{
                geom.edges.push((geom.verts.len()-1,geom.verts.len())); }
            generate_circle_geometry(geom,[cur[0],cur[1],0.0],radius,matrix,
                Some((angle_prev,angle_next)),steps,None,0.0)?;
        }
    }
    if geom.verts.len()>base{ geom.edges.push((geom.verts.len()-1,base)); }
    Ok(())
}
pub fn create_circle_polygon(number_verts:usize,axis:char,radius:f64,head_tail:f64)
    ->Result<GeometryData,String>{
    if !matches!(axis,'X'|'Y'|'Z'){return Err("axis in XYZ".into());}
    let mut geom=GeometryData::default();
    let angle=std::f64::consts::TAU/number_verts as f64;
    for i in 0..number_verts{
        let a=(i as f64*angle).cos(); let b=(i as f64*angle).sin();
        geom.verts.push(match axis{
            'X'=>[head_tail,a*radius,b*radius],
            'Y'=>[a*radius,head_tail,b*radius],
            _=>[a*radius,b*radius,head_tail]});
        if i+1<number_verts{ geom.edges.push((i,i+1)); }
    }
    if number_verts>0{ geom.edges.push((0,number_verts-1)); }
    Ok(geom)
}
pub fn adjust_widget_axis(geom:&mut GeometryData,axis:&str,offset:f64){
    let (s,axis)=match axis.strip_prefix('-'){Some(a)=>(-1.0,a),None=>(1.0,axis)};
    for v in &mut geom.verts{
        *v=match axis{
            "x"=>{let a=-s*std::f64::consts::FRAC_PI_2;let(c,sn)=(a.cos(),a.sin());
                [v[0]*c-v[1]*sn+offset,v[0]*sn+v[1]*c,v[2]]},
            "z"=>{let a=s*std::f64::consts::FRAC_PI_2;let(c,sn)=(a.cos(),a.sin());
                [v[0],v[1]*c-v[2]*sn,v[1]*sn+v[2]*c+offset]},
            _=>[v[0],s*v[1]+offset,v[2]],
        };
    }
}
/// write_widget: emit geometry as data lines (not Python source).
pub fn write_widget_data(geom:&GeometryData,name:&str,use_size:bool)->Vec<String>{
    let mut lines=vec![format!("widget:{} use_size={}",name,use_size)];
    for v in &geom.verts{ lines.push(format!("vert {:.6} {:.6} {:.6}",v[0],v[1],v[2])); }
    for e in &geom.edges{ lines.push(format!("edge {} {}",e.0,e.1)); }
    for f in &geom.faces{ lines.push(format!("face {:?}",f)); }
    lines
}
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn widgets(){
  let mut g=GeometryData::default();
  generate_circle_geometry(&mut g,[0.,0.,0.],1.0,None,None,24,None,0.0).unwrap();
  assert_eq!(g.verts.len(),24); assert_eq!(g.edges.len(),24);
  let p=create_circle_polygon(8,'Y',1.0,0.5).unwrap();
  assert_eq!(p.verts.len(),8); assert!(p.verts.iter().all(|v|v[1]==0.5));
  let mut reg=WidgetRegistry::default();
  reg.register("cube",vec!["radius".into()],BTreeMap::new());
  let args=reg.resolve_args("cube",&BTreeMap::from([("size".into(),2.0)])).unwrap();
  assert_eq!(args["radius"],1.0);
 } }
