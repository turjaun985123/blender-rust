
//! Voronoi texture node: dimension/feature/metric dispatch over voronoi core.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_voronoi_texture.osl";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written-partial: voronoi core hash sequence approximated (see node_voronoi_h)";
pub type Vec3 = [f32; 3];
pub type Color = [f32; 3];
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { if lo <= hi { x.clamp(lo, hi) } else { x.clamp(hi, lo) } }
pub fn sat(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn safe_div(a: f32, b: f32) -> f32 { if b != 0.0 { a / b } else { 0.0 } }
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vmul(a: Vec3, b: Vec3) -> Vec3 { [a[0]*b[0], a[1]*b[1], a[2]*b[2]] }
pub fn vdot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn vlen(a: Vec3) -> f32 { vdot(a, a).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l > 0.0 { vscale(a, 1.0/l) } else { [0.0;3] } }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 { [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn vmax0(a: Vec3) -> Vec3 { [a[0].max(0.0), a[1].max(0.0), a[2].max(0.0)] }
pub fn hash_u32(mut x: u32) -> u32 { x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16; x }
pub fn hash_f32(x: u32) -> f32 { (hash_u32(x) >> 8) as f32 * (1.0/16_777_216.0) }
/// Closure stand-in: kind tag plus linear weight (colour already folded in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Closure { pub kind: &'static str, pub weight: Color }
impl Closure { pub fn new(kind: &'static str, weight: Color) -> Self { Self { kind, weight } } }
/// OSL node descriptor (own words): socket names only.
#[derive(Clone, Copy, Debug)]
pub struct ShaderDesc { pub name: &'static str, pub inputs: &'static [&'static str], pub outputs: &'static [&'static str] }
pub const DESC: ShaderDesc = ShaderDesc{name:"node_voronoi_texture",inputs:&["use_mapping","mapping","dimensions","feature","metric","use_normalize","Vector","WIn","Scale","Detail","Roughness","Lacunarity","Smoothness","Exponent","Randomness"],outputs:&["Distance","Color","Position","WOut","Radius"]};
// Self-contained mini-core (files are standalone mirrors).
#[derive(Clone,Copy,Debug)] pub struct Params{pub feature:&'static str,pub metric:&'static str,pub scale:f32,pub detail:f32,pub roughness:f32,pub lacunarity:f32,pub smoothness:f32,pub exponent:f32,pub randomness:f32,pub normalize:bool}
impl Default for Params{fn default()->Self{Self{feature:"f1",metric:"euclidean",scale:5.0,detail:0.0,roughness:0.5,lacunarity:2.0,smoothness:5.0,exponent:1.0,randomness:1.0,normalize:false}}}
pub fn max_distance(p:&Params,dim:usize)->f32{let r=clampf(p.randomness,0.0,1.0);
 if p.feature=="distance_to_edge"{0.5+0.5*r}else{let base=match dim{1=>0.5+0.5*r,_=>((0.5+0.5*r)*(0.5+0.5*r)*(dim as f32)).sqrt()};base*if p.feature=="f2"{2.0}else{1.0}}}
fn cell_point(cell:&[i32],randomness:f32)->Vec<f32>{cell.iter().enumerate().map(|(i,c)|{let h=hash_u32((*c as u32).wrapping_mul(374761393)^((i as u32+1)*668265263));*c as f32+0.5+(hash_f32(h)-0.5)*randomness}).collect()}
pub fn eval(dimensions:&str,p:&Params,vector:Vec3,w:f32)->Option<(f32,Color,Vec3,f32,f32)>{
 let coord:Vec<f32>=match dimensions{"1D"=>vec![w],"2D"=>vec![vector[0],vector[1]],"3D"=>vec![vector[0],vector[1],vector[2]],"4D"=>vec![vector[0],vector[1],vector[2],w],_=>return None};
 let dim=coord.len();let scaled:Vec<f32>=coord.iter().map(|x|x*p.scale).collect();
 let base:Vec<i32>=scaled.iter().map(|x|x.floor() as i32).collect();
 let mut hits:Vec<(f32,Vec<i32>,Vec<f32>)>=Vec::new();
 for n in 0..3usize.pow(dim as u32){let mut cell=base.clone();let mut m=n;for i in 0..dim{cell[i]+=(m%3) as i32-1;m/=3;}
  let point=cell_point(&cell,clampf(p.randomness,0.0,1.0));
  let dist=match p.metric{"manhattan"=>scaled.iter().zip(&point).map(|(a,b)|(a-b).abs()).sum(),
   "chebychev"=>scaled.iter().zip(&point).map(|(a,b)|(a-b).abs()).fold(0.0,f32::max),
   "minkowski"=>{let e=p.exponent.max(1e-4);scaled.iter().zip(&point).map(|(a,b)|(a-b).abs().powf(e)).sum::<f32>().powf(1.0/e)},
   _=>scaled.iter().zip(&point).map(|(a,b)|(a-b)*(a-b)).sum::<f32>().sqrt()};
  hits.push((dist,cell,point));}
 hits.sort_by(|a,b|a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
 let idx=if p.feature=="f2"{1}else{0};let hit=&hits[idx];
 let mut distance=hit.0;let mut radius=0.0;
 if p.feature=="n_sphere_radius"{radius=hits[1].0*0.5;distance=radius;}
 if p.feature=="distance_to_edge"{distance=(hits[1].0-hits[0].0)*0.5;}
 if p.normalize{distance=safe_div(distance,max_distance(p,dim));}
 let color=[hash_f32(hit.1[0] as u32^0x1111),hash_f32(hit.1[0] as u32^0x2222),hash_f32(hit.1[0] as u32^0x3333)];
 let mut pos=[0.0;3];for i in 0..dim.min(3){pos[i]=safe_div(hit.2[i],p.scale);}
 let w_out=if dim>=4{safe_div(hit.2[3],p.scale)}else if dim==1{safe_div(hit.2[0],p.scale)}else{0.0};
 Some((distance,color,pos,w_out,radius))}
#[cfg(test)] mod tests{use super::*;#[test]fn dims(){let p=Params{scale:1.0,..Default::default()};assert!(eval("3D",&p,[0.3,0.4,0.5],0.0).unwrap().0>=0.0);assert!(eval("9D",&p,[0.0;3],0.0).is_none());assert!((max_distance(&Params{feature:"distance_to_edge",randomness:1.0,..p},3)-1.0).abs()<1e-6);}}
