//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sample_nearest_surface.cc` (upstream 7d892b4e).
//! Sample Nearest Surface: value interpolated at closest surface point.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sample_nearest_surface.cc";
pub const ORIGINAL_LINES: u32 = 310;
pub const STATUS: &str = "written-partial: BVH replaced by brute-force closest-triangle search";

pub const UI_NAMES: &[&str] = &["Sample Nearest Surface"];
pub const UI_DESCRIPTION: &str = "Calculate the interpolated value of a mesh attribute on the closest point of its surface";
pub const IDNAMES: &[&str] = &[];
pub const ENUM_NAME_LEGACY: &[&str] = &["SAMPLE_NEAREST_SURFACE"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { name: "data_type", kind: "enum", default_value: "FLOAT", items: "FLOAT,INT,BOOLEAN,VECTOR,COLOR,ROTATION" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mesh to find the closest surface point on" },
    SocketDef { name: "Value", identifier: "Value", socket_type: "Dynamic:data_type", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Group ID", identifier: "Group ID", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "Splits the faces of the input mesh into groups which can be sampled individually" },
    SocketDef { name: "Sample Position", identifier: "Sample Position", socket_type: "Vector", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Sample Group ID", identifier: "Sample Group ID", socket_type: "Int", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Value", identifier: "Value", socket_type: "Dynamic:data_type", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Is Valid", identifier: "Is Valid", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Whether the sampling was successful. It can fail when the sampled group is empty" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh { pub positions: Vec<[f32;3]>, pub faces: Vec<Vec<usize>>,
                  pub group_ids: Vec<i32> }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample { pub value: f32, pub is_valid: bool, pub position: [f32;3] }
fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn dot(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn closest_segment(p:[f32;3],a:[f32;3],b:[f32;3])->([f32;3],f32){
    let ab=sub(b,a); let t=(dot(sub(p,a),ab)/dot(ab,ab).max(1e-12)).clamp(0.0,1.0);
    ([a[0]+ab[0]*t,a[1]+ab[1]*t,a[2]+ab[2]*t], t) }
/// Closest point on a triangle with barycentric weights.
pub fn closest_triangle(p:[f32;3], t:[[f32;3];3]) -> ([f32;3],[f32;3]) {
    let (a,b,c)=(t[0],t[1],t[2]); let (ab,ac,ap)=(sub(b,a),sub(c,a),sub(p,a));
    let (d1,d2,d3,d4,d5)=(dot(ab,ap),dot(ac,ap),dot(ab,ab),dot(ab,ac),dot(ac,ac));
    let den=d3*d5-d4*d4;
    if den.abs()>1e-12 { let v=(d5*d1-d4*d2)/den; let w=(d3*d2-d4*d1)/den;
        if v>=0.0 && w>=0.0 && v+w<=1.0 {
            return ([a[0]+ab[0]*v+ac[0]*w,a[1]+ab[1]*v+ac[1]*w,a[2]+ab[2]*v+ac[2]*w],
                    [1.0-v-w,v,w]); } }
    let cands=[(closest_segment(p,a,b),0usize,1usize),(closest_segment(p,b,c),1,2),
               (closest_segment(p,c,a),2,0)];
    let mut best=cands[0]; let mut best_d=f32::MAX;
    for cand in cands { let d=dot(sub(p,cand.0.0),sub(p,cand.0.0));
        if d<best_d { best_d=d; best=cand; } }
    let mut bary=[0.0;3]; bary[best.1]=1.0-best.0.1; bary[best.2]=best.0.1;
    (best.0.0, bary)
}
/// Value is a float stand-in on corners, barycentric-interpolated at the
/// closest point. Group ID restricts faces (first-vertex group stand-in);
/// empty group -> Is Valid false. Mesh without faces is an error.
pub fn execute(mesh: &Mesh, corner_values: &[f32], sample_positions: &[[f32;3]],
               sample_group_ids: &[i32]) -> Result<Vec<Sample>, &'static str> {
    if mesh.faces.is_empty() { return Err("The source mesh must have faces"); }
    Ok(sample_positions.iter().enumerate().map(|(i,&p)| {
        let gid=sample_group_ids.get(i).copied().unwrap_or(0);
        let mut best: Option<Sample>=None; let mut best_d=f32::MAX;
        let mut corner_base=0usize;
        for f in &mesh.faces {
            let face_group=if f.is_empty() {0} else {
                mesh.group_ids.get(f[0]).copied().unwrap_or(0)};
            if face_group==gid {
                for t in 1..f.len().saturating_sub(1) {
                    let idx=[f[0],f[t],f[t+1]];
                    let tri=[mesh.positions[idx[0]],mesh.positions[idx[1]],mesh.positions[idx[2]]];
                    let (q,bary)=closest_triangle(p,tri);
                    let d=dot(sub(p,q),sub(p,q));
                    if d<best_d { best_d=d;
                        let corners=[corner_base,corner_base+t,corner_base+t+1];
                        let value=(0..3).map(|k| bary[k]*
                            corner_values.get(corners[k]).copied().unwrap_or(0.0)).sum();
                        best=Some(Sample{value,is_valid:true,position:q}); }
                }
            }
            corner_base+=f.len();
        }
        best.unwrap_or(Sample{value:0.0,is_valid:false,position:p})
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
fn quad() -> Mesh { Mesh { positions: vec![[0.0,0.0,0.0],[2.0,0.0,0.0],
        [2.0,2.0,0.0],[0.0,2.0,0.0]], faces: vec![vec![0,1,2,3]], group_ids: vec![] } }
    #[test] fn surface_sample() { let s=execute(&quad(),&[0.0,2.0,4.0,2.0],
        &[[1.0,1.0,3.0]],&[0]).unwrap();
        assert!(s[0].is_valid); assert_eq!(s[0].position,[1.0,1.0,0.0]);
        assert!((s[0].value-2.0).abs()<1e-5); }
    #[test] fn no_faces() { assert!(execute(&Mesh::default(),&[],&[[0.0;3]],&[0]).is_err()); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 5);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
