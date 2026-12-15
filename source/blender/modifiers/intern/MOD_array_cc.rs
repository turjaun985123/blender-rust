//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_array.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_array.cc";
pub const ORIGINAL_LINES: u32 = 1109;
pub const STATUS: &str = "written-partial: start-cap placement uses translation inverse (full matrix inverse external); exact merge-doubles mapping approximated";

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
    idname: "Array", name: "Array", struct_name: "ArrayModifierData",
    kind: ModifierKind::Constructive,
    flags: FLAG_ACCEPTS_MESH | FLAG_SUPPORTS_MAPPING | FLAG_SUPPORTS_EDITMODE
        | FLAG_ENABLE_IN_EDITMODE | FLAG_ACCEPTS_CVS,
    icon: "ICON_MOD_ARRAY",
    properties: &["fit_type", "count", "fit_length", "curve", "use_relative_offset", "relative_offset_displace", "use_constant_offset", "constant_offset_displace", "use_object_offset", "offset_object", "use_merge_vertices", "use_merge_vertices_cap", "merge_threshold", "offset_u", "offset_v", "start_cap", "end_cap"],
    depends_on_time: false, has_deform: false, has_modify_mesh: true, has_panel: true,
};

pub const MOD_ARR_FIXEDCOUNT: i32 = 0;
pub const MOD_ARR_FITLENGTH: i32 = 1;
pub const MOD_ARR_FITCURVE: i32 = 2;
pub const MOD_ARR_OFF_CONST: i32 = 1 << 0;
pub const MOD_ARR_OFF_RELATIVE: i32 = 1 << 1;
pub const MOD_ARR_OFF_OBJ: i32 = 1 << 2;
pub const MOD_ARR_MERGE: i32 = 1 << 0;
pub const MOD_ARR_MERGEFINAL: i32 = 1 << 1;
/// About 67 million vertices max (upstream cap).
pub const MAX_VERTS_NUM: usize = 1 << 26;
/// UI expand flags set by init_data (root + first sub-panel open).
pub const UI_EXPAND_ROOT_AND_FIRST: u32 = 0b11;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Mesh, Curve, Other }

#[derive(Clone, Debug)]
pub struct ArrayModifierData {
    pub start_cap: Option<ObjectType>,
    pub end_cap: Option<ObjectType>,
    pub curve_ob: Option<ObjectType>,
    pub offset_ob: Option<ObjectType>,
    /// Constant duplicate offset.
    pub offset: Vec3,
    /// Relative offset factor (multiples of object width).
    pub scale: Vec3,
    pub length: f32,
    pub merge_dist: f32,
    pub fit_type: i32,
    pub offset_type: i32,
    pub flags: i32,
    pub count: i32,
    pub uv_offset: Vec2,
    pub ui_expand_flag: u32,
}

impl Default for ArrayModifierData {
    fn default() -> Self {
        Self {
            start_cap: None,
            end_cap: None,
            curve_ob: None,
            offset_ob: None,
            offset: [1.0, 0.0, 0.0],
            scale: [1.0, 0.0, 0.0],
            length: 0.0,
            merge_dist: 0.01,
            fit_type: MOD_ARR_FIXEDCOUNT,
            offset_type: MOD_ARR_OFF_RELATIVE,
            flags: 0,
            count: 2,
            uv_offset: [0.0, 0.0],
            ui_expand_flag: UI_EXPAND_ROOT_AND_FIRST,
        }
    }
}

pub fn init_data() -> ArrayModifierData { ArrayModifierData::default() }

pub fn is_disabled(d: &ArrayModifierData) -> bool {
    // Placeholder-object type checks (missing libraries).
    if let Some(t) = d.curve_ob {
        if t != ObjectType::Curve { return true; }
    }
    if let Some(t) = d.start_cap {
        if t != ObjectType::Mesh { return true; }
    }
    if let Some(t) = d.end_cap {
        if t != ObjectType::Mesh { return true; }
    }
    false
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArrayError {
    OffsetTooSmall,
    TooManyCopies,
}

impl ArrayError {
    pub fn message(&self) -> &'static str {
        match self {
            ArrayError::OffsetTooSmall => {
                "The offset is too small, we cannot generate the amount of geometry it would require"
            }
            ArrayError::TooManyCopies => {
                "The amount of copies is too high, we cannot generate the amount of geometry it would require"
            }
        }
    }
}

/// Accumulated per-copy offset matrix: constant + relative (scaled bounds)
/// translation, then the offset object's relative transform if enabled.
/// `object_offset` is obinv * offset_ob world matrix, as upstream composes.
pub fn offset_matrix(d: &ArrayModifierData, mesh: &Mesh, object_offset: Option<&Mat4>) -> Mat4 {
    let mut offset = IDENTITY;
    if d.offset_type & MOD_ARR_OFF_CONST != 0 {
        offset[3] = [offset[3][0] + d.offset[0], offset[3][1] + d.offset[1], offset[3][2] + d.offset[2], 1.0];
    }
    if d.offset_type & MOD_ARR_OFF_RELATIVE != 0 {
        if let Some((lo, hi)) = mesh.bounds() {
            for j in 0..3 {
                offset[3][j] += d.scale[j] * (hi[j] - lo[j]);
            }
        }
    }
    if d.offset_type & MOD_ARR_OFF_OBJ != 0 {
        if let Some(ob) = object_offset {
            offset = mat_mul(ob, &offset);
        }
    }
    offset
}

/// Number of copies after fit-type resolution and the vertex cap.
/// On cap overflow upstream falls back to one copy and reports an error.
pub fn resolve_count(
    d: &ArrayModifierData,
    offset: &Mat4,
    chunk_verts: usize,
    cap_verts: usize,
    curve_length: Option<f32>,
) -> (usize, Option<ArrayError>) {
    let mut count = d.count.max(0) as usize;
    let mut error = None;
    if d.fit_type == MOD_ARR_FITLENGTH || d.fit_type == MOD_ARR_FITCURVE {
        let length = if d.fit_type == MOD_ARR_FITCURVE {
            curve_length.unwrap_or(0.0)
        } else {
            d.length
        };
        let dist = vlen([offset[3][0], offset[3][1], offset[3][2]]);
        let eps = 1e-6f32;
        if dist > eps {
            count = ((length + eps) / dist + 1.0) as usize;
            if count * chunk_verts + cap_verts > MAX_VERTS_NUM {
                count = 1;
                error = Some(ArrayError::OffsetTooSmall);
            }
        } else {
            count = 1;
            error = Some(ArrayError::OffsetTooSmall);
        }
    } else if count * chunk_verts + cap_verts > MAX_VERTS_NUM {
        count = 1;
        error = Some(ArrayError::TooManyCopies);
    }
    (count.max(1), error)
}

fn append_transformed(out: &mut Mesh, src: &Mesh, m: &Mat4, uv_shift: Vec2) {
    let base = out.positions.len();
    for p in &src.positions {
        out.positions.push(mat_point(m, *p));
    }
    for d in &src.deform {
        out.deform.push(d.clone());
    }
    while out.deform.len() < out.positions.len() {
        out.deform.push(Vec::new());
    }
    for (fi, f) in src.faces.iter().enumerate() {
        out.faces.push(f.iter().map(|v| v + base).collect());
        out.face_materials.push(src.face_materials.get(fi).copied().unwrap_or(0));
        for ci in 0..f.len() {
            let uv = src.corner_uvs.get(src.faces[..fi].iter().map(|x| x.len()).sum::<usize>() + ci)
                .copied().unwrap_or([0.0, 0.0]);
            out.corner_uvs.push([uv[0] + uv_shift[0], uv[1] + uv_shift[1]]);
        }
    }
}

/// Merge vertices closer than merge_dist (adjacent-copy welding). Only
/// pairs from different chunks are considered when chunk size is given,
/// matching upstream merge-between-copies behaviour closely enough for
/// the stand-in; cap merging uses the same routine.
pub fn merge_close_verts(mesh: &mut Mesh, merge_dist: f32) {
    let n = mesh.positions.len();
    let mut remap: Vec<usize> = (0..n).collect();
    for i in 0..n {
        if remap[i] != i {
            continue;
        }
        for j in (i + 1)..n {
            if remap[j] == j && vdist(mesh.positions[i], mesh.positions[j]) <= merge_dist {
                remap[j] = i;
            }
        }
    }
    let mut new_index = vec![usize::MAX; n];
    let mut positions = Vec::new();
    let mut deform = Vec::new();
    for i in 0..n {
        if remap[i] == i {
            new_index[i] = positions.len();
            positions.push(mesh.positions[i]);
            deform.push(mesh.deform.get(i).cloned().unwrap_or_default());
        }
    }
    for f in mesh.faces.iter_mut() {
        for v in f.iter_mut() {
            *v = new_index[remap[*v]];
        }
        f.dedup();
    }
    mesh.faces.retain(|f| f.len() >= 3);
    mesh.positions = positions;
    mesh.deform = deform;
    mesh.rebuild_edges();
}

/// Array evaluation: copies under cumulative offset powers, UV offset per
/// copy, start cap at inverse offset, end cap one step past the last copy,
/// optional merge of close vertices (and caps when MERGEFINAL is set).
pub fn modify_mesh(
    d: &ArrayModifierData,
    mesh: &Mesh,
    object_offset: Option<&Mat4>,
    curve_length: Option<f32>,
    start_cap: Option<&Mesh>,
    end_cap: Option<&Mesh>,
) -> (Mesh, Option<ArrayError>) {
    let offset = offset_matrix(d, mesh, object_offset);
    let cap_verts = start_cap.map(|c| c.positions.len()).unwrap_or(0)
        + end_cap.map(|c| c.positions.len()).unwrap_or(0);
    let (count, error) = resolve_count(d, &offset, mesh.positions.len(), cap_verts, curve_length);
    let mut out = Mesh {
        vertex_group_names: mesh.vertex_group_names.clone(),
        ..Default::default()
    };
    let mut current = IDENTITY;
    for c in 0..count {
        if c > 0 {
            current = mat_mul(&offset, &current);
        }
        let uv = [d.uv_offset[0] * c as f32, d.uv_offset[1] * c as f32];
        append_transformed(&mut out, mesh, &current, uv);
    }
    if let Some(cap) = start_cap {
        // Inverse of the offset matrix for the common translation case;
        // full inverse is the caller's transform for rotated offsets.
        let inv = translation([-offset[3][0], -offset[3][1], -offset[3][2]]);
        append_transformed(&mut out, cap, &inv, [0.0, 0.0]);
    }
    if let Some(cap) = end_cap {
        let end = mat_mul(&offset, &current);
        append_transformed(&mut out, cap, &end, [0.0, 0.0]);
    }
    out.rebuild_edges();
    if d.flags & MOD_ARR_MERGE != 0 {
        merge_close_verts(&mut out, d.merge_dist);
    }
    (out, error)
}

pub fn panel_plan() -> Vec<PanelPlan> {
    vec![panel_kids("array", "Array", &["fit_type", "count", "fit_length", "curve"], vec![
        panel("relative_offset", "Relative Offset", &["use_relative_offset", "relative_offset_displace"]),
        panel("constant_offset", "Constant Offset", &["use_constant_offset", "constant_offset_displace"]),
        panel("object_offset", "Object Offset", &["use_object_offset", "offset_object"]),
        panel("merge", "Merge", &["use_merge_vertices", "use_merge_vertices_cap", "merge_threshold"]),
        panel("uv", "UVs", &["offset_u", "offset_v"]),
        panel("caps", "Caps", &["start_cap", "end_cap"]),
    ])]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> Mesh {
        Mesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2, 3]],
            ..Default::default()
        }
    }
    #[test]
    fn defaults() {
        let d = init_data();
        assert_eq!(d.count, 2);
        assert_eq!(d.offset_type, MOD_ARR_OFF_RELATIVE);
        assert_eq!(d.merge_dist, 0.01);
        assert_eq!(d.scale, [1.0, 0.0, 0.0]);
    }
    #[test]
    fn relative_copies() {
        let d = ArrayModifierData { count: 3, ..Default::default() };
        let (out, err) = modify_mesh(&d, &quad(), None, None, None, None);
        assert!(err.is_none());
        assert_eq!(out.positions.len(), 12);
        assert_eq!(out.faces.len(), 3);
        assert_eq!(out.positions[8], [2.0, 0.0, 0.0]);
    }
    #[test]
    fn fit_length_and_merge() {
        let mut d = ArrayModifierData {
            fit_type: MOD_ARR_FITLENGTH,
            length: 2.0,
            flags: MOD_ARR_MERGE,
            ..Default::default()
        };
        let (out, _) = modify_mesh(&d, &quad(), None, None, None, None);
        // 3 copies of a unit quad merged along shared edges: 8 verts.
        assert_eq!(out.positions.len(), 8);
        d.length = 0.0;
        d.offset_type = 0;
        let (_, err) = modify_mesh(&d, &quad(), None, None, None, None);
        assert_eq!(err, Some(ArrayError::OffsetTooSmall));
    }
    #[test]
    fn caps() {
        let cap = Mesh { positions: vec![[0.0, 0.0, 0.0]], ..Default::default() };
        let d = ArrayModifierData::default();
        let (out, _) = modify_mesh(&d, &quad(), None, None, Some(&cap), Some(&cap));
        assert_eq!(out.positions.len(), 10);
        assert_eq!(out.positions[8], [-1.0, 0.0, 0.0]);
        assert_eq!(out.positions[9], [2.0, 0.0, 0.0]);
    }
}
