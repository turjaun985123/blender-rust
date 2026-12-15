//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_skel_convert.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_skel_convert.cc";
pub const ORIGINAL_LINES: u32 = 1434;
pub const STATUS: &str = "written-partial: pxr UsdSkel queries, BKE armature/edit-bone/shape-key/deform-group creation, FCurve/action authoring, stage prim authoring in chasers";


use std::collections::{HashMap,HashSet};
pub type Mat4d=[[f64;4];4];
pub fn identity4d()->Mat4d{let mut m=[[0.0;4];4];for i in 0..4{m[i][i]=1.0;}m}
pub fn mul4d(a:&Mat4d,b:&Mat4d)->Mat4d{let mut o=[[0.0;4];4];
 for i in 0..4{for j in 0..4{o[i][j]=(0..4).map(|k|a[i][k]*b[k][j]).sum();}}o}
/// Inverse via Gauss-Jordan; None when singular.
pub fn invert4d(m:&Mat4d)->Option<Mat4d>{
 let mut a=[[0.0;8];4];
 for i in 0..4{for j in 0..4{a[i][j]=m[i][j];}a[i][4+i]=1.0;}
 for col in 0..4{
  let piv=(col..4).max_by(|&x,&y|a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())?;
  if a[piv][col].abs()<1e-12{return None;}
  a.swap(col,piv);
  let d=a[col][col];for j in 0..8{a[col][j]/=d;}
  for row in 0..4{if row!=col{let f=a[row][col];for j in 0..8{a[row][j]-=f*a[col][j];}}}
 }
 let mut o=[[0.0;4];4];for i in 0..4{for j in 0..4{o[i][j]=a[i][4+j];}}Some(o)}
pub fn determinant3(m:&Mat4d)->f64{
 m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
 -m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
 +m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0])}
pub fn max_mag_component(v:[f64;3])->f64{v.iter().fold(0.0f64,|a,x|a.max(x.abs()))}
pub fn translation(m:&Mat4d)->[f64;3]{[m[3][0],m[3][1],m[3][2]]} // USD row-vector convention
#[derive(Clone,Debug,Default)] pub struct FCurve{pub rna_path:String,pub index:i32,pub samples:Vec<(f64,f64)>}
pub fn resize_fcurve(f:&mut FCurve,count:usize){f.samples.resize(count,(0.0,0.0));}
pub const CURVES_PER_JOINT:usize=10; // 3 loc, 4 rot quat, 3 scale
pub fn curve_descriptors(joint_order:&[String],joint_to_bone:&HashMap<String,String>)->Vec<Option<(String,i32)>>{
 let mut out=Vec::new();
 for joint in joint_order{
  match joint_to_bone.get(joint){
   None=>out.extend(std::iter::repeat(None).take(CURVES_PER_JOINT)),
   Some(name)=>{
    for i in 0..3{out.push(Some((format!("pose.bones[\"{name}\"].location"),i)));}
    for i in 0..4{out.push(Some((format!("pose.bones[\"{name}\"].rotation_quaternion"),i)));}
    for i in 0..3{out.push(Some((format!("pose.bones[\"{name}\"].scale"),i)));}
   }}}
 out}
pub fn joint_local_bind_transforms(bind:&[Mat4d],parents:&[i32])->Vec<Mat4d>{
 bind.iter().enumerate().map(|(i,m)|{
  let p=parents.get(i).copied().unwrap_or(-1);
  if p>=0{match invert4d(&bind[p as usize]){Some(inv)=>mul4d(m,&inv),None=>*m}}else{*m}}).collect()}
/// Decompose an affine matrix into translation, quaternion (w,x,y,z), scale.
pub fn decompose(m:&Mat4d)->Option<([f64;3],[f64;4],[f64;3])>{
 let t=translation(m);
 let mut scale=[0.0;3];let mut rot=[[0.0;3];3];
 for i in 0..3{
  scale[i]=(m[i][0]*m[i][0]+m[i][1]*m[i][1]+m[i][2]*m[i][2]).sqrt();
  if scale[i]<1e-12{return None;}
  for j in 0..3{rot[i][j]=m[i][j]/scale[i];}
 }
 if determinant3(m)<0.0{scale[0]=-scale[0];for j in 0..3{rot[0][j]=-rot[0][j];}}
 // rot rows are basis vectors; transpose into column convention for quat.
 let (r00,r01,r02)=(rot[0][0],rot[1][0],rot[2][0]);
 let (r10,r11,r12)=(rot[0][1],rot[1][1],rot[2][1]);
 let (r20,r21,r22)=(rot[0][2],rot[1][2],rot[2][2]);
 let trace=r00+r11+r22;
 let q=if trace>0.0{let s=(trace+1.0).sqrt()*2.0;
  [s/4.0,(r21-r12)/s,(r02-r20)/s,(r10-r01)/s]}
 else if r00>r11&&r00>r22{let s=(1.0+r00-r11-r22).sqrt()*2.0;
  [(r21-r12)/s,s/4.0,(r01+r10)/s,(r02+r20)/s]}
 else if r11>r22{let s=(1.0+r11-r00-r22).sqrt()*2.0;
  [(r02-r20)/s,(r01+r10)/s,s/4.0,(r12+r21)/s]}
 else{let s=(1.0+r22-r00-r11).sqrt()*2.0;
  [(r10-r01)/s,(r02+r20)/s,(r12+r21)/s,s/4.0]};
 Some((t,q,scale))}
/// Import joint animation: per sample, bone xform = joint-local *
/// inverse(joint-local bind), decomposed into 10 curves per joint with
/// quaternion hemisphere continuity against the previous sample.
pub fn import_skeleton_curves(joint_order:&[String],joint_to_bone:&HashMap<String,String>,
 bind:&[Mat4d],parents:&[i32],samples:&[(f64,Vec<Mat4d>)])->Result<Vec<FCurve>,String>{
 if joint_order.is_empty()||samples.is_empty(){return Ok(vec![]);}
 if bind.len()!=joint_order.len(){return Err("bind transform count mismatch".into());}
 let desc=curve_descriptors(joint_order,joint_to_bone);
 let mut curves:Vec<FCurve>=desc.iter().map(|d|match d{
  Some((p,i))=>FCurve{rna_path:p.clone(),index:*i,samples:vec![]},
  None=>FCurve::default()}).collect();
 let local_bind=joint_local_bind_transforms(bind,parents);
 let mut prev_rot:Vec<Option<[f64;4]>>=vec![None;joint_order.len()];
 for (frame,locals) in samples{
  if locals.len()!=joint_order.len(){return Err("joint local transform count mismatch".into());}
  for i in 0..joint_order.len(){
   let inv=invert4d(&local_bind[i]).ok_or("singular bind transform")?;
   let bone=mul4d(&locals[i],&inv);
   let Some((t,mut q,s))=decompose(&bone)else{continue;};
   if let Some(prev)=prev_rot[i]{
    if prev.iter().zip(q.iter()).map(|(a,b)|a*b).sum::<f64>()<0.0{q=q.map(|v|-v);}
   }
   prev_rot[i]=Some(q);
   let base=CURVES_PER_JOINT*i;
   for j in 0..3{curves[base+j].samples.push((*frame,t[j]));}
   for j in 0..4{curves[base+3+j].samples.push((*frame,q[j]));}
   for j in 0..3{curves[base+7+j].samples.push((*frame,s[j]));}
  }
 }
 Ok(curves)}
#[derive(Clone,Debug,Default)] pub struct Bone{pub name:String,pub parent:Option<usize>,pub head:[f64;3],pub tail:[f64;3],pub length:f64}
#[derive(Clone,Debug,Default)] pub struct ImportedSkeleton{pub bones:Vec<Bone>,pub joint_to_bone:HashMap<String,String>,pub negative_determinant:bool,pub warnings:Vec<String>}
fn leaf(path:&str)->&str{path.rsplit('/').next().unwrap_or(path)}
/// Build bones from joint order + world bind transforms; lengths from the
/// custom BlenderBoneLengths primvar when present, else estimated from
/// child distances (terminal bones scaled by the average length scale).
pub fn import_skeleton(joint_order:&[String],parents:&[i32],bind:&[Mat4d],
 bone_lengths:Option<&[f32]>)->Result<ImportedSkeleton,String>{
 if joint_order.len()!=parents.len(){return Err("topology and joint order size mismatch".into());}
 let mut seen=HashSet::new();
 for j in joint_order{
  if j.is_empty()||!seen.insert(j.clone()){return Err("invalid or duplicated joint path".into());}
 }
 if bind.len()!=joint_order.len(){return Err("bind xform and joint count mismatch".into());}
 let mut out=ImportedSkeleton::default();
 let mut children:Vec<Vec<usize>>=vec![Vec::new();joint_order.len()];
 for (i,joint) in joint_order.iter().enumerate(){
  let head=translation(&bind[i]);
  // Tail along the bind Y axis at unit length initially.
  let y=[bind[i][1][0],bind[i][1][1],bind[i][1][2]];
  let yl=(y[0]*y[0]+y[1]*y[1]+y[2]*y[2]).sqrt().max(1e-12);
  let tail=[head[0]+y[0]/yl,head[1]+y[1]/yl,head[2]+y[2]/yl];
  if determinant3(&bind[i])<0.0{out.negative_determinant=true;}
  let parent=if parents[i]>=0{Some(parents[i] as usize)}else{None};
  if let Some(p)=parent{
   if p>=joint_order.len(){return Err("out of bounds parent index".into());}
   children[p].push(i);
  }
  let name=leaf(joint).to_string();
  out.joint_to_bone.insert(joint.clone(),name.clone());
  out.bones.push(Bone{name,parent,head,tail,length:1.0});
 }
 if out.negative_determinant{
  out.warnings.push("bone matrices with negative determinants; skeletal animation won't be imported".into());}
 if let Some(lengths)=bone_lengths{
  for (i,bone) in out.bones.iter_mut().enumerate(){
   if let Some(&len)=lengths.get(i){
    let d=[bone.tail[0]-bone.head[0],bone.tail[1]-bone.head[1],bone.tail[2]-bone.head[2]];
    let dl=(d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt().max(1e-12);
    bone.tail=[bone.head[0]+d[0]/dl*len as f64,bone.head[1]+d[1]/dl*len as f64,bone.head[2]+d[2]/dl*len as f64];
    bone.length=len as f64;
   }}}
 else{
  let mut len_scales=Vec::new();
  for i in 0..out.bones.len(){
   if children[i].is_empty(){continue;}
   let head=out.bones[i].head;
   let mut avg=[0.0;3];
   for &c in &children[i]{for k in 0..3{avg[k]+=out.bones[c].head[k];}}
   for k in 0..3{avg[k]/=children[i].len() as f64;}
   let new_len=((avg[0]-head[0]).powi(2)+(avg[1]-head[1]).powi(2)+(avg[2]-head[2]).powi(2)).sqrt();
   if new_len>0.00001*max_mag_component(head){
    let d=[out.bones[i].tail[0]-head[0],out.bones[i].tail[1]-head[1],out.bones[i].tail[2]-head[2]];
    let dl=(d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt().max(1e-12);
    out.bones[i].tail=[head[0]+d[0]/dl*new_len,head[1]+d[1]/dl*new_len,head[2]+d[2]/dl*new_len];
    out.bones[i].length=new_len;len_scales.push(new_len);
   }
  }
  let avg_scale=if len_scales.is_empty(){1.0}else{len_scales.iter().sum::<f64>()/joint_order.len() as f64};
  for i in 0..out.bones.len(){
   if !children[i].is_empty(){continue;}
   let head=out.bones[i].head;
   if avg_scale>0.00001*max_mag_component(head){
    let d=[out.bones[i].tail[0]-head[0],out.bones[i].tail[1]-head[1],out.bones[i].tail[2]-head[2]];
    let dl=(d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt().max(1e-12);
    out.bones[i].tail=[head[0]+d[0]/dl*avg_scale,head[1]+d[1]/dl*avg_scale,head[2]+d[2]/dl*avg_scale];
    out.bones[i].length=avg_scale;
   }
  }
 }
 Ok(out)}
#[derive(Clone,Debug,Default)] pub struct BlendShapeTarget{pub name:String,pub offsets:Vec<[f32;3]>,pub normal_offsets:Vec<[f32;3]>,pub point_indices:Vec<i32>}
#[derive(Clone,Debug,Default)] pub struct ShapeKey{pub name:String,pub positions:Vec<[f32;3]>,pub weight_curve:Vec<(f64,f32)>}
/// Basis key plus one key per blend shape; sparse offsets apply only to
/// their point indices. Weight samples become animation curves.
pub fn import_blendshapes(basis:&[[f32;3]],targets:&[BlendShapeTarget],
 weight_samples:&[(f64,Vec<f32>)])->Vec<ShapeKey>{
 if targets.is_empty(){return vec![];}
 let mut keys=vec![ShapeKey{name:"Basis".into(),positions:basis.to_vec(),weight_curve:vec![]}];
 for (ti,t) in targets.iter().enumerate(){
  let mut pos=basis.to_vec();
  if t.point_indices.is_empty(){
   for (i,off) in t.offsets.iter().enumerate(){
    if let Some(p)=pos.get_mut(i){for k in 0..3{p[k]+=off[k];}}}
  }else{
   for (n,&idx) in t.point_indices.iter().enumerate(){
    if let (Some(p),Some(off))=(pos.get_mut(idx as usize),t.offsets.get(n)){
     for k in 0..3{p[k]+=off[k];}}}
  }
  let curve=weight_samples.iter().filter_map(|(f,w)|w.get(ti).map(|v|(*f,*v))).collect();
  keys.push(ShapeKey{name:t.name.clone(),positions:pos,weight_curve:curve});
 }
 keys}
#[derive(Clone,Debug,Default)] pub struct DeformGroup{pub name:String,pub weights:Vec<(usize,f32)>}
/// Skinning import: validate element sizes/interpolation, then build a
/// deform group per used joint (constant interpolation broadcasts).
pub fn import_mesh_skel_bindings(joints:&[String],indices:&[i32],weights:&[f32],
 element_size:usize,interpolation:&str,verts_num:usize)->Result<Vec<DeformGroup>,String>{
 if joints.is_empty()||indices.is_empty()||weights.is_empty(){return Ok(vec![]);}
 if element_size==0{return Err("joint element size mismatch".into());}
 if indices.len()!=weights.len(){return Err("joint weights and indices size mismatch".into());}
 match interpolation{
  "vertex"=>if weights.len()!=verts_num*element_size{return Err("joint weights of unexpected size for vertex interpolation".into());},
  "constant"=>if weights.len()!=element_size{return Err("joint weights of unexpected size for constant interpolation".into());},
  other=>return Err(format!("unexpected joint weights interpolation type {other}")),
 }
 let mut used:Vec<i32>=Vec::new();
 for &idx in indices{
  if idx<0||idx as usize>=joints.len(){return Err(format!("out of bound joint index {idx}"));}
  if !used.contains(&idx){used.push(idx);}
 }
 if used.is_empty(){return Ok(vec![]);}
 let mut groups:Vec<DeformGroup>=used.iter().map(|&i|DeformGroup{name:leaf(&joints[i as usize]).to_string(),weights:vec![]}).collect();
 let points=if interpolation=="constant"{verts_num}else{verts_num};
 for point in 0..points{
  for e in 0..element_size{
   let src=if interpolation=="constant"{e}else{point*element_size+e};
   let (idx,w)=(indices[src],weights[src]);
   if w==0.0{continue;}
   if let Some(g)=groups.iter_mut().find(|g|g.name==leaf(&joints[idx as usize])){
    g.weights.push((point,w));
   }
  }
 }
 Ok(groups)}
/// Geom bind transform: mesh world relative to skeleton world.
pub fn geom_bind_transform(mesh_xf:&Mat4d,skel_xf:&Mat4d)->Option<Mat4d>{
 invert4d(skel_xf).map(|inv|mul4d(mesh_xf,&inv))}
/// Export deform groups as joint indices/weights primvars. Element size is
/// the max influences per vertex; shorter rows pad with index 0, weight 0.
pub fn export_deform_verts(groups:&[DeformGroup],bone_names:&[String],verts_num:usize)
 ->(Vec<i32>,Vec<f32>,usize){
 let mut per_vert:Vec<Vec<(i32,f32)>>=vec![Vec::new();verts_num];
 for g in groups{
  let Some(bi)=bone_names.iter().position(|b|b==&g.name)else{continue;};
  for &(v,w) in &g.weights{if v<verts_num&&w!=0.0{per_vert[v].push((bi as i32,w));}}
 }
 let element_size=per_vert.iter().map(|v|v.len()).max().unwrap_or(0);
 let mut indices=Vec::new();let mut weights=Vec::new();
 for v in &per_vert{
  for e in 0..element_size{
   let (i,w)=v.get(e).copied().unwrap_or((0,0.0));
   indices.push(i);weights.push(w);
  }
 }
 (indices,weights,element_size)}
#[derive(Clone,Debug,Default)] pub struct ChaserResult{pub bound_meshes:Vec<(String,String)>,pub geom_bind:Vec<(String,Mat4d)>,pub blend_weight_samples:Vec<(String,f64,Vec<f32>)>,pub warnings:Vec<String>}
/// Finish skinned-mesh export: bind each mesh to its armature's skeleton
/// and author the geom bind transform.
pub fn skinned_mesh_export_chaser(armature_map:&HashMap<String,String>,
 skinned_map:&HashMap<String,String>,mesh_armature:&HashMap<String,String>,
 mesh_xf:&HashMap<String,Mat4d>,skel_xf:&HashMap<String,Mat4d>)->ChaserResult{
 let mut out=ChaserResult::default();
 for (mesh,mesh_path) in skinned_map{
  let Some(arm)=mesh_armature.get(mesh)else{continue;};
  let Some(skel_path)=armature_map.get(arm)else{
   out.warnings.push(format!("no skeleton for armature {arm}"));continue;};
  out.bound_meshes.push((mesh_path.clone(),skel_path.clone()));
  if let (Some(mx),Some(sx))=(mesh_xf.get(mesh),skel_xf.get(arm)){
   if let Some(bind)=geom_bind_transform(mx,sx){out.geom_bind.push((mesh_path.clone(),bind));}
  }
 }
 out}
pub fn shape_key_export_chaser(shape_map:&HashMap<String,String>,
 weight_samples:&HashMap<String,Vec<(f64,Vec<f32>)>>)->ChaserResult{
 let mut out=ChaserResult::default();
 for (mesh,path) in shape_map{
  if let Some(samples)=weight_samples.get(mesh){
   for (frame,w) in samples{out.blend_weight_samples.push((path.clone(),*frame,w.clone()));}
  }
 }
 out}
pub fn skel_export_chaser(armature_map:&HashMap<String,String>,skinned_map:&HashMap<String,String>,
 shape_map:&HashMap<String,String>,mesh_armature:&HashMap<String,String>,
 mesh_xf:&HashMap<String,Mat4d>,skel_xf:&HashMap<String,Mat4d>,
 weight_samples:&HashMap<String,Vec<(f64,Vec<f32>)>>)->ChaserResult{
 let mut out=skinned_mesh_export_chaser(armature_map,skinned_map,mesh_armature,mesh_xf,skel_xf);
 let shape=shape_key_export_chaser(shape_map,weight_samples);
 out.blend_weight_samples=shape.blend_weight_samples;out}
#[cfg(test)] mod tests{use super::*;
 #[test] fn skeleton_lengths(){let joints=vec!["root".into(),"root/hip".into()];
  let mut b1=identity4d();b1[3]=[0.0,2.0,0.0,1.0];
  let s=import_skeleton(&joints,&[-1,0],&[identity4d(),b1],None).unwrap();
  assert_eq!(s.bones.len(),2);assert!((s.bones[0].length-2.0).abs()<1e-9);}
 #[test] fn duplicate_joint(){assert!(import_skeleton(&["a".into(),"a".into()],&[-1,-1],&[identity4d(),identity4d()],None).is_err());}
 #[test] fn skinning(){let g=import_mesh_skel_bindings(&["root/hip".into()],&[0,0],&[1.0,0.5],1,"vertex",2).unwrap();
  assert_eq!(g[0].name,"hip");assert_eq!(g[0].weights.len(),2);
  assert!(import_mesh_skel_bindings(&["a".into()],&[3],&[1.0],1,"constant",2).is_err());}
 #[test] fn deform_export(){let groups=vec![DeformGroup{name:"hip".into(),weights:vec![(0,1.0)]}];
  let (idx,w,es)=export_deform_verts(&groups,&["hip".into()],2);
  assert_eq!(es,1);assert_eq!(idx,vec![0,0]);assert_eq!(w,vec![1.0,0.0]);}
 #[test] fn blendshape_sparse(){let basis=vec![[0.0;3],[1.0,0.0,0.0]];
  let t=BlendShapeTarget{name:"smile".into(),offsets:vec![[0.0,1.0,0.0]],point_indices:vec![1],..Default::default()};
  let keys=import_blendshapes(&basis,&[t],&[(1.0,vec![0.5])]);
  assert_eq!(keys[1].positions[1],[1.0,1.0,0.0]);assert_eq!(keys[1].weight_curve,vec![(1.0,0.5)]);}
 #[test] fn curves_identity(){let joints=vec!["root".into()];
  let map=HashMap::from([("root".to_string(),"root".to_string())]);
  let curves=import_skeleton_curves(&joints,&map,&[identity4d()],&[-1],&[(1.0,vec![identity4d()])]).unwrap();
  assert_eq!(curves.len(),10);assert_eq!(curves[3].samples,vec![(1.0,1.0)]);}}
