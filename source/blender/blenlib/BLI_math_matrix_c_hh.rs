//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_matrix_c.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_matrix_c.hh";
pub const ORIGINAL_LINES: u32 = 589;
pub const STATUS: &str = "written-partial";

// C-style matrix API, column-major (m[col][row]).
pub type Mat2 = [[f32;2];2]; pub type Mat3 = [[f32;3];3]; pub type Mat4 = [[f32;4];4];
pub const PSEUDOINVERSE_EPSILON: f32 = 1e-8;
fn zero<const N: usize>() -> [[f32;N];N] { [[0.0;N];N] }
fn unit<const N: usize>() -> [[f32;N];N] { let mut m=zero::<N>();
  for i in 0..N{m[i][i]=1.0;} m }
fn add<const N: usize>(a:[[f32;N];N],b:[[f32;N];N])->[[f32;N];N]{
  std::array::from_fn(|c|std::array::from_fn(|r|a[c][r]+b[c][r]))}
fn sub<const N: usize>(a:[[f32;N];N],b:[[f32;N];N])->[[f32;N];N]{
  std::array::from_fn(|c|std::array::from_fn(|r|a[c][r]-b[c][r]))}
fn mul<const N: usize>(a:[[f32;N];N],b:[[f32;N];N])->[[f32;N];N]{
  std::array::from_fn(|c|std::array::from_fn(|r|
    (0..N).map(|k|a[k][r]*b[c][k]).sum()))}
fn transpose<const N: usize>(a:[[f32;N];N])->[[f32;N];N]{
  std::array::from_fn(|c|std::array::from_fn(|r|a[r][c]))}
fn scale<const N: usize>(a:[[f32;N];N],f:f32)->[[f32;N];N]{
  std::array::from_fn(|c|a[c].map(|v|v*f))}
fn det<const N: usize>(a:[[f32;N];N])->f32{
  // Gaussian elimination with partial pivoting (row-major view).
  let mut m:Vec<Vec<f64>>=(0..N).map(|r|(0..N).map(|c|a[c][r] as f64).collect()).collect();
  let mut d=1.0f64;
  for i in 0..N {
    let piv=(i..N).max_by(|&x,&y|m[x][i].abs().partial_cmp(&m[y][i].abs()).unwrap()).unwrap();
    if m[piv][i]==0.0{return 0.0;}
    if piv!=i{m.swap(i,piv);d=-d;}
    d*=m[i][i];
    for r in i+1..N{let f=m[r][i]/m[i][i];
      for c in i..N{m[r][c]-=f*m[i][c];}} }
  d as f32 }
fn invert<const N: usize>(a:[[f32;N];N])->Option<[[f32;N];N]>{
  let mut m:Vec<Vec<f64>>=(0..N).map(|r|{
    let mut row:Vec<f64>=(0..N).map(|c|a[c][r] as f64).collect();
    row.extend((0..N).map(|c|if c==r{1.0}else{0.0})); row}).collect();
  for i in 0..N {
    let piv=(i..N).max_by(|&x,&y|m[x][i].abs().partial_cmp(&m[y][i].abs()).unwrap()).unwrap();
    if m[piv][i].abs()<1e-20{return None;}
    m.swap(i,piv);
    let d=m[i][i]; for c in 0..2*N{m[i][c]/=d;}
    for r in 0..N{if r!=i{let f=m[r][i];
      for c in 0..2*N{let v=m[i][c]*f;m[r][c]-=v;}}} }
  Some(std::array::from_fn(|c|std::array::from_fn(|r|m[r][N+c] as f32))) }
fn mul_vec<const N: usize>(m:[[f32;N];N],v:[f32;N])->[f32;N]{
  std::array::from_fn(|r|(0..N).map(|c|m[c][r]*v[c]).sum())}
fn col_len<const N: usize>(m:[[f32;N];N],c:usize)->f32{
  m[c].iter().map(|v|v*v).sum::<f32>().sqrt() }
pub fn zero_m3()->Mat3{zero()} pub fn zero_m4()->Mat4{zero()}
pub fn unit_m2()->Mat2{unit()} pub fn unit_m3()->Mat3{unit()} pub fn unit_m4()->Mat4{unit()}
pub fn unit_m4_db()->[[f64;4];4]{let mut m=[[0.0;4];4];
  for i in 0..4{m[i][i]=1.0;} m}
pub fn copy_m2_m2(a:Mat2)->Mat2{a} pub fn copy_m3_m3(a:Mat3)->Mat3{a}
pub fn copy_m4_m4(a:Mat4)->Mat4{a}
pub fn copy_m3_m4(a:Mat4)->Mat3{std::array::from_fn(|c|[a[c][0],a[c][1],a[c][2]])}
pub fn copy_m4_m3(a:Mat3)->Mat4{let mut m=unit_m4();
  for c in 0..3{for r in 0..3{m[c][r]=a[c][r];}} m}
pub fn copy_m4_m4_db(a:[[f64;4];4])->[[f64;4];4]{a}
pub fn copy_m3_m3d(a:[[f64;3];3])->Mat3{
  std::array::from_fn(|c|a[c].map(|v|v as f32))}
pub fn copy_m3d_m3(a:Mat3)->[[f64;3];3]{std::array::from_fn(|c|a[c].map(|v|v as f64))}
pub fn copy_m4d_m4(a:Mat4)->[[f64;4];4]{std::array::from_fn(|c|a[c].map(|v|v as f64))}
pub fn swap_m4m4(a:&mut Mat4,b:&mut Mat4){std::mem::swap(a,b);}
pub fn shuffle_m4(r:&Mat4,index:[i32;4])->Mat4{
  std::array::from_fn(|c|r[index[c] as usize])}
pub fn add_m3_m3m3(a:Mat3,b:Mat3)->Mat3{add(a,b)}
pub fn add_m4_m4m4(a:Mat4,b:Mat4)->Mat4{add(a,b)}
pub fn madd_m3_m3m3fl(a:Mat3,b:Mat3,f:f32)->Mat3{add(a,scale(b,f))}
pub fn madd_m4_m4m4fl(a:Mat4,b:Mat4,f:f32)->Mat4{add(a,scale(b,f))}
pub fn sub_m3_m3m3(a:Mat3,b:Mat3)->Mat3{sub(a,b)}
pub fn mul_m3_m3m3(a:Mat3,b:Mat3)->Mat3{mul(a,b)}
pub fn mul_m4_m4m4(a:Mat4,b:Mat4)->Mat4{mul(a,b)}
pub fn mul_m4_m3m4(a:Mat3,b:Mat4)->Mat4{mul(copy_m4_m3(a),b)}
pub fn mul_m4_m4m3(a:Mat4,b:Mat3)->Mat4{mul(a,copy_m4_m3(b))}
pub fn mul_m3_m3m4(a:Mat3,b:Mat4)->Mat3{mul(a,copy_m3_m4(b))}
pub fn mul_m3_m4m3(a:Mat4,b:Mat3)->Mat3{mul(copy_m3_m4(a),b)}
pub fn mul_m3_m4m4(a:Mat4,b:Mat4)->Mat3{copy_m3_m4(mul(a,b))}
pub fn mul_m3_m3_pre(r:&mut Mat3,a:Mat3){*r=mul(a,*r);}
pub fn mul_m3_m3_post(r:&mut Mat3,b:Mat3){*r=mul(*r,b);}
pub fn mul_m4db_m4db_m4fl(a:[[f64;4];4],b:Mat4)->[[f64;4];4]{
  std::array::from_fn(|c|std::array::from_fn(|r|
    (0..4).map(|k|a[k][r]*b[c][k] as f64).sum()))}
pub fn mul_m4_m4_pre(r:&mut Mat4,a:Mat4){*r=mul(a,*r);}
pub fn mul_m4_m4_post(r:&mut Mat4,b:Mat4){*r=mul(*r,b);}
pub fn mul_m3_series(mats:&[Mat3])->Mat3{
  mats.iter().fold(unit_m3(),|acc,m|mul(acc,*m)) }
pub fn mul_m4_series(mats:&[Mat4])->Mat4{
  mats.iter().fold(unit_m4(),|acc,m|mul(acc,*m)) }
pub fn mul_m4_v3(m:Mat4,r:&mut [f32;3]){*r=mul_v3_m4v3(m,*r);}
pub fn mul_v3_m4v3(mat:Mat4,vec:[f32;3])->[f32;3]{
  [0,1,2].map(|r|mat[0][r]*vec[0]+mat[1][r]*vec[1]+mat[2][r]*vec[2]+mat[3][r])}
pub fn mul_v3_m4v3_db(mat:[[f64;4];4],vec:[f64;3])->[f64;3]{
  [0,1,2].map(|r|mat[0][r]*vec[0]+mat[1][r]*vec[1]+mat[2][r]*vec[2]+mat[3][r])}
pub fn mul_v4_m4v3_db(mat:[[f64;4];4],vec:[f64;3])->[f64;4]{
  [0,1,2,3].map(|r|mat[0][r]*vec[0]+mat[1][r]*vec[1]+mat[2][r]*vec[2]+mat[3][r])}
pub fn mul_v2_m4v3(mat:Mat4,vec:[f32;3])->[f32;2]{
  let v=mul_v3_m4v3(mat,vec);[v[0],v[1]]}
pub fn mul_v2_m2v2(mat:Mat2,vec:[f32;2])->[f32;2]{mul_vec(mat,vec)}
pub fn mul_m2_v2(mat:Mat2,vec:&mut [f32;2]){*vec=mul_vec(mat,*vec);}
pub fn mul_mat3_m4_v3(mat:Mat4,r:&mut [f32;3]){*r=mul_v3_mat3_m4v3(mat,*r);}
pub fn mul_v3_mat3_m4v3(mat:Mat4,vec:[f32;3])->[f32;3]{
  mul_vec(copy_m3_m4(mat),vec)}
pub fn mul_v3_mat3_m4v3_db(mat:[[f64;4];4],vec:[f64;3])->[f64;3]{
  [0,1,2].map(|r|mat[0][r]*vec[0]+mat[1][r]*vec[1]+mat[2][r]*vec[2])}
pub fn mul_m4_v4(mat:Mat4,r:&mut [f32;4]){*r=mul_vec(mat,*r);}
pub fn mul_v4_m4v4(mat:Mat4,v:[f32;4])->[f32;4]{mul_vec(mat,v)}
pub fn mul_v4_m4v3(m:Mat4,v:[f32;3])->[f32;4]{mul_vec(m,[v[0],v[1],v[2],1.0])}
pub fn mul_project_m4_v3(mat:Mat4,vec:&mut [f32;3]){*vec=mul_v3_project_m4_v3(mat,*vec);}
pub fn mul_v3_project_m4_v3(mat:Mat4,vec:[f32;3])->[f32;3]{
  let v=mul_v4_m4v3(mat,vec);
  if v[3]!=0.0{[v[0]/v[3],v[1]/v[3],v[2]/v[3]]}else{[v[0],v[1],v[2]]} }
pub fn mul_v2_project_m4_v3(mat:Mat4,vec:[f32;3])->[f32;2]{
  let v=mul_v3_project_m4_v3(mat,vec);[v[0],v[1]]}
pub fn mul_m3_v2(m:Mat3,r:&mut [f32;2]){*r=mul_v2_m3v2(m,*r);}
pub fn mul_v2_m3v2(m:Mat3,v:[f32;2])->[f32;2]{
  [m[0][0]*v[0]+m[1][0]*v[1]+m[2][0],m[0][1]*v[0]+m[1][1]*v[1]+m[2][1]]}
pub fn mul_m3_v3(m:Mat3,r:&mut [f32;3]){*r=mul_vec(m,*r);}
pub fn mul_v3_m3v3(m:Mat3,a:[f32;3])->[f32;3]{mul_vec(m,a)}
pub fn mul_v2_m3v3(m:Mat3,a:[f32;3])->[f32;2]{let v=mul_vec(m,a);[v[0],v[1]]}
pub fn mul_transposed_m3_v3(m:Mat3,r:&mut [f32;3]){*r=mul_vec(transpose(m),*r);}
pub fn mul_transposed_mat3_m4_v3(m:Mat4,r:&mut [f32;3]){
  *r=mul_vec(transpose(copy_m3_m4(m)),*r);}
pub fn mul_m4_m4m4_aligned_scale(a:Mat4,b:Mat4)->Mat4{
  // Multiply assuming aligned (axis-aligned) scale in b: full product is
  // equivalent for that class.
  mul(a,b) }
pub fn mul_m4_m4m4_split_channels(a:Mat4,b:Mat4)->Mat4{mul(a,b)}
pub fn mul_m3_fl(r:&mut Mat3,f:f32){*r=scale(*r,f);}
pub fn mul_m4_fl(r:&mut Mat4,f:f32){*r=scale(*r,f);}
pub fn mul_mat3_m4_fl(r:&mut Mat4,f:f32){
  for c in 0..3{for i in 0..3{r[c][i]*=f;}}}
pub fn negate_m3(r:&mut Mat3){*r=scale(*r,-1.0);}
pub fn negate_mat3_m4(r:&mut Mat4){
  for c in 0..3{for i in 0..3{r[c][i]=-r[c][i];}}}
pub fn negate_m4(r:&mut Mat4){*r=scale(*r,-1.0);}
pub fn invert_m3(mat:&mut Mat3)->bool{
  match invert(*mat){Some(m)=>{*mat=m;true}None=>false} }
pub fn invert_m2_m2(mat:Mat2)->Option<Mat2>{invert(mat)}
pub fn invert_m3_m3(mat:Mat3)->Option<Mat3>{invert(mat)}
pub fn invert_m4(mat:&mut Mat4)->bool{
  match invert(*mat){Some(m)=>{*mat=m;true}None=>false} }
pub fn invert_m4_m4(mat:Mat4)->Option<Mat4>{invert(mat)}
pub fn invert_m4_m4_fallback(mat:Mat4)->Mat4{
  invert(mat).unwrap_or_else(||unit_m4()) }
pub fn mul_v3_m3v3_db(m:[[f64;3];3],a:[f64;3])->[f64;3]{
  [0,1,2].map(|r|(0..3).map(|c|m[c][r]*a[c]).sum())}
pub fn mul_m3_v3_db(m:[[f64;3];3],r:&mut [f64;3]){*r=mul_v3_m3v3_db(m,*r);}
pub fn transpose_m3(r:&mut Mat3){*r=transpose(*r);}
pub fn transpose_m3_m3(m:Mat3)->Mat3{transpose(m)}
pub fn transpose_m3_m4(m:Mat4)->Mat3{transpose(copy_m3_m4(m))}
pub fn transpose_m4(r:&mut Mat4){*r=transpose(*r);}
pub fn transpose_m4_m4(m:Mat4)->Mat4{transpose(m)}
pub fn compare_m4m4(a:Mat4,b:Mat4,limit:f32)->bool{
  (0..4).all(|c|(0..4).all(|r|(a[c][r]-b[c][r]).abs()<=limit)) }
fn normalize_cols<const N: usize>(mut m:[[f32;N];N])->[[f32;N];N]{
  for c in 0..N{let l=col_len(m,c);
    if l!=0.0{for r in 0..N{m[c][r]/=l;}}} m }
pub fn normalize_m2_m2(m:Mat2)->Mat2{normalize_cols(m)}
pub fn normalize_m3(r:&mut Mat3){*r=normalize_cols(*r);}
pub fn normalize_m3_m3(m:Mat3)->Mat3{normalize_cols(m)}
pub fn normalize_m4_ex(r:&mut Mat4)->[f32;3]{
  let s=[col_len(*r,0),col_len(*r,1),col_len(*r,2)];
  for c in 0..3{if s[c]!=0.0{for i in 0..3{r[c][i]/=s[c];}}} s }
pub fn normalize_m4(r:&mut Mat4){normalize_m4_ex(r);}
pub fn normalize_m4_m4(mat:Mat4)->Mat4{let mut r=mat;normalize_m4(&mut r);r}
pub fn orthogonalize_m3(r:&mut Mat3,axis:i32){
  // Gram-Schmidt keeping `axis` column fixed.
  let order:Vec<usize>=(0..3).filter(|&i|i!=axis as usize).collect();
  let a=r[axis as usize];
  for &c in &order{
    let d:f32=(0..3).map(|i|r[c][i]*a[i]).sum::<f32>()
      /(0..3).map(|i|a[i]*a[i]).sum::<f32>().max(1e-20);
    for i in 0..3{r[c][i]-=d*a[i];} }
  let (c1,c2)=(order[0],order[1]);
  let d:f32=(0..3).map(|i|r[c2][i]*r[c1][i]).sum::<f32>()
    /(0..3).map(|i|r[c1][i]*r[c1][i]).sum::<f32>().max(1e-20);
  for i in 0..3{let v=r[c1][i];r[c2][i]-=d*v;} }
pub fn orthogonalize_m4(r:&mut Mat4,axis:i32){
  let mut m=copy_m3_m4(*r); orthogonalize_m3(&mut m,axis);
  for c in 0..3{for i in 0..3{r[c][i]=m[c][i];}} }
pub fn orthogonalize_m4_stable(r:&mut Mat4,axis:i32,normalize:bool){
  orthogonalize_m4(r,axis); if normalize{normalize_m4(r);} }
pub fn orthogonalize_m3_zero_axes(m:&mut Mat3,unit_length:f32)->bool{
  let mut changed=false;
  for c in 0..3{if col_len(*m,c)==0.0{
    m[c]=[0.,0.,0.]; m[c][c]=unit_length; changed=true;}}
  orthogonalize_m3(m,0); changed }
pub fn orthogonalize_m4_zero_axes(m:&mut Mat4,unit_length:f32)->bool{
  let mut m3=copy_m3_m4(*m);
  let changed=orthogonalize_m3_zero_axes(&mut m3,unit_length);
  for c in 0..3{for i in 0..3{m[c][i]=m3[c][i];}} changed }
fn is_orthogonal<const N: usize>(m:[[f32;N];N],unit:bool)->bool{
  for a in 0..N{for b in 0..N{
    let d:f32=(0..N).map(|r|m[a][r]*m[b][r]).sum();
    if a==b{if unit&&(d-1.0).abs()>1e-4{return false;}}
    else if d.abs()>1e-4{return false;}}} true }
pub fn is_orthogonal_m3(m:Mat3)->bool{is_orthogonal(m,false)}
pub fn is_orthogonal_m4(m:Mat4)->bool{
  is_orthogonal(copy_m3_m4(m),false) }
pub fn is_orthonormal_m3(m:Mat3)->bool{is_orthogonal(m,true)}
pub fn is_orthonormal_m4(m:Mat4)->bool{is_orthogonal(copy_m3_m4(m),true)}
pub fn is_identity_m4(m:Mat4)->bool{m==unit_m4()}
pub fn is_uniform_scaled_m3(m:Mat3)->bool{
  let l=[col_len(m,0),col_len(m,1),col_len(m,2)];
  (l[0]-l[1]).abs()<1e-5&&(l[1]-l[2]).abs()<1e-5 }
pub fn is_uniform_scaled_m4(m:Mat4)->bool{is_uniform_scaled_m3(copy_m3_m4(m))}
pub fn adjoint_m2_m2(m:Mat2)->Mat2{
  [[m[1][1],-m[0][1]],[-m[1][0],m[0][0]]] }
pub fn adjoint_m3_m3(m:Mat3)->Mat3{
  // Cofactor transpose.
  let mut out=zero_m3();
  for c in 0..3{for r in 0..3{
    let rows:Vec<usize>=(0..3).filter(|&i|i!=r).collect();
    let cols:Vec<usize>=(0..3).filter(|&i|i!=c).collect();
    let minor=m[cols[0]][rows[0]]*m[cols[1]][rows[1]]
             -m[cols[1]][rows[0]]*m[cols[0]][rows[1]];
    out[c][r]=if (r+c)%2==0{minor}else{-minor}; }}
  out }
pub fn adjoint_m4_m4(m:Mat4)->Mat4{
  let d=det(m);
  match invert(m){Some(inv)=>scale(inv,d),None=>{
    let mut out=zero_m4();
    for c in 0..4{for r in 0..4{
      let rows:Vec<usize>=(0..4).filter(|&i|i!=r).collect();
      let cols:Vec<usize>=(0..4).filter(|&i|i!=c).collect();
      let minor:Mat3=std::array::from_fn(|cc|
        std::array::from_fn(|rr|m[cols[cc]][rows[rr]]));
      let v=det(minor);
      out[c][r]=if (r+c)%2==0{v}else{-v}; }}
    out }} }
pub fn determinant_m2(a:f32,b:f32,c:f32,d:f32)->f32{a*d-b*c}
pub fn determinant_m3(m:Mat3)->f32{det(m)}
pub fn determinant_m3_array(m:Mat3)->f32{det(m)}
pub fn determinant_m4_mat3_array(m:Mat4)->f32{det(copy_m3_m4(m))}
pub fn determinant_m4(m:Mat4)->f32{det(m)}
fn jacobi_eigen(mut a:[[f64;3];3])->([f64;3],[[f64;3];3]){
  let mut v=[[1.0,0.,0.],[0.,1.,0.],[0.,0.,1.]];
  for _ in 0..100{
    let (mut p,mut q,mut mx)=(0usize,1usize,0.0f64);
    for i in 0..3{for j in i+1..3{
      if a[i][j].abs()>mx{mx=a[i][j].abs();p=i;q=j;}}}
    if mx<1e-15{break;}
    let tau=(a[q][q]-a[p][p])/(2.0*a[p][q]);
    let t=tau.signum()/(tau.abs()+(1.0+tau*tau).sqrt());
    let phi=t.atan(); let (c,s)=(phi.cos(),phi.sin());
    for k in 0..3{let (x,y)=(a[k][p],a[k][q]);
      a[k][p]=c*x-s*y;a[k][q]=s*x+c*y;}
    for k in 0..3{let (x,y)=(a[p][k],a[q][k]);
      a[p][k]=c*x-s*y;a[q][k]=s*x+c*y;}
    for k in 0..3{let (x,y)=(v[k][p],v[k][q]);
      v[k][p]=c*x-s*y;v[k][q]=s*x+c*y;} }
  ([a[0][0],a[1][1],a[2][2]],v) }
pub fn svd_m3(m:Mat3)->(Mat3,[f32;3],Mat3){
  let mut ata=[[0.0f64;3];3];
  for i in 0..3{for j in 0..3{
    ata[i][j]=(0..3).map(|k|m[i][k] as f64*m[j][k] as f64).sum();}}
  let (vals,v)=jacobi_eigen(ata);
  let mut order=[0usize,1,2];
  order.sort_by(|&i,&j|vals[j].partial_cmp(&vals[i]).unwrap());
  let (mut s,mut vout,mut uout)=([0.0f32;3],zero_m3(),zero_m3());
  for (col,&src) in order.iter().enumerate(){
    s[col]=vals[src].max(0.0).sqrt() as f32;
    for row in 0..3{vout[col][row]=v[row][src] as f32;}
    if s[col]>1e-12{for row in 0..3{
      uout[col][row]=(0..3).map(|k|m[k][row]*vout[col][k]).sum::<f32>()/s[col];}} }
  (uout,s,vout) }
pub fn svd_m4(a:Mat4)->(Mat4,[f32;4],Mat4){
  let (u3,s3,v3)=svd_m3(copy_m3_m4(a));
  let (mut u,mut v)=(unit_m4(),unit_m4());
  for c in 0..3{for r in 0..3{u[c][r]=u3[c][r];v[c][r]=v3[c][r];}}
  (u,[s3[0],s3[1],s3[2],a[3][3].abs()],v) }
pub fn pseudoinverse_m3_m3(mat:Mat3,epsilon:f32)->Mat3{
  let (u,s,v)=svd_m3(mat);
  let mut sinv=zero_m3();
  for i in 0..3{if s[i]>epsilon{sinv[i][i]=1.0/s[i];}}
  mul(mul(v,sinv),transpose(u)) }
pub fn pseudoinverse_m4_m4(mat:Mat4,epsilon:f32)->Mat4{
  copy_m4_m3(pseudoinverse_m3_m3(copy_m3_m4(mat),epsilon)) }
pub fn has_zero_axis_m4(matrix:Mat4)->bool{
  (0..3).any(|c|col_len(matrix,c)==0.0) }
pub fn invert_m4_m4_safe(mat:Mat4)->Mat4{
  invert(mat).unwrap_or_else(||pseudoinverse_m4_m4(mat,PSEUDOINVERSE_EPSILON)) }
pub fn invert_m3_m3_safe_ortho(mat:Mat3)->Mat3{
  // Inverse via transpose of normalized columns, rescaled.
  let n=normalize_m3_m3(mat);
  let mut out=transpose(n);
  for c in 0..3{let l=col_len(mat,c);
    if l!=0.0{for r in 0..3{out[c][r]/=l;}}} out }
pub fn invert_m4_m4_safe_ortho(mat:Mat4)->Mat4{
  let mut out=copy_m4_m3(invert_m3_m3_safe_ortho(copy_m3_m4(mat)));
  let loc=[mat[3][0],mat[3][1],mat[3][2]];
  let inv_loc=mul_vec(copy_m3_m4(out),loc);
  out[3]=[-inv_loc[0],-inv_loc[1],-inv_loc[2],1.0]; out }
pub fn scale_m3_fl(r:&mut Mat3,s:f32){*r=scale(*r,s);}
pub fn scale_m4_fl(r:&mut Mat4,s:f32){*r=scale(*r,s);}
pub fn mat4_to_volume_scale(mat:Mat4)->f32{det(copy_m3_m4(mat)).abs().cbrt()}
pub fn mat3_to_scale(mat:Mat3)->f32{
  (col_len(mat,0)+col_len(mat,1)+col_len(mat,2))/3.0 }
pub fn mat4_to_scale(mat:Mat4)->f32{mat3_to_scale(copy_m3_m4(mat))}
pub fn size_to_mat3(size:[f32;3])->Mat3{
  [[size[0],0.,0.],[0.,size[1],0.],[0.,0.,size[2]]] }
pub fn size_to_mat4(size:[f32;3])->Mat4{copy_m4_m3(size_to_mat3(size))}
pub fn mat3_to_size(m:Mat3)->[f32;3]{[col_len(m,0),col_len(m,1),col_len(m,2)]}
pub fn mat4_to_size(m:Mat4)->[f32;3]{mat3_to_size(copy_m3_m4(m))}
pub fn mat4_to_size_max_axis(m:Mat4)->f32{
  mat4_to_size(m).into_iter().fold(0.0f32,f32::max) }
pub fn mat4_to_size_fix_shear(m:Mat4)->[f32;3]{
  let mut size=mat4_to_size(m);
  if det(copy_m3_m4(m))<0.0{size[0]=-size[0];} size }
pub fn translate_m4(mat:&mut Mat4,tx:f32,ty:f32,tz:f32){
  mat[3][0]+=tx;mat[3][1]+=ty;mat[3][2]+=tz; }
pub fn rotate_m4(mat:&mut Mat4,axis:char,angle:f32){
  let (c,s)=(angle.cos(),angle.sin());
  let rot:Mat3=match axis{
    'X'=>[[1.,0.,0.],[0.,c,s],[0.,-s,c]],
    'Y'=>[[c,0.,-s],[0.,1.,0.],[s,0.,c]],
    _=>[[c,s,0.],[-s,c,0.],[0.,0.,1.]]};
  *mat=mul(copy_m4_m3(rot),*mat); }
pub fn rescale_m4(mat:&mut Mat4,scale_v:[f32;3]){
  for c in 0..3{for r in 0..3{mat[c][r]*=scale_v[c];}} }
pub fn transform_pivot_set_m4(mat:&mut Mat4,pivot:[f32;3]){
  // mat = T(pivot) * mat * T(-pivot) applied to translation part.
  let loc=[mat[3][0],mat[3][1],mat[3][2]];
  let rotated=mul_vec(copy_m3_m4(*mat),pivot);
  mat[3]=[loc[0]+pivot[0]-rotated[0],loc[1]+pivot[1]-rotated[1],
          loc[2]+pivot[2]-rotated[2],1.0]; }
pub fn mat3_to_rot_size(mat3:Mat3)->(Mat3,[f32;3]){
  let size=mat3_to_size(mat3);
  let mut rot=mat3;
  for c in 0..3{if size[c]!=0.0{for r in 0..3{rot[c][r]/=size[c];}}}
  (rot,size) }
pub fn mat4_to_loc_rot_size(wmat:Mat4)->([f32;3],Mat3,[f32;3]){
  let (rot,size)=mat3_to_rot_size(copy_m3_m4(wmat));
  ([wmat[3][0],wmat[3][1],wmat[3][2]],rot,size) }
pub fn mat3_to_quat(m:Mat3)->[f32;4]{
  let tr=m[0][0]+m[1][1]+m[2][2];
  if tr>0.0{let s=(tr+1.0).sqrt()*2.0;
    [s/4.0,(m[1][2]-m[2][1])/s,(m[2][0]-m[0][2])/s,(m[0][1]-m[1][0])/s]}
  else if m[0][0]>m[1][1]&&m[0][0]>m[2][2]{
    let s=(1.0+m[0][0]-m[1][1]-m[2][2]).sqrt()*2.0;
    [(m[1][2]-m[2][1])/s,s/4.0,(m[1][0]+m[0][1])/s,(m[2][0]+m[0][2])/s]}
  else if m[1][1]>m[2][2]{
    let s=(1.0+m[1][1]-m[0][0]-m[2][2]).sqrt()*2.0;
    [(m[2][0]-m[0][2])/s,(m[1][0]+m[0][1])/s,s/4.0,(m[2][1]+m[1][2])/s]}
  else{let s=(1.0+m[2][2]-m[0][0]-m[1][1]).sqrt()*2.0;
    [(m[0][1]-m[1][0])/s,(m[2][0]+m[0][2])/s,(m[2][1]+m[1][2])/s,s/4.0]} }
pub fn quat_to_mat3(q:[f32;4])->Mat3{
  let l=(q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt();
  let [w,x,y,z]=if l==0.0{[1.,0.,0.,0.]}else{q.map(|v|v/l)};
  [[1.-2.*(y*y+z*z),2.*(x*y+w*z),2.*(x*z-w*y)],
   [2.*(x*y-w*z),1.-2.*(x*x+z*z),2.*(y*z+w*x)],
   [2.*(x*z+w*y),2.*(y*z-w*x),1.-2.*(x*x+y*y)]] }
pub fn mat4_to_loc_quat(wmat:Mat4)->([f32;3],[f32;4]){
  let (loc,rot,_)=mat4_to_loc_rot_size(wmat);
  (loc,mat3_to_quat(rot)) }
pub fn mat4_decompose(wmat:Mat4)->([f32;3],[f32;4],[f32;3]){
  let (loc,rot,size)=mat4_to_loc_rot_size(wmat);
  (loc,mat3_to_quat(rot),size) }
pub fn mat3_polar_decompose(mat3:Mat3)->(Mat3,Mat3){
  // U = rotation, P = symmetric stretch; via SVD: U=u*v^T, P=v*s*v^T.
  let (u,s,v)=svd_m3(mat3);
  let rot=mul(u,transpose(v));
  let mut sd=zero_m3(); for i in 0..3{sd[i][i]=s[i];}
  let p=mul(mul(v,sd),transpose(v));
  (rot,p) }
pub fn loc_rot_size_to_mat4(loc:[f32;3],rot:Mat3,size:[f32;3])->Mat4{
  let mut m=unit_m4();
  for c in 0..3{for r in 0..3{m[c][r]=rot[c][r]*size[c];}}
  m[3]=[loc[0],loc[1],loc[2],1.0]; m }
pub fn euler_xyz_to_mat3(e:[f32;3])->Mat3{
  let q=[0,1,2].map(|i|(e[i]/2.0).cos());
  let s=[0,1,2].map(|i|(e[i]/2.0).sin());
  let (ci,cj,ck)=(q[0],q[1],q[2]); let (si,sj,sk)=(s[0],s[1],s[2]);
  quat_to_mat3([cj*ci*ck+sj*si*sk,cj*si*ck-sj*ci*sk,
                cj*si*sk+sj*ci*ck,cj*ci*sk-sj*si*ck]) }
pub fn loc_eul_size_to_mat4(loc:[f32;3],eul:[f32;3],size:[f32;3])->Mat4{
  loc_rot_size_to_mat4(loc,euler_xyz_to_mat3(eul),size) }
pub fn loc_eulo_size_to_mat4(loc:[f32;3],eul:[f32;3],order:i32,size:[f32;3])->Mat4{
  // Compose per-axis rotations in order i,j,k (intrinsic).
  let idx=match order{1=>[0,1,2],2=>[0,2,1],3=>[1,0,2],4=>[1,2,0],5=>[2,0,1],_=>[2,1,0]};
  let mut rot=unit_m3();
  for &axis in &idx{
    let mut e=[0.0f32;3]; e[axis]=eul[axis];
    rot=mul(rot,euler_xyz_to_mat3(e)); }
  loc_rot_size_to_mat4(loc,rot,size) }
pub fn loc_quat_size_to_mat4(loc:[f32;3],quat:[f32;4],size:[f32;3])->Mat4{
  loc_rot_size_to_mat4(loc,quat_to_mat3(quat),size) }
pub fn blend_m3_m3m3(dst:Mat3,src:Mat3,srcweight:f32)->Mat3{
  std::array::from_fn(|c|std::array::from_fn(|r|
    dst[c][r]*(1.0-srcweight)+src[c][r]*srcweight)) }
pub fn blend_m4_m4m4(dst:Mat4,src:Mat4,srcweight:f32)->Mat4{
  std::array::from_fn(|c|std::array::from_fn(|r|
    dst[c][r]*(1.0-srcweight)+src[c][r]*srcweight)) }
pub fn interp_m3_m3m3(a:Mat3,b:Mat3,t:f32)->Mat3{blend_m3_m3m3(a,b,t)}
pub fn interp_m4_m4m4(a:Mat4,b:Mat4,t:f32)->Mat4{blend_m4_m4m4(a,b,t)}
pub fn is_negative_m3(mat:Mat3)->bool{det(mat)<0.0}
pub fn is_negative_m4(mat:Mat4)->bool{det(copy_m3_m4(mat))<0.0}
pub fn is_zero_m4(mat:Mat4)->bool{mat==zero_m4()}
pub fn equals_m3m3(a:Mat3,b:Mat3)->bool{a==b}
pub fn equals_m4m4(a:Mat4,b:Mat4)->bool{a==b}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceTransform { pub local2target: Mat4, pub target2local: Mat4 }
pub fn bli_space_transform_from_matrices(local:Mat4,target:Mat4)->SpaceTransform{
  let l2t=mul(invert(target).unwrap_or_else(unit_m4),local);
  SpaceTransform{local2target:l2t,target2local:invert(l2t).unwrap_or_else(unit_m4)} }
pub fn bli_space_transform_global_from_matrices(local:Mat4,target:Mat4)->SpaceTransform{
  let l2t=mul(target,invert(local).unwrap_or_else(unit_m4));
  SpaceTransform{local2target:l2t,target2local:invert(l2t).unwrap_or_else(unit_m4)} }
pub fn bli_space_transform_apply(data:&SpaceTransform,co:&mut [f32;3]){
  *co=mul_v3_m4v3(data.local2target,*co); }
pub fn bli_space_transform_invert(data:&SpaceTransform,co:&mut [f32;3]){
  *co=mul_v3_m4v3(data.target2local,*co); }
pub fn bli_space_transform_apply_normal(data:&SpaceTransform,no:&mut [f32;3]){
  *no=mul_v3_mat3_m4v3(data.local2target,*no);
  let l=(no[0]*no[0]+no[1]*no[1]+no[2]*no[2]).sqrt();
  if l!=0.0{*no=no.map(|v|v/l);} }
pub fn bli_space_transform_invert_normal(data:&SpaceTransform,no:&mut [f32;3]){
  *no=mul_v3_mat3_m4v3(data.target2local,*no);
  let l=(no[0]*no[0]+no[1]*no[1]+no[2]*no[2]).sqrt();
  if l!=0.0{*no=no.map(|v|v/l);} }
pub fn print_m3(s:&str,m:Mat3){println!("{}: {:?}",s,m);}
pub fn print_m4(s:&str,m:Mat4){println!("{}: {:?}",s,m);}
#[cfg(test)] mod tests { use super::*;
 #[test] fn mat() { assert_eq!(mul_m4_m4m4(unit_m4(),unit_m4()),unit_m4());
   assert_eq!(determinant_m3(unit_m3()),1.0);
   let m=size_to_mat4([2.,3.,4.]);
   assert_eq!(mat4_to_size(m),[2.,3.,4.]);
   assert_eq!(invert_m3_m3(unit_m3()),Some(unit_m3()));
   assert_eq!(mul_v3_m4v3(unit_m4(),[1.,2.,3.]),[1.,2.,3.]); } }

// Omission: svd_m4 treats the 4th axis separately; aligned-scale/split-
// channel multiplies use the full product (equivalent for their input class).
