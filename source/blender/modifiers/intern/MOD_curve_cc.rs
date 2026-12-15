//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_curve.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_curve.cc";
pub const ORIGINAL_LINES: u32 = 221;
pub const STATUS: &str = "written-partial: evaluated curve frames/radius from CurveCache approximated by parallel-transport polyline";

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
    idname: "Curve", name: "Curve", struct_name: "CurveModifierData",
    kind: ModifierKind::OnlyDeform,
    flags: FLAG_ACCEPTS_CVS | FLAG_ACCEPTS_VERTEX_COS_ONLY | FLAG_SUPPORTS_EDITMODE,
    icon: "ICON_MOD_CURVE",
    properties: &["object", "deform_axis", "vertex_group", "invert_vertex_group"],
    depends_on_time: false, has_deform: true, has_modify_mesh: false, has_panel: true,
};

pub const MOD_CURVE_INVERT_VGROUP: i32 = 1 << 0;
// CurveModifierDefaultAxis.
pub const MOD_CURVE_POSX: i32 = 1;
pub const MOD_CURVE_POSY: i32 = 2;
pub const MOD_CURVE_POSZ: i32 = 3;
pub const MOD_CURVE_NEGX: i32 = 4;
pub const MOD_CURVE_NEGY: i32 = 5;
pub const MOD_CURVE_NEGZ: i32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Curve, Mesh, Other }

#[derive(Clone, Debug)]
pub struct CurveModifierData {
    pub object: Option<ObjectType>,
    pub name: String,
    pub defaxis: i32,
    pub flag: i32,
}

impl Default for CurveModifierData {
    fn default() -> Self {
        Self {
            object: None,
            name: String::new(),
            defaxis: MOD_CURVE_POSX,
            flag: 0,
        }
    }
}

pub fn init_data() -> CurveModifierData { CurveModifierData::default() }

pub fn is_disabled(d: &CurveModifierData) -> bool {
    d.object != Some(ObjectType::Curve)
}

/// Evaluated curve as a polyline with per-point frames (tangent, normal,
/// binormal), arc lengths, and optional radius for stretch compensation.
/// Stand-in for the evaluated CurveCache upstream deforms along.
#[derive(Clone, Debug)]
pub struct CurvePath {
    pub points: Vec<Vec3>,
    pub tangents: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub binormals: Vec<Vec3>,
    pub lengths: Vec<f32>,
    pub cyclic: bool,
}

impl CurvePath {
    /// Build frames by parallel transport along the polyline.
    pub fn from_points(points: Vec<Vec3>, cyclic: bool) -> Self {
        let n = points.len();
        let mut tangents = vec![[1.0, 0.0, 0.0]; n];
        for i in 0..n {
            let prev = if i == 0 {
                if cyclic && n > 1 { points[n - 1] } else { points[i] }
            } else {
                points[i - 1]
            };
            let next = if i + 1 == n {
                if cyclic && n > 1 { points[0] } else { points[i] }
            } else {
                points[i + 1]
            };
            let t = vnorm(vsub(next, prev));
            if vlen(t) > 0.0 {
                tangents[i] = t;
            }
        }
        let mut normals = vec![[0.0, 1.0, 0.0]; n];
        let mut binormals = vec![[0.0, 0.0, 1.0]; n];
        if n > 0 {
            let seed = if tangents[0][1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
            let mut normal = vnorm(vsub(seed, vscale(tangents[0], vdot(seed, tangents[0]))));
            for i in 0..n {
                // Project previous normal onto plane perpendicular to tangent.
                normal = vnorm(vsub(normal, vscale(tangents[i], vdot(normal, tangents[i]))));
                if vlen(normal) == 0.0 {
                    normal = [0.0, 1.0, 0.0];
                }
                normals[i] = normal;
                binormals[i] = vnorm(vcross(tangents[i], normal));
            }
        }
        let mut lengths = vec![0.0f32; n];
        for i in 1..n {
            lengths[i] = lengths[i - 1] + vdist(points[i], points[i - 1]);
        }
        Self { points, tangents, normals, binormals, lengths, cyclic }
    }

    pub fn total_length(&self) -> f32 {
        let base = self.lengths.last().copied().unwrap_or(0.0);
        if self.cyclic && self.points.len() > 1 {
            base + vdist(self.points[0], self.points[self.points.len() - 1])
        } else {
            base
        }
    }

    /// Sample position and frame at arc distance `dist` from the start.
    /// Non-cyclic curves extrapolate along the end tangents, as upstream.
    pub fn sample(&self, dist: f32) -> (Vec3, Vec3, Vec3, Vec3) {
        let n = self.points.len();
        if n == 0 {
            return ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        }
        if n == 1 {
            return (self.points[0], self.tangents[0], self.normals[0], self.binormals[0]);
        }
        let total = self.total_length();
        let mut d = dist;
        if self.cyclic && total > 0.0 {
            d = d.rem_euclid(total);
        }
        if d <= 0.0 {
            let p = vadd(self.points[0], vscale(self.tangents[0], d));
            return (p, self.tangents[0], self.normals[0], self.binormals[0]);
        }
        if d >= total {
            let p = vadd(
                self.points[n - 1],
                vscale(self.tangents[n - 1], d - self.lengths[n - 1]),
            );
            return (p, self.tangents[n - 1], self.normals[n - 1], self.binormals[n - 1]);
        }
        // Find segment (including the closing segment for cyclic curves).
        let segments = if self.cyclic { n } else { n - 1 };
        for i in 0..segments {
            let j = (i + 1) % n;
            let seg_start = self.lengths[i];
            let seg_len = vdist(self.points[j], self.points[i]);
            if d <= seg_start + seg_len || i == segments - 1 {
                let t = if seg_len > 0.0 { (d - seg_start) / seg_len } else { 0.0 };
                let p = vlerp(self.points[i], self.points[j], t);
                let tan = vnorm(vlerp(self.tangents[i], self.tangents[j], t));
                let nor = vnorm(vlerp(self.normals[i], self.normals[j], t));
                let bin = vnorm(vcross(tan, nor));
                let nor = vnorm(vcross(bin, tan));
                return (p, tan, nor, bin);
            }
        }
        (self.points[n - 1], self.tangents[n - 1], self.normals[n - 1], self.binormals[n - 1])
    }
}

/// Axis mapping: (along-axis index, sign, other two indices).
fn axis_map(defaxis: i32) -> (usize, f32, usize, usize) {
    match defaxis {
        MOD_CURVE_POSY => (1, 1.0, 0, 2),
        MOD_CURVE_POSZ => (2, 1.0, 0, 1),
        MOD_CURVE_NEGX => (0, -1.0, 1, 2),
        MOD_CURVE_NEGY => (1, -1.0, 0, 2),
        MOD_CURVE_NEGZ => (2, -1.0, 0, 1),
        _ => (0, 1.0, 1, 2), // MOD_CURVE_POSX
    }
}

/// Curve deform: the coordinate along the deform axis becomes arc distance
/// along the curve; the other two coordinates offset in the curve frame.
/// Blended by vertex-group weight (inverted on request).
pub fn deform_verts(
    d: &CurveModifierData,
    mesh: &Mesh,
    curve: &CurvePath,
    positions: &mut [Vec3],
) {
    if is_disabled(d) || curve.points.is_empty() {
        return;
    }
    let (axis, sign, other_a, other_b) = axis_map(d.defaxis);
    let group = mesh.group_index(&d.name);
    let invert = d.flag & MOD_CURVE_INVERT_VGROUP != 0;
    for i in 0..positions.len() {
        let orig = positions[i];
        let dist = orig[axis] * sign;
        let (center, _tan, nor, bin) = curve.sample(dist);
        let deformed = vadd(
            center,
            vadd(vscale(nor, orig[other_a]), vscale(bin, orig[other_b])),
        );
        let mut w = mesh.weight(i, group);
        if invert && group.is_some() {
            w = 1.0 - w;
        }
        positions[i] = vlerp(orig, deformed, w);
    }
}

pub fn deform_verts_em(
    d: &CurveModifierData,
    mesh: &Mesh,
    curve: &CurvePath,
    positions: &mut [Vec3],
) {
    deform_verts(d, mesh, curve, positions);
}

pub fn panel_plan() -> Vec<PanelPlan> {
    vec![panel("curve", "Curve", &["object", "deform_axis", "vertex_group", "invert_vertex_group"])]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_disabled() {
        let d = init_data();
        assert_eq!(d.defaxis, MOD_CURVE_POSX);
        assert!(is_disabled(&d));
    }
    #[test]
    fn straight_curve_is_identity_offset() {
        let curve = CurvePath::from_points(vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]], false);
        let mesh = Mesh { positions: vec![[3.0, 0.5, 0.0]], ..Default::default() };
        let d = CurveModifierData { object: Some(ObjectType::Curve), ..Default::default() };
        let mut pos = mesh.positions.clone();
        deform_verts(&d, &mesh, &curve, &mut pos);
        assert!((pos[0][0] - 3.0).abs() < 1e-5);
        assert!((pos[0][1].abs() - 0.5).abs() < 1e-5);
    }
    #[test]
    fn bends_along_curve() {
        // Quarter arc in XY: point at x=pi/2 lands near (1,1).
        let pts: Vec<Vec3> = (0..=8)
            .map(|i| {
                let a = i as f32 / 8.0 * std::f32::consts::FRAC_PI_2;
                [a.sin(), 1.0 - a.cos(), 0.0]
            })
            .collect();
        let curve = CurvePath::from_points(pts, false);
        let mesh = Mesh {
            positions: vec![[std::f32::consts::FRAC_PI_2, 0.0, 0.0]],
            ..Default::default()
        };
        let d = CurveModifierData { object: Some(ObjectType::Curve), ..Default::default() };
        let mut pos = mesh.positions.clone();
        deform_verts(&d, &mesh, &curve, &mut pos);
        assert!((pos[0][0] - 1.0).abs() < 0.05);
        assert!((pos[0][1] - 1.0).abs() < 0.05);
    }
}
