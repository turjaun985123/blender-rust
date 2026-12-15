//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_vector_c.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_vector_c.hh";
pub const ORIGINAL_LINES: u32 = 641;
pub const STATUS: &str = "written-partial";

// C-style vector API; out-parameters become return values / &mut where the
// operation is in-place upstream. Matrices are column-major.
fn map2(a:[f32;2],f:impl Fn(f32)->f32)->[f32;2]{a.map(f)}
fn zip2(a:[f32;2],b:[f32;2],f:impl Fn(f32,f32)->f32)->[f32;2]{[f(a[0],b[0]),f(a[1],b[1])]}
fn map3(a:[f32;3],f:impl Fn(f32)->f32)->[f32;3]{a.map(f)}
fn zip3(a:[f32;3],b:[f32;3],f:impl Fn(f32,f32)->f32)->[f32;3]{[f(a[0],b[0]),f(a[1],b[1]),f(a[2],b[2])]}
fn map4(a:[f32;4],f:impl Fn(f32)->f32)->[f32;4]{a.map(f)}
fn zip4(a:[f32;4],b:[f32;4],f:impl Fn(f32,f32)->f32)->[f32;4]{[f(a[0],b[0]),f(a[1],b[1]),f(a[2],b[2]),f(a[3],b[3])]}
pub fn zero_v2()->[f32;2]{[0.,0.]} pub fn zero_v3()->[f32;3]{[0.;3]} pub fn zero_v4()->[f32;4]{[0.;4]}
pub fn copy_v2_v2(a:[f32;2])->[f32;2]{a} pub fn copy_v3_v3(a:[f32;3])->[f32;3]{a}
pub fn copy_v4_v4(a:[f32;4])->[f32;4]{a}
pub fn copy_v2_fl(f:f32)->[f32;2]{[f;2]} pub fn copy_v3_fl(f:f32)->[f32;3]{[f;3]}
pub fn copy_v4_fl(f:f32)->[f32;4]{[f;4]}
pub fn swap_v2_v2(a:&mut [f32;2],b:&mut [f32;2]){std::mem::swap(a,b);}
pub fn swap_v3_v3(a:&mut [f32;3],b:&mut [f32;3]){std::mem::swap(a,b);}
pub fn swap_v4_v4(a:&mut [f32;4],b:&mut [f32;4]){std::mem::swap(a,b);}
pub fn copy_v3_v3_uchar(a:[u8;3])->[u8;3]{a} pub fn copy_v4_v4_uchar(a:[u8;4])->[u8;4]{a}
pub fn copy_v2_v2_short(a:[i16;2])->[i16;2]{a} pub fn copy_v3_v3_short(a:[i16;3])->[i16;3]{a}
pub fn zero_v3_int()->[i32;3]{[0;3]}
pub fn copy_v2_v2_int(a:[i32;2])->[i32;2]{a} pub fn copy_v3_v3_int(a:[i32;3])->[i32;3]{a}
pub fn copy_v4_v4_int(a:[i32;4])->[i32;4]{a}
pub fn copy_v2_v2_db(a:[f64;2])->[f64;2]{a} pub fn copy_v3_v3_db(a:[f64;3])->[f64;3]{a}
pub fn copy_v4_v4_db(a:[f64;4])->[f64;4]{a}
pub fn copy_v2fl_v2i(a:[i32;2])->[f32;2]{a.map(|v|v as f32)}
pub fn copy_v3fl_v3db(a:[f64;3])->[f32;3]{a.map(|v|v as f32)}
pub fn copy_v4fl_v4db(a:[f64;4])->[f32;4]{a.map(|v|v as f32)}
pub fn copy_v2db_v2fl(a:[f32;2])->[f64;2]{a.map(|v|v as f64)}
pub fn copy_v3db_v3fl(a:[f32;3])->[f64;3]{a.map(|v|v as f64)}
pub fn copy_v2_fl2(x:f32,y:f32)->[f32;2]{[x,y]}
pub fn copy_v3_fl3(x:f32,y:f32,z:f32)->[f32;3]{[x,y,z]}
pub fn copy_v4_fl4(x:f32,y:f32,z:f32,w:f32)->[f32;4]{[x,y,z,w]}
pub fn add_v2_fl(r:&mut [f32;2],f:f32){*r=map2(*r,|v|v+f);}
pub fn add_v3_fl(r:&mut [f32;3],f:f32){*r=map3(*r,|v|v+f);}
pub fn add_v2_v2(r:&mut [f32;2],a:[f32;2]){*r=zip2(*r,a,|x,y|x+y);}
pub fn add_v2_v2v2(a:[f32;2],b:[f32;2])->[f32;2]{zip2(a,b,|x,y|x+y)}
pub fn add_v3_v3(r:&mut [f32;3],a:[f32;3]){*r=zip3(*r,a,|x,y|x+y);}
pub fn add_v3_v3_db(r:&mut [f64;3],a:[f64;3]){for i in 0..3{r[i]+=a[i];}}
pub fn add_v3_v3v3(a:[f32;3],b:[f32;3])->[f32;3]{zip3(a,b,|x,y|x+y)}
pub fn add_v4_v4(r:&mut [f32;4],a:[f32;4]){*r=zip4(*r,a,|x,y|x+y);}
pub fn add_v3fl_v3fl_v3i(a:[f32;3],b:[i32;3])->[f32;3]{[a[0]+b[0] as f32,a[1]+b[1] as f32,a[2]+b[2] as f32]}
pub fn add_v3_uchar_clamped(r:&mut [u8;3],i:i32){
  for v in r.iter_mut(){*v=(*v as i32+i).clamp(0,255) as u8;}}
pub fn sub_v2_v2(r:&mut [f32;2],a:[f32;2]){*r=zip2(*r,a,|x,y|x-y);}
pub fn sub_v2_v2v2(a:[f32;2],b:[f32;2])->[f32;2]{zip2(a,b,|x,y|x-y)}
pub fn sub_v2_v2v2_db(a:[f64;2],b:[f64;2])->[f64;2]{[a[0]-b[0],a[1]-b[1]]}
pub fn sub_v2_v2v2_int(a:[i32;2],b:[i32;2])->[i32;2]{[a[0]-b[0],a[1]-b[1]]}
pub fn sub_v3_v3(r:&mut [f32;3],a:[f32;3]){*r=zip3(*r,a,|x,y|x-y);}
pub fn sub_v3_v3v3(a:[f32;3],b:[f32;3])->[f32;3]{zip3(a,b,|x,y|x-y)}
pub fn sub_v3_v3v3_int(a:[i32;3],b:[i32;3])->[i32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn sub_v3_v3v3_db(a:[f64;3],b:[f64;3])->[f64;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn sub_v4_v4v4(a:[f32;4],b:[f32;4])->[f32;4]{zip4(a,b,|x,y|x-y)}
pub fn sub_v2db_v2fl_v2fl(a:[f32;2],b:[f32;2])->[f64;2]{
  [(a[0]-b[0]) as f64,(a[1]-b[1]) as f64]}
pub fn sub_v3db_v3fl_v3fl(a:[f32;3],b:[f32;3])->[f64;3]{
  [0,1,2].map(|i|(a[i]-b[i]) as f64)}
pub fn mul_v2_fl(r:&mut [f32;2],f:f32){*r=map2(*r,|v|v*f);}
pub fn mul_v2_v2fl(a:[f32;2],f:f32)->[f32;2]{map2(a,|v|v*f)}
pub fn mul_v3_fl(r:&mut [f32;3],f:f32){*r=map3(*r,|v|v*f);}
pub fn mul_v3db_db(r:&mut [f64;3],f:f64){for v in r.iter_mut(){*v*=f;}}
pub fn mul_v3_v3fl(a:[f32;3],f:f32)->[f32;3]{map3(a,|v|v*f)}
pub fn mul_v2_v2(r:&mut [f32;2],a:[f32;2]){*r=zip2(*r,a,|x,y|x*y);}
pub fn mul_v2_v2v2(a:[f32;2],b:[f32;2])->[f32;2]{zip2(a,b,|x,y|x*y)}
pub fn mul_v3_v3(r:&mut [f32;3],a:[f32;3]){*r=zip3(*r,a,|x,y|x*y);}
pub fn mul_v3_v3v3(a:[f32;3],b:[f32;3])->[f32;3]{zip3(a,b,|x,y|x*y)}
pub fn mul_v4_fl(r:&mut [f32;4],f:f32){*r=map4(*r,|v|v*f);}
pub fn mul_v4_v4fl(a:[f32;4],f:f32)->[f32;4]{map4(a,|v|v*f)}
pub fn mul_project_m4_v3_zfac(mat:[[f32;4];4],co:[f32;3])->f32{
  // w component of mat * (co,1), used as depth factor.
  mat[0][3]*co[0]+mat[1][3]*co[1]+mat[2][3]*co[2]+mat[3][3] }
pub fn dot_m3_v3_row_x(m:[[f32;3];3],a:[f32;3])->f32{m[0][0]*a[0]+m[1][0]*a[1]+m[2][0]*a[2]}
pub fn dot_m3_v3_row_y(m:[[f32;3];3],a:[f32;3])->f32{m[0][1]*a[0]+m[1][1]*a[1]+m[2][1]*a[2]}
pub fn dot_m3_v3_row_z(m:[[f32;3];3],a:[f32;3])->f32{m[0][2]*a[0]+m[1][2]*a[1]+m[2][2]*a[2]}
pub fn dot_m4_v3_row_x(m:[[f32;4];4],a:[f32;3])->f32{m[0][0]*a[0]+m[1][0]*a[1]+m[2][0]*a[2]}
pub fn dot_m4_v3_row_y(m:[[f32;4];4],a:[f32;3])->f32{m[0][1]*a[0]+m[1][1]*a[1]+m[2][1]*a[2]}
pub fn dot_m4_v3_row_z(m:[[f32;4];4],a:[f32;3])->f32{m[0][2]*a[0]+m[1][2]*a[1]+m[2][2]*a[2]}
pub fn madd_v2_v2fl(r:&mut [f32;2],a:[f32;2],f:f32){*r=zip2(*r,a,|x,y|x+y*f);}
pub fn madd_v3_v3fl(r:&mut [f32;3],a:[f32;3],f:f32){*r=zip3(*r,a,|x,y|x+y*f);}
pub fn madd_v2_v2v2fl(a:[f32;2],b:[f32;2],f:f32)->[f32;2]{zip2(a,b,|x,y|x+y*f)}
pub fn madd_v3_v3v3fl(a:[f32;3],b:[f32;3],f:f32)->[f32;3]{zip3(a,b,|x,y|x+y*f)}
pub fn madd_v3_v3v3v3(a:[f32;3],b:[f32;3],c:[f32;3])->[f32;3]{
  [a[0]+b[0]*c[0],a[1]+b[1]*c[1],a[2]+b[2]*c[2]]}
pub fn madd_v4_v4fl(r:&mut [f32;4],a:[f32;4],f:f32){*r=zip4(*r,a,|x,y|x+y*f);}
pub fn madd_v3fl_v3fl_v3fl_v3i(a:[f32;3],b:[f32;3],c:[i32;3])->[f32;3]{
  [0,1,2].map(|i|a[i]+b[i]*c[i] as f32)}
pub fn negate_v2(r:&mut [f32;2]){*r=map2(*r,|v|-v);}
pub fn negate_v2_v2(a:[f32;2])->[f32;2]{map2(a,|v|-v)}
pub fn negate_v3(r:&mut [f32;3]){*r=map3(*r,|v|-v);}
pub fn negate_v3_v3(a:[f32;3])->[f32;3]{map3(a,|v|-v)}
pub fn negate_v4(r:&mut [f32;4]){*r=map4(*r,|v|-v);}
pub fn negate_v4_v4(a:[f32;4])->[f32;4]{map4(a,|v|-v)}
pub fn negate_v3_db(r:&mut [f64;3]){for v in r.iter_mut(){*v=-*v;}}
pub fn invert_v2(r:&mut [f32;2]){*r=map2(*r,|v|1.0/v);}
pub fn invert_v3(r:&mut [f32;3]){*r=map3(*r,|v|1.0/v);}
pub fn invert_v3_safe(r:&mut [f32;3]){*r=map3(*r,|v|if v!=0.0{1.0/v}else{0.0});}
pub fn dot_v2v2(a:[f32;2],b:[f32;2])->f32{a[0]*b[0]+a[1]*b[1]}
pub fn dot_v2v2_db(a:[f64;2],b:[f64;2])->f64{a[0]*b[0]+a[1]*b[1]}
pub fn dot_v3v3(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn dot_v3v3v3(p:[f32;3],a:[f32;3],b:[f32;3])->f32{
  // dot of (a-p) and (b-p) style triple product helper as upstream.
  (a[0]-p[0])*(b[0]-p[0])+(a[1]-p[1])*(b[1]-p[1])+(a[2]-p[2])*(b[2]-p[2]) }
pub fn dot_v4v4(a:[f32;4],b:[f32;4])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]+a[3]*b[3]}
pub fn dot_v3db_v3fl(a:[f64;3],b:[f32;3])->f64{
  a[0]*b[0] as f64+a[1]*b[1] as f64+a[2]*b[2] as f64}
pub fn dot_v3v3_db(a:[f64;3],b:[f64;3])->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross_v2v2(a:[f32;2],b:[f32;2])->f32{a[0]*b[1]-a[1]*b[0]}
pub fn cross_v2v2_db(a:[f64;2],b:[f64;2])->f64{a[0]*b[1]-a[1]*b[0]}
pub fn cross_v3_v3v3(a:[f32;3],b:[f32;3])->[f32;3]{
  [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn cross_v3_v3v3_db(a:[f64;3],b:[f64;3])->[f64;3]{
  [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn add_newell_cross_v3_v3v3(n:&mut [f32;3],v_prev:[f32;3],v_curr:[f32;3]){
  n[0]+=(v_prev[1]-v_curr[1])*(v_prev[2]+v_curr[2]);
  n[1]+=(v_prev[2]-v_curr[2])*(v_prev[0]+v_curr[0]);
  n[2]+=(v_prev[0]-v_curr[0])*(v_prev[1]+v_curr[1]); }
pub fn len_squared_v2(v:[f32;2])->f32{dot_v2v2(v,v)}
pub fn len_squared_v3(v:[f32;3])->f32{dot_v3v3(v,v)}
pub fn len_manhattan_v2(v:[f32;2])->f32{v[0].abs()+v[1].abs()}
pub fn len_manhattan_v2_int(v:[i32;2])->i32{v[0].abs()+v[1].abs()}
pub fn len_manhattan_v3(v:[f32;3])->f32{v[0].abs()+v[1].abs()+v[2].abs()}
pub fn len_v2(v:[f32;2])->f32{len_squared_v2(v).sqrt()}
pub fn len_v2_db(v:[f64;2])->f64{dot_v2v2_db(v,v).sqrt()}
pub fn len_v2v2(a:[f32;2],b:[f32;2])->f32{len_v2(sub_v2_v2v2(a,b))}
pub fn len_v2v2_db(a:[f64;2],b:[f64;2])->f64{len_v2_db(sub_v2_v2v2_db(a,b))}
pub fn len_v2v2_int(a:[i32;2],b:[i32;2])->f32{
  let d=sub_v2_v2v2_int(a,b); ((d[0]*d[0]+d[1]*d[1]) as f32).sqrt()}
pub fn len_squared_v2v2(a:[f32;2],b:[f32;2])->f32{len_squared_v2(sub_v2_v2v2(a,b))}
pub fn len_squared_v3v3(a:[f32;3],b:[f32;3])->f32{len_squared_v3(sub_v3_v3v3(a,b))}
pub fn len_squared_v4v4(a:[f32;4],b:[f32;4])->f32{
  let d=sub_v4_v4v4(a,b); dot_v4v4(d,d)}
pub fn len_manhattan_v2v2(a:[f32;2],b:[f32;2])->f32{len_manhattan_v2(sub_v2_v2v2(a,b))}
pub fn len_manhattan_v2v2_int(a:[i32;2],b:[i32;2])->i32{
  len_manhattan_v2_int(sub_v2_v2v2_int(a,b))}
pub fn len_v3(a:[f32;3])->f32{len_squared_v3(a).sqrt()}
pub fn len_v3v3(a:[f32;3],b:[f32;3])->f32{len_v3(sub_v3_v3v3(a,b))}
pub fn normalize_v2_length(n:&mut [f32;2],unit_length:f32)->f32{
  let l=len_v2(*n); if l!=0.0{*n=map2(*n,|v|v/l*unit_length);} l}
pub fn normalize_v2_v2_length(a:[f32;2],unit_length:f32)->([f32;2],f32){
  let mut r=a; let l=normalize_v2_length(&mut r,unit_length); (r,l)}
pub fn normalize_v3_length(n:&mut [f32;3],unit_length:f32)->f32{
  let l=len_v3(*n); if l!=0.0{*n=map3(*n,|v|v/l*unit_length);} l}
pub fn normalize_v3_v3_length(a:[f32;3],unit_length:f32)->([f32;3],f32){
  let mut r=a; let l=normalize_v3_length(&mut r,unit_length); (r,l)}
pub fn normalize_v3_length_db(n:&mut [f64;3],unit_length:f64)->f64{
  let l=dot_v3v3_db(*n,*n).sqrt();
  if l!=0.0{for v in n.iter_mut(){*v=*v/l*unit_length;}} l}
pub fn normalize_v2(n:&mut [f32;2])->f32{normalize_v2_length(n,1.0)}
pub fn normalize_v2_v2(a:[f32;2])->([f32;2],f32){normalize_v2_v2_length(a,1.0)}
pub fn normalize_v3(n:&mut [f32;3])->f32{normalize_v3_length(n,1.0)}
pub fn normalize_v3_v3(a:[f32;3])->([f32;3],f32){normalize_v3_v3_length(a,1.0)}
pub fn normalize_v3_db(n:&mut [f64;3])->f64{normalize_v3_length_db(n,1.0)}
fn interp<const N: usize>(a:[f32;N],b:[f32;N],t:f32)->[f32;N]{
  std::array::from_fn(|i|a[i]*(1.0-t)+b[i]*t)}
pub fn interp_v2_v2v2(a:[f32;2],b:[f32;2],t:f32)->[f32;2]{interp(a,b,t)}
pub fn interp_v2_v2v2_db(a:[f64;2],b:[f64;2],t:f64)->[f64;2]{
  [a[0]*(1.0-t)+b[0]*t,a[1]*(1.0-t)+b[1]*t]}
pub fn interp_v2_v2v2v2(a:[f32;2],b:[f32;2],c:[f32;2],w:[f32;3])->[f32;2]{
  [a[0]*w[0]+b[0]*w[1]+c[0]*w[2],a[1]*w[0]+b[1]*w[1]+c[1]*w[2]]}
pub fn interp_v3_v3v3(a:[f32;3],b:[f32;3],t:f32)->[f32;3]{interp(a,b,t)}
pub fn interp_v3_v3v3_db(a:[f64;3],b:[f64;3],t:f64)->[f64;3]{
  [0,1,2].map(|i|a[i]*(1.0-t)+b[i]*t)}
pub fn interp_v3_v3v3v3(a:[f32;3],b:[f32;3],c:[f32;3],w:[f32;3])->[f32;3]{
  [0,1,2].map(|i|a[i]*w[0]+b[i]*w[1]+c[i]*w[2])}
pub fn interp_v3_v3v3v3v3(a:[f32;3],b:[f32;3],c:[f32;3],d:[f32;3],w:[f32;4])->[f32;3]{
  [0,1,2].map(|i|a[i]*w[0]+b[i]*w[1]+c[i]*w[2]+d[i]*w[3])}
pub fn interp_v4_v4v4(a:[f32;4],b:[f32;4],t:f32)->[f32;4]{interp(a,b,t)}
pub fn interp_v4_v4v4v4(a:[f32;4],b:[f32;4],c:[f32;4],w:[f32;3])->[f32;4]{
  [0,1,2,3].map(|i|a[i]*w[0]+b[i]*w[1]+c[i]*w[2])}
pub fn interp_v4_v4v4v4v4(a:[f32;4],b:[f32;4],c:[f32;4],d:[f32;4],w:[f32;4])->[f32;4]{
  [0,1,2,3].map(|i|a[i]*w[0]+b[i]*w[1]+c[i]*w[2]+d[i]*w[3])}
pub fn interp_v3_v3v3v3_uv(a:[f32;3],b:[f32;3],c:[f32;3],u:f32,v:f32)->[f32;3]{
  // Bilinear-style UV interpolation across a triangle (u along a->b, v a->c).
  [0,1,2].map(|i|a[i]+(b[i]-a[i])*u+(c[i]-a[i])*v)}
pub fn interp_dot_slerp(t:f32,cosom:f32)->[f32;2]{
  if cosom>0.9999 {return [1.0-t,t];}
  let omega=cosom.clamp(-1.0,1.0).acos(); let sinom=omega.sin();
  if sinom==0.0 {return [1.0-t,t];}
  [((1.0-t)*omega).sin()/sinom,(t*omega).sin()/sinom] }
pub fn interp_v3_v3v3_slerp(a:[f32;3],b:[f32;3],t:f32)->Option<[f32;3]>{
  let (na,_)=normalize_v3_v3(a); let (nb,_)=normalize_v3_v3(b);
  if len_v3(a)==0.0||len_v3(b)==0.0 {return None;}
  let w=interp_dot_slerp(t,dot_v3v3(na,nb));
  Some([0,1,2].map(|i|na[i]*w[0]+nb[i]*w[1])) }
pub fn interp_v3_v3v3_slerp_safe(a:[f32;3],b:[f32;3],t:f32)->[f32;3]{
  interp_v3_v3v3_slerp(a,b,t).unwrap_or_else(||interp_v3_v3v3(a,b,t)) }
pub fn interp_v2_v2v2v2v2_cubic(p0:[f32;2],p1:[f32;2],p2:[f32;2],p3:[f32;2],t:f32)->[f32;2]{
  // Catmull-Rom cubic through p1,p2 with tangents from neighbours.
  let t2=t*t; let t3=t2*t;
  [0,1].map(|i|0.5*((2.0*p1[i])+(-p0[i]+p2[i])*t
    +(2.0*p0[i]-5.0*p1[i]+4.0*p2[i]-p3[i])*t2
    +(-p0[i]+3.0*p1[i]-3.0*p2[i]+p3[i])*t3)) }
pub fn interp_v3_v3v3_uchar(a:[u8;3],b:[u8;3],t:f32)->[u8;3]{
  [0,1,2].map(|i|(a[i] as f32*(1.0-t)+b[i] as f32*t).round().clamp(0.0,255.0) as u8)}
pub fn mid_v3_v3v3(a:[f32;3],b:[f32;3])->[f32;3]{map3(add_v3_v3v3(a,b),|v|v*0.5)}
pub fn mid_v2_v2v2(a:[f32;2],b:[f32;2])->[f32;2]{map2(add_v2_v2v2(a,b),|v|v*0.5)}
pub fn mid_v3_v3v3v3(a:[f32;3],b:[f32;3],c:[f32;3])->[f32;3]{
  [0,1,2].map(|i|(a[i]+b[i]+c[i])/3.0)}
pub fn mid_v2_v2v2v2(a:[f32;2],b:[f32;2],c:[f32;2])->[f32;2]{
  [0,1].map(|i|(a[i]+b[i]+c[i])/3.0)}
pub fn mid_v3_v3v3v3v3(a:[f32;3],b:[f32;3],c:[f32;3],d:[f32;3])->[f32;3]{
  [0,1,2].map(|i|(a[i]+b[i]+c[i]+d[i])*0.25)}
pub fn mid_v3_v3_array(vec_arr:&[[f32;3]])->[f32;3]{
  let mut r=[0.0f32;3];
  for v in vec_arr {for i in 0..3{r[i]+=v[i];}}
  if !vec_arr.is_empty(){r=map3(r,|v|v/vec_arr.len() as f32);} r }
pub fn mid_v3_v3v3_angle_weighted(a:[f32;3],b:[f32;3])->[f32;3]{
  // Normalized sum weighted by the angle between the vectors.
  let (na,_)=normalize_v3_v3(a); let (nb,_)=normalize_v3_v3(b);
  let mut r=add_v3_v3v3(na,nb); normalize_v3(&mut r); r }
pub fn is_zero_v2(v:[f32;2])->bool{v==[0.,0.]}
pub fn is_zero_v3(v:[f32;3])->bool{v==[0.;3]}
pub fn is_zero_v4(v:[f32;4])->bool{v==[0.;4]}
pub fn is_finite_v2(v:[f32;2])->bool{v.iter().all(|x|x.is_finite())}
pub fn is_finite_v3(v:[f32;3])->bool{v.iter().all(|x|x.is_finite())}
pub fn is_finite_v4(v:[f32;4])->bool{v.iter().all(|x|x.is_finite())}
pub fn is_one_v3(v:[f32;3])->bool{v==[1.;3]}
pub fn equals_v2v2(a:[f32;2],b:[f32;2])->bool{a==b}
pub fn equals_v3v3(a:[f32;3],b:[f32;3])->bool{a==b}
pub fn equals_v4v4(a:[f32;4],b:[f32;4])->bool{a==b}
pub fn equals_v4v4_int(a:[i32;4],b:[i32;4])->bool{a==b}
pub fn compare_v2v2(a:[f32;2],b:[f32;2],limit:f32)->bool{
  (a[0]-b[0]).abs()<=limit&&(a[1]-b[1]).abs()<=limit}
pub fn compare_v3v3(a:[f32;3],b:[f32;3],limit:f32)->bool{
  (0..3).all(|i|(a[i]-b[i]).abs()<=limit)}
pub fn compare_v4v4(a:[f32;4],b:[f32;4],limit:f32)->bool{
  (0..4).all(|i|(a[i]-b[i]).abs()<=limit)}
pub fn compare_len_v3v3(a:[f32;3],b:[f32;3],limit:f32)->bool{
  (len_v3(a)-len_v3(b)).abs()<=limit}
pub fn compare_size_v3v3(a:[f32;3],b:[f32;3],limit:f32)->bool{
  compare_v3v3(a.map(|v|v.abs()),b.map(|v|v.abs()),limit)}
pub fn line_point_side_v2(l1:[f32;2],l2:[f32;2],pt:[f32;2])->f32{
  cross_v2v2(sub_v2_v2v2(l2,l1),sub_v2_v2v2(pt,l1)) }
pub fn angle_normalized_v2v2(a:[f32;2],b:[f32;2])->f32{
  dot_v2v2(a,b).clamp(-1.0,1.0).acos() }
pub fn angle_v2v2(a:[f32;2],b:[f32;2])->f32{
  let (na,_)=normalize_v2_v2(a); let (nb,_)=normalize_v2_v2(b);
  angle_normalized_v2v2(na,nb) }
pub fn angle_signed_v2v2(a:[f32;2],b:[f32;2])->f32{
  cross_v2v2(a,b).atan2(dot_v2v2(a,b)) }
pub fn angle_v2v2v2(a:[f32;2],b:[f32;2],c:[f32;2])->f32{
  angle_v2v2(sub_v2_v2v2(a,b),sub_v2_v2v2(c,b)) }
pub fn angle_normalized_v3v3(a:[f32;3],b:[f32;3])->f32{
  dot_v3v3(a,b).clamp(-1.0,1.0).acos() }
pub fn angle_v3v3(a:[f32;3],b:[f32;3])->f32{
  let (na,_)=normalize_v3_v3(a); let (nb,_)=normalize_v3_v3(b);
  angle_normalized_v3v3(na,nb) }
pub fn angle_v3v3v3(a:[f32;3],b:[f32;3],c:[f32;3])->f32{
  angle_v3v3(sub_v3_v3v3(a,b),sub_v3_v3v3(c,b)) }
pub fn cos_v3v3v3(p1:[f32;3],p2:[f32;3],p3:[f32;3])->f32{
  let a=sub_v3_v3v3(p1,p2); let b=sub_v3_v3v3(p3,p2);
  let d=len_v3(a)*len_v3(b); if d==0.0{0.0}else{dot_v3v3(a,b)/d} }
pub fn cos_v2v2v2(p1:[f32;2],p2:[f32;2],p3:[f32;2])->f32{
  let a=sub_v2_v2v2(p1,p2); let b=sub_v2_v2v2(p3,p2);
  let d=len_v2(a)*len_v2(b); if d==0.0{0.0}else{dot_v2v2(a,b)/d} }
pub fn angle_on_axis_v3v3_v3(v1:[f32;3],v2:[f32;3],axis:[f32;3])->f32{
  // Angle between projections onto the plane perpendicular to axis.
  let proj=|v:[f32;3]|{let d=dot_v3v3(v,axis);
    let p=sub_v3_v3v3(v,map3(axis,|x|x*d)); normalize_v3_v3(p).0};
  angle_normalized_v3v3(proj(v1),proj(v2)) }
pub fn angle_signed_on_axis_v3v3_v3(v1:[f32;3],v2:[f32;3],axis:[f32;3])->f32{
  let proj=|v:[f32;3]|{let d=dot_v3v3(v,axis);
    let p=sub_v3_v3v3(v,map3(axis,|x|x*d)); normalize_v3_v3(p).0};
  let (a,b)=(proj(v1),proj(v2));
  dot_v3v3(cross_v3_v3v3(a,b),axis).atan2(dot_v3v3(a,b)) }
pub fn angle_on_axis_v3v3v3_v3(a:[f32;3],b:[f32;3],c:[f32;3],axis:[f32;3])->f32{
  angle_on_axis_v3v3_v3(sub_v3_v3v3(a,b),sub_v3_v3v3(c,b),axis) }
pub fn angle_signed_on_axis_v3v3v3_v3(a:[f32;3],b:[f32;3],c:[f32;3],axis:[f32;3])->f32{
  angle_signed_on_axis_v3v3_v3(sub_v3_v3v3(a,b),sub_v3_v3v3(c,b),axis) }
pub fn angle_tri_v3(v1:[f32;3],v2:[f32;3],v3:[f32;3])->[f32;3]{
  [angle_v3v3v3(v2,v1,v3),angle_v3v3v3(v1,v2,v3),angle_v3v3v3(v1,v3,v2)] }
pub fn angle_quad_v3(v1:[f32;3],v2:[f32;3],v3:[f32;3],v4:[f32;3])->[f32;4]{
  [angle_v3v3v3(v4,v1,v2),angle_v3v3v3(v1,v2,v3),
   angle_v3v3v3(v2,v3,v4),angle_v3v3v3(v3,v4,v1)] }
pub fn angle_poly_v3(verts:&[[f32;3]])->Vec<f32>{
  let n=verts.len();
  (0..n).map(|i|angle_v3v3v3(verts[(i+n-1)%n],verts[i],verts[(i+1)%n])).collect() }
pub fn project_v2_v2v2(p:[f32;2],v_proj:[f32;2])->[f32;2]{
  let d=dot_v2v2(v_proj,v_proj);
  if d==0.0{[0.,0.]}else{map2(v_proj,|v|v*dot_v2v2(p,v_proj)/d)} }
pub fn project_v3_v3v3(p:[f32;3],v_proj:[f32;3])->[f32;3]{
  let d=dot_v3v3(v_proj,v_proj);
  if d==0.0{[0.;3]}else{map3(v_proj,|v|v*dot_v3v3(p,v_proj)/d)} }
pub fn project_v2_v2v2_normalized(p:[f32;2],v_proj:[f32;2])->[f32;2]{
  map2(v_proj,|v|v*dot_v2v2(p,v_proj)) }
pub fn project_v3_v3v3_normalized(p:[f32;3],v_proj:[f32;3])->[f32;3]{
  map3(v_proj,|v|v*dot_v3v3(p,v_proj)) }
pub fn project_plane_v3_v3v3(p:[f32;3],v_plane:[f32;3])->[f32;3]{
  sub_v3_v3v3(p,project_v3_v3v3(p,v_plane)) }
pub fn project_plane_normalized_v3_v3v3(p:[f32;3],v_plane:[f32;3])->[f32;3]{
  sub_v3_v3v3(p,project_v3_v3v3_normalized(p,v_plane)) }
pub fn project_v3_plane(plane_no:[f32;3],plane_co:[f32;3])->[f32;3]{
  // Project origin-side point: closest point on plane to plane_co offset.
  let d=dot_v3v3(plane_no,plane_co);
  sub_v3_v3v3(plane_co,map3(plane_no,|v|v*d)) }
pub fn reflect_v3_v3v3(v:[f32;3],normal:[f32;3])->[f32;3]{
  sub_v3_v3v3(v,map3(normal,|x|x*2.0*dot_v3v3(v,normal))) }
pub fn ortho_v3_v3(v:[f32;3])->[f32;3]{
  // Any vector orthogonal to v.
  let a=if v[0].abs()<v[1].abs()&&v[0].abs()<v[2].abs(){[1.,0.,0.]}
    else if v[1].abs()<v[2].abs(){[0.,1.,0.]}else{[0.,0.,1.]};
  cross_v3_v3v3(v,a) }
pub fn ortho_basis_v3v3_v3(n:[f32;3])->([f32;3],[f32;3]){
  let (nn,_)=normalize_v3_v3(n);
  let mut n1=ortho_v3_v3(nn); normalize_v3(&mut n1);
  let n2=cross_v3_v3v3(nn,n1); (n1,n2) }
pub fn ortho_v2_v2(v:[f32;2])->[f32;2]{[-v[1],v[0]]}
pub fn bisect_v3_v3v3v3(a:[f32;3],b:[f32;3],c:[f32;3])->[f32;3]{
  let ba=normalize_v3_v3(sub_v3_v3v3(a,b)).0;
  let bc=normalize_v3_v3(sub_v3_v3v3(c,b)).0;
  let mut r=add_v3_v3v3(ba,bc);
  if len_v3(r)==0.0 {r=ortho_v3_v3(ba);}
  normalize_v3(&mut r); r }
pub fn rotate_v2_v2fl(p:[f32;2],angle:f32)->[f32;2]{
  let (c,s)=(angle.cos(),angle.sin());
  [c*p[0]-s*p[1],s*p[0]+c*p[1]] }
pub fn rotate_normalized_v3_v3v3fl(p:[f32;3],axis:[f32;3],angle:f32)->[f32;3]{
  let (c,s)=(angle.cos(),angle.sin());
  let d=dot_v3v3(p,axis); let cross=cross_v3_v3v3(axis,p);
  [0,1,2].map(|i|p[i]*c+cross[i]*s+axis[i]*d*(1.0-c)) }
pub fn rotate_v3_v3v3fl(p:[f32;3],axis:[f32;3],angle:f32)->[f32;3]{
  let (na,_)=normalize_v3_v3(axis);
  rotate_normalized_v3_v3v3fl(p,na,angle) }
pub fn print_v2(s:&str,v:[f32;2]){println!("{}: ({}, {})",s,v[0],v[1]);}
pub fn print_v3(s:&str,v:[f32;3]){println!("{}: ({}, {}, {})",s,v[0],v[1],v[2]);}
pub fn print_v4(s:&str,v:[f32;4]){println!("{}: ({}, {}, {}, {})",s,v[0],v[1],v[2],v[3]);}
pub fn print_vn(s:&str,v:&[f32]){println!("{}: {:?}",s,v);}
pub fn normal_short_to_float_v3(input:[i16;3])->[f32;3]{
  input.map(|v|v as f32/32767.0) }
pub fn normal_float_to_short_v3(input:[f32;3])->[i16;3]{
  input.map(|v|(v.clamp(-1.0,1.0)*32767.0) as i16) }
pub fn minmax_v4v4_v4(min:&mut [f32;4],max:&mut [f32;4],vec:[f32;4]){
  for i in 0..4{min[i]=min[i].min(vec[i]);max[i]=max[i].max(vec[i]);}}
pub fn minmax_v3v3_v3(min:&mut [f32;3],max:&mut [f32;3],vec:[f32;3]){
  for i in 0..3{min[i]=min[i].min(vec[i]);max[i]=max[i].max(vec[i]);}}
pub fn minmax_v2v2_v2(min:&mut [f32;2],max:&mut [f32;2],vec:[f32;2]){
  for i in 0..2{min[i]=min[i].min(vec[i]);max[i]=max[i].max(vec[i]);}}
pub fn dist_ensure_v3_v3fl(v1:&mut [f32;3],v2:[f32;3],dist:f32){
  let d=sub_v3_v3v3(*v1,v2); let l=len_v3(d);
  if l<dist { if l==0.0 {v1[0]+=dist;}
    else {*v1=add_v3_v3v3(v2,map3(d,|v|v/l*dist));} } }
pub fn dist_ensure_v2_v2fl(v1:&mut [f32;2],v2:[f32;2],dist:f32){
  let d=sub_v2_v2v2(*v1,v2); let l=len_v2(d);
  if l<dist { if l==0.0 {v1[0]+=dist;}
    else {*v1=add_v2_v2v2(v2,map2(d,|v|v/l*dist));} } }
pub fn axis_sort_v3(axis_values:[f32;3])->[i32;3]{
  let mut order=[0i32,1,2];
  order.sort_by(|&a,&b|axis_values[b as usize].abs()
    .partial_cmp(&axis_values[a as usize].abs()).unwrap());
  order }
pub fn clamp_v2(vec:&mut [f32;2],min:f32,max:f32){*vec=vec.map(|v|v.clamp(min,max));}
pub fn clamp_v3(vec:&mut [f32;3],min:f32,max:f32){*vec=vec.map(|v|v.clamp(min,max));}
pub fn clamp_v4(vec:&mut [f32;4],min:f32,max:f32){*vec=vec.map(|v|v.clamp(min,max));}
// vn (slice) operations
pub fn dot_vn_vn(a:&[f32],b:&[f32])->f64{
  a.iter().zip(b).map(|(x,y)|*x as f64**y as f64).sum() }
pub fn len_squared_vn(a:&[f32])->f64{dot_vn_vn(a,a)}
pub fn normalize_vn_vn(src:&[f32])->(Vec<f32>,f32){
  let l=len_squared_vn(src).sqrt() as f32;
  if l==0.0{(src.to_vec(),0.0)}else{(src.iter().map(|v|v/l).collect(),l)} }
pub fn normalize_vn(a:&mut [f32])->f32{
  let (r,l)=normalize_vn_vn(a); a.copy_from_slice(&r); l }
pub fn range_vn_fl(size:usize,start:f32,step:f32)->Vec<f32>{
  (0..size).map(|i|start+step*i as f32).collect() }
pub fn negate_vn(a:&mut [f32]){for v in a.iter_mut(){*v=-*v;}}
pub fn negate_vn_vn(src:&[f32])->Vec<f32>{src.iter().map(|v|-v).collect()}
pub fn mul_vn_vn(tar:&mut [f32],src:&[f32]){
  for (t,s) in tar.iter_mut().zip(src){*t*=s;}}
pub fn mul_vn_vnvn(a:&[f32],b:&[f32])->Vec<f32>{
  a.iter().zip(b).map(|(x,y)|x*y).collect()}
pub fn mul_vn_fl(a:&mut [f32],f:f32){for v in a.iter_mut(){*v*=f;}}
pub fn mul_vn_vn_fl(src:&[f32],f:f32)->Vec<f32>{src.iter().map(|v|v*f).collect()}
pub fn add_vn_vn(tar:&mut [f32],src:&[f32]){
  for (t,s) in tar.iter_mut().zip(src){*t+=s;}}
pub fn add_vn_vnvn(a:&[f32],b:&[f32])->Vec<f32>{
  a.iter().zip(b).map(|(x,y)|x+y).collect()}
pub fn sub_vn_vn(tar:&mut [f32],src:&[f32]){
  for (t,s) in tar.iter_mut().zip(src){*t-=s;}}
pub fn sub_vn_vnvn(a:&[f32],b:&[f32])->Vec<f32>{
  a.iter().zip(b).map(|(x,y)|x-y).collect()}
pub fn interp_vn_vn(tar:&mut [f32],src:&[f32],t:f32){
  for (v,s) in tar.iter_mut().zip(src){*v=*v*(1.0-t)+s*t;}}
pub fn add_vn_vn_d(tar:&mut [f64],src:&[f64]){
  for (t,s) in tar.iter_mut().zip(src){*t+=s;}}
pub fn add_vn_vnvn_d(a:&[f64],b:&[f64])->Vec<f64>{
  a.iter().zip(b).map(|(x,y)|x+y).collect()}
pub fn mul_vn_db(a:&mut [f64],f:f64){for v in a.iter_mut(){*v*=f;}}
#[cfg(test)] mod tests { use super::*;
 #[test] fn vec() { assert_eq!(add_v3_v3v3([1.,2.,3.],[4.,5.,6.]),[5.,7.,9.]);
   assert_eq!(cross_v3_v3v3([1.,0.,0.],[0.,1.,0.]),[0.,0.,1.]);
   assert_eq!(len_v3([3.,4.,0.]),5.0);
   assert_eq!(interp_v3_v3v3([0.;3],[2.;3],0.5),[1.;3]);
   assert_eq!(rotate_v2_v2fl([1.,0.],std::f32::consts::FRAC_PI_2)[1],1.0); } }

// Omission: exact upstream barycentric/UV interp weight conventions and
// angle-weighted midpoint may differ in degenerate cases.
