//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_scale_elements.cc` (upstream 7d892b4e).
//! Scale Elements: scale face/edge islands about their centres.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_scale_elements.cc";
pub const ORIGINAL_LINES: u32 = 508;
pub const STATUS: &str = "written-partial: island gathering simplified to connected components over selected elements";

pub const UI_NAMES: &[&str] = &["Scale Elements"];
pub const UI_DESCRIPTION: &str = "Scale groups of connected edges and faces";
pub const IDNAMES: &[&str] = &["GeometryNodeScaleElements", "GeometryNodeScaleElements"];
pub const ENUM_NAME_LEGACY: &[&str] = &["SCALE_ELEMENTS"];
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
    PropertyDef { name: "domain", kind: "enum", default_value: "FACE", items: "FACE,EDGE" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to scale elements of" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Scale", identifier: "Scale", socket_type: "Float", structure_type: "Field", default_value: "1.0f", min: "0.0f", max: "", flags: "evaluated_geometry_field", description: "" },
    SocketDef { name: "Center", identifier: "Center", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "Origin of the scaling for each element. If multiple elements are connected, their center is averaged" },
    SocketDef { name: "Scale Mode", identifier: "Scale Mode", socket_type: "Menu", structure_type: "Single", default_value: "GEO_NODE_SCALE_ELEMENTS_UNIFORM", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Axis", identifier: "Axis", socket_type: "Vector", structure_type: "Field", default_value: "{1.0f, 0.0f, 0.0f}", min: "", max: "", flags: "evaluated_geometry_field", description: "Direction in which to scale the element" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous,propagate_all_geometry", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Domain { Face, Edge }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum ScaleMode { Uniform, SingleAxis }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh { pub positions: Vec<[f32;3]>, pub edges: Vec<[usize;2]>,
                  pub faces: Vec<Vec<usize>> }
/// Islands: connected components of selected elements sharing vertices.
/// Each island scales about its centre (mean of element centres, or the
/// Center field per element averaged) — uniformly by Scale, or along
/// Axis direction only in Single Axis mode. Vertices shared between
/// islands take the last island transform (upstream duplicates seam
/// handling is approximated).
pub fn islands(mesh: &Mesh, domain: Domain, selection: &[bool]) -> Vec<Vec<usize>> {
    let count = match domain { Domain::Face => mesh.faces.len(), Domain::Edge => mesh.edges.len() };
    let verts_of = |e: usize| -> Vec<usize> { match domain {
        Domain::Face => mesh.faces[e].clone(), Domain::Edge => mesh.edges[e].to_vec() } };
    let sel = |i: usize| selection.get(i).copied().unwrap_or(true);
    let mut seen = vec![false; count]; let mut out = Vec::new();
    for start in 0..count {
        if seen[start] || !sel(start) { continue; }
        let mut island = Vec::new(); let mut stack = vec![start]; seen[start] = true;
        while let Some(e) = stack.pop() {
            island.push(e);
            let ev = verts_of(e);
            for other in 0..count {
                if !seen[other] && sel(other)
                    && verts_of(other).iter().any(|v| ev.contains(v)) {
                    seen[other] = true; stack.push(other);
                }
            }
        }
        out.push(island);
    }
    out
}
pub fn execute(mesh: &mut Mesh, domain: Domain, selection: &[bool], mode: ScaleMode,
               scales: &[f32], centres: Option<&[[f32;3]]>, axes: &[[f32;3]]) {
    for island in islands(mesh, domain, selection) {
        let mut verts: Vec<usize> = Vec::new();
        for &e in &island {
            let ev: Vec<usize> = match domain {
                Domain::Face => mesh.faces[e].clone(), Domain::Edge => mesh.edges[e].to_vec() };
            for v in ev { if !verts.contains(&v) { verts.push(v); } }
        }
        let centre = match centres {
            Some(cs) => { let mut s=[0.0;3];
                for &e in &island { let c=cs.get(e).copied().unwrap_or([0.0;3]);
                    for k in 0..3 { s[k]+=c[k]; } }
                let n=island.len().max(1) as f32; [s[0]/n,s[1]/n,s[2]/n] }
            None => { let mut s=[0.0;3];
                for &v in &verts { for k in 0..3 { s[k]+=mesh.positions[v][k]; } }
                let n=verts.len().max(1) as f32; [s[0]/n,s[1]/n,s[2]/n] }
        };
        let scale = scales.get(island[0]).copied().unwrap_or(1.0);
        let axis_raw = axes.get(island[0]).copied().unwrap_or([1.0,0.0,0.0]);
        let al = (axis_raw[0].powi(2)+axis_raw[1].powi(2)+axis_raw[2].powi(2)).sqrt().max(1e-9);
        let axis = [axis_raw[0]/al, axis_raw[1]/al, axis_raw[2]/al];
        for &v in &verts {
            let p = mesh.positions[v];
            let rel = [p[0]-centre[0], p[1]-centre[1], p[2]-centre[2]];
            let new_rel = match mode {
                ScaleMode::Uniform => [rel[0]*scale, rel[1]*scale, rel[2]*scale],
                ScaleMode::SingleAxis => {
                    let along = rel[0]*axis[0]+rel[1]*axis[1]+rel[2]*axis[2];
                    [rel[0]+axis[0]*along*(scale-1.0), rel[1]+axis[1]*along*(scale-1.0),
                     rel[2]+axis[2]*along*(scale-1.0)] }
            };
            mesh.positions[v] = [centre[0]+new_rel[0], centre[1]+new_rel[1], centre[2]+new_rel[2]];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
fn quad() -> Mesh { Mesh { positions: vec![[0.0,0.0,0.0],[2.0,0.0,0.0],
        [2.0,2.0,0.0],[0.0,2.0,0.0]], edges: vec![[0,1]], faces: vec![vec![0,1,2,3]] } }
    #[test] fn uniform_face_scale() { let mut m=quad();
        execute(&mut m,Domain::Face,&[true],ScaleMode::Uniform,&[0.5],None,&[]);
        assert_eq!(m.positions[0],[0.5,0.5,0.0]); assert_eq!(m.positions[2],[1.5,1.5,0.0]); }
    #[test] fn single_axis() { let mut m=quad();
        execute(&mut m,Domain::Face,&[true],ScaleMode::SingleAxis,&[2.0],None,&[[1.0,0.0,0.0]]);
        assert_eq!(m.positions[0],[-1.0,0.0,0.0]); assert_eq!(m.positions[3],[-1.0,2.0,0.0]); }
    #[test] fn unselected_untouched() { let mut m=quad();
        execute(&mut m,Domain::Face,&[false],ScaleMode::Uniform,&[0.5],None,&[]);
        assert_eq!(m.positions[0],[0.0,0.0,0.0]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 6);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
