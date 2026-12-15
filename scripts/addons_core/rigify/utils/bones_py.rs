//! BoneDict, bone copy/flip/put plans, alignment math over owned bone model.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/bones.py";
pub const ORIGINAL_LINES: u32 = 768;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone mutation, mode switching, constraints";
use std::collections::BTreeMap;
pub type Vec3=[f64;3];
#[derive(Debug,Clone,PartialEq)]
pub enum BoneValue{ None, Name(String), List(Vec<String>), Dict(BoneDict) }
#[derive(Debug,Clone,PartialEq,Default)]
pub struct BoneDict{ pub map:BTreeMap<String,BoneValue> }
pub const BONE_DICT_RESERVED:&[&str]=&["flatten","update","keys","values","items","get","clear"];
impl BoneDict{
    pub fn sanitize(key:&str,value:BoneValue)->Result<BoneValue,String>{
        if BONE_DICT_RESERVED.contains(&key){ return Err(format!("Invalid BoneDict key: {}",key)); }
        Ok(value)
    }
    pub fn set(&mut self,key:&str,value:BoneValue)->Result<(),String>{
        let v=Self::sanitize(key,value)?; self.map.insert(key.into(),v); Ok(()) }
    pub fn update(&mut self,other:BoneDict)->Result<(),String>{
        for (k,v) in other.map{ self.set(&k,v)?; } Ok(()) }
    pub fn flatten(&self,key:Option<&str>)->Vec<String>{
        let items:Vec<&BoneValue>=match key{ Some(k)=>self.map.get(k).into_iter().collect(),
            None=>self.map.values().collect() };
        let mut out=vec![];
        for item in items{ match item{
            BoneValue::Dict(d)=>out.extend(d.flatten(None)),
            BoneValue::List(l)=>out.extend(l.iter().cloned()),
            BoneValue::Name(n)=>out.push(n.clone()),
            BoneValue::None=>{} } }
        out
    }
    pub fn repr(&self)->String{ format!("BoneDict({:?})",self.map) }
}
pub type TypedBoneDict=BoneDict;
#[derive(Debug,Clone,PartialEq)]
pub struct Bone{ pub name:String, pub head:Vec3, pub tail:Vec3, pub roll:f64,
    pub parent:Option<String>, pub use_connect:bool, pub inherit_scale:String,
    pub use_inherit_rotation:bool, pub use_local_location:bool,
    pub collections:Vec<String>, pub bbone:BTreeMap<String,f64>, pub bbone_segments:i64 }
impl Bone{
    pub fn new(name:&str)->Self{ Self{name:name.into(),head:[0.,0.,0.],tail:[0.,1.,0.],roll:0.,
        parent:None,use_connect:false,inherit_scale:"FULL".into(),use_inherit_rotation:true,
        use_local_location:true,collections:vec![],bbone:BTreeMap::new(),bbone_segments:1} }
    pub fn length(&self)->f64{ dist(self.head,self.tail) }
    pub fn set_length(&mut self,len:f64){ let d=sub(self.tail,self.head); let l=self.length();
        if l>0.0{ self.tail=add(self.head,scale(d,len/l)); } }
    pub fn y_axis(&self)->Vec3{ norm(sub(self.tail,self.head)) }
    pub fn x_axis(&self)->Vec3{ axis_from_y_roll(self.y_axis(),self.roll).0 }
    pub fn z_axis(&self)->Vec3{ axis_from_y_roll(self.y_axis(),self.roll).1 }
}
fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn scale(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
fn dot(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn norm(a:Vec3)->Vec3{let l=dot(a,a).sqrt(); if l==0.0{a}else{scale(a,1.0/l)}}
fn dist(a:Vec3,b:Vec3)->f64{dot(sub(a,b),sub(a,b)).sqrt()}
/// Approximate Blender bone frame: pick reference not parallel to Y, roll about Y.
pub fn axis_from_y_roll(y:Vec3,roll:f64)->(Vec3,Vec3){
    let y=norm(y);
    let reference=if y[2].abs()<0.9{[0.,0.,1.]}else{[1.,0.,0.]};
    let x0=norm(cross(y,reference)); let z0=cross(x0,y);
    let (c,s)=(roll.cos(),roll.sin());
    (add(scale(x0,c),scale(z0,s)), add(scale(z0,c),scale(x0,-s)))
}
#[derive(Debug,Default,Clone)]
pub struct Armature{ pub bones:BTreeMap<String,Bone>, pub mode:String, pub is_active:bool }
impl Armature{
    pub fn get_bone(&self,name:Option<&str>)->Result<Option<&Bone>,String>{
        match name{ None|Some("")=>Ok(None),
            Some(n)=>self.bones.get(n).map(Some)
                .ok_or_else(||format!("bone '{}' not found",n)) } }
    fn require_edit(&self,what:&str)->Result<(),String>{
        if self.is_active&&self.mode=="EDIT"{Ok(())}
        else{Err(format!("Cannot {} outside of edit mode",what))} }
    pub fn new_bone(&mut self,name:&str)->Result<String,String>{
        self.require_edit("add new bone")?;
        let unique=unique_bone_name(&self.bones,name);
        self.bones.insert(unique.clone(),Bone::new(&unique)); Ok(unique) }
    pub fn copy_bone(&mut self,bone_name:&str,assign_name:&str,parent:bool,
        inherit_scale:bool,bbone:bool,length:Option<f64>,scale_len:Option<f64>)->Result<String,String>{
        let src=self.bones.get(bone_name).cloned()
            .ok_or_else(||format!("copy_bone(): bone '{}' not found, cannot copy it",bone_name))?;
        self.require_edit("copy bones")?;
        let want=if assign_name.is_empty(){bone_name}else{assign_name};
        let name=unique_bone_name(&self.bones,want);
        let mut b=Bone::new(&name);
        b.collections=src.collections.clone(); b.head=src.head; b.tail=src.tail; b.roll=src.roll;
        if parent{ b.parent=src.parent.clone(); b.use_connect=src.use_connect;
            b.use_inherit_rotation=src.use_inherit_rotation; b.use_local_location=src.use_local_location; }
        if parent||inherit_scale{ b.inherit_scale=src.inherit_scale.clone(); }
        if bbone{ for k in BBONE_COPY_PROPS{ if let Some(v)=src.bbone.get(*k){b.bbone.insert(k.to_string(),*v);} }
            b.bbone_segments=src.bbone_segments; }
        if let Some(l)=length{ b.set_length(l); } else if let Some(s)=scale_len{ let l=b.length()*s; b.set_length(l); }
        self.bones.insert(name.clone(),b); Ok(name)
    }
    pub fn flip_bone(&mut self,name:&str)->Result<(),String>{
        if !self.bones.contains_key(name){ return Err(format!("flip_bone(): bone '{}' not found, cannot copy it",name)); }
        self.require_edit("flip bones")?;
        let b=self.bones.get_mut(name).unwrap();
        std::mem::swap(&mut b.head,&mut b.tail); Ok(()) }
    pub fn flip_bone_chain(&mut self,names:&[String])->Result<(),String>{
        if self.mode!="EDIT"{return Err("assert EDIT".into());}
        for w in names.windows(2){
            let child=self.bones.get(&w[1]).ok_or("missing bone")?;
            if child.parent.as_deref()!=Some(&w[0])||!child.use_connect{
                return Err("chain not connected".into()); } }
        for n in names{ let children:Vec<String>=self.bones.values()
                .filter(|b|b.parent.as_deref()==Some(n)).map(|b|b.name.clone()).collect();
            if let Some(b)=self.bones.get_mut(n){ b.parent=None; b.use_connect=false; }
            for c in children{ if let Some(b)=self.bones.get_mut(&c){ b.use_connect=false; } } }
        for n in names{ let b=self.bones.get_mut(n).unwrap(); std::mem::swap(&mut b.head,&mut b.tail); }
        for w in names.windows(2){ let b=self.bones.get_mut(&w[0]).unwrap();
            b.parent=Some(w[1].clone()); b.use_connect=true; }
        Ok(()) }
    pub fn put_bone(&mut self,name:&str,pos:Option<Vec3>,matrix:Option<[[f64;4];4]>,
        length:Option<f64>,scale_len:Option<f64>)->Result<(),String>{
        if !self.bones.contains_key(name){ return Err(format!("put_bone(): bone '{}' not found, cannot move it",name)); }
        self.require_edit("'put' bones")?;
        let b=self.bones.get_mut(name).unwrap();
        if let Some(m)=matrix{
            // columns: x,y,z axes + translation; bone tail=head+y*old length
            let old_len=b.length();
            let head=pos.unwrap_or([m[0][3],m[1][3],m[2][3]]);
            let y=norm([m[0][1],m[1][1],m[2][1]]);
            b.head=head; b.tail=add(head,scale(y,old_len));
        } else if let Some(p)=pos{
            let delta=sub(p,b.head); b.head=add(b.head,delta); b.tail=add(b.tail,delta);
        }
        if let Some(l)=length{ b.set_length(l); } else if let Some(s)=scale_len{ let l=b.length()*s; b.set_length(l); }
        Ok(()) }
    pub fn disable_bbones(&mut self,names:&[String])->Result<(),String>{
        if self.mode=="EDIT"{return Err("assert not EDIT".into());}
        for n in names{ if let Some(b)=self.bones.get_mut(n){ b.bbone_segments=1; } } Ok(()) }
    pub fn set_bone_parent(&mut self,name:&str,parent:Option<&str>,
        use_connect:Option<bool>,inherit_scale:Option<&str>){
        if let Some(b)=self.bones.get_mut(name){
            if let Some(c)=use_connect{ b.use_connect=c; }
            if let Some(s)=inherit_scale{ b.inherit_scale=s.into(); }
            b.parent=parent.map(|s|s.into()); } }
    pub fn parent_bone_chain(&mut self,names:&[Option<String>],use_connect:Option<bool>,inherit_scale:Option<&str>){
        for w in names.windows(2){ if let Some(child)=&w[1]{
            self.set_bone_parent(child,w[0].as_deref(),use_connect,inherit_scale); } } }
    pub fn rename_bone(&mut self,old:&str,new:&str)->Option<String>{
        let mut b=self.bones.remove(old)?; let name=unique_bone_name(&self.bones,new);
        b.name=name.clone(); self.bones.insert(name.clone(),b);
        for other in self.bones.values_mut(){ if other.parent.as_deref()==Some(old){ other.parent=Some(name.clone()); } }
        Some(name) }
}
pub fn unique_bone_name(bones:&BTreeMap<String,Bone>,want:&str)->String{
    if !bones.contains_key(want){ return want.into(); }
    for i in 1..{ let n=format!("{}.{:03}",want,i); if !bones.contains_key(&n){return n;} }
    unreachable!()
}
pub const BBONE_COPY_PROPS:&[&str]=&["bbone_segments","bbone_mapping_mode","bbone_easein","bbone_easeout",
 "bbone_rollin","bbone_rollout","bbone_curveinx","bbone_curveinz","bbone_curveoutx","bbone_curveoutz",
 "bbone_scalein","bbone_scaleout"];
pub const BBONE_SHARED_PROPS:&[&str]=&["bbone_curveinx","bbone_curveinz","bbone_curveoutx","bbone_curveoutz",
 "bbone_easein","bbone_easeout","bbone_rollin","bbone_rollout","bbone_scalein","bbone_scaleout"];
pub const BBONE_BONE_PROPS:&[&str]=&["bbone_segments","bbone_mapping_mode","use_endroll_as_inroll",
 "use_scale_easing","bbone_x","bbone_z","bbone_custom_handle_start","bbone_custom_handle_end"];
pub const POSE_TRANSFORM_PROPS:&[&str]=&["rotation_mode","rotation_axis_angle","rotation_euler",
 "rotation_quaternion","lock_location","lock_scale","lock_rotation","lock_rotation_w","lock_rotations_4d"];
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct CopyPropsPlan{pub transforms:Vec<&'static str>,pub props:bool,pub widget:bool,
    pub bbone_shared:Vec<&'static str>,pub bbone_bone:Vec<&'static str>}
pub fn copy_bone_properties_plan(mode:&str,transforms:bool,props:bool,widget:bool,bbone:bool)
    ->Result<CopyPropsPlan,String>{
    if !matches!(mode,"OBJECT"|"POSE"){ return Err("Cannot copy bone properties in edit mode".into()); }
    Ok(CopyPropsPlan{transforms:if transforms{POSE_TRANSFORM_PROPS.to_vec()}else{vec![]},
        props,widget,
        bbone_shared:if bbone{BBONE_SHARED_PROPS.to_vec()}else{vec![]},
        bbone_bone:if bbone{BBONE_BONE_PROPS.to_vec()}else{vec![]}})
}
pub fn connect_bbone_chain_handles(names:&[String])->Vec<(String,String,String,String)>{
    names.windows(2).map(|w|(w[0].clone(),"ABSOLUTE".into(),w[1].clone(),"ABSOLUTE".into())).collect() }
pub fn is_same_position(a:&Bone,b:&Bone)->bool{ dist(a.head,b.head)<1e-5 }
pub fn is_connected_position(a:&Bone,b:&Bone)->bool{ dist(a.tail,b.head)<1e-5 }
pub fn copy_bone_position(src:&Bone,dst:&mut Bone,length:Option<f64>,scale_len:Option<f64>){
    dst.head=src.head; dst.tail=src.tail; dst.roll=src.roll;
    if let Some(l)=length{dst.set_length(l);} else if let Some(s)=scale_len{let l=dst.length()*s;dst.set_length(l);} }
pub fn align_bone_orientation(bone:&mut Bone,target:&Bone){
    let axis=scale(target.y_axis(),bone.length()); bone.tail=add(bone.head,axis); bone.roll=target.roll; }
pub fn align_bone_roll(bone:&mut Bone,target:&Bone){
    // Rotate bone frame onto target direction, measure X twist, sign-check.
    let y1=bone.y_axis(); let x1={bone.roll=0.0; bone.x_axis()};
    let y2=target.y_axis(); let x2=target.x_axis();
    let axis=norm(cross(y1,y2));
    if dot(axis,axis)==0.0{ return; }
    let angle=dot(y1,y2).clamp(-1.,1.).acos();
    let rot=|v:Vec3|{ // Rodrigues
        add(add(scale(v,angle.cos()),scale(cross(axis,v),angle.sin())),
            scale(axis,dot(axis,v)*(1.0-angle.cos()))) };
    let roll=dot(x2,rot(x1)).clamp(-1.,1.).acos();
    bone.roll=roll;
    if dot(x2,rot(bone.x_axis()))<0.9999{ bone.roll=-roll; }
}
fn align_axis(bone:&mut Bone,vec:Vec3,z_axis:bool){
    let target=if z_axis{ norm(cross(bone.y_axis(),vec)) } else { norm(cross(vec,bone.y_axis())) };
    let cur=if z_axis{bone.x_axis()}else{bone.z_axis()};
    let angle=dot(cur,target).clamp(-1.,1.).acos();
    bone.roll+=angle;
    let d1=dot(if z_axis{bone.x_axis()}else{bone.z_axis()},target);
    bone.roll-=angle*2.0;
    let d2=dot(if z_axis{bone.x_axis()}else{bone.z_axis()},target);
    if d1>d2{ bone.roll+=angle*2.0; }
}
pub fn align_bone_x_axis(bone:&mut Bone,vec:Vec3){ align_axis(bone,vec,false); }
pub fn align_bone_z_axis(bone:&mut Bone,vec:Vec3){ align_axis(bone,vec,true); }
pub fn align_bone_y_axis(bone:&mut Bone,vec:Vec3){
    bone.tail=add(bone.head,scale(norm(vec),bone.length())); }
pub fn compute_chain_x_axis(first:&Bone,last:&Bone)->Vec3{
    let chain_y=sub(last.tail,first.head);
    let rot=cross(first.y_axis(),chain_y);
    if dot(rot,rot).sqrt()<first.length()/100.0{ norm(first.x_axis()) } else { norm(rot) } }
pub fn align_bone_to_axis(bone:&mut Bone,axis:&str,length:Option<f64>,roll:Option<f64>,flip:bool){
    let mut len=length.unwrap_or_else(||bone.length());
    let roll=roll.unwrap_or(bone.roll);
    let axis=if let Some(a)=axis.strip_prefix('-'){ len=-len; a } else { axis };
    let mut vec=[0.,0.,0.];
    match axis{ "x"=>vec[0]=len,"y"=>vec[1]=len,"z"=>vec[2]=len,_=>{} }
    if flip{ let base=bone.tail; bone.tail=add(base,vec); bone.head=base; }
    else{ bone.tail=add(bone.head,vec); }
    bone.roll=roll;
}
#[derive(Debug,Clone,PartialEq)]
pub struct WidgetTransform{pub transform_bone:Option<String>,pub use_size:bool,pub scale:f64}
pub fn set_bone_widget_transform(bone:&str,transform:Option<&str>,use_size:bool,
    mut scale:f64,target_size:bool,bone_len:f64,transform_len:f64)->WidgetTransform{
    let tb=match transform{ Some(t) if t!=bone=>{
        if use_size&&target_size&&bone_len!=0.0{ scale*=transform_len/bone_len; }
        Some(t.to_string()) }, _=>None };
    let _=bone; WidgetTransform{transform_bone:tb,use_size,scale} }
/// Legacy nonscaling child plan: names, scales, constraints.
pub fn legacy_nonscaling_child_plan(bone:&str,postfix:&str)->(String,String,f64,f64,Vec<(&'static str,&'static str)>){
    let strip=["ORG-","MCH-","DEF-"].iter().find_map(|p|bone.strip_prefix(p)).unwrap_or(bone);
    (format!("MCH-{}{}_ns_ch",strip,postfix),format!("MCH-{}{}_ns_intr",strip,postfix),
     0.5,0.25,vec![("COPY_LOCATION","parent_loc"),("COPY_ROTATION","parent_loc")]) }
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn bones(){
  let mut d=BoneDict::default();
  d.set("ctrl",BoneValue::List(vec!["a".into(),"b".into()])).unwrap();
  assert_eq!(d.flatten(None),vec!["a","b"]);
  assert!(d.set("flatten",BoneValue::None).is_err());
  let mut arm=Armature{mode:"EDIT".into(),is_active:true,..Default::default()};
  arm.new_bone("arm").unwrap();
  let c=arm.copy_bone("arm","arm2",false,false,false,None,Some(2.0)).unwrap();
  assert!((arm.bones[&c].length()-2.0).abs()<1e-9);
  arm.flip_bone("arm").unwrap(); assert_eq!(arm.bones["arm"].head,[0.,1.,0.]);
 } }
