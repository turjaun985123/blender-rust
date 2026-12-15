//! 
//! Third-party: QuadriFlow, BSD-3-Clause-style (SPDX:MIT per README.blender), (c) 2018 Huang, Zhou, Niessner, Shewchuk, Guibas.
//! Rust re-expression; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/src/serialize.hpp";
pub const ORIGINAL_LINES: u32 = 127;
pub const STATUS: &str = "written";

use std::io::{Read,Write};
pub fn save_i32(w:&mut dyn Write,v:i32)->std::io::Result<()>{w.write_all(&v.to_le_bytes())}
pub fn read_i32(r:&mut dyn Read)->std::io::Result<i32>{let mut b=[0u8;4];r.read_exact(&mut b)?;Ok(i32::from_le_bytes(b))}
pub fn save_f64(w:&mut dyn Write,v:f64)->std::io::Result<()>{w.write_all(&v.to_le_bytes())}
pub fn read_f64(r:&mut dyn Read)->std::io::Result<f64>{let mut b=[0u8;8];r.read_exact(&mut b)?;Ok(f64::from_le_bytes(b))}
/// Matrix: rows, cols (i32), then row-major f64 buffer (Eigen column-major order flattened by caller).
pub fn save_matrix(w:&mut dyn Write,rows:i32,cols:i32,data:&[f64])->std::io::Result<()>{save_i32(w,rows)?;save_i32(w,cols)?;for&x in data{save_f64(w,x)?}Ok(())}
pub fn read_matrix(r:&mut dyn Read)->std::io::Result<(i32,i32,Vec<f64>)>{let rows=read_i32(r)?;let cols=read_i32(r)?;let mut d=Vec::new();for _ in 0..rows*cols{d.push(read_f64(r)?)}Ok((rows,cols,d))}
pub fn save_vec_i32(w:&mut dyn Write,p:&[i32])->std::io::Result<()>{save_i32(w,p.len()as i32)?;for&x in p{save_i32(w,x)?}Ok(())}
pub fn read_vec_i32(r:&mut dyn Read)->std::io::Result<Vec<i32>>{let n=read_i32(r)?;let mut v=Vec::new();for _ in 0..n{v.push(read_i32(r)?)}Ok(v)}
pub fn save_map_i32(w:&mut dyn Write,p:&std::collections::BTreeMap<i32,i32>)->std::io::Result<()>{save_i32(w,p.len()as i32)?;for(&k,&v)in p{save_i32(w,k)?;save_i32(w,v)?}Ok(())}
pub fn read_map_i32(r:&mut dyn Read)->std::io::Result<std::collections::BTreeMap<i32,i32>>{let n=read_i32(r)?;let mut m=std::collections::BTreeMap::new();for _ in 0..n{let k=read_i32(r)?;let v=read_i32(r)?;m.insert(k,v);}Ok(m)}
pub fn save_set_i32(w:&mut dyn Write,p:&std::collections::BTreeSet<i32>)->std::io::Result<()>{save_vec_i32(w,&p.iter().cloned().collect::<Vec<_>>())}
pub fn read_set_i32(r:&mut dyn Read)->std::io::Result<std::collections::BTreeSet<i32>>{Ok(read_vec_i32(r)?.into_iter().collect())}
#[cfg(test)] mod tests{use super::*; #[test] fn t(){let mut b=Vec::new();save_vec_i32(&mut b,&[1,2]).unwrap();assert_eq!(read_vec_i32(&mut &b[..]).unwrap(),vec![1,2]);let mut b=Vec::new();save_matrix(&mut b,1,2,&[3.0,4.0]).unwrap();assert_eq!(read_matrix(&mut &b[..]).unwrap().2,vec![3.0,4.0]);}}
