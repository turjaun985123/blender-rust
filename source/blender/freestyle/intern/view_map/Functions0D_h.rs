//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/Functions0D.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/Functions0D.h";
pub const ORIGINAL_LINES: u32 = 493;
pub const STATUS: &str = "written-partial: Python callback (py_uf0D) omitted";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Debug,Default)]
pub struct Vertex0D{pub point3d:Vec3,pub point2d:Vec3,pub curvilinear_abscissa:f32,pub parameter:f32,
 pub shape_id:(i64,i64),pub qi:u32,pub nature:u32,pub shape:Option<usize>,pub occludee:Option<usize>,
 pub occluders:Vec<usize>,pub material:u32,pub z_discontinuity:f64,pub orientation2d:Vec3,pub orientation3d:Vec3}
pub trait UnaryFunction0D{type Output;fn name(&self)->&'static str;fn eval(&self,it:&[Vertex0D],index:usize)->Result<Self::Output,i32>;}
pub struct GetXF0D;
impl UnaryFunction0D for GetXF0D{type Output=f64;fn name(&self)->&'static str{"GetXF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<f64,i32>{it.get(index).map(|v|v.point3d[0]).ok_or(-1)}}
pub struct GetYF0D;
impl UnaryFunction0D for GetYF0D{type Output=f64;fn name(&self)->&'static str{"GetYF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<f64,i32>{it.get(index).map(|v|v.point3d[1]).ok_or(-1)}}
pub struct GetZF0D;
impl UnaryFunction0D for GetZF0D{type Output=f64;fn name(&self)->&'static str{"GetZF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<f64,i32>{it.get(index).map(|v|v.point3d[2]).ok_or(-1)}}
pub struct GetProjectedXF0D;
impl UnaryFunction0D for GetProjectedXF0D{type Output=f64;fn name(&self)->&'static str{"GetProjectedXF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<f64,i32>{it.get(index).map(|v|v.point2d[0]).ok_or(-1)}}
pub struct GetProjectedYF0D;
impl UnaryFunction0D for GetProjectedYF0D{type Output=f64;fn name(&self)->&'static str{"GetProjectedYF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<f64,i32>{it.get(index).map(|v|v.point2d[1]).ok_or(-1)}}
pub struct GetProjectedZF0D;
impl UnaryFunction0D for GetProjectedZF0D{type Output=f64;fn name(&self)->&'static str{"GetProjectedZF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<f64,i32>{it.get(index).map(|v|v.point2d[2]).ok_or(-1)}}
pub struct GetCurvilinearAbscissaF0D;
impl UnaryFunction0D for GetCurvilinearAbscissaF0D{type Output=f32;fn name(&self)->&'static str{"GetCurvilinearAbscissaF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<f32,i32>{it.get(index).map(|v|v.curvilinear_abscissa).ok_or(-1)}}
pub struct GetParameterF0D;
impl UnaryFunction0D for GetParameterF0D{type Output=f32;fn name(&self)->&'static str{"GetParameterF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<f32,i32>{it.get(index).map(|v|v.parameter).ok_or(-1)}}
pub struct ShapeIdF0D;
impl UnaryFunction0D for ShapeIdF0D{type Output=(i64,i64);fn name(&self)->&'static str{"ShapeIdF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<(i64,i64),i32>{it.get(index).map(|v|v.shape_id).ok_or(-1)}}
pub struct QuantitativeInvisibilityF0D;
impl UnaryFunction0D for QuantitativeInvisibilityF0D{type Output=u32;fn name(&self)->&'static str{"QuantitativeInvisibilityF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<u32,i32>{it.get(index).map(|v|v.qi).ok_or(-1)}}
pub struct CurveNatureF0D;
impl UnaryFunction0D for CurveNatureF0D{type Output=u32;fn name(&self)->&'static str{"CurveNatureF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<u32,i32>{it.get(index).map(|v|v.nature).ok_or(-1)}}
pub struct GetShapeF0D;
impl UnaryFunction0D for GetShapeF0D{type Output=Option<usize>;fn name(&self)->&'static str{"GetShapeF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<Option<usize>,i32>{it.get(index).map(|v|v.shape).ok_or(-1)}}
pub struct GetOccludeeF0D;
impl UnaryFunction0D for GetOccludeeF0D{type Output=Option<usize>;fn name(&self)->&'static str{"GetOccludeeF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<Option<usize>,i32>{it.get(index).map(|v|v.occludee).ok_or(-1)}}
pub struct MaterialF0D;
impl UnaryFunction0D for MaterialF0D{type Output=u32;fn name(&self)->&'static str{"MaterialF0D"}fn eval(&self,it:&[Vertex0D],index:usize)->Result<u32,i32>{it.get(index).map(|v|v.material).ok_or(-1)}}

pub struct VertexOrientation2DF0D; pub struct VertexOrientation3DF0D;
pub struct Curvature2DAngleF0D; pub struct ZDiscontinuityF0D; pub struct Normal2DF0D; pub struct GetOccludersF0D;
impl UnaryFunction0D for GetOccludersF0D{type Output=Vec<usize>;fn name(&self)->&'static str{"GetOccludersF0D"}
 fn eval(&self,it:&[Vertex0D],i:usize)->Result<Vec<usize>,i32>{it.get(i).map(|v|{let mut o=v.occluders.clone();o.sort_unstable();o.dedup();o}).ok_or(-1)}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn getters(){let v=vec![Vertex0D{point3d:[1.0,2.0,3.0],..Default::default()}];
  assert_eq!(GetXF0D.eval(&v,0),Ok(1.0));assert_eq!(GetZF0D.eval(&v,9),Err(-1));}}
