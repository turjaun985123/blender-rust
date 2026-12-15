//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_collision.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_collision.cc";
pub const ORIGINAL_LINES: u32 = 307;
pub const STATUS: &str = "written-partial: BVH tree build/refit recorded as epsilon state only";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Vec4=[f32;4]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vdist(a:Vec3,b:Vec3)->f32{vlen(vsub(a,b))}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]]}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub fn mat_mul(a:&Mat4,b:&Mat4)->Mat4{let mut o=[[0.0f32;4];4];for i in 0..4{for j in 0..4{let mut s=0.0;for k in 0..4{s+=a[k][j]*b[i][k];}o[i][j]=s;}}o}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn translation(t:Vec3)->Mat4{let mut m=IDENTITY;m[3]=[t[0],t[1],t[2],1.0];m}
pub fn safe_div(a:f32,b:f32)->f32{if b==0.0{0.0}else{a/b}}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{x.max(lo).min(hi)}
pub fn hash01(seed:i32,i:usize,salt:u32)->f32{let mut h=(seed as u32).wrapping_mul(2654435761)^((i as u32).wrapping_mul(40503))^salt.wrapping_mul(668265263);h^=h>>13;h=h.wrapping_mul(1274126177);h^=h>>16;(h>>8) as f32/16777216.0}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0;3];}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}vnorm(n)}
 pub fn face_center(&self,f:&[usize])->Vec3{if f.is_empty(){return[0.0;3];}let mut s=[0.0f32;3];for &v in f{s=vadd(s,self.positions[v]);}vscale(s,1.0/f.len() as f32)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=self.face_normal(f);for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
 pub fn bounds(&self)->Option<(Vec3,Vec3)>{if self.positions.is_empty(){return None;}let mut lo=self.positions[0];let mut hi=lo;for p in &self.positions{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}Some((lo,hi))}
 pub fn neighbours(&self)->Vec<Vec<usize>>{let mut n=vec![Vec::new();self.positions.len()];for e in &self.edges{if e[0]<n.len()&&e[1]<n.len(){if !n[e[0]].contains(&e[1]){n[e[0]].push(e[1]);}if !n[e[1]].contains(&e[0]){n[e[1]].push(e[0]);}}}n}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{None,OnlyDeform,Constructive,Nonconstructive,NonGeometrical}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_USES_POINT_CACHE:u32=1<<5;
pub const FLAG_SINGLE:u32=1<<6; pub const FLAG_REQUIRES_ORIGINAL:u32=1<<7; pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
pub const FLAG_ACCEPTS_GREASE_PENCIL:u32=1<<11;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub kind:ModifierKind,pub flags:u32,pub icon:&'static str,pub properties:&'static[&'static str],pub depends_on_time:bool,pub has_deform:bool,pub has_modify_mesh:bool,pub has_panel:bool}
#[derive(Clone,Debug,PartialEq)] pub struct PanelPlan{pub id:&'static str,pub label:&'static str,pub properties:Vec<&'static str>,pub children:Vec<PanelPlan>}
pub fn panel(id:&'static str,label:&'static str,props:&[&'static str])->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:Vec::new()}}
pub fn panel_kids(id:&'static str,label:&'static str,props:&[&'static str],kids:Vec<PanelPlan>)->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:kids}}

pub const TYPE_INFO: ModifierTypeInfo = ModifierTypeInfo {
    idname: "Collision", name: "Collision", struct_name: "CollisionModifierData",
    kind: ModifierKind::OnlyDeform,
    flags: FLAG_ACCEPTS_MESH | FLAG_SINGLE,
    icon: "ICON_MOD_PHYSICS",
    properties: &[],
    depends_on_time: true, has_deform: true, has_modify_mesh: false, has_panel: true,
};

/// Runtime collision state (all fields runtime-only upstream).
#[derive(Clone, Debug)]
pub struct CollisionModifierData {
    /// World positions at frame start / frame end.
    pub x: Vec<Vec3>,
    pub xnew: Vec<Vec3>,
    pub xold: Vec<Vec3>,
    /// Inter-frame positions and velocity (xnew - x).
    pub current_x: Vec<Vec3>,
    pub current_xnew: Vec<Vec3>,
    pub current_v: Vec<Vec3>,
    pub vert_tris: Vec<[usize; 3]>,
    pub mvert_num: usize,
    pub tri_num: usize,
    pub time_x: f32,
    pub time_xnew: f32,
    pub is_static: bool,
    /// BVH epsilon (pdef_sboft) the tree was built with; None = no tree.
    pub bvhtree_epsilon: Option<f32>,
}

impl Default for CollisionModifierData {
    fn default() -> Self {
        Self {
            x: Vec::new(),
            xnew: Vec::new(),
            xold: Vec::new(),
            current_x: Vec::new(),
            current_xnew: Vec::new(),
            current_v: Vec::new(),
            vert_tris: Vec::new(),
            mvert_num: 0,
            tri_num: 0,
            time_x: -1000.0,
            time_xnew: -1000.0,
            is_static: false,
            bvhtree_epsilon: None,
        }
    }
}

pub fn init_data() -> CollisionModifierData { CollisionModifierData::default() }
pub fn depends_on_time() -> bool { true }

pub fn free_data(d: &mut CollisionModifierData) {
    d.bvhtree_epsilon = None;
    d.x.clear();
    d.xnew.clear();
    d.current_x.clear();
    d.current_xnew.clear();
    d.current_v.clear();
    d.vert_tris.clear();
    d.time_x = -1000.0;
    d.time_xnew = -1000.0;
    d.mvert_num = 0;
    d.tri_num = 0;
    d.is_static = false;
}

/// blend_read clears all runtime pointers (point-cache support is TODO
/// upstream), so a loaded modifier starts uninitialised.
pub fn blend_read(d: &mut CollisionModifierData) {
    free_data(d);
}

fn world_positions(mesh: &Mesh, positions: &[Vec3], object_to_world: &Mat4) -> Vec<Vec3> {
    positions
        .iter()
        .take(mesh.positions.len())
        .map(|p| mat_point(object_to_world, *p))
        .collect()
}

fn fan_tris(mesh: &Mesh) -> Vec<[usize; 3]> {
    let mut tris = Vec::new();
    for f in &mesh.faces {
        for i in 1..f.len().saturating_sub(1) {
            tris.push([f[0], f[i], f[i + 1]]);
        }
    }
    tris
}

/// Collision deform: does not move vertices; it maintains the collider
/// snapshot (frame start/end world positions, inter-frame state, static
/// detection, BVH rebuild triggers) consumed by cloth/softbody solvers.
/// `deflect` is the object's collision enable flag; `sboft` the BVH
/// epsilon. Returns false when collision is disabled (state freed).
pub fn deform_verts(
    d: &mut CollisionModifierData,
    mesh: &Mesh,
    positions: &[Vec3],
    object_to_world: &Mat4,
    current_time: f32,
    deflect: bool,
    sboft: f32,
) -> bool {
    if !deflect {
        free_data(d);
        return false;
    }
    let mvert_num = mesh.positions.len();
    if current_time < d.time_xnew {
        free_data(d);
    } else if current_time == d.time_xnew && mvert_num != d.mvert_num {
        free_data(d);
    }
    if !d.x.is_empty() && mvert_num != d.mvert_num {
        free_data(d);
    }
    if d.time_xnew == -1000.0 {
        // First time: snapshot world positions everywhere.
        d.x = world_positions(mesh, positions, object_to_world);
        d.xnew = d.x.clone();
        d.current_x = d.x.clone();
        d.current_xnew = d.x.clone();
        d.current_v = d.x.clone();
        d.mvert_num = mvert_num;
        d.vert_tris = fan_tris(mesh);
        d.tri_num = d.vert_tris.len();
        d.bvhtree_epsilon = Some(sboft);
        d.time_x = current_time;
        d.time_xnew = current_time;
        d.is_static = true;
    } else if mvert_num == d.mvert_num {
        std::mem::swap(&mut d.x, &mut d.xnew);
        d.time_x = d.time_xnew;
        d.xnew = world_positions(mesh, positions, object_to_world);
        let is_static = d.x.iter().zip(d.xnew.iter()).all(|(a, b)| a == b);
        d.current_xnew = d.x.clone();
        d.current_x = d.x.clone();
        for i in 0..d.current_v.len().min(d.x.len()) {
            d.current_v[i] = vsub(d.xnew[i], d.x[i]);
        }
        // Rebuild BVH when epsilon changed or tree is missing; otherwise
        // refit when either frame moved (recorded via epsilon presence).
        if d.bvhtree_epsilon != Some(sboft) {
            d.bvhtree_epsilon = Some(sboft);
        }
        d.is_static = is_static;
        d.time_xnew = current_time;
    } else {
        free_data(d);
    }
    true
}

/// Inter-frame interpolation between x and xnew at fraction t, updating
/// current_x / current_xnew / current_v as solvers step through a frame.
pub fn update_current(d: &mut CollisionModifierData, t: f32) {
    for i in 0..d.x.len().min(d.xnew.len()) {
        if i < d.current_x.len() {
            d.current_x[i] = vlerp(d.x[i], d.xnew[i], t);
        }
        if i < d.current_xnew.len() {
            d.current_xnew[i] = vlerp(d.x[i], d.xnew[i], (t + 0.5).min(1.0));
        }
        if i < d.current_v.len() {
            d.current_v[i] = vsub(d.xnew[i], d.x[i]);
        }
    }
}

pub fn panel_plan() -> Vec<PanelPlan> {
    vec![panel("collision", "Settings are inside the Physics tab", &[])]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mesh() -> Mesh {
        Mesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2]],
            ..Default::default()
        }
    }
    #[test]
    fn defaults() {
        let d = init_data();
        assert_eq!(d.time_x, -1000.0);
        assert_eq!(d.time_xnew, -1000.0);
        assert!(depends_on_time());
    }
    #[test]
    fn snapshot_and_motion() {
        let m = mesh();
        let mut d = init_data();
        assert!(deform_verts(&mut d, &m, &m.positions, &IDENTITY, 1.0, true, 0.02));
        assert!(d.is_static);
        assert_eq!(d.tri_num, 1);
        let moved: Vec<Vec3> = m.positions.iter().map(|p| vadd(*p, [0.0, 0.0, 1.0])).collect();
        assert!(deform_verts(&mut d, &m, &moved, &IDENTITY, 2.0, true, 0.02));
        assert!(!d.is_static);
        assert_eq!(d.current_v[0], [0.0, 0.0, 1.0]);
        assert_eq!(d.time_x, 1.0);
        assert_eq!(d.time_xnew, 2.0);
    }
    #[test]
    fn disabled_frees_state() {
        let m = mesh();
        let mut d = init_data();
        deform_verts(&mut d, &m, &m.positions, &IDENTITY, 1.0, true, 0.02);
        assert!(!deform_verts(&mut d, &m, &m.positions, &IDENTITY, 2.0, false, 0.02));
        assert_eq!(d.time_xnew, -1000.0);
        assert!(d.x.is_empty());
    }
}
