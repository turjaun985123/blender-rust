//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_correctivesmooth.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_correctivesmooth.cc";
pub const ORIGINAL_LINES: u32 = 864;
pub const STATUS: &str = "written-partial: loop tangent spaces approximated by per-corner face frames";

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
    idname: "CorrectiveSmooth", name: "CorrectiveSmooth",
    struct_name: "CorrectiveSmoothModifierData",
    kind: ModifierKind::OnlyDeform,
    flags: FLAG_ACCEPTS_MESH | FLAG_SUPPORTS_EDITMODE,
    icon: "ICON_MOD_SMOOTH",
    properties: &["factor", "iterations", "smooth_type", "use_only_smooth", "use_pin_boundary", "rest_source", "is_bind", "scale", "vertex_group", "invert_vertex_group"],
    depends_on_time: false, has_deform: true, has_modify_mesh: false, has_panel: true,
};

pub const SMOOTH_SIMPLE: i32 = 0;
pub const SMOOTH_LENGTH_WEIGHT: i32 = 1;
pub const RESTSOURCE_ORCO: i32 = 0;
pub const RESTSOURCE_BIND: i32 = 1;
pub const FLAG_INVERT_VGROUP: i32 = 1 << 0;
pub const FLAG_ONLY_SMOOTH: i32 = 1 << 1;
pub const FLAG_PIN_BOUNDARY: i32 = 1 << 2;

/// Runtime delta cache with the settings it was computed under.
#[derive(Clone, Debug, Default)]
pub struct DeltaCache {
    /// Per-corner deltas in tangent space.
    pub deltas: Vec<Vec3>,
    pub lambda: f32,
    pub scale: f32,
    pub repeat: i16,
    pub flag: i16,
    pub smooth_type: i8,
    pub rest_source: i8,
}

#[derive(Clone, Debug)]
pub struct CorrectiveSmoothModifierData {
    pub bind_coords: Option<Vec<Vec3>>,
    /// u32::MAX (-1 upstream) signals "bind on next evaluation".
    pub bind_coords_num: u32,
    pub lambda: f32,
    pub scale: f32,
    pub repeat: i16,
    pub flag: i32,
    pub smooth_type: i32,
    pub rest_source: i32,
    pub defgrp_name: String,
    pub delta_cache: DeltaCache,
}

impl Default for CorrectiveSmoothModifierData {
    fn default() -> Self {
        Self {
            bind_coords: None,
            bind_coords_num: 0,
            lambda: 0.5,
            scale: 1.0,
            repeat: 5,
            flag: 0,
            smooth_type: SMOOTH_SIMPLE,
            rest_source: RESTSOURCE_ORCO,
            defgrp_name: String::new(),
            delta_cache: DeltaCache::default(),
        }
    }
}

pub fn init_data() -> CorrectiveSmoothModifierData {
    let mut d = CorrectiveSmoothModifierData::default();
    d.delta_cache.deltas = Vec::new();
    d
}

fn store_cache_settings(d: &mut CorrectiveSmoothModifierData) {
    d.delta_cache.lambda = d.lambda;
    d.delta_cache.scale = d.scale;
    d.delta_cache.repeat = d.repeat;
    d.delta_cache.flag = d.flag as i16;
    d.delta_cache.smooth_type = d.smooth_type as i8;
    d.delta_cache.rest_source = d.rest_source as i8;
}

pub fn cache_settings_equal(d: &CorrectiveSmoothModifierData) -> bool {
    d.delta_cache.lambda == d.lambda
        && d.delta_cache.scale == d.scale
        && d.delta_cache.repeat == d.repeat
        && d.delta_cache.flag == d.flag as i16
        && d.delta_cache.smooth_type == d.smooth_type as i8
        && d.delta_cache.rest_source == d.rest_source as i8
}

pub fn free_bind(d: &mut CorrectiveSmoothModifierData) {
    d.bind_coords = None;
    d.bind_coords_num = 0;
    d.delta_cache.deltas.clear();
}

/// Smooth weights: vertex-group weight (or 1), inverted on request, with
/// boundary vertices pinned to 0 when pin-boundary is set. Boundary =
/// vertex on an edge used by fewer than two faces.
pub fn smooth_weights(d: &CorrectiveSmoothModifierData, mesh: &Mesh) -> Vec<f32> {
    let group = mesh.group_index(&d.defgrp_name);
    let invert = d.flag & FLAG_INVERT_VGROUP != 0;
    let mut weights: Vec<f32> = (0..mesh.positions.len())
        .map(|i| {
            if group.is_none() {
                1.0
            } else {
                let w = mesh.weight(i, group);
                if invert { 1.0 - w } else { w }
            }
        })
        .collect();
    if d.flag & FLAG_PIN_BOUNDARY != 0 {
        let mut edge_faces: Vec<([usize; 2], usize)> = Vec::new();
        for f in &mesh.faces {
            for i in 0..f.len() {
                let (a, b) = (f[i], f[(i + 1) % f.len()]);
                let k = if a < b { [a, b] } else { [b, a] };
                match edge_faces.iter_mut().find(|(e, _)| *e == k) {
                    Some((_, c)) => *c += 1,
                    None => edge_faces.push((k, 1)),
                }
            }
        }
        for (k, count) in edge_faces {
            if count < 2 {
                weights[k[0]] = 0.0;
                weights[k[1]] = 0.0;
            }
        }
    }
    weights
}

fn smooth_simple(d: &CorrectiveSmoothModifierData, mesh: &Mesh, weights: &[f32], pos: &mut [Vec3]) {
    let neighbours = mesh.neighbours();
    for _ in 0..d.repeat.max(0) {
        let src = pos.to_vec();
        for i in 0..pos.len() {
            if neighbours[i].is_empty() {
                continue;
            }
            let factor = weights.get(i).copied().unwrap_or(1.0) * d.lambda
                / neighbours[i].len() as f32;
            let mut delta = [0.0f32; 3];
            for &n in &neighbours[i] {
                delta = vadd(delta, vsub(src[n], src[i]));
            }
            pos[i] = vadd(src[i], vscale(delta, factor));
        }
    }
}

fn smooth_length_weight(
    d: &CorrectiveSmoothModifierData,
    mesh: &Mesh,
    weights: &[f32],
    pos: &mut [Vec3],
) {
    // Length-weighted smoothing is about half as strong; upstream doubles
    // lambda to compensate.
    let lambda = d.lambda * 2.0;
    let neighbours = mesh.neighbours();
    for _ in 0..d.repeat.max(0) {
        let src = pos.to_vec();
        for i in 0..pos.len() {
            let mut delta = [0.0f32; 3];
            let mut div = 0.0f32;
            for &n in &neighbours[i] {
                let edge = vsub(src[n], src[i]);
                let dist = vlen(edge);
                delta = vadd(delta, edge);
                div += dist;
            }
            if div <= 0.0 {
                continue;
            }
            let w = weights.get(i).copied().unwrap_or(1.0);
            pos[i] = vadd(src[i], vscale(delta, lambda * w / div));
        }
    }
}

pub fn smooth_verts(
    d: &CorrectiveSmoothModifierData,
    mesh: &Mesh,
    weights: &[f32],
    pos: &mut [Vec3],
) {
    if d.smooth_type == SMOOTH_LENGTH_WEIGHT {
        smooth_length_weight(d, mesh, weights, pos);
    } else {
        smooth_simple(d, mesh, weights, pos);
    }
}

/// Tangent frame (normal, tangent, bitangent) per face corner, from the
/// face normal and first edge; stand-in for loop tangent spaces.
fn corner_frames(mesh: &Mesh, pos: &[Vec3]) -> Vec<(usize, [Vec3; 3])> {
    let mut out = Vec::new();
    let mut tmp = mesh.clone();
    tmp.positions = pos.to_vec();
    for f in &mesh.faces {
        let n = tmp.face_normal(f);
        for (ci, &v) in f.iter().enumerate() {
            let next = f[(ci + 1) % f.len()];
            let t = vnorm(vsub(pos[next], pos[v]));
            let b = vnorm(vcross(n, t));
            let t = vnorm(vcross(b, n));
            out.push((v, [t, b, n]));
        }
    }
    out
}

fn to_tangent(frame: &[Vec3; 3], delta: Vec3) -> Vec3 {
    [vdot(delta, frame[0]), vdot(delta, frame[1]), vdot(delta, frame[2])]
}

fn from_tangent(frame: &[Vec3; 3], delta: Vec3) -> Vec3 {
    vadd(
        vadd(vscale(frame[0], delta[0]), vscale(frame[1], delta[1])),
        vscale(frame[2], delta[2]),
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CorrectiveError {
    BindDataRequired,
    BindVertexCountMismatch { bound: u32, current: usize },
    OriginalVertexCountMismatch { original: usize, current: usize },
    BindFromInactiveDepsgraph,
}

impl CorrectiveError {
    pub fn message(&self) -> String {
        match self {
            CorrectiveError::BindDataRequired => "Bind data required".to_string(),
            CorrectiveError::BindVertexCountMismatch { bound, current } => {
                format!("Bind vertex count mismatch: {bound} to {current}")
            }
            CorrectiveError::OriginalVertexCountMismatch { original, current } => {
                format!("Original vertex count mismatch: {original} to {current}")
            }
            CorrectiveError::BindFromInactiveDepsgraph => {
                "Attempt to bind from inactive dependency graph".to_string()
            }
        }
    }
}

/// Corrective smooth evaluation. `rest_positions` are the original (orco)
/// coordinates; bind rest source uses stored bind coords instead.
/// Only-smooth mode skips the delta correction entirely.
pub fn deform_verts(
    d: &mut CorrectiveSmoothModifierData,
    mesh: &Mesh,
    rest_positions: &[Vec3],
    positions: &mut [Vec3],
    depsgraph_active: bool,
    force_cache_update: bool,
) -> Result<(), CorrectiveError> {
    let weights = smooth_weights(d, mesh);
    // Bind signal: bind_coords_num == -1.
    if d.rest_source == RESTSOURCE_BIND && d.bind_coords_num == u32::MAX {
        if depsgraph_active {
            d.bind_coords = Some(positions.to_vec());
            d.bind_coords_num = positions.len() as u32;
        } else {
            return Err(CorrectiveError::BindFromInactiveDepsgraph);
        }
    }
    if d.flag & FLAG_ONLY_SMOOTH != 0 {
        smooth_verts(d, mesh, &weights, positions);
        return Ok(());
    }
    let rest: Vec<Vec3> = if d.rest_source == RESTSOURCE_BIND {
        match &d.bind_coords {
            None => return Err(CorrectiveError::BindDataRequired),
            Some(coords) => {
                if coords.len() != positions.len() {
                    return Err(CorrectiveError::BindVertexCountMismatch {
                        bound: d.bind_coords_num,
                        current: positions.len(),
                    });
                }
                coords.clone()
            }
        }
    } else {
        if rest_positions.len() != positions.len() {
            return Err(CorrectiveError::OriginalVertexCountMismatch {
                original: rest_positions.len(),
                current: positions.len(),
            });
        }
        rest_positions.to_vec()
    };
    let corner_count: usize = mesh.faces.iter().map(|f| f.len()).sum();
    let cache_stale = d.delta_cache.deltas.len() != corner_count
        || !cache_settings_equal(d)
        || force_cache_update;
    if cache_stale {
        store_cache_settings(d);
        // Deltas: rest minus smoothed-rest, stored per corner in the
        // rest pose's tangent space.
        let mut smoothed_rest = rest.clone();
        smooth_verts(d, mesh, &weights, &mut smoothed_rest);
        let frames = corner_frames(mesh, &smoothed_rest);
        d.delta_cache.deltas = frames
            .iter()
            .map(|(v, frame)| to_tangent(frame, vsub(rest[*v], smoothed_rest[*v])))
            .collect();
    }
    // Smooth current pose, then add the corrective deltas back in the
    // current tangent spaces, averaged over corners, scaled.
    smooth_verts(d, mesh, &weights, positions);
    let frames = corner_frames(mesh, positions);
    let mut accum = vec![[0.0f32; 3]; positions.len()];
    let mut counts = vec![0usize; positions.len()];
    for (ci, (v, frame)) in frames.iter().enumerate() {
        if let Some(delta) = d.delta_cache.deltas.get(ci) {
            accum[*v] = vadd(accum[*v], from_tangent(frame, *delta));
            counts[*v] += 1;
        }
    }
    for i in 0..positions.len() {
        if counts[i] > 0 {
            let delta = vscale(accum[i], d.scale / counts[i] as f32);
            positions[i] = vadd(positions[i], delta);
        }
    }
    Ok(())
}

pub fn panel_plan() -> Vec<PanelPlan> {
    vec![panel("corrective_smooth", "Corrective Smooth", &[
        "factor", "iterations", "smooth_type", "use_only_smooth",
        "use_pin_boundary", "rest_source", "is_bind", "scale",
        "vertex_group", "invert_vertex_group",
    ])]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn strip() -> Mesh {
        Mesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0]],
            edges: vec![[0, 1], [1, 2], [2, 3]],
            faces: vec![vec![0, 1, 2], vec![1, 3, 2]],
            ..Default::default()
        }
    }
    #[test]
    fn defaults() {
        let d = init_data();
        assert_eq!(d.lambda, 0.5);
        assert_eq!(d.scale, 1.0);
        assert_eq!(d.repeat, 5);
        assert_eq!(d.smooth_type, SMOOTH_SIMPLE);
        assert_eq!(d.rest_source, RESTSOURCE_ORCO);
    }
    #[test]
    fn only_smooth_flattens() {
        let m = strip();
        let mut d = init_data();
        d.flag = FLAG_ONLY_SMOOTH;
        d.repeat = 1;
        let mut pos = m.positions.clone();
        deform_verts(&mut d, &m, &m.positions, &mut pos, true, false).unwrap();
        assert!(pos[1][1] < 1.0);
    }
    #[test]
    fn corrective_restores_volume() {
        let m = strip();
        let mut d = init_data();
        let mut pos = m.positions.clone();
        deform_verts(&mut d, &m, &m.positions, &mut pos, true, false).unwrap();
        // Smoothing + delta correction returns close to rest on rest pose.
        assert!((pos[1][1] - 1.0).abs() < 0.2);
        assert_eq!(d.delta_cache.deltas.len(), 6);
        assert!(cache_settings_equal(&d));
    }
    #[test]
    fn bind_errors() {
        let m = strip();
        let mut d = init_data();
        d.rest_source = RESTSOURCE_BIND;
        let mut pos = m.positions.clone();
        assert_eq!(
            deform_verts(&mut d, &m, &m.positions, &mut pos, true, false),
            Err(CorrectiveError::BindDataRequired)
        );
        d.bind_coords_num = u32::MAX;
        deform_verts(&mut d, &m, &m.positions, &mut pos, true, false).unwrap();
        assert_eq!(d.bind_coords_num, 4);
    }
}
