//! Rust conversion of upstream Blender file `intern/cycles/util/xml.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/xml.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 28;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: pugixml FFI; minimal XML DOM parser";

#[derive(Clone,Debug,Default,PartialEq)] pub struct XmlAttribute{pub name:String,pub value:String}
#[derive(Clone,Debug,Default,PartialEq)] pub struct XmlNode{
 pub name:String,pub attributes:Vec<XmlAttribute>,pub children:Vec<XmlNode>,pub text:String}
impl XmlNode{
 pub fn attribute(&self,name:&str)->Option<&str>{
  self.attributes.iter().find(|a|a.name==name).map(|a|a.value.as_str())}
 pub fn child(&self,name:&str)->Option<&XmlNode>{self.children.iter().find(|c|c.name==name)}}
#[derive(Clone,Debug)] pub struct XmlParseResult{pub ok:bool,pub error:String}
#[derive(Clone,Debug,Default)] pub struct XmlDocument{pub root:Option<XmlNode>}
impl XmlDocument{
 pub fn load_string(&mut self,xml:&str)->XmlParseResult{
  match parse_element(xml.trim()){Some((node,_))=>{self.root=Some(node);
   XmlParseResult{ok:true,error:String::new()}}
   None=>XmlParseResult{ok:false,error:"parse error".into()}}}}
fn parse_element(s:&str)->Option<(XmlNode,&str)>{
 let s=s.trim_start();
 if !s.starts_with('<')||s.starts_with("</"){return None;}
 let gt=s.find('>')?; let inside=&s[1..gt];
 let self_closing=inside.ends_with('/');
 let inside=inside.trim_end_matches('/');
 let mut parts=inside.split_whitespace();
 let name=parts.next()?.to_string();
 let mut node=XmlNode{name:name.clone(),..Default::default()};
 // Attributes from the remainder (simple name="value" scanning).
 let rest=&inside[name.len()..];
 let mut rest=rest;
 while let Some(eq)=rest.find('='){
  let attr_name=rest[..eq].trim().rsplit(|c:char|c.is_whitespace()).next().unwrap_or("").to_string();
  let after=rest[eq+1..].trim_start();
  if let Some(stripped)=after.strip_prefix('"'){
   if let Some(end)=stripped.find('"'){
    node.attributes.push(XmlAttribute{name:attr_name,value:stripped[..end].into()});
    rest=&stripped[end+1..]; continue;}}
  break;}
 let mut rest=&s[gt+1..];
 if self_closing{return Some((node,rest));}
 loop{
  let lt=rest.find('<')?;
  node.text.push_str(rest[..lt].trim());
  if rest[lt..].starts_with("</"){
   let end=rest[lt..].find('>')?; return Some((node,&rest[lt+end+1..]));}
  let (child,next)=parse_element(&rest[lt..])?;
  node.children.push(child); rest=next;}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 let mut doc=XmlDocument::default();
 let r=doc.load_string(r#"<cycles samples="128"><camera fov="0.7"/></cycles>"#);
 assert!(r.ok);let root=doc.root.unwrap();
 assert_eq!(root.attribute("samples"),Some("128"));
 assert_eq!(root.child("camera").unwrap().attribute("fov"),Some("0.7"));}}
