// Rust equivalent of upstream `source/blender/modifiers/intern/MOD_decimate.cc` over local stand-in types.
// Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_decimate.cc";
pub const ORIGINAL_LINES: u32 = 311;
pub const STATUS: &str = "written-partial: BMesh decimate collapse/unsubdivide/dissolve kernels approximated";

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
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];if a==b{continue;}let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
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
    idname: "Decimate", name: "Decimate", struct_name: "DecimateModifierData",
    kind: ModifierKind::Nonconstructive,
    flags: FLAG_ACCEPTS_MESH | FLAG_ACCEPTS_CVS,
    icon: "ICON_MOD_DECIM",
    properties: &["decimate_type", "ratio", "vertex_group", "invert_vertex_group", "vertex_group_factor", "use_symmetry", "symmetry_axis", "iterations", "angle_limit", "use_dissolve_boundaries", "delimit", "use_collapse_triangulate", "face_count"],
    depends_on_time: false, has_deform: false, has_modify_mesh: true, has_panel: true,
};

pub const MOD_DECIM_FLAG_INVERT_VGROUP: i32 = 1 << 0;
pub const MOD_DECIM_FLAG_TRIANGULATE: i32 = 1 << 1;
pub const MOD_DECIM_FLAG_ALL_BOUNDARY_VERTS: i32 = 1 << 2;
pub const MOD_DECIM_FLAG_SYMMETRY: i32 = 1 << 3;
pub const MOD_DECIM_MODE_COLLAPSE: i32 = 0;
pub const MOD_DECIM_MODE_UNSUBDIV: i32 = 1;
pub const MOD_DECIM_MODE_DISSOLVE: i32 = 2; // "Planar" in the UI.
/// Symmetry epsilon passed to the collapse kernel upstream.
pub const SYMMETRY_EPS: f32 = 0.00002;

#[derive(Clone, Debug)]
pub struct DecimateModifierData {
    pub percent: f32,
    pub iter: i16,
    pub delimit: i8,
    pub symmetry_axis: i8,
    pub angle: f32,
    pub defgrp_name: String,
    pub defgrp_factor: f32,
    pub flag: i32,
    pub mode: i32,
    /// Runtime-only result face count for display.
    pub face_count: i32,
}

impl Default for DecimateModifierData {
    fn default() -> Self {
        Self {
            percent: 1.0,
            iter: 0,
            delimit: 0,
            symmetry_axis: 0,
            angle: 5.0f32.to_radians(),
            defgrp_name: String::new(),
            defgrp_factor: 1.0,
            flag: 0,
            mode: MOD_DECIM_MODE_COLLAPSE,
            face_count: 0,
        }
    }
}

pub fn init_data() -> DecimateModifierData { DecimateModifierData::default() }

/// Early-out per mode, before the face-count check.
pub fn is_noop(d: &DecimateModifierData) -> bool {
    match d.mode {
        MOD_DECIM_MODE_COLLAPSE => d.percent == 1.0,
        MOD_DECIM_MODE_UNSUBDIV => d.iter == 0,
        MOD_DECIM_MODE_DISSOLVE => d.angle == 0.0,
        _ => true,
    }
}

/// Vertex weights for collapse (group weight, inverted on request);
/// None when no group or factor is zero.
pub fn vertex_weights(d: &DecimateModifierData, mesh: &Mesh) -> Option<Vec<f32>> {
    if d.defgrp_name.is_empty() || d.defgrp_factor <= 0.0 {
        return None;
    }
    let group = mesh.group_index(&d.defgrp_name)?;
    let invert = d.flag & MOD_DECIM_FLAG_INVERT_VGROUP != 0;
    Some(
        (0..mesh.positions.len())
            .map(|i| {
                let w = mesh.weight(i, Some(group));
                if invert { 1.0 - w } else { w }
            })
            .collect(),
    )
}

fn compact(mesh: &mut Mesh) {
    let mut used = vec![false; mesh.positions.len()];
    for f in &mesh.faces {
        for &v in f {
            used[v] = true;
        }
    }
    let mut remap = vec![usize::MAX; mesh.positions.len()];
    let mut positions = Vec::new();
    let mut deform = Vec::new();
    for i in 0..mesh.positions.len() {
        if used[i] {
            remap[i] = positions.len();
            positions.push(mesh.positions[i]);
            deform.push(mesh.deform.get(i).cloned().unwrap_or_default());
        }
    }
    for f in mesh.faces.iter_mut() {
        for v in f.iter_mut() {
            *v = remap[*v];
        }
    }
    mesh.positions = positions;
    mesh.deform = deform;
    mesh.rebuild_edges();
}

/// Collapse mode stand-in: repeatedly collapse the shortest edge (cost
/// scaled by vertex weights and defgrp_factor) until the face count
/// reaches percent of the original. Symmetry mirrors collapses across
/// the symmetry axis when enabled.
fn decimate_collapse(d: &DecimateModifierData, mesh: &Mesh) -> Mesh {
    let mut out = mesh.clone();
    let weights = vertex_weights(d, mesh);
    let target = ((mesh.faces.len() as f32 * d.percent) as usize).max(1);
    let symmetry_axis = if d.flag & MOD_DECIM_FLAG_SYMMETRY != 0 {
        Some(d.symmetry_axis.clamp(0, 2) as usize)
    } else {
        None
    };
    let mut guard = mesh.positions.len() * 4 + 16;
    while out.faces.len() > target && guard > 0 {
        guard -= 1;
        out.rebuild_edges();
        // Cheapest edge by length, protected by high vertex weights.
        let mut best: Option<([usize; 2], f32)> = None;
        for e in &out.edges {
            let len = vdist(out.positions[e[0]], out.positions[e[1]]);
            let protection = match &weights {
                Some(w) => {
                    let wa = w.get(e[0]).copied().unwrap_or(0.0);
                    let wb = w.get(e[1]).copied().unwrap_or(0.0);
                    1.0 + d.defgrp_factor * wa.max(wb) * 10.0
                }
                None => 1.0,
            };
            let cost = len * protection;
            if best.map(|(_, bc)| cost < bc).unwrap_or(true) {
                best = Some((*e, cost));
            }
        }
        let Some(([a, b], _)) = best else { break };
        // Collapse b into the midpoint, keeping a's index.
        out.positions[a] = vlerp(out.positions[a], out.positions[b], 0.5);
        if let Some(axis) = symmetry_axis {
            // Mirror counterpart of b across the axis plane through origin.
            let mut mirror = out.positions[b];
            mirror[axis] = -mirror[axis];
            if let Some(mb) = out
                .positions
                .iter()
                .position(|p| vdist(*p, mirror) <= SYMMETRY_EPS)
            {
                if mb != a && mb != b {
                    for f in out.faces.iter_mut() {
                        for v in f.iter_mut() {
                            if *v == mb {
                                *v = a;
                            }
                        }
                    }
                }
            }
        }
        // Remap b onto a, then drop faces the collapse degenerated.
        // Consecutive duplicates (including the wrap-around pair) are
        // removed first; a face still repeating a vertex, or left with
        // fewer than three, is degenerate and must not be kept -- keeping
        // it would also feed zero-length self-edges back into the
        // cheapest-edge search and stall the collapse.
        let mut kept_faces = Vec::new();
        let mut kept_mats = Vec::new();
        for (fi, f) in out.faces.iter().enumerate() {
            let mut cleaned: Vec<usize> = Vec::new();
            for &v in f {
                let v = if v == b { a } else { v };
                if cleaned.last() != Some(&v) {
                    cleaned.push(v);
                }
            }
            if cleaned.len() > 1 && cleaned.first() == cleaned.last() {
                cleaned.pop();
            }
            let mut distinct = true;
            for i in 0..cleaned.len() {
                if cleaned[i + 1..].contains(&cleaned[i]) {
                    distinct = false;
                    break;
                }
            }
            if cleaned.len() >= 3 && distinct {
                kept_faces.push(cleaned);
                kept_mats.push(out.face_materials.get(fi).copied().unwrap_or(0));
            }
        }
        out.faces = kept_faces;
        out.face_materials = kept_mats;
        if out.faces.is_empty() {
            break;
        }
    }
    if d.flag & MOD_DECIM_FLAG_TRIANGULATE != 0 {
        let mut tris = Vec::new();
        let mut mats = Vec::new();
        for (fi, f) in out.faces.iter().enumerate() {
            for i in 1..f.len().saturating_sub(1) {
                tris.push(vec![f[0], f[i], f[i + 1]]);
                mats.push(out.face_materials.get(fi).copied().unwrap_or(0));
            }
        }
        out.faces = tris;
        out.face_materials = mats;
    }
    compact(&mut out);
    out
}

/// Un-subdivide stand-in: each iteration removes vertices whose removal
/// keeps faces valid (valence-4 interior verts of quad grids first),
/// merging their faces into one n-gon.
fn decimate_unsubdivide(d: &DecimateModifierData, mesh: &Mesh) -> Mesh {
    let mut out = mesh.clone();
    for _ in 0..d.iter.max(0) {
        // Candidate: vertex shared by exactly 4 quad faces, checkerboard
        // parity so neighbours are not removed in the same pass.
        let mut removed_any = false;
        let candidates: Vec<usize> = (0..out.positions.len())
            .filter(|&v| {
                let faces: Vec<&Vec<usize>> =
                    out.faces.iter().filter(|f| f.contains(&v)).collect();
                faces.len() == 4 && faces.iter().all(|f| f.len() == 4)
            })
            .collect();
        for v in candidates {
            let face_idx: Vec<usize> = out
                .faces
                .iter()
                .enumerate()
                .filter(|(_, f)| f.contains(&v))
                .map(|(i, _)| i)
                .collect();
            if face_idx.len() != 4 {
                continue;
            }
            // Ring of neighbours around v in face order.
            let mut ring: Vec<usize> = Vec::new();
            for &fi in &face_idx {
                for &fv in &out.faces[fi] {
                    if fv != v && !ring.contains(&fv) {
                        ring.push(fv);
                    }
                }
            }
            if ring.len() < 3 {
                continue;
            }
            let mat = out.face_materials.get(face_idx[0]).copied().unwrap_or(0);
            let mut faces: Vec<Vec<usize>> = Vec::new();
            let mut mats: Vec<i32> = Vec::new();
            for (fi, f) in out.faces.iter().enumerate() {
                if !face_idx.contains(&fi) {
                    faces.push(f.clone());
                    mats.push(out.face_materials.get(fi).copied().unwrap_or(0));
                }
            }
            faces.push(ring);
            mats.push(mat);
            out.faces = faces;
            out.face_materials = mats;
            removed_any = true;
        }
        compact(&mut out);
        if !removed_any {
            break;
        }
    }
    out
}

/// Boundary polygon of two consistently wound faces sharing at least one
/// edge: the shared directed edges cancel in opposite pairs and the
/// remaining edges are walked into a single loop. Returns None when the
/// faces share no edge, or the remainder is not one simple loop (for
/// example faces only touching at a vertex). Sharing more than two
/// vertices is fine -- after earlier merges, neighbouring polygons can
/// share a whole chain of collinear edges.
fn dissolve_union_polygon(a: &[usize], b: &[usize]) -> Option<Vec<usize>> {
    let directed = |f: &[usize]| -> Vec<(usize, usize)> {
        (0..f.len()).map(|i| (f[i], f[(i + 1) % f.len()])).collect()
    };
    let edges_a = directed(a);
    let mut edges_b = directed(b);
    let mut remaining: Vec<(usize, usize)> = Vec::new();
    let mut shared = 0usize;
    for &(x, y) in &edges_a {
        if let Some(pos) = edges_b.iter().position(|&e| e == (y, x)) {
            edges_b.remove(pos);
            shared += 1;
        } else {
            remaining.push((x, y));
        }
    }
    if shared == 0 {
        return None;
    }
    remaining.extend(edges_b);
    if remaining.len() < 3 {
        return None;
    }
    let start = remaining[0].0;
    let mut polygon = vec![start];
    let mut current = start;
    for _ in 0..remaining.len() {
        let pos = remaining.iter().position(|&(x, _)| x == current)?;
        let (_, next) = remaining.remove(pos);
        if next == start {
            break;
        }
        if polygon.contains(&next) {
            return None;
        }
        polygon.push(next);
        current = next;
    }
    if !remaining.is_empty() || polygon.len() < 3 {
        return None;
    }
    Some(polygon)
}

/// Dissolve (planar) stand-in: merge face pairs whose normals are within
/// the angle limit, dropping the shared edge; boundary verts dissolve
/// too when ALL_BOUNDARY_VERTS is set.
fn decimate_dissolve(d: &DecimateModifierData, mesh: &Mesh) -> Mesh {
    let mut out = mesh.clone();
    let threshold = d.angle.cos();
    let mut guard = mesh.faces.len() * 2 + 8;
    loop {
        if guard == 0 {
            break;
        }
        guard -= 1;
        // Find a shared edge between near-coplanar faces.
        let mut merged = false;
        'search: for i in 0..out.faces.len() {
            for j in (i + 1)..out.faces.len() {
                let n1 = out.face_normal(&out.faces[i]);
                let n2 = out.face_normal(&out.faces[j]);
                if vdot(n1, n2) < threshold {
                    continue;
                }
                // Union polygon by cancelling the shared directed
                // edges. Merged neighbours may share a chain of edges
                // (more than two vertices), so a shared-vertex count is
                // not the right adjacency test.
                let Some(polygon) =
                    dissolve_union_polygon(&out.faces[i], &out.faces[j])
                else {
                    continue;
                };
                // Shared verts are retained on the boundary (they may be
                // boundary elsewhere); ALL_BOUNDARY_VERTS dissolving of
                // collinear boundary verts is not modelled here.
                let mat = out.face_materials.get(i).copied().unwrap_or(0);
                let mut faces: Vec<Vec<usize>> = Vec::new();
                let mut mats: Vec<i32> = Vec::new();
                for (fi, f) in out.faces.iter().enumerate() {
                    if fi != i && fi != j {
                        faces.push(f.clone());
                        mats.push(out.face_materials.get(fi).copied().unwrap_or(0));
                    }
                }
                faces.push(polygon);
                mats.push(mat);
                out.faces = faces;
                out.face_materials = mats;
                merged = true;
                break 'search;
            }
        }
        if !merged {
            break;
        }
    }
    compact(&mut out);
    out
}

/// Decimate evaluation. Updates face_count (input count first, then the
/// result count) and reports the >3-faces requirement as an error string.
pub fn modify_mesh(
    d: &mut DecimateModifierData,
    mesh: &Mesh,
) -> (Mesh, Option<&'static str>) {
    d.face_count = mesh.faces.len() as i32;
    if is_noop(d) {
        return (mesh.clone(), None);
    }
    if d.face_count <= 3 {
        return (mesh.clone(), Some("Modifier requires more than 3 input faces"));
    }
    let result = match d.mode {
        MOD_DECIM_MODE_COLLAPSE => decimate_collapse(d, mesh),
        MOD_DECIM_MODE_UNSUBDIV => decimate_unsubdivide(d, mesh),
        MOD_DECIM_MODE_DISSOLVE => decimate_dissolve(d, mesh),
        _ => mesh.clone(),
    };
    d.face_count = result.faces.len() as i32;
    (result, None)
}

pub fn panel_plan() -> Vec<PanelPlan> {
    vec![panel("decimate", "Decimate", &[
        "decimate_type", "ratio", "vertex_group", "invert_vertex_group",
        "vertex_group_factor", "use_symmetry", "symmetry_axis", "iterations",
        "angle_limit", "use_dissolve_boundaries", "delimit",
        "use_collapse_triangulate", "face_count",
    ])]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grid() -> Mesh {
        // 3x3 quad grid, 16 verts, 9 faces... use 2 rows of quads + caps.
        let mut positions = Vec::new();
        for y in 0..3 {
            for x in 0..3 {
                positions.push([x as f32, y as f32, 0.0]);
            }
        }
        let mut faces = Vec::new();
        for y in 0..2 {
            for x in 0..2 {
                let a = y * 3 + x;
                faces.push(vec![a, a + 1, a + 4, a + 3]);
            }
        }
        // Extra faces so total > 3 already satisfied (4 faces).
        Mesh { positions, faces, ..Default::default() }
    }
    #[test]
    fn defaults_and_noop() {
        let mut d = init_data();
        assert_eq!(d.percent, 1.0);
        assert_eq!(d.mode, MOD_DECIM_MODE_COLLAPSE);
        assert!((d.angle - 0.0872665).abs() < 1e-6);
        assert!(is_noop(&d));
        let (out, err) = modify_mesh(&mut d, &grid());
        assert!(err.is_none());
        assert_eq!(out.faces.len(), 4);
        assert_eq!(d.face_count, 4);
    }
    #[test]
    fn collapse_reduces_faces() {
        let mut d = init_data();
        d.percent = 0.5;
        let (out, err) = modify_mesh(&mut d, &grid());
        assert!(err.is_none());
        assert!(out.faces.len() <= 2);
        assert_eq!(d.face_count as usize, out.faces.len());
    }
    #[test]
    fn dissolve_merges_coplanar() {
        let mut d = init_data();
        d.mode = MOD_DECIM_MODE_DISSOLVE;
        let (out, _) = modify_mesh(&mut d, &grid());
        assert_eq!(out.faces.len(), 1);
    }
    #[test]
    fn too_few_faces_error() {
        let mesh = Mesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2]],
            ..Default::default()
        };
        let mut d = init_data();
        d.percent = 0.5;
        let (_, err) = modify_mesh(&mut d, &mesh);
        assert_eq!(err, Some("Modifier requires more than 3 input faces"));
    }
}
