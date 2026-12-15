//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_skel_root_utils.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_skel_root_utils.cc";
pub const ORIGINAL_LINES: u32 = 145;
pub const STATUS: &str = "written-partial: pxr stage traversal and prim type redefinition, BKE report emission";


#[derive(Clone,Debug,Default)] pub struct Prim{pub path:String,pub type_name:String,pub skeleton_path:Option<String>,pub has_skel_binding:bool,pub valid:bool}
#[derive(Clone,Copy,Debug,Default)] pub struct ExportParams{pub export_armatures:bool,pub export_shapekeys:bool}
pub fn common_prefix(a:&str,b:&str)->String{
 let pa:Vec<&str>=a.split('/').collect();let pb:Vec<&str>=b.split('/').collect();
 let mut out=Vec::new();
 for (x,y) in pa.iter().zip(pb.iter()){if x==y{out.push(*x);}else{break;}}
 let joined=out.join("/");if joined.is_empty(){String::new()}else{joined}}
fn ancestors(path:&str)->Vec<String>{
 let parts:Vec<&str>=path.split('/').filter(|s|!s.is_empty()).collect();
 (1..parts.len()).map(|n|format!("/{}",parts[..n].join("/"))).collect()}
/// Nearest SkelRoot at or above a prim.
pub fn find_skel_root(prims:&[Prim],path:&str)->Option<String>{
 let mut chain=vec![path.to_string()];chain.extend(ancestors(path).into_iter().rev());
 chain.into_iter().find(|p|prims.iter().any(|q|&q.path==p&&q.type_name=="SkelRoot"))}
/// Common Xform ancestor of two prims, walking up from their common prefix.
pub fn get_xform_ancestor(prims:&[Prim],a:&str,b:&str)->Option<String>{
 let prefix=common_prefix(a,b);
 if prefix.is_empty()||prefix=="/"{return None;}
 let mut cur=prefix;
 loop{
  if let Some(p)=prims.iter().find(|q|q.path==cur){
   if p.type_name=="Xform"{return Some(cur);}
  }
  let parent=cur.rfind('/').map(|i|if i==0{"/".to_string()}else{cur[..i].to_string()})?;
  if parent=="/"{return None;}
  cur=parent;
 }}
#[derive(Clone,Debug,Default)] pub struct SkelRootResult{pub converted:Vec<String>,pub demoted_nested:Vec<String>,pub warnings:Vec<String>}
pub fn create_skel_roots(prims:&mut Vec<Prim>,params:ExportParams)->SkelRootResult{
 let mut out=SkelRootResult::default();
 if !(params.export_armatures||params.export_shapekeys){return out;}
 let snapshot=prims.clone();
 for prim in &snapshot{
  if !prim.valid||prim.type_name=="Skeleton"||!prim.has_skel_binding{continue;}
  let Some(skel_path)=&prim.skeleton_path else{continue;};
  let skel_valid=snapshot.iter().any(|p|&p.path==skel_path&&p.valid);
  if !skel_valid{out.warnings.push(format!("Invalid skeleton for prim {}",prim.path));continue;}
  let prim_root=find_skel_root(&snapshot,&prim.path);
  let skel_root=find_skel_root(&snapshot,skel_path);
  if prim_root.is_some()&&prim_root==skel_root{continue;}
  match get_xform_ancestor(&snapshot,&prim.path,skel_path){
   Some(xf)=>{
    if let Some(p)=prims.iter_mut().find(|q|q.path==xf){p.type_name="SkelRoot".into();}
    if !out.converted.contains(&xf){out.converted.push(xf);}
   }
   None=>out.warnings.push(format!(
    "Couldn't find a common Xform ancestor for skinned prim {} and skeleton {} to convert to a USD SkelRoot. This can be addressed by setting a root primitive in the export options",
    prim.path,skel_path)),
  }
 }
 if out.converted.is_empty(){return out;}
 // Demote nested SkelRoots back to Xform.
 let snapshot=prims.clone();
 for prim in &snapshot{
  if prim.type_name!="SkelRoot"{continue;}
  let parent=prim.path.rfind('/').map(|i|if i==0{"/".to_string()}else{prim.path[..i].to_string()});
  if let Some(parent)=parent{
   if find_skel_root(&snapshot,&parent).is_some(){
    if let Some(p)=prims.iter_mut().find(|q|q.path==prim.path){p.type_name="Xform".into();}
    out.demoted_nested.push(prim.path.clone());
   }
  }
 }
 out}
#[cfg(test)] mod tests{use super::*;
 fn prim(path:&str,t:&str)->Prim{Prim{path:path.into(),type_name:t.into(),valid:true,..Default::default()}}
 #[test] fn convert_common(){let mut prims=vec![prim("/root","Xform"),
   Prim{path:"/root/mesh".into(),type_name:"Mesh".into(),valid:true,has_skel_binding:true,skeleton_path:Some("/root/skel".into())},
   prim("/root/skel","Skeleton")];
  let r=create_skel_roots(&mut prims,ExportParams{export_armatures:true,export_shapekeys:false});
  assert_eq!(r.converted,vec!["/root"]);assert_eq!(prims[0].type_name,"SkelRoot");}
 #[test] fn no_common(){let mut prims=vec![
   Prim{path:"/a/mesh".into(),type_name:"Mesh".into(),valid:true,has_skel_binding:true,skeleton_path:Some("/b/skel".into())},
   prim("/b/skel","Skeleton")];
  let r=create_skel_roots(&mut prims,ExportParams{export_armatures:true,export_shapekeys:false});
  assert_eq!(r.warnings.len(),1);}
 #[test] fn disabled(){let mut prims=vec![prim("/root","Xform")];
  assert!(create_skel_roots(&mut prims,ExportParams::default()).converted.is_empty());}}
