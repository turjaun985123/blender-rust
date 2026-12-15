//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/CulledOccluderSource.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/CulledOccluderSource.cpp";
pub const ORIGINAL_LINES: u32 = 265;
pub const STATUS: &str = "written-partial: view-edge culling over index chains; debug printing omitted";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

pub type Proscenium=[f64;4];
pub const EPSILON:f64=1.0e-6;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Edge{pub a:Vec2,pub b:Vec2,pub center3d:Vec3,pub in_image:bool,pub view_edge:usize}
impl Edge{pub fn center2d(&self)->Vec2{[(self.a[0]+self.b[0])/2.0,(self.a[1]+self.b[1])/2.0]}}
fn inside(p:&Proscenium,pt:Vec2)->bool{pt[0]>=p[0]&&pt[0]<=p[1]&&pt[1]>=p[2]&&pt[1]<=p[3]}
fn crosses(p:&Proscenium,e:&Edge)->bool{inside(p,e.a)||inside(p,e.b)||{
 // midpoint/subdivision check sufficient for culling candidate generation here;
 // exact slab test:
 let d=[e.b[0]-e.a[0],e.b[1]-e.a[1]];let mut t0=0.0;let mut t1=1.0;
 for(o,dir,lo,hi)in[(e.a[0],d[0],p[0],p[1]),(e.a[1],d[1],p[2],p[3])]{
  if dir.abs()<EPSILON{if o<lo||o>hi{return false;}}else{let mut ta=(lo-o)/dir;let mut tb=(hi-o)/dir;if ta>tb{std::mem::swap(&mut ta,&mut tb);}t0=t0.max(ta);t1=t1.min(tb);if t0>t1{return false;}}}true}}
/// Keep, per view edge, the FEdge closest (projected) to the view proscenium
/// centre among in-image edges; out-of-image edges crossing the proscenium
/// expand the occluder proscenium. Mirrors the best-occluder-target search.
pub fn cull_view_edges(chains:&[Vec<Edge>],view:&Proscenium,extensive:bool)->(Vec<usize>,Proscenium){
 let centre=[(view[0]+view[1])/2.0,(view[2]+view[3])/2.0];
 let mut kept=Vec::new();let mut occ=*view;let mut occ_init=false;
 for chain in chains{
  let mut best:Option<(usize,f64)>=None;
  for(i,e)in chain.iter().enumerate(){
   if !e.in_image&&crosses(view,e){
    if !occ_init{occ=[e.a[0],e.a[0],e.a[1],e.a[1]];occ_init=true;}
    for pt in[e.a,e.b]{occ[0]=occ[0].min(pt[0]);occ[1]=occ[1].max(pt[0]);occ[2]=occ[2].min(pt[1]);occ[3]=occ[3].max(pt[1]);}
   }
   if e.in_image||extensive{
    let d=dist2(e.center2d(),centre);
    if best.map_or(true,|(_,bd)|d<bd){best=Some((i,d));}
   }
  }
  if let Some((i,_))=best{kept.push(chain[i].view_edge);}
 }
 (kept,occ)}
#[derive(Clone,Debug,Default)]
pub struct CulledCursor{pub items:Vec<Edge>,pub index:usize,pub valid:bool,pub proscenium:Proscenium}
impl CulledCursor{
 pub fn begin(&mut self){self.index=0;self.valid=!self.items.is_empty();self.test_current();}
 pub fn test_current(&mut self)->bool{
  // Skip edges whose centre lies far outside proscenium (epsilon margin).
  while self.valid&&self.index<self.items.len(){
   let c=self.items[self.index].center2d();
   if c[0]>=self.proscenium[0]-EPSILON&&c[0]<=self.proscenium[1]+EPSILON&&c[1]>=self.proscenium[2]-EPSILON&&c[1]<=self.proscenium[3]+EPSILON{return true;}
   self.index+=1;}
  self.valid=false;false}
 pub fn next(&mut self)->bool{if !self.valid{return false;}self.index+=1;self.valid=self.index<self.items.len();self.valid&&self.test_current()}
 pub fn get_occluder_proscenium(&self)->Proscenium{self.proscenium}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn culls_to_closest(){let e=|x,in_image,ve|Edge{a:[x,0.0],b:[x,1.0],center3d:[0.0;3],in_image,view_edge:ve};
  let(kept,_)=cull_view_edges(&[vec![e(9.0,true,1),e(0.5,true,2)]],&[0.0,1.0,0.0,1.0],true);assert_eq!(kept,vec![2]);}}
