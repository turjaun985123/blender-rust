//! Volume shading: octree segment tracing, null-scattering and
//! ray-marching integration, equiangular/distance MIS sampling,
//! emission, direct/indirect scatter events.
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/shade_volume.h`;
//! kernel logic over stand-ins, constants checked against the original.
pub const ORIGINAL_PATH:&str="intern/cycles/kernel/integrator/shade_volume.h";
pub const ORIGINAL_LINES:u32=3053;
pub const STATUS:&str="written-partial: overlapping-octree setup/advance \
    across the full volume stack, path-guiding reservoir integration, \
    and direct-light shadow-path branching are stand-in callbacks; \
    core sampling/transmittance/octree-segment math is written";
pub type Vec3=[f32;3];pub type Spectrum=[f32;3];
pub const OVERLAP_EXP:f32=5e-4;
pub const VOLUME_MAX_STEPS:i32=1024;
pub const MANTISSA_BITS:u8=23;
pub const VOLUME_OCTREE_MAX_DEPTH:u32=7;
pub const VOLUME_THROUGHPUT_EPSILON:f32=1e-6;
pub const VOLUME_SAMPLE_PDF_CUTOFF:f32=1e-8;
pub const SR_EXTINCTION:u32=1<<7;pub const SR_SCATTER:u32=1<<8;
pub const SR_EMISSION:u32=1<<2;pub const SR_CACHE_MISS:u32=1<<1;
pub const FLAG_EXTINCTION:u32=1<<26;
pub const FLAG_TERMINATE_IN_NEXT_VOLUME:u32=1<<11;
pub const FLAG_VOLUME_PRIMARY_TRANSMIT:u32=1<<24;
pub const PRNG_BOUNCE_NUM:u16=16;
pub const PRNG_VOLUME_PHASE:i32=3;pub const PRNG_VOLUME_RESERVOIR:i32=4;
pub const PRNG_VOLUME_SCATTER_DISTANCE:i32=5;
pub const PRNG_VOLUME_EXPANSION_ORDER:i32=6;
pub const PRNG_VOLUME_SHADE_OFFSET:i32=7;
pub const OBJECT_NONE:i32=-1;pub const SHADER_NONE:i32=-1;
pub const PRIM_NONE:i32=-1;
pub const LIGHT_POINT:i32=0;pub const LIGHT_SPOT:i32=4;
pub const LIGHT_AREA:i32=3;pub const LIGHT_TRIANGLE:i32=5;
pub const K_INTERSECT_CLOSEST:u32=2;pub const K_SHADE_VOLUME:u32=13;
pub const K_SHADE_VOLUME_RAY_MARCHING:u32=14;
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale3(a:Vec3,k:f32)->Vec3{[a[0]*k,a[1]*k,a[2]*k]}
pub fn mul(a:Spectrum,b:Spectrum)->Spectrum{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn is_zero(s:Spectrum)->bool{s.iter().all(|&c|c==0.0)}
pub fn exp_neg(s:Spectrum)->Spectrum{
    [(-s[0]).exp(),(-s[1]).exp(),(-s[2]).exp()]}
pub fn reduce_max(s:Spectrum)->f32{s[0].max(s[1]).max(s[2])}
pub fn saturate(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn power_heuristic(a:f32,b:f32)->f32{
    let(a2,b2)=(a*a,b*b);
    if a2+b2>0.0{a2/(a2+b2)}else{0.0}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum VolumeIntegrateEvent{Scattered=0,Attenuated=1,Missed=2,
    CacheMiss=3}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum VolumeSampleMethod{None=0,Distance=1,Equiangular=2,Mis=3}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Interval{pub min:f32,pub max:f32}
impl Interval{
    pub fn new(min:f32,max:f32)->Self{Self{min,max}}
    pub fn length(&self)->f32{self.max-self.min}
    pub fn is_empty(&self)->bool{self.max<=self.min}
    pub fn contains(&self,t:f32)->bool{t>=self.min&&t<=self.max}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Extrema{pub min:f32,pub max:f32}
impl Extrema{
    pub fn range(&self)->f32{self.max-self.min}
    pub fn merge(self,other:Extrema)->Extrema{Extrema{
        min:self.min.min(other.min),max:self.max.max(other.max)}}
    pub fn merge_value(self,v:f32)->Extrema{
        self.merge(Extrema{min:v,max:v})}}
impl std::ops::Add for Extrema{type Output=Extrema;
    fn add(self,o:Extrema)->Extrema{Extrema{
        min:self.min+o.min,max:self.max+o.max}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct VolumeIntegrateResult{
    pub direct_scatter:bool,pub direct_throughput:Spectrum,
    pub direct_t:f32,pub indirect_scatter:bool,
    pub indirect_throughput:Spectrum,pub indirect_t:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct VolumeShaderCoefficients{pub sigma_t:Spectrum,
    pub sigma_s:Spectrum,pub emission:Spectrum}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct EquiangularCoefficients{pub p:Vec3,pub t_range:Interval}
/// Extinction evaluation forces the extinction path flag so phase and
/// emission work is skipped.
pub fn volume_shader_eval_extinction(runtime_flag:u32,
    extinction:Spectrum)->Spectrum{
    if runtime_flag&SR_EXTINCTION!=0{extinction}else{[0.0;3]}}
/// Assemble coefficients from closure weights; false when the shader
/// has no volume closure at all.
pub fn volume_shader_sample(runtime_flag:u32,extinction:Spectrum,
    emission:Spectrum,volume_closure_weights:&[Spectrum])
    ->Option<VolumeShaderCoefficients>{
    if runtime_flag&(SR_EXTINCTION|SR_SCATTER|SR_EMISSION)==0{
        return None;}
    let mut sigma_s=[0.0;3];
    if runtime_flag&SR_SCATTER!=0{
        for w in volume_closure_weights{
            sigma_s=add(sigma_s,*w);}}
    Some(VolumeShaderCoefficients{
        sigma_t:if runtime_flag&SR_EXTINCTION!=0{extinction}
                else{[0.0;3]},
        sigma_s,
        emission:if runtime_flag&SR_EMISSION!=0{emission}
                 else{[0.0;3]}})}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Dimension{X=1,Y=2,Z=4}
/// Hierarchical DDA state over the volume octree, in [1,2) octree
/// space with ray direction mirrored to all-negative.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct OctreeTracing{
    pub node:Option<usize>,pub t:Interval,pub ray_p:Vec3,
    pub ray_d:Vec3,pub current_p:[u32;3],
    pub entry:(i32,i32),pub scale:u8,pub next_scale:u8,
    pub octant_mask:u8,pub no_overlap:bool,pub sigma:Extrema}
impl OctreeTracing{
    pub fn new(tmin:f32)->Self{Self{node:None,
        t:Interval::new(tmin,f32::MAX),ray_p:[0.0;3],ray_d:[0.0;3],
        current_p:[0;3],entry:(OBJECT_NONE,SHADER_NONE),
        scale:MANTISSA_BITS,next_scale:0,octant_mask:0,
        no_overlap:false,sigma:Extrema{min:0.0,max:0.0}}}
    /// Convert object-space ray into octree space; false when the
    /// octree is degenerate or the ray is leaving it.
    pub fn to_octree_space(&mut self,p:Vec3,d:Vec3,scale:Vec3,
        translation:Vec3)->bool{
        if !scale.iter().all(|c|c.is_finite()){return false;}
        let start=add(p,scale3(d,self.t.min));
        let mut local_p=[start[0]*scale[0]+translation[0],
                         start[1]*scale[1]+translation[1],
                         start[2]*scale[2]+translation[2]];
        let mut ray_d=[d[0]*scale[0],d[1]*scale[1],d[2]*scale[2]];
        self.octant_mask=0;
        for i in 0..3{
            if ray_d[i]>0.0{
                self.octant_mask|=1<<i;
                local_p[i]=3.0-local_p[i];}
            local_p[i]=local_p[i].min(1.9999999);
            self.current_p[i]=local_p[i].to_bits();
            ray_d[i]=-ray_d[i].abs();}
        self.ray_d=ray_d;
        self.ray_p=sub(local_p,scale3(ray_d,self.t.min));
        local_p.iter().all(|&c|c>1.0)}
    pub fn floor_pos(&self)->Vec3{
        let mask=!0u32<<self.scale;
        [f32::from_bits(self.current_p[0]&mask),
         f32::from_bits(self.current_p[1]&mask),
         f32::from_bits(self.current_p[2]&mask)]}
    fn find_next_pos(&mut self,bbox_min:Vec3,t:Vec3,tmax:f32){
        let half_size=1.0/((2<<VOLUME_OCTREE_MAX_DEPTH)as f32);
        let mut next_p=[0u32;3];
        for i in 0..3{
            let coord=if t[i]==tmax{bbox_min[i]-half_size}
                      else{self.ray_d[i]*tmax+self.ray_p[i]};
            next_p[i]=coord.to_bits();}
        let diff=(self.current_p[0]^next_p[0])
            |(self.current_p[1]^next_p[1])
            |(self.current_p[2]^next_p[2]);
        self.current_p=next_p;
        self.next_scale=(32-diff.leading_zeros())as u8;}
    /// Intersect the three back faces of the current voxel.
    pub fn ray_voxel_intersect(&mut self,ray_tmax:f32)->f32{
        let bbox_min=self.floor_pos();
        let mut t=[f32::MAX;3];
        for i in 0..3{
            let ti=(bbox_min[i]-self.ray_p[i])/self.ray_d[i];
            if ti>self.t.min{t[i]=ti;}}
        let tmax=t[0].min(t[1]).min(t[2]);
        self.find_next_pos(bbox_min,t,tmax);
        tmax.min(ray_tmax)}
    pub fn get_octant(&self)->usize{
        let x=((self.current_p[0]>>self.scale)&1)as u8;
        let y=(((self.current_p[1]>>self.scale)&1)as u8)<<1;
        let z=(((self.current_p[2]>>self.scale)&1)as u8)<<2;
        ((x|y|z)^self.octant_mask)as usize}}
pub fn volume_node_is_leaf(first_child:i32)->bool{first_child==-1}
/// Descend to the leaf containing current_p.
pub fn volume_voxel_get(octree:&mut OctreeTracing,
    first_child:&dyn Fn(usize)->i32){
    while let Some(node)=octree.node{
        let fc=first_child(node);
        if volume_node_is_leaf(fc){break;}
        octree.scale-=1;
        octree.node=Some((fc as usize)+octree.get_octant());}}
/// Extrema estimate by sampling: 1 sample homogeneous, 4 otherwise,
/// with the heterogeneous majorant inflated (max(0.5, 1.5x)).
pub fn volume_estimate_extrema(homogeneous:bool,t:Interval,
    shade_offset_rand:f32,eval:&dyn Fn(f32)->f32)->Extrema{
    let samples=if homogeneous{1}else{4};
    let shade_offset=if homogeneous{0.5}else{shade_offset_rand};
    let step=t.length()/samples as f32;
    let mut extrema=Extrema{min:f32::MAX,max:-f32::MAX};
    for i in 0..samples{
        let shade_t=t.min+(shade_offset+i as f32)*step;
        extrema=extrema.merge_value(eval(shade_t));}
    if !homogeneous{
        extrema.max=0.5f32.max(extrema.max*1.5);}
    extrema}
/// Baked extrema unless a light-path node forces runtime estimation
/// (camera rays always use baked).
pub fn volume_object_get_extrema(camera_ray:bool,
    has_light_path_node:bool,baked:Extrema,density:f32,
    estimate:&dyn Fn()->Extrema)->Extrema{
    if camera_ray||!has_light_path_node{
        Extrema{min:baked.min*density,max:baked.max*density}}
    else{estimate()}}
/// Find the octree root for an entry, searching backwards when one
/// object has several shaders.
pub fn volume_find_octree_root(roots_shader:&[i32],start:usize,
    shader:i32)->Option<usize>{
    let mut root=start;
    loop{
        if *roots_shader.get(root)?==shader{return Some(root);}
        if root==0{return None;}
        root-=1;}}
/// Advance-shadow segment merging: keep advancing until the majorant
/// optical depth over the merged segment reaches one.
pub fn volume_octree_advance_shadow_needed(t:Interval,
    sigma:Extrema)->bool{
    t.is_empty()||sigma.range()*t.length()<1.0}
/// Telescoping transmittance estimator parameters: biased sample
/// count k and debiasing order count N (power of two, geometric
/// r=0.9, cut-off 4).
pub fn volume_transmittance_params(sigma_c:f32,ray_length:f32,
    rand:f32)->(i32,i32,f32){
    let expected=sigma_c*ray_length;
    let k=(expected.round()as i32).clamp(1,VOLUME_MAX_STEPS);
    if sigma_c==0.0{return(k,1,1.0);}
    let r=0.9f32;
    // Geometric draw truncated at cut_off=4.
    let mut order=0i32;
    let mut pmf=1.0-r;
    let mut cdf=pmf;
    while rand>cdf&&order<4{
        order+=1;pmf*=r;cdf+=pmf;}
    (k,1<<order,pmf)}
/// Transmittance over a segment from extinction evaluations at
/// stratified positions (biased estimator when N=1, debiased else).
pub fn volume_transmittance(sigma_c:f32,t:Interval,rand:f32,
    shade_offset:f32,eval_extinction:&dyn Fn(f32)->Spectrum)
    ->Spectrum{
    let ray_length=t.length();
    let(k,n,pmf)=volume_transmittance_params(sigma_c,ray_length,rand);
    let samples=n*k;
    let step=ray_length/samples as f32;
    if n==1{
        let mut tau=[0.0;3];
        for i in 0..k{
            let shade_t=t.max.min(t.min+(shade_offset+i as f32)*step);
            tau=add(tau,eval_extinction(shade_t));}
        return if is_zero(tau){[1.0;3]}
               else{exp_neg(scale3(tau,step))};}
    let mut tau_j=[[0.0;3];2];
    let mut tau_j1=[0.0;3];
    let mut t_k=[0.0;3];
    for nn in 0..n{
        let mut tau_k=[0.0;3];
        for i in 0..k{
            let s=i*n+nn;
            let shade_t=t.max.min(
                t.min+(shade_offset+s as f32)*step);
            let tau=scale3(eval_extinction(shade_t),step);
            tau_k=add(tau_k,scale3(tau,n as f32));
            tau_j[(s%2)as usize]=
                add(tau_j[(s%2)as usize],scale3(tau,2.0));
            tau_j1=add(tau_j1,tau);}
        t_k=add(t_k,exp_neg(tau_k));}
    t_k=scale3(t_k,1.0/n as f32);
    let t_j=scale3(add(exp_neg(tau_j[0]),exp_neg(tau_j[1])),0.5);
    let t_j1=exp_neg(tau_j1);
    add(t_k,scale3(sub(t_j1,t_j),1.0/pmf))}
/// Homogeneous shadow attenuation: exp(-extinction * length).
pub fn volume_color_transmittance(extinction:Spectrum,length:f32)
    ->Spectrum{exp_neg(scale3(extinction,length))}
pub fn volume_shadow_homogeneous(throughput:Spectrum,
    extinction:Spectrum,tmin:f32,tmax:f32)->Spectrum{
    if is_zero(extinction){throughput}
    else{mul(throughput,
             volume_color_transmittance(extinction,tmax-tmin))}}
fn equiangular_geometry(ray_p:Vec3,ray_d:Vec3,
    coeffs:&EquiangularCoefficients)->(f32,f32){
    let delta=dot(sub(coeffs.p,ray_p),ray_d);
    let d=length(sub(sub(coeffs.p,ray_p),scale3(ray_d,delta)));
    (delta,d)}
/// Equiangular distance sample toward a light point.
pub fn volume_equiangular_sample(ray_p:Vec3,ray_d:Vec3,
    coeffs:&EquiangularCoefficients,xi:f32)->(f32,f32){
    let(delta,d)=equiangular_geometry(ray_p,ray_d,coeffs);
    if d==0.0{return(0.0,0.0);}
    let(tmin,tmax)=(coeffs.t_range.min,coeffs.t_range.max);
    let theta_a=(tmin-delta).atan2(d);
    let theta_b=(tmax-delta).atan2(d);
    let theta_d=theta_b-theta_a;
    if theta_d<1e-6{
        let pdf=if tmax>tmin{1.0/(tmax-tmin)}else{0.0};
        return(tmin+(tmax-tmin)*xi,pdf);}
    let t_=d*(xi*theta_b+(1.0-xi)*theta_a).tan();
    let pdf=d/(theta_d*(d*d+t_*t_));
    ((delta+t_).clamp(tmin,tmax),pdf)}
pub fn volume_equiangular_pdf(ray_p:Vec3,ray_d:Vec3,
    coeffs:&EquiangularCoefficients,sample_t:f32)->f32{
    let(delta,d)=equiangular_geometry(ray_p,ray_d,coeffs);
    if d==0.0{return 0.0;}
    let(tmin,tmax)=(coeffs.t_range.min,coeffs.t_range.max);
    let theta_d=(tmax-delta).atan2(d)-(tmin-delta).atan2(d);
    if theta_d<1e-6{
        return if tmax>tmin{1.0/(tmax-tmin)}else{0.0};}
    let t_=sample_t-delta;
    d/(theta_d*(d*d+t_*t_))}
/// Direct-light segment validity by light type; point/distant lights
/// see the whole segment.
pub fn volume_valid_direct_ray_segment(light_type:i32,light_t:f32,
    t_range:Interval,typed_check:&dyn Fn()->bool)->bool{
    match light_type{
        LIGHT_SPOT|LIGHT_AREA|LIGHT_TRIANGLE=>typed_check(),
        _=>{debug_assert!(light_type==LIGHT_POINT
                          ||light_t==f32::MAX);
            !t_range.is_empty()}}}
/// Integrated emission over a step, Taylor-expanded near zero
/// optical depth (threshold 1e-5).
pub fn volume_emission_integrate(coeff:&VolumeShaderCoefficients,
    runtime_flag:u32,t:f32)->Spectrum{
    let mut emission=coeff.emission;
    if runtime_flag&SR_EXTINCTION!=0{
        for i in 0..3{
            let od=coeff.sigma_t[i]*t;
            emission[i]*=if od>1e-5{
                (1.0-(-od).exp())/coeff.sigma_t[i]}
            else{t*(1.0-0.5*od)};}}
    else{emission=scale3(emission,t);}
    emission}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct VolumeIntegrateState{
    pub rscatter:f32,pub direct_sample_method:VolumeSampleMethod,
    pub distance_pdf:f32,pub equiangular_pdf:f32,pub sigma_max:f32,
    pub transmittance:f32,pub t:f32,pub optical_depth:f32,
    pub step:u16,pub use_mis:bool,pub scatter_prob:f32,
    pub majorant_scale:f32,pub direct_rr_scale:f32,
    pub emission:Spectrum,pub dt:f32,pub sample_dt:f32}
impl Default for VolumeIntegrateState{fn default()->Self{Self{
    rscatter:0.0,direct_sample_method:VolumeSampleMethod::None,
    distance_pdf:0.0,equiangular_pdf:0.0,sigma_max:0.0,
    transmittance:1.0,t:0.0,optical_depth:0.0,step:0,use_mis:false,
    scatter_prob:1.0,majorant_scale:1.0,direct_rr_scale:1.0,
    emission:[0.0;3],dt:0.0,sample_dt:0.0}}}
/// Init: MIS splits rscatter into distance/equiangular halves.
pub fn volume_integrate_state_init(method:VolumeSampleMethod,
    rscatter:f32,tmin:f32)->VolumeIntegrateState{
    let mut s=VolumeIntegrateState{t:tmin,
        direct_sample_method:method,rscatter,
        use_mis:method==VolumeSampleMethod::Mis,
        ..Default::default()};
    if s.use_mis{
        if rscatter<0.5{
            s.direct_sample_method=VolumeSampleMethod::Distance;
            s.rscatter*=2.0;}
        else{s.rscatter=(rscatter-0.5)*2.0;
             s.direct_sample_method=
                 VolumeSampleMethod::Equiangular;}}
    s}
pub fn volume_integrate_result_init(method:VolumeSampleMethod,
    throughput:Spectrum)->VolumeIntegrateResult{
    VolumeIntegrateResult{
        direct_throughput:if method==VolumeSampleMethod::None{
            [0.0;3]}else{throughput},
        indirect_throughput:throughput,..Default::default()}}
/// Exponential free-flight sample.
pub fn sample_exponential(r:f32,sigma:f32)->f32{
    if sigma>0.0{-(1.0-r).ln()/sigma}else{f32::MAX}}
/// Indirect advance within a segment; crossing the equiangular direct
/// position records direct throughput/pdf. Returns true when the
/// sampled position leaves the segment.
pub fn volume_indirect_scatter_advance(segment:Interval,
    sigma_max_raw:f32,equiangular:bool,
    state:&mut VolumeIntegrateState,
    result:&mut VolumeIntegrateResult)->(bool,f32){
    let sigma_max=sigma_max_raw*state.majorant_scale;
    let residual=(segment.max-state.t)*sigma_max;
    if sigma_max==0.0{return(true,residual);}
    state.dt=sample_exponential(state.rscatter,sigma_max);
    state.t+=state.dt;
    if equiangular&&segment.contains(result.direct_t)
        &&state.t>result.direct_t&&!result.direct_scatter{
        result.direct_scatter=true;
        result.direct_throughput=scale3(result.indirect_throughput,
            state.transmittance*state.direct_rr_scale);
        state.sample_dt=result.direct_t-state.t+state.dt;
        state.distance_pdf=state.transmittance*sigma_max;
        state.sigma_max=sigma_max;}
    (state.t>segment.max,residual)}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct VolumeSampleCandidate{pub t:f32,pub weight:f32,
    pub distance_pdf:f32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct VolumeSampleReservoir{pub candidate:VolumeSampleCandidate,
    pub total_weight:f32,pub rand:f32}
impl VolumeSampleReservoir{
    pub fn new(rand:f32)->Self{Self{
        candidate:VolumeSampleCandidate{t:0.0,weight:0.0,
            distance_pdf:0.0},total_weight:0.0,rand}}
    /// Weighted reservoir update; returns acceptance.
    pub fn update(&mut self,candidate:VolumeSampleCandidate,
        weight:f32)->bool{
        if !(weight>0.0){return false;}
        self.total_weight+=weight;
        let thresh=weight/self.total_weight;
        if self.rand<thresh{
            self.candidate=candidate;
            self.rand/=thresh;
            true}
        else{self.rand=(self.rand-thresh)/(1.0-thresh);false}}
    pub fn is_empty(&self)->bool{self.total_weight==0.0}}
/// Scatter probability from guided luminance ratio, clamped 0.9999;
/// majorant scale derived to hit that probability.
pub fn volume_scatter_probability(l_volume:f32,l_scattered:f32,
    optical_depth:f32)->(f32,f32){
    if l_volume==0.0{return(0.5,1.0);}
    let mut prob=(l_scattered/l_volume).min(0.9999);
    let mut scale=if optical_depth==0.0{1.0}
        else{-(1.0-prob).ln()/optical_depth};
    if scale<1.0{
        scale=1.0;
        prob/=1.0-(-optical_depth).exp();}
    else{prob=1.0;}
    (prob,scale)}
/// Stop when both throughputs vanished (RR) or both scatters found.
pub fn volume_integrate_should_stop(
    result:&VolumeIntegrateResult)->bool{
    if is_zero(result.indirect_throughput)
        &&is_zero(result.direct_throughput){return true;}
    result.direct_scatter&&result.indirect_scatter}
/// RR only considered at/below the 0.05 throughput threshold.
pub fn volume_rr_threshold(indirect_throughput:Spectrum)->f32{
    reduce_max([indirect_throughput[0].abs(),
                indirect_throughput[1].abs(),
                indirect_throughput[2].abs()])}
/// Null-event coefficients: majorant is at least the largest
/// extinction channel; albedo uses safe divide with fallback 1.
pub fn volume_null_event_coefficients(sigma_t:Spectrum,
    sigma_max:f32)->(Spectrum,f32){
    let majorant=reduce_max(sigma_t).max(sigma_max);
    ([majorant-sigma_t[0],majorant-sigma_t[1],
      majorant-sigma_t[2]],majorant)}
pub fn volume_albedo(coeff:&VolumeShaderCoefficients)->Spectrum{
    let mut a=[1.0;3];
    for i in 0..3{
        if coeff.sigma_t[i]!=0.0{
            a[i]=coeff.sigma_s[i]/coeff.sigma_t[i];}}
    a}
/// Homogeneous scatter distance/pdf by channel: returns
/// (t, transmittance) for the sampled channel.
pub fn volume_homogeneous_sample(sigma_t:f32,rscatter:f32,
    ray_length:f32)->(f32,f32,bool){
    let transmittance=(-sigma_t*ray_length).exp();
    if 1.0-rscatter>=transmittance&&sigma_t>0.0{
        let t=-(1.0-rscatter).ln()/sigma_t;
        if t<ray_length{return(t,transmittance,true);}}
    (ray_length,transmittance,false)}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct VolumeStep{pub step_size:f32,pub shade_offset:f32,
    pub offset:f32}
/// Ray-marching step: homogeneous volumes take one step.
pub fn volume_step_init(object_step_size:f32,ray_length:f32,
    shade_rand:f32,offset_rand:f32)->VolumeStep{
    if object_step_size==f32::MAX{
        VolumeStep{step_size:ray_length,shade_offset:0.0,offset:1.0}}
    else{VolumeStep{step_size:object_step_size,
        shade_offset:shade_rand,offset:offset_rand}}}
pub fn volume_ray_marching_advance(step:i32)->bool{
    step<=VOLUME_MAX_STEPS}
/// Direct-light sample method choice: no light, no direct; distant
/// lights force distance sampling.
pub fn volume_direct_sample_method(has_light:bool,light_t:f32,
    stack_method:VolumeSampleMethod)->VolumeSampleMethod{
    if !has_light{return VolumeSampleMethod::None;}
    if light_t!=f32::MAX{stack_method}
    else{VolumeSampleMethod::Distance}}
/// Event from integration result and termination flag.
pub fn volume_integrate_event(result:&VolumeIntegrateResult,
    terminate_in_volume:bool,cache_miss:bool)->VolumeIntegrateEvent{
    if cache_miss{return VolumeIntegrateEvent::CacheMiss;}
    if terminate_in_volume&&!result.indirect_scatter{
        return VolumeIntegrateEvent::Missed;}
    if result.indirect_scatter{VolumeIntegrateEvent::Scattered}
    else{VolumeIntegrateEvent::Attenuated}}
/// Ray tmax for volume shading: hit distance or unbounded; primary
/// transmit flag set on camera rays through volume.
pub fn integrator_shade_volume_setup(isect_prim:i32,isect_t:f32,
    camera_ray:bool,path_flag:&mut u32)->f32{
    if camera_ray{*path_flag|=FLAG_VOLUME_PRIMARY_TRANSMIT;}
    if isect_prim!=PRIM_NONE{isect_t}else{f32::MAX}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AfterVolumeOutcome{CacheMiss{current_kernel:u32},
    IntersectNextAfterVolume,Terminate}
pub fn integrator_next_kernel_after_shade_volume(
    event:VolumeIntegrateEvent,current_kernel:u32)
    ->AfterVolumeOutcome{
    match event{
        VolumeIntegrateEvent::CacheMiss=>
            AfterVolumeOutcome::CacheMiss{current_kernel},
        VolumeIntegrateEvent::Missed|VolumeIntegrateEvent::Attenuated=>
            AfterVolumeOutcome::IntersectNextAfterVolume,
        VolumeIntegrateEvent::Scattered=>
            AfterVolumeOutcome::IntersectNextAfterVolume}}
pub fn integrator_shade_volume(event:VolumeIntegrateEvent)
    ->AfterVolumeOutcome{
    integrator_next_kernel_after_shade_volume(event,K_SHADE_VOLUME)}
pub fn integrator_shade_volume_ray_marching(
    event:VolumeIntegrateEvent)->AfterVolumeOutcome{
    integrator_next_kernel_after_shade_volume(
        event,K_SHADE_VOLUME_RAY_MARCHING)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn octree_space_and_octant(){
   let mut o=OctreeTracing::new(0.0);
   assert!(o.to_octree_space([0.5;3],[0.0,0.0,1.0],
       [1.0;3],[1.0;3]));
   assert_eq!(o.octant_mask,4);
   assert!(o.ray_d[2]<0.0);
   assert_eq!(volume_node_is_leaf(-1),true);
   assert_eq!(volume_find_octree_root(&[3,5,5],2,3),Some(0));}
 #[test]fn equiangular_and_emission(){
   let coeffs=EquiangularCoefficients{p:[0.0,1.0,5.0],
       t_range:Interval::new(0.0,10.0)};
   let(t,pdf)=volume_equiangular_sample([0.0;3],[0.0,0.0,1.0],
       &coeffs,0.5);
   assert!((t-5.0).abs()<1e-4);
   assert!(pdf>0.0);
   let pdf2=volume_equiangular_pdf([0.0;3],[0.0,0.0,1.0],
       &coeffs,t);
   assert!((pdf-pdf2).abs()<1e-6);
   let coeff=VolumeShaderCoefficients{sigma_t:[0.0;3],
       sigma_s:[0.0;3],emission:[2.0;3]};
   assert_eq!(volume_emission_integrate(&coeff,SR_EXTINCTION,3.0),
              [6.0;3]);}
 #[test]fn transmittance_and_reservoir(){
   let t=volume_transmittance(0.0,Interval::new(0.0,2.0),0.5,0.5,
       &|_|[0.5;3]);
   assert!((t[0]-(-1.0f32).exp()).abs()<1e-5);
   let mut r=VolumeSampleReservoir::new(0.1);
   assert!(r.update(VolumeSampleCandidate{t:1.0,weight:1.0,
       distance_pdf:0.5},1.0));
   assert!(!r.is_empty());
   let s=volume_integrate_state_init(VolumeSampleMethod::Mis,
       0.75,0.0);
   assert_eq!(s.direct_sample_method,
              VolumeSampleMethod::Equiangular);
   assert_eq!(s.rscatter,0.5);}}
