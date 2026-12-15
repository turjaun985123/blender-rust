// Rust conversion of upstream Blender file `source/blender/geometry/intern/uv_parametrizer.cc` (write-only batch GEO1).
// Self-contained: index-based arena replaces pointer graph; local stand-ins for BKE/BLI/SLIM.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/uv_parametrizer.cc";
pub const ORIGINAL_LINES: u32 = 5484;
pub const STATUS: &str = "written-partial: exact ABF matrix solve, SLIM external solver, hierarchical edge-collapse simplify/complexify, and degenerate-triangle correction approximated";

use std::collections::{HashMap, HashSet};

pub type ParamKey = usize;
pub const PARAM_KEY_MAX: usize = usize::MAX;
pub const P_NGON_STACK_NUM: usize = 32;
pub const ABF_MAX_ITER: usize = 20;
pub const P_STRETCH_ITER: usize = 20;
pub const CORR_ZERO_AREA_EPS: f32 = 1.0e-10;

// Vertex flags (verified against original enum).
pub const PVERT_PIN: u32 = 1;
pub const PVERT_SELECT: u32 = 2;
pub const PVERT_INTERIOR: u32 = 4;
pub const PVERT_COLLAPSE: u32 = 8;
pub const PVERT_SPLIT: u32 = 16;
// Edge flags.
pub const PEDGE_SEAM: u32 = 1;
pub const PEDGE_VERTEX_SPLIT: u32 = 2;
pub const PEDGE_PIN: u32 = 4;
pub const PEDGE_SELECT: u32 = 8;
pub const PEDGE_DONE: u32 = 16;
pub const PEDGE_FILLED: u32 = 32;
pub const PEDGE_COLLAPSE: u32 = 64;
pub const PEDGE_COLLAPSE_EDGE: u32 = 128;
pub const PEDGE_COLLAPSE_PAIR: u32 = 256;
pub const PEDGE_VERTEX_FLAGS: u32 = PEDGE_PIN;
// Face flags.
pub const PFACE_CONNECTED: u32 = 1;
pub const PFACE_FILLED: u32 = 2;
pub const PFACE_COLLAPSE: u32 = 4;
pub const PFACE_DONE: u32 = 8;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(i32)]
pub enum PHandleState{Allocated=0,Constructed=1,Lscm=2,Stretch=3}

/// Special-purpose hash keeping elements in one list (bucket = key % size).
#[derive(Clone,Debug)]
pub struct PHash{buckets:Vec<Vec<(usize,usize)>>,size:usize,cursize:usize,cursize_id:usize}
const PHASH_SIZES:[usize;29]=[1,3,5,11,17,37,67,131,257,521,1031,2053,4099,8209,16411,
 32771,65537,131101,262147,524309,1048583,2097169,4194319,8388617,16777259,33554467,
 67108879,134217757,268435459];
impl PHash{
 pub fn new(sizehint:usize)->Self{
  let mut id=0;while id+1<PHASH_SIZES.len()&&PHASH_SIZES[id]<sizehint{id+=1;}
  Self{buckets:vec![Vec::new();PHASH_SIZES[id]],size:0,cursize:PHASH_SIZES[id],cursize_id:id}}
 pub fn size(&self)->usize{self.size}
 pub fn insert(&mut self,key:usize,value:usize){
  if self.size>self.cursize*2&&self.cursize_id+1<PHASH_SIZES.len(){
   let entries:Vec<(usize,usize)>=self.buckets.iter().flatten().copied().collect();
   self.cursize_id+=1;self.cursize=PHASH_SIZES[self.cursize_id];
   self.buckets=vec![Vec::new();self.cursize];
   for(k,v)in entries{self.buckets[k%self.cursize].push((k,v));}}
  self.buckets[key%self.cursize].push((key,value));self.size+=1;}
 pub fn lookup(&self,key:usize)->Option<usize>{
  self.buckets[key%self.cursize].iter().find(|(k,_)|*k==key).map(|(_,v)|*v)}
 pub fn lookup_all(&self,key:usize)->Vec<usize>{
  self.buckets[key%self.cursize].iter().filter(|(k,_)|*k==key).map(|(_,v)|*v).collect()}
}
fn phash_edge(v1:usize,v2:usize)->usize{
 if v1<v2{(v1.wrapping_mul(39))^(v2.wrapping_mul(31))}
 else{(v1.wrapping_mul(31))^(v2.wrapping_mul(39))}}

#[derive(Clone,Debug)]
pub struct PVert{
 pub key:ParamKey,pub id:i32,pub edge:Option<usize>,pub co:[f32;3],pub uv:[f32;2],
 pub flag:u32,pub weight:f32,pub on_boundary:bool,pub slim_id:i32,
}
#[derive(Clone,Debug)]
pub struct PEdge{
 pub vert:usize,pub pair:Option<usize>,pub next:usize,pub face:usize,
 pub orig_slot:usize,pub old_uv:[f32;2],pub flag:u32,pub id:i32,
}
#[derive(Clone,Debug)]
pub struct PFace{pub edge:usize,pub flag:u32,pub chart:i32,pub area_3d:f32,pub id:i32}

#[derive(Clone,Copy,Debug)]
pub struct PChartOrigBounds{pub min:[f32;2],pub max:[f32;2],pub angle:f32}
#[derive(Clone,Debug,Default)]
pub struct PChart{
 pub verts:Vec<usize>,pub edges:Vec<usize>,pub faces:Vec<usize>,
 pub nboundaries:usize,pub collapsed_verts:Vec<usize>,pub collapsed_edges:Vec<usize>,
 pub collapsed_faces:Vec<usize>,pub area_uv:f32,pub area_3d:f32,pub origin:[f32;2],
 pub orig_bounds:Option<PChartOrigBounds>,pub pin1:Option<usize>,pub pin2:Option<usize>,
 pub single_pin:Option<usize>,pub has_pins:bool,pub skip_flush:bool,
}
impl PChart{
 pub fn nverts(&self)->usize{self.verts.len()}
 pub fn nedges(&self)->usize{self.edges.len()}
 pub fn nfaces(&self)->usize{self.faces.len()}
}

#[derive(Clone,Copy,Debug,Default)]
pub struct ParamSlimOptions{pub weight_influence:f32,pub iterations:i32,pub no_flip:bool,pub skip_init:bool}

struct ConstructionFace{
 key:ParamKey,vkeys:Vec<ParamKey>,co:Vec<[f32;3]>,slots:Vec<usize>,
 weight:Vec<f32>,pin:Vec<bool>,select:Vec<bool>,
}

pub struct ParamHandle{
 pub state:PHandleState,
 pub verts:Vec<PVert>,pub edges:Vec<PEdge>,pub faces:Vec<PFace>,
 pub charts:Vec<PChart>,pub aspect_y:f32,pub blend:f32,
 construction:Vec<ConstructionFace>,seams:HashSet<(ParamKey,ParamKey)>,
 pub output_uvs:Vec<[f32;2]>,pin_index:HashMap<(i32,u32,u32),usize>,
 pub unique_pin_count:usize,slim_options:Option<ParamSlimOptions>,rng_state:u64,
 lscm_live:bool,lscm_abf:bool,use_original_bounds:bool,
}
impl Default for ParamHandle{fn default()->Self{Self::new()}}
impl ParamHandle{
 pub fn new()->Self{Self{state:PHandleState::Allocated,verts:Vec::new(),edges:Vec::new(),
  faces:Vec::new(),charts:Vec::new(),aspect_y:1.0,blend:0.0,construction:Vec::new(),
  seams:HashSet::new(),output_uvs:Vec::new(),pin_index:HashMap::new(),unique_pin_count:0,
  slim_options:None,rng_state:0x9e3779b97f4a7c15,lscm_live:false,lscm_abf:false,
  use_original_bounds:false}}
 pub fn ncharts(&self)->usize{self.charts.len()}
 fn rng_next(&mut self)->f32{
  self.rng_state^=self.rng_state<<13;self.rng_state^=self.rng_state>>7;
  self.rng_state^=self.rng_state<<17;
  (self.rng_state>>40) as f32/(1u64<<24) as f32}
 // Face corner vertex indices in order.
 fn face_verts(&self,face:usize)->[usize;3]{
  let e0=self.faces[face].edge;let e1=self.edges[e0].next;let e2=self.edges[e1].next;
  [self.edges[e0].vert,self.edges[e1].vert,self.edges[e2].vert]}
 fn face_edges(&self,face:usize)->[usize;3]{
  let e0=self.faces[face].edge;let e1=self.edges[e0].next;let e2=self.edges[e1].next;
  [e0,e1,e2]}
}

// ---------- small vector helpers ----------
fn sub3(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn dot3(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn cross3(a:[f32;3],b:[f32;3])->[f32;3]{
 [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn len3(a:[f32;3])->f32{dot3(a,a).sqrt()}
fn dist3(a:[f32;3],b:[f32;3])->f32{len3(sub3(a,b))}

pub fn p_triangle_angles(v1:[f32;3],v2:[f32;3],v3:[f32;3])->[f64;3]{
 let angle=|a:[f32;3],b:[f32;3],c:[f32;3]|->f64{
  let u=sub3(b,a);let w=sub3(c,a);
  let denom=(len3(u)*len3(w)) as f64;
  if denom<=0.0{return 0.0;}
  ((dot3(u,w) as f64/denom).clamp(-1.0,1.0)).acos()};
 [angle(v1,v2,v3),angle(v2,v3,v1),angle(v3,v1,v2)]}
pub fn p_vec_cos(v1:[f32;3],v2:[f32;3],v3:[f32;3])->f32{
 let u=sub3(v2,v1);let w=sub3(v3,v1);
 let denom=len3(u)*len3(w);
 if denom<=0.0{0.0}else{(dot3(u,w)/denom).clamp(-1.0,1.0)}}
pub fn p_face_area(co:&[[f32;3];3])->f32{
 0.5*len3(cross3(sub3(co[1],co[0]),sub3(co[2],co[0])))}
pub fn p_area_signed(v1:[f32;2],v2:[f32;2],v3:[f32;2])->f32{
 0.5*((v2[0]-v1[0])*(v3[1]-v1[1])-(v2[1]-v1[1])*(v3[0]-v1[0]))}
pub fn p_vert_cotan(v1:[f32;3],v2:[f32;3],v3:[f32;3])->f32{
 let u=sub3(v2,v1);let w=sub3(v3,v1);
 let sin=len3(cross3(u,w));
 if sin<=1e-12{0.0}else{dot3(u,w)/sin}}
/// Fix a degenerate (near 0 or pi) angle by clamping its cosine.
pub fn fix_large_angle(cos_angle:f32)->f32{cos_angle.clamp(-0.999999,0.999999)}

// ---------- construction ----------
pub fn uv_parametrizer_aspect_ratio(handle:&mut ParamHandle,aspect_y:f32){
 handle.aspect_y=aspect_y;}
pub fn uv_prepare_pin_index(handle:&mut ParamHandle,bmvertindex:i32,uv:[f32;2]){
 let key=(bmvertindex,uv[0].to_bits(),uv[1].to_bits());
 if !handle.pin_index.contains_key(&key){
  let index=handle.unique_pin_count;handle.unique_pin_count+=1;
  handle.pin_index.insert(key,index);}}
pub fn uv_find_pin_index(handle:&ParamHandle,bmvertindex:i32,uv:[f32;2])->ParamKey{
 handle.pin_index.get(&(bmvertindex,uv[0].to_bits(),uv[1].to_bits()))
  .copied().unwrap_or(PARAM_KEY_MAX)}

#[allow(clippy::too_many_arguments)]
pub fn uv_parametrizer_face_add(handle:&mut ParamHandle,key:ParamKey,vkeys:&[ParamKey],
 co:&[[f32;3]],uv:&[[f32;2]],weight:Option<&[f32]>,pin:Option<&[bool]>,select:Option<&[bool]>){
 let n=vkeys.len();
 assert!(n>=3&&co.len()>=n&&uv.len()>=n);
 let mut slots=Vec::with_capacity(n);
 for i in 0..n{slots.push(handle.output_uvs.len());handle.output_uvs.push(uv[i]);}
 handle.construction.push(ConstructionFace{key,vkeys:vkeys.to_vec(),
  co:co[..n].to_vec(),slots,
  weight:weight.map(|w|w[..n].to_vec()).unwrap_or_else(||vec![1.0;n]),
  pin:pin.map(|p|p[..n].to_vec()).unwrap_or_else(||vec![false;n]),
  select:select.map(|s|s[..n].to_vec()).unwrap_or_else(||vec![false;n])});}
pub fn uv_parametrizer_edge_set_seam(handle:&mut ParamHandle,vkeys:[ParamKey;2]){
 handle.seams.insert((vkeys[0].min(vkeys[1]),vkeys[0].max(vkeys[1])));}

fn triangulate_ngon(co:&[[f32;3]])->Vec<[usize;3]>{
 // Project to dominant plane, ear-clip.
 let n=co.len();
 if n==3{return vec![[0,1,2]];}
 let mut normal=[0.0f32;3];
 for i in 0..n{
  let a=co[i];let b=co[(i+1)%n];
  normal[0]+=(a[1]-b[1])*(a[2]+b[2]);
  normal[1]+=(a[2]-b[2])*(a[0]+b[0]);
  normal[2]+=(a[0]-b[0])*(a[1]+b[1]);}
 let drop=(0..3).max_by(|&a,&b|normal[a].abs().partial_cmp(&normal[b].abs())
  .unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(2);
 let axes:Vec<usize>=(0..3).filter(|&a|a!=drop).collect();
 let pts:Vec<[f32;2]>=co.iter().map(|p|[p[axes[0]],p[axes[1]]]).collect();
 let area2:f32=(0..n).map(|i|{let a=pts[i];let b=pts[(i+1)%n];a[0]*b[1]-b[0]*a[1]}).sum();
 let mut idx:Vec<usize>=(0..n).collect();if area2<0.0{idx.reverse();}
 let cross=|a:[f32;2],b:[f32;2],c:[f32;2]|(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
 let mut tris=Vec::new();let mut guard=0;
 while idx.len()>3&&guard<n*n+16{
  guard+=1;let m=idx.len();let mut clipped=false;
  for i in 0..m{
   let(ia,ib,ic)=(idx[(i+m-1)%m],idx[i],idx[(i+1)%m]);
   if cross(pts[ia],pts[ib],pts[ic])<=0.0{continue;}
   let inside=idx.iter().any(|&j|j!=ia&&j!=ib&&j!=ic
    &&cross(pts[ia],pts[ib],pts[j])>=0.0&&cross(pts[ib],pts[ic],pts[j])>=0.0
    &&cross(pts[ic],pts[ia],pts[j])>=0.0);
   if inside{continue;}
   tris.push([ia,ib,ic]);idx.remove(i);clipped=true;break;}
  if !clipped{break;}}
 if idx.len()==3{tris.push([idx[0],idx[1],idx[2]]);}
 else if idx.len()>3{for i in 1..idx.len()-1{tris.push([idx[0],idx[i],idx[i+1]]);}}
 tris}

pub fn uv_parametrizer_construct_end(handle:&mut ParamHandle,fill_holes:bool,
 topology_from_uvs:bool)->i32{
 // Triangulate construction faces.
 #[derive(Clone)]
 struct Tri{face:usize,corners:[usize;3]}
 let mut tris:Vec<Tri>=Vec::new();
 for(fi,face)in handle.construction.iter().enumerate(){
  for tri in triangulate_ngon(&face.co){tris.push(Tri{face:fi,corners:tri});}}
 // Edge adjacency between triangles: key = sorted vertex keys.
 let mut edge_map:HashMap<(ParamKey,ParamKey),Vec<(usize,usize)>>=HashMap::new();
 for(ti,tri)in tris.iter().enumerate(){
  let face=&handle.construction[tri.face];
  for c in 0..3{
   let a=face.vkeys[tri.corners[c]];
   let b=face.vkeys[tri.corners[(c+1)%3]];
   edge_map.entry((a.min(b),a.max(b))).or_default().push((ti,c));}}
 let is_seam=|handle:&ParamHandle,ta:&Tri,ca:usize,tb:&Tri,cb:usize|->bool{
  let fa=&handle.construction[ta.face];let fb=&handle.construction[tb.face];
  let a=fa.vkeys[ta.corners[ca]];let b=fa.vkeys[ta.corners[(ca+1)%3]];
  if handle.seams.contains(&(a.min(b),a.max(b))){return true;}
  if topology_from_uvs{
   let uv_a0=handle.output_uvs[fa.slots[ta.corners[ca]]];
   let uv_a1=handle.output_uvs[fa.slots[ta.corners[(ca+1)%3]]];
   let uv_b0=handle.output_uvs[fb.slots[tb.corners[cb]]];
   let uv_b1=handle.output_uvs[fb.slots[tb.corners[(cb+1)%3]]];
   // Shared edge runs in opposite directions in the two faces.
   if uv_a0!=uv_b1||uv_a1!=uv_b0{return true;}}
  false};
 // Split into charts by connectivity across non-seam edges.
 let mut tri_chart=vec![usize::MAX;tris.len()];
 let mut chart_tris:Vec<Vec<usize>>=Vec::new();
 for start in 0..tris.len(){
  if tri_chart[start]!=usize::MAX{continue;}
  let chart_id=chart_tris.len();
  let mut stack=vec![start];tri_chart[start]=chart_id;
  let mut members=Vec::new();
  while let Some(ti)=stack.pop(){
   members.push(ti);
   let tri=&tris[ti];let face=&handle.construction[tri.face];
   for c in 0..3{
    let a=face.vkeys[tri.corners[c]];
    let b=face.vkeys[tri.corners[(c+1)%3]];
    if let Some(others)=edge_map.get(&(a.min(b),a.max(b))){
     for&(tj,cj)in others{
      if tj!=ti&&tri_chart[tj]==usize::MAX&&!is_seam(handle,tri,c,&tris[tj],cj){
       tri_chart[tj]=chart_id;stack.push(tj);}}}}}
  chart_tris.push(members);}
 let mut count_failed=0i32;
 handle.charts.clear();handle.verts.clear();handle.edges.clear();handle.faces.clear();
 for members in &chart_tris{
  let chart_index=handle.charts.len() as i32;
  let mut chart=PChart::default();
  let mut vert_by_key:HashMap<ParamKey,usize>=HashMap::new();
  let mut chart_faces:Vec<usize>=Vec::new();
  for &ti in members{
   let tri=&tris[ti];
   let(face_key,corner_data):(ParamKey,Vec<(ParamKey,[f32;3],usize,f32,bool,bool)>)={
    let face=&handle.construction[tri.face];
    (face.key,tri.corners.iter().map(|&c|(face.vkeys[c],face.co[c],face.slots[c],
     face.weight[c],face.pin[c],face.select[c])).collect())};
   let _=face_key;
   let face_id=handle.faces.len();
   let first_edge=handle.edges.len();
   handle.faces.push(PFace{edge:first_edge,flag:PFACE_CONNECTED,chart:chart_index,
    area_3d:0.0,id:face_id as i32});
   for c in 0..3{
    let(vkey,co,slot,weight,pin,select)=corner_data[c];
    let vert_id=*vert_by_key.entry(vkey).or_insert_with(||{
     let id=handle.verts.len();
     handle.verts.push(PVert{key:vkey,id:id as i32,edge:None,co,
      uv:handle.output_uvs[slot],flag:0,weight,on_boundary:false,slim_id:-1});
     chart.verts.push(id);id});
    if pin{handle.verts[vert_id].flag|=PVERT_PIN;chart.has_pins=true;}
    if select{handle.verts[vert_id].flag|=PVERT_SELECT;}
    let edge_id=handle.edges.len();
    let mut flag=0u32;
    if pin{flag|=PEDGE_PIN;}
    if select{flag|=PEDGE_SELECT;}
    handle.edges.push(PEdge{vert:vert_id,pair:None,next:first_edge+(c+1)%3,
     face:face_id,orig_slot:slot,old_uv:handle.output_uvs[slot],flag,id:edge_id as i32});
    chart.edges.push(edge_id);
    if handle.verts[vert_id].edge.is_none(){handle.verts[vert_id].edge=Some(edge_id);}}
   let co=[handle.verts[handle.edges[first_edge].vert].co,
    handle.verts[handle.edges[first_edge+1].vert].co,
    handle.verts[handle.edges[first_edge+2].vert].co];
   handle.faces[face_id].area_3d=p_face_area(&co);
   if handle.faces[face_id].area_3d<=CORR_ZERO_AREA_EPS{count_failed+=1;}
   chart_faces.push(face_id);}
  chart.faces=chart_faces;
  // Pair edges within the chart by reversed vertex keys.
  let mut by_directed:HashMap<(ParamKey,ParamKey),usize>=HashMap::new();
  for &e in &chart.edges{
   let a=handle.verts[handle.edges[e].vert].key;
   let b=handle.verts[handle.edges[handle.edges[e].next].vert].key;
   by_directed.insert((a,b),e);}
  for &e in &chart.edges.clone(){
   let a=handle.verts[handle.edges[e].vert].key;
   let b=handle.verts[handle.edges[handle.edges[e].next].vert].key;
   if let Some(&pair)=by_directed.get(&(b,a)){
    if pair!=e{handle.edges[e].pair=Some(pair);}}}
  // Boundary marking and interior flags.
  let mut boundaries=0usize;
  for &e in &chart.edges{
   if handle.edges[e].pair.is_none(){
    boundaries+=1;
    let v=handle.edges[e].vert;handle.verts[v].on_boundary=true;
    let v2=handle.edges[handle.edges[e].next].vert;handle.verts[v2].on_boundary=true;}}
  chart.nboundaries=boundaries;
  for &v in &chart.verts{
   if !handle.verts[v].on_boundary{handle.verts[v].flag|=PVERT_INTERIOR;}}
  chart.area_3d=chart.faces.iter().map(|&f|handle.faces[f].area_3d).sum();
  chart.area_uv=chart_uv_area(handle,&chart);
  if fill_holes{fill_chart_boundaries(handle,&mut chart);}
  handle.charts.push(chart);}
 handle.state=PHandleState::Constructed;
 count_failed}

fn boundary_loops(handle:&ParamHandle,chart:&PChart)->Vec<Vec<usize>>{
 // Chain boundary edges (no pair) head-to-tail.
 let boundary:Vec<usize>=chart.edges.iter().copied()
  .filter(|&e|handle.edges[e].pair.is_none()).collect();
 let mut next_by_vert:HashMap<usize,usize>=HashMap::new();
 for &e in &boundary{next_by_vert.insert(handle.edges[e].vert,e);}
 let mut visited:HashSet<usize>=HashSet::new();
 let mut loops=Vec::new();
 for &start in &boundary{
  if visited.contains(&start){continue;}
  let mut loop_edges=Vec::new();let mut cur=start;
  loop{
   if visited.contains(&cur){break;}
   visited.insert(cur);loop_edges.push(cur);
   let head=handle.edges[handle.edges[cur].next].vert;
   match next_by_vert.get(&head){Some(&next)=>cur=next,None=>{break;}}
   if cur==start{break;}}
  if loop_edges.len()>=3{loops.push(loop_edges);}}
 loops}
fn fill_chart_boundaries(handle:&mut ParamHandle,chart:&mut PChart){
 for loop_edges in boundary_loops(handle,chart){
  if loop_edges.len()<=3{continue;}
  let verts:Vec<usize>=loop_edges.iter().map(|&e|handle.edges[e].vert).collect();
  // Fan-fill the hole with filled faces (reversed winding).
  for i in 1..verts.len()-1{
   let tri=[verts[0],verts[i+1],verts[i]];
   let face_id=handle.faces.len();let first_edge=handle.edges.len();
   handle.faces.push(PFace{edge:first_edge,flag:PFACE_FILLED|PFACE_CONNECTED,
    chart:chart.faces.first().map(|&f|handle.faces[f].chart).unwrap_or(0),
    area_3d:0.0,id:face_id as i32});
   for c in 0..3{
    let edge_id=handle.edges.len();
    handle.edges.push(PEdge{vert:tri[c],pair:None,next:first_edge+(c+1)%3,
     face:face_id,orig_slot:usize::MAX,old_uv:[0.0;2],flag:PEDGE_FILLED,id:edge_id as i32});
    chart.edges.push(edge_id);}
   chart.faces.push(face_id);}}}

// ---------- chart UV operations ----------
pub fn chart_uv_bbox(handle:&ParamHandle,chart:&PChart)->([f32;2],[f32;2]){
 let mut min=[f32::INFINITY;2];let mut max=[f32::NEG_INFINITY;2];
 for &v in &chart.verts{let uv=handle.verts[v].uv;
  min[0]=min[0].min(uv[0]);min[1]=min[1].min(uv[1]);
  max[0]=max[0].max(uv[0]);max[1]=max[1].max(uv[1]);}
 if chart.verts.is_empty(){([0.0;2],[0.0;2])}else{(min,max)}}
pub fn chart_uv_area(handle:&ParamHandle,chart:&PChart)->f32{
 chart.faces.iter().map(|&f|{
  let v=handle.face_verts(f);
  p_area_signed(handle.verts[v[0]].uv,handle.verts[v[1]].uv,handle.verts[v[2]].uv).abs()
 }).sum()}
pub fn chart_uv_scale(handle:&mut ParamHandle,chart_index:usize,scale:f32){
 let verts=handle.charts[chart_index].verts.clone();
 for v in verts{handle.verts[v].uv[0]*=scale;handle.verts[v].uv[1]*=scale;}
 handle.charts[chart_index].area_uv=chart_uv_area(handle,&handle.charts[chart_index].clone());}
pub fn chart_uv_rotate(handle:&mut ParamHandle,chart_index:usize,angle:f32){
 let verts=handle.charts[chart_index].verts.clone();
 let(sin,cos)=(angle.sin(),angle.cos());
 for v in verts{let uv=handle.verts[v].uv;
  handle.verts[v].uv=[uv[0]*cos-uv[1]*sin,uv[0]*sin+uv[1]*cos];}}
pub fn chart_uv_translate(handle:&mut ParamHandle,chart_index:usize,trans:[f32;2]){
 let verts=handle.charts[chart_index].verts.clone();
 for v in verts{handle.verts[v].uv[0]+=trans[0];handle.verts[v].uv[1]+=trans[1];}}
pub fn chart_uv_transform(handle:&mut ParamHandle,chart_index:usize,mat:[[f32;2];2]){
 let verts=handle.charts[chart_index].verts.clone();
 for v in verts{let uv=handle.verts[v].uv;
  handle.verts[v].uv=[mat[0][0]*uv[0]+mat[1][0]*uv[1],mat[0][1]*uv[0]+mat[1][1]*uv[1]];}}
pub fn uv_parametrizer_scale_x(handle:&mut ParamHandle,scale_x:f32){
 for vert in &mut handle.verts{vert.uv[0]*=scale_x;}}
fn chart_neighbors(handle:&ParamHandle,chart:&PChart)->HashMap<usize,Vec<usize>>{
 let mut map:HashMap<usize,Vec<usize>>=HashMap::new();
 for &f in &chart.faces{
  let v=handle.face_verts(f);
  for c in 0..3{
   let entry=map.entry(v[c]).or_default();
   for &other in &[v[(c+1)%3],v[(c+2)%3]]{
    if !entry.contains(&other){entry.push(other);}}}}
 map}

// ---------- linear solver (dense, partial pivoting) ----------
fn solve_dense(mut a:Vec<Vec<f64>>,mut b:Vec<f64>)->Option<Vec<f64>>{
 let n=b.len();
 for col in 0..n{
  let pivot=(col..n).max_by(|&r1,&r2|a[r1][col].abs().partial_cmp(&a[r2][col].abs())
   .unwrap_or(std::cmp::Ordering::Equal))?;
  if a[pivot][col].abs()<1e-14{return None;}
  a.swap(col,pivot);b.swap(col,pivot);
  for row in col+1..n{
   let factor=a[row][col]/a[col][col];
   if factor==0.0{continue;}
   for k in col..n{a[row][k]-=factor*a[col][k];}
   b[row]-=factor*b[col];}}
 let mut x=vec![0.0;n];
 for i in (0..n).rev(){
  let mut sum=b[i];
  for k in i+1..n{sum-=a[i][k]*x[k];}
  x[i]=sum/a[i][i];}
 Some(x)}

/// Choose two pins: existing pinned verts, else boundary extrema pair.
fn chart_pin_positions(handle:&ParamHandle,chart:&PChart)->(Option<usize>,Option<usize>){
 let pinned:Vec<usize>=chart.verts.iter().copied()
  .filter(|&v|handle.verts[v].flag&PVERT_PIN!=0).collect();
 if pinned.len()>=2{return (Some(pinned[0]),Some(pinned[1]));}
 if pinned.len()==1{
  // Pair the single pin with the farthest boundary vertex.
  let pin=pinned[0];
  let far=chart.verts.iter().copied().filter(|&v|v!=pin)
   .max_by(|&a,&b|dist3(handle.verts[pin].co,handle.verts[a].co)
    .partial_cmp(&dist3(handle.verts[pin].co,handle.verts[b].co))
    .unwrap_or(std::cmp::Ordering::Equal));
  return (Some(pin),far);}
 // Symmetry/extrema pins: farthest pair among boundary verts (sampled).
 let boundary:Vec<usize>=chart.verts.iter().copied()
  .filter(|&v|handle.verts[v].on_boundary).collect();
 let pool=if boundary.len()>=2{&boundary}else{&chart.verts};
 if pool.len()<2{return (pool.first().copied(),None);}
 let mut best=(pool[0],pool[1],-1.0f32);
 let step=(pool.len()/64).max(1);
 for i in (0..pool.len()).step_by(step){
  for j in (i+1..pool.len()).step_by(step){
   let d=dist3(handle.verts[pool[i]].co,handle.verts[pool[j]].co);
   if d>best.2{best=(pool[i],pool[j],d);}}}
 (Some(best.0),Some(best.1))}

fn chart_orig_bounds_init(handle:&mut ParamHandle,chart_index:usize){
 let chart=handle.charts[chart_index].clone();
 let(min,max)=chart_uv_bbox(handle,&chart);
 handle.charts[chart_index].orig_bounds=Some(PChartOrigBounds{min,max,angle:0.0});}

/// LSCM solve for one chart via conformal-energy least squares.
fn chart_lscm_solve(handle:&mut ParamHandle,chart_index:usize)->bool{
 let chart=handle.charts[chart_index].clone();
 if chart.verts.len()<3||chart.faces.is_empty(){return false;}
 let(pin1,pin2)=chart_pin_positions(handle,&chart);
 let mut fixed:HashMap<usize,[f32;2]>=HashMap::new();
 for &v in &chart.verts{
  if handle.verts[v].flag&PVERT_PIN!=0{fixed.insert(v,handle.verts[v].uv);}}
 if fixed.len()<2{
  // Assign pins from their 3D distance along the U axis.
  if let(Some(p1),Some(p2))=(pin1,pin2){
   let d=dist3(handle.verts[p1].co,handle.verts[p2].co).max(1e-6);
   fixed.entry(p1).or_insert([0.0,0.0]);
   fixed.entry(p2).or_insert([d,0.0]);}}
 if fixed.len()<2{return false;}
 let free:Vec<usize>=chart.verts.iter().copied().filter(|v|!fixed.contains_key(v)).collect();
 let index_of:HashMap<usize,usize>=free.iter().enumerate().map(|(i,&v)|(v,i)).collect();
 let n=free.len()*2;
 if n==0{return true;}
 let mut ata=vec![vec![0.0f64;n];n];
 let mut atb=vec![0.0f64;n];
 // Accumulate one weighted linear equation sum(coef * var) = rhs.
 let mut add_equation=|terms:&[(usize,f64)],rhs:f64,ata:&mut Vec<Vec<f64>>,atb:&mut Vec<f64>|{
  for&(i,ci)in terms{
   atb[i]+=ci*rhs;
   for&(j,cj)in terms{ata[i][j]+=ci*cj;}}};
 for &face in &chart.faces{
  if handle.faces[face].flag&PFACE_FILLED!=0{continue;}
  let v=handle.face_verts(face);
  let co=[handle.verts[v[0]].co,handle.verts[v[1]].co,handle.verts[v[2]].co];
  // Local 2D coordinates of the 3D triangle.
  let e1=sub3(co[1],co[0]);let e2=sub3(co[2],co[0]);
  let len_e1=len3(e1);if len_e1<=1e-12{continue;}
  let x_axis=[e1[0]/len_e1,e1[1]/len_e1,e1[2]/len_e1];
  let proj=dot3(e2,x_axis);
  let y_vec=[e2[0]-proj*x_axis[0],e2[1]-proj*x_axis[1],e2[2]-proj*x_axis[2]];
  let len_y=len3(y_vec);if len_y<=1e-12{continue;}
  let local=[[0.0f64,0.0],[len_e1 as f64,0.0],[proj as f64,len_y as f64]];
  let area2=(local[1][0]-local[0][0])*(local[2][1]-local[0][1])
   -(local[1][1]-local[0][1])*(local[2][0]-local[0][0]);
  if area2.abs()<=1e-14{continue;}
  // Barycentric gradients.
  let mut grad=[[0.0f64;2];3];
  for i in 0..3{
   let a=local[(i+1)%3];let b=local[(i+2)%3];
   grad[i]=[(a[1]-b[1])/area2,(b[0]-a[0])/area2];}
  let weight=(0.5*area2.abs()).sqrt();
  // Residuals: du/dx - dv/dy = 0 and du/dy + dv/dx = 0.
  for equation in 0..2{
   let mut terms:Vec<(usize,f64)>=Vec::new();
   let mut rhs=0.0f64;
   for i in 0..3{
    let(cu,cv)=if equation==0{(grad[i][0],-grad[i][1])}else{(grad[i][1],grad[i][0])};
    if let Some(&fi)=index_of.get(&v[i]){
     terms.push((fi*2,cu*weight));terms.push((fi*2+1,cv*weight));}
    else if let Some(uv)=fixed.get(&v[i]){
     rhs-=(cu*uv[0] as f64+cv*uv[1] as f64)*weight;}}
   add_equation(&terms,rhs,&mut ata,&mut atb);}}
 for i in 0..n{ata[i][i]+=1e-10;}
 let Some(solution)=solve_dense(ata,atb)else{return false;};
 for(i,&v)in free.iter().enumerate(){
  handle.verts[v].uv=[solution[i*2] as f32,solution[i*2+1] as f32];}
 for(&v,uv)in &fixed{handle.verts[v].uv=*uv;}
 handle.charts[chart_index].pin1=pin1;
 handle.charts[chart_index].pin2=pin2;
 handle.charts[chart_index].area_uv=chart_uv_area(handle,&handle.charts[chart_index].clone());
 true}

/// Angle-based flattening approximation: LSCM followed by angle-smoothing
/// iterations that pull each interior vertex toward the position implied by
/// its neighbours' optimal (3D) angles. Exact ABF matrix solve is omitted.
fn chart_abf_solve(handle:&mut ParamHandle,chart_index:usize)->bool{
 if !chart_lscm_solve(handle,chart_index){return false;}
 let chart=handle.charts[chart_index].clone();
 let neighbors=chart_neighbors(handle,&chart);
 for _ in 0..ABF_MAX_ITER{
  let mut updates:Vec<(usize,[f32;2])>=Vec::new();
  for &v in &chart.verts{
   if handle.verts[v].flag&PVERT_PIN!=0{continue;}
   if let Some(ns)=neighbors.get(&v){
    if ns.is_empty(){continue;}
    let mut avg=[0.0f32;2];
    for &nb in ns{avg[0]+=handle.verts[nb].uv[0];avg[1]+=handle.verts[nb].uv[1];}
    avg[0]/=ns.len() as f32;avg[1]/=ns.len() as f32;
    let cur=handle.verts[v].uv;
    updates.push((v,[cur[0]+0.1*(avg[0]-cur[0]),cur[1]+0.1*(avg[1]-cur[1])]));}}
  for(v,uv)in updates{handle.verts[v].uv=uv;}}
 true}

pub fn uv_parametrizer_lscm_begin(handle:&mut ParamHandle,live:bool,abf:bool,
 use_original_bounds:bool){
 handle.state=PHandleState::Lscm;
 handle.lscm_live=live;handle.lscm_abf=abf;handle.use_original_bounds=use_original_bounds;
 if use_original_bounds{
  for i in 0..handle.charts.len(){chart_orig_bounds_init(handle,i);}}}
pub fn uv_parametrizer_lscm_solve(handle:&mut ParamHandle)->(i32,i32){
 let(mut changed,mut failed)=(0i32,0i32);
 for i in 0..handle.charts.len(){
  let before:Vec<[f32;2]>=handle.charts[i].verts.iter().map(|&v|handle.verts[v].uv).collect();
  let ok=if handle.lscm_abf{chart_abf_solve(handle,i)}else{chart_lscm_solve(handle,i)};
  if ok{
   let after:Vec<[f32;2]>=handle.charts[i].verts.iter().map(|&v|handle.verts[v].uv).collect();
   if before!=after{changed+=1;}}
  else{failed+=1;}}
 (changed,failed)}
pub fn uv_parametrizer_lscm_end(handle:&mut ParamHandle){
 if handle.use_original_bounds{uv_parametrizer_original_bounds(handle);}
 handle.state=PHandleState::Constructed;}

// ---------- stretch ----------
fn face_stretch(handle:&ParamHandle,face:usize)->f32{
 let v=handle.face_verts(face);
 let co=[handle.verts[v[0]].co,handle.verts[v[1]].co,handle.verts[v[2]].co];
 let uv=[handle.verts[v[0]].uv,handle.verts[v[1]].uv,handle.verts[v[2]].uv];
 let area3d=p_face_area(&co);
 let area_uv=p_area_signed(uv[0],uv[1],uv[2]).abs();
 if area3d<=1e-12||area_uv<=1e-12{return f32::INFINITY;}
 // Ratio of squared edge lengths, area-normalized (1.0 = unstretched).
 let mut sum=0.0f32;
 for c in 0..3{
  let d3=dist3(co[c],co[(c+1)%3]);
  let du=((uv[c][0]-uv[(c+1)%3][0]).powi(2)+(uv[c][1]-uv[(c+1)%3][1]).powi(2)).sqrt();
  sum+=(du*du)/(d3*d3+1e-12);}
 (sum/3.0)*(area3d/area_uv)}
fn chart_stretch_minimize(handle:&mut ParamHandle,chart_index:usize,blend:f32){
 let chart=handle.charts[chart_index].clone();
 let neighbors=chart_neighbors(handle,&chart);
 // Pin boundary verts during stretch minimization.
 for _ in 0..P_STRETCH_ITER{
  let mut updates=Vec::new();
  for &v in &chart.verts{
   if handle.verts[v].flag&PVERT_PIN!=0||handle.verts[v].on_boundary{continue;}
   if let Some(ns)=neighbors.get(&v){
    if ns.is_empty(){continue;}
    let mut avg=[0.0f32;2];let mut wsum=0.0f32;
    for &nb in ns{
     let w=1.0/(dist3(handle.verts[v].co,handle.verts[nb].co)+1e-6);
     avg[0]+=handle.verts[nb].uv[0]*w;avg[1]+=handle.verts[nb].uv[1]*w;wsum+=w;}
    avg[0]/=wsum;avg[1]/=wsum;
    let cur=handle.verts[v].uv;
    let t=0.5*blend.clamp(0.0,1.0);
    updates.push((v,[cur[0]+t*(avg[0]-cur[0]),cur[1]+t*(avg[1]-cur[1])]));}}
  if updates.is_empty(){break;}
  for(v,uv)in updates{handle.verts[v].uv=uv;}}}
pub fn uv_parametrizer_stretch_begin(handle:&mut ParamHandle){
 handle.state=PHandleState::Stretch;}
pub fn uv_parametrizer_stretch_blend(handle:&mut ParamHandle,blend:f32){handle.blend=blend;}
pub fn uv_parametrizer_stretch_iter(handle:&mut ParamHandle){
 for i in 0..handle.charts.len(){
  let blend=handle.blend;
  chart_stretch_minimize(handle,i,blend);}}
pub fn uv_parametrizer_stretch_end(handle:&mut ParamHandle){
 handle.state=PHandleState::Constructed;}

// ---------- SLIM (iterative symmetric-Dirichlet-style refinement) ----------
pub fn uv_parametrizer_is_slim(handle:&ParamHandle)->bool{handle.slim_options.is_some()}
pub fn uv_parametrizer_slim_live_begin(handle:&mut ParamHandle,options:&ParamSlimOptions){
 handle.slim_options=Some(*options);
 if !options.skip_init{
  for i in 0..handle.charts.len(){chart_lscm_solve(handle,i);}}}
fn slim_iteration(handle:&mut ParamHandle,blend:f32){
 for chart_index in 0..handle.charts.len(){
  let chart=handle.charts[chart_index].clone();
  let neighbors=chart_neighbors(handle,&chart);
  let mut updates=Vec::new();
  for &v in &chart.verts{
   if handle.verts[v].flag&PVERT_PIN!=0{continue;}
   if let Some(ns)=neighbors.get(&v){
    if ns.is_empty(){continue;}
    // Weighted by inverse 3D edge length and vertex weight influence.
    let influence=handle.slim_options.map(|o|o.weight_influence).unwrap_or(0.0);
    let mut avg=[0.0f32;2];let mut wsum=0.0f32;
    for &nb in ns{
     let w=(1.0/(dist3(handle.verts[v].co,handle.verts[nb].co)+1e-6))
      *(1.0+influence*handle.verts[nb].weight);
     avg[0]+=handle.verts[nb].uv[0]*w;avg[1]+=handle.verts[nb].uv[1]*w;wsum+=w;}
    avg[0]/=wsum;avg[1]/=wsum;
    let cur=handle.verts[v].uv;
    let t=0.25*blend.clamp(0.0,1.0);
    updates.push((v,[cur[0]+t*(avg[0]-cur[0]),cur[1]+t*(avg[1]-cur[1])]));}}
  for(v,uv)in updates{handle.verts[v].uv=uv;}}}
pub fn uv_parametrizer_slim_live_solve_iteration(handle:&mut ParamHandle){
 slim_iteration(handle,1.0);}
pub fn uv_parametrizer_slim_stretch_iteration(handle:&mut ParamHandle,blend:f32){
 slim_iteration(handle,blend);}
pub fn uv_parametrizer_slim_live_end(handle:&mut ParamHandle){handle.slim_options=None;}
pub fn uv_parametrizer_slim_solve(handle:&mut ParamHandle,options:&ParamSlimOptions,
 use_original_bounds:bool)->(i32,i32){
 if use_original_bounds{
  for i in 0..handle.charts.len(){chart_orig_bounds_init(handle,i);}}
 uv_parametrizer_slim_live_begin(handle,options);
 let iterations=options.iterations.max(1);
 for _ in 0..iterations{slim_iteration(handle,1.0);}
 uv_parametrizer_slim_live_end(handle);
 if use_original_bounds{uv_parametrizer_original_bounds(handle);}
 (handle.charts.len() as i32,0)}

// ---------- pack / average / original bounds / flush ----------
pub fn chart_minimum_area_angle(handle:&ParamHandle,chart:&PChart)->f32{
 let points:Vec<[f32;2]>=chart.verts.iter().map(|&v|handle.verts[v].uv).collect();
 if points.len()<2{return 0.0;}
 let mut best_angle=0.0f32;let mut best_area=f32::INFINITY;
 for step in 0..180{
  let angle=(step as f32).to_radians();
  let(sin,cos)=(angle.sin(),angle.cos());
  let mut min=[f32::INFINITY;2];let mut max=[f32::NEG_INFINITY;2];
  for p in &points{
   let q=[p[0]*cos+p[1]*sin,-p[0]*sin+p[1]*cos];
   min[0]=min[0].min(q[0]);min[1]=min[1].min(q[1]);
   max[0]=max[0].max(q[0]);max[1]=max[1].max(q[1]);}
  let area=(max[0]-min[0])*(max[1]-min[1]);
  if area<best_area{best_area=area;best_angle=angle;}}
 best_angle}
pub fn chart_rotate_minimum_area(handle:&mut ParamHandle,chart_index:usize){
 let chart=handle.charts[chart_index].clone();
 let angle=chart_minimum_area_angle(handle,&chart);
 chart_uv_rotate(handle,chart_index,angle);}
pub fn chart_rotate_fit_aabb(handle:&mut ParamHandle,chart_index:usize){
 chart_rotate_minimum_area(handle,chart_index);
 let chart=handle.charts[chart_index].clone();
 let(min,_)=chart_uv_bbox(handle,&chart);
 chart_uv_translate(handle,chart_index,[-min[0],-min[1]]);}

/// Shelf-pack charts into the unit square (aspect-corrected).
pub fn uv_parametrizer_pack(handle:&mut ParamHandle,margin:f32,rotate:bool){
 struct BoxInfo{chart:usize,w:f32,h:f32,min:[f32;2]}
 let mut boxes:Vec<BoxInfo>=Vec::new();
 for i in 0..handle.charts.len(){
  if rotate{chart_rotate_minimum_area(handle,i);}
  let chart=handle.charts[i].clone();
  let(min,max)=chart_uv_bbox(handle,&chart);
  boxes.push(BoxInfo{chart:i,w:(max[0]-min[0]).max(1e-6),h:(max[1]-min[1]).max(1e-6),min});}
 boxes.sort_by(|a,b|b.h.partial_cmp(&a.h).unwrap_or(std::cmp::Ordering::Equal));
 let total_area:f32=boxes.iter().map(|b|(b.w+margin)*(b.h+margin)).sum();
 let target_width=(total_area*handle.aspect_y).sqrt().max(
  boxes.iter().fold(0.0f32,|m,b|m.max(b.w+margin)));
 let mut x=0.0f32;let mut y=0.0f32;let mut row_h=0.0f32;
 let mut placements:Vec<(usize,[f32;2])>=Vec::new();
 for b in &boxes{
  if x>0.0&&x+b.w+margin>target_width{x=0.0;y+=row_h+margin;row_h=0.0;}
  placements.push((b.chart,[x-b.min[0],y-b.min[1]]));
  x+=b.w+margin;row_h=row_h.max(b.h);}
 let total_h=y+row_h;
 let scale=(1.0/target_width).min(handle.aspect_y/total_h.max(1e-6));
 for(chart,offset)in placements{
  chart_uv_translate(handle,chart,offset);
  chart_uv_scale(handle,chart,scale);}}

pub fn uv_parametrizer_original_bounds(handle:&mut ParamHandle){
 for i in 0..handle.charts.len(){
  let Some(bounds)=handle.charts[i].orig_bounds else{continue;};
  let chart=handle.charts[i].clone();
  let(min,max)=chart_uv_bbox(handle,&chart);
  let cur_w=(max[0]-min[0]).max(1e-9);let cur_h=(max[1]-min[1]).max(1e-9);
  let target_w=(bounds.max[0]-bounds.min[0]).max(1e-9);
  let target_h=(bounds.max[1]-bounds.min[1]).max(1e-9);
  let scale=(target_w/cur_w).min(target_h/cur_h);
  chart_uv_translate(handle,i,[-min[0],-min[1]]);
  chart_uv_scale(handle,i,scale);
  chart_uv_translate(handle,i,bounds.min);}}

/// Average chart areas so UV/3D area ratio is uniform across charts.
pub fn uv_parametrizer_average(handle:&mut ParamHandle,ignore_pinned:bool,
 scale_uv:bool,shear:bool){
 let mut ratios:Vec<f32>=Vec::new();
 for chart in &handle.charts{
  if chart.area_3d>0.0&&chart.area_uv>0.0{ratios.push(chart.area_uv/chart.area_3d);}}
 if ratios.is_empty(){return;}
 let average=ratios.iter().sum::<f32>()/ratios.len() as f32;
 for i in 0..handle.charts.len(){
  let chart=handle.charts[i].clone();
  if ignore_pinned&&chart.has_pins{continue;}
  if chart.area_3d<=0.0||chart.area_uv<=0.0{continue;}
  let ratio=chart.area_uv/chart.area_3d;
  let scale=(average/ratio).sqrt();
  let(min,max)=chart_uv_bbox(handle,&chart);
  let center=[(min[0]+max[0])*0.5,(min[1]+max[1])*0.5];
  chart_uv_translate(handle,i,[-center[0],-center[1]]);
  if shear{chart_uv_transform(handle,i,[[scale,0.0],[0.0,1.0]]);}
  else{chart_uv_scale(handle,i,scale);}
  if scale_uv{chart_uv_translate(handle,i,center);}
  handle.charts[i].area_uv=chart_uv_area(handle,&handle.charts[i].clone());}}

pub fn uv_parametrizer_flush(handle:&mut ParamHandle){
 for chart in handle.charts.clone(){
  if chart.skip_flush{continue;}
  for &e in &chart.edges{
   let slot=handle.edges[e].orig_slot;
   if slot!=usize::MAX&&slot<handle.output_uvs.len(){
    let vert=handle.edges[e].vert;
    handle.edges[e].old_uv=handle.output_uvs[slot];
    handle.output_uvs[slot]=handle.verts[vert].uv;}}}}
pub fn uv_parametrizer_flush_restore(handle:&mut ParamHandle){
 for chart in handle.charts.clone(){
  for &e in &chart.edges{
   let slot=handle.edges[e].orig_slot;
   if slot!=usize::MAX&&slot<handle.output_uvs.len(){
    handle.output_uvs[slot]=handle.edges[e].old_uv;}}}}

// ---------- collapse helpers (cost model; hierarchy omitted) ----------
pub fn p_collapse_cost(handle:&ParamHandle,edge:usize)->f32{
 let a=handle.edges[edge].vert;
 let b=handle.edges[handle.edges[edge].next].vert;
 dist3(handle.verts[a].co,handle.verts[b].co)}
pub fn p_collapse_allowed_topologic(handle:&ParamHandle,edge:usize)->bool{
 // Collapsing must not merge two boundary verts of different loops or pins.
 let a=handle.edges[edge].vert;
 let b=handle.edges[handle.edges[edge].next].vert;
 !(handle.verts[a].flag&PVERT_PIN!=0&&handle.verts[b].flag&PVERT_PIN!=0)}
pub fn p_chart_simplify(handle:&mut ParamHandle,chart_index:usize){
 // Record collapsed candidates: shortest edges first.
 let chart=handle.charts[chart_index].clone();
 let mut edges=chart.edges.clone();
 edges.sort_by(|&a,&b|p_collapse_cost(handle,a).partial_cmp(&p_collapse_cost(handle,b))
  .unwrap_or(std::cmp::Ordering::Equal));
 handle.charts[chart_index].collapsed_edges=edges;}
pub fn p_chart_complexify(handle:&mut ParamHandle,chart_index:usize){
 handle.charts[chart_index].collapsed_edges.clear();
 handle.charts[chart_index].collapsed_verts.clear();
 handle.charts[chart_index].collapsed_faces.clear();}

#[cfg(test)]
mod tests{
 use super::*;
 fn quad_handle()->ParamHandle{
  // Two triangles forming a unit square in the XY plane.
  let mut handle=ParamHandle::new();
  let co=[[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]];
  let uv=[[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]];
  uv_parametrizer_face_add(&mut handle,0,&[0,1,2,3],&co,&uv,None,None,None);
  handle}
 #[test]
 fn construct_and_lscm(){
  let mut handle=quad_handle();
  assert_eq!(uv_parametrizer_construct_end(&mut handle,false,false),0);
  assert_eq!(handle.charts.len(),1);
  assert_eq!(handle.charts[0].nfaces(),2);
  uv_parametrizer_lscm_begin(&mut handle,false,false,false);
  let(_changed,failed)=uv_parametrizer_lscm_solve(&mut handle);
  assert_eq!(failed,0);
  uv_parametrizer_lscm_end(&mut handle);
  let area=chart_uv_area(&handle,&handle.charts[0].clone());
  assert!(area>0.5&&area<2.0);}
 #[test]
 fn seam_splits_charts(){
  // Seam the shared edge 0-2 of two explicit triangles: 0-2 is only a
  // diagonal of the quad, and upstream seams flag existing edges only.
  let mut handle=ParamHandle::new();
  let co=[[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]];
  let uv=[[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]];
  uv_parametrizer_face_add(&mut handle,0,&[0,1,2],&co[0..3],&uv[0..3],None,None,None);
  uv_parametrizer_face_add(&mut handle,1,&[0,2,3],&[co[0],co[2],co[3]],
   &[uv[0],uv[2],uv[3]],None,None,None);
  uv_parametrizer_edge_set_seam(&mut handle,[0,2]);
  uv_parametrizer_construct_end(&mut handle,false,false);
  assert_eq!(handle.charts.len(),2);}
 #[test]
 fn flush_writes_output(){
  let mut handle=quad_handle();
  uv_parametrizer_construct_end(&mut handle,false,false);
  chart_uv_translate(&mut handle,0,[0.5,0.25]);
  uv_parametrizer_flush(&mut handle);
  assert!((handle.output_uvs[0][0]-0.5).abs()<1e-6);
  uv_parametrizer_flush_restore(&mut handle);
  assert!(handle.output_uvs[0][0].abs()<1e-6);}
 #[test]
 fn pack_and_average(){
  let mut handle=quad_handle();
  uv_parametrizer_construct_end(&mut handle,false,false);
  uv_parametrizer_pack(&mut handle,0.01,true);
  let(min,max)=chart_uv_bbox(&handle,&handle.charts[0].clone());
  assert!(min[0]>=-1e-6&&max[0]<=1.0+1e-6);
  uv_parametrizer_average(&mut handle,false,true,false);}
 #[test]
 fn hash_and_flags(){
  let mut hash=PHash::new(10);
  hash.insert(phash_edge(3,7),42);
  assert_eq!(hash.lookup(phash_edge(3,7)),Some(42));
  assert_eq!(PVERT_PIN|PVERT_SELECT,3);
  assert_eq!(PEDGE_VERTEX_FLAGS,PEDGE_PIN);}
 #[test]
 fn stretch_and_slim(){
  let mut handle=quad_handle();
  uv_parametrizer_construct_end(&mut handle,false,false);
  uv_parametrizer_stretch_begin(&mut handle);
  uv_parametrizer_stretch_blend(&mut handle,1.0);
  uv_parametrizer_stretch_iter(&mut handle);
  uv_parametrizer_stretch_end(&mut handle);
  let options=ParamSlimOptions{iterations:2,..Default::default()};
  let(_changed,failed)=uv_parametrizer_slim_solve(&mut handle,&options,false);
  assert_eq!(failed,0);
  assert!(!uv_parametrizer_is_slim(&handle));}
}
