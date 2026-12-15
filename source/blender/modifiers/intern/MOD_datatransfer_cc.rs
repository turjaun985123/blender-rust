//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_datatransfer.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_datatransfer.cc";
pub const ORIGINAL_LINES: u32 = 491;
pub const STATUS: &str = "written-partial: full mapping modes (ray/normal-projection/interpolation, islands) approximated by nearest vertex/face/corner transfer";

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
    idname: "DataTransfer", name: "DataTransfer",
    struct_name: "DataTransferModifierData",
    kind: ModifierKind::NonGeometrical,
    flags: FLAG_ACCEPTS_MESH | FLAG_SUPPORTS_MAPPING | FLAG_SUPPORTS_EDITMODE,
    icon: "ICON_MOD_DATA_TRANSFER",
    properties: &["object", "use_object_transform", "mix_mode", "mix_factor", "vertex_group", "invert_vertex_group", "use_vert_data", "data_types_verts", "vert_mapping", "use_edge_data", "data_types_edges", "edge_mapping", "use_loop_data", "data_types_loops", "loop_mapping", "use_poly_data", "data_types_polys", "poly_mapping", "use_max_distance", "max_distance", "ray_radius", "islands_precision"],
    depends_on_time: false, has_deform: false, has_modify_mesh: true, has_panel: true,
};

// eDTType data-type bits.
pub const DT_TYPE_MDEFORMVERT: i32 = 1 << 0;
pub const DT_TYPE_SKIN: i32 = 1 << 2;
pub const DT_TYPE_BWEIGHT_VERT: i32 = 1 << 3;
pub const DT_TYPE_SHARP_EDGE: i32 = 1 << 8;
pub const DT_TYPE_SEAM: i32 = 1 << 9;
pub const DT_TYPE_CREASE: i32 = 1 << 10;
pub const DT_TYPE_BWEIGHT_EDGE: i32 = 1 << 11;
pub const DT_TYPE_FREESTYLE_EDGE: i32 = 1 << 12;
pub const DT_TYPE_MPROPCOL_VERT: i32 = 1 << 16;
pub const DT_TYPE_LNOR: i32 = 1 << 17;
pub const DT_TYPE_UV: i32 = 1 << 24;
pub const DT_TYPE_SHARP_FACE: i32 = 1 << 25;
pub const DT_TYPE_FREESTYLE_FACE: i32 = 1 << 26;
pub const DT_TYPE_MLOOPCOL_VERT: i32 = 1 << 27;
pub const DT_TYPE_MPROPCOL_LOOP: i32 = 1 << 28;
pub const DT_TYPE_MLOOPCOL_LOOP: i32 = 1 << 29;
pub const DT_TYPE_MAX: i32 = 30;
pub const DT_TYPE_VERT_ALL: i32 = DT_TYPE_MDEFORMVERT | DT_TYPE_SKIN | DT_TYPE_BWEIGHT_VERT
    | DT_TYPE_MPROPCOL_VERT | DT_TYPE_MLOOPCOL_VERT;
pub const DT_TYPE_EDGE_ALL: i32 = DT_TYPE_SHARP_EDGE | DT_TYPE_SEAM | DT_TYPE_CREASE
    | DT_TYPE_BWEIGHT_EDGE | DT_TYPE_FREESTYLE_EDGE;
pub const DT_TYPE_LOOP_ALL: i32 = DT_TYPE_LNOR | DT_TYPE_UV | DT_TYPE_MPROPCOL_LOOP
    | DT_TYPE_MLOOPCOL_LOOP;
pub const DT_TYPE_POLY_ALL: i32 = DT_TYPE_UV | DT_TYPE_SHARP_FACE | DT_TYPE_FREESTYLE_FACE;
/// Types that require duplicating the mesh before writing (upstream
/// DT_TYPES_AFFECT_MESH).
pub const DT_TYPES_AFFECT_MESH: i32 = DT_TYPE_BWEIGHT_VERT | DT_TYPE_BWEIGHT_EDGE
    | DT_TYPE_CREASE | DT_TYPE_SHARP_EDGE | DT_TYPE_LNOR | DT_TYPE_SHARP_FACE;

// Multilayer indices and layer selection.
pub const DT_MULTILAYER_INDEX_MAX: usize = 5;
pub const DT_LAYERS_ACTIVE_SRC: i32 = -1;
pub const DT_LAYERS_ALL_SRC: i32 = -2;
pub const DT_LAYERS_ACTIVE_DST: i32 = -1;
pub const DT_LAYERS_NAME_DST: i32 = -2;
pub const DT_LAYERS_INDEX_DST: i32 = -3;

// eMRemapMode mapping modes (defaults used by init_data).
pub const MREMAP_MODE_VERT_NEAREST: i32 = (1 << 24) | (1 << 4) | (1 << 8);
pub const MREMAP_MODE_EDGE_NEAREST: i32 = (1 << 25) | (1 << 5) | (1 << 8);
pub const MREMAP_MODE_LOOP_NEAREST_POLYNOR: i32 = (1 << 26) | (1 << 7) | (1 << 4) | (1 << 8) | (1 << 11);
pub const MREMAP_MODE_POLY_NEAREST: i32 = (1 << 27) | (1 << 7) | (1 << 8);

// eCDTMixMode.
pub const CDT_MIX_NOMIX: i32 = -1;
pub const CDT_MIX_TRANSFER: i32 = 0;
pub const CDT_MIX_REPLACE_ABOVE_THRESHOLD: i32 = 1;
pub const CDT_MIX_REPLACE_BELOW_THRESHOLD: i32 = 2;
pub const CDT_MIX_MIX: i32 = 16;
pub const CDT_MIX_ADD: i32 = 17;
pub const CDT_MIX_SUB: i32 = 18;
pub const CDT_MIX_MUL: i32 = 19;

// DataTransferModifierFlag.
pub const MOD_DATATRANSFER_OBSRC_TRANSFORM: u32 = 1 << 0;
pub const MOD_DATATRANSFER_MAP_MAXDIST: u32 = 1 << 1;
pub const MOD_DATATRANSFER_INVERT_VGROUP: u32 = 1 << 2;
pub const MOD_DATATRANSFER_USE_VERT: u32 = 1 << 28;
pub const MOD_DATATRANSFER_USE_EDGE: u32 = 1 << 29;
pub const MOD_DATATRANSFER_USE_LOOP: u32 = 1 << 30;
pub const MOD_DATATRANSFER_USE_POLY: u32 = 1u32 << 31;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Mesh, Other }

#[derive(Clone, Debug)]
pub struct DataTransferModifierData {
    pub ob_source: Option<ObjectType>,
    pub data_types: i32,
    pub vmap_mode: i32,
    pub emap_mode: i32,
    pub lmap_mode: i32,
    pub pmap_mode: i32,
    pub map_max_distance: f32,
    pub map_ray_radius: f32,
    pub islands_precision: f32,
    pub layers_select_src: [i32; DT_MULTILAYER_INDEX_MAX],
    pub layers_select_dst: [i32; DT_MULTILAYER_INDEX_MAX],
    pub mix_mode: i32,
    pub mix_factor: f32,
    pub defgrp_name: String,
    pub flags: u32,
}

impl Default for DataTransferModifierData {
    fn default() -> Self {
        // init_data values (mix_factor 1.0 here, overriding the DNA 0.0).
        Self {
            ob_source: None,
            data_types: 0,
            vmap_mode: MREMAP_MODE_VERT_NEAREST,
            emap_mode: MREMAP_MODE_EDGE_NEAREST,
            lmap_mode: MREMAP_MODE_LOOP_NEAREST_POLYNOR,
            pmap_mode: MREMAP_MODE_POLY_NEAREST,
            map_max_distance: 1.0,
            map_ray_radius: 0.0,
            islands_precision: 0.0,
            layers_select_src: [DT_LAYERS_ALL_SRC; DT_MULTILAYER_INDEX_MAX],
            layers_select_dst: [DT_LAYERS_NAME_DST; DT_MULTILAYER_INDEX_MAX],
            mix_mode: CDT_MIX_TRANSFER,
            mix_factor: 1.0,
            defgrp_name: String::new(),
            flags: MOD_DATATRANSFER_OBSRC_TRANSFORM,
        }
    }
}

pub fn init_data() -> DataTransferModifierData { DataTransferModifierData::default() }

pub fn is_disabled(d: &DataTransferModifierData) -> bool {
    d.ob_source != Some(ObjectType::Mesh)
}

pub fn max_distance(d: &DataTransferModifierData) -> f32 {
    if d.flags & MOD_DATATRANSFER_MAP_MAXDIST != 0 {
        d.map_max_distance
    } else {
        f32::MAX
    }
}

/// Mix one scalar attribute value per mix mode. Threshold modes compare
/// the destination value against mix_factor; factor modes blend by it.
pub fn mix_value(mode: i32, factor: f32, dst: f32, src: f32) -> f32 {
    match mode {
        CDT_MIX_TRANSFER => src,
        CDT_MIX_REPLACE_ABOVE_THRESHOLD => if dst > factor { src } else { dst },
        CDT_MIX_REPLACE_BELOW_THRESHOLD => if dst < factor { src } else { dst },
        CDT_MIX_MIX => dst + (src - dst) * factor,
        CDT_MIX_ADD => dst + src * factor,
        CDT_MIX_SUB => dst - src * factor,
        CDT_MIX_MUL => dst * (1.0 - factor + src * factor),
        _ => dst,
    }
}

fn nearest_vert(src: &Mesh, p: Vec3, max_dist: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, sp) in src.positions.iter().enumerate() {
        let dist = vdist(p, *sp);
        if dist <= max_dist && best.map(|(_, bd)| dist < bd).unwrap_or(true) {
            best = Some((i, dist));
        }
    }
    best.map(|(i, _)| i)
}

fn nearest_face(src: &Mesh, p: Vec3, max_dist: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, f) in src.faces.iter().enumerate() {
        let dist = vdist(p, src.face_center(f));
        if dist <= max_dist && best.map(|(_, bd)| dist < bd).unwrap_or(true) {
            best = Some((i, dist));
        }
    }
    best.map(|(i, _)| i)
}

/// Data transfer over stand-in meshes: nearest-vertex transfer of deform
/// weights, nearest-face transfer of material index, and corner UV /
/// normal transfer from the nearest source corner. Source positions are
/// optionally transformed into destination space first. Vertex-group
/// masking scales the mix factor per destination vertex.
pub fn modify_mesh(
    d: &DataTransferModifierData,
    dst: &Mesh,
    src: &Mesh,
    src_transform: Option<&Mat4>,
) -> Mesh {
    let mut out = dst.clone();
    if is_disabled(d) || src.positions.is_empty() {
        return out;
    }
    let mut src_local = src.clone();
    if d.flags & MOD_DATATRANSFER_OBSRC_TRANSFORM != 0 {
        if let Some(m) = src_transform {
            src_local.positions = src.positions.iter().map(|p| mat_point(m, *p)).collect();
        }
    }
    let max_dist = max_distance(d);
    let group = dst.group_index(&d.defgrp_name);
    let invert = d.flags & MOD_DATATRANSFER_INVERT_VGROUP != 0;
    let factor_for = |v: usize| {
        let mut w = dst.weight(v, group);
        if invert && group.is_some() {
            w = 1.0 - w;
        }
        d.mix_factor * w
    };
    if d.data_types & DT_TYPE_MDEFORMVERT != 0 {
        // Ensure destination groups exist (name-matched layers).
        for name in &src.vertex_group_names {
            if !out.vertex_group_names.contains(name) {
                out.vertex_group_names.push(name.clone());
            }
        }
        for v in 0..dst.positions.len() {
            if let Some(sv) = nearest_vert(&src_local, dst.positions[v], max_dist) {
                let factor = factor_for(v);
                let mut new_deform: Vec<(u32, f32)> = Vec::new();
                for (gi, name) in out.vertex_group_names.iter().enumerate() {
                    let dst_w = dst.weight(v, Some(gi as u32));
                    let src_w = src.weight(sv, src.group_index(name));
                    let mixed = mix_value(d.mix_mode, factor, dst_w, src_w);
                    if mixed != 0.0 {
                        new_deform.push((gi as u32, mixed));
                    }
                }
                if v < out.deform.len() {
                    out.deform[v] = new_deform;
                }
            }
        }
    }
    if d.data_types & DT_TYPE_POLY_ALL != 0 || d.data_types & DT_TYPE_SHARP_FACE != 0 {
        for (fi, f) in dst.faces.iter().enumerate() {
            if let Some(sf) = nearest_face(&src_local, dst.face_center(f), max_dist) {
                if fi < out.face_materials.len() {
                    out.face_materials[fi] =
                        src.face_materials.get(sf).copied().unwrap_or(0);
                }
            }
        }
    }
    if d.data_types & (DT_TYPE_UV | DT_TYPE_LNOR) != 0 {
        // Corner data from the nearest source vertex's first corner.
        let mut corner_of_vert: Vec<Option<usize>> = vec![None; src.positions.len()];
        let mut corner_index = 0usize;
        for f in &src.faces {
            for &v in f {
                if corner_of_vert[v].is_none() {
                    corner_of_vert[v] = Some(corner_index);
                }
                corner_index += 1;
            }
        }
        let mut dst_corner = 0usize;
        for f in &dst.faces {
            for &v in f {
                if let Some(sv) = nearest_vert(&src_local, dst.positions[v], max_dist) {
                    if let Some(sc) = corner_of_vert[sv] {
                        if d.data_types & DT_TYPE_UV != 0 {
                            if let Some(uv) = src.corner_uvs.get(sc) {
                                if dst_corner < out.corner_uvs.len() {
                                    out.corner_uvs[dst_corner] = *uv;
                                }
                            }
                        }
                        if d.data_types & DT_TYPE_LNOR != 0 {
                            if let Some(n) = src.corner_normals.get(sc) {
                                if dst_corner < out.corner_normals.len() {
                                    out.corner_normals[dst_corner] = *n;
                                }
                            }
                        }
                    }
                }
                dst_corner += 1;
            }
        }
    }
    out
}

pub fn panel_plan() -> Vec<PanelPlan> {
    vec![panel_kids("data_transfer", "Data Transfer", &[
        "object", "use_object_transform", "mix_mode", "mix_factor",
        "vertex_group", "invert_vertex_group",
    ], vec![
        panel_kids("vertex", "Vertex Data", &["use_vert_data", "data_types_verts", "vert_mapping"], vec![
            panel("vertex_vgroup", "Vertex Groups", &["layers_vgroup_select_src", "layers_vgroup_select_dst"]),
            panel("vert_vcol", "Vertex Colors", &["layers_vcol_vert_select_src", "layers_vcol_vert_select_dst"]),
        ]),
        panel("edge", "Edge Data", &["use_edge_data", "data_types_edges", "edge_mapping"]),
        panel_kids("face_corner", "Face Corner Data", &["use_loop_data", "data_types_loops", "loop_mapping"], vec![
            panel("face_corner_vcol", "Vertex Colors", &["layers_vcol_loop_select_src", "layers_vcol_loop_select_dst"]),
            panel("face_corner_uv", "UVs", &["layers_uv_select_src", "layers_uv_select_dst"]),
        ]),
        panel("face", "Face Data", &["use_poly_data", "data_types_polys", "poly_mapping"]),
        panel("advanced", "Advanced", &["use_max_distance", "max_distance", "ray_radius", "islands_precision"]),
    ])]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let d = init_data();
        assert_eq!(d.vmap_mode, MREMAP_MODE_VERT_NEAREST);
        assert_eq!(d.emap_mode, MREMAP_MODE_EDGE_NEAREST);
        assert_eq!(d.lmap_mode, MREMAP_MODE_LOOP_NEAREST_POLYNOR);
        assert_eq!(d.pmap_mode, MREMAP_MODE_POLY_NEAREST);
        assert_eq!(d.map_max_distance, 1.0);
        assert_eq!(d.mix_mode, CDT_MIX_TRANSFER);
        assert_eq!(d.mix_factor, 1.0);
        assert_eq!(d.flags, MOD_DATATRANSFER_OBSRC_TRANSFORM);
        assert!(is_disabled(&d));
    }
    #[test]
    fn mix_modes() {
        assert_eq!(mix_value(CDT_MIX_TRANSFER, 0.5, 1.0, 2.0), 2.0);
        assert_eq!(mix_value(CDT_MIX_MIX, 0.5, 0.0, 2.0), 1.0);
        assert_eq!(mix_value(CDT_MIX_ADD, 0.5, 1.0, 2.0), 2.0);
        assert_eq!(mix_value(CDT_MIX_REPLACE_ABOVE_THRESHOLD, 0.5, 1.0, 2.0), 2.0);
        assert_eq!(mix_value(CDT_MIX_REPLACE_BELOW_THRESHOLD, 0.5, 1.0, 2.0), 1.0);
    }
    #[test]
    fn transfers_weights_and_material() {
        let src = Mesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2]],
            face_materials: vec![3],
            vertex_group_names: vec!["g".into()],
            deform: vec![vec![(0, 0.25)], vec![(0, 0.5)], vec![(0, 1.0)]],
            ..Default::default()
        };
        let dst = Mesh {
            positions: vec![[0.1, 0.0, 0.0], [0.9, 0.0, 0.0], [0.0, 0.9, 0.0]],
            faces: vec![vec![0, 1, 2]],
            face_materials: vec![0],
            deform: vec![vec![], vec![], vec![]],
            ..Default::default()
        };
        let mut d = init_data();
        d.ob_source = Some(ObjectType::Mesh);
        d.data_types = DT_TYPE_MDEFORMVERT | DT_TYPE_SHARP_FACE;
        let out = modify_mesh(&d, &dst, &src, None);
        assert_eq!(out.face_materials[0], 3);
        assert_eq!(out.deform[2], vec![(0, 1.0)]);
    }
}
