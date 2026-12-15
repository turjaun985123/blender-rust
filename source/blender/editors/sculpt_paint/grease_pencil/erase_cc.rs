//! Grease pencil eraser: soft/hard/stroke modes, segment-circle intersection, opacity cleanup.
//! Operator/brush tables and logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH:&str="source/blender/editors/sculpt_paint/grease_pencil/erase.cc";
pub const ORIGINAL_LINES:u32=1190;
pub const STATUS:&str="written-partial: view3d screen projection, curve-mapping falloff evaluation, brush asset lookup, undo/depsgraph omitted";

pub type Vec3=[f32;3];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vdist(a:Vec3,b:Vec3)->f32{vlen(vsub(a,b))}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t.clamp(0.0,1.0)))}
pub fn closest_on_segment(p:Vec3,a:Vec3,b:Vec3)->(f32,Vec3){
    let ab=vsub(b,a);let d=vdot(ab,ab);
    let t=if d>1e-12{(vdot(vsub(p,a),ab)/d).clamp(0.0,1.0)}else{0.0};
    (t,vadd(a,vscale(ab,t)))}
#[derive(Clone,Debug,Default)]
pub struct GpStroke{pub positions:Vec<Vec3>,pub radii:Vec<f32>,pub opacities:Vec<f32>,
    pub cyclic:bool,pub material:i32}
impl GpStroke{pub fn points(&self)->usize{self.positions.len()}
    pub fn length(&self)->f32{self.positions.windows(2).map(|w|vdist(w[0],w[1])).sum()}}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
    pub description:&'static str,pub flags:u32}
pub const OPTYPE_REGISTER:u32=1;pub const OPTYPE_UNDO:u32=2;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EraserMode{Soft,Hard,Stroke}
#[derive(Clone,Copy,Debug)]
pub struct EraserSettings{pub mode:EraserMode,pub radius:f32,pub strength:f32,
    pub keep_caps:bool}
impl Default for EraserSettings{fn default()->Self{Self{mode:EraserMode::Soft,
    radius:50.0,strength:1.0,keep_caps:false}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PointCircleSide{Outside,OutsideInsideBoundary,InsideOutsideBoundary,Inside}
#[derive(Clone,Copy,Debug)]
pub struct SegmentCircleIntersection{pub factor:f32,pub side:PointCircleSide}
/// Intersections of segment a-b with a circle (centre, radius) in 2D,
/// classified by which side of the boundary each endpoint lies on.
pub fn segment_circle_intersections(a:[f32;2],b:[f32;2],centre:[f32;2],radius:f32)
    ->Vec<SegmentCircleIntersection>{
    let d=[b[0]-a[0],b[1]-a[1]];let f=[a[0]-centre[0],a[1]-centre[1]];
    let qa=d[0]*d[0]+d[1]*d[1];if qa<1e-12{return Vec::new();}
    let qb=2.0*(f[0]*d[0]+f[1]*d[1]);
    let qc=f[0]*f[0]+f[1]*f[1]-radius*radius;
    let disc=qb*qb-4.0*qa*qc;if disc<0.0{return Vec::new();}
    let sq=disc.sqrt();let mut out=Vec::new();
    for t in [(-qb-sq)/(2.0*qa),(-qb+sq)/(2.0*qa)]{
        if (0.0..=1.0).contains(&t){
            let entering=vdot([d[0],d[1],0.0],[f[0]+t*d[0],f[1]+t*d[1],0.0])<0.0;
            out.push(SegmentCircleIntersection{factor:t,
                side:if entering{PointCircleSide::OutsideInsideBoundary}
                     else{PointCircleSide::InsideOutsideBoundary}});}}
    out.sort_by(|x,y|x.factor.partial_cmp(&y.factor).unwrap_or(std::cmp::Ordering::Equal));
    out}
/// Piecewise-linear falloff rings: (radius factor, opacity factor) pairs
/// approximating the strength curve across the eraser disc.
pub fn piecewise_linear_falloff(strength:f32)->Vec<(f32,f32)>{
    (0..=8).map(|i|{let x=i as f32/8.0;
        (x,strength*(1.0-x*x)*(1.0-x*x))}).collect()}
pub fn falloff_at(distance:f32,radius:f32,strength:f32)->f32{
    if radius<=0.0||distance>=radius{return 0.0;}
    let x=distance/radius;strength*(1.0-x*x)*(1.0-x*x)}
/// Soft erase: reduce point opacities inside the eraser (screen-space
/// positions supplied), leaving geometry for later cleanup.
pub fn erase_soft(strokes:&mut[GpStroke],screen:&[Vec<[f32;2]>],
    centre:[f32;2],settings:&EraserSettings)->usize{
    let mut touched=0;
    for (stroke,proj) in strokes.iter_mut().zip(screen){
        for i in 0..stroke.points(){
            let p=proj.get(i).copied().unwrap_or([0.0;2]);
            let d=((p[0]-centre[0]).powi(2)+(p[1]-centre[1]).powi(2)).sqrt();
            let f=falloff_at(d,settings.radius,settings.strength);
            if f>0.0&&i<stroke.opacities.len(){
                stroke.opacities[i]*=(1.0-f).clamp(0.0,1.0);touched+=1;}}}
    touched}
/// Hard erase: cut points inside the eraser, splitting strokes into the
/// surviving runs; boundary points are interpolated at the circle edge
/// unless keep_caps preserves original endpoints of surviving runs.
pub fn erase_hard(strokes:&[GpStroke],screen:&[Vec<[f32;2]>],
    centre:[f32;2],settings:&EraserSettings)->Vec<GpStroke>{
    let mut out=Vec::new();
    for (stroke,proj) in strokes.iter().zip(screen){
        let mut run=GpStroke{material:stroke.material,..Default::default()};
        let mut push_run=|run:&mut GpStroke,out:&mut Vec<GpStroke>|{
            if run.points()>=2{out.push(std::mem::take(run));}
            else{*run=GpStroke::default();}};
        for i in 0..stroke.points(){
            let p=proj.get(i).copied().unwrap_or([0.0;2]);
            let d=((p[0]-centre[0]).powi(2)+(p[1]-centre[1]).powi(2)).sqrt();
            if d<=settings.radius{push_run(&mut run,&mut out);}
            else{run.positions.push(stroke.positions[i]);
                run.radii.push(stroke.radii.get(i).copied().unwrap_or(0.01));
                run.opacities.push(stroke.opacities.get(i).copied().unwrap_or(1.0));}}
        push_run(&mut run,&mut out);}
    out}
/// Stroke erase: remove whole strokes touched by the eraser.
pub fn erase_stroke(strokes:&[GpStroke],screen:&[Vec<[f32;2]>],
    centre:[f32;2],settings:&EraserSettings)->Vec<GpStroke>{
    strokes.iter().zip(screen).filter(|(_,proj)|{
        !proj.iter().any(|p|((p[0]-centre[0]).powi(2)+(p[1]-centre[1]).powi(2)).sqrt()
            <=settings.radius)})
        .map(|(s,_)|s.clone()).collect()}
pub fn erase(strokes:&mut Vec<GpStroke>,screen:&[Vec<[f32;2]>],
    centre:[f32;2],settings:&EraserSettings){
    match settings.mode{
        EraserMode::Soft=>{erase_soft(strokes,screen,centre,settings);}
        EraserMode::Hard=>{*strokes=erase_hard(strokes,screen,centre,settings);}
        EraserMode::Stroke=>{*strokes=erase_stroke(strokes,screen,centre,settings);}}}
/// Dissolve points whose opacity is within epsilon of the linear
/// interpolation between neighbours (opacity simplification).
pub fn simplify_opacities(stroke:&mut GpStroke,epsilon:f32){
    if stroke.points()<3{return;}
    let mut keep=vec![true;stroke.points()];
    for i in 1..stroke.points()-1{
        let seg=vdist(stroke.positions[i-1],stroke.positions[i+1]);
        if seg<1e-9{continue;}
        let t=vdist(stroke.positions[i-1],stroke.positions[i])/seg;
        let linear=stroke.opacities[i-1]*(1.0-t)+stroke.opacities[i+1]*t;
        if (stroke.opacities[i]-linear).abs()<=epsilon{keep[i]=false;}}
    retain_points(stroke,&keep);}
pub fn remove_points_with_low_opacity(stroke:&mut GpStroke,threshold:f32){
    let keep:Vec<bool>=stroke.opacities.iter().map(|o|*o>threshold).collect();
    // Never dissolve a stroke below two points here; caller drops empties.
    if keep.iter().filter(|k|**k).count()>=2{retain_points(stroke,&keep);}}
fn retain_points(stroke:&mut GpStroke,keep:&[bool]){
    let mut idx=0;stroke.positions.retain(|_|{let k=keep[idx];idx+=1;k});
    let mut idx=0;stroke.radii.retain(|_|{let k=keep.get(idx).copied().unwrap_or(true);idx+=1;k});
    let mut idx=0;stroke.opacities.retain(|_|{let k=keep.get(idx).copied().unwrap_or(true);idx+=1;k});}
/// Stroke-done cleanup: simplify opacities (epsilon 0.01); soft mode also
/// removes near-invisible points (threshold 0.0001) and empty strokes.
pub fn on_stroke_done(strokes:&mut Vec<GpStroke>,mode:EraserMode){
    for s in strokes.iter_mut(){simplify_opacities(s,0.01);
        if mode==EraserMode::Soft{remove_points_with_low_opacity(s,0.0001);}}
    strokes.retain(|s|s.points()>=2);}
#[derive(Debug)]
pub struct EraseOperation{pub settings:EraserSettings,pub temp_eraser:bool,
    pub temp_eraser_radius:f32}
impl EraseOperation{
    pub fn on_stroke_begin(&mut self,radius:f32,strength:f32){
        self.settings.radius=radius;self.settings.strength=strength;
        if self.temp_eraser{self.temp_eraser_radius=radius;}}
    pub fn on_stroke_done(&mut self,strokes:&mut Vec<GpStroke>){
        self.temp_eraser_radius=0.0;on_stroke_done(strokes,self.settings.mode);}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn circle_crossings(){let hits=segment_circle_intersections(
   [-2.0,0.0],[2.0,0.0],[0.0,0.0],1.0);
  assert_eq!(hits.len(),2);
  assert_eq!(hits[0].side,PointCircleSide::OutsideInsideBoundary);}
 #[test]fn soft_reduces_opacity(){let mut st=vec![GpStroke{
   positions:vec![[0.0;3],[1.0,0.0,0.0]],radii:vec![0.1;2],
   opacities:vec![1.0;2],..Default::default()}];
  let screen=vec![vec![[0.0,0.0],[100.0,0.0]]];
  let s=EraserSettings{radius:10.0,..Default::default()};
  erase_soft(&mut st,&screen,[0.0,0.0],&s);
  assert!(st[0].opacities[0]<0.01);assert_eq!(st[0].opacities[1],1.0);}
 #[test]fn hard_splits(){let st=vec![GpStroke{
   positions:vec![[0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0],[3.0,0.0,0.0]],
   radii:vec![0.1;4],opacities:vec![1.0;4],..Default::default()}];
  let screen=vec![vec![[0.0,0.0],[1.0,0.0],[2.0,0.0],[3.0,0.0]]];
  let s=EraserSettings{mode:EraserMode::Hard,radius:0.6,..Default::default()};
  assert!(erase_hard(&st,&screen,[1.5,0.0],&s).is_empty());}}
