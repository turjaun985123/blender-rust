// Rust equivalent of upstream `source/blender/draw/intern/draw_view.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_view.hh";
pub const ORIGINAL_LINES: u32 = 275;
pub const STATUS: &str = "written-partial: GPU UBO upload, visibility compute dispatch and default-view global are local stand-ins";

use std::sync::atomic::{AtomicU32, Ordering};

pub const DRW_VIEW_MAX: usize = 64;
pub const RV3D_ORTHO: i8 = 0;
pub const RV3D_PERSP: i8 = 1;
pub const RV3D_CAMOB: i8 = 2;

pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
/// Column-major 4x4 matrix: `m[col][row]`, matching the upstream indexing.
pub type Float4x4 = [[f32; 4]; 4];

pub fn identity() -> Float4x4 {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}
pub fn mat_mul(a: &Float4x4, b: &Float4x4) -> Float4x4 {
    let mut r = [[0.0f32;4];4];
    for c in 0..4 { for row in 0..4 { r[c][row] = (0..4).map(|k| a[k][row]*b[c][k]).sum(); } }
    r
}
pub fn mat_inverse(m: &Float4x4) -> Option<Float4x4> {
    // Gauss-Jordan on rows.
    let mut a = [[0.0f64;8];4];
    for row in 0..4 { for col in 0..4 { a[row][col]=m[col][row] as f64; } a[row][4+row]=1.0; }
    for col in 0..4 {
        let piv = (col..4).max_by(|&x,&y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())?;
        if a[piv][col].abs() < 1e-12 { return None; }
        a.swap(col,piv);
        let d=a[col][col];
        for j in 0..8 { a[col][j]/=d; }
        for row in 0..4 { if row!=col { let f=a[row][col]; for j in 0..8 { a[row][j]-=f*a[col][j]; } } }
    }
    let mut r=[[0.0f32;4];4];
    for row in 0..4 { for col in 0..4 { r[col][row]=a[row][4+col] as f32; } }
    Some(r)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectBounds { pub sphere: Float4, pub box_min: Float3, pub box_max: Float3 }
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectInfos { pub object_to_world: Float4x4, pub resource_id: u32 }
#[derive(Clone, Copy, Debug)]
pub struct ViewMatrices {
    pub viewmat: Float4x4, pub viewinv: Float4x4,
    pub winmat: Float4x4, pub wininv: Float4x4,
}
impl Default for ViewMatrices {
    fn default() -> Self { let i=identity(); Self{viewmat:i,viewinv:i,winmat:i,wininv:i} }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ViewCullingData {
    pub frustum_planes: [Float4;6],
    pub frustum_corners: [Float3;8],
    pub bound_sphere: Float4,
}

/// Local stand-in for a GPU uniform array buffer.
#[derive(Clone, Debug)]
pub struct UniformArrayBuffer<T: Clone, const N: usize> { pub data: Vec<T>, pub dirty: bool }
impl<T: Clone + Default, const N: usize> UniformArrayBuffer<T,N> {
    pub fn new() -> Self { Self{data: vec![T::default(); N], dirty:true} }
    pub fn push_update(&mut self) { self.dirty=false; }
}
impl<T: Clone, const N: usize> std::ops::Index<usize> for UniformArrayBuffer<T,N> {
    type Output=T; fn index(&self,i:usize)->&T{&self.data[i]}
}
impl<T: Clone, const N: usize> std::ops::IndexMut<usize> for UniformArrayBuffer<T,N> {
    fn index_mut(&mut self,i:usize)->&mut T{self.dirty=true; &mut self.data[i]}
}
pub type ObjectBoundsBuf = Vec<ObjectBounds>;
pub type ObjectInfosBuf = Vec<ObjectInfos>;
pub type VisibilityBuf = Vec<u32>;

static GLOBAL_SYNC_COUNTER: AtomicU32 = AtomicU32::new(0);

pub struct View {
    sync_counter: u32,
    pub data: UniformArrayBuffer<ViewMatrices, DRW_VIEW_MAX>,
    pub culling: UniformArrayBuffer<ViewCullingData, DRW_VIEW_MAX>,
    pub data_freeze: UniformArrayBuffer<ViewMatrices, DRW_VIEW_MAX>,
    pub culling_freeze: UniformArrayBuffer<ViewCullingData, DRW_VIEW_MAX>,
    pub visibility_buf: VisibilityBuf,
    manager_fingerprint: u64,
    pub debug_name: String,
    view_len: usize,
    is_inverted: bool,
    do_visibility: bool,
    dirty: bool,
    frozen: bool,
    procedural: bool,
}

impl View {
    pub fn new(name: &str, view_len: usize, procedural: bool) -> Self {
        assert!(view_len <= DRW_VIEW_MAX);
        Self { sync_counter:0,
            data: UniformArrayBuffer::new(), culling: UniformArrayBuffer::new(),
            data_freeze: UniformArrayBuffer::new(), culling_freeze: UniformArrayBuffer::new(),
            visibility_buf: Vec::new(), manager_fingerprint:0,
            debug_name:name.to_string(), view_len, is_inverted:false,
            do_visibility:true, dirty:true, frozen:false, procedural }
    }
    pub fn view_len(&self)->usize{self.view_len}
    pub fn is_procedural(&self)->bool{self.procedural}
    pub fn is_dirty(&self)->bool{self.dirty}
    pub fn is_frozen(&self)->bool{self.frozen}
    pub fn visibility_test(&mut self, enable: bool){ self.do_visibility=enable; }
    pub fn do_visibility(&self)->bool{self.do_visibility}

    pub fn sync(&mut self, view_mat: &Float4x4, win_mat: &Float4x4, view_id: usize) {
        assert!(view_id < self.view_len);
        let viewinv = mat_inverse(view_mat).unwrap_or_else(identity);
        let wininv = mat_inverse(win_mat).unwrap_or_else(identity);
        // Inverted when the view matrix flips handedness.
        let det3 = view_mat[0][0]*(view_mat[1][1]*view_mat[2][2]-view_mat[1][2]*view_mat[2][1])
            - view_mat[1][0]*(view_mat[0][1]*view_mat[2][2]-view_mat[0][2]*view_mat[2][1])
            + view_mat[2][0]*(view_mat[0][1]*view_mat[1][2]-view_mat[0][2]*view_mat[1][1]);
        self.is_inverted = det3 < 0.0;
        self.data[view_id] = ViewMatrices{viewmat:*view_mat, viewinv, winmat:*win_mat, wininv};
        self.frustum_boundbox_calc(view_id);
        self.frustum_culling_planes_calc(view_id);
        self.frustum_culling_sphere_calc(view_id);
        self.sync_counter = GLOBAL_SYNC_COUNTER.fetch_add(1, Ordering::Relaxed)+1;
        self.manager_fingerprint = 0;
        self.dirty = false;
        self.data.push_update(); self.culling.push_update();
    }
    /// Matrices were written on the GPU externally; recompute culling from them.
    pub fn compute_procedural_bounds(&mut self) {
        for id in 0..self.view_len {
            self.frustum_boundbox_calc(id);
            self.frustum_culling_planes_calc(id);
            self.frustum_culling_sphere_calc(id);
        }
    }
    pub fn is_persp(&self, view_id: usize)->bool{
        assert!(view_id<self.view_len); self.data[view_id].winmat[3][3]==0.0
    }
    pub fn is_inverted(&self, view_id: usize)->bool{
        assert!(view_id<self.view_len); self.is_inverted
    }
    pub fn far_clip(&self, view_id: usize)->f32{
        let w=&self.data[view_id].winmat;
        if self.is_persp(view_id){ -w[3][2]/(w[2][2]+1.0) } else { -(w[3][2]-1.0)/w[2][2] }
    }
    pub fn near_clip(&self, view_id: usize)->f32{
        let w=&self.data[view_id].winmat;
        if self.is_persp(view_id){ -w[3][2]/(w[2][2]-1.0) } else { -(w[3][2]+1.0)/w[2][2] }
    }
    pub fn location(&self, view_id: usize)->Float3{
        let m=&self.data[view_id].viewinv; [m[3][0],m[3][1],m[3][2]]
    }
    pub fn forward(&self, view_id: usize)->Float3{
        let m=&self.data[view_id].viewinv; [m[2][0],m[2][1],m[2][2]]
    }
    pub fn viewmat(&self,id:usize)->&Float4x4{&self.data[id].viewmat}
    pub fn viewinv(&self,id:usize)->&Float4x4{&self.data[id].viewinv}
    pub fn winmat(&self,id:usize)->&Float4x4{&self.data[id].winmat}
    pub fn wininv(&self,id:usize)->&Float4x4{&self.data[id].wininv}
    pub fn persmat(&self,id:usize)->Float4x4{ mat_mul(&self.data[id].winmat,&self.data[id].viewmat) }

    pub fn screen_pixel_radius_static(wininv:&Float4x4, is_perspective:bool, extent:[i32;2])->f32{
        // Unproject the NDC x/y extents of one pixel and measure world size.
        let px = 2.0/extent[0].max(1) as f32;
        let py = 2.0/extent[1].max(1) as f32;
        let dx = [wininv[0][0]*px, wininv[0][1]*px, wininv[0][2]*px];
        let dy = [wininv[1][0]*py, wininv[1][1]*py, wininv[1][2]*py];
        let lx=(dx[0]*dx[0]+dx[1]*dx[1]+dx[2]*dx[2]).sqrt();
        let ly=(dy[0]*dy[0]+dy[1]*dy[1]+dy[2]*dy[2]).sqrt();
        let r=0.5*(lx+ly)*0.5;
        if is_perspective { r } else { r }
    }
    pub fn screen_pixel_radius(&self, extent:[i32;2], view_id:usize)->f32{
        Self::screen_pixel_radius_static(self.wininv(view_id), self.is_persp(view_id), extent)
    }
    pub fn visibility_word_per_draw(&self)->usize{
        if self.view_len==1 {0} else {(self.view_len+31)/32}
    }
    pub fn matrices_ubo_get(&mut self)->&mut UniformArrayBuffer<ViewMatrices,DRW_VIEW_MAX>{&mut self.data}
    pub fn frustum_planes_get(&self,id:usize)->[Float4;6]{self.culling[id].frustum_planes}
    pub fn frustum_corners_get(&self,id:usize)->[Float3;8]{self.culling[id].frustum_corners}
    pub fn has_computed_visibility(&self)->bool{self.manager_fingerprint!=0}
    pub fn fingerprint_get(&self)->u64{
        assert!(self.sync_counter!=0,"View should be synced at least once before use");
        self.sync_counter as u64
    }
    pub fn bind(&mut self){ self.data.push_update(); self.culling.push_update(); }
    pub fn freeze(&mut self, freeze:bool){
        self.frozen=freeze;
        if freeze {
            self.data_freeze.data.clone_from(&self.data.data);
            self.culling_freeze.data.clone_from(&self.culling.data);
        }
    }
    /// CPU visibility: bit per resource (single view) or words per draw (multi-view).
    pub fn compute_visibility(&mut self, bounds:&ObjectBoundsBuf, _infos:&ObjectInfosBuf,
                              resource_len:usize, debug_freeze:bool, fingerprint:u64){
        let words = if self.view_len==1 { (resource_len+31)/32 }
                    else { resource_len*self.visibility_word_per_draw() };
        self.visibility_buf = vec![0u32; words.max(1)];
        if !self.do_visibility {
            for w in &mut self.visibility_buf { *w=u32::MAX; }
        } else {
            let planes = if debug_freeze && self.frozen { self.culling_freeze[0].frustum_planes }
                         else { self.culling[0].frustum_planes };
            for (i,b) in bounds.iter().enumerate().take(resource_len) {
                let c=[b.sphere[0],b.sphere[1],b.sphere[2]]; let r=b.sphere[3];
                let visible = planes.iter().all(|p|
                    p[0]*c[0]+p[1]*c[1]+p[2]*c[2]+p[3] >= -r);
                if visible {
                    if self.view_len==1 { self.visibility_buf[i/32]|=1u32<<(i%32); }
                    else { let w=self.visibility_word_per_draw();
                           for v in 0..self.view_len { self.visibility_buf[i*w+v/32]|=1u32<<(v%32); } }
                }
            }
        }
        self.manager_fingerprint = if fingerprint==0 {1} else {fingerprint};
    }
    pub fn get_visibility_buffer(&mut self)->&mut VisibilityBuf{&mut self.visibility_buf}
    pub fn update_viewport_size(&mut self){ self.dirty=true; }

    fn frustum_boundbox_calc(&mut self, view_id:usize){
        // Unproject the 8 NDC corners through persmat inverse.
        let pers = self.persmat(view_id);
        let inv = mat_inverse(&pers).unwrap_or_else(identity);
        let mut corners=[[0.0f32;3];8];
        for i in 0..8 {
            let ndc=[if i&1!=0{1.0}else{-1.0}, if i&2!=0{1.0}else{-1.0},
                     if i&4!=0{1.0}else{-1.0}, 1.0];
            let mut p=[0.0f32;4];
            for row in 0..4 { p[row]=(0..4).map(|c| inv[c][row]*ndc[c]).sum(); }
            let w=if p[3]==0.0{1.0}else{p[3]};
            corners[i]=[p[0]/w,p[1]/w,p[2]/w];
        }
        self.culling[view_id].frustum_corners=corners;
    }
    fn frustum_culling_planes_calc(&mut self, view_id:usize){
        // Gribb-Hartmann extraction from persmat rows.
        let p=self.persmat(view_id);
        let row=|r:usize| [p[0][r],p[1][r],p[2][r],p[3][r]];
        let (r0,r1,r2,r3)=(row(0),row(1),row(2),row(3));
        let add=|a:Float4,b:Float4| [a[0]+b[0],a[1]+b[1],a[2]+b[2],a[3]+b[3]];
        let sub=|a:Float4,b:Float4| [a[0]-b[0],a[1]-b[1],a[2]-b[2],a[3]-b[3]];
        let mut planes=[add(r3,r0),sub(r3,r0),add(r3,r1),sub(r3,r1),add(r3,r2),sub(r3,r2)];
        for pl in &mut planes {
            let l=(pl[0]*pl[0]+pl[1]*pl[1]+pl[2]*pl[2]).sqrt();
            if l>0.0 { for v in pl.iter_mut(){*v/=l;} }
        }
        self.culling[view_id].frustum_planes=planes;
    }
    fn frustum_culling_sphere_calc(&mut self, view_id:usize){
        let corners=self.culling[view_id].frustum_corners;
        let mut c=[0.0f32;3];
        for k in &corners { for i in 0..3 { c[i]+=k[i]/8.0; } }
        let mut r=0.0f32;
        for k in &corners {
            let d=((k[0]-c[0]).powi(2)+(k[1]-c[1]).powi(2)+(k[2]-c[2]).powi(2)).sqrt();
            r=r.max(d);
        }
        self.culling[view_id].bound_sphere=[c[0],c[1],c[2],r];
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OffsetData { pub dist: f32, pub persp: i8, pub is_persp: bool }
impl OffsetData {
    pub fn new(dist:f32, persp:i8, is_persp:bool)->Self{Self{dist,persp,is_persp}}
    fn view_dist(&self, winmat:&Float4x4)->f32{
        if self.persp==RV3D_CAMOB && !self.is_persp {
            1.0/winmat[0][0].abs().max(winmat[1][1].abs())
        } else { self.dist }
    }
    pub fn winmat_polygon_offset(&self, winmat:&Float4x4, offset:f32)->Float4x4{
        let mut result=*winmat;
        result[3][2]-=polygon_offset_calc(winmat,self.view_dist(winmat),offset);
        result
    }
    pub fn polygon_offset_factor(&self, winmat:&Float4x4)->f32{
        polygon_offset_calc(winmat,self.view_dist(winmat),1.0)
    }
}
/// Stand-in for the GPU polygon-offset depth bias calculation.
pub fn polygon_offset_calc(winmat:&Float4x4, view_dist:f32, offset:f32)->f32{
    let depth_scale = winmat[2][2].abs().max(1e-6);
    offset * view_dist.abs().max(1e-6) * 1e-4 / depth_scale
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn persp_and_clips() {
        let mut v=View::new("t",1,false);
        let mut win=identity(); win[3][3]=0.0; win[2][2]=-1.01; win[3][2]=-0.2;
        v.sync(&identity(),&win,0);
        assert!(v.is_persp(0));
        // Upstream near/far_clip return signed view-space Z:
        // near = -win[3][2]/(win[2][2]-1), far = -win[3][2]/(win[2][2]+1).
        // Compare against the exact f32 operations, not the real-number
        // results: far is 0.2f32/(-1.01f32+1.0) = -20.000019..., whose
        // catastrophic cancellation puts it ~1.9e-5 away from -20.0.
        assert_eq!(v.near_clip(0), 0.2f32 / (-1.01f32 - 1.0));
        assert_eq!(v.far_clip(0), 0.2f32 / (-1.01f32 + 1.0));
        assert!(v.far_clip(0) < v.near_clip(0) && v.near_clip(0) < 0.0);
        assert_eq!(v.visibility_word_per_draw(),0);
    }
    #[test] fn multi_view_words() {
        let v=View::new("t",40,false);
        assert_eq!(v.visibility_word_per_draw(),2);
    }
    #[test] fn ortho_offset_exception() {
        let o=OffsetData::new(10.0,RV3D_CAMOB,false);
        let mut w=identity(); w[0][0]=2.0; w[1][1]=4.0;
        assert!(o.polygon_offset_factor(&w)>0.0);
    }
}
