//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_bevel.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_bevel.cc";
pub const ORIGINAL_LINES: u32 = 509;
pub const STATUS: &str = "written-partial: BMesh bevel kernel (miters, vmesh intersections, overlap clamp, custom profile sampling) approximated by face inset strips";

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
    idname: "Bevel", name: "Bevel", struct_name: "BevelModifierData",
    kind: ModifierKind::Constructive,
    flags: FLAG_ACCEPTS_MESH | FLAG_SUPPORTS_EDITMODE | FLAG_ENABLE_IN_EDITMODE | FLAG_ACCEPTS_CVS,
    icon: "ICON_MOD_BEVEL",
    properties: &["affect", "width", "width_pct", "offset_type", "segments", "limit_method", "angle_limit", "vertex_group", "invert_vertex_group", "profile_type", "profile", "custom_profile", "use_clamp_overlap", "loop_slide", "mark_seam", "mark_sharp", "material", "harden_normals", "face_strength_mode", "miter_outer", "miter_inner", "spread", "vmesh_method"],
    depends_on_time: false, has_deform: false, has_modify_mesh: true, has_panel: true,
};

// BevelModifierFlag / lim_flags bits.
pub const MOD_BEVEL_INVERT_VGROUP: i32 = 1 << 2;
pub const MOD_BEVEL_ANGLE: i32 = 1 << 3;
pub const MOD_BEVEL_WEIGHT: i32 = 1 << 4;
pub const MOD_BEVEL_VGROUP: i32 = 1 << 5;
pub const MOD_BEVEL_OVERLAP_OK: i32 = 1 << 13;
pub const MOD_BEVEL_EVEN_WIDTHS: i32 = 1 << 14;
pub const MOD_BEVEL_HARDEN_NORMALS: i32 = 1 << 15;
// BevelModifierValFlag (offset_type).
pub const MOD_BEVEL_AMT_OFFSET: i32 = 0;
pub const MOD_BEVEL_AMT_WIDTH: i32 = 1;
pub const MOD_BEVEL_AMT_DEPTH: i32 = 2;
pub const MOD_BEVEL_AMT_PERCENT: i32 = 3;
pub const MOD_BEVEL_AMT_ABSOLUTE: i32 = 4;
// Profile, edge flags, face strength, miter, vmesh, affect.
pub const MOD_BEVEL_PROFILE_SUPERELLIPSE: i32 = 0;
pub const MOD_BEVEL_PROFILE_CUSTOM: i32 = 1;
pub const MOD_BEVEL_MARK_SEAM: i32 = 1 << 0;
pub const MOD_BEVEL_MARK_SHARP: i32 = 1 << 1;
pub const MOD_BEVEL_FACE_STRENGTH_NONE: i32 = 0;
pub const MOD_BEVEL_FACE_STRENGTH_NEW: i32 = 1;
pub const MOD_BEVEL_FACE_STRENGTH_AFFECTED: i32 = 2;
pub const MOD_BEVEL_FACE_STRENGTH_ALL: i32 = 3;
pub const MOD_BEVEL_MITER_SHARP: i32 = 0;
pub const MOD_BEVEL_MITER_PATCH: i32 = 1;
pub const MOD_BEVEL_MITER_ARC: i32 = 2;
pub const MOD_BEVEL_VMESH_ADJ: i32 = 0;
pub const MOD_BEVEL_VMESH_CUTOFF: i32 = 1;
pub const MOD_BEVEL_AFFECT_VERTICES: i32 = 0;
pub const MOD_BEVEL_AFFECT_EDGES: i32 = 1;

#[derive(Clone, Debug)]
pub struct BevelModifierData {
    pub value: f32,
    pub res: i32,
    pub flags: i32,
    pub val_flags: i32,
    pub profile_type: i32,
    pub lim_flags: i32,
    pub e_flags: i32,
    pub mat: i32,
    pub edge_flags: i32,
    pub face_str_mode: i32,
    pub miter_inner: i32,
    pub miter_outer: i32,
    pub vmesh_method: i32,
    pub affect_type: i32,
    pub profile: f32,
    pub bevel_angle: f32,
    pub spread: f32,
    pub defgrp_name: String,
    /// Custom profile preset name; init creates a line profile.
    pub custom_profile: Option<String>,
    pub edge_weight_name: String,
    pub vertex_weight_name: String,
}

impl Default for BevelModifierData {
    fn default() -> Self {
        Self {
            value: 0.1,
            res: 1,
            flags: 0,
            val_flags: MOD_BEVEL_AMT_OFFSET,
            profile_type: MOD_BEVEL_PROFILE_SUPERELLIPSE,
            lim_flags: MOD_BEVEL_ANGLE,
            e_flags: 0,
            mat: -1,
            edge_flags: 0,
            face_str_mode: MOD_BEVEL_FACE_STRENGTH_NONE,
            miter_inner: MOD_BEVEL_MITER_SHARP,
            miter_outer: MOD_BEVEL_MITER_SHARP,
            vmesh_method: MOD_BEVEL_VMESH_ADJ,
            affect_type: MOD_BEVEL_AFFECT_EDGES,
            profile: 0.5,
            bevel_angle: 30.0f32.to_radians(),
            spread: 0.1,
            defgrp_name: String::new(),
            custom_profile: Some("line".to_string()),
            edge_weight_name: "bevel_weight_edge".to_string(),
            vertex_weight_name: "bevel_weight_vert".to_string(),
        }
    }
}

pub fn init_data() -> BevelModifierData { BevelModifierData::default() }
pub fn is_disabled(d: &BevelModifierData) -> bool { d.value == 0.0 }
pub fn do_clamp_overlap(d: &BevelModifierData) -> bool { d.flags & MOD_BEVEL_OVERLAP_OK == 0 }
pub fn loop_slide(d: &BevelModifierData) -> bool { d.flags & MOD_BEVEL_EVEN_WIDTHS == 0 }

fn edge_key(a: usize, b: usize) -> [usize; 2] { if a < b { [a, b] } else { [b, a] } }

/// Edge selection exactly as upstream tags BMesh edges: angle limit uses
/// cos(bevel_angle + 1.75e-7) against the two face normals; weight limit
/// skips zero-weight edges; vertex-group limit requires both endpoints at
/// weight >= 0.5 (cascaded modifiers interpolate weights).
pub fn selected_edges(
    d: &BevelModifierData,
    mesh: &Mesh,
    edge_weights: &dyn Fn([usize; 2]) -> f32,
) -> Vec<[usize; 2]> {
    let threshold = (d.bevel_angle + 0.000000175).cos();
    let group = mesh.group_index(&d.defgrp_name);
    let invert = d.flags & MOD_BEVEL_INVERT_VGROUP != 0;
    let vweight = |v: usize| {
        let w = mesh.weight(v, group);
        if invert && group.is_some() { 1.0 - w } else { w }
    };
    let mut incident: Vec<([usize; 2], Vec<usize>)> = Vec::new();
    for (fi, f) in mesh.faces.iter().enumerate() {
        for i in 0..f.len() {
            let k = edge_key(f[i], f[(i + 1) % f.len()]);
            match incident.iter_mut().find(|(e, _)| *e == k) {
                Some((_, v)) => v.push(fi),
                None => incident.push((k, vec![fi])),
            }
        }
    }
    let mut out = Vec::new();
    for (k, faces) in &incident {
        let manifold = faces.len() == 2;
        let selected = if d.lim_flags & MOD_BEVEL_ANGLE != 0 {
            manifold && {
                let n1 = mesh.face_normal(&mesh.faces[faces[0]]);
                let n2 = mesh.face_normal(&mesh.faces[faces[1]]);
                vdot(n1, n2) < threshold
            }
        } else if manifold {
            if d.lim_flags & MOD_BEVEL_WEIGHT != 0 {
                edge_weights(*k) != 0.0
            } else {
                vweight(k[0]) >= 0.5 && vweight(k[1]) >= 0.5
            }
        } else {
            false
        };
        if selected {
            out.push(*k);
        }
    }
    out
}

/// Vertices selected in vertex-affect mode (weight nonzero, or group
/// weight >= 0.5).
pub fn selected_verts(
    d: &BevelModifierData,
    mesh: &Mesh,
    vert_weights: &dyn Fn(usize) -> f32,
) -> Vec<usize> {
    let group = mesh.group_index(&d.defgrp_name);
    let invert = d.flags & MOD_BEVEL_INVERT_VGROUP != 0;
    (0..mesh.positions.len())
        .filter(|&v| {
            if d.lim_flags & MOD_BEVEL_WEIGHT != 0 {
                vert_weights(v) != 0.0
            } else {
                let w = mesh.weight(v, group);
                let w = if invert && group.is_some() { 1.0 - w } else { w };
                w >= 0.5
            }
        })
        .collect()
}

/// Superellipse profile height at parameter t in [0,1]: profile 0.5 is
/// round, 0 is concave, 1 is convex.
pub fn profile_height(profile: f32, t: f32) -> f32 {
    let p = clampf(profile, 0.0, 1.0);
    let exponent = if p < 0.5 { 1.0 + (0.5 - p) * 4.0 } else { 1.0 / (1.0 + (p - 0.5) * 4.0) };
    (1.0 - (1.0 - t).powf(exponent)).clamp(0.0, 1.0)
}

/// Effective bevel width for the offset type. Percent is relative to the
/// shortest selected edge; depth/width scale by the profile geometry.
pub fn effective_width(d: &BevelModifierData, mesh: &Mesh, selected: &[[usize; 2]]) -> f32 {
    match d.val_flags {
        MOD_BEVEL_AMT_PERCENT => {
            let shortest = selected
                .iter()
                .map(|e| vdist(mesh.positions[e[0]], mesh.positions[e[1]]))
                .fold(f32::INFINITY, f32::min);
            if shortest.is_finite() { d.value * 0.01 * shortest } else { 0.0 }
        }
        MOD_BEVEL_AMT_DEPTH => d.value * 2.0,
        _ => d.value,
    }
}

/// Stand-in bevel construction: faces touching selected edges (or selected
/// vertices) are inset toward their centroid by the effective width over
/// `res` profile steps, with bevel strips joining inset to original rim.
/// The full BMesh bevel kernel (miters, vmesh, clamp) is not reproduced.
pub fn modify_mesh(
    d: &BevelModifierData,
    mesh: &Mesh,
    edge_weights: &dyn Fn([usize; 2]) -> f32,
    vert_weights: &dyn Fn(usize) -> f32,
) -> Mesh {
    if mesh.positions.is_empty() || is_disabled(d) {
        return mesh.clone();
    }
    let sel_edges = if d.affect_type == MOD_BEVEL_AFFECT_EDGES {
        selected_edges(d, mesh, edge_weights)
    } else {
        Vec::new()
    };
    let sel_verts = if d.affect_type == MOD_BEVEL_AFFECT_VERTICES {
        selected_verts(d, mesh, vert_weights)
    } else {
        Vec::new()
    };
    if sel_edges.is_empty() && sel_verts.is_empty() {
        return mesh.clone();
    }
    let width = effective_width(d, mesh, &sel_edges);
    let steps = d.res.max(1) as usize;
    let mut out = mesh.clone();
    out.faces = Vec::new();
    out.face_materials = Vec::new();
    out.corner_uvs = Vec::new();
    let bevel_mat = if d.mat >= 0 { d.mat } else { 0 };
    for (fi, f) in mesh.faces.iter().enumerate() {
        let mat = mesh.face_materials.get(fi).copied().unwrap_or(0);
        let touches = f.iter().any(|v| sel_verts.contains(v))
            || (0..f.len()).any(|i| sel_edges.contains(&edge_key(f[i], f[(i + 1) % f.len()])));
        if !touches || f.len() < 3 {
            out.faces.push(f.clone());
            out.face_materials.push(mat);
            continue;
        }
        let center = mesh.face_center(f);
        let mut rim: Vec<usize> = f.clone();
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            let inset = width * profile_height(d.profile, t);
            let mut ring = Vec::new();
            for &v in f {
                let p = mesh.positions[v];
                let dir = vsub(center, p);
                let dist = vlen(dir);
                let np = if dist > 1e-12 {
                    vadd(p, vscale(dir, (inset / dist).min(0.45)))
                } else {
                    p
                };
                out.positions.push(np);
                out.deform.push(mesh.deform.get(v).cloned().unwrap_or_default());
                ring.push(out.positions.len() - 1);
            }
            for i in 0..f.len() {
                let j = (i + 1) % f.len();
                out.faces.push(vec![rim[i], rim[j], ring[j], ring[i]]);
                out.face_materials.push(if d.mat >= 0 { bevel_mat } else { mat });
            }
            rim = ring;
        }
        out.faces.push(rim);
        out.face_materials.push(mat);
    }
    out.rebuild_edges();
    out
}

pub fn panel_plan() -> Vec<PanelPlan> {
    vec![panel_kids("bevel", "Bevel", &["affect", "width", "segments"], vec![
        panel("profile", "Profile", &["profile_type", "profile", "custom_profile"]),
        panel("geometry", "Geometry", &["use_clamp_overlap", "loop_slide", "mark_seam", "mark_sharp", "material", "miter_outer", "miter_inner", "spread", "vmesh_method"]),
        panel("shading", "Shading", &["harden_normals", "face_strength_mode"]),
        panel("selection", "Selection", &["limit_method", "angle_limit", "vertex_group", "invert_vertex_group"]),
    ])]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cube() -> Mesh {
        let p = vec![
            [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0],
        ];
        let f = vec![
            vec![0, 3, 2, 1], vec![4, 5, 6, 7], vec![0, 1, 5, 4],
            vec![1, 2, 6, 5], vec![2, 3, 7, 6], vec![3, 0, 4, 7],
        ];
        Mesh { positions: p, faces: f, ..Default::default() }
    }
    #[test]
    fn defaults() {
        let d = init_data();
        assert_eq!(d.value, 0.1);
        assert_eq!(d.res, 1);
        assert_eq!(d.lim_flags, MOD_BEVEL_ANGLE);
        assert_eq!(d.mat, -1);
        assert!((d.bevel_angle - 0.5235988).abs() < 1e-6);
        assert!(d.custom_profile.is_some());
    }
    #[test]
    fn angle_selects_cube_edges() {
        let d = init_data();
        let sel = selected_edges(&d, &cube(), &|_| 0.0);
        assert_eq!(sel.len(), 12);
        let mut d2 = init_data();
        d2.bevel_angle = 100.0f32.to_radians();
        assert!(selected_edges(&d2, &cube(), &|_| 0.0).is_empty());
    }
    #[test]
    fn modify_adds_geometry() {
        let d = init_data();
        let out = modify_mesh(&d, &cube(), &|_| 0.0, &|_| 0.0);
        assert!(out.positions.len() > 8);
        assert!(out.faces.len() > 6);
        let mut zero = init_data();
        zero.value = 0.0;
        assert!(is_disabled(&zero));
        assert_eq!(modify_mesh(&zero, &cube(), &|_| 0.0, &|_| 0.0).positions.len(), 8);
    }
}
