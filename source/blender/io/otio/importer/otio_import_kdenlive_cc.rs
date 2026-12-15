//! Rust equivalent of upstream Blender file `source/blender/io/otio/importer/otio_import_kdenlive.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/importer/otio_import_kdenlive.cc";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct GeneratorReference{pub generator_kind:String,
 pub kdenlive_parameters:Vec<(String,String)>}
pub fn kdenlive_generator_type(generator:&GeneratorReference)->Option<&'static str>{
 if generator.generator_kind=="kdenlive:SolidColor"{Some("Color")}else{None}}
pub fn hex_to_color(hex:&str)->Vec<f64>{
 let h=hex.trim_start_matches('#');let v=u32::from_str_radix(h,16).unwrap_or(0);
 vec![((v>>16)&255) as f64/255.0,((v>>8)&255) as f64/255.0,(v&255) as f64/255.0,1.0]}
pub fn kdenlive_strip_properties(generator:Option<&GeneratorReference>)->Vec<(String,Vec<f64>)>{
 let mut properties=Vec::new();
 if let Some(gen)=generator{
  if let Some((_,color))=gen.kdenlive_parameters.iter().find(|(k,_)|k=="color"){
   if let Some(hex)=color.strip_prefix("0x"){
     properties.push(("color".into(),hex_to_color(hex)));}}}
 properties}
#[cfg(test)] mod tests{use super::*;#[test] fn kdenlive(){
 let gen=GeneratorReference{generator_kind:"kdenlive:SolidColor".into(),
  kdenlive_parameters:vec![("color".into(),"0xff8000".into())]};
 assert_eq!(kdenlive_generator_type(&gen),Some("Color"));
 assert_eq!(kdenlive_strip_properties(Some(&gen))[0].1[0],1.0);}}
