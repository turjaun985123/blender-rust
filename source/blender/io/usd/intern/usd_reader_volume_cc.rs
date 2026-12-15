//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_volume.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_volume.cc";
pub const ORIGINAL_LINES: u32 = 81;
pub const STATUS: &str = "written-partial: pxr UsdVol field/filepath sampling, BKE volume/object creation, blendfile-relative path conversion";


#[derive(Clone,Debug,Default)] pub struct Volume{pub filepath:String,pub is_sequence:bool,pub frame_start:i32,pub frame_duration:i32,pub frame_offset:i32}
#[derive(Clone,Debug,Default)] pub struct Field{pub name:String,pub prim_type:String,pub filepath:Option<String>,pub resolved_path:String,pub time_samples:Vec<f64>}
/// Decode the frame number embedded in a sequence filename (last digit run
/// before the extension); 0 when absent.
pub fn path_sequence_decode(path:&str)->i32{
 let stem=path.rsplit('/').next().unwrap_or(path);
 let stem=stem.rsplit_once('.').map_or(stem,|(s,_)|s);
 let digits:String=stem.chars().rev().take_while(|c|c.is_ascii_digit()).collect::<String>().chars().rev().collect();
 digits.parse().unwrap_or(0)}
pub fn make_relative(path:&str,base_dir:&str)->String{
 if path.starts_with("//")||!path.starts_with('/'){return path.to_string();}
 format!("//{}",path.strip_prefix(base_dir).unwrap_or(path).trim_start_matches('/'))}
#[derive(Clone,Debug)] pub struct UsdVolumeReader{pub name:String,pub relative_path:bool,pub object_kind:Option<String>,pub volume:Volume,pub xform_read:bool}
impl UsdVolumeReader{
 pub fn new(name:String,relative_path:bool)->Self{Self{name,relative_path,object_kind:None,volume:Volume::default(),xform_read:false}}
 pub fn create_object(&mut self){self.object_kind=Some("VOLUME".into());}
 pub fn read_object_data(&mut self,fields:&[Field],blend_dir:&str){
  for f in fields{
   if f.prim_type!="OpenVDBAsset"{continue;}
   if f.filepath.is_none(){continue;}
   self.volume.filepath=f.resolved_path.clone();
   if self.relative_path{self.volume.filepath=make_relative(&self.volume.filepath,blend_dir);}
   if !f.time_samples.is_empty(){
    let start=*f.time_samples.first().unwrap() as i32;
    let end=*f.time_samples.last().unwrap() as i32;
    let offset=path_sequence_decode(&self.volume.filepath);
    self.volume.is_sequence=true;
    self.volume.frame_start=start;
    self.volume.frame_duration=(end-start)+1;
    self.volume.frame_offset=offset-1;
   }
  }
  self.xform_read=true;}
}
#[cfg(test)] mod tests{use super::*;#[test] fn sequence(){let mut r=UsdVolumeReader::new("V".into(),false);r.create_object();
 r.read_object_data(&[Field{name:"density".into(),prim_type:"OpenVDBAsset".into(),filepath:Some("x".into()),resolved_path:"/tmp/smoke_0042.vdb".into(),time_samples:vec![1.0,10.0]}],"/tmp");
 assert!(r.volume.is_sequence);assert_eq!(r.volume.frame_duration,10);assert_eq!(r.volume.frame_offset,41);}
#[test] fn decode(){assert_eq!(path_sequence_decode("/a/b.vdb"),0);assert_eq!(path_sequence_decode("f_7.vdb"),7);}}
