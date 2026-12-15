//! Freestyle scene graph: NodeTransform implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/scene_graph/NodeTransform.cpp";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written";


pub type Vec3r = [f64; 3];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BBox { pub min: Vec3r, pub max: Vec3r }
impl Default for BBox { fn default() -> Self { Self { min: [f64::INFINITY;3], max: [f64::NEG_INFINITY;3] } } }
impl BBox {
    pub fn new(min: Vec3r, max: Vec3r) -> Self { Self { min, max } }
    pub fn is_empty(&self) -> bool { (0..3).any(|i| self.min[i] > self.max[i]) }
    pub fn add_point(&mut self, p: Vec3r) { for i in 0..3 { self.min[i]=self.min[i].min(p[i]); self.max[i]=self.max[i].max(p[i]); } }
    pub fn add_box(&mut self, o: &BBox) { if !o.is_empty() { self.add_point(o.min); self.add_point(o.max); } }
    pub fn center(&self) -> Vec3r { std::array::from_fn(|i| (self.min[i]+self.max[i])*0.5) }
    pub fn size(&self) -> Vec3r { std::array::from_fn(|i| (self.max[i]-self.min[i]).max(0.0)) }
}
pub fn bbox_of(points: &[Vec3r]) -> BBox { let mut b=BBox::default(); for p in points { b.add_point(*p); } b }

pub trait SceneVisitor { fn visit(&mut self, kind: &str) { let _ = kind; } }
#[derive(Default)] pub struct RecordingVisitor { pub visited: Vec<String> }
impl SceneVisitor for RecordingVisitor { fn visit(&mut self, kind: &str) { self.visited.push(kind.to_string()); } }

pub type Mat4=[[f64;4];4];
pub fn identity()->Mat4{let mut m=[[0.0;4];4];for i in 0..4{m[i][i]=1.0;}m}
pub fn multiply(a:&Mat4,b:&Mat4)->Mat4{std::array::from_fn(|i|std::array::from_fn(|j|(0..4).map(|k|a[i][k]*b[k][j]).sum()))}
#[derive(Clone, Debug, PartialEq)] pub struct NodeTransform{pub matrix:Mat4,pub bbox:BBox,pub children_bbox:BBox}
impl Default for NodeTransform{fn default()->Self{Self{matrix:identity(),bbox:BBox::default(),children_bbox:BBox::default()}}}
impl NodeTransform{
 pub fn new()->Self{Self::default()}
 pub fn translate(&mut self,x:f64,y:f64,z:f64){let mut m=identity();m[0][3]=x;m[1][3]=y;m[2][3]=z;self.multiply_matrix(&m);}
 pub fn rotate(&mut self,angle_deg:f64,axis:Vec3r){let a=angle_deg.to_radians();let len=(axis[0]*axis[0]+axis[1]*axis[1]+axis[2]*axis[2]).sqrt();if len==0.0{return;}let (x,y,z)=(axis[0]/len,axis[1]/len,axis[2]/len);let (c,s)=(a.cos(),a.sin());let t=1.0-c;let m=[[t*x*x+c,t*x*y-s*z,t*x*z+s*y,0.0],[t*x*y+s*z,t*y*y+c,t*y*z-s*x,0.0],[t*x*z-s*y,t*y*z+s*x,t*z*z+c,0.0],[0.0,0.0,0.0,1.0]];self.multiply_matrix(&m);}
 pub fn scale(&mut self,x:f64,y:f64,z:f64){let mut m=identity();m[0][0]=x;m[1][1]=y;m[2][2]=z;self.multiply_matrix(&m);}
 pub fn multiply_matrix(&mut self,m:&Mat4){self.matrix=multiply(m,&self.matrix);}
 pub fn set_matrix(&mut self,m:Mat4){self.matrix=m;} pub fn matrix(&self)->Mat4{self.matrix}
 pub fn transform_point(&self,p:Vec3r)->Vec3r{std::array::from_fn(|i|self.matrix[i][0]*p[0]+self.matrix[i][1]*p[1]+self.matrix[i][2]*p[2]+self.matrix[i][3])}
 pub fn add_bbox(&mut self,b:&BBox){self.children_bbox.add_box(b); if !b.is_empty(){let mut out=BBox::default(); for x in [b.min[0],b.max[0]]{for y in [b.min[1],b.max[1]]{for z in [b.min[2],b.max[2]]{out.add_point(self.transform_point([x,y,z]));}}} self.bbox.add_box(&out);}}
 pub fn is_scaled(&self)->bool{let m=&self.matrix; let sx=(m[0][0]*m[0][0]+m[1][0]*m[1][0]+m[2][0]*m[2][0]).sqrt(); let sy=(m[0][1]*m[0][1]+m[1][1]*m[1][1]+m[2][1]*m[2][1]).sqrt(); let sz=(m[0][2]*m[0][2]+m[1][2]*m[1][2]+m[2][2]*m[2][2]).sqrt(); (sx-1.0).abs()>1e-9||(sy-1.0).abs()>1e-9||(sz-1.0).abs()>1e-9}
 pub fn accept<V:SceneVisitor>(&self,v:&mut V){v.visit("NodeTransformBefore");v.visit("NodeTransform");v.visit("NodeTransformAfter");}
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let mut t=NodeTransform::new(); t.scale(2.0,1.0,1.0); assert!(t.is_scaled()); t.add_bbox(&BBox::new([0.0;3],[1.0;3])); assert_eq!(t.bbox.max[0],2.0); let mut r=NodeTransform::new(); r.rotate(90.0,[0.0,0.0,1.0]); let p=r.transform_point([1.0,0.0,0.0]); assert!(p[0].abs()<1e-9 && (p[1]-1.0).abs()<1e-9); }
}
