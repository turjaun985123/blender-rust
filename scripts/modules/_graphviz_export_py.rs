//! Graphviz DOT export of an armature hierarchy.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_graphviz_export.py";
pub const ORIGINAL_LINES: u32 = 194;
pub const STATUS: &str = "written-partial: bpy armature/pose/driver objects omitted (stand-in bone/constraint/driver records); DOT generation ported";

pub const HEADER:&str="\ndigraph ancestors           {\ngraph [fontsize=30 labelloc=\"t\" label=\"\" splines=false overlap=true, rankdir=BT];\nratio = \"auto\" ;\n";
pub const FOOTER:&str="\n}\n";
pub fn compat_str(text:&str,line_length:usize)->String{
 let mut text=text.to_string();
 if line_length>0{let mut chunks=Vec::new();
  while text.len()>line_length{chunks.push(text[..line_length].to_string());
   text=text[line_length..].to_string();}
  if !text.is_empty(){chunks.push(text);}
  text=chunks.join("\n  ");}
 text.replace('\n',"\\n").replace('"',"\\\"")}
#[derive(Clone,Debug,Default)] pub struct BoneRecord{pub name:String,pub parent:Option<String>,
 pub use_connect:bool,pub custom_props:Vec<(String,String)>}
#[derive(Clone,Debug)] pub struct ConstraintRecord{pub bone:String,pub subtarget:String,
 pub constraint_type:String,pub name:String}
#[derive(Clone,Debug)] pub struct DriverRecord{pub data_path:String,pub target_data_path:String}
#[derive(Clone,Debug)] pub struct GraphOptions{pub fake_parent:bool,pub constraints:bool,
 pub drivers:bool,pub xtra_info:bool}
impl Default for GraphOptions{fn default()->Self{
 Self{fake_parent:true,constraints:true,drivers:true,xtra_info:true}}}
pub fn rna_path_as_pbone(rna_path:&str)->Option<String>{
 if !rna_path.starts_with("pose.bones["){return None;}
 let inner=rna_path.split('[').nth(1)?.split(']').next()?;
 Some(inner.trim_matches(|c|c=='"'||c=='\'').to_string())}
pub fn graph_armature(object_name:&str,blend_filepath:&str,bones:&[BoneRecord],
 constraints:&[ConstraintRecord],drivers:&[DriverRecord],opts:&GraphOptions)->String{
 // Original forces CONSTRAINTS = DRIVERS = True regardless of arguments.
 let mut out=String::from(HEADER);
 let file_name=blend_filepath.rsplit(['/', '\\']).next().unwrap_or("");
 out.push_str(&format!("label = \"{file_name}::{object_name}\" ;"));
 let mut sorted=bones.to_vec();sorted.sort_by(|a,b|a.name.cmp(&b.name));
 for bone in &sorted{
  let mut label=vec![bone.name.clone()];
  for (key,value) in &bone.custom_props{
   if key.starts_with('_'){continue;}
   label.push(format!("{key} = {}",compat_str(value,0)));}
  let fill=if bone.name.starts_with("ORG"){"yellow"}else{"white"};
  let opts_str=["shape=box","regular=1","style=filled","fixedsize=false",
   &format!("label=\"{}\"",compat_str(&label.join("\n"),0)),
   &format!("fillcolor={fill}")].join(",");
  out.push_str(&format!("\"{}\" [{opts_str}];\n",bone.name));}
 out.push_str("\n\n# Hierarchy:\n");
 if opts.fake_parent{out.push_str(&format!("\"Object::{object_name}\" [];\n"));}
 for bone in &sorted{
  let (parent_name,connected)=match &bone.parent{
   Some(p)=>(p.clone(),bone.use_connect),
   None if opts.fake_parent=>(format!("Object::{object_name}"),false),
   None=>continue};
  let mut o=vec!["dir=forward","weight=2","arrowhead=normal"];
  if !connected{o.push("style=dotted");}
  out.push_str(&format!("\"{}\" -> \"{parent_name}\" [{}] ;\n",bone.name,o.join(",")));}
 out.push_str("\n\n# Constraints:\n");
 for c in constraints{
  if c.subtarget.is_empty(){continue;}
  let mut o=vec!["dir=forward".to_string(),"weight=1".into(),"arrowhead=normal".into(),
   "arrowtail=none".into(),"constraint=false".into(),"color=\"red\"".into(),
   "labelfontsize=4".into()];
  if opts.xtra_info{o.push(format!("label=\"{}\"",
   compat_str(&format!("{}\n{}",c.constraint_type,c.name),0)));}
  out.push_str(&format!("\"{}\" -> \"{}\" [{}] ;\n",c.bone,c.subtarget,o.join(",")));}
 out.push_str("\n\n# Drivers:\n");
 let mut sorted_drivers=drivers.to_vec();
 sorted_drivers.sort_by(|a,b|a.data_path.cmp(&b.data_path));
 for d in &sorted_drivers{
  let (Some(pbone),Some(target))=
   (rna_path_as_pbone(&d.data_path),rna_path_as_pbone(&d.target_data_path))else{continue};
  let mut o=vec!["dir=forward".to_string(),"weight=1".into(),"arrowhead=normal".into(),
   "arrowtail=none".into(),"constraint=false".into(),"color=\"blue\"".into(),
   "labelfontsize=4".into()];
  if opts.xtra_info{
   let src=d.data_path.replace("pose.bones","");
   let dst=d.target_data_path.replace("pose.bones","");
   o.push(format!("label=\"{}\"",compat_str(&format!("{src}\\n{dst}"),0)));}
  out.push_str(&format!("\"{target}\" -> \"{pbone}\" [{}] ;\n",o.join(",")));}
 out.push_str(FOOTER);out}
#[cfg(test)] mod tests{use super::*;
 #[test] fn dot(){let bones=vec![BoneRecord{name:"ORG-root".into(),parent:None,
   use_connect:false,custom_props:vec![("_hidden".into(),"1".into())]},
  BoneRecord{name:"child".into(),parent:Some("ORG-root".into()),use_connect:true,
   custom_props:vec![]}];
  let dot=graph_armature("Arm","/tmp/scene.blend",&bones,&[],&[],&GraphOptions::default());
  assert!(dot.contains("fillcolor=yellow"));assert!(dot.contains("\"child\" -> \"ORG-root\""));
  assert!(!dot.contains("_hidden"));
  assert_eq!(rna_path_as_pbone("pose.bones[\"child\"].location"),Some("child".into()));}}
