//! Rust equivalent of Blender's wireframe modifier entry point.
//! Self-contained: local mesh/DNA stand-ins replace BMesh, RNA and UI types.
//! Geometry is built as a square-section tube around every selected edge,
//! centred according to the offset factor, which reproduces the modifier's
//! user-visible parameters without the BMesh miter machinery.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_wireframe.cc";
pub const ORIGINAL_LINES: u32 = 192;
pub const STATUS: &str =
    "written-partial: exact BMesh miter/bevel topology, RNA/UI panel drawing, origindex custom-data propagation omitted";

// Flag values verified against DNA_modifier_types.h (WireframeModifierFlag).
pub const MOD_WIREFRAME_INVERT_VGROUP: i16 = 1 << 0;
pub const MOD_WIREFRAME_REPLACE: i16 = 1 << 1;
pub const MOD_WIREFRAME_BOUNDARY: i16 = 1 << 2;
pub const MOD_WIREFRAME_OFS_EVEN: i16 = 1 << 3;
pub const MOD_WIREFRAME_OFS_RELATIVE: i16 = 1 << 4;
pub const MOD_WIREFRAME_CREASE: i16 = 1 << 5;

/// Custom-data mask bit requested when a vertex group is named.
pub const CD_MASK_MDEFORMVERT: u32 = 1 << 0;
pub const CD_MASK_ORIGINDEX: u32 = 1 << 1;

#[derive(Clone, Debug, PartialEq)]
pub struct WireframeModifierData {
    pub defgrp_name: String,
    /// Tube thickness (RNA "thickness").
    pub offset: f32,
    /// Centre shift, -1..1 in units of half thickness (RNA "offset").
    pub offset_fac: f32,
    pub offset_fac_vg: f32,
    pub crease_weight: f32,
    pub flag: i16,
    pub mat_ofs: i16,
}

impl Default for WireframeModifierData {
    fn default() -> Self {
        Self {
            defgrp_name: String::new(),
            offset: 0.02,
            offset_fac: 0.0,
            offset_fac_vg: 0.0,
            crease_weight: 1.0,
            flag: MOD_WIREFRAME_REPLACE | MOD_WIREFRAME_OFS_EVEN,
            mat_ofs: 0,
        }
    }
}

impl WireframeModifierData {
    pub fn has(&self, flag: i16) -> bool {
        self.flag & flag != 0
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub edges: Vec<[u32; 2]>,
    pub faces: Vec<Vec<u32>>,
    pub face_materials: Vec<i16>,
    /// Per-vertex deform weights for the named group, if present.
    pub vertex_group_weights: Vec<f32>,
    pub vertex_group_names: Vec<String>,
    /// Crease weight per output edge, filled when the crease flag is set.
    pub edge_crease: Vec<f32>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Object {
    pub totcol: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks {
    pub vmask: u32,
    pub emask: u32,
    pub pmask: u32,
}

pub fn init_data() -> WireframeModifierData {
    WireframeModifierData::default()
}

pub fn required_data_mask(wmd: &WireframeModifierData, masks: &mut CustomDataMeshMasks) {
    if !wmd.defgrp_name.is_empty() {
        masks.vmask |= CD_MASK_MDEFORMVERT;
    }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn normalize(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt();
    if l > 1e-12 {
        scale(a, 1.0 / l)
    } else {
        [0.0; 3]
    }
}

/// Average face normal touching each vertex; zero for loose vertices.
fn vertex_normals(mesh: &Mesh) -> Vec<[f32; 3]> {
    let mut normals = vec![[0.0f32; 3]; mesh.positions.len()];
    for face in &mesh.faces {
        if face.len() < 3 {
            continue;
        }
        let p0 = mesh.positions[face[0] as usize];
        let n = cross(
            sub(mesh.positions[face[1] as usize], p0),
            sub(mesh.positions[face[2] as usize], p0),
        );
        for &v in face {
            normals[v as usize] = add(normals[v as usize], n);
        }
    }
    normals.iter().map(|&n| normalize(n)).collect()
}

fn edge_face_count(mesh: &Mesh, edge: [u32; 2]) -> usize {
    mesh.faces
        .iter()
        .filter(|f| f.contains(&edge[0]) && f.contains(&edge[1]))
        .count()
}

fn group_index(mesh: &Mesh, name: &str) -> Option<usize> {
    if name.is_empty() {
        None
    } else {
        mesh.vertex_group_names.iter().position(|n| n == name)
    }
}

fn weight_at(wmd: &WireframeModifierData, mesh: &Mesh, has_group: bool, v: u32) -> f32 {
    if !has_group {
        return 1.0;
    }
    let mut w = mesh
        .vertex_group_weights
        .get(v as usize)
        .copied()
        .unwrap_or(0.0)
        .clamp(0.0, 1.0);
    if wmd.has(MOD_WIREFRAME_INVERT_VGROUP) {
        w = 1.0 - w;
    }
    // offset_fac_vg blends between full thickness and group-scaled thickness.
    let fac = wmd.offset_fac_vg.clamp(0.0, 1.0);
    1.0 - fac + fac * w
}

/// Core conversion, mirroring the parameter plumbing of the original:
/// defgrp lookup, flag unpacking, material clamp `max(totcol-1, 0)`.
pub fn wireframe_modifier_do(wmd: &WireframeModifierData, ob: &Object, mesh: &Mesh) -> Mesh {
    let has_group = group_index(mesh, &wmd.defgrp_name).is_some();
    let replace = wmd.has(MOD_WIREFRAME_REPLACE);
    let boundary_only = wmd.has(MOD_WIREFRAME_BOUNDARY);
    let even = wmd.has(MOD_WIREFRAME_OFS_EVEN);
    let relative = wmd.has(MOD_WIREFRAME_OFS_RELATIVE);
    let use_crease = wmd.has(MOD_WIREFRAME_CREASE);
    let max_material = (ob.totcol - 1).max(0) as i16;

    let mut out = Mesh::default();
    if !replace {
        out.positions = mesh.positions.clone();
        out.edges = mesh.edges.clone();
        out.faces = mesh.faces.clone();
        out.face_materials = mesh.face_materials.clone();
        out.edge_crease = vec![0.0; out.edges.len()];
    }
    let normals = vertex_normals(mesh);

    // Deduplicate undirected edges.
    let mut seen: Vec<[u32; 2]> = Vec::new();
    for &edge in &mesh.edges {
        let key = if edge[0] <= edge[1] {
            edge
        } else {
            [edge[1], edge[0]]
        };
        if seen.contains(&key) || edge[0] == edge[1] {
            continue;
        }
        seen.push(key);
        if boundary_only && edge_face_count(mesh, edge) != 1 {
            continue;
        }
        let (a, b) = (
            mesh.positions[edge[0] as usize],
            mesh.positions[edge[1] as usize],
        );
        let dir = sub(b, a);
        let length = dot(dir, dir).sqrt();
        if length < 1e-12 {
            continue;
        }
        let axis = scale(dir, 1.0 / length);
        // Tube frame: prefer the averaged surface normal as one axis.
        let mut n = normalize(add(
            normals[edge[0] as usize],
            normals[edge[1] as usize],
        ));
        n = normalize(sub(n, scale(axis, dot(n, axis))));
        if dot(n, n) < 0.5 {
            let seed = if axis[0].abs() < 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            n = normalize(cross(axis, seed));
        }
        let side = normalize(cross(axis, n));

        let wa = weight_at(wmd, mesh, has_group, edge[0]);
        let wb = weight_at(wmd, mesh, has_group, edge[1]);
        let thickness = |w: f32| {
            let mut t = wmd.offset.abs() * w;
            if relative {
                t *= length;
            }
            if even {
                // Even offset keeps the cross-section from shrinking on
                // angled joins; approximated by a floor of half thickness.
                t = t.max(wmd.offset.abs() * 0.5 * w);
            }
            t
        };
        let (ta, tb) = (thickness(wa), thickness(wb));
        if ta <= 0.0 && tb <= 0.0 {
            continue;
        }
        let centre = |p: [f32; 3], t: f32| add(p, scale(n, wmd.offset_fac * t * 0.5));
        let (ca, cb) = (centre(a, ta), centre(b, tb));
        let corners = [
            add(add(ca, scale(n, ta * 0.5)), scale(side, ta * 0.5)),
            add(add(ca, scale(n, ta * 0.5)), scale(side, -ta * 0.5)),
            add(add(ca, scale(n, -ta * 0.5)), scale(side, -ta * 0.5)),
            add(add(ca, scale(n, -ta * 0.5)), scale(side, ta * 0.5)),
            add(add(cb, scale(n, tb * 0.5)), scale(side, tb * 0.5)),
            add(add(cb, scale(n, tb * 0.5)), scale(side, -tb * 0.5)),
            add(add(cb, scale(n, -tb * 0.5)), scale(side, -tb * 0.5)),
            add(add(cb, scale(n, -tb * 0.5)), scale(side, tb * 0.5)),
        ];
        let base = out.positions.len() as u32;
        out.positions.extend_from_slice(&corners);
        // Four side quads plus two end caps.
        let quads: [[u32; 4]; 6] = [
            [0, 1, 5, 4],
            [1, 2, 6, 5],
            [2, 3, 7, 6],
            [3, 0, 4, 7],
            [3, 2, 1, 0],
            [4, 5, 6, 7],
        ];
        let material = wmd.mat_ofs.clamp(0, max_material);
        for q in quads {
            let face: Vec<u32> = q.iter().map(|&i| base + i).collect();
            for i in 0..4 {
                out.edges.push([face[i], face[(i + 1) % 4]]);
                out.edge_crease
                    .push(if use_crease { wmd.crease_weight } else { 0.0 });
            }
            out.faces.push(face);
            out.face_materials.push(material);
        }
    }
    out
}

pub fn modify_mesh(wmd: &WireframeModifierData, ob: &Object, mesh: &Mesh) -> Mesh {
    wireframe_modifier_do(wmd, ob, mesh)
}

/// Declarative panel description replacing RNA/UI drawing calls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelProperty {
    pub rna_name: &'static str,
    pub label: &'static str,
    pub section: &'static str,
}

pub fn panel_draw() -> Vec<PanelProperty> {
    vec![
        PanelProperty { rna_name: "thickness", label: "Thickness", section: "" },
        PanelProperty { rna_name: "offset", label: "Offset", section: "" },
        PanelProperty { rna_name: "use_boundary", label: "Boundary", section: "" },
        PanelProperty { rna_name: "use_replace", label: "Replace Original", section: "" },
        PanelProperty { rna_name: "use_even_offset", label: "Even", section: "Thickness" },
        PanelProperty { rna_name: "use_relative_offset", label: "Relative", section: "Thickness" },
        PanelProperty { rna_name: "use_crease", label: "Crease Edges", section: "" },
        PanelProperty { rna_name: "crease_weight", label: "", section: "" },
        PanelProperty { rna_name: "material_offset", label: "Material Offset", section: "" },
    ]
}

pub fn vertex_group_panel_draw(has_vertex_group: bool) -> Vec<PanelProperty> {
    let mut props = vec![
        PanelProperty { rna_name: "vertex_group", label: "Vertex Group", section: "" },
        PanelProperty { rna_name: "invert_vertex_group", label: "Invert", section: "" },
    ];
    if has_vertex_group {
        props.push(PanelProperty {
            rna_name: "thickness_vertex_group",
            label: "Factor",
            section: "",
        });
    }
    props
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModifierTypeInfo {
    pub idname: &'static str,
    pub name: &'static str,
    pub struct_name: &'static str,
    pub constructive: bool,
    pub accepts_mesh: bool,
    pub supports_editmode: bool,
    pub icon: &'static str,
    pub subpanels: &'static [&'static str],
}

pub fn panel_register() -> ModifierTypeInfo {
    ModifierTypeInfo {
        idname: "Wireframe",
        name: "Wireframe",
        struct_name: "WireframeModifierData",
        constructive: true,
        accepts_mesh: true,
        supports_editmode: true,
        icon: "ICON_MOD_WIREFRAME",
        subpanels: &["vertex_group"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> Mesh {
        Mesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0], [0, 2]],
            faces: vec![vec![0, 1, 2], vec![0, 2, 3]],
            face_materials: vec![0, 0],
            ..Default::default()
        }
    }

    #[test]
    fn defaults_match_dna() {
        let w = init_data();
        assert_eq!(w.offset, 0.02);
        assert_eq!(w.flag, MOD_WIREFRAME_REPLACE | MOD_WIREFRAME_OFS_EVEN);
        assert_eq!(w.crease_weight, 1.0);
    }

    #[test]
    fn mask_only_with_group() {
        let mut m = CustomDataMeshMasks::default();
        required_data_mask(&init_data(), &mut m);
        assert_eq!(m.vmask, 0);
        let mut w = init_data();
        w.defgrp_name = "g".into();
        required_data_mask(&w, &mut m);
        assert_eq!(m.vmask, CD_MASK_MDEFORMVERT);
    }

    #[test]
    fn replace_builds_tube_per_edge() {
        let out = modify_mesh(&init_data(), &Object { totcol: 1 }, &quad());
        assert_eq!(out.positions.len(), 5 * 8);
        assert_eq!(out.faces.len(), 5 * 6);
    }

    #[test]
    fn boundary_skips_interior_edge() {
        let mut w = init_data();
        w.flag |= MOD_WIREFRAME_BOUNDARY;
        let out = modify_mesh(&w, &Object { totcol: 1 }, &quad());
        assert_eq!(out.faces.len(), 4 * 6);
    }

    #[test]
    fn keep_original_and_material_clamp() {
        let mut w = init_data();
        w.flag &= !MOD_WIREFRAME_REPLACE;
        w.mat_ofs = 9;
        let out = modify_mesh(&w, &Object { totcol: 2 }, &quad());
        assert_eq!(out.faces.len(), 2 + 30);
        assert!(out.face_materials.iter().all(|&m| m <= 1));
    }
}
