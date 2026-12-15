//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/Interface0D.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/Interface0D.cpp";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written";

/// Base-class defaults: upstream sets a Python TypeError and returns
/// 0 / nullptr / Nature::POINT. Here the error is an explicit value.
#[derive(Clone,Debug,PartialEq)]
pub struct NotOverridden(pub &'static str);
impl std::fmt::Display for NotOverridden{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
 write!(f,"method {}() not properly overridden",self.0)}}
pub const NATURE_POINT:u32=1;
pub fn base_get_x()->Result<f64,NotOverridden>{Err(NotOverridden("getX"))}
pub fn base_get_y()->Result<f64,NotOverridden>{Err(NotOverridden("getY"))}
pub fn base_get_z()->Result<f64,NotOverridden>{Err(NotOverridden("getZ"))}
pub fn base_get_point3d()->Result<[f64;3],NotOverridden>{Err(NotOverridden("getPoint3D"))}
pub fn base_get_projected_x()->Result<f64,NotOverridden>{Err(NotOverridden("getProjectedX"))}
pub fn base_get_projected_y()->Result<f64,NotOverridden>{Err(NotOverridden("getProjectedY"))}
pub fn base_get_projected_z()->Result<f64,NotOverridden>{Err(NotOverridden("getProjectedZ"))}
pub fn base_get_point2d()->Result<[f64;2],NotOverridden>{Err(NotOverridden("getPoint2D"))}
pub fn base_get_fedge()->Result<Option<usize>,NotOverridden>{Err(NotOverridden("getFEdge"))}
pub fn base_get_id()->Result<(i64,i64),NotOverridden>{Err(NotOverridden("getId"))}
pub fn base_get_nature()->Result<u32,NotOverridden>{Err(NotOverridden("getNature"))}
pub fn base_cast_to_svertex()->Result<Option<usize>,NotOverridden>{Err(NotOverridden("castToSVertex"))}
pub fn base_cast_to_view_vertex()->Result<Option<usize>,NotOverridden>{Err(NotOverridden("castToViewVertex"))}
pub fn base_cast_to_non_t_vertex()->Result<Option<usize>,NotOverridden>{Err(NotOverridden("castToNonTVertex"))}
pub fn base_cast_to_t_vertex()->Result<Option<usize>,NotOverridden>{Err(NotOverridden("castToTVertex"))}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults_error(){assert_eq!(base_get_x().unwrap_err().to_string(),"method getX() not properly overridden");}}
