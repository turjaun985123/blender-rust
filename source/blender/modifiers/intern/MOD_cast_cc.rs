//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_cast.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_cast.cc";
pub const ORIGINAL_LINES: u32 = 536;
pub const STATUS: &str = "written";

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
    idname: "Cast", name: "Cast", struct_name: "CastModifierData",
    kind: ModifierKind::OnlyDeform,
    flags: FLAG_ACCEPTS_CVS | FLAG_ACCEPTS_VERTEX_COS_ONLY | FLAG_SUPPORTS_EDITMODE,
    icon: "ICON_MOD_CAST",
    properties: &["cast_type", "object", "use_transform", "factor", "radius", "use_radius_as_size", "size", "vertex_group", "invert_vertex_group", "use_x", "use_y", "use_z"],
    depends_on_time: false, has_deform: true, has_modify_mesh: false, has_panel: true,
};

pub const MOD_CAST_INVERT_VGROUP: i32 = 1 << 0;
pub const MOD_CAST_X: i32 = 1 << 1;
pub const MOD_CAST_Y: i32 = 1 << 2;
pub const MOD_CAST_Z: i32 = 1 << 3;
pub const MOD_CAST_USE_OB_TRANSFORM: i32 = 1 << 4;
pub const MOD_CAST_SIZE_FROM_RADIUS: i32 = 1 << 5;
pub const MOD_CAST_TYPE_SPHERE: i32 = 0;
pub const MOD_CAST_TYPE_CYLINDER: i32 = 1;
pub const MOD_CAST_TYPE_CUBOID: i32 = 2;

#[derive(Clone, Debug)]
pub struct CastModifierData {
    pub object: Option<String>,
    pub fac: f32,
    pub radius: f32,
    pub size: f32,
    pub defgrp_name: String,
    pub flag: i32,
    pub cast_type: i32,
}

impl Default for CastModifierData {
    fn default() -> Self {
        Self {
            object: None,
            fac: 0.5,
            radius: 0.0,
            size: 0.0,
            defgrp_name: String::new(),
            flag: MOD_CAST_X | MOD_CAST_Y | MOD_CAST_Z | MOD_CAST_SIZE_FROM_RADIUS,
            cast_type: MOD_CAST_TYPE_SPHERE,
        }
    }
}

pub fn init_data() -> CastModifierData { CastModifierData::default() }

pub fn is_disabled(d: &CastModifierData) -> bool {
    d.fac == 0.0 || d.flag & (MOD_CAST_X | MOD_CAST_Y | MOD_CAST_Z) == 0
}

/// Control-object placement: center in local space, plus the optional
/// transform pair (mat into control space, imat back) for use_transform.
#[derive(Clone, Debug)]
pub struct CastControl {
    pub center: Vec3,
    pub transform: Option<(Mat4, Mat4)>,
}

impl Default for CastControl {
    fn default() -> Self {
        Self { center: [0.0, 0.0, 0.0], transform: None }
    }
}

fn to_control(d: &CastModifierData, ctrl: &CastControl, p: Vec3) -> Vec3 {
    if d.object.is_none() {
        return p;
    }
    if d.flag & MOD_CAST_USE_OB_TRANSFORM != 0 {
        if let Some((mat, _)) = &ctrl.transform {
            return mat_point(mat, p);
        }
    }
    vsub(p, ctrl.center)
}

fn from_control(d: &CastModifierData, ctrl: &CastControl, p: Vec3) -> Vec3 {
    if d.object.is_none() {
        return p;
    }
    if d.flag & MOD_CAST_USE_OB_TRANSFORM != 0 {
        if let Some((_, imat)) = &ctrl.transform {
            return mat_point(imat, p);
        }
    }
    vadd(p, ctrl.center)
}

fn vertex_factor(d: &CastModifierData, mesh: &Mesh, i: usize) -> Option<f32> {
    let group = mesh.group_index(&d.defgrp_name);
    if group.is_none() {
        return Some(d.fac);
    }
    let mut w = mesh.weight(i, group);
    if d.flag & MOD_CAST_INVERT_VGROUP != 0 {
        w = 1.0 - w;
    }
    if w == 0.0 {
        None
    } else {
        Some(d.fac * w)
    }
}

fn sphere_do(d: &CastModifierData, mesh: &Mesh, ctrl: &CastControl, positions: &mut [Vec3]) {
    let mut flag = d.flag;
    if d.cast_type == MOD_CAST_TYPE_CYLINDER {
        flag &= !MOD_CAST_Z;
    }
    let has_radius = d.radius > f32::EPSILON;
    let mut len = if flag & MOD_CAST_SIZE_FROM_RADIUS != 0 { d.radius } else { d.size };
    if len <= 0.0 {
        // Mean distance from center; 10.0 when everything sits at center.
        let mut sum = 0.0;
        for p in positions.iter() {
            sum += vdist(ctrl.center, *p);
        }
        len = if positions.is_empty() { 0.0 } else { sum / positions.len() as f32 };
        if len == 0.0 {
            len = 10.0;
        }
    }
    for i in 0..positions.len() {
        let mut tmp = to_control(d, ctrl, positions[i]);
        let mut vec = tmp;
        if d.cast_type == MOD_CAST_TYPE_CYLINDER {
            vec[2] = 0.0;
        }
        if has_radius && vlen(vec) > d.radius {
            continue;
        }
        let Some(fac) = vertex_factor(d, mesh, i) else { continue };
        let facm = 1.0 - fac;
        vec = vnorm(vec);
        if flag & MOD_CAST_X != 0 { tmp[0] = fac * vec[0] * len + facm * tmp[0]; }
        if flag & MOD_CAST_Y != 0 { tmp[1] = fac * vec[1] * len + facm * tmp[1]; }
        if flag & MOD_CAST_Z != 0 { tmp[2] = fac * vec[2] * len + facm * tmp[2]; }
        positions[i] = from_control(d, ctrl, tmp);
    }
}

fn cuboid_do(d: &CastModifierData, mesh: &Mesh, ctrl: &CastControl, positions: &mut [Vec3]) {
    let has_radius = d.radius > f32::EPSILON;
    let (min, max) = if d.flag & MOD_CAST_SIZE_FROM_RADIUS != 0 && has_radius {
        ([-d.radius; 3], [d.radius; 3])
    } else if d.flag & MOD_CAST_SIZE_FROM_RADIUS == 0 && d.size > 0.0 {
        ([-d.size; 3], [d.size; 3])
    } else {
        // Symmetric bounding box around the origin (control center counts).
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        let mut grow = |p: Vec3| {
            for a in 0..3 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        };
        if d.object.is_some() {
            grow([0.0, 0.0, 0.0]);
        }
        for p in positions.iter() {
            grow(to_control(d, ctrl, *p));
        }
        if !lo[0].is_finite() {
            lo = [0.0; 3];
            hi = [0.0; 3];
        }
        for a in 0..3 {
            if lo[a].abs() > hi[a].abs() {
                hi[a] = lo[a].abs();
            }
            lo[a] = -hi[a];
        }
        (lo, hi)
    };
    // Bounding-box corners by octant.
    let mut bb = [[0.0f32; 3]; 8];
    for (oct, corner) in bb.iter_mut().enumerate() {
        corner[0] = if oct & 1 != 0 { max[0] } else { min[0] };
        corner[1] = if oct & 2 != 0 { max[1] } else { min[1] };
        corner[2] = if oct & 4 != 0 { max[2] } else { min[2] };
    }
    for i in 0..positions.len() {
        let mut tmp = to_control(d, ctrl, positions[i]);
        if has_radius
            && (tmp[0].abs() > d.radius || tmp[1].abs() > d.radius || tmp[2].abs() > d.radius)
        {
            continue;
        }
        let Some(fac) = vertex_factor(d, mesh, i) else { continue };
        let facm = 1.0 - fac;
        let mut octant = 0usize;
        if tmp[0] > 0.0 { octant += 1; }
        if tmp[1] > 0.0 { octant += 2; }
        if tmp[2] > 0.0 { octant += 4; }
        let apex = bb[octant];
        let ratio = [
            safe_div(tmp[0], apex[0]),
            safe_div(tmp[1], apex[1]),
            safe_div(tmp[2], apex[2]),
        ];
        let mut coord = 0usize;
        if ratio[1] > ratio[0] { coord = 1; }
        if ratio[2] > ratio[coord] { coord = 2; }
        if tmp[coord].abs() < f32::EPSILON {
            continue;
        }
        let fbb = apex[coord] / tmp[coord];
        if d.flag & MOD_CAST_X != 0 { tmp[0] = facm * tmp[0] + fac * tmp[0] * fbb; }
        if d.flag & MOD_CAST_Y != 0 { tmp[1] = facm * tmp[1] + fac * tmp[1] * fbb; }
        if d.flag & MOD_CAST_Z != 0 { tmp[2] = facm * tmp[2] + fac * tmp[2] * fbb; }
        positions[i] = from_control(d, ctrl, tmp);
    }
}

pub fn deform_verts(
    d: &CastModifierData,
    mesh: &Mesh,
    ctrl: &CastControl,
    positions: &mut [Vec3],
) {
    if d.cast_type == MOD_CAST_TYPE_CUBOID {
        cuboid_do(d, mesh, ctrl, positions);
    } else {
        sphere_do(d, mesh, ctrl, positions);
    }
}

pub fn panel_plan() -> Vec<PanelPlan> {
    vec![panel("cast", "Cast", &[
        "cast_type", "object", "use_transform", "factor", "radius",
        "use_radius_as_size", "size", "vertex_group", "invert_vertex_group",
        "use_x", "use_y", "use_z",
    ])]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_disabled() {
        let d = init_data();
        assert_eq!(d.fac, 0.5);
        assert_eq!(d.cast_type, MOD_CAST_TYPE_SPHERE);
        assert!(!is_disabled(&d));
        let mut zero = init_data();
        zero.fac = 0.0;
        assert!(is_disabled(&zero));
    }
    #[test]
    fn sphere_full_factor() {
        let mesh = Mesh { positions: vec![[2.0, 0.0, 0.0]], ..Default::default() };
        let mut d = init_data();
        d.fac = 1.0;
        d.size = 3.0;
        d.flag &= !MOD_CAST_SIZE_FROM_RADIUS;
        let mut pos = mesh.positions.clone();
        deform_verts(&d, &mesh, &CastControl::default(), &mut pos);
        assert_eq!(pos[0], [3.0, 0.0, 0.0]);
    }
    #[test]
    fn cylinder_keeps_z() {
        let mesh = Mesh { positions: vec![[1.0, 0.0, 5.0]], ..Default::default() };
        let mut d = init_data();
        d.cast_type = MOD_CAST_TYPE_CYLINDER;
        d.fac = 1.0;
        d.size = 2.0;
        d.flag &= !MOD_CAST_SIZE_FROM_RADIUS;
        let mut pos = mesh.positions.clone();
        deform_verts(&d, &mesh, &CastControl::default(), &mut pos);
        assert_eq!(pos[0], [2.0, 0.0, 5.0]);
    }
    #[test]
    fn cuboid_projects_to_wall() {
        let mesh = Mesh {
            positions: vec![[1.0, 0.5, 0.0], [-1.0, -1.0, -1.0], [1.0, 1.0, 1.0]],
            ..Default::default()
        };
        let mut d = init_data();
        d.cast_type = MOD_CAST_TYPE_CUBOID;
        d.fac = 1.0;
        let mut pos = mesh.positions.clone();
        deform_verts(&d, &mesh, &CastControl::default(), &mut pos);
        assert_eq!(pos[0], [1.0, 0.5, 0.0]);
    }
}
