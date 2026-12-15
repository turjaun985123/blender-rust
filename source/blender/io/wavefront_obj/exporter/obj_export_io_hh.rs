//! Rust equivalent of upstream `source/blender/io/wavefront_obj/exporter/obj_export_io.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/exporter/obj_export_io.hh";
pub const ORIGINAL_LINES: u32 = 218;
pub const STATUS: &str = "written";

/// Chunked in-memory text buffer for OBJ/MTL output (64 KiB blocks).
pub struct FormatHandler{blocks:Vec<Vec<u8>>,chunk_size:usize}
impl Default for FormatHandler{fn default()->Self{Self::new(64*1024)}}
impl FormatHandler{
 pub fn new(chunk_size:usize)->Self{Self{blocks:Vec::new(),chunk_size:chunk_size.max(1)}}
 pub fn block_count(&self)->usize{self.blocks.len()}
 pub fn get_as_string(&self)->String{self.blocks.iter().flat_map(|b|b.iter()).map(|&c|c as char).collect()}
 pub fn append_from(&mut self,other:&mut FormatHandler){self.blocks.append(&mut other.blocks);}
 pub fn take_bytes(&mut self)->Vec<u8>{let out=self.blocks.concat();self.blocks.clear();out}
 fn write_impl(&mut self,s:&str){
  if self.blocks.last().map(|b|b.capacity()-b.len()<s.len()).unwrap_or(true){
   let mut b=Vec::new();b.reserve(s.len().max(self.chunk_size));self.blocks.push(b);}
  self.blocks.last_mut().unwrap().extend_from_slice(s.as_bytes());}
 pub fn write_obj_vertex(&mut self,x:f32,y:f32,z:f32){self.write_impl(&format!("v {:.6} {:.6} {:.6}\n",x,y,z));}
 pub fn write_obj_vertex_color(&mut self,x:f32,y:f32,z:f32,r:f32,g:f32,b:f32){self.write_impl(&format!("v {:.6} {:.6} {:.6} {:.4} {:.4} {:.4}\n",x,y,z,r,g,b));}
 pub fn write_obj_uv(&mut self,x:f32,y:f32){self.write_impl(&format!("vt {:.6} {:.6}\n",x,y));}
 pub fn write_obj_normal(&mut self,x:f32,y:f32,z:f32){self.write_impl(&format!("vn {:.4} {:.4} {:.4}\n",x,y,z));}
 pub fn write_obj_face_begin(&mut self){self.write_impl("f");}
 pub fn write_obj_face_end(&mut self){self.write_obj_newline();}
 pub fn write_obj_face_v_uv_normal(&mut self,v:i32,uv:i32,n:i32){self.write_impl(&format!(" {}/{}/{}",v,uv,n));}
 pub fn write_obj_face_v_normal(&mut self,v:i32,n:i32){self.write_impl(&format!(" {}//{}",v,n));}
 pub fn write_obj_face_v_uv(&mut self,v:i32,uv:i32){self.write_impl(&format!(" {}/{}",v,uv));}
 pub fn write_obj_face_v(&mut self,v:i32){self.write_impl(&format!(" {}",v));}
 pub fn write_obj_usemtl(&mut self,s:&str){self.write_impl(&format!("usemtl {}\n",s));}
 pub fn write_obj_mtllib(&mut self,s:&str){self.write_impl(&format!("mtllib {}\n",s));}
 pub fn write_obj_smooth(&mut self,s:i32){self.write_impl(&format!("s {}\n",s));}
 pub fn write_obj_group(&mut self,s:&str){self.write_impl(&format!("g {}\n",s));}
 pub fn write_obj_object(&mut self,s:&str){self.write_impl(&format!("o {}\n",s));}
 pub fn write_obj_edge(&mut self,a:i32,b:i32){self.write_impl(&format!("l {} {}\n",a,b));}
 pub fn write_obj_cstype(&mut self){self.write_impl("cstype bspline\n");}
 pub fn write_obj_nurbs_degree(&mut self,deg:i32){self.write_impl(&format!("deg {}\n",deg));}
 pub fn write_obj_curve_begin(&mut self){self.write_impl("curv");}
 pub fn write_obj_curve_end(&mut self){self.write_obj_newline();}
 pub fn write_obj_nurbs_parm_begin(&mut self){self.write_impl("parm u");}
 pub fn write_obj_nurbs_parm(&mut self,v:f32){self.write_impl(&format!(" {:.6}",v));}
 pub fn write_obj_nurbs_parm_end(&mut self){self.write_impl("\n");}
 pub fn write_obj_nurbs_group_end(&mut self){self.write_impl("end\n");}
 pub fn write_obj_newline(&mut self){self.write_impl("\n");}
 pub fn write_mtl_newmtl(&mut self,s:&str){self.write_impl(&format!("newmtl {}\n",s));}
 pub fn write_mtl_float(&mut self,ty:&str,v:f32){self.write_impl(&format!("{} {:.6}\n",ty,v));}
 pub fn write_mtl_float3(&mut self,ty:&str,r:f32,g:f32,b:f32){self.write_impl(&format!("{} {:.6} {:.6} {:.6}\n",ty,r,g,b));}
 pub fn write_mtl_illum(&mut self,mode:i32){self.write_impl(&format!("illum {}\n",mode));}
 pub fn write_mtl_map(&mut self,ty:&str,options:&str,value:&str){self.write_impl(&format!("{}{} {}\n",ty,options,value));}
 pub fn write_string(&mut self,s:&str){self.write_impl(&format!("{}\n",s));}
}
#[cfg(test)]mod tests{use super::*;
#[test]fn formats(){let mut h=FormatHandler::default();h.write_obj_vertex(1.,2.,3.);h.write_obj_uv(0.5,0.25);h.write_obj_normal(0.,0.,1.);h.write_obj_face_begin();h.write_obj_face_v_uv_normal(1,1,1);h.write_obj_face_end();
 assert_eq!(h.get_as_string(),"v 1.000000 2.000000 3.000000\nvt 0.500000 0.250000\nvn 0.0000 0.0000 1.0000\nf 1/1/1\n");}
#[test]fn chunking(){let mut h=FormatHandler::new(4);h.write_string("abcdefghij");assert!(h.block_count()>=1);assert_eq!(h.get_as_string(),"abcdefghij\n");}
}
