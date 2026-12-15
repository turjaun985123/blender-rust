//! Rust conversion of upstream Blender file `intern/cycles/util/rect.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/rect.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 61;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Int4{pub x:i32,pub y:i32,pub z:i32,pub w:i32}
pub fn make_int4(x:i32,y:i32,z:i32,w:i32)->Int4{Int4{x,y,z,w}}
/// Rect stored as (x_min,y_min,x_max,y_max) in an int4.
pub fn rect_from_shape(x0:i32,y0:i32,w:i32,h:i32)->Int4{make_int4(x0,y0,x0+w,y0+h)}
pub fn rect_expand(rect:Int4,d:i32)->Int4{make_int4(rect.x-d,rect.y-d,rect.z+d,rect.w+d)}
pub fn rect_clip(a:Int4,b:Int4)->Int4{make_int4(a.x.max(b.x),a.y.max(b.y),a.z.min(b.z),a.w.min(b.w))}
pub fn rect_is_valid(rect:Int4)->bool{rect.z>rect.x&&rect.w>rect.y}
pub fn coord_to_local_index(rect:Int4,x:i32,y:i32)->i32{(y-rect.y)*(rect.z-rect.x)+(x-rect.x)}
pub fn local_index_to_coord(rect:Int4,index:i32)->Option<(i32,i32)>{
 let w=rect.z-rect.x; if w<=0||index<0||index>=rect_size(rect){return None;}
 Some((rect.x+index%w,rect.y+index/w))}
pub fn rect_size(rect:Int4)->i32{((rect.z-rect.x).max(0))*((rect.w-rect.y).max(0))}
pub fn rect_width(r:Int4)->i32{(r.z-r.x).max(0)}
pub fn rect_height(r:Int4)->i32{(r.w-r.y).max(0)}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let r=rect_from_shape(2,3,4,5);
 assert_eq!(rect_size(r),20);assert_eq!(local_index_to_coord(r,0),Some((2,3)));
 assert!(rect_is_valid(rect_clip(r,rect_from_shape(0,0,4,4))));}}
