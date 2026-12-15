//! Curves sculpt brush placement: candidate ranking, symmetry, resampling, constraints, surface reports.
//! Operator/brush tables and logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH:&str="source/blender/editors/sculpt_paint/curves/sculpt_brush.cc";
pub const ORIGINAL_LINES:u32=478;
pub const STATUS:&str="written-partial: view3d projection/ray clipping, depsgraph evaluated surface, BVH raycast, parallel reduce omitted";

pub type Vec3=[f32;3];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vdist(a:Vec3,b:Vec3)->f32{vlen(vsub(a,b))}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t.clamp(0.0,1.0)))}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-9{vscale(a,1.0/l)}else{[0.0;3]}}
/// Closest parameter in [0,1] of `p` on segment a-b, and the closest point.
pub fn closest_on_segment(p:Vec3,a:Vec3,b:Vec3)->(f32,Vec3){
    let ab=vsub(b,a);let d=vdot(ab,ab);
    let t=if d>1e-12{(vdot(vsub(p,a),ab)/d).clamp(0.0,1.0)}else{0.0};
    (t,vadd(a,vscale(ab,t)))}
pub fn dist_to_segment(p:Vec3,a:Vec3,b:Vec3)->f32{vdist(p,closest_on_segment(p,a,b).1)}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FalloffShape{Tube,Sphere}
#[derive(Clone,Copy,Debug)]
pub struct Brush{
    pub radius:f32,pub strength:f32,pub falloff_shape:FalloffShape,
    /// Exponent of the curve-parameter falloff: weight grows root->tip.
    pub parameter_exponent:f32,pub invert:bool,
}
impl Default for Brush{fn default()->Self{Self{radius:50.0,strength:0.5,
    falloff_shape:FalloffShape::Tube,parameter_exponent:1.0,invert:false}}}
impl Brush{
    /// Smooth radial falloff, 1 at centre, 0 at/after radius (curve-mapping stand-in).
    pub fn radial_falloff(&self,distance:f32)->f32{
        if self.radius<=0.0||distance>=self.radius{return 0.0;}
        let x=1.0-(distance/self.radius).powi(2);x*x}
    pub fn parameter_falloff(&self,parameter:f32)->f32{
        parameter.clamp(0.0,1.0).powf(self.parameter_exponent.max(0.0))}
    /// Combined weight: strength * radial * curve-parameter * selection.
    pub fn weight(&self,distance:f32,parameter:f32,selection:f32)->f32{
        self.strength.clamp(0.0,1.0)*self.radial_falloff(distance)
            *self.parameter_falloff(parameter)*selection.clamp(0.0,1.0)}
}
#[derive(Clone,Debug,Default)]
pub struct Curve{
    pub positions:Vec<Vec3>,pub selection:Vec<f32>,pub radii:Vec<f32>,pub cyclic:bool,
}
impl Curve{
    pub fn new(positions:Vec<Vec3>)->Self{let n=positions.len();
        Self{positions,selection:vec![1.0;n],radii:vec![0.01;n],cyclic:false}}
    pub fn points(&self)->usize{self.positions.len()}
    pub fn length(&self)->f32{self.positions.windows(2).map(|w|vdist(w[0],w[1])).sum()}
    /// Normalised arc-length parameter of point `i` (0 root, 1 tip).
    pub fn parameter(&self,i:usize)->f32{
        let total=self.length();if total<=1e-9||i==0{return 0.0;}
        let upto:f32=self.positions.windows(2).take(i).map(|w|vdist(w[0],w[1])).sum();
        (upto/total).clamp(0.0,1.0)}
    pub fn selection_at(&self,i:usize)->f32{self.selection.get(i).copied().unwrap_or(1.0)}
    pub fn root(&self)->Option<Vec3>{self.positions.first().copied()}
    pub fn tip(&self)->Option<Vec3>{self.positions.last().copied()}
}
#[derive(Clone,Copy,Debug)]
pub struct StrokeExtension{pub is_first:bool,pub mouse:[f32;2],pub pressure:f32}
#[derive(Clone,Copy,Debug)]
pub struct CurvesBrush3d{pub position:Vec3,pub radius:f32}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
    pub description:&'static str,pub flags:u32}
pub const OPTYPE_REGISTER:u32=1;pub const OPTYPE_UNDO:u32=2;
pub const OPTYPE_DEPENDS_ON_CURSOR:u32=4;
/// Deterministic xorshift RNG (stand-in for the upstream RNG).
#[derive(Clone,Debug)]pub struct Rng(pub u32);
impl Rng{pub fn next_f32(&mut self)->f32{let mut x=self.0.max(1);
    x^=x<<13;x^=x>>17;x^=x<<5;self.0=x;(x>>8)as f32/16_777_216.0}}

pub const UI_UNIT_X:f32=20.0;
#[derive(Clone,Copy,Debug)]
pub struct BrushPositionCandidate{pub position:Vec3,pub distance_sq_screen:f32,pub depth_sq:f32}
impl Default for BrushPositionCandidate{fn default()->Self{
    Self{position:[0.0;3],distance_sq_screen:f32::MAX,depth_sq:f32::MAX}}}
/// Inner radius prefers candidates near the cursor, then nearest to camera;
/// outside it, the screen-closest candidate wins.
pub fn better_candidate(best:&BrushPositionCandidate,new:&BrushPositionCandidate,brush_radius_screen:f32)->bool{
    let inner=(brush_radius_screen.min(UI_UNIT_X/3.0)).powi(2);
    if new.distance_sq_screen<=inner{
        if best.distance_sq_screen>inner{return true;}
        return new.depth_sq<best.depth_sq;}
    new.distance_sq_screen<best.distance_sq_screen}
pub fn find_brush_position(cands:&[BrushPositionCandidate],brush_radius_screen:f32)->Option<Vec3>{
    let mut best=BrushPositionCandidate::default();
    for c in cands{if better_candidate(&best,c,brush_radius_screen){best=*c;}}
    if best.distance_sq_screen==f32::MAX{None}else{Some(best.position)}}
/// Candidates from curve points projected to screen space (projection supplied by caller).
pub fn point_candidates(curves:&[Curve],projected:&[Vec<[f32;2]>],mouse:[f32;2],ray_start:Vec3)
    ->Vec<BrushPositionCandidate>{
    let mut out=Vec::new();
    for (curve,proj) in curves.iter().zip(projected){
        for (pos,p) in curve.positions.iter().zip(proj){
            let d=[p[0]-mouse[0],p[1]-mouse[1]];
            out.push(BrushPositionCandidate{position:*pos,
                distance_sq_screen:d[0]*d[0]+d[1]*d[1],
                depth_sq:vdot(vsub(*pos,ray_start),vsub(*pos,ray_start))});}}
    out}
/// 3D radius from a screen radius via a radius ray: distance from brush centre to that ray.
pub fn brush_3d(position:Vec3,radius_ray:(Vec3,Vec3))->CurvesBrush3d{
    CurvesBrush3d{position,radius:dist_to_segment(position,radius_ray.0,radius_ray.1)}}
/// Scale a radius by a transform's average axis scale (matrix stand-in: axis scales).
pub fn transform_brush_radius(axis_scales:Vec3,_position:Vec3,old_radius:f32)->f32{
    old_radius*(axis_scales[0].abs()+axis_scales[1].abs()+axis_scales[2].abs())/3.0}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Symmetry{None,X,Y,Z,XY,XZ,YZ,XYZ}
/// Sign-flip transforms for enabled symmetry axes (identity first).
pub fn symmetry_signs(s:Symmetry)->Vec<Vec3>{
    let xs=if matches!(s,Symmetry::X|Symmetry::XY|Symmetry::XZ|Symmetry::XYZ){vec![1.0,-1.0]}else{vec![1.0]};
    let ys=if matches!(s,Symmetry::Y|Symmetry::XY|Symmetry::YZ|Symmetry::XYZ){vec![1.0,-1.0]}else{vec![1.0]};
    let zs=if matches!(s,Symmetry::Z|Symmetry::XZ|Symmetry::YZ|Symmetry::XYZ){vec![1.0,-1.0]}else{vec![1.0]};
    let mut out=Vec::new();
    for x in &xs{for y in &ys{for z in &zs{out.push([*x,*y,*z]);}}}out}
pub fn apply_symmetry(p:Vec3,signs:Vec3)->Vec3{[p[0]*signs[0],p[1]*signs[1],p[2]*signs[2]]}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SurfaceReport{EmptyOriginal,EmptyEvaluated,Missing,MissingUvOriginal,
    MissingUvEvaluated,InvalidUv,CyclicUnsupported}
impl SurfaceReport{pub fn message(&self)->&'static str{match self{
    Self::EmptyOriginal=>"Original surface mesh is empty",
    Self::EmptyEvaluated=>"Evaluated surface mesh is empty",
    Self::Missing=>"Missing surface mesh",
    Self::MissingUvOriginal=>"Missing UV map for attaching curves on original surface",
    Self::MissingUvEvaluated=>"Missing UV map for attaching curves on evaluated surface",
    Self::InvalidUv=>"Invalid UV map: UV islands must not overlap",
    Self::CyclicUnsupported=>"Cyclic curves are not supported"}}}
#[derive(Default,Debug)]
pub struct MoveAndResampleBuffers{pub orig_lengths:Vec<f32>,pub new_lengths:Vec<f32>,
    pub sample_indices:Vec<usize>,pub sample_factors:Vec<f32>,pub new_positions:Vec<Vec3>}
/// Move the last point, resampling interior points so segment proportions follow
/// the new total length (length factor applied to original segment lengths).
pub fn move_last_point_and_resample(buf:&mut MoveAndResampleBuffers,positions:&mut[Vec3],new_last:Vec3){
    let n=positions.len();if n<2{return;}
    buf.orig_lengths=(0..n-1).map(|i|vdist(positions[i],positions[i+1])).collect();
    let orig_total:f32=buf.orig_lengths.iter().sum();
    let new_last_seg=vdist(positions[n-2],new_last);
    let new_total=orig_total-buf.orig_lengths[n-2]+new_last_seg;
    let factor=if orig_total>1e-9{new_total/orig_total}else{1.0};
    buf.new_lengths=buf.orig_lengths.iter().map(|l|l*factor).collect();
    // Cumulative targets along the (root-fixed, tip-moved) polyline.
    let mut poly=positions.to_vec();poly[n-1]=new_last;
    buf.new_positions=vec![poly[0]];let mut acc=0.0;
    for i in 1..n-1{acc+=buf.new_lengths[i-1];
        buf.new_positions.push(sample_polyline(&poly,acc));}
    buf.new_positions.push(new_last);
    positions.copy_from_slice(&buf.new_positions);}
pub fn sample_polyline(points:&[Vec3],distance:f32)->Vec3{
    let mut acc=0.0;
    for w in points.windows(2){let l=vdist(w[0],w[1]);
        if acc+l>=distance&&l>1e-9{return vlerp(w[0],w[1],(distance-acc)/l);}acc+=l;}
    *points.last().unwrap_or(&[0.0;3])}
/// Length-preservation + optional surface-collision (plane stand-in) solver.
#[derive(Default,Debug)]
pub struct CurvesConstraintSolver{pub use_surface_collision:bool,
    pub surface_collision_distance:f32,pub start_positions:Vec<Vec3>,pub segment_lengths:Vec<f32>}
impl CurvesConstraintSolver{
    pub fn initialize(&mut self,curves:&[Curve],selected:&[bool],collision:bool,distance:f32){
        self.use_surface_collision=collision;self.surface_collision_distance=distance;
        self.start_positions.clear();self.segment_lengths.clear();
        for (c,sel) in curves.iter().zip(selected){if !*sel{continue;}
            self.start_positions.extend_from_slice(&c.positions);
            self.segment_lengths.extend(c.positions.windows(2).map(|w|vdist(w[0],w[1])));}}
    /// Iteratively restore segment lengths from the root outward; push points
    /// out of the collision plane (point+normal) when enabled.
    pub fn solve_step(&self,curves:&mut[Curve],selected:&[bool],plane:Option<(Vec3,Vec3)>){
        let mut seg=0usize;
        for (c,sel) in curves.iter_mut().zip(selected){if !*sel{continue;}
            for i in 1..c.positions.len(){
                let want=self.segment_lengths.get(seg).copied().unwrap_or(0.0);seg+=1;
                let dir=vnorm(vsub(c.positions[i],c.positions[i-1]));
                if vlen(dir)>0.0{c.positions[i]=vadd(c.positions[i-1],vscale(dir,want));}
                if self.use_surface_collision{if let Some((pp,n))=plane{
                    let d=vdot(vsub(c.positions[i],pp),n);
                    if d<self.surface_collision_distance{
                        c.positions[i]=vadd(c.positions[i],vscale(n,self.surface_collision_distance-d));}}}}}
    }
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn inner_candidate_prefers_camera(){let a=BrushPositionCandidate{position:[1.0,0.0,0.0],distance_sq_screen:1.0,depth_sq:9.0};
  let b=BrushPositionCandidate{position:[2.0,0.0,0.0],distance_sq_screen:4.0,depth_sq:1.0};
  assert_eq!(find_brush_position(&[a,b],50.0),Some([2.0,0.0,0.0]));}
 #[test]fn symmetry_counts(){assert_eq!(symmetry_signs(Symmetry::XYZ).len(),8);
  assert_eq!(symmetry_signs(Symmetry::None).len(),1);}
 #[test]fn solver_restores_length(){let mut cs=vec![Curve::new(vec![[0.0;3],[1.0,0.0,0.0]])];
  let mut s=CurvesConstraintSolver::default();s.initialize(&cs,&[true],false,0.0);
  cs[0].positions[1]=[3.0,0.0,0.0];s.solve_step(&mut cs,&[true],None);
  assert!((cs[0].positions[1][0]-1.0).abs()<1e-5);}}
