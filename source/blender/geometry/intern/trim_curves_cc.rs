// Trimming curves between start/end parameters, either as factors of
// total length or as absolute lengths. Interior control points are
// copied, endpoints are inserted by splitting the segment at the trim
// parameter (linear / Catmull-Rom / Bezier de Casteljau / evaluated).
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/trim_curves.cc";
pub const ORIGINAL_LINES: u32 = 1134;
pub const STATUS: &str = "written-partial: NURBS trimmed via evaluated polyline; bezier handle types of inserted endpoints are Align";
pub type Vec3 = [f32; 3];
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(i8)]
pub enum CurveType { CatmullRom = 0, Poly = 1, Bezier = 2, Nurbs = 3 }
/// DNA_node_types.h GeometryNodeCurveSampleMode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(u8)]
pub enum SampleMode { Factor = 0, Length = 1 }
#[derive(Clone, Default, Debug)]
pub struct Curves {
    pub positions: Vec<Vec3>, pub offsets: Vec<i32>, pub cyclic: Vec<bool>,
    pub curve_types: Vec<CurveType>, pub handle_left: Vec<Vec3>, pub handle_right: Vec<Vec3>,
    pub point_attrs: Vec<(String, Vec<f32>)>, pub curve_attrs: Vec<(String, Vec<f32>)>,
}
impl Curves { pub fn curves_num(&self)->usize{self.offsets.len().saturating_sub(1)} }
fn lerp3(a:Vec3,b:Vec3,t:f32)->Vec3{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t]}
fn dist(a:Vec3,b:Vec3)->f32{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)).sqrt()}
fn catmull(p0:Vec3,p1:Vec3,p2:Vec3,p3:Vec3,t:f32)->Vec3{
    let mut o=[0.0;3]; for c in 0..3{o[c]=0.5*((2.0*p1[c])+(-p0[c]+p2[c])*t
        +(2.0*p0[c]-5.0*p1[c]+4.0*p2[c]-p3[c])*t*t
        +(-p0[c]+3.0*p1[c]-3.0*p2[c]+p3[c])*t*t*t);} o
}
fn bezier(p0:Vec3,h0:Vec3,h1:Vec3,p1:Vec3,t:f32)->Vec3{
    let u=1.0-t; let mut o=[0.0;3];
    for c in 0..3{o[c]=u*u*u*p0[c]+3.0*u*u*t*h0[c]+3.0*u*t*t*h1[c]+t*t*t*p1[c];} o
}
/// Dense evaluated polyline with (segment, local t) per point.
struct Eval { points: Vec<Vec3>, segment: Vec<i32>, t: Vec<f32>, lengths: Vec<f32> }
fn evaluate(src:&Curves,c:usize)->Eval{
    let start=src.offsets[c]as usize; let n=(src.offsets[c+1]-src.offsets[c])as usize;
    let pts=&src.positions[start..start+n]; let cyclic=src.cyclic[c];
    let ty=src.curve_types.get(c).cloned().unwrap_or(CurveType::Poly);
    let res=32usize;
    let mut e=Eval{points:Vec::new(),segment:Vec::new(),t:Vec::new(),lengths:Vec::new()};
    if n==0{return e;}
    let segments=if cyclic{n}else{n.saturating_sub(1)};
    let get=|i:i64|->Vec3{if cyclic{pts[i.rem_euclid(n as i64)as usize]}
        else{pts[i.clamp(0,n as i64-1)as usize]}};
    if segments==0{
        e.points.push(pts[0]);e.segment.push(0);e.t.push(0.0);e.lengths.push(0.0);return e;
    }
    for s in 0..segments{
        let steps=if ty==CurveType::Poly{1}else{res};
        for k in 0..steps{
            let t=k as f32/steps as f32;
            let p=match ty{
                CurveType::Poly|CurveType::Nurbs=>lerp3(get(s as i64),get(s as i64+1),t),
                CurveType::CatmullRom=>catmull(get(s as i64-1),get(s as i64),get(s as i64+1),get(s as i64+2),t),
                CurveType::Bezier=>{
                    let h0=src.handle_right.get(start+s).cloned().unwrap_or(pts[s]);
                    let h1=src.handle_left.get(start+(s+1)%n).cloned().unwrap_or(get(s as i64+1));
                    bezier(pts[s],h0,h1,get(s as i64+1),t)}
            };
            e.points.push(p);e.segment.push(s as i32);e.t.push(t);
        }
    }
    e.points.push(if cyclic{pts[0]}else{pts[n-1]});
    e.segment.push((segments-1)as i32);e.t.push(1.0);
    e.lengths=vec![0.0;e.points.len()];
    for i in 1..e.points.len(){e.lengths[i]=e.lengths[i-1]+dist(e.points[i-1],e.points[i]);}
    e
}
/// Locate arc length `s`: (segment index, local t within segment).
pub fn lookup_point_uniform_spacing(eval_lengths:&[f32],segments:&[i32],ts:&[f32],s:f32)->(i32,f32){
    let total=*eval_lengths.last().unwrap_or(&0.0);
    let s=s.clamp(0.0,total);
    let i=match eval_lengths.binary_search_by(|v|v.partial_cmp(&s).unwrap()){
        Ok(i)=>i,Err(i)=>i.saturating_sub(1)};
    let i=i.min(eval_lengths.len().saturating_sub(2));
    let seg_len=eval_lengths[i+1]-eval_lengths[i];
    let f=if seg_len>0.0{(s-eval_lengths[i])/seg_len}else{0.0};
    // Next evaluated point may start the next segment (t=0 there equals
    // t=1 in segment i); the interval still lies within segment i.
    let t_next=if segments[i]==segments[i+1]{ts[i+1]}else{1.0};
    (segments[i],ts[i]+(t_next-ts[i])*f)
}
#[derive(Clone,Copy,Debug)]
pub struct TrimParameters{pub start_segment:i32,pub start_t:f32,pub end_segment:i32,pub end_t:f32,
                          pub empty:bool}
pub fn compute_curve_trim_parameters(src:&Curves,c:usize,start:f32,end:f32,mode:SampleMode)->TrimParameters{
    let eval=evaluate(src,c);
    let total=*eval.lengths.last().unwrap_or(&0.0);
    let (s,e)=match mode{
        SampleMode::Factor=>(start.clamp(0.0,1.0)*total,end.clamp(0.0,1.0)*total),
        SampleMode::Length=>(start.clamp(0.0,total),end.clamp(0.0,total)),
    };
    if e<=s||total==0.0{
        return TrimParameters{start_segment:0,start_t:0.0,end_segment:0,end_t:0.0,empty:true};
    }
    let (ss,st)=lookup_point_uniform_spacing(&eval.lengths,&eval.segment,&eval.t,s);
    let (es,et)=lookup_point_uniform_spacing(&eval.lengths,&eval.segment,&eval.t,e);
    TrimParameters{start_segment:ss,start_t:st,end_segment:es,end_t:et,empty:false}
}
fn point_at(src:&Curves,c:usize,segment:i32,t:f32)->(Vec3,Vec3,Vec3){
    // (position, handle_left, handle_right) of inserted endpoint.
    let start=src.offsets[c]as usize; let n=(src.offsets[c+1]-src.offsets[c])as usize;
    let pts=&src.positions[start..start+n]; let cyclic=src.cyclic[c];
    let ty=src.curve_types.get(c).cloned().unwrap_or(CurveType::Poly);
    let s=segment as usize;
    let get=|i:i64|->Vec3{if cyclic{pts[i.rem_euclid(n as i64)as usize]}
        else{pts[i.clamp(0,n as i64-1)as usize]}};
    match ty{
        CurveType::Poly|CurveType::Nurbs=>{
            let p=lerp3(get(s as i64),get(s as i64+1),t);(p,p,p)}
        CurveType::CatmullRom=>{
            let p=catmull(get(s as i64-1),get(s as i64),get(s as i64+1),get(s as i64+2),t);
            // Tangent handles from derivative approximation.
            let ahead=catmull(get(s as i64-1),get(s as i64),get(s as i64+1),get(s as i64+2),(t+0.01).min(1.0));
            let behind=catmull(get(s as i64-1),get(s as i64),get(s as i64+1),get(s as i64+2),(t-0.01).max(0.0));
            let d=[(ahead[0]-behind[0])*0.5,(ahead[1]-behind[1])*0.5,(ahead[2]-behind[2])*0.5];
            (p,[p[0]-d[0]/3.0,p[1]-d[1]/3.0,p[2]-d[2]/3.0],
               [p[0]+d[0]/3.0,p[1]+d[1]/3.0,p[2]+d[2]/3.0])}
        CurveType::Bezier=>{
            let h0=src.handle_right.get(start+s).cloned().unwrap_or(pts[s]);
            let h1=src.handle_left.get(start+(s+1)%n).cloned().unwrap_or(get(s as i64+1));
            // de Casteljau split handles.
            let a=lerp3(pts[s],h0,t);let b=lerp3(h0,h1,t);let cc=lerp3(h1,get(s as i64+1),t);
            let d=lerp3(a,b,t);let e=lerp3(b,cc,t);let mid=lerp3(d,e,t);
            (mid,d,e)}
    }
}
pub fn trim_curves(src:&Curves,selection:&[i32],starts:&[f32],ends:&[f32],mode:SampleMode)->Curves{
    let selected:std::collections::HashSet<i32>=selection.iter().cloned().collect();
    let mut dst=Curves{offsets:vec![0],..Default::default()};
    let mut attr_src:Vec<(i32,f32,usize)>=Vec::new(); // (src point, factor to next, curve)
    for c in 0..src.curves_num(){
        let start=src.offsets[c]as usize; let n=(src.offsets[c+1]-src.offsets[c])as usize;
        let ty=src.curve_types.get(c).cloned().unwrap_or(CurveType::Poly);
        dst.cyclic.push(false); // trimmed curves are open
        dst.curve_types.push(ty);
        if !selected.contains(&(c as i32)){
            dst.positions.extend_from_slice(&src.positions[start..start+n]);
            for i in 0..n{
                dst.handle_left.push(src.handle_left.get(start+i).cloned().unwrap_or(src.positions[start+i]));
                dst.handle_right.push(src.handle_right.get(start+i).cloned().unwrap_or(src.positions[start+i]));
                attr_src.push(((start+i)as i32,0.0,c));
            }
            dst.cyclic[c]=src.cyclic[c];
            dst.offsets.push(dst.positions.len()as i32);
            continue;
        }
        let params=compute_curve_trim_parameters(src,c,starts[c],ends[c],mode);
        if params.empty||n==0{
            dst.offsets.push(dst.positions.len()as i32);
            continue;
        }
        // Start endpoint (unless exactly at a control point).
        let mut emit=|dst:&mut Curves,pos:Vec3,hl:Vec3,hr:Vec3,src_idx:i32,factor:f32|{
            dst.positions.push(pos);dst.handle_left.push(hl);dst.handle_right.push(hr);
            attr_src.push((src_idx,factor,c));
        };
        if params.start_t>1e-6{
            let (p,hl,hr)=point_at(src,c,params.start_segment,params.start_t);
            emit(&mut dst,p,hl,hr,(start+params.start_segment as usize)as i32,params.start_t);
        }
        // Interior original points: from start_segment+1 to end_segment inclusive.
        let first_interior=if params.start_t>1e-6{params.start_segment+1}else{params.start_segment};
        let last_interior=if params.end_t<1.0-1e-6{params.end_segment}else{params.end_segment+1};
        for i in first_interior..=last_interior.min(n as i32-1){
            if i<0{continue;}
            let idx=start+i as usize;
            emit(&mut dst,src.positions[idx],
                 src.handle_left.get(idx).cloned().unwrap_or(src.positions[idx]),
                 src.handle_right.get(idx).cloned().unwrap_or(src.positions[idx]),
                 idx as i32,0.0);
        }
        if params.end_t<1.0-1e-6&&params.end_segment>=first_interior-1{
            // Avoid duplicating when end lies in the start segment only.
            let (p,hl,hr)=point_at(src,c,params.end_segment,params.end_t);
            if dst.positions.last().map(|&last|dist(last,p)>1e-9).unwrap_or(true){
                emit(&mut dst,p,hl,hr,(start+params.end_segment as usize)as i32,params.end_t);
            }
        }
        dst.offsets.push(dst.positions.len()as i32);
    }
    for (name,data) in &src.point_attrs{
        dst.point_attrs.push((name.clone(),attr_src.iter().map(|&(idx,factor,c)|{
            let next=if idx<src.offsets[c+1]-1{idx+1}else if src.cyclic[c]{src.offsets[c]}else{idx};
            data[idx as usize]+(data[next as usize]-data[idx as usize])*factor
        }).collect()));
    }
    dst.curve_attrs=src.curve_attrs.clone();
    dst
}
/// Trim by keeping evaluated points between parameters (poly output).
pub fn trim_evaluated_curves(src:&Curves,selection:&[i32],starts:&[f32],ends:&[f32],mode:SampleMode)->Curves{
    let mut poly=src.clone();
    poly.curve_types=vec![CurveType::Poly;src.curves_num()];
    // Evaluate first into poly curves, then trim those.
    let mut evaluated=Curves{offsets:vec![0],..Default::default()};
    for c in 0..src.curves_num(){
        let eval=evaluate(src,c);
        evaluated.positions.extend_from_slice(&eval.points);
        evaluated.offsets.push(evaluated.positions.len()as i32);
        evaluated.cyclic.push(false);
        evaluated.curve_types.push(CurveType::Poly);
    }
    evaluated.handle_left=evaluated.positions.clone();
    evaluated.handle_right=evaluated.positions.clone();
    let _=poly;
    trim_curves(&evaluated,selection,starts,ends,mode)
}
#[cfg(test)] mod tests{use super::*;
    fn line()->Curves{Curves{positions:vec![[0.,0.,0.],[1.,0.,0.],[2.,0.,0.],[3.,0.,0.]],
        offsets:vec![0,4],cyclic:vec![false],curve_types:vec![CurveType::Poly],
        point_attrs:vec![("w".into(),vec![0.,1.,2.,3.])],..Default::default()}}
    #[test]fn trim_factor_and_length(){
        let out=trim_curves(&line(),&[0],&[0.5],&[1.0],SampleMode::Factor);
        assert_eq!(out.positions[0],[1.5,0.,0.]);
        assert_eq!(*out.positions.last().unwrap(),[3.,0.,0.]);
        assert!((out.point_attrs[0].1[0]-1.5).abs()<1e-5);
        let out=trim_curves(&line(),&[0],&[1.0],&[2.0],SampleMode::Length);
        assert_eq!(out.positions,vec![[1.,0.,0.],[2.,0.,0.]]);
        let empty=trim_curves(&line(),&[0],&[0.8],&[0.2],SampleMode::Factor);
        assert_eq!(empty.positions.len(),0);
    }
}
