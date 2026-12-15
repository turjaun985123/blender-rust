//! Manifold next-event estimation: specular manifold walk for
//! refractive caustics (half-vector constraint, Newton solver,
//! transfer matrix, path contribution).
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/mnee.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/mnee.h";
pub const ORIGINAL_LINES:u32=1164;
pub const STATUS:&str="written";
pub type Vec2=[f32;2];pub type Vec3=[f32;3];pub type Vec4=[f32;4];
pub type Spectrum=[f32;3];
pub const MNEE_MAX_ITERATIONS:i32=64;
pub const MNEE_MAX_INTERSECTION_COUNT:i32=10;
pub const MNEE_SOLVER_THRESHOLD:f32=0.001;
pub const MNEE_MINIMUM_STEP_SIZE:f32=0.0001;
pub const MNEE_MAX_CAUSTIC_CASTERS:usize=6;
pub const MNEE_MIN_DISTANCE:f32=0.001;
pub const MNEE_MIN_PROGRESS_DISTANCE:f32=0.0001;
pub const MNEE_MIN_DETERMINANT:f32=0.0001;
pub const MNEE_PROJECTION_DISTANCE_MULTIPLIER:f32=2.0;
pub const SD_OBJECT_NEGATIVE_SCALE:u32=1<<3;
pub const SD_OBJECT_CAUSTICS_CASTER:u32=1<<9;
pub const PRIMITIVE_TRIANGLE:i32=1<<0;
pub const SHADER_SMOOTH_NORMAL:i32=1<<31;
pub const SR_BACKFACING:u32=1<<0;pub const SR_CACHE_MISS:u32=1<<1;
pub const SR_BSDF_HAS_DISPERSION:u32=1<<13;
pub const PATH_MNEE_VALID:u8=1<<0;
pub const LIGHT_AREA:i32=3;
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Vec3,k:f32)->Vec3{[a[0]*k,a[1]*k,a[2]*k]}
pub fn neg(a:Vec3)->Vec3{scale3(a,-1.0)}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{
    [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalize(a:Vec3)->Vec3{let l=length(a);
    if l>0.0{scale3(a,1.0/l)}else{a}}
pub fn orthonormals(n:Vec3)->(Vec3,Vec3){
    let a=if n[2].abs()<0.9{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};
    let t=normalize(cross(a,n));(t,cross(n,t))}
pub fn sin_from_cos(c:f32)->f32{(1.0-c*c).max(0.0).sqrt()}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderEvalResult{Ok,Empty,CacheMiss}
/// Manifold vertex: differential geometry, closure info, constraint
/// and its block-tridiagonal derivative matrices a/b/c.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct ManifoldVertex{pub p:Vec3,pub dp_du:Vec3,pub dp_dv:Vec3,
    pub n:Vec3,pub ng:Vec3,pub dn_du:Vec3,pub dn_dv:Vec3,
    pub uv:Vec2,pub object:i32,pub prim:i32,pub shader:i32,
    pub eta:f32,pub bsdf_index:i32,pub n_offset:Vec2,
    pub constraint:Vec2,pub a:Vec4,pub b:Vec4,pub c:Vec4}
impl Default for ManifoldVertex{fn default()->Self{Self{
    p:[0.0;3],dp_du:[0.0;3],dp_dv:[0.0;3],n:[0.0;3],ng:[0.0;3],
    dn_du:[0.0;3],dn_dv:[0.0;3],uv:[0.0;2],object:-1,prim:-1,
    shader:-1,eta:1.0,bsdf_index:-1,n_offset:[0.0;2],
    constraint:[0.0;2],a:[0.0;4],b:[1.0,0.0,0.0,1.0],c:[0.0;4]}}}
/// 2x2 matrices are row-major Vec4.
pub fn mat22_mult_vec(a:Vec4,b:Vec2)->Vec2{
    [a[0]*b[0]+a[1]*b[1],a[2]*b[0]+a[3]*b[1]]}
pub fn mat22_mult(a:Vec4,b:Vec4)->Vec4{
    [a[0]*b[0]+a[1]*b[2],a[0]*b[1]+a[1]*b[3],
     a[2]*b[0]+a[3]*b[2],a[2]*b[1]+a[3]*b[3]]}
pub fn mat22_determinant(m:Vec4)->f32{m[0]*m[3]-m[1]*m[2]}
/// Inverse, or zero determinant when (near-)singular.
pub fn mat22_inverse(m:Vec4)->(Vec4,f32){
    let det=mat22_determinant(m);
    if det.abs()<MNEE_MIN_DETERMINANT{return([0.0;4],0.0);}
    ([m[3]/det,-m[1]/det,-m[2]/det,m[0]/det],det)}
fn mat22_sub(a:Vec4,b:Vec4)->Vec4{
    [a[0]-b[0],a[1]-b[1],a[2]-b[2],a[3]-b[3]]}
fn mat22_neg(a:Vec4)->Vec4{[-a[0],-a[1],-a[2],-a[3]]}
/// Vertex setup from triangle verts/normals and barycentrics:
/// interpolated shading normal, its derivatives, orthonormalized
/// tangent frame rotated to a consistent frame about the geometric
/// normal. `verts`/`normals` arrive in world space.
#[allow(clippy::too_many_arguments)]
pub fn mnee_setup_manifold_vertex(verts:[Vec3;3],normals:[Vec3;3],
    u:f32,v:f32,object_flag:u32,eta:f32,n_offset:Vec2,
    object:i32,prim:i32,shader:i32,bsdf_index:i32,p:Vec3)
    ->ManifoldVertex{
    let mut dp_du=sub(verts[1],verts[0]);
    let mut dp_dv=sub(verts[2],verts[0]);
    let mut ng=normalize(cross(dp_du,dp_dv));
    if object_flag&SD_OBJECT_NEGATIVE_SCALE!=0{ng=neg(ng);}
    let n_raw=add(add(scale3(normals[0],1.0-u-v),
                      scale3(normals[1],u)),scale3(normals[2],v));
    let n_len=length(n_raw);
    let n=scale3(n_raw,1.0/n_len);
    let inv_n_len=1.0/n_len;
    let mut dn_du=scale3(sub(normals[1],normals[0]),inv_n_len);
    let mut dn_dv=scale3(sub(normals[2],normals[0]),inv_n_len);
    dn_du=sub(dn_du,scale3(n,dot(n,dn_du)));
    dn_dv=sub(dn_dv,scale3(n,dot(n,dn_dv)));
    let inv_len_dp_du=1.0/length(dp_du);
    dp_du=scale3(dp_du,inv_len_dp_du);
    dn_du=scale3(dn_du,inv_len_dp_du);
    let dpdu_dot_dpdv=dot(dp_du,dp_dv);
    dp_dv=sub(dp_dv,scale3(dp_du,dpdu_dot_dpdv));
    dn_dv=sub(dn_dv,scale3(dn_du,dpdu_dot_dpdv));
    let inv_len_dp_dv=1.0/length(dp_dv);
    dp_dv=scale3(dp_dv,inv_len_dp_dv);
    dn_dv=scale3(dn_dv,inv_len_dp_dv);
    let(frame_du,frame_dv)=orthonormals(ng);
    let cos_theta=dot(dp_du,frame_du);
    let sin_theta=-dot(dp_dv,frame_du);
    let rot_du=sub(scale3(dn_du,cos_theta),scale3(dn_dv,sin_theta));
    let rot_dv=add(scale3(dn_du,sin_theta),scale3(dn_dv,cos_theta));
    ManifoldVertex{p,dp_du:frame_du,dp_dv:frame_dv,n,ng,
        dn_du:rot_du,dn_dv:rot_dv,uv:[u,v],object,prim,shader,eta,
        bsdf_index,n_offset,constraint:[0.0;2],a:[0.0;4],
        b:[1.0,0.0,0.0,1.0],c:[0.0;4]}}
fn project_out(h:Vec3,d:Vec3)->Vec3{sub(d,scale3(h,dot(d,h)))}
/// Half-vector constraint and derivatives wrt previous/current/next
/// vertices. Fails when neighbouring points are too close.
pub fn mnee_compute_constraint_derivatives(
    vertices:&mut [ManifoldVertex],surface_p:Vec3,
    light_fixed_direction:bool,light_sample:Vec3)->bool{
    let count=vertices.len();
    for vi in 0..count{
        let v=vertices[vi];
        let mut wi=if vi==0{sub(surface_p,v.p)}
                   else{sub(vertices[vi-1].p,v.p)};
        let mut ili=length(wi);
        if ili<MNEE_MIN_DISTANCE{return false;}
        ili=1.0/ili;wi=scale3(wi,ili);
        let mut wo=if vi==count-1{
            if light_fixed_direction{light_sample}
            else{sub(light_sample,v.p)}}
            else{sub(vertices[vi+1].p,v.p)};
        let mut ilo=length(wo);
        if ilo<MNEE_MIN_DISTANCE{return false;}
        ilo=1.0/ilo;wo=scale3(wo,ilo);
        let mut eta=v.eta;
        if dot(wi,v.ng)<0.0{eta=1.0/eta;}
        let h_raw=neg(add(wi,scale3(wo,eta)));
        let ilh=1.0/length(h_raw);
        let h=scale3(h_raw,ilh);
        ilo*=eta*ilh;ili*=ilh;
        let dp_du_dot_n=dot(v.dp_du,v.n);
        let s_raw=sub(v.dp_du,scale3(v.n,dp_du_dot_n));
        let inv_len_s=1.0/length(s_raw);
        let s=scale3(s_raw,inv_len_s);
        let t=cross(v.n,s);
        if vi>0{
            let prev=vertices[vi-1];
            let mut d_du=scale3(sub(prev.dp_du,
                scale3(wi,dot(wi,prev.dp_du))),ili);
            let mut d_dv=scale3(sub(prev.dp_dv,
                scale3(wi,dot(wi,prev.dp_dv))),ili);
            d_du=neg(project_out(h,d_du));
            d_dv=neg(project_out(h,d_dv));
            vertices[vi].a=[dot(d_du,s),dot(d_dv,s),
                            dot(d_du,t),dot(d_dv,t)];}
        let(mut d_du,mut d_dv)=
            if vi==count-1&&light_fixed_direction{
                (scale3(add(neg(v.dp_du),
                    scale3(wi,dot(wi,v.dp_du))),ili),
                 scale3(add(neg(v.dp_dv),
                    scale3(wi,dot(wi,v.dp_dv))),ili))}
            else{
                (add(add(scale3(v.dp_du,-(ili+ilo)),
                    scale3(wi,dot(wi,v.dp_du)*ili)),
                    scale3(wo,dot(wo,v.dp_du)*ilo)),
                 add(add(scale3(v.dp_dv,-(ili+ilo)),
                    scale3(wi,dot(wi,v.dp_dv)*ili)),
                    scale3(wo,dot(wo,v.dp_dv)*ilo)))};
        d_du=neg(project_out(h,d_du));
        d_dv=neg(project_out(h,d_dv));
        let mut ds_du=scale3(add(scale3(v.n,dot(v.dp_du,v.dn_du)),
            scale3(v.dn_du,dp_du_dot_n)),-inv_len_s);
        let mut ds_dv=scale3(add(scale3(v.n,dot(v.dp_du,v.dn_dv)),
            scale3(v.dn_dv,dp_du_dot_n)),-inv_len_s);
        ds_du=sub(ds_du,scale3(s,dot(s,ds_du)));
        ds_dv=sub(ds_dv,scale3(s,dot(s,ds_dv)));
        let dt_du=add(cross(v.dn_du,s),cross(v.n,ds_du));
        let dt_dv=add(cross(v.dn_dv,s),cross(v.n,ds_dv));
        vertices[vi].b=[dot(d_du,s)+dot(h,ds_du),
                        dot(d_dv,s)+dot(h,ds_dv),
                        dot(d_du,t)+dot(h,dt_du),
                        dot(d_dv,t)+dot(h,dt_dv)];
        if vi<count-1{
            let next=vertices[vi+1];
            let mut e_du=scale3(sub(next.dp_du,
                scale3(wo,dot(wo,next.dp_du))),ilo);
            let mut e_dv=scale3(sub(next.dp_dv,
                scale3(wo,dot(wo,next.dp_dv))),ilo);
            e_du=neg(project_out(h,e_du));
            e_dv=neg(project_out(h,e_dv));
            vertices[vi].c=[dot(e_du,s),dot(e_dv,s),
                            dot(e_du,t),dot(e_dv,t)];}
        vertices[vi].constraint=
            [dot(s,h)-v.n_offset[0],dot(t,h)-v.n_offset[1]];}
    true}
/// Block-tridiagonal LU solve mapping constraint error dh to dx.
pub fn mnee_solve_matrix_h_to_x(vertices:&[ManifoldVertex])
    ->Option<Vec<Vec2>>{
    let count=vertices.len();
    if count==0{return None;}
    let mut li=vec![[0.0;4];count];
    let mut c=vec![[0.0;2];count];
    let(inv,det)=mat22_inverse(vertices[0].b);
    if det==0.0{return None;}
    li[0]=inv;c[0]=vertices[0].constraint;
    for k in 1..count{
        let a=mat22_mult(vertices[k].a,li[k-1]);
        let lk=mat22_sub(vertices[k].b,
            mat22_mult(a,vertices[k-1].c));
        let(inv,det)=mat22_inverse(lk);
        if det==0.0{return None;}
        li[k]=inv;
        let ac=mat22_mult_vec(a,c[k-1]);
        c[k]=[vertices[k].constraint[0]-ac[0],
              vertices[k].constraint[1]-ac[1]];}
    let mut dx=vec![[0.0;2];count];
    dx[count-1]=mat22_mult_vec(li[count-1],c[count-1]);
    for k in(0..count-1).rev(){
        let cx=mat22_mult_vec(vertices[k].c,dx[k+1]);
        dx[k]=mat22_mult_vec(li[k],[c[k][0]-cx[0],c[k][1]-cx[1]]);}
    Some(dx)}
/// Newton walk: gentle initial step (beta=0.1) ramping to 1, halving
/// when projection fails or the path stops being transmissive.
/// `project` maps a tentative tangent-plane point back to the caster
/// surface, returning the corrected vertex.
pub fn mnee_newton_solver(vertices:&mut Vec<ManifoldVertex>,
    surface_p:Vec3,surface_ng:Vec3,light_fixed_direction:bool,
    light_sample:Vec3,
    project:&mut dyn FnMut(usize,Vec3,&ManifoldVertex)
        ->Option<ManifoldVertex>)->bool{
    let count=vertices.len();
    let mut beta=0.1f32;
    let mut reduce=false;
    let mut resolve=true;
    let mut dx=vec![[0.0;2];count];
    for _ in 0..MNEE_MAX_ITERATIONS{
        if resolve{
            if !mnee_compute_constraint_derivatives(
                vertices,surface_p,light_fixed_direction,
                light_sample){return false;}
            let norm=vertices.iter().map(|v|length(
                [v.constraint[0],v.constraint[1],0.0]))
                .fold(0.0f32,f32::max);
            if norm<MNEE_SOLVER_THRESHOLD{return true;}
            match mnee_solve_matrix_h_to_x(vertices){
                Some(solved)=>dx=solved,None=>return false}}
        let mut tentative:Vec<ManifoldVertex>=Vec::new();
        for vi in 0..count{
            let mv=vertices[vi];
            let step=add(scale3(mv.dp_du,dx[vi][0]),
                         scale3(mv.dp_dv,dx[vi][1]));
            let mut tentative_p=sub(mv.p,scale3(step,beta));
            if vi==0&&dot(surface_ng,sub(tentative_p,surface_p))<=0.0{
                tentative_p=add(mv.p,scale3(step,beta));}
            match project(vi,tentative_p,&mv){
                Some(tv)=>{
                    if length(sub(tv.p,mv.p))
                        <MNEE_MIN_PROGRESS_DISTANCE{return false;}
                    tentative.push(tv);}
                None=>{reduce=true;break;}}}
        if !reduce{
            for vi in 0..count{
                let tv=tentative[vi];
                let wi=if vi==0{sub(surface_p,tv.p)}
                       else{sub(tentative[vi-1].p,tv.p)};
                let wo=if vi==count-1{
                    if light_fixed_direction{light_sample}
                    else{sub(light_sample,tv.p)}}
                    else{sub(tentative[vi+1].p,tv.p)};
                if dot(tv.n,wi)*dot(tv.n,wo)>=0.0{
                    reduce=true;break;}}}
        if reduce{
            reduce=false;resolve=false;beta*=0.5;
            if beta<MNEE_MINIMUM_STEP_SIZE{return false;}
            continue;}
        *vertices=tentative;
        resolve=true;
        beta=(2.0*beta).min(1.0);}
    false}
/// Sample microfacet half-vector offset in dh measure (Beckmann log
/// mapping vs GGX rational mapping; anisotropic phi warp).
pub fn mnee_sample_bsdf_dh(beckmann:bool,alpha_x:f32,alpha_y:f32,
    sample_u:f32,sample_v:f32)->Vec2{
    let tau=std::f32::consts::TAU;
    let(alpha2,cos_phi,sin_phi)=if alpha_x==alpha_y{
        let phi=sample_v*tau;
        (alpha_x*alpha_x,phi.cos(),phi.sin())}
    else{
        let mut phi=(alpha_y/alpha_x
            *(tau*sample_v+std::f32::consts::FRAC_PI_2).tan()).atan();
        if sample_v>0.5{phi+=std::f32::consts::PI;}
        let(cp,sp)=(phi.cos(),phi.sin());
        let a2=1.0/(cp*cp/(alpha_x*alpha_x)
                    +sp*sp/(alpha_y*alpha_y));
        (a2,cp,sp)};
    let mut tan2=alpha2;
    if beckmann{tan2*=-(1.0-sample_u).ln();}
    else{tan2*=sample_u/(1.0-sample_u);}
    let cos2=1.0/(1.0+tan2);
    let sin_theta=(1.0-cos2).max(0.0).sqrt();
    [cos_phi*sin_theta,sin_phi*sin_theta]}
/// Per-interface contribution: weight * transmittance * G *
/// |cosHI / (cosNI * cosThetaM^2)|.
pub fn mnee_eval_bsdf_contribution(weight:Spectrum,n:Vec3,ior:f32,
    wi:Vec3,wo:Vec3,g:f32,transmittance:Spectrum)->Spectrum{
    let cos_ni=dot(n,wi);
    let ht=normalize(neg(add(scale3(wo,ior),wi)));
    let cos_hi=dot(ht,wi);
    let cos_theta_m=dot(n,ht);
    let k=(cos_hi/(cos_ni*cos_theta_m*cos_theta_m)).abs()*g;
    [weight[0]*transmittance[0]*k,weight[1]*transmittance[1]*k,
     weight[2]*transmittance[2]*k]}
/// Transfer determinants |dx1/dxlight| and |dh/dx| via block LU.
pub fn mnee_compute_transfer_matrix(vertices:&[ManifoldVertex],
    surface_p:Vec3,light_p:Vec3,light_d:Vec3,light_ng:Vec3,
    light_fixed_direction:bool)->Option<(f32,f32)>{
    let count=vertices.len();
    if count==0{return None;}
    let mut u=vec![[0.0;4];count-1];
    let(mut li,mut det)=mat22_inverse(vertices[0].b);
    if det==0.0{return None;}
    let mut det_dh_dx=det;
    for k in 1..count{
        u[k-1]=mat22_mult(li,vertices[k-1].c);
        let lk=mat22_sub(vertices[k].b,
            mat22_mult(vertices[k].a,u[k-1]));
        let(inv,d)=mat22_inverse(lk);
        if d==0.0{return None;}
        li=inv;det=d;det_dh_dx*=det;}
    let mi=count-1;
    let m=vertices[mi];
    let s=normalize(sub(m.dp_du,scale3(m.n,dot(m.dp_du,m.n))));
    let t=cross(m.n,s);
    let(dp_du,dp_dv)=orthonormals(light_ng);
    let mut wi=if count==1{sub(surface_p,m.p)}
               else{sub(vertices[mi-1].p,m.p)};
    wi=scale3(wi,1.0/length(wi));
    let mut eta=m.eta;
    if dot(wi,m.ng)<0.0{eta=1.0/eta;}
    let(dc_dlight,dxn_dwn)=if light_fixed_direction{
        let wo=light_d;
        let h_raw=neg(add(wi,scale3(wo,eta)));
        let ilh=1.0/length(h_raw);
        let h=scale3(h_raw,ilh);
        let ilo=-eta*ilh;
        let cos_theta=dot(wo,m.n);
        let sin_theta=sin_from_cos(cos_theta);
        let cos_phi=dot(wo,s);
        let sin_phi=sin_from_cos(cos_phi);
        let mut d_theta=scale3(sub(scale3(add(scale3(s,cos_phi),
            scale3(t,sin_phi)),cos_theta),
            scale3(m.n,sin_theta)),ilo);
        let mut d_phi=scale3(add(scale3(s,-sin_phi),
            scale3(t,cos_phi)),ilo*sin_theta);
        d_theta=project_out(h,d_theta);
        d_phi=project_out(h,d_phi);
        ([dot(d_theta,s),dot(d_phi,s),dot(d_theta,t),dot(d_phi,t)],
         1.0/MNEE_MIN_DISTANCE.max(sin_theta.abs()))}
    else{
        let mut wo=sub(light_p,m.p);
        let mut ilo=1.0/length(wo);wo=scale3(wo,ilo);
        let h_raw=neg(add(wi,scale3(wo,eta)));
        let ilh=1.0/length(h_raw);
        let h=scale3(h_raw,ilh);
        ilo*=eta*ilh;
        let mut d_du=scale3(sub(dp_du,
            scale3(wo,dot(wo,dp_du))),ilo);
        let mut d_dv=scale3(sub(dp_dv,
            scale3(wo,dot(wo,dp_dv))),ilo);
        d_du=neg(project_out(h,d_du));
        d_dv=neg(project_out(h,d_dv));
        ([dot(d_du,s),dot(d_dv,s),dot(d_du,t),dot(d_dv,t)],1.0)};
    let mut tp=mat22_neg(mat22_mult(li,dc_dlight));
    for k in(0..count-1).rev(){
        tp=mat22_neg(mat22_mult(u[k],tp));}
    Some((mat22_determinant(tp).abs()*dxn_dwn,det_dh_dx.abs()))}
/// Geometry term with stability clamp at 2.
pub fn mnee_geometry_term(wo:Vec3,wo_len:f32,first_n:Vec3,
    dx1_dxlight:f32)->f32{
    let dw0_dx1=dot(wo,first_n).abs()/(wo_len*wo_len);
    (dw0_dx1*dx1_dxlight).min(2.0)}
/// Bounce limits checked before the walk.
pub fn mnee_bounce_limits_ok(transmission:i32,diffuse:i32,bounce:i32,
    vertex_count:i32,max_transmission:i32,max_diffuse:i32,
    max_bounce:i32)->bool{
    vertex_count>0
        &&transmission+vertex_count-1<max_transmission
        &&diffuse+1<max_diffuse
        &&bounce+vertex_count<max_bounce}
/// Fixed-direction lights: distant, or zero-spread area lights.
pub fn mnee_light_fixed_direction(light_t:f32,light_type:i32,
    area_tan_half_spread:f32)->bool{
    light_t==f32::MAX
        ||(light_type==LIGHT_AREA&&area_tan_half_spread==0.0)}
/// Seed-hit acceptance: caster, triangle, smooth normals, refractive
/// closure present; slot limit enforced by caller count.
pub fn mnee_seed_hit_ok(object_flags:u32,prim_type:i32,shader:i32,
    found_refractive:bool,vertex_count:usize)
    ->Result<(),ShaderEvalResult>{
    if object_flags&SD_OBJECT_CAUSTICS_CASTER==0{
        return Ok(());} // not a caster: ignored, not an error
    if vertex_count>=MNEE_MAX_CAUSTIC_CASTERS{
        return Err(ShaderEvalResult::Empty);}
    if prim_type&PRIMITIVE_TRIANGLE==0{
        return Err(ShaderEvalResult::Empty);}
    if shader&SHADER_SMOOTH_NORMAL==0{
        return Err(ShaderEvalResult::Empty);}
    if !found_refractive{return Err(ShaderEvalResult::Empty);}
    Ok(())}
pub fn mnee_eta(backfacing:bool,ior:f32)->f32{
    if backfacing{1.0/ior}else{ior}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn mat22_ops(){
   let m=[2.0,0.0,0.0,4.0];
   assert_eq!(mat22_determinant(m),8.0);
   let(inv,det)=mat22_inverse(m);
   assert_eq!(det,8.0);
   assert_eq!(mat22_mult(m,inv),[1.0,0.0,0.0,1.0]);
   assert_eq!(mat22_inverse([0.0;4]).1,0.0);
   assert_eq!(mat22_mult_vec(m,[1.0,1.0]),[2.0,4.0]);}
 #[test]fn vertex_setup_flat(){
   let v=mnee_setup_manifold_vertex(
       [[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],
       [[0.0,0.0,1.0];3],0.25,0.25,0,1.5,[0.0;2],
       1,2,3,0,[0.25,0.25,0.0]);
   assert_eq!(v.ng,[0.0,0.0,1.0]);
   assert_eq!(v.n,[0.0,0.0,1.0]);
   assert!((length(v.dp_du)-1.0).abs()<1e-6);
   assert_eq!(v.b,[1.0,0.0,0.0,1.0]);}
 #[test]fn sample_dh_and_limits(){
   let h=mnee_sample_bsdf_dh(false,0.1,0.1,0.0,0.0);
   assert_eq!(h,[0.0,0.0]);
   let h=mnee_sample_bsdf_dh(true,0.1,0.1,0.5,0.25);
   assert!(h[0].abs()<1e-6&&h[1]>0.0);
   assert!(mnee_bounce_limits_ok(0,0,0,2,12,4,12));
   assert!(!mnee_bounce_limits_ok(11,0,0,2,12,4,12));
   assert!(mnee_light_fixed_direction(f32::MAX,0,1.0));
   assert!(mnee_light_fixed_direction(5.0,LIGHT_AREA,0.0));
   assert_eq!(mnee_geometry_term([0.0,0.0,1.0],1.0,
       [0.0,0.0,1.0],10.0),2.0);}}
