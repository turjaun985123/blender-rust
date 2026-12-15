//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_cloth.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_cloth.cc";
pub const ORIGINAL_LINES: u32 = 306;
pub const STATUS: &str = "written-partial: cloth solver (clothModifier_do) approximated by Verlet integrator; full ClothSimSettings/CollSettings fields external";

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
    idname: "Cloth", name: "Cloth", struct_name: "ClothModifierData",
    kind: ModifierKind::OnlyDeform,
    flags: FLAG_ACCEPTS_MESH | FLAG_USES_POINT_CACHE | FLAG_SINGLE,
    icon: "ICON_MOD_CLOTH",
    properties: &[],
    depends_on_time: true, has_deform: true, has_modify_mesh: false, has_panel: true,
};

/// Stand-in for ClothSimSettings (full field set lives in DNA_cloth_types.h;
/// the fields the modifier file itself touches are modelled, plus the
/// solver inputs the stand-in integrator consumes).
#[derive(Clone, Debug)]
pub struct ClothSimSettings {
    pub effector_weights: Option<EffectorWeights>,
    /// Rest-shape key index; 0 = none.
    pub shapekey_rest: i32,
    pub quality: i32,
    pub mass: f32,
    pub gravity: Vec3,
    pub damping: f32,
    pub pin_group: String,
}

impl Default for ClothSimSettings {
    fn default() -> Self {
        Self {
            effector_weights: Some(EffectorWeights::default()),
            shapekey_rest: 0,
            quality: 5,
            mass: 0.3,
            gravity: [0.0, 0.0, -9.81],
            damping: 0.0,
            pin_group: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct EffectorWeights {
    pub group: Option<String>,
    pub weight_gravity: f32,
}

/// Stand-in for ClothCollSettings.
#[derive(Clone, Debug, Default)]
pub struct ClothCollSettings {
    pub flags: i32,
    pub group: Option<String>,
    pub collision_quality: i32,
    pub distance_min: f32,
}

pub const CLOTH_COLLSETTINGS_FLAG_ENABLED: i32 = 1 << 0;

/// Stand-in for PointCache.
#[derive(Clone, Debug)]
pub struct PointCache {
    pub step: i32,
    pub frames: Vec<Vec<Vec3>>,
}

impl Default for PointCache {
    fn default() -> Self {
        Self { step: 1, frames: Vec::new() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ClothModifierData {
    pub cloth_object_present: bool,
    pub sim_parms: Option<ClothSimSettings>,
    pub coll_parms: Option<ClothCollSettings>,
    pub point_cache: Option<PointCache>,
    pub ptcaches: Vec<PointCache>,
    pub hairdata_present: bool,
    pub solver_result_present: bool,
    pub shared_caches: bool,
}

/// init_data: allocate sim/coll settings and a point cache with step 1,
/// plus effector weights when missing.
pub fn init_data() -> ClothModifierData {
    let cache = PointCache { step: 1, frames: Vec::new() };
    ClothModifierData {
        sim_parms: Some(ClothSimSettings::default()),
        coll_parms: Some(ClothCollSettings::default()),
        point_cache: Some(cache.clone()),
        ptcaches: vec![cache],
        ..Default::default()
    }
}

pub fn depends_on_time() -> bool { true }

/// required_data_mask: deform verts when cloth uses a vertex group,
/// cloth-orco when a rest shape key is set.
pub fn required_data_mask(d: &ClothModifierData, uses_vgroup: bool) -> (bool, bool) {
    let orco = d.sim_parms.as_ref().map(|s| s.shapekey_rest != 0).unwrap_or(false);
    (uses_vgroup, orco)
}

/// Depsgraph relations: collision group (when enabled), force fields,
/// and own transform.
pub fn depsgraph_relations(d: &ClothModifierData) -> Vec<&'static str> {
    let mut out = Vec::new();
    if let Some(coll) = &d.coll_parms {
        if coll.flags & CLOTH_COLLSETTINGS_FLAG_ENABLED != 0 {
            out.push("Cloth Collision");
        }
    }
    out.push("Cloth Field");
    out.push("Cloth Modifier");
    out
}

/// Copy semantics: settings deep-copied, runtime cloth/hair/solver state
/// cleared, point caches shared only for copied-on-write copies.
pub fn copy_data(src: &ClothModifierData, copied_on_write: bool) -> ClothModifierData {
    ClothModifierData {
        cloth_object_present: false,
        sim_parms: src.sim_parms.clone(),
        coll_parms: src.coll_parms.clone(),
        point_cache: src.point_cache.clone(),
        ptcaches: src.ptcaches.clone(),
        hairdata_present: false,
        solver_result_present: false,
        shared_caches: copied_on_write,
    }
}

pub fn free_data(d: &mut ClothModifierData) {
    d.cloth_object_present = false;
    d.sim_parms = None;
    d.coll_parms = None;
    d.ptcaches.clear();
    d.point_cache = None;
    d.hairdata_present = false;
    d.solver_result_present = false;
}

/// Stand-in cloth integrator (upstream delegates to clothModifier_do):
/// Verlet steps under gravity with edge-length constraint relaxation and
/// pin-group weights. Positions are written back and cached per frame.
pub struct ClothState {
    pub previous: Vec<Vec3>,
}

pub fn deform_verts(
    d: &mut ClothModifierData,
    mesh: &Mesh,
    state: &mut ClothState,
    positions: &mut [Vec3],
    dt: f32,
) {
    // Re-init on missing settings, as upstream does.
    if d.sim_parms.is_none() || d.coll_parms.is_none() {
        *d = init_data();
        if d.sim_parms.is_none() || d.coll_parms.is_none() {
            return;
        }
    }
    let sim = d.sim_parms.clone().unwrap_or_default();
    if state.previous.len() != positions.len() {
        state.previous = positions.to_vec();
    }
    let pin_group = mesh.group_index(&sim.pin_group);
    let rest_lengths: Vec<f32> = mesh
        .edges
        .iter()
        .map(|e| vdist(mesh.positions[e[0]], mesh.positions[e[1]]))
        .collect();
    let steps = sim.quality.max(1) as usize;
    let sub_dt = dt / steps as f32;
    for _ in 0..steps {
        for i in 0..positions.len() {
            let pin = if sim.pin_group.is_empty() { 0.0 } else { mesh.weight(i, pin_group) };
            if pin >= 1.0 {
                state.previous[i] = positions[i];
                continue;
            }
            let velocity = vscale(vsub(positions[i], state.previous[i]), 1.0 - sim.damping);
            state.previous[i] = positions[i];
            let accel = vscale(sim.gravity, 1.0 - pin);
            positions[i] = vadd(
                vadd(positions[i], velocity),
                vscale(accel, sub_dt * sub_dt),
            );
        }
        // Distance constraints, a few relaxation passes per substep.
        for _ in 0..2 {
            for (ei, e) in mesh.edges.iter().enumerate() {
                let (a, b) = (e[0], e[1]);
                if a >= positions.len() || b >= positions.len() {
                    continue;
                }
                let delta = vsub(positions[b], positions[a]);
                let dist = vlen(delta);
                if dist < 1e-12 {
                    continue;
                }
                let diff = (dist - rest_lengths[ei]) / dist * 0.5;
                let pin_a = if sim.pin_group.is_empty() { 0.0 } else { mesh.weight(a, pin_group) };
                let pin_b = if sim.pin_group.is_empty() { 0.0 } else { mesh.weight(b, pin_group) };
                positions[a] = vadd(positions[a], vscale(delta, diff * (1.0 - pin_a)));
                positions[b] = vsub(positions[b], vscale(delta, diff * (1.0 - pin_b)));
            }
        }
    }
    if let Some(cache) = &mut d.point_cache {
        cache.frames.push(positions.to_vec());
    }
}

pub fn panel_plan() -> Vec<PanelPlan> {
    // Panel only points at the Physics tab.
    vec![panel("cloth", "Settings are inside the Physics tab", &[])]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_allocates() {
        let d = init_data();
        assert!(d.sim_parms.is_some() && d.coll_parms.is_some());
        assert_eq!(d.point_cache.as_ref().unwrap().step, 1);
        assert!(d.sim_parms.as_ref().unwrap().effector_weights.is_some());
        assert!(depends_on_time());
    }
    #[test]
    fn copy_clears_runtime() {
        let mut src = init_data();
        src.cloth_object_present = true;
        src.hairdata_present = true;
        let dst = copy_data(&src, true);
        assert!(!dst.cloth_object_present && !dst.hairdata_present);
        assert!(dst.shared_caches);
        assert!(dst.sim_parms.is_some());
    }
    #[test]
    fn gravity_pulls_unpinned() {
        let mesh = Mesh {
            positions: vec![[0.0, 0.0, 1.0], [1.0, 0.0, 1.0]],
            edges: vec![[0, 1]],
            vertex_group_names: vec!["pin".into()],
            deform: vec![vec![(0, 1.0)], vec![]],
            ..Default::default()
        };
        let mut d = init_data();
        d.sim_parms.as_mut().unwrap().pin_group = "pin".into();
        let mut state = ClothState { previous: Vec::new() };
        let mut pos = mesh.positions.clone();
        deform_verts(&mut d, &mesh, &mut state, &mut pos, 0.1);
        assert_eq!(pos[0], [0.0, 0.0, 1.0]);
        assert!(pos[1][2] < 1.0);
        assert_eq!(d.point_cache.as_ref().unwrap().frames.len(), 1);
    }
}
