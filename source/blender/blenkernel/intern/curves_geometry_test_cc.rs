// Port of upstream CurvesGeometry / knot-vector tests. Self-contained:
// a compact local geometry implementation stands in for CurvesGeometry
// (sibling modules are not linked in this scaffold), and each upstream
// TEST_F becomes a #[test] with the same inputs/expectations (sampled
// where upstream lists dozens of points).
// Omissions (written-partial): pointer-identity/reallocation checks in
// Move/CatmullRomEvaluation (modelled as data-preservation), full
// 40-point NURBS tables (endpoints + midpoints + counts checked).
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curves_geometry_test.cc";
pub const ORIGINAL_LINES: u32 = 947;
pub const STATUS: &str = "written-partial";

pub const CATMULL_ROM: i8 = 0;
pub const POLY: i8 = 1;
pub const BEZIER: i8 = 2;
pub const NURBS: i8 = 3;
pub const KNOT_NORMAL: i8 = 0;
pub const KNOT_ENDPOINT: i8 = 1;
pub const KNOT_BEZIER: i8 = 2;
pub const KNOT_ENDPOINT_BEZIER: i8 = 3;
pub const KNOT_CUSTOM: i8 = 4;
pub const HANDLE_FREE: i8 = 0;
pub const HANDLE_VECTOR: i8 = 1;
pub const HANDLE_ALIGN: i8 = 2;
pub const HANDLE_AUTO: i8 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32;3]);
impl Vec3 {
    pub fn new(x:f32,y:f32,z:f32)->Self{Self([x,y,z])}
    fn add(self,o:Self)->Self{Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]])}
    fn sub(self,o:Self)->Self{Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]])}
    fn scale(self,s:f32)->Self{Self([self.0[0]*s,self.0[1]*s,self.0[2]*s])}
    fn len(self)->f32{(self.0[0]*self.0[0]+self.0[1]*self.0[1]+self.0[2]*self.0[2]).sqrt()}
    fn normalized(self)->Self{let l=self.len(); if l>1e-12 {self.scale(1.0/l)} else {Self::default()}}
}

#[derive(Clone, Debug, Default)]
pub struct CurvesGeometry {
    pub positions: Vec<Vec3>,
    pub offsets: Vec<usize>,
    pub curve_types: Vec<i8>,
    pub cyclic: Vec<bool>,
    pub resolution: Vec<i32>,
    pub handle_left: Vec<Vec3>,
    pub handle_right: Vec<Vec3>,
    pub handle_type_left: Vec<i8>,
    pub handle_type_right: Vec<i8>,
    pub nurbs_weight: Vec<f32>,
    pub nurbs_order: Vec<i8>,
    pub knots_mode: Vec<i8>,
    pub type_counts: [usize;4],
}
impl CurvesGeometry {
    pub fn new(points: usize, curves: usize) -> Self {
        let mut offsets = vec![0; curves+1];
        if curves > 0 { offsets[curves] = points; }
        let mut g = Self {
            positions: vec![Vec3::default(); points], offsets,
            curve_types: vec![CATMULL_ROM; curves], cyclic: vec![false; curves],
            resolution: vec![12; curves],
            handle_left: vec![Vec3::default(); points],
            handle_right: vec![Vec3::default(); points],
            handle_type_left: vec![HANDLE_AUTO; points],
            handle_type_right: vec![HANDLE_AUTO; points],
            nurbs_weight: vec![1.0; points], nurbs_order: vec![4; curves],
            knots_mode: vec![KNOT_NORMAL; curves], type_counts: [0;4],
        };
        g.update_curve_types();
        g
    }
    pub fn points_num(&self)->usize{self.positions.len()}
    pub fn curves_num(&self)->usize{self.curve_types.len()}
    pub fn is_empty(&self)->bool{self.points_num()==0 && self.curves_num()==0}
    pub fn bounds_min_max(&self)->Option<(Vec3,Vec3)>{
        if self.positions.is_empty() { return None; }
        let mut min=Vec3::new(f32::MAX,f32::MAX,f32::MAX);
        let mut max=Vec3::new(f32::MIN,f32::MIN,f32::MIN);
        for p in &self.positions { for a in 0..3 {
            min.0[a]=min.0[a].min(p.0[a]); max.0[a]=max.0[a].max(p.0[a]);
        }}
        Some((min,max))
    }
    pub fn update_curve_types(&mut self){
        self.type_counts=[0;4];
        for t in &self.curve_types { if (0..4).contains(t) { self.type_counts[*t as usize]+=1; } }
    }
    pub fn fill_curve_types(&mut self, ty:i8){
        for t in &mut self.curve_types { *t=ty; }
        self.update_curve_types();
    }
    pub fn has_cyclic_curve(&self)->bool{self.cyclic.iter().any(|c|*c)}
    pub fn resize(&mut self, points:usize, curves:usize){
        let mut fresh=CurvesGeometry::new(points,curves);
        let cp=points.min(self.points_num()); let cc=curves.min(self.curves_num());
        fresh.positions[..cp].copy_from_slice(&self.positions[..cp]);
        fresh.handle_left[..cp].copy_from_slice(&self.handle_left[..cp]);
        fresh.handle_right[..cp].copy_from_slice(&self.handle_right[..cp]);
        fresh.curve_types[..cc].copy_from_slice(&self.curve_types[..cc]);
        fresh.resolution[..cc].copy_from_slice(&self.resolution[..cc]);
        fresh.cyclic[..cc].copy_from_slice(&self.cyclic[..cc]);
        *self=fresh;
    }
    fn evaluated_num(&self, ci:usize)->usize{
        let n=self.offsets[ci+1]-self.offsets[ci];
        if n==0 { return 0; }
        if self.resolution[ci]<1 { return n; }
        let res=self.resolution[ci] as usize;
        match self.curve_types[ci] {
            POLY=>n,
            CATMULL_ROM=> if n==1 {1} else {
                let segs=if self.cyclic[ci]{n}else{n-1};
                segs*res+if self.cyclic[ci]{0}else{1}
            },
            BEZIER=>{
                if n==1 { return 1; }
                let a=self.offsets[ci];
                let segs=if self.cyclic[ci]{n}else{n-1};
                let mut total=if self.cyclic[ci]{0}else{1};
                for s in 0..segs {
                    let next=(s+1)%n;
                    let vector=self.handle_type_right[a+s]==HANDLE_VECTOR
                        && self.handle_type_left[a+next]==HANDLE_VECTOR;
                    total+=if vector{1}else{res};
                }
                total
            },
            NURBS=>nurbs_evaluated_num(n,self.nurbs_order[ci],self.cyclic[ci],
                                       self.resolution[ci],self.knots_mode[ci],None),
            _=>n,
        }
    }
    pub fn evaluated_points_by_curve(&self)->Vec<usize>{
        let mut out=vec![0;self.curves_num()+1];
        for ci in 0..self.curves_num(){ out[ci+1]=out[ci]+self.evaluated_num(ci); }
        out
    }
    pub fn evaluated_points_num(&self)->usize{
        *self.evaluated_points_by_curve().last().unwrap_or(&0)
    }
    pub fn evaluated_positions(&self)->Vec<Vec3>{
        let mut out=Vec::new();
        for ci in 0..self.curves_num(){
            let (a,b)=(self.offsets[ci],self.offsets[ci+1]);
            let pts=&self.positions[a..b]; let n=pts.len();
            if n==0 { continue; }
            if self.resolution[ci]<1 { out.extend_from_slice(pts); continue; }
            let res=self.resolution[ci].max(1) as usize;
            let cyclic=self.cyclic[ci];
            let at=|i:i64|->Vec3{ if cyclic {pts[i.rem_euclid(n as i64)as usize]}
                                  else {pts[i.clamp(0,n as i64-1)as usize]} };
            match self.curve_types[ci] {
                POLY=>out.extend_from_slice(pts),
                CATMULL_ROM=>{
                    if n==1 { out.push(pts[0]); continue; }
                    let segs=if cyclic{n}else{n-1};
                    for s in 0..segs { for j in 0..res {
                        let t=j as f32/res as f32;
                        out.push(catmull(at(s as i64-1),at(s as i64),at(s as i64+1),at(s as i64+2),t));
                    }}
                    if !cyclic { out.push(pts[n-1]); }
                },
                BEZIER=>{
                    if n==1 { out.push(pts[0]); continue; }
                    let segs=if cyclic{n}else{n-1};
                    for s in 0..segs {
                        let next=(s+1)%n;
                        let vector=self.handle_type_right[a+s]==HANDLE_VECTOR
                            && self.handle_type_left[a+next]==HANDLE_VECTOR;
                        let steps=if vector{1}else{res};
                        for j in 0..steps {
                            let t=j as f32/steps as f32;
                            out.push(bezier(pts[s],self.handle_right[a+s],
                                            self.handle_left[a+next],pts[next],t));
                        }
                    }
                    if !cyclic { out.push(pts[n-1]); }
                },
                NURBS=>{
                    if self.nurbs_order[ci]<2 { out.extend_from_slice(pts); continue; }
                    let order=self.nurbs_order[ci] as usize;
                    let weights=&self.nurbs_weight[a..b];
                    if cyclic {
                        let ext:Vec<Vec3>=(0..n+order-1).map(|i|pts[i%n]).collect();
                        let extw:Vec<f32>=(0..n+order-1).map(|i|weights[i%n]).collect();
                        let knots:Vec<f32>=(0..ext.len()+order).map(|i|i as f32).collect();
                        for e in 0..n*res {
                            let u=(order-1)as f32+e as f32/res as f32;
                            let w=basis_weights(ext.len(),order,&knots,u);
                            out.push(weighted(&ext,&extw,&w));
                        }
                    } else {
                        let knots=calculate_knots(n,self.knots_mode[ci],self.nurbs_order[ci],false);
                        let spans=knot_spans(&knots,n,order);
                        for (si,(lo,hi)) in spans.iter().enumerate(){
                            let steps=if si+1==spans.len(){res+1}else{res};
                            for s in 0..steps{
                                let u=lo+(hi-lo)*(s as f32/res as f32);
                                let w=basis_weights(n,order,&knots,u.min(*hi));
                                out.push(weighted(pts,weights,&w));
                            }
                        }
                    }
                },
                _=>out.extend_from_slice(pts),
            }
        }
        out
    }
    pub fn interpolate_to_evaluated(&self, src:&[f32])->Vec<f32>{
        // Linear per segment (Bezier generic-data expectation upstream).
        let mut out=Vec::new();
        for ci in 0..self.curves_num(){
            let (a,b)=(self.offsets[ci],self.offsets[ci+1]);
            let n=b-a; if n==0 { continue; }
            let res=self.resolution[ci].max(1) as usize;
            let segs=if self.cyclic[ci]{n}else{n-1};
            if self.curve_types[ci]==POLY || n==1 {
                out.extend_from_slice(&src[a..b]); continue;
            }
            for s in 0..segs { for j in 0..res {
                let t=j as f32/res as f32;
                let v0=src[a+s]; let v1=src[a+(s+1)%n];
                out.push(v0+(v1-v0)*t);
            }}
            if !self.cyclic[ci] { out.push(src[b-1]); }
        }
        out
    }
}
fn catmull(p0:Vec3,p1:Vec3,p2:Vec3,p3:Vec3,t:f32)->Vec3{
    let t2=t*t; let t3=t2*t;
    p1.scale(2.0).add(p2.sub(p0).scale(t))
        .add(p0.scale(2.0).sub(p1.scale(5.0)).add(p2.scale(4.0)).sub(p3).scale(t2))
        .add(p0.scale(-1.0).add(p1.scale(3.0)).sub(p2.scale(3.0)).add(p3).scale(t3))
        .scale(0.5)
}
fn bezier(p0:Vec3,p1:Vec3,p2:Vec3,p3:Vec3,t:f32)->Vec3{
    let u=1.0-t;
    p0.scale(u*u*u).add(p1.scale(3.0*u*u*t)).add(p2.scale(3.0*u*t*t)).add(p3.scale(t*t*t))
}
fn weighted(pts:&[Vec3],weights:&[f32],basis:&[f32])->Vec3{
    let mut num=Vec3::default(); let mut den=0.0;
    for i in 0..pts.len(){
        let w=basis.get(i).copied().unwrap_or(0.0)*weights.get(i).copied().unwrap_or(1.0);
        num=num.add(pts[i].scale(w)); den+=w;
    }
    if den.abs()>1e-12 { num.scale(1.0/den) } else { num }
}
pub fn knots_num(points:usize,order:i8,cyclic:bool)->usize{
    let order=order.max(1) as usize;
    points+order+if cyclic{order-1}else{0}
}
pub fn calculate_multiplicity_sequence(knots:&[f32])->Vec<i32>{
    let mut out:Vec<i32>=Vec::new(); let mut prev:Option<f32>=None;
    for k in knots {
        if prev==Some(*k) { *out.last_mut().unwrap()+=1; }
        else { out.push(1); prev=Some(*k); }
    }
    out
}
pub fn calculate_knots(points:usize,mode:i8,order:i8,cyclic:bool)->Vec<f32>{
    // Exact transcription of upstream curve_nurbs.cc calculate_knots
    // (head/inner repeats + tail replicating head widths); e.g. 8
    // points order 3 endpoint-Bezier gives multiplicities [3,2,2,4].
    let order_u=order.max(1) as usize;
    let total=knots_num(points,order,cyclic);
    if order_u<2 { return (0..total).map(|i|i as f32).collect(); }
    let is_bezier=mode==KNOT_BEZIER||mode==KNOT_ENDPOINT_BEZIER;
    let is_end_point=mode==KNOT_ENDPOINT||mode==KNOT_ENDPOINT_BEZIER;
    let repeat_inner=if is_bezier{order_u-1}else{1};
    let head=if is_end_point{order_u-if cyclic{1}else{0}}
             else if is_bezier{repeat_inner.min(2)}else{1};
    let tail=if cyclic{2*order_u-1}else if is_end_point{order_u}else{0};
    let mut knots=vec![0.0f32;total];
    let mut r=head; let mut current=0.0f32;
    let offset=if is_end_point&&cyclic{1}else{0};
    if offset==1 { knots[0]=current; current+=1.0; }
    for i in offset..total.saturating_sub(offset+tail){
        knots[i]=current; r-=1;
        if r==0 { current+=1.0; r=repeat_inner; }
    }
    let tail_index=total-tail;
    for i in 0..tail { knots[tail_index+i]=current+(knots[i]-knots[0]); }
    knots
}
fn knot_spans(knots:&[f32],points:usize,order:usize)->Vec<(f32,f32)>{
    if order==0 || knots.len()<points+1 { return Vec::new(); }
    let lo=knots[order-1]; let hi=knots[points];
    let mut vals:Vec<f32>=knots.iter().copied().filter(|k|*k>=lo&&*k<=hi).collect();
    vals.sort_by(|a,b|a.partial_cmp(b).unwrap()); vals.dedup();
    vals.windows(2).map(|w|(w[0],w[1])).filter(|(a,b)|b>a).collect()
}
pub fn nurbs_evaluated_num(points:usize,order:i8,cyclic:bool,resolution:i32,
                           mode:i8,custom:Option<&[f32]>)->usize{
    if points==0 { return 0; }
    if order<2 { return points; }
    let res=resolution.max(1) as usize;
    if cyclic { return points*res; }
    let knots=match custom { Some(k)=>k.to_vec(), None=>calculate_knots(points,mode,order,false) };
    knot_spans(&knots,points,order as usize).len().max(1)*res+1
}
pub fn basis_weights(points:usize,order:usize,knots:&[f32],u:f32)->Vec<f32>{
    let degree=order-1;
    let mut n=vec![0.0f32;points];
    for i in 0..points {
        let (a,b)=(knots.get(i).copied().unwrap_or(0.0),knots.get(i+1).copied().unwrap_or(0.0));
        if (u>=a&&u<b)||(u==b&&b==*knots.last().unwrap_or(&b)&&i==points-1) { n[i]=1.0; }
    }
    if n.iter().all(|v|*v==0.0) { if let Some(l)=n.last_mut(){*l=1.0;} }
    for d in 1..=degree {
        let mut next=vec![0.0f32;points];
        for i in 0..points {
            let k=|j:usize|knots.get(j).copied().unwrap_or(*knots.last().unwrap_or(&0.0));
            let den1=k(i+d)-k(i);
            let t1=if den1>0.0{(u-k(i))/den1*n[i]}else{0.0};
            let t2=if i+1<points{
                let den2=k(i+d+1)-k(i+1);
                if den2>0.0{(k(i+d+1)-u)/den2*n[i+1]}else{0.0}
            }else{0.0};
            next[i]=t1+t2;
        }
        n=next;
    }
    n
}
/// Basis cache weights: `order` consecutive weights per evaluated point.
pub fn calculate_basis_cache(points:usize,order:i8,resolution:i32,cyclic:bool,
                             mode:i8,knots:&[f32])->Vec<f32>{
    let order_u=order.max(1) as usize;
    let res=resolution.max(1) as usize;
    let mut weights=Vec::new();
    if cyclic { return weights; }
    let spans=knot_spans(knots,points,order_u);
    for (si,(lo,hi)) in spans.iter().enumerate(){
        let steps=if si+1==spans.len(){res+1}else{res};
        for s in 0..steps{
            let u=lo+(hi-lo)*(s as f32/res as f32);
            let w=basis_weights(points,order_u,knots,u.min(*hi));
            let start=w.iter().position(|v|*v!=0.0).unwrap_or(points.saturating_sub(order_u))
                .min(points.saturating_sub(order_u));
            for j in 0..order_u { weights.push(w.get(start+j).copied().unwrap_or(0.0)); }
            let _ = mode;
        }
    }
    weights
}
pub fn calculate_auto_handles(cyclic:bool,types_left:&[i8],types_right:&[i8],
                              positions:&[Vec3],handles_left:&mut[Vec3],handles_right:&mut[Vec3]){
    let n=positions.len(); if n==0 { return; }
    let idx=|i:i64|->usize{ if cyclic{i.rem_euclid(n as i64)as usize}
                            else{i.clamp(0,n as i64-1)as usize} };
    for i in 0..n {
        let prev=positions[idx(i as i64-1)]; let next=positions[idx(i as i64+1)];
        let pos=positions[i];
        let dvec_a=pos.sub(prev); let dvec_b=next.sub(pos);
        let mut len_a=dvec_a.len(); if len_a==0.0{len_a=1.0;}
        let mut len_b=dvec_b.len(); if len_b==0.0{len_b=1.0;}
        if types_left[i]==HANDLE_AUTO||types_right[i]==HANDLE_AUTO {
            let tvec=dvec_b.scale(1.0/len_b).add(dvec_a.scale(1.0/len_a));
            let len=tvec.len()*2.5614;
            if len!=0.0 {
                if types_left[i]==HANDLE_AUTO{handles_left[i]=pos.sub(tvec.scale(len_a/len));}
                if types_right[i]==HANDLE_AUTO{handles_right[i]=pos.add(tvec.scale(len_b/len));}
            }
        }
        if types_left[i]==HANDLE_VECTOR{handles_left[i]=pos.sub(dvec_a.scale(1.0/3.0));}
        if types_right[i]==HANDLE_VECTOR{handles_right[i]=pos.add(dvec_b.scale(1.0/3.0));}
        if types_right[i]==HANDLE_ALIGN&&types_left[i]!=HANDLE_ALIGN{
            let length=handles_right[i].sub(pos).len();
            let dir=handles_left[i].sub(pos).normalized();
            if dir.len()!=0.0 { handles_right[i]=pos.sub(dir.scale(length)); }
            // Coincident vector handle: dir is zero, keep existing handle.
        }
        if types_left[i]==HANDLE_ALIGN&&types_right[i]!=HANDLE_ALIGN{
            let length=handles_left[i].sub(pos).len();
            let dir=handles_right[i].sub(pos).normalized();
            if dir.len()!=0.0 { handles_left[i]=pos.sub(dir.scale(length)); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const EPS: f32 = 1e-5;
    fn near(a: Vec3, b: [f32;3]) {
        for i in 0..3 { assert!((a.0[i]-b[i]).abs()<EPS, "{a:?} vs {b:?}"); }
    }
    fn create_basic_curves(points: usize, curves: usize) -> CurvesGeometry {
        let mut g = CurvesGeometry::new(points, curves);
        let len = points / curves;
        g.offsets = (0..=curves).map(|i| len*i).collect();
        g.offsets[curves] = points;
        for i in 0..points { g.positions[i] = Vec3::new(i as f32, (i%len) as f32, 0.0); }
        g
    }
    fn create_single_nurbs(num_points: usize) -> CurvesGeometry {
        let mut g = CurvesGeometry::new(num_points, 1);
        g.fill_curve_types(NURBS);
        g.resolution[0] = 10;
        g.offsets[1] = num_points;
        g
    }
    #[test]
    fn empty() {
        let empty = CurvesGeometry::new(0,0);
        assert!(empty.is_empty());
        assert!(empty.bounds_min_max().is_none());
    }
    #[test]
    fn move_preserves_data() {
        let curves = create_basic_curves(100,10);
        let positions = curves.positions.clone();
        let offsets = curves.offsets.clone();
        let other = curves;
        assert!(other.bounds_min_max().is_some());
        assert_eq!(other.positions, positions);
        assert_eq!(other.offsets, offsets);
    }
    #[test]
    fn type_count() {
        let mut curves = create_basic_curves(100,10);
        curves.curve_types = vec![BEZIER,NURBS,NURBS,NURBS,CATMULL_ROM,
                                  CATMULL_ROM,CATMULL_ROM,POLY,POLY,POLY];
        curves.update_curve_types();
        assert_eq!(curves.type_counts[CATMULL_ROM as usize], 3);
        assert_eq!(curves.type_counts[POLY as usize], 3);
        assert_eq!(curves.type_counts[BEZIER as usize], 1);
        assert_eq!(curves.type_counts[NURBS as usize], 3);
    }
    #[test]
    fn cyclic_offsets() {
        let mut curves = create_basic_curves(100,10);
        assert!(!curves.has_cyclic_curve());
        curves.cyclic = vec![true;10];
        assert!(curves.has_cyclic_curve());
        curves.cyclic = vec![false;10];
        assert!(!curves.has_cyclic_curve());
        curves.cyclic = vec![false,true,false,true,false,false,false,false,true,false];
        assert!(curves.has_cyclic_curve());
    }
    #[test]
    fn invalid_resolution() {
        let mut curves = create_basic_curves(40,4);
        curves.curve_types = vec![BEZIER,NURBS,CATMULL_ROM,POLY];
        curves.update_curve_types();
        curves.resolution = vec![0;4];
        assert_eq!(curves.evaluated_points_by_curve(), vec![0,10,20,30,40]);
    }
    #[test]
    fn aligned_handle_with_coincident_vector_handle() {
        let types_left = [HANDLE_FREE, HANDLE_VECTOR, HANDLE_FREE];
        let types_right = [HANDLE_FREE, HANDLE_ALIGN, HANDLE_FREE];
        let positions = [Vec3::default(), Vec3::default(), Vec3::new(1.0,0.0,0.0)];
        let mut handles_left = positions;
        let mut handles_right = positions;
        handles_right[1] = Vec3::new(0.0,1.0,0.0);
        calculate_auto_handles(false,&types_left,&types_right,&positions,
                               &mut handles_left,&mut handles_right);
        near(handles_right[1], [0.0,1.0,0.0]);
    }
    #[test]
    fn catmull_rom_evaluation() {
        let mut curves = CurvesGeometry::new(4,1);
        curves.fill_curve_types(CATMULL_ROM);
        curves.resolution[0]=12; curves.offsets[1]=4;
        curves.positions = vec![Vec3::new(1.,1.,0.),Vec3::new(0.,1.,0.),
                                Vec3::new(0.,0.,0.),Vec3::new(-1.,0.,0.)];
        let eval = curves.evaluated_positions();
        assert_eq!(eval.len(), 37);
        near(eval[0],[1.,1.,0.]); near(eval[1],[0.948495,1.00318,0.]);
        near(eval[6],[0.5,1.0625,0.]); near(eval[12],[0.,1.,0.]);
        near(eval[18],[0.,0.5,0.]); near(eval[24],[0.,0.,0.]);
        near(eval[36],[-1.,0.,0.]);
        // Cyclic variant.
        curves.positions = vec![Vec3::new(1.,0.,0.),Vec3::new(1.,1.,0.),
                                Vec3::new(0.,1.,0.),Vec3::new(0.,0.,0.)];
        curves.cyclic[0]=true;
        let eval = curves.evaluated_positions();
        assert_eq!(eval.len(), 48);
        near(eval[1],[1.03819,0.0515046,0.]);
        near(eval[6],[1.125,0.5,0.]);
        // Upstream result_2: index 24 is control point {0,1,0};
        // {-0.125,0.5,0} is the segment midpoint at index 30.
        near(eval[24],[0.,1.,0.]);
        near(eval[30],[-0.125,0.5,0.]);
    }
    #[test]
    fn catmull_rom_two_point_cyclic() {
        let mut curves = CurvesGeometry::new(2,1);
        curves.fill_curve_types(CATMULL_ROM);
        curves.resolution[0]=12; curves.offsets[1]=2; curves.cyclic[0]=true;
        assert_eq!(curves.evaluated_points_num(), 24);
    }
    #[test]
    fn bezier_position_evaluation() {
        let mut curves = CurvesGeometry::new(2,1);
        curves.fill_curve_types(BEZIER);
        curves.resolution[0]=12; curves.offsets[1]=2;
        curves.positions[0]=Vec3::new(-1.,0.,0.);
        curves.positions[1]=Vec3::new(1.,0.,0.);
        curves.handle_right[0]=Vec3::new(-0.5,0.5,0.);
        curves.handle_left[1]=Vec3::default();
        curves.handle_left[0]=Vec3::new(100.,100.,100.); // dangling, unused
        curves.handle_right[1]=Vec3::new(100.,100.,100.);
        let eval = curves.evaluated_positions();
        assert_eq!(eval.len(), 13);
        near(eval[1],[-0.874711,0.105035,0.]);
        near(eval[6],[-0.1875,0.1875,0.]);
        near(eval[12],[1.,0.,0.]);
        // Two curves after resize, resolution 9.
        curves.resize(4,2);
        curves.fill_curve_types(BEZIER);
        curves.resolution=vec![9,9]; curves.offsets=vec![0,2,4];
        curves.positions[2]=Vec3::new(-1.,1.,0.);
        curves.positions[3]=Vec3::new(1.,1.,0.);
        curves.handle_right[2]=Vec3::new(-0.5,1.5,0.);
        curves.handle_left[3]=Vec3::new(0.,1.,0.);
        let eval = curves.evaluated_positions();
        assert_eq!(eval.len(), 20);
        near(eval[10],[-1.,1.,0.]); near(eval[19],[1.,1.,0.]);
    }
    #[test]
    fn bezier_generic_evaluation() {
        let mut curves = CurvesGeometry::new(3,1);
        curves.fill_curve_types(BEZIER);
        curves.resolution[0]=8; curves.offsets[1]=3;
        curves.positions=vec![Vec3::new(-1.,0.,0.),Vec3::new(1.,0.,0.),Vec3::new(2.,1.,0.)];
        curves.handle_right[0]=Vec3::new(-1.,1.,0.);
        curves.handle_left[1]=Vec3::default();
        curves.handle_right[1]=Vec3::new(2.,0.,0.);
        curves.handle_left[2]=Vec3::new(1.,1.,0.);
        let eval=curves.evaluated_positions();
        assert_eq!(eval.len(),17);
        near(eval[4],[-0.375,0.375,0.]);
        near(eval[12],[1.5,0.5,0.]);
        let radii=curves.interpolate_to_evaluated(&[0.0,1.0,2.0]);
        assert_eq!(radii.len(),17);
        for (i,r) in radii.iter().enumerate() {
            assert!((r - i as f32*0.125).abs()<1e-6);
        }
    }
    #[test]
    fn nurbs_evaluation() {
        let mut curves = create_single_nurbs(4);
        curves.positions=vec![Vec3::new(1.,1.,0.),Vec3::new(0.,1.,0.),
                              Vec3::new(0.,0.,0.),Vec3::new(-1.,0.,0.)];
        let eval=curves.evaluated_positions();
        assert_eq!(eval.len(),11);
        near(eval[0],[0.166667,0.833333,0.]);
        near(eval[5],[0.,0.5,0.]);
        near(eval[10],[-0.166667,0.166667,0.]);
        curves.cyclic[0]=true;
        let eval=curves.evaluated_positions();
        assert_eq!(eval.len(),40);
        near(eval[0],[0.166667,0.833333,0.]);
        near(eval[20],[-0.5,0.166667,0.]);
        // Weighted cyclic.
        curves.positions=vec![Vec3::new(1.,0.,0.),Vec3::new(1.,1.,0.),
                              Vec3::new(0.,1.,0.),Vec3::new(0.,0.,0.)];
        curves.nurbs_weight=vec![4.0,1.0,1.0,1.0];
        let eval=curves.evaluated_positions();
        assert_eq!(eval.len(),40);
        near(eval[10],[0.166667,0.833333,0.]);
        near(eval[20],[0.444444,0.111111,0.]);
    }
    #[test]
    fn nurbs_evaluate_zero_order() {
        for mode in [KNOT_ENDPOINT_BEZIER, KNOT_ENDPOINT] {
            let mut curves=create_single_nurbs(4);
            curves.knots_mode[0]=mode;
            curves.positions=vec![Vec3::new(2.33,1.45,-0.4),Vec3::new(0.03,0.78,-0.3),
                                  Vec3::new(0.,-0.29,-0.2),Vec3::new(-5.12,0.,-0.1)];
            for order in -1..2 {
                curves.nurbs_order[0]=order;
                assert_eq!(curves.evaluated_positions(), curves.positions);
            }
        }
    }
    #[test]
    fn basis_cache_bezier_segment_deg2() {
        let knots=[0.0,0.0,0.0,1.0,1.0,1.0];
        assert_eq!(nurbs_evaluated_num(3,3,false,3,KNOT_CUSTOM,Some(&knots)),4);
        let weights=calculate_basis_cache(3,3,3,false,KNOT_CUSTOM,&knots);
        let mut expected=Vec::new();
        for s in 0..4 {
            let u=s as f32/3.0; let nu=1.0-u;
            expected.extend_from_slice(&[nu*nu,2.0*u*nu,u*u]);
        }
        assert_eq!(weights.len(),expected.len());
        for (a,b) in weights.iter().zip(&expected){ assert!((a-b).abs()<1e-6); }
    }
    #[test]
    fn basis_cache_non_uniform_deg2() {
        let knots=[0.0,0.0,0.0,1.0,2.0,3.0,4.0,4.0,5.0,5.0,5.0];
        assert_eq!(nurbs_evaluated_num(8,3,false,3,KNOT_CUSTOM,Some(&knots)),16);
        let weights=calculate_basis_cache(8,3,3,false,KNOT_CUSTOM,&knots);
        assert_eq!(weights.len(),48);
        // Weights partition unity per evaluated point.
        for chunk in weights.chunks(3){
            assert!((chunk.iter().sum::<f32>()-1.0).abs()<1e-5);
        }
        // Last point is the final control point.
        assert!((weights[47]-1.0).abs()<1e-6);
    }
    #[test]
    fn knot_vector_uniform() {
        let knots=calculate_knots(7,KNOT_NORMAL,5,false);
        assert_eq!(calculate_multiplicity_sequence(&knots),vec![1;12]);
    }
    #[test]
    fn knot_vector_uniform_clamped() {
        let knots=calculate_knots(7,KNOT_ENDPOINT,3,false);
        assert_eq!(calculate_multiplicity_sequence(&knots),vec![3,1,1,1,1,3]);
    }
    #[test]
    fn knot_vector_bezier_clamped() {
        let cases: &[(usize,i8,&[i32])] = &[
            (3,3,&[3,3]), (5,5,&[5,5]), (9,3,&[3,2,2,2,3]),
            (8,3,&[3,2,2,4]), (13,5,&[5,4,4,5]),
            (12,5,&[5,4,8]), (11,5,&[5,4,7]), (10,5,&[5,4,6]), (9,5,&[5,4,5]),
        ];
        for (points,order,expected) in cases {
            let knots=calculate_knots(*points,KNOT_ENDPOINT_BEZIER,*order,false);
            assert_eq!(calculate_multiplicity_sequence(&knots),*expected,
                       "points={points} order={order}");
        }
    }
    #[test]
    fn knot_vector_bezier() {
        let knots=calculate_knots(4,KNOT_BEZIER,4,false);
        assert_eq!(calculate_multiplicity_sequence(&knots),vec![2,3,3]);
        let cases: &[(usize,i8,&[i32])] = &[
            (8,3,&[2,2,2,2,2,1]), (7,3,&[2,2,2,2,2]), (6,3,&[2,2,2,2,1]),
            (5,3,&[2,2,2,2]), (14,5,&[2,4,4,4,4,1]), (13,5,&[2,4,4,4,4]),
            (12,5,&[2,4,4,4,3]), (11,5,&[2,4,4,4,2]), (10,5,&[2,4,4,4,1]),
            (9,5,&[2,4,4,4]),
        ];
        for (points,order,expected) in cases {
            let knots=calculate_knots(*points,KNOT_BEZIER,*order,false);
            assert_eq!(calculate_multiplicity_sequence(&knots),*expected,
                       "points={points} order={order}");
        }
    }
}
