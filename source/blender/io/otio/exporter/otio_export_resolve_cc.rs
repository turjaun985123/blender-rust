//! Rust equivalent of upstream Blender file `source/blender/io/otio/exporter/otio_export_resolve.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/exporter/otio_export_resolve.cc";
pub const ORIGINAL_LINES: u32 = 324;
pub const STATUS: &str = "written-partial: RNA effect traversal replaced by parameter records; Resolve metadata generation real";

#[derive(Clone,Debug,Default)] pub struct Parameter{pub effect:String,pub id:String,pub value:f64,pub keyframes:Vec<(f64,f64)>}
#[derive(Clone,Debug,Default)] pub struct StripInfo{pub name:String,pub channel:i32,pub locked:bool,
 pub color:[f32;3],pub link_group:Option<String>,pub parameters:Vec<Parameter>,pub generator_kind:Option<String>}
pub fn color_hex(c:[f32;3])->String{let q=|v:f32|(v.clamp(0.0,1.0)*255.0).round() as u32;
 format!("#{:02x}{:02x}{:02x}",q(c[0]),q(c[1]),q(c[2]))}
pub fn escape_html(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;")}
pub fn title_parameter(title:&str)->String{format!("<span>{}</span><br>",escape_html(title))}
pub fn number_parameter(p:&Parameter)->String{
 format!("\"{}\":{{\"Parameter ID\":\"{}\",\"Parameter Value\":{}}}",p.effect,p.id,p.value)}
pub fn number_parameters(params:&[Parameter])->Vec<String>{params.iter().map(number_parameter).collect()}
pub fn resolve_link_groups(strips:&[StripInfo])->std::collections::BTreeMap<String,i64>{
 let mut groups=std::collections::BTreeMap::new();let mut next=1i64;
 for s in strips{if let Some(g)=&s.link_group{
   groups.entry(g.clone()).or_insert_with(||{let id=next;next+=1;id});}}
 groups}
pub fn resolve_generator_reference(strip:&StripInfo)->Option<(String,Vec<(String,String)>)>{
 strip.generator_kind.as_ref().map(|kind|(kind.clone(),
  vec![("color".into(),color_hex(strip.color))]))}
pub fn resolve_add_clip_data(strip:&StripInfo,link_groups:&std::collections::BTreeMap<String,i64>)->Vec<(String,String)>{
 let mut md=vec![("Name".into(),strip.name.clone()),("Locked".into(),strip.locked.to_string()),
  ("Effects".into(),number_parameters(&strip.parameters).join(", "))];
 if let Some(g)=&strip.link_group{if let Some(id)=link_groups.get(g){
   md.push(("Link Group ID".into(),id.to_string()));}}
 md}
pub fn resolve_add_transition_data(name:&str,effect_name:&str,enabled:bool)->Vec<(String,String)>{
 vec![("Effect Name".into(),effect_name.into()),("Name".into(),name.into()),("Enabled".into(),enabled.to_string())]}
pub fn resolve_add_track_data(channel_name:&str,locked:bool)->Vec<(String,String)>{
 vec![("Name".into(),channel_name.into()),("Locked".into(),locked.to_string())]}
pub fn resolve_add_timeline_metadata(name:&str)->Vec<(String,String)>{
 vec![("Resolve_OTIO".into(),"1.0".into()),("Name".into(),name.into())]}
#[cfg(test)] mod tests{use super::*;#[test] fn resolve_export(){
 assert_eq!(color_hex([1.0,0.5,0.0]),"#ff8000");
 let strips=vec![StripInfo{name:"A".into(),link_group:Some("g".into()),..Default::default()}];
 assert_eq!(resolve_link_groups(&strips)["g"],1);
 assert!(title_parameter("<x>").contains("&lt;x&gt;"));}}
