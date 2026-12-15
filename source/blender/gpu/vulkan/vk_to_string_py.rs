//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_to_string.py`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_to_string.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 415;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Vulkan registry XML parsing modelled on string records instead of xml.etree";

use std::collections::BTreeMap;
pub const DEFAULT_ENUMS_TO_GENERATE:&[&str]=&["VkAttachmentLoadOp","VkAttachmentStoreOp",
  "VkFilter","VkImageLayout","VkIndexType","VkObjectType","VkPipelineBindPoint",
  "VkResolveModeFlagBits","VkSubpassContents","VkResult"];
pub const DEFAULT_FLAG_TYPES:&[&str]=&["VkAccessFlags","VkDependencyFlags",
  "VkImageAspectFlags","VkPipelineStageFlags","VkRenderingFlags","VkShaderStageFlags"];
pub const DEFAULT_STRUCTS_TO_GENERATE:&[&str]=&["VkBufferCopy","VkBufferImageCopy",
  "VkBufferMemoryBarrier","VkClearAttachment","VkClearDepthStencilValue","VkClearRect",
  "VkExtent2D","VkExtent3D","VkImageBlit","VkImageCopy","VkImageMemoryBarrier",
  "VkImageSubresourceLayers","VkImageSubresourceRange","VkMemoryBarrier","VkOffset2D",
  "VkOffset3D","VkRect2D","VkRenderPassBeginInfo","VkRenderingAttachmentInfo",
  "VkRenderingInfo"];
#[derive(Clone,Debug,PartialEq,Eq)] pub struct EnumValue{pub name:String,pub value:String}
#[derive(Clone,Debug,Default)] pub struct Registry{pub enums:BTreeMap<String,Vec<EnumValue>>,
  pub flags:BTreeMap<String,Vec<EnumValue>>,
  pub structs:BTreeMap<String,Vec<(String,String)>>}
impl Registry{
  pub fn add_enum_value(&mut self,enum_name:&str,value:EnumValue){
    let v=self.enums.entry(enum_name.into()).or_default();
    if !v.iter().any(|e|e.name==value.name){v.push(value);}}
  pub fn add_flag_value(&mut self,flag_name:&str,value:EnumValue){
    let v=self.flags.entry(flag_name.into()).or_default();
    if !v.iter().any(|e|e.name==value.name){v.push(value);}} }
pub fn parse_registry_xml(xml:&str)->Registry{
  // Minimal scanner for the subset of vk.xml this generator consumes:
  // <enum name=".." value=".." extends=".."/> and struct member lines.
  let mut reg=Registry::default();
  for line in xml.lines(){
    let l=line.trim();
    if l.starts_with("<enum "){
      let name=attr(l,"name");let value=attr(l,"value").or_else(||attr(l,"bitpos")
        .map(|b|format!("1<<{}",b)));
      let extends=attr(l,"extends");
      if let(Some(n),Some(v))=(name,value){
        let ev=EnumValue{name:n,value:v};
        match extends{Some(e)=>reg.add_enum_value(&e,ev),None=>{}}}}
    if l.starts_with("<member>"){
      // <member><type>uint32_t</type> <name>width</name></member> handled by
      // caller-supplied struct records in this stand-in.
    } }
  reg }
fn attr(tag:&str,key:&str)->Option<String>{
  let pat=format!("{}=\"",key);let start=tag.find(&pat)?+pat.len();
  let end=tag[start..].find('"')?;Some(tag[start..start+end].to_string())}
pub fn generate_enum_function(enum_name:&str,values:&[EnumValue])->String{
  let mut out=format!("const char *to_string({} value)\n{{\n  switch (value) {{\n",
    enum_name);
  for v in values{out+=&format!("    case {}: return \"{}\";\n",v.name,v.name);}
  out+="    default: return \"UNKNOWN\";\n  }\n}\n";out }
pub fn generate_flags_function(flag_name:&str,values:&[EnumValue])->String{
  let lower=flag_name.to_lowercase();
  let mut out=format!("std::string to_string_{}({} flags)\n{{\n",lower,flag_name);
  out+="  std::string result;\n";
  for v in values{out+=&format!(
    "  if (flags & {}) {{ result += \"{} | \"; }}\n",v.name,v.name);}
  out+="  return result;\n}\n";out }
pub fn generate_struct_function(name:&str,members:&[(String,String)])->String{
  let mut out=format!("std::string to_string(const {} &value, int indentation_level)\n{{\n",
    name);
  out+=&format!("  std::stringstream ss;\n  ss << \"{} {{ \";\n",name);
  for(ty,member)in members{
    out+=&format!("  ss << \"{}=\" << to_string(value.{}) << \", \"; // {}\n",
      member,member,ty);}
  out+="  ss << \"}\";\n  return ss.str();\n}\n";out }
pub fn generate_header(enums:&[&str],structs:&[&str])->String{
  let mut out=String::from("#pragma once\nnamespace blender::gpu {\n");
  for e in enums{out+=&format!("const char *to_string({} value);\n",e);}
  for s in structs{out+=&format!(
    "std::string to_string(const {} &value, int indentation_level = 0);\n",s);}
  out+="}  // namespace blender::gpu\n";out }
pub fn generate_all(reg:&Registry)->(String,String){
  let mut enums:Vec<&str>=DEFAULT_ENUMS_TO_GENERATE.to_vec();enums.sort();
  let mut structs:Vec<&str>=DEFAULT_STRUCTS_TO_GENERATE.to_vec();structs.sort();
  let header=generate_header(&enums,&structs);
  let mut body=String::from("namespace blender::gpu {\n");
  for e in &enums{if let Some(values)=reg.enums.get(*e){
    body+=&generate_enum_function(e,values);}}
  for f in DEFAULT_FLAG_TYPES{if let Some(values)=reg.flags.get(*f){
    body+=&generate_flags_function(f,values);}}
  for s in &structs{if let Some(members)=reg.structs.get(*s){
    body+=&generate_struct_function(s,members);}}
  body+="}  // namespace blender::gpu\n";(header,body) }
#[cfg(test)] mod tests{use super::*;
 #[test] fn parse_and_generate(){let xml=r#"
   <enum name="VK_FILTER_NEAREST" value="0" extends="VkFilter"/>
   <enum name="VK_FILTER_LINEAR" value="1" extends="VkFilter"/>
   <enum name="VK_FILTER_LINEAR" value="1" extends="VkFilter"/>"#;
  let reg=parse_registry_xml(xml);
  assert_eq!(reg.enums["VkFilter"].len(),2);
  let code=generate_enum_function("VkFilter",&reg.enums["VkFilter"]);
  assert!(code.contains("case VK_FILTER_LINEAR"));
  let(header,_)=generate_all(&reg);
  assert!(header.contains("to_string(VkFilter value)"));}
 #[test] fn struct_generation(){let code=generate_struct_function("VkExtent2D",
   &[("uint32_t".into(),"width".into()),("uint32_t".into(),"height".into())]);
  assert!(code.contains("width="));assert!(code.contains("value.height"));}}
