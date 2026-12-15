// Rust equivalent of upstream `source/blender/modifiers/intern/MOD_boolean.cc` over local stand-in types.
// Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_boolean.cc";
pub const ORIGINAL_LINES: u32 = 730;
pub const STATUS: &str = "written-partial: exact/manifold/float solvers approximated by centroid inside classification without intersection splitting";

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
    idname: "Boolean", name: "Boolean", struct_name: "BooleanModifierData",
    kind: ModifierKind::Nonconstructive,
    flags: FLAG_ACCEPTS_MESH | FLAG_SUPPORTS_EDITMODE,
    icon: "ICON_MOD_BOOLEAN",
    properties: &["operation", "operand_type", "object", "collection", "solver", "material_mode", "double_threshold", "use_self", "use_hole_tolerant", "debug_options"],
    depends_on_time: false, has_deform: false, has_modify_mesh: true, has_panel: true,
};

pub const OP_INTERSECT: i32 = 0;
pub const OP_UNION: i32 = 1;
pub const OP_DIFFERENCE: i32 = 2;
pub const SOLVER_FLOAT: i32 = 0;
pub const SOLVER_EXACT: i32 = 1; // eBooleanModifierSolver_Mesh_Arr
pub const SOLVER_MANIFOLD: i32 = 2;
pub const MATERIAL_MODE_INDEX: i32 = 0;
pub const MATERIAL_MODE_TRANSFER: i32 = 1;
pub const FLAG_SELF: i32 = 1 << 0;
pub const FLAG_OBJECT: i32 = 1 << 1;
pub const FLAG_COLLECTION: i32 = 1 << 2;
pub const FLAG_HOLE_TOLERANT: i32 = 1 << 3;
// Debug flags (bm_flag, only used with G_DEBUG).
pub const BM_FLAG_SEPARATE: i32 = 1 << 0;
pub const BM_FLAG_NO_DISSOLVE: i32 = 1 << 1;
pub const BM_FLAG_NO_CONNECT_REGIONS: i32 = 1 << 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Mesh, Other }

#[derive(Clone, Debug)]
pub struct BooleanModifierData {
    pub object: Option<ObjectType>,
    pub collection: Option<Vec<ObjectType>>,
    pub double_threshold: f32,
    pub operation: i32,
    pub solver: i32,
    pub material_mode: i32,
    pub flag: i32,
    pub bm_flag: i32,
}

impl Default for BooleanModifierData {
    fn default() -> Self {
        Self {
            object: None,
            collection: None,
            double_threshold: 1e-6,
            operation: OP_DIFFERENCE,
            solver: SOLVER_EXACT,
            material_mode: MATERIAL_MODE_INDEX,
            flag: FLAG_OBJECT,
            bm_flag: 0,
        }
    }
}

pub fn init_data() -> BooleanModifierData { BooleanModifierData::default() }

pub fn is_disabled(d: &BooleanModifierData) -> bool {
    if d.flag & FLAG_OBJECT != 0 {
        return d.object != Some(ObjectType::Mesh);
    }
    if d.flag & FLAG_COLLECTION != 0 {
        // The Exact solver tolerates an empty collection.
        return d.collection.is_none() && d.solver != SOLVER_EXACT;
    }
    false
}

/// Validation errors upstream reports via BKE_modifier_set_error.
pub fn validation_error(d: &BooleanModifierData, has_gmp: bool) -> Option<&'static str> {
    let use_exact = d.solver == SOLVER_EXACT;
    let use_manifold = d.solver == SOLVER_MANIFOLD;
    if use_exact && !has_gmp {
        return Some("Compiled without GMP, using \"float\" solver");
    }
    if d.flag & FLAG_COLLECTION != 0 {
        if d.operation == OP_INTERSECT && !(use_exact || use_manifold) {
            return Some("Cannot execute, intersect only available using exact solver");
        }
        if let Some(col) = &d.collection {
            if !use_exact && col.is_empty() {
                return Some("Cannot execute, non-exact solver and empty collection");
            }
            if col.iter().any(|t| *t != ObjectType::Mesh) {
                return Some("Cannot execute, the selected collection contains non mesh objects");
            }
        }
    }
    None
}

/// Material remap by slot index: operand slot i maps to the slot holding
/// the same material in the destination, or itself when absent.
pub fn material_remap_index_based(
    dest_materials: &[Option<&str>],
    src_materials: &[Option<&str>],
) -> Vec<i32> {
    let n = if src_materials.is_empty() { 1 } else { src_materials.len() };
    (0..n)
        .map(|i| {
            let mat = src_materials.get(i).copied().flatten();
            match mat.and_then(|m| dest_materials.iter().position(|d| *d == Some(m))) {
                Some(idx) => idx as i32,
                None => i as i32,
            }
        })
        .collect()
}

/// Material remap by transfer: materials are appended to the result list
/// when not already present; empty slots map to -1.
pub fn material_remap_transfer(
    src_materials: &[Option<&str>],
    result_materials: &mut Vec<Option<String>>,
) -> Vec<i32> {
    src_materials
        .iter()
        .map(|mat| match mat {
            None => -1,
            Some(m) => match result_materials.iter().position(|r| r.as_deref() == Some(m)) {
                Some(idx) => idx as i32,
                None => {
                    result_materials.push(Some(m.to_string()));
                    (result_materials.len() - 1) as i32
                }
            },
        })
        .collect()
}

/// Point-in-closed-mesh test by ray casting (stand-in for the
/// exact/manifold/float solvers' inside classification). A ray that hits
/// a triangle edge or vertex exactly (for example the +X ray from a cube
/// centre, which meets the far face on its fan diagonal and would be
/// counted twice) is ambiguous, so that direction is discarded and the
/// next candidate direction is tried instead of miscounting crossings.
pub fn point_inside(mesh: &Mesh, p: Vec3) -> bool {
    // Deterministic, mutually non-parallel directions; the first one is
    // the plain +X ray used whenever it is unambiguous.
    const DIRECTIONS: [Vec3; 4] = [
        [1.0, 0.0, 0.0],
        [1.0, 0.37139067, 0.19328471],
        [0.21374659, 1.0, 0.31752904],
        [0.14926381, 0.28744193, 1.0],
    ];
    for dir in DIRECTIONS {
        let mut crossings = 0usize;
        let mut ambiguous = false;
        'faces: for f in &mesh.faces {
            for i in 1..f.len().saturating_sub(1) {
                let (a, b, c) = (
                    mesh.positions[f[0]],
                    mesh.positions[f[i]],
                    mesh.positions[f[i + 1]],
                );
                match ray_triangle(p, dir, a, b, c) {
                    RayHit::Crossing => crossings += 1,
                    RayHit::Ambiguous => {
                        ambiguous = true;
                        break 'faces;
                    }
                    RayHit::Miss => {}
                }
            }
        }
        if !ambiguous {
            return crossings % 2 == 1;
        }
    }
    // Every candidate ray grazed an edge; treat as outside rather than
    // guessing from a miscounted parity.
    false
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RayHit {
    Miss,
    Crossing,
    /// The ray passes through a triangle edge or vertex, where the
    /// crossing count is not well defined for this direction.
    Ambiguous,
}

fn ray_triangle(orig: Vec3, dir: Vec3, a: Vec3, b: Vec3, c: Vec3) -> RayHit {
    // Barycentric coordinates within this margin of a triangle edge are
    // treated as hitting the edge itself.
    const EDGE_EPS: f32 = 1e-6;
    let e1 = vsub(b, a);
    let e2 = vsub(c, a);
    let h = vcross(dir, e2);
    let det = vdot(e1, h);
    if det.abs() < 1e-12 {
        return RayHit::Miss;
    }
    let inv = 1.0 / det;
    let s = vsub(orig, a);
    let u = inv * vdot(s, h);
    if !(-EDGE_EPS..=1.0 + EDGE_EPS).contains(&u) {
        return RayHit::Miss;
    }
    let q = vcross(s, e1);
    let v = inv * vdot(dir, q);
    if v < -EDGE_EPS || u + v > 1.0 + EDGE_EPS {
        return RayHit::Miss;
    }
    if inv * vdot(e2, q) <= 1e-9 {
        return RayHit::Miss;
    }
    if u <= EDGE_EPS || v <= EDGE_EPS || u + v >= 1.0 - EDGE_EPS {
        return RayHit::Ambiguous;
    }
    RayHit::Crossing
}

fn append_faces(out: &mut Mesh, src: &Mesh, keep: &[bool], flip: bool, mat_remap: &[i32]) {
    let base = out.positions.len();
    out.positions.extend(src.positions.iter().copied());
    for d in &src.deform {
        out.deform.push(d.clone());
    }
    while out.deform.len() < out.positions.len() {
        out.deform.push(Vec::new());
    }
    for (fi, f) in src.faces.iter().enumerate() {
        if !keep.get(fi).copied().unwrap_or(false) {
            continue;
        }
        let mut nf: Vec<usize> = f.iter().map(|v| v + base).collect();
        if flip {
            nf.reverse();
        }
        out.faces.push(nf);
        let mat = src.face_materials.get(fi).copied().unwrap_or(0);
        let mapped = if mat_remap.is_empty() {
            mat
        } else {
            mat_remap.get(mat.max(0) as usize).copied().unwrap_or(mat)
        };
        out.face_materials.push(mapped);
    }
}

/// Boolean evaluation over stand-in meshes. Empty-operand shortcuts match
/// upstream get_quick_mesh; otherwise faces are classified by centroid
/// inside/outside the other solid (no intersection splitting, unlike the
/// exact/manifold/float solvers). Difference flips kept operand faces.
pub fn modify_mesh(
    d: &BooleanModifierData,
    mesh: &Mesh,
    operands: &[Mesh],
    operand_mat_remaps: &[Vec<i32>],
) -> Mesh {
    let mut result = mesh.clone();
    for (oi, operand) in operands.iter().enumerate() {
        let remap: &[i32] = operand_mat_remaps.get(oi).map(|v| v.as_slice()).unwrap_or(&[]);
        if result.faces.is_empty() || operand.faces.is_empty() {
            result = match d.operation {
                OP_UNION => {
                    if result.faces.is_empty() { operand.clone() } else { result }
                }
                OP_INTERSECT => Mesh::default(),
                _ => result, // Difference with empty operand keeps self.
            };
            continue;
        }
        let self_keep: Vec<bool> = result
            .faces
            .iter()
            .map(|f| {
                let inside = point_inside(operand, result.face_center(f));
                match d.operation {
                    OP_INTERSECT => inside,
                    _ => !inside,
                }
            })
            .collect();
        let operand_keep: Vec<bool> = operand
            .faces
            .iter()
            .map(|f| {
                let inside = point_inside(&result, operand.face_center(f));
                match d.operation {
                    OP_UNION => !inside,
                    OP_INTERSECT => inside,
                    _ => inside, // Difference keeps the cutting surface.
                }
            })
            .collect();
        let mut out = Mesh {
            vertex_group_names: result.vertex_group_names.clone(),
            ..Default::default()
        };
        append_faces(&mut out, &result, &self_keep, false, &[]);
        append_faces(&mut out, operand, &operand_keep, d.operation == OP_DIFFERENCE, remap);
        out.rebuild_edges();
        result = out;
    }
    result
}

pub fn panel_plan() -> Vec<PanelPlan> {
    vec![panel_kids("boolean", "Boolean", &["operation", "operand_type", "object", "collection", "solver", "material_mode"], vec![
        panel("solver_options", "Solver Options", &["double_threshold", "use_self", "use_hole_tolerant"]),
    ])]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cube(lo: f32, hi: f32) -> Mesh {
        let p = vec![
            [lo, lo, lo], [hi, lo, lo], [hi, hi, lo], [lo, hi, lo],
            [lo, lo, hi], [hi, lo, hi], [hi, hi, hi], [lo, hi, hi],
        ];
        let f = vec![
            vec![0, 3, 2, 1], vec![4, 5, 6, 7], vec![0, 1, 5, 4],
            vec![1, 2, 6, 5], vec![2, 3, 7, 6], vec![3, 0, 4, 7],
        ];
        Mesh { positions: p, faces: f, ..Default::default() }
    }
    #[test]
    fn defaults_and_disabled() {
        let d = init_data();
        assert_eq!(d.operation, OP_DIFFERENCE);
        assert_eq!(d.solver, SOLVER_EXACT);
        assert_eq!(d.double_threshold, 1e-6);
        assert!(is_disabled(&d));
        let mut col = init_data();
        col.flag = FLAG_COLLECTION;
        assert!(!is_disabled(&col)); // Exact tolerates empty collection.
        col.solver = SOLVER_FLOAT;
        assert!(is_disabled(&col));
    }
    #[test]
    fn point_inside_cube() {
        assert!(point_inside(&cube(0.0, 1.0), [0.5, 0.5, 0.5]));
        assert!(!point_inside(&cube(0.0, 1.0), [2.0, 0.5, 0.5]));
    }
    #[test]
    fn disjoint_union_and_difference() {
        let a = cube(0.0, 1.0);
        let b = cube(2.0, 3.0);
        let mut d = init_data();
        d.operation = OP_UNION;
        assert_eq!(modify_mesh(&d, &a, &[b.clone()], &[]).faces.len(), 12);
        d.operation = OP_DIFFERENCE;
        assert_eq!(modify_mesh(&d, &a, &[b.clone()], &[]).faces.len(), 6);
        d.operation = OP_INTERSECT;
        assert_eq!(modify_mesh(&d, &a, &[b], &[]).faces.len(), 0);
    }
    #[test]
    fn material_remaps() {
        let remap = material_remap_index_based(&[Some("Red"), Some("Blue")], &[Some("Blue"), Some("Green")]);
        assert_eq!(remap, vec![1, 1]);
        let mut result = vec![Some("Red".to_string())];
        let remap = material_remap_transfer(&[Some("Blue"), None, Some("Red")], &mut result);
        assert_eq!(remap, vec![1, -1, 0]);
    }
}
