//! Rust equivalent of upstream Blender file `source/blender/io/ply/importer/ply_import_buffer.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/ply/importer/ply_import_buffer.hh";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

pub const DEFAULT_READ_BUFFER_SIZE:usize=64*1024;
pub fn is_newline(b:u8)->bool{b==b'\n'||b==b'\r'}
#[derive(Clone,Debug)] pub struct PlyReadBuffer{data:Vec<u8>,pos:usize,pub is_binary:bool,pub read_buffer_size:usize}
impl PlyReadBuffer{
 pub fn from_bytes(data:Vec<u8>)->Self{Self{data,pos:0,is_binary:false,read_buffer_size:DEFAULT_READ_BUFFER_SIZE}}
 pub fn from_file(path:&std::path::Path)->std::io::Result<Self>{
  Ok(Self::from_bytes(std::fs::read(path)?))}
 pub fn after_header(&mut self,is_binary:bool){self.is_binary=is_binary;}
 pub fn remaining(&self)->usize{self.data.len()-self.pos}
 pub fn try_read_line(&mut self)->Option<Vec<u8>>{
  if self.pos>=self.data.len(){return None;}
  let start=self.pos;
  while self.pos<self.data.len()&&!is_newline(self.data[self.pos]){self.pos+=1;}
  let line=self.data[start..self.pos].to_vec();
  // Consume \r\n or \n.
  if self.pos<self.data.len()&&self.data[self.pos]==b'\r'{self.pos+=1;}
  if self.pos<self.data.len()&&self.data[self.pos]==b'\n'{self.pos+=1;}
  Some(line)}
 pub fn read_line(&mut self)->Result<Vec<u8>,String>{
  if self.is_binary{return Err("PLY read_line should not be used in binary mode".into());}
  self.try_read_line().ok_or_else(||"PLY text line did not fit into the read buffer".to_string())}
 pub fn read_bytes(&mut self,size:usize)->Option<Vec<u8>>{
  if self.remaining()<size{return None;}
  let out=self.data[self.pos..self.pos+size].to_vec();self.pos+=size;Some(out)}
 pub fn refill_buffer(&mut self)->bool{self.remaining()>0}}

#[cfg(test)] mod tests{use super::*;#[test] fn decl(){assert_eq!(DEFAULT_READ_BUFFER_SIZE,65536);}}
