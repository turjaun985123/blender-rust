//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_armature.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_armature.cc";
pub const ORIGINAL_LINES: u32 = 229;
pub const STATUS: &str = "written-partial: pxr UsdSkel skeleton/animation authoring and transform decomposition, pose-channel access, action lookup";


use std::collections::{HashMap,HashSet};
pub type Mat4d=[[f64;4];4];
pub fn identity4d()->Mat4d{let mut m=[[0.0;4];4];for i in 0..4{m[i][i]=1.0;}m}
pub fn mul4d(a:&Mat4d,b:&Mat4d)->Mat4d{let mut o=[[0.0;4];4];
 for i in 0..4{for j in 0..4{o[i][j]=(0..4).map(|k|a[i][k]*b[k][j]).sum();}}o}
pub fn invert4d(m:&Mat4d)->Option<Mat4d>{
 let mut a=[[0.0;8];4];
 for i in 0..4{for j in 0..4{a[i][j]=m[i][j];}a[i][4+i]=1.0;}
 for col in 0..4{
  let piv=(col..4).max_by(|&x,&y|a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())?;
  if a[piv][col].abs()<1e-12{return None;}
  a.swap(col,piv);let d=a[col][col];
  for j in 0..8{a[col][j]/=d;}
  for row in 0..4{if row!=col{let f=a[row][col];for j in 0..8{a[row][j]-=f*a[col][j];}}}
 }
 let mut o=[[0.0;4];4];for i in 0..4{for j in 0..4{o[i][j]=a[i][4+j];}}Some(o)}
pub fn make_safe_name(name:&str,allow_unicode:bool)->String{
 if name.is_empty(){return "_".into();}
 let mut out=String::new();let mut first=true;
 if name.chars().next().map_or(false,|c|c.is_ascii_digit()){out.push('_');first=false;}
 for c in name.chars(){
  let ok=c=='_'||if allow_unicode{if first{c.is_alphabetic()}else{c.is_alphanumeric()}}
   else if first{c.is_ascii_alphabetic()}else{c.is_ascii_alphanumeric()};
  out.push(if ok{c}else{'_'});first=false;
 }out}
#[derive(Clone,Debug,Default)] pub struct Bone{pub name:String,pub parent:Option<String>,pub length:f32,pub arm_mat:Mat4d,pub deform:bool}
#[derive(Clone,Debug,Default)] pub struct PoseChannel{pub name:String,pub parent:Option<String>,pub pose_mat:Mat4d}
#[derive(Clone,Debug,Default)] pub struct SkeletonPrim{
 pub path:String,pub joints:Vec<String>,pub bind_transforms:Vec<Mat4d>,pub rest_transforms:Vec<Mat4d>,
 pub bone_lengths:Vec<f32>,pub animation_source:Option<String>}
#[derive(Clone,Debug,Default)] pub struct AnimationPrim{
 pub path:String,pub joints:Vec<String>,pub samples:Vec<(f64,Vec<[f32;3]>,Vec<[f32;4]>,Vec<[f32;3]>)>}
pub fn build_joint_path(bone:&Bone,bones:&[Bone],allow_unicode:bool)->String{
 let mut parts=vec![make_safe_name(&bone.name,allow_unicode)];
 let mut cur=bone;
 while let Some(parent)=&cur.parent{
  parts.push(make_safe_name(parent,allow_unicode));
  match bones.iter().find(|b|&b.name==parent){Some(b)=>cur=b,None=>break}
 }
 parts.reverse();parts.join("/")}
/// Pose matrix relative to the parent channel (joint-local transform).
pub fn parent_relative_pose_mat(pchan:&PoseChannel,channels:&[PoseChannel])->Mat4d{
 if let Some(parent)=&pchan.parent{
  if let Some(p)=channels.iter().find(|c|&c.name==parent){
   if let Some(inv)=invert4d(&p.pose_mat){return mul4d(&pchan.pose_mat,&inv);}
  }}
 pchan.pose_mat}
pub fn decompose(m:&Mat4d)->Option<([f32;3],[f32;4],[f32;3])>{
 let t=[m[3][0] as f32,m[3][1] as f32,m[3][2] as f32];
 let mut scale=[0.0f64;3];let mut rot=[[0.0f64;3];3];
 for i in 0..3{
  scale[i]=(m[i][0]*m[i][0]+m[i][1]*m[i][1]+m[i][2]*m[i][2]).sqrt();
  if scale[i]<1e-12{return None;}
  for j in 0..3{rot[i][j]=m[i][j]/scale[i];}
 }
 let (r00,r01,r02)=(rot[0][0],rot[1][0],rot[2][0]);
 let (r10,r11,r12)=(rot[0][1],rot[1][1],rot[2][1]);
 let (r20,r21,r22)=(rot[0][2],rot[1][2],rot[2][2]);
 let trace=r00+r11+r22;
 let q=if trace>0.0{let s=(trace+1.0).sqrt()*2.0;[s/4.0,(r21-r12)/s,(r02-r20)/s,(r10-r01)/s]}
 else if r00>r11&&r00>r22{let s=(1.0+r00-r11-r22).sqrt()*2.0;[(r21-r12)/s,s/4.0,(r01+r10)/s,(r02+r20)/s]}
 else if r11>r22{let s=(1.0+r11-r00-r22).sqrt()*2.0;[(r02-r20)/s,(r01+r10)/s,s/4.0,(r12+r21)/s]}
 else{let s=(1.0+r22-r00-r11).sqrt()*2.0;[(r10-r01)/s,(r02+r20)/s,(r12+r21)/s,s/4.0]};
 Some((t,q.map(|v|v as f32),scale.map(|v|v as f32)))}
pub fn initialize(bones:&[Bone],channels:&[PoseChannel],deform_only:Option<&HashSet<String>>,
 allow_unicode:bool,skel:&mut SkeletonPrim,anim:Option<&mut AnimationPrim>){
 for bone in bones{
  if let Some(set)=deform_only{if !set.contains(&bone.name){continue;}}
  skel.bone_lengths.push(bone.length);
  skel.joints.push(build_joint_path(bone,bones,allow_unicode));
  skel.bind_transforms.push(bone.arm_mat);
  if let Some(pchan)=channels.iter().find(|c|c.name==bone.name){
   skel.rest_transforms.push(parent_relative_pose_mat(pchan,channels));
  }else if let Some(parent)=&bone.parent{
   match bones.iter().find(|b|&b.name==parent).and_then(|p|invert4d(&p.arm_mat)){
    Some(inv)=>skel.rest_transforms.push(mul4d(&bone.arm_mat,&inv)),
    None=>skel.rest_transforms.push(bone.arm_mat)}
  }else{skel.rest_transforms.push(bone.arm_mat);}
 }
 if let Some(anim)=anim{
  skel.animation_source=Some(anim.path.rsplit('/').next().unwrap_or("").to_string());
  anim.joints=skel.joints.clone();
 }}
pub fn add_anim_sample(anim:&mut AnimationPrim,channels:&[PoseChannel],time:f64,
 deform_only:Option<&HashSet<String>>)->bool{
 if channels.is_empty(){return false;}
 let mut ts=Vec::new();let mut rs=Vec::new();let mut ss=Vec::new();
 for pchan in channels{
  if let Some(set)=deform_only{if !set.contains(&pchan.name){continue;}}
  match decompose(&parent_relative_pose_mat(pchan,channels)){
   Some((t,r,s))=>{ts.push(t);rs.push(r);ss.push(s);}
   None=>return false,
  }
 }
 anim.samples.push((time,ts,rs,ss));true}
#[derive(Clone,Debug,Default)] pub struct UsdArmatureWriter{
 pub usd_path:String,pub deform_map:HashMap<String,Bone>,pub frame_has_been_written:bool,
 pub warnings:Vec<String>}
impl UsdArmatureWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path,..Default::default()}}
 pub fn check_is_animated(object_type:&str,has_anim_data:bool)->bool{
  object_type=="ARMATURE"&&has_anim_data}
 pub fn do_write(&mut self,object_type:&str,bones:&[Bone],channels:&[PoseChannel],
  export_animation:bool,only_deform_bones:bool,allow_unicode:bool,action_name:Option<&str>,
  time:f64)->Option<(SkeletonPrim,Option<AnimationPrim>)>{
  if object_type!="ARMATURE"{return None;}
  let mut skel=SkeletonPrim{path:self.usd_path.clone(),..Default::default()};
  let mut anim=if export_animation{
   let name=action_name.map(|a|make_safe_name(a,allow_unicode)).unwrap_or_else(||"Action".into());
   Some(AnimationPrim{path:format!("{}/{}",self.usd_path,name),..Default::default()})
  }else{None};
  let deform_set:Option<HashSet<String>>=if only_deform_bones{
   if !self.frame_has_been_written{
    self.deform_map=bones.iter().filter(|b|b.deform).map(|b|(b.name.clone(),b.clone())).collect();
   }
   Some(self.deform_map.keys().cloned().collect())
  }else{None};
  if !self.frame_has_been_written{
   initialize(bones,channels,deform_set.as_ref(),allow_unicode,&mut skel,anim.as_mut());
  }
  if export_animation{
   if let Some(a)=&mut anim{
    if !add_anim_sample(a,channels,time,deform_set.as_ref()){
     self.warnings.push(format!("Could not decompose skeleton transforms for frame time {time}"));
    }}}
  self.frame_has_been_written=true;
  Some((skel,anim))}
}
#[cfg(test)] mod tests{use super::*;
 fn bone(name:&str,parent:Option<&str>)->Bone{Bone{name:name.into(),parent:parent.map(|s|s.into()),length:1.0,arm_mat:identity4d(),deform:true}}
 #[test] fn joints_and_anim(){let bones=vec![bone("root",None),bone("hip",Some("root"))];
  let channels=vec![PoseChannel{name:"root".into(),parent:None,pose_mat:identity4d()},
   PoseChannel{name:"hip".into(),parent:Some("root".into()),pose_mat:identity4d()}];
  let mut w=UsdArmatureWriter::new("/Skel".into());
  let (skel,anim)=w.do_write("ARMATURE",&bones,&channels,true,false,false,None,1.0).unwrap();
  assert_eq!(skel.joints,vec!["root","root/hip"]);
  assert_eq!(anim.unwrap().samples.len(),1);}
 #[test] fn deform_only(){let mut b=bone("ctrl",None);b.deform=false;
  let mut w=UsdArmatureWriter::new("/S".into());
  let (skel,_)=w.do_write("ARMATURE",&[bone("root",None),b],&[],false,true,false,None,0.0).unwrap();
  assert_eq!(skel.joints.len(),1);}}
