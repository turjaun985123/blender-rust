
//! Voronoi core: metrics, F1/F2/smooth/edge/n-sphere features, fractal layering in 1-4D.
//! Own-word Rust mirror: shader/kernel logic over plain stand-in types;
//! no upstream code reproduced. Host/GPU/OSL runtime hooks are inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/shaders/node_voronoi.h";
pub const ORIGINAL_LINES: u32 = 957;
pub const STATUS: &str = "written-partial: exact host hash/cell-point sequence and 4D fractal normalisation bounds approximated";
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
#[derive(Clone,Copy,Debug)] pub struct VoronoiParams{pub scale:f32,pub detail:f32,pub roughness:f32,pub lacunarity:f32,pub smoothness:f32,pub exponent:f32,pub randomness:f32,pub max_distance:f32,pub normalize:bool,pub feature:&'static str,pub metric:&'static str}
impl Default for VoronoiParams{fn default()->Self{Self{scale:5.0,detail:0.0,roughness:0.5,lacunarity:2.0,smoothness:5.0,exponent:1.0,randomness:1.0,max_distance:0.0,normalize:false,feature:"f1",metric:"euclidean"}}}
#[derive(Clone,Copy,Debug,Default)] pub struct VoronoiOutput{pub distance:f32,pub color:Color,pub position:[f32;4],pub radius:f32}
pub fn metric_distance(a:&[f32],b:&[f32],params:&VoronoiParams)->f32{
 let d:Vec<f32>=a.iter().zip(b).map(|(x,y)|(x-y).abs()).collect();
 match params.metric{"manhattan"=>d.iter().sum(),"chebychev"=>d.iter().cloned().fold(0.0,f32::max),
 "minkowski"=>{let e=params.exponent.max(1e-4);d.iter().map(|x|x.powf(e)).sum::<f32>().powf(1.0/e)},
 _=>d.iter().map(|x|x*x).sum::<f32>().sqrt()}}
fn cell_hash(cell:&[i32])->u32{let mut h=2166136261u32;for c in cell{h^=*c as u32;h=h.wrapping_mul(16777619);}hash_u32(h)}
fn cell_point(cell:&[i32],randomness:f32)->Vec<f32>{cell.iter().enumerate().map(|(i,c)|*c as f32+0.5+(hash_f32(cell_hash(cell)^((i as u32+1)*0x9e3779b9))-0.5)*randomness).collect()}
fn cell_color(cell:&[i32])->Color{[hash_f32(cell_hash(cell)^0x1111),hash_f32(cell_hash(cell)^0x2222),hash_f32(cell_hash(cell)^0x3333)]}
struct Hit{dist:f32,cell:Vec<i32>,point:Vec<f32>}
fn neighbours(coord:&[f32],params:&VoronoiParams)->Vec<Hit>{
 let dim=coord.len();let base:Vec<i32>=coord.iter().map(|x|x.floor() as i32).collect();
 let mut hits=Vec::new();let total=3usize.pow(dim as u32);
 for n in 0..total{let mut cell=base.clone();let mut m=n;for i in 0..dim{cell[i]+=(m%3) as i32-1;m/=3;}
  let point=cell_point(&cell,params.randomness);let dist=metric_distance(coord,&point,params);
  hits.push(Hit{dist,cell,point});}
 hits.sort_by(|a,b|a.dist.partial_cmp(&b.dist).unwrap_or(std::cmp::Ordering::Equal));hits}
fn to_pos(point:&[f32],scale:f32)->[f32;4]{let mut p=[0.0;4];for i in 0..point.len().min(4){p[i]=safe_div(point[i],scale);}if point.len()==1{p=[0.0,0.0,0.0,safe_div(point[0],scale)];}p}
/// F1/F2/smooth-F1 evaluation in 1-4 dimensions (coord pre-scaled by caller or here via scale).
pub fn voronoi(params:&VoronoiParams,coord:&[f32])->VoronoiOutput{
 let scaled:Vec<f32>=coord.iter().map(|x|x*params.scale).collect();
 let hits=neighbours(&scaled,params);let f1=&hits[0];
 let mut out=VoronoiOutput{distance:f1.dist,color:cell_color(&f1.cell),position:to_pos(&f1.point,params.scale),radius:0.0};
 match params.feature{
  "f2"=>{out.distance=hits[1].dist;out.color=cell_color(&hits[1].cell);out.position=to_pos(&hits[1].point,params.scale);}
  "smooth_f1"=>{ // smooth-min blend of nearby distances, smoothness clamped like host
    let s=params.smoothness.max(0.0);let mut acc=0.0;let mut wsum=0.0;let mut col=[0.0;3];
    for h in hits.iter().take(8){let w=(-s*(h.dist-f1.dist)).exp();acc+=w*h.dist;wsum+=w;let c=cell_color(&h.cell);for i in 0..3{col[i]+=w*c[i];}}
    if wsum>0.0{out.distance=acc/wsum;for i in 0..3{out.color[i]=col[i]/wsum;}}}
  "distance_to_edge"=>{out.distance=distance_to_edge(params,&scaled,&hits);}
  "n_sphere_radius"=>{out.radius=n_sphere_radius(&hits);out.distance=out.radius;}
  _=>{}}
 if params.normalize&&params.max_distance>0.0{out.distance=safe_div(out.distance,params.max_distance);}
 out}
fn distance_to_edge(params:&VoronoiParams,coord:&[f32],hits:&[Hit])->f32{
 let mut best=f32::MAX;let closest=&hits[0];
 for h in hits.iter().skip(1){ // distance to bisector plane (euclidean form)
  let mid:Vec<f32>=closest.point.iter().zip(&h.point).map(|(a,b)|(a+b)*0.5).collect();
  let diff:Vec<f32>=h.point.iter().zip(&closest.point).map(|(a,b)|a-b).collect();
  let len=diff.iter().map(|x|x*x).sum::<f32>().sqrt();if len<=0.0{continue;}
  let d=coord.iter().zip(&mid).zip(&diff).map(|((c,m),df)|(c-m)*df).sum::<f32>().abs()/len;
  best=best.min(d);}let _=params;if best==f32::MAX{0.0}else{best}}
fn n_sphere_radius(hits:&[Hit])->f32{ // half distance to nearest other cell centre approx.
 let mut best=f32::MAX;for h in hits.iter().skip(1){let d=metric_distance(&hits[0].point,&h.point,&VoronoiParams::default());best=best.min(d);}best*0.5}
/// Fractal layering: detail octaves, lacunarity frequency, roughness amplitude.
pub fn fractal_voronoi(params:&VoronoiParams,coord:&[f32])->VoronoiOutput{
 let octaves=(params.detail.max(0.0) as i32).min(10);let mut amp=1.0;let mut norm=0.0;
 let mut acc=VoronoiOutput::default();let mut p=*params;
 for _ in 0..=octaves{let o=voronoi(&p,coord);acc.distance+=amp*o.distance;for i in 0..3{acc.color[i]+=amp*o.color[i];}
  if norm==0.0{acc.position=o.position;acc.radius=o.radius;}norm+=amp;p.scale*=params.lacunarity;amp*=params.roughness;}
 if norm>0.0{acc.distance/=norm;for i in 0..3{acc.color[i]/=norm;}}acc}
#[cfg(test)] mod tests{use super::*;#[test]fn f1_le_f2_and_metrics(){
 let p=VoronoiParams{scale:1.0,..Default::default()};
 let f1=voronoi(&p,&[0.3,0.4,0.5]);let f2=voronoi(&VoronoiParams{feature:"f2",..p},&[0.3,0.4,0.5]);
 assert!(f1.distance<=f2.distance+1e-6);
 assert_eq!(metric_distance(&[0.0,0.0],&[3.0,4.0],&p),5.0);
 assert_eq!(metric_distance(&[0.0,0.0],&[3.0,4.0],&VoronoiParams{metric:"manhattan",..p}),7.0);
 assert_eq!(metric_distance(&[0.0,0.0],&[3.0,4.0],&VoronoiParams{metric:"chebychev",..p}),4.0);
 let edge=voronoi(&VoronoiParams{feature:"distance_to_edge",..p},&[0.3,0.4,0.5]);assert!(edge.distance>=0.0);
 let fr=fractal_voronoi(&VoronoiParams{detail:2.0,..p},&[0.3,0.4]);assert!(fr.distance>=0.0);}}
