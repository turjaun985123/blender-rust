//! Rust port of `source/blender/freestyle/intern/stroke/Operators.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/Operators.cpp";
pub const ORIGINAL_LINES: u32 = 1345;
pub const STATUS: &str = "written-partial: chaining predicate/iterator internals approximated by endpoint matching; Python shaders as indices";
pub type Real=f64; pub type Vec2=[Real;2]; pub type Vec3=[Real;3];
pub fn v3_add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v3_sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v3_scale(a:Vec3,s:Real)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v3_dot(a:Vec3,b:Vec3)->Real{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v3_cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v3_len(a:Vec3)->Real{v3_dot(a,a).sqrt()}
pub fn v3_norm(a:Vec3)->Vec3{let l=v3_len(a);if l<1e-12{[0.0;3]}else{v3_scale(a,1.0/l)}}
pub fn v3_lerp(a:Vec3,b:Vec3,t:Real)->Vec3{v3_add(a,v3_scale(v3_sub(b,a),t))}
pub fn v2_lerp(a:Vec2,b:Vec2,t:Real)->Vec2{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t]}

#[derive(Clone,Debug,Default)] pub struct Interface1D{pub id:usize,pub points:Vec<Vec2>,pub points3d:Vec<Vec3>,pub qi:u32,pub shape_id:u32,pub timestamp:u32,pub chaining_timestamp:u32,pub nature:u32,pub material_id:u32}
impl Interface1D{pub fn length(&self)->Real{self.points.windows(2).map(|w|((w[1][0]-w[0][0]).powi(2)+(w[1][1]-w[0][1]).powi(2)).sqrt()).sum()}
 pub fn is_contour(&self)->bool{self.nature&1!=0} pub fn is_external_contour(&self)->bool{self.nature&2!=0}}
#[derive(Clone,Debug,Default)] pub struct StrokeData{pub source:Option<usize>,pub points:Vec<Vec2>,pub shaders:Vec<usize>}
#[derive(Default)] pub struct Operators{pub view_edges:Vec<Interface1D>,pub chains:Vec<Interface1D>,pub strokes:Vec<StrokeData>,pub current_is_chains:bool}
impl Operators{
 pub fn current(&self)->&Vec<Interface1D>{if self.current_is_chains{&self.chains}else{&self.view_edges}}
 pub fn select<F:FnMut(&Interface1D)->bool>(&mut self,mut pred:F)->usize{let before=self.current().len();let kept:Vec<_>=self.current().iter().filter(|e|pred(e)).cloned().collect();let n=kept.len();if self.current_is_chains{self.chains=kept;}else{self.view_edges=kept;}let _=before;n}
 pub fn chain<F:FnMut(&Interface1D)->bool>(&mut self,start:usize,mut pred:F)->usize{
   // Greedy chaining: start edge, then repeatedly append nearest-endpoint edge passing pred.
   let mut pool=self.view_edges.clone();if start>=pool.len(){return 0;}
   let mut chain=pool.remove(start);let mut used=1;
   loop{let end=*chain.points.last().unwrap_or(&[0.0,0.0]);let mut best:Option<(usize,Real,bool)>=None;
     for (i,e) in pool.iter().enumerate(){if !pred(e)||e.points.is_empty(){continue;}
       for (rev,p) in [(false,e.points[0]),(true,*e.points.last().unwrap())]{let d=(p[0]-end[0]).powi(2)+(p[1]-end[1]).powi(2);if best.map(|(_,bd,_)|d<bd).unwrap_or(true){best=Some((i,d,rev));}}}
     match best{Some((i,d,rev)) if d<1e-6=>{let e=pool.remove(i);let mut pts=e.points.clone();if rev{pts.reverse();}chain.points.extend(pts.into_iter().skip(1));used+=1;} _=>break}}
   self.view_edges=pool;self.chains.push(chain);self.current_is_chains=true;used}
 pub fn bidirectional_chain<F:FnMut(&Interface1D)->bool>(&mut self,start:usize,pred:F)->usize{self.chain(start,pred)}
 pub fn sequential_split<F:FnMut(Vec2)->bool>(&mut self,mut pred:F,sampling:f32)->usize{
   let src=self.current().clone();let mut out=Vec::new();
   for e in src{let mut cur=e.clone();cur.points.clear();
     for p in &e.points{if pred(*p)&&cur.points.len()>1{out.push(cur.clone());cur.points=vec![*p];}else{cur.points.push(*p);}}
     if cur.points.len()>1{out.push(cur);}}
   let _=sampling;let n=out.len();if self.current_is_chains{self.chains=out;}else{self.view_edges=out;}n}
 pub fn recursive_split<F:FnMut(Vec2)->f64>(&mut self,mut func:F,threshold:f64)->usize{
   // Split at point of max function value while it exceeds threshold (one pass per edge, recursive on halves).
   fn split<F:FnMut(Vec2)->f64>(e:&Interface1D,func:&mut F,th:f64,out:&mut Vec<Interface1D>){
     if e.points.len()<3{out.push(e.clone());return;}
     let (mut bi,mut bv)=(0usize,f64::MIN);for (i,p) in e.points.iter().enumerate().skip(1).take(e.points.len()-2){let v=func(*p);if v>bv{bv=v;bi=i;}}
     if bv<=th{out.push(e.clone());return;}
     let mut a=e.clone();a.points=e.points[..=bi].to_vec();let mut b=e.clone();b.points=e.points[bi..].to_vec();split(&a,func,th,out);split(&b,func,th,out);}
   let src=self.current().clone();let mut out=Vec::new();for e in &src{split(e,&mut func,threshold,&mut out);}
   let n=out.len();if self.current_is_chains{self.chains=out;}else{self.view_edges=out;}n}
 pub fn sort<F:FnMut(&Interface1D,&Interface1D)->bool>(&mut self,mut pred:F)->usize{
   let mut v=self.current().clone();v.sort_by(|a,b|if pred(a,b){std::cmp::Ordering::Less}else if pred(b,a){std::cmp::Ordering::Greater}else{std::cmp::Ordering::Equal});
   let n=v.len();if self.current_is_chains{self.chains=v;}else{self.view_edges=v;}n}
 pub fn create<F:FnMut(&Interface1D)->bool>(&mut self,mut pred:F,shaders:Vec<usize>)->usize{
   let mut n=0;for e in self.current().clone(){if pred(&e){self.strokes.push(StrokeData{source:Some(e.id),points:e.points.clone(),shaders:shaders.clone()});n+=1;}}n}
 pub fn reset(&mut self,remove_strokes:bool){self.view_edges.clear();self.chains.clear();self.current_is_chains=false;if remove_strokes{self.strokes.clear();}}
}

#[cfg(test)] mod tests{use super::*;#[test] fn chain_join(){let mut o=Operators::default();
 o.view_edges=vec![Interface1D{id:0,points:vec![[0.0,0.0],[1.0,0.0]],..Default::default()},Interface1D{id:1,points:vec![[1.0,0.0],[2.0,0.0]],..Default::default()}];
 assert_eq!(o.chain(0,|_|true),2);assert_eq!(o.chains[0].points.len(),3);}
 #[test] fn create_reset(){let mut o=Operators::default();o.view_edges.push(Interface1D{points:vec![[0.0,0.0],[1.0,0.0]],..Default::default()});assert_eq!(o.create(|_|true,vec![0]),1);o.reset(true);assert!(o.strokes.is_empty());}}
