//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_pointinstancer.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_pointinstancer.cc";
pub const ORIGINAL_LINES: u32 = 605;
pub const STATUS: &str = "written-partial: pxr UsdGeomPointInstancer authoring, depsgraph instance evaluation and attribute conversion via USD API omitted; pure instancer assembly implemented";

use std::collections::{BTreeMap,HashMap};
pub type Vec3=[f32;3]; pub type Quat=[f32;4];
pub type Mat4=[[f32;4];4];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Instance{pub prototype:usize,pub matrix:Mat4,pub id:i64,pub visible:bool}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Prototype{pub name:String,pub is_collection:bool,pub member_names:Vec<String>}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct PointInstancer{pub positions:Vec<Vec3>,pub orientations:Vec<Quat>,pub scales:Vec<Vec3>,pub proto_indices:Vec<i32>,pub ids:Vec<i64>,pub invisible_ids:Vec<i64>,pub prototypes:Vec<Prototype>,pub primvars:BTreeMap<String,Vec<f32>>}
pub fn identity()->Mat4{let mut m=[[0.;4];4];for i in 0..4{m[i][i]=1.;}m}
pub fn decompose(m:&Mat4)->(Vec3,Quat,Vec3){
 let pos=[m[3][0],m[3][1],m[3][2]];
 let sx=(m[0][0]*m[0][0]+m[0][1]*m[0][1]+m[0][2]*m[0][2]).sqrt();
 let sy=(m[1][0]*m[1][0]+m[1][1]*m[1][1]+m[1][2]*m[1][2]).sqrt();
 let sz=(m[2][0]*m[2][0]+m[2][1]*m[2][1]+m[2][2]*m[2][2]).sqrt();
 let det=m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])-m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])+m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0]);
 let sign=if det<0.{-1.}else{1.};
 let scale=[sx*sign,sy,sz];
 // Rotation columns normalized (row-major basis vectors as stored here).
 let r=[[m[0][0]/scale[0].max(1e-8),m[0][1]/scale[0].max(1e-8),m[0][2]/scale[0].max(1e-8)],[m[1][0]/sy.max(1e-8),m[1][1]/sy.max(1e-8),m[1][2]/sy.max(1e-8)],[m[2][0]/sz.max(1e-8),m[2][1]/sz.max(1e-8),m[2][2]/sz.max(1e-8)]];
 let trace=r[0][0]+r[1][1]+r[2][2];
 let q=if trace>0.{let s=(trace+1.).sqrt()*2.;[s/4.,(r[2][1]-r[1][2])/s,(r[0][2]-r[2][0])/s,(r[1][0]-r[0][1])/s]}
 else if r[0][0]>r[1][1]&&r[0][0]>r[2][2]{let s=(1.+r[0][0]-r[1][1]-r[2][2]).sqrt()*2.;[(r[2][1]-r[1][2])/s,s/4.,(r[0][1]+r[1][0])/s,(r[0][2]+r[2][0])/s]}
 else if r[1][1]>r[2][2]{let s=(1.+r[1][1]-r[0][0]-r[2][2]).sqrt()*2.;[(r[0][2]-r[2][0])/s,(r[0][1]+r[1][0])/s,s/4.,(r[1][2]+r[2][1])/s]}
 else{let s=(1.+r[2][2]-r[0][0]-r[1][1]).sqrt()*2.;[(r[1][0]-r[0][1])/s,(r[0][2]+r[2][0])/s,(r[1][2]+r[2][1])/s,s/4.]};
 (pos,q,scale)
}
pub fn duplicate_array<T:Clone>(original:&[T],copies:usize)->Vec<T>{let mut v=Vec::with_capacity(original.len()*copies);for _ in 0..copies{v.extend_from_slice(original);}v}
/// Expand a per-prototype attribute to one value per instance.
pub fn expand_per_instance<T:Clone>(per_prototype:&[T],proto_indices:&[i32])->Vec<T>{proto_indices.iter().filter_map(|&i|per_prototype.get(i as usize).cloned()).collect()}
/// Duplicate a per-instance attribute `copies` times (collection prototypes).
pub fn duplicate_per_instance<T:Clone>(values:&[T],copies:usize)->Vec<T>{duplicate_array(values,copies)}
/// Remove unreferenced prototypes, remapping proto indices densely.
pub fn compact_prototypes(prototypes:&[Prototype],proto_indices:&mut [i32])->Vec<Prototype>{
 let mut remap:HashMap<i32,i32>=HashMap::new();let mut out=Vec::new();
 for idx in proto_indices.iter_mut(){let old=*idx;let new=*remap.entry(old).or_insert_with(||{out.push(prototypes.get(old as usize).cloned().unwrap_or_default());(out.len()-1)as i32});*idx=new;}
 out
}
pub fn prototype_path(parent:&str,index:usize)->String{format!("{}/Prototypes/Prototype_{}",parent.trim_end_matches('/'),index)}
pub fn sanitize_prim_name(name:&str)->String{let mut s:String=name.chars().map(|c|if c.is_ascii_alphanumeric()||c=='_'{c}else{'_'}).collect();if s.is_empty()||s.chars().next().map(|c|c.is_ascii_digit()).unwrap_or(false){s.insert(0,'_');}s}
/// Assemble the instancer prim data from evaluated instances.
pub fn do_write(instances:&[Instance],prototypes:&[Prototype])->PointInstancer{
 let mut out=PointInstancer::default();let mut indices:Vec<i32>=instances.iter().map(|i|i.prototype as i32).collect();
 out.prototypes=compact_prototypes(prototypes,&mut indices);out.proto_indices=indices;
 for inst in instances{let(p,q,s)=decompose(&inst.matrix);out.positions.push(p);out.orientations.push(q);out.scales.push(s);out.ids.push(inst.id);if !inst.visible{out.invisible_ids.push(inst.id);}}
 out
}
/// Collection prototype: each member becomes its own prototype entry and
/// instance rows are expanded accordingly.
pub fn handle_collection_prototypes(instances:&[Instance],prototypes:&[Prototype])->PointInstancer{
 let mut flat_protos=Vec::new();let mut flat_instances=Vec::new();
 for inst in instances{match prototypes.get(inst.prototype){Some(p) if p.is_collection&&!p.member_names.is_empty()=>{for m in &p.member_names{let idx=flat_protos.len();flat_protos.push(Prototype{name:m.clone(),is_collection:false,member_names:vec![]});let mut ni=inst.clone();ni.prototype=idx;flat_instances.push(ni);}}Some(p)=>{let idx=flat_protos.len();flat_protos.push(p.clone());let mut ni=inst.clone();ni.prototype=idx;flat_instances.push(ni);}None=>{}}}
 do_write(&flat_instances,&flat_protos)
}
/// Visibility mask attribute becomes invisibleIds.
pub fn write_visibility_mask(ids:&[i64],visible:&[bool])->Vec<i64>{ids.iter().zip(visible).filter(|(_,v)|!**v).map(|(id,_)|*id).collect()}
pub fn write_attribute_data(out:&mut PointInstancer,name:&str,values:Vec<f32>){if !name.is_empty(){out.primvars.insert(name.to_string(),values);}}
#[cfg(test)]mod tests{use super::*;
#[test]fn identity_decompose(){let(p,q,s)=decompose(&identity());assert_eq!(p,[0.,0.,0.]);assert!((q[0]-1.).abs()<1e-6);assert_eq!(s,[1.,1.,1.]);}
#[test]fn compact(){let protos=vec![Prototype{name:"a".into(),..Default::default()},Prototype{name:"b".into(),..Default::default()},Prototype{name:"c".into(),..Default::default()}];let mut idx=vec![2,2,0];let kept=compact_prototypes(&protos,&mut idx);assert_eq!(idx,vec![0,0,1]);assert_eq!(kept.len(),2);}
#[test]fn expand_and_duplicate(){assert_eq!(expand_per_instance(&[10,20],&[1,0,1]),vec![20,10,20]);assert_eq!(duplicate_array(&[1,2],2),vec![1,2,1,2]);}
#[test]fn collection_expands(){let protos=vec![Prototype{name:"col".into(),is_collection:true,member_names:vec!["x".into(),"y".into()]}];let inst=vec![Instance{prototype:0,matrix:identity(),id:1,visible:true}];let out=handle_collection_prototypes(&inst,&protos);assert_eq!(out.positions.len(),2);assert_eq!(out.prototypes.len(),2);}
}
