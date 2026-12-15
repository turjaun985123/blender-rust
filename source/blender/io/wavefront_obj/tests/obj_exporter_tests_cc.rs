//! Rust equivalent of upstream `source/blender/io/wavefront_obj/tests/obj_exporter_tests.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/tests/obj_exporter_tests.cc";
pub const ORIGINAL_LINES: u32 = 635;
pub const STATUS: &str = "written-partial: .blend golden-file regression fixtures omitted; writer/filter/frame-name logic tested as pure functions";

pub fn append_frame_to_filename(filepath:&str,frame:i32)->Option<String>{
 if filepath.is_empty(){return None;}
 let (base,ext)=filepath.rsplit_once('.').unwrap_or((filepath,"obj"));
 if frame<0{Some(format!("{}_-{:04}.{}",base,frame.unsigned_abs(),ext))}
 else{Some(format!("{}_{:04}.{}",base,frame,ext))}}
pub fn strings_equal_after_first_lines(a:&str,b:&str,skip:usize)->bool{
 a.lines().skip(skip).collect::<Vec<_>>()==b.lines().skip(skip).collect::<Vec<_>>()}
#[derive(Clone,Debug,Default)]
pub struct SceneObject{pub name:String,pub is_curve:bool,pub selected:bool}
pub fn filter_objects(objects:&[SceneObject],curves_as_nurbs:bool,selected_only:bool)->(usize,usize){
 let mut meshes=0;let mut curves=0;
 for o in objects{if selected_only&&!o.selected{continue;}
  if o.is_curve&&curves_as_nurbs{curves+=1;}else{meshes+=1;}}
 (meshes,curves)}
pub fn write_header(version:&str)->String{format!("# Blender {}\n# www.blender.org\n",version)}
pub fn write_mtllib(mtl_path:&str)->String{
 format!("mtllib {}\n",mtl_path.rsplit(['/', '\\']).next().unwrap_or(mtl_path))}
/// Chunked buffer: blocks of at most `chunk_size` bytes.
pub fn chunked_write(text:&str,chunk_size:usize)->Vec<Vec<u8>>{
 text.as_bytes().chunks(chunk_size.max(1)).map(|c|c.to_vec()).collect()}
#[cfg(test)]mod tests{use super::*;
#[test]fn frame_names(){assert_eq!(append_frame_to_filename("a.obj",-3).unwrap(),"a_-0003.obj");
 assert_eq!(append_frame_to_filename("a.obj",42).unwrap(),"a_0042.obj");
 assert_eq!(append_frame_to_filename("a.obj",123456).unwrap(),"a_123456.obj");}
#[test]fn header_and_mtllib(){assert!(write_header("4.2").starts_with("# Blender"));
 assert_eq!(write_mtllib("/tmp/x.mtl"),"mtllib x.mtl\n");}
#[test]fn chunking(){let blocks=chunked_write("abcdefghij",4);assert_eq!(blocks.len(),3);
 assert_eq!(blocks.concat(),b"abcdefghij");}
#[test]fn filtering(){let objs:Vec<SceneObject>=(0..21).map(|i|SceneObject{name:format!("o{}",i),is_curve:i<3,selected:i==0}).collect();
 assert_eq!(filter_objects(&objs,false,false),(21,0));
 assert_eq!(filter_objects(&objs,true,false),(18,3));
 assert_eq!(filter_objects(&objs,false,true),(1,0));}
#[test]fn golden_compare_skips_header(){assert!(strings_equal_after_first_lines("# v1\nf 1 2 3\n","# v2\nf 1 2 3\n",1));}
}
