//! Rust port of `source/blender/freestyle/intern/stroke/StrokeIO.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/StrokeIO.cpp";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written-partial: binary stroke file format as text lines";
pub fn write_stroke(points:&[[f64;2]])->String{points.iter().map(|p|format!("{} {}\n",p[0],p[1])).collect()}
pub fn read_stroke(s:&str)->Result<Vec<[f64;2]>,String>{s.lines().filter(|l|!l.trim().is_empty()).map(|l|{let mut it=l.split_whitespace();Ok([it.next().ok_or("x")?.parse().map_err(|_|"x")?,it.next().ok_or("y")?.parse().map_err(|_|"y")?])}).collect()}
#[cfg(test)] mod tests{use super::*;#[test] fn io(){assert_eq!(read_stroke(&write_stroke(&[[1.0,2.0]])).unwrap(),vec![[1.0,2.0]]);}}
