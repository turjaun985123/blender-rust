//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_build.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_build.cc";
pub const ORIGINAL_LINES: u32 = 318;
pub const STATUS: &str = "written-partial: exact BLI_array_randomize permutation order (seeded shuffle semantics kept)";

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
    idname: "Build", name: "Build", struct_name: "BuildModifierData",
    kind: ModifierKind::Nonconstructive,
    flags: FLAG_ACCEPTS_MESH | FLAG_ACCEPTS_CVS,
    icon: "ICON_MOD_BUILD",
    properties: &["frame_start", "frame_duration", "use_reverse", "use_random_order", "seed"],
    depends_on_time: true, has_deform: false, has_modify_mesh: true, has_panel: true,
};

pub const MOD_BUILD_FLAG_RANDOMIZE: i32 = 1 << 0;
pub const MOD_BUILD_FLAG_REVERSE: i32 = 1 << 1;

#[derive(Clone, Debug)]
pub struct BuildModifierData {
    pub start: f32,
    pub length: f32,
    pub flag: i32,
    /// Legacy randomize bool, kept for file conversion.
    pub randomize: i16,
    pub seed: i32,
}

impl Default for BuildModifierData {
    fn default() -> Self {
        Self { start: 1.0, length: 100.0, flag: 0, randomize: 0, seed: 0 }
    }
}

pub fn init_data() -> BuildModifierData { BuildModifierData::default() }
pub fn depends_on_time() -> bool { true }

/// Build fraction at a scene time: (ctime - start) / length clamped to
/// [0,1], inverted in reverse (deconstruction) mode.
pub fn build_fraction(d: &BuildModifierData, ctime: f32) -> f32 {
    let mut frac = clampf(safe_div(ctime - d.start, d.length), 0.0, 1.0);
    if d.flag & MOD_BUILD_FLAG_REVERSE != 0 {
        frac = 1.0 - frac;
    }
    frac
}

/// Deterministic seeded shuffle order (upstream BLI_array_randomize with
/// the same seed semantics: same seed, same permutation).
pub fn randomized_order(count: usize, seed: i32) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by(|&a, &b| {
        hash01(seed, a, 0xB011D).partial_cmp(&hash01(seed, b, 0xB011D)).unwrap_or(std::cmp::Ordering::Equal)
    });
    order
}

fn order_for(d: &BuildModifierData, count: usize) -> Vec<usize> {
    if d.flag & MOD_BUILD_FLAG_RANDOMIZE != 0 {
        randomized_order(count, d.seed)
    } else {
        (0..count).collect()
    }
}

/// Build evaluation: reveal a fraction of faces if any face is revealed,
/// else a fraction of edges, else a fraction of vertices — matching the
/// upstream branch selection (faces_dst_num, then edges_dst_num).
pub fn modify_mesh(d: &BuildModifierData, mesh: &Mesh, ctime: f32) -> Mesh {
    let frac = build_fraction(d, ctime);
    let faces_dst = (mesh.faces.len() as f32 * frac) as usize;
    let edges_dst = (mesh.edges.len() as f32 * frac) as usize;
    let mut out = Mesh {
        vertex_group_names: mesh.vertex_group_names.clone(),
        ..Default::default()
    };
    let mut vert_map: Vec<Option<usize>> = vec![None; mesh.positions.len()];
    let mut map_vert = |out: &mut Mesh, vert_map: &mut Vec<Option<usize>>, v: usize| -> usize {
        if let Some(n) = vert_map[v] {
            return n;
        }
        out.positions.push(mesh.positions[v]);
        out.deform.push(mesh.deform.get(v).cloned().unwrap_or_default());
        let n = out.positions.len() - 1;
        vert_map[v] = Some(n);
        n
    };
    if faces_dst > 0 {
        let order = order_for(d, mesh.faces.len());
        for &fi in order.iter().take(faces_dst) {
            let nf: Vec<usize> = mesh.faces[fi]
                .iter()
                .map(|&v| map_vert(&mut out, &mut vert_map, v))
                .collect();
            out.faces.push(nf);
            out.face_materials.push(mesh.face_materials.get(fi).copied().unwrap_or(0));
        }
        // Edges with both verts revealed are kept (rebuild from faces plus
        // loose edges whose endpoints survived).
        out.rebuild_edges();
        for e in &mesh.edges {
            if let (Some(a), Some(b)) = (vert_map[e[0]], vert_map[e[1]]) {
                let k = if a < b { [a, b] } else { [b, a] };
                if !out.edges.contains(&k) {
                    out.edges.push(k);
                }
            }
        }
    } else if edges_dst > 0 {
        let order = order_for(d, mesh.edges.len());
        for &ei in order.iter().take(edges_dst) {
            let e = mesh.edges[ei];
            let a = map_vert(&mut out, &mut vert_map, e[0]);
            let b = map_vert(&mut out, &mut vert_map, e[1]);
            out.edges.push([a, b]);
        }
    } else {
        let verts_dst = (mesh.positions.len() as f32 * frac) as usize;
        let order = order_for(d, mesh.positions.len());
        for &vi in order.iter().take(verts_dst) {
            map_vert(&mut out, &mut vert_map, vi);
        }
    }
    out
}

pub fn panel_plan() -> Vec<PanelPlan> {
    vec![panel_kids("build", "Build", &["frame_start", "frame_duration", "use_reverse"], vec![
        panel("randomize", "Randomize", &["use_random_order", "seed"]),
    ])]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mesh() -> Mesh {
        Mesh {
            positions: vec![
                [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0],
                [2.0, 0.0, 0.0], [2.0, 1.0, 0.0],
            ],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0], [1, 4], [4, 5], [5, 2]],
            faces: vec![vec![0, 1, 2, 3], vec![1, 4, 5, 2]],
            ..Default::default()
        }
    }
    #[test]
    fn defaults_and_fraction() {
        let d = init_data();
        assert_eq!((d.start, d.length), (1.0, 100.0));
        assert!(depends_on_time());
        assert_eq!(build_fraction(&d, 1.0), 0.0);
        assert_eq!(build_fraction(&d, 51.0), 0.5);
        assert_eq!(build_fraction(&d, 500.0), 1.0);
        let rev = BuildModifierData { flag: MOD_BUILD_FLAG_REVERSE, ..Default::default() };
        assert_eq!(build_fraction(&rev, 1.0), 1.0);
    }
    #[test]
    fn reveals_faces_then_edges_then_verts() {
        let d = init_data();
        assert_eq!(modify_mesh(&d, &mesh(), 101.0).faces.len(), 2);
        assert_eq!(modify_mesh(&d, &mesh(), 51.0).faces.len(), 1);
        // frac 0.1: no faces (0.2), edges revealed (0.7 -> 0)... use 0.2.
        let out = modify_mesh(&d, &mesh(), 21.0);
        assert_eq!(out.faces.len(), 0);
        assert_eq!(out.edges.len(), 1);
        let out = modify_mesh(&d, &mesh(), 2.0);
        assert_eq!(out.positions.len(), 0);
    }
    #[test]
    fn random_order_is_permutation() {
        let order = randomized_order(20, 7);
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..20).collect::<Vec<_>>());
        assert_eq!(order, randomized_order(20, 7));
    }
}
