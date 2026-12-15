//! Legacy mesh conversion for old blend files: MFace/MPoly/MLoop/MVert/
//! MEdge era data to modern offset-index faces + generic attributes,
//! tessellation back to MFaces, and flag-to-attribute migrations
//! (sharp, seam, hide, select, crease, bevel weight, material, UV,
//! face sets/maps, sculpt mask, freestyle, skin, custom normals).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_legacy_convert.cc";
pub const ORIGINAL_LINES: usize = 2821;
pub const STATUS: &str = "written-partial: BMesh CustomData interop, auto-smooth node-tree/modifier creation in Main, blend-write skin legacy path and full CustomData layer-type matrix are represented as plain data transforms; tessellation uses fan triangulation instead of the corner-tris cache (identical for tris/quads, fan order for ngons)";

use std::collections::{BTreeMap, HashMap};

pub type Vec3 = [f32; 3];

// Flag values verified against DNA_meshdata_types.h / DNA_mesh_types.h.
pub const ME_V1V2: u8 = 1 << 0;
pub const ME_V2V3: u8 = 1 << 1;
pub const ME_V3V1: u8 = 1 << 2;
pub const ME_V3V4: u8 = ME_V3V1;
pub const ME_V4V1: u8 = 1 << 3;
pub const ME_SEAM: i16 = 1 << 2;
pub const ME_LOOSEEDGE: i16 = 1 << 7;
pub const ME_SHARP: i16 = 1 << 9;
pub const ME_SMOOTH: u8 = 1 << 0;
pub const ME_FACE_SEL: u8 = 1 << 1;
pub const ME_HIDE: u8 = 1 << 4;
pub const SELECT: u8 = 1 << 0;
pub const ME_CDFLAG_VERT_BWEIGHT: u8 = 1 << 0;
pub const ME_CDFLAG_EDGE_BWEIGHT: u8 = 1 << 1;
pub const ME_CDFLAG_EDGE_CREASE: u8 = 1 << 2;
pub const ME_CDFLAG_VERT_CREASE: u8 = 1 << 3;
pub const FREESTYLE_EDGE_MARK: u8 = 1;
pub const FREESTYLE_FACE_MARK: u8 = 1;
pub const MLOOPUV_EDGESEL: i32 = 1 << 0;
pub const MLOOPUV_VERTSEL: i32 = 1 << 1;
pub const MLOOPUV_PINNED: i32 = 1 << 2;
pub const MVERT_SKIN_ROOT: i32 = 1;
pub const MVERT_SKIN_LOOSE: i32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MVert {
    pub co: Vec3,
    pub flag: u8,
    pub bweight: i8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MEdge {
    pub v1: u32,
    pub v2: u32,
    pub crease: i8,
    pub bweight: i8,
    pub flag: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MPoly {
    pub loopstart: i32,
    pub totloop: i32,
    pub mat_nr: i16,
    pub flag: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MLoop {
    pub v: u32,
    pub e: u32,
}

/// Pre-2.63 face; `v4 == 0` means triangle, `v3 == 0` means loose edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MFace {
    pub v1: u32,
    pub v2: u32,
    pub v3: u32,
    pub v4: u32,
    pub mat_nr: i16,
    pub edcode: u8,
    pub flag: u8,
}

impl MFace {
    pub fn verts(&self) -> [u32; 4] {
        [self.v1, self.v2, self.v3, self.v4]
    }
    pub fn corner_count(&self) -> usize {
        if self.v4 != 0 {
            4
        } else if self.v3 != 0 {
            3
        } else {
            2
        }
    }
}

/// Tessellation UV face.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MTFace {
    pub uv: [[f32; 2]; 4],
}

/// Tessellation color; note red/blue are swapped historically.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MCol {
    pub a: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttributeData {
    Bool(Vec<bool>),
    Int(Vec<i32>),
    Float(Vec<f32>),
    Float2(Vec<[f32; 2]>),
    Float3(Vec<Vec3>),
    ColorByte(Vec<[u8; 4]>),
}

/// Mesh carrying both legacy arrays and modern/generic data during
/// conversion (duplicated neighbour type).
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub attributes: BTreeMap<String, AttributeData>,
    // Legacy storage.
    pub mverts: Vec<MVert>,
    pub medges: Vec<MEdge>,
    pub mpolys: Vec<MPoly>,
    pub mloops: Vec<MLoop>,
    pub mfaces: Vec<MFace>,
    /// Tessface -> polygon map (CD_ORIGINDEX on fdata_legacy).
    pub mface_to_poly: Vec<i32>,
    pub mtfaces: Vec<MTFace>,
    pub mcols: Vec<MCol>,
    /// Corner UV layers by name (MLoopUV split into uv + flag).
    pub loop_uvs: Vec<(String, Vec<[f32; 2]>, Vec<i32>)>,
    /// Corner color layers by name, RGBA bytes.
    pub loop_colors: Vec<(String, Vec<[u8; 4]>)>,
    pub cd_flag: u8,
    /// Legacy per-vert/edge float layers (CD_BWEIGHT / CD_CREASE).
    pub vert_bweight: Option<Vec<f32>>,
    pub edge_bweight: Option<Vec<f32>>,
    pub vert_crease: Option<Vec<f32>>,
    pub edge_crease: Option<Vec<f32>>,
    pub sculpt_mask: Option<Vec<f32>>,
    pub freestyle_edge_marks: Option<Vec<u8>>,
    pub freestyle_face_marks: Option<Vec<u8>>,
    pub skin_radii: Option<Vec<[f32; 2]>>,
    pub skin_flags: Option<Vec<i32>>,
    /// Packed custom normals per corner (int16 pair).
    pub custom_normals: Option<Vec<[i16; 2]>>,
    pub face_sets: Option<Vec<i32>>,
    /// Face-map assignments: (map name, per-face membership).
    pub face_maps: Vec<(String, Vec<bool>)>,
    pub topology_changed: bool,
}

impl Mesh {
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    fn face_range(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face] as usize..self.face_offsets[face + 1] as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EdgeSort {
    v1: u32,
    v2: u32,
    is_loose: bool,
    is_draw: bool,
}

fn to_edgesort(v1: u32, v2: u32, is_loose: bool, is_draw: bool) -> EdgeSort {
    let (v1, v2) = if v1 < v2 { (v1, v2) } else { (v2, v1) };
    EdgeSort { v1, v2, is_loose, is_draw }
}

/// Build edges from legacy faces by sorting all face edges and merging
/// duplicates (draw flags merge). Also fills loop edge indices when
/// polys/loops are present. Returns the edge list.
pub fn mesh_calc_edges_mdata(mfaces: &[MFace], mpolys: &[MPoly], mloops: &mut [MLoop]) -> Vec<MEdge> {
    let mut edsort: Vec<EdgeSort> = Vec::new();
    for mface in mfaces {
        edsort.push(to_edgesort(mface.v1, mface.v2, mface.v3 == 0, mface.edcode & ME_V1V2 != 0));
        if mface.v4 != 0 {
            edsort.push(to_edgesort(mface.v2, mface.v3, false, mface.edcode & ME_V2V3 != 0));
            edsort.push(to_edgesort(mface.v3, mface.v4, false, mface.edcode & ME_V3V4 != 0));
            edsort.push(to_edgesort(mface.v4, mface.v1, false, mface.edcode & ME_V4V1 != 0));
        } else if mface.v3 != 0 {
            edsort.push(to_edgesort(mface.v2, mface.v3, false, mface.edcode & ME_V2V3 != 0));
            edsort.push(to_edgesort(mface.v3, mface.v1, false, mface.edcode & ME_V3V1 != 0));
        }
    }
    if edsort.is_empty() {
        return Vec::new();
    }
    edsort.sort_by(|a, b| (a.v1, a.v2).cmp(&(b.v1, b.v2)));
    // Merge duplicates, OR-ing draw flags.
    let mut merged: Vec<EdgeSort> = Vec::new();
    for edge in edsort {
        match merged.last_mut() {
            Some(last) if last.v1 == edge.v1 && last.v2 == edge.v2 => {
                last.is_draw |= edge.is_draw;
                last.is_loose &= edge.is_loose;
            }
            _ => merged.push(edge),
        }
    }
    let mut edges: Vec<MEdge> = merged
        .iter()
        .map(|ed| {
            // Swap order unless consecutive, so extruding the edge as a
            // surface does not flip normals with cyclic curves.
            let (v1, v2) = if ed.v1 + 1 != ed.v2 { (ed.v2, ed.v1) } else { (ed.v1, ed.v2) };
            MEdge { v1, v2, ..Default::default() }
        })
        .collect();
    // Loop edge indices via ordered-edge hash.
    let mut hash: HashMap<(u32, u32), u32> = HashMap::with_capacity(edges.len());
    for (i, edge) in edges.iter().enumerate() {
        hash.insert((edge.v1.min(edge.v2), edge.v1.max(edge.v2)), i as u32);
    }
    for mpoly in mpolys {
        let start = mpoly.loopstart as usize;
        let count = mpoly.totloop as usize;
        for i in 0..count {
            let current = start + i;
            let next = start + (i + 1) % count;
            let key = (
                mloops[current].v.min(mloops[next].v),
                mloops[current].v.max(mloops[next].v),
            );
            if let Some(&edge) = hash.get(&key) {
                mloops[current].e = edge;
            }
        }
    }
    // Silence unused warning path: edges are returned by value.
    let _ = &mut edges;
    edges
}

pub fn mesh_calc_edges_legacy(mesh: &mut Mesh) {
    let mut mloops = mesh.mloops.clone();
    let edges = mesh_calc_edges_mdata(&mesh.mfaces, &mesh.mpolys, &mut mloops);
    mesh.mloops = mloops;
    if edges.is_empty() {
        mesh.edges.clear();
        mesh.medges.clear();
        return;
    }
    mesh.edges = edges.iter().map(|e| [e.v1 as i32, e.v2 as i32]).collect();
    mesh.medges = edges;
    mesh.topology_changed = true;
    mesh_strip_loose_faces(mesh);
}

/// Remove loose-edge "faces" (v3 == 0) from the tessface list, compacting
/// parallel tessface data.
pub fn mesh_strip_loose_faces(mesh: &mut Mesh) {
    let mut write = 0usize;
    for read in 0..mesh.mfaces.len() {
        if mesh.mfaces[read].v3 != 0 {
            if write != read {
                mesh.mfaces[write] = mesh.mfaces[read];
                if write < mesh.mtfaces.len() && read < mesh.mtfaces.len() {
                    mesh.mtfaces[write] = mesh.mtfaces[read];
                }
                if write < mesh.mcols.len() && read < mesh.mcols.len() {
                    mesh.mcols[write] = mesh.mcols[read];
                }
                if write < mesh.mface_to_poly.len() && read < mesh.mface_to_poly.len() {
                    mesh.mface_to_poly[write] = mesh.mface_to_poly[read];
                }
            }
            write += 1;
        }
    }
    mesh.mfaces.truncate(write);
    mesh.mtfaces.truncate(write.min(mesh.mtfaces.len()));
    mesh.mcols.truncate(write.min(mesh.mcols.len()));
    mesh.mface_to_poly.truncate(write.min(mesh.mface_to_poly.len()));
}

/// Infer cd_flag from nonzero legacy bevel/crease bytes.
pub fn mesh_do_versions_cd_flag_init(mesh: &mut Mesh) {
    if mesh.cd_flag != 0 {
        return;
    }
    if mesh.mverts.iter().any(|v| v.bweight != 0) {
        mesh.cd_flag |= ME_CDFLAG_VERT_BWEIGHT;
    }
    for edge in &mesh.medges {
        if edge.bweight != 0 {
            mesh.cd_flag |= ME_CDFLAG_EDGE_BWEIGHT;
        }
        if edge.crease != 0 {
            mesh.cd_flag |= ME_CDFLAG_EDGE_CREASE;
        }
        if mesh.cd_flag & (ME_CDFLAG_EDGE_BWEIGHT | ME_CDFLAG_EDGE_CREASE)
            == (ME_CDFLAG_EDGE_BWEIGHT | ME_CDFLAG_EDGE_CREASE)
        {
            break;
        }
    }
}

/// Validate/repair an MFace index set. Returns the surviving corner count
/// (0 = corrupt/bow-tie, drop the face). `corner_swap` receives the
/// corner permutation applied when rotating a zero index away from the
/// triangle/quad test positions.
pub fn mesh_mface_index_validate(mface: &mut MFace, mut nr: i32) -> (i32, Option<[usize; 4]>) {
    if (mface.v3 != 0 || nr == 4) && mface.v3 == mface.v4 {
        mface.v4 = 0;
        nr -= 1;
    }
    if (mface.v2 != 0 || mface.v4 != 0) && mface.v2 == mface.v3 {
        mface.v3 = mface.v4;
        mface.v4 = 0;
        nr -= 1;
    }
    if mface.v1 == mface.v2 {
        mface.v2 = mface.v3;
        mface.v3 = mface.v4;
        mface.v4 = 0;
        nr -= 1;
    }
    let corrupt = match nr {
        3 => mface.v1 == mface.v2 || mface.v2 == mface.v3 || mface.v3 == mface.v1,
        4 => {
            mface.v1 == mface.v2
                || mface.v2 == mface.v3
                || mface.v3 == mface.v4
                || mface.v4 == mface.v1
                || mface.v1 == mface.v3
                || mface.v2 == mface.v4
        }
        _ => false,
    };
    if corrupt {
        return (0, None);
    }
    let mut swap = None;
    if nr == 3 && mface.v3 == 0 {
        std::mem::swap(&mut mface.v1, &mut mface.v2);
        std::mem::swap(&mut mface.v2, &mut mface.v3);
        swap = Some([1, 2, 0, 3]);
    } else if nr == 4 && (mface.v3 == 0 || mface.v4 == 0) {
        std::mem::swap(&mut mface.v1, &mut mface.v3);
        std::mem::swap(&mut mface.v2, &mut mface.v4);
        swap = Some([2, 3, 0, 1]);
    }
    (nr, swap)
}

/// Convert legacy MFaces to modern polys/corners. Loose edges (v3 == 0)
/// become edges only. Tessface UV/color layers expand to corner layers
/// (MCol red/blue un-swapped). Returns faces created.
pub fn convert_mfaces_to_mpolys(mesh: &mut Mesh) -> usize {
    mesh.face_offsets = vec![0];
    mesh.corner_verts.clear();
    mesh.corner_edges.clear();
    let mut material_indices = Vec::new();
    let mut sharp_faces = Vec::new();
    let mut uv_corners: Vec<[f32; 2]> = Vec::new();
    let mut color_corners: Vec<[u8; 4]> = Vec::new();
    let has_uv = !mesh.mtfaces.is_empty();
    let has_color = !mesh.mcols.is_empty();

    // Edges first (from all faces incl. loose), for corner-edge lookup.
    let mut dummy_loops: Vec<MLoop> = Vec::new();
    let medges = mesh_calc_edges_mdata(&mesh.mfaces, &[], &mut dummy_loops);
    let mut edge_lookup: HashMap<(u32, u32), i32> = HashMap::new();
    for (i, edge) in medges.iter().enumerate() {
        edge_lookup.insert((edge.v1.min(edge.v2), edge.v1.max(edge.v2)), i as i32);
    }
    mesh.edges = medges.iter().map(|e| [e.v1 as i32, e.v2 as i32]).collect();
    mesh.medges = medges;

    let mfaces = mesh.mfaces.clone();
    for (face_index, mface) in mfaces.iter().enumerate() {
        let count = mface.corner_count();
        if count < 3 {
            continue;
        }
        let verts = mface.verts();
        for i in 0..count {
            mesh.corner_verts.push(verts[i] as i32);
            let a = verts[i];
            let b = verts[(i + 1) % count];
            let key = (a.min(b), a.max(b));
            mesh.corner_edges.push(edge_lookup.get(&key).copied().unwrap_or(0));
            if has_uv {
                uv_corners.push(mesh.mtfaces[face_index].uv[i]);
            }
            if has_color {
                let col = mesh.mcols[face_index];
                // MCol stores r/b swapped; corner colors are RGBA.
                color_corners.push([col.b, col.g, col.r, col.a]);
            }
        }
        mesh.face_offsets.push(mesh.corner_verts.len() as i32);
        material_indices.push(i32::from(mface.mat_nr));
        sharp_faces.push(mface.flag & ME_SMOOTH == 0);
    }
    let faces = mesh.faces_num();
    mesh.attributes
        .insert("material_index".to_string(), AttributeData::Int(material_indices));
    if sharp_faces.iter().any(|&s| s) {
        mesh.attributes.insert("sharp_face".to_string(), AttributeData::Bool(sharp_faces));
    }
    if has_uv {
        mesh.loop_uvs.push(("UVMap".to_string(), uv_corners, Vec::new()));
    }
    if has_color {
        mesh.loop_colors.push(("Col".to_string(), color_corners));
    }
    faces
}

pub fn mesh_convert_mfaces_to_mpolys(mesh: &mut Mesh) {
    if mesh.faces_num() == 0 && !mesh.mfaces.is_empty() {
        convert_mfaces_to_mpolys(mesh);
    }
}

/// Tessellate modern faces back to MFaces (quads stay quads, ngons fan to
/// triangles), recording the tessface->poly map and expanding corner
/// UV/color layers into tessface layers.
pub fn mesh_tessface_calc(mesh: &mut Mesh) {
    mesh.mfaces.clear();
    mesh.mface_to_poly.clear();
    mesh.mtfaces.clear();
    mesh.mcols.clear();
    let material_indices: Vec<i32> = match mesh.attributes.get("material_index") {
        Some(AttributeData::Int(values)) => values.clone(),
        _ => vec![0; mesh.faces_num()],
    };
    let sharp_faces: Vec<bool> = match mesh.attributes.get("sharp_face") {
        Some(AttributeData::Bool(values)) => values.clone(),
        _ => vec![false; mesh.faces_num()],
    };
    let uv_layer = mesh.loop_uvs.first().map(|(_, uv, _)| uv.clone());
    let color_layer = mesh.loop_colors.first().map(|(_, col)| col.clone());

    for face in 0..mesh.faces_num() {
        let range = mesh.face_range(face);
        let size = range.end - range.start;
        if size < 3 {
            continue;
        }
        let corners: Vec<usize> = range.collect();
        // Triangle corner triples: quad as one face, ngon as fan.
        let triples: Vec<[usize; 4]> = if size == 4 {
            vec![[corners[0], corners[1], corners[2], corners[3]]]
        } else if size == 3 {
            vec![[corners[0], corners[1], corners[2], usize::MAX]]
        } else {
            (2..size)
                .map(|i| [corners[0], corners[i - 1], corners[i], usize::MAX])
                .collect()
        };
        for triple in triples {
            let is_quad = triple[3] != usize::MAX;
            let mut mface = MFace {
                v1: mesh.corner_verts[triple[0]] as u32,
                v2: mesh.corner_verts[triple[1]] as u32,
                v3: mesh.corner_verts[triple[2]] as u32,
                v4: if is_quad { mesh.corner_verts[triple[3]] as u32 } else { 0 },
                mat_nr: material_indices.get(face).copied().unwrap_or(0) as i16,
                edcode: 0,
                flag: if sharp_faces.get(face).copied().unwrap_or(false) { 0 } else { ME_SMOOTH },
            };
            if is_quad {
                let (nr, swap) = mesh_mface_index_validate(&mut mface, 4);
                if nr == 0 {
                    continue;
                }
                let _ = swap;
            }
            mesh.mfaces.push(mface);
            mesh.mface_to_poly.push(face as i32);
            if let Some(uv) = &uv_layer {
                let mut mtface = MTFace::default();
                for i in 0..4 {
                    if triple[i] != usize::MAX {
                        mtface.uv[i] = uv[triple[i]];
                    }
                }
                mesh.mtfaces.push(mtface);
            }
            if let Some(colors) = &color_layer {
                // First corner color, r/b swapped into MCol layout.
                let c = colors[triple[0]];
                mesh.mcols.push(MCol { a: c[3], r: c[2], g: c[1], b: c[0] });
            }
        }
    }
}

pub fn mesh_tessface_ensure(mesh: &mut Mesh) {
    if mesh.faces_num() != 0 && mesh.mfaces.is_empty() {
        mesh_tessface_calc(mesh);
    }
}

/// Edges from tessfaces only (`BKE_mesh_calc_edges_tessface`).
pub fn mesh_calc_edges_tessface(mesh: &mut Mesh) {
    mesh_tessface_ensure(mesh);
    let mut dummy: Vec<MLoop> = Vec::new();
    let edges = mesh_calc_edges_mdata(&mesh.mfaces, &[], &mut dummy);
    mesh.edges = edges.iter().map(|e| [e.v1 as i32, e.v2 as i32]).collect();
    mesh.medges = edges;
}

// ---------------------------------------------------------------------
// Flag / layer -> generic attribute migrations. Each is a no-op when the
// target attribute already exists or the legacy source is absent, and
// removes the attribute again when it would be all-default.
// ---------------------------------------------------------------------

fn set_bool_attr(mesh: &mut Mesh, name: &str, values: Vec<bool>) {
    if values.iter().any(|&v| v) {
        mesh.attributes.insert(name.to_string(), AttributeData::Bool(values));
    } else {
        mesh.attributes.remove(name);
    }
}

pub fn mesh_legacy_sharp_faces_from_flags(mesh: &mut Mesh) {
    if mesh.attributes.contains_key("sharp_face") || mesh.mpolys.is_empty() {
        return;
    }
    let values: Vec<bool> = mesh.mpolys.iter().map(|p| p.flag & ME_SMOOTH == 0).collect();
    set_bool_attr(mesh, "sharp_face", values);
}

pub fn mesh_legacy_face_set_to_generic(mesh: &mut Mesh) {
    if mesh.attributes.contains_key(".sculpt_face_set") {
        return;
    }
    if let Some(face_sets) = mesh.face_sets.take() {
        mesh.attributes
            .insert(".sculpt_face_set".to_string(), AttributeData::Int(face_sets));
    }
}

/// Face maps become boolean face attributes named after the map.
pub fn mesh_legacy_face_map_to_generic(mesh: &mut Mesh) {
    let maps = std::mem::take(&mut mesh.face_maps);
    for (name, membership) in maps {
        mesh.attributes.entry(name).or_insert(AttributeData::Bool(membership));
    }
}

pub fn mesh_legacy_bevel_weight_to_generic(mesh: &mut Mesh) {
    if !mesh.attributes.contains_key("bevel_weight_vert") {
        if let Some(values) = mesh.vert_bweight.take() {
            mesh.attributes.insert("bevel_weight_vert".to_string(), AttributeData::Float(values));
        } else if mesh.cd_flag & ME_CDFLAG_VERT_BWEIGHT != 0 {
            let values: Vec<f32> =
                mesh.mverts.iter().map(|v| f32::from(v.bweight) / 255.0).collect();
            mesh.attributes.insert("bevel_weight_vert".to_string(), AttributeData::Float(values));
        }
    }
    if !mesh.attributes.contains_key("bevel_weight_edge") {
        if let Some(values) = mesh.edge_bweight.take() {
            mesh.attributes.insert("bevel_weight_edge".to_string(), AttributeData::Float(values));
        } else if mesh.cd_flag & ME_CDFLAG_EDGE_BWEIGHT != 0 {
            let values: Vec<f32> =
                mesh.medges.iter().map(|e| f32::from(e.bweight) / 255.0).collect();
            mesh.attributes.insert("bevel_weight_edge".to_string(), AttributeData::Float(values));
        }
    }
}

pub fn mesh_legacy_crease_to_generic(mesh: &mut Mesh) {
    if !mesh.attributes.contains_key("crease_vert") {
        if let Some(values) = mesh.vert_crease.take() {
            mesh.attributes.insert("crease_vert".to_string(), AttributeData::Float(values));
        }
    }
    if !mesh.attributes.contains_key("crease_edge") {
        if let Some(values) = mesh.edge_crease.take() {
            mesh.attributes.insert("crease_edge".to_string(), AttributeData::Float(values));
        } else if mesh.cd_flag & ME_CDFLAG_EDGE_CREASE != 0 {
            let values: Vec<f32> =
                mesh.medges.iter().map(|e| f32::from(e.crease) / 255.0).collect();
            mesh.attributes.insert("crease_edge".to_string(), AttributeData::Float(values));
        }
    }
}

pub fn mesh_legacy_sharp_edges_from_flags(mesh: &mut Mesh) {
    if mesh.attributes.contains_key("sharp_edge") || mesh.medges.is_empty() {
        return;
    }
    let values: Vec<bool> = mesh.medges.iter().map(|e| e.flag & ME_SHARP != 0).collect();
    set_bool_attr(mesh, "sharp_edge", values);
}

pub fn mesh_legacy_uv_seam_from_flags(mesh: &mut Mesh) {
    if mesh.attributes.contains_key(".uv_seam") || mesh.medges.is_empty() {
        return;
    }
    let values: Vec<bool> = mesh.medges.iter().map(|e| e.flag & ME_SEAM != 0).collect();
    set_bool_attr(mesh, ".uv_seam", values);
}

pub fn mesh_legacy_convert_flags_to_hide_layers(mesh: &mut Mesh) {
    if mesh.mverts.is_empty()
        || mesh.attributes.contains_key(".hide_vert")
        || mesh.attributes.contains_key(".hide_edge")
        || mesh.attributes.contains_key(".hide_poly")
    {
        return;
    }
    let hide_vert: Vec<bool> = mesh.mverts.iter().map(|v| v.flag & ME_HIDE != 0).collect();
    set_bool_attr(mesh, ".hide_vert", hide_vert.clone());
    // Edge/face hide derives from hidden verts.
    if !mesh.edges.is_empty() {
        let hide_edge: Vec<bool> = mesh
            .edges
            .iter()
            .map(|e| hide_vert[e[0] as usize] || hide_vert[e[1] as usize])
            .collect();
        set_bool_attr(mesh, ".hide_edge", hide_edge);
    }
    if mesh.faces_num() != 0 {
        let hide_poly: Vec<bool> = (0..mesh.faces_num())
            .map(|face| {
                mesh.corner_verts[mesh.face_range(face)]
                    .iter()
                    .any(|&v| hide_vert[v as usize])
            })
            .collect();
        set_bool_attr(mesh, ".hide_poly", hide_poly);
    }
}

pub fn mesh_legacy_convert_mpoly_to_material_indices(mesh: &mut Mesh) {
    if mesh.mpolys.is_empty() || mesh.attributes.contains_key("material_index") {
        return;
    }
    let values: Vec<i32> = mesh.mpolys.iter().map(|p| i32::from(p.mat_nr)).collect();
    mesh.attributes.insert("material_index".to_string(), AttributeData::Int(values));
}

/// Corner UV layers become generic float2 attributes (flags handled by
/// `mesh_uv_select_to_single_attribute`).
pub fn mesh_legacy_convert_uvs_to_generic(mesh: &mut Mesh) {
    for (name, uvs, _flags) in &mesh.loop_uvs {
        mesh.attributes
            .entry(name.clone())
            .or_insert_with(|| AttributeData::Float2(uvs.clone()));
    }
    for (name, colors) in &mesh.loop_colors {
        mesh.attributes
            .entry(name.clone())
            .or_insert_with(|| AttributeData::ColorByte(colors.clone()));
    }
}

pub fn mesh_legacy_convert_flags_to_selection_layers(mesh: &mut Mesh) {
    if mesh.mverts.is_empty()
        || mesh.attributes.contains_key(".select_vert")
        || mesh.attributes.contains_key(".select_edge")
        || mesh.attributes.contains_key(".select_poly")
    {
        return;
    }
    let select_vert: Vec<bool> = mesh.mverts.iter().map(|v| v.flag & SELECT != 0).collect();
    set_bool_attr(mesh, ".select_vert", select_vert);
    if !mesh.medges.is_empty() {
        // MEdge select was bit 0 of flag_legacy.
        let select_edge: Vec<bool> = mesh.medges.iter().map(|e| e.flag & 1 != 0).collect();
        set_bool_attr(mesh, ".select_edge", select_edge);
    }
    if !mesh.mpolys.is_empty() {
        let select_poly: Vec<bool> =
            mesh.mpolys.iter().map(|p| p.flag & ME_FACE_SEL != 0).collect();
        set_bool_attr(mesh, ".select_poly", select_poly);
    }
}

pub fn mesh_legacy_convert_verts_to_positions(mesh: &mut Mesh) {
    if mesh.mverts.is_empty() || mesh.attributes.contains_key("position") {
        if mesh.positions.is_empty() && !mesh.mverts.is_empty() {
            mesh.positions = mesh.mverts.iter().map(|v| v.co).collect();
        }
        return;
    }
    mesh.positions = mesh.mverts.iter().map(|v| v.co).collect();
    mesh.attributes
        .insert("position".to_string(), AttributeData::Float3(mesh.positions.clone()));
}

pub fn mesh_legacy_convert_edges_to_generic(mesh: &mut Mesh) {
    if mesh.medges.is_empty() {
        return;
    }
    if mesh.edges.is_empty() {
        mesh.edges = mesh.medges.iter().map(|e| [e.v1 as i32, e.v2 as i32]).collect();
    }
    mesh.attributes.entry(".edge_verts".to_string()).or_insert_with(|| {
        AttributeData::Int(mesh.edges.iter().flat_map(|e| [e[0], e[1]]).collect())
    });
}

pub fn mesh_legacy_convert_loops_to_corners(mesh: &mut Mesh) {
    if mesh.mloops.is_empty() {
        return;
    }
    if mesh.corner_verts.is_empty() {
        mesh.corner_verts = mesh.mloops.iter().map(|l| l.v as i32).collect();
        mesh.corner_edges = mesh.mloops.iter().map(|l| l.e as i32).collect();
    }
    mesh.attributes
        .entry(".corner_vert".to_string())
        .or_insert_with(|| AttributeData::Int(mesh.corner_verts.clone()));
    mesh.attributes
        .entry(".corner_edge".to_string())
        .or_insert_with(|| AttributeData::Int(mesh.corner_edges.clone()));
}

/// MPoly loopstart/totloop to face offsets; validates consecutive order.
pub fn mesh_legacy_convert_polys_to_offsets(mesh: &mut Mesh) -> bool {
    if mesh.mpolys.is_empty() {
        return false;
    }
    let mut offsets = Vec::with_capacity(mesh.mpolys.len() + 1);
    let mut expected_start = 0i32;
    let mut ordered = true;
    for poly in &mesh.mpolys {
        if poly.loopstart != expected_start {
            ordered = false;
        }
        offsets.push(poly.loopstart);
        expected_start = poly.loopstart + poly.totloop;
    }
    offsets.push(expected_start);
    mesh.face_offsets = offsets;
    ordered
}

pub fn mesh_sculpt_mask_to_generic(mesh: &mut Mesh) {
    if mesh.attributes.contains_key(".sculpt_mask") {
        return;
    }
    if let Some(mask) = mesh.sculpt_mask.take() {
        mesh.attributes.insert(".sculpt_mask".to_string(), AttributeData::Float(mask));
    }
}

pub fn mesh_freestyle_marks_to_generic(mesh: &mut Mesh) {
    if let Some(marks) = mesh.freestyle_edge_marks.take() {
        let values: Vec<bool> = marks.iter().map(|m| m & FREESTYLE_EDGE_MARK != 0).collect();
        set_bool_attr(mesh, "freestyle_edge", values);
    }
    if let Some(marks) = mesh.freestyle_face_marks.take() {
        let values: Vec<bool> = marks.iter().map(|m| m & FREESTYLE_FACE_MARK != 0).collect();
        set_bool_attr(mesh, "freestyle_face", values);
    }
}

pub fn mesh_skin_to_generic(mesh: &mut Mesh) {
    if let Some(radii) = mesh.skin_radii.take() {
        mesh.attributes
            .entry("skin_modifier_radius".to_string())
            .or_insert(AttributeData::Float2(radii));
    }
    if let Some(flags) = mesh.skin_flags.take() {
        let roots: Vec<bool> = flags.iter().map(|f| f & MVERT_SKIN_ROOT != 0).collect();
        set_bool_attr(mesh, "skin_modifier_root", roots);
        let loose: Vec<bool> = flags.iter().map(|f| f & MVERT_SKIN_LOOSE != 0).collect();
        set_bool_attr(mesh, "skin_modifier_loose", loose);
    }
}

/// Inverse of skin-to-generic for blend write: rebuild legacy arrays.
pub fn mesh_skin_to_legacy(mesh: &mut Mesh) {
    if let Some(AttributeData::Float2(radii)) = mesh.attributes.get("skin_modifier_radius") {
        mesh.skin_radii = Some(radii.clone());
    }
    let root = match mesh.attributes.get("skin_modifier_root") {
        Some(AttributeData::Bool(values)) => values.clone(),
        _ => Vec::new(),
    };
    let loose = match mesh.attributes.get("skin_modifier_loose") {
        Some(AttributeData::Bool(values)) => values.clone(),
        _ => Vec::new(),
    };
    if !root.is_empty() || !loose.is_empty() {
        let count = root.len().max(loose.len());
        mesh.skin_flags = Some(
            (0..count)
                .map(|i| {
                    let mut flag = 0;
                    if root.get(i).copied().unwrap_or(false) {
                        flag |= MVERT_SKIN_ROOT;
                    }
                    if loose.get(i).copied().unwrap_or(false) {
                        flag |= MVERT_SKIN_LOOSE;
                    }
                    flag
                })
                .collect(),
        );
    }
}

pub fn mesh_custom_normals_to_generic(mesh: &mut Mesh) {
    if mesh.attributes.contains_key("custom_normal") {
        return;
    }
    if let Some(normals) = mesh.custom_normals.take() {
        let values: Vec<i32> = normals.iter().flat_map(|n| [i32::from(n[0]), i32::from(n[1])]).collect();
        mesh.attributes.insert("custom_normal".to_string(), AttributeData::Int(values));
    }
}

/// Merge per-UV-layer select/pin flags into single corner attributes
/// (`.uv_select_vert`, `.uv_select_edge`, `.uv_pin` style booleans).
pub fn mesh_uv_select_to_single_attribute(mesh: &mut Mesh) {
    let mut vert_sel: Vec<bool> = Vec::new();
    let mut edge_sel: Vec<bool> = Vec::new();
    let mut pinned: Vec<bool> = Vec::new();
    for (_, _, flags) in &mesh.loop_uvs {
        if vert_sel.is_empty() {
            vert_sel = flags.iter().map(|f| f & MLOOPUV_VERTSEL != 0).collect();
            edge_sel = flags.iter().map(|f| f & MLOOPUV_EDGESEL != 0).collect();
            pinned = flags.iter().map(|f| f & MLOOPUV_PINNED != 0).collect();
        } else {
            for (i, flag) in flags.iter().enumerate() {
                if i < vert_sel.len() {
                    vert_sel[i] |= flag & MLOOPUV_VERTSEL != 0;
                    edge_sel[i] |= flag & MLOOPUV_EDGESEL != 0;
                    pinned[i] |= flag & MLOOPUV_PINNED != 0;
                }
            }
        }
    }
    if !vert_sel.is_empty() {
        set_bool_attr(mesh, ".uv_select_vert", vert_sel);
        set_bool_attr(mesh, ".uv_select_edge", edge_sel);
        set_bool_attr(mesh, ".uv_pin", pinned);
    }
}

/// Full legacy-to-generic pass in upstream order.
pub fn mesh_legacy_convert_all(mesh: &mut Mesh) {
    mesh_do_versions_cd_flag_init(mesh);
    mesh_legacy_convert_verts_to_positions(mesh);
    mesh_legacy_convert_edges_to_generic(mesh);
    mesh_legacy_convert_polys_to_offsets(mesh);
    mesh_legacy_convert_loops_to_corners(mesh);
    mesh_legacy_sharp_faces_from_flags(mesh);
    mesh_legacy_sharp_edges_from_flags(mesh);
    mesh_legacy_uv_seam_from_flags(mesh);
    mesh_legacy_convert_flags_to_hide_layers(mesh);
    mesh_legacy_convert_flags_to_selection_layers(mesh);
    mesh_legacy_convert_mpoly_to_material_indices(mesh);
    mesh_legacy_convert_uvs_to_generic(mesh);
    mesh_legacy_bevel_weight_to_generic(mesh);
    mesh_legacy_crease_to_generic(mesh);
    mesh_legacy_face_set_to_generic(mesh);
    mesh_legacy_face_map_to_generic(mesh);
    mesh_sculpt_mask_to_generic(mesh);
    mesh_freestyle_marks_to_generic(mesh);
    mesh_skin_to_generic(mesh);
    mesh_custom_normals_to_generic(mesh);
    mesh_uv_select_to_single_attribute(mesh);
}

/// Whether a mesh looks like it needs the auto-smooth conversion: legacy
/// smooth faces present and no sharp_face attribute yet. (Node-tree and
/// modifier creation in Main is out of scope here.)
pub fn mesh_needs_auto_smooth_convert(mesh: &Mesh) -> bool {
    !mesh.attributes.contains_key("sharp_face")
        && mesh.mpolys.iter().any(|p| p.flag & ME_SMOOTH != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy_quad() -> Mesh {
        Mesh {
            mverts: vec![
                MVert { co: [0.0, 0.0, 0.0], flag: SELECT, bweight: 0 },
                MVert { co: [1.0, 0.0, 0.0], flag: 0, bweight: 0 },
                MVert { co: [1.0, 1.0, 0.0], flag: ME_HIDE, bweight: 0 },
                MVert { co: [0.0, 1.0, 0.0], flag: 0, bweight: 0 },
            ],
            medges: vec![
                MEdge { v1: 0, v2: 1, flag: ME_SEAM, ..Default::default() },
                MEdge { v1: 1, v2: 2, flag: ME_SHARP, ..Default::default() },
                MEdge { v1: 2, v2: 3, ..Default::default() },
                MEdge { v1: 3, v2: 0, ..Default::default() },
            ],
            mpolys: vec![MPoly { loopstart: 0, totloop: 4, mat_nr: 3, flag: ME_SMOOTH | ME_FACE_SEL }],
            mloops: vec![
                MLoop { v: 0, e: 0 },
                MLoop { v: 1, e: 1 },
                MLoop { v: 2, e: 2 },
                MLoop { v: 3, e: 3 },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn full_legacy_conversion() {
        let mut mesh = legacy_quad();
        mesh_legacy_convert_all(&mut mesh);
        assert_eq!(mesh.positions.len(), 4);
        assert_eq!(mesh.face_offsets, vec![0, 4]);
        assert_eq!(mesh.corner_verts, vec![0, 1, 2, 3]);
        assert_eq!(
            mesh.attributes.get("material_index"),
            Some(&AttributeData::Int(vec![3]))
        );
        // Smooth face -> no sharp_face attribute.
        assert!(!mesh.attributes.contains_key("sharp_face"));
        assert_eq!(
            mesh.attributes.get(".uv_seam"),
            Some(&AttributeData::Bool(vec![true, false, false, false]))
        );
        assert_eq!(
            mesh.attributes.get("sharp_edge"),
            Some(&AttributeData::Bool(vec![false, true, false, false]))
        );
        assert_eq!(
            mesh.attributes.get(".hide_vert"),
            Some(&AttributeData::Bool(vec![false, false, true, false]))
        );
        assert_eq!(
            mesh.attributes.get(".select_poly"),
            Some(&AttributeData::Bool(vec![true]))
        );
    }

    #[test]
    fn mface_to_poly_and_back() {
        let mut mesh = Mesh {
            positions: vec![[0.0; 3]; 4],
            mfaces: vec![
                MFace { v1: 0, v2: 1, v3: 2, v4: 3, mat_nr: 1, flag: ME_SMOOTH, ..Default::default() },
                MFace { v1: 0, v2: 3, v3: 0, v4: 0, ..Default::default() }, // loose edge
            ],
            ..Default::default()
        };
        let faces = convert_mfaces_to_mpolys(&mut mesh);
        assert_eq!(faces, 1);
        assert_eq!(mesh.face_offsets, vec![0, 4]);
        assert_eq!(mesh.edges.len(), 4);
        mesh_tessface_calc(&mut mesh);
        assert_eq!(mesh.mfaces.len(), 1);
        assert_eq!(mesh.mfaces[0].corner_count(), 4);
        assert_eq!(mesh.mface_to_poly, vec![0]);
    }

    #[test]
    fn mface_validate_repairs_and_rejects() {
        // Duplicate v3==v4 collapses quad to triangle.
        let mut face = MFace { v1: 1, v2: 2, v3: 3, v4: 3, ..Default::default() };
        let (nr, _) = mesh_mface_index_validate(&mut face, 4);
        assert_eq!(nr, 3);
        assert_eq!(face.v4, 0);
        // Bow-tie rejected.
        let mut bowtie = MFace { v1: 1, v2: 2, v3: 1, v4: 3, ..Default::default() };
        let (nr, _) = mesh_mface_index_validate(&mut bowtie, 4);
        assert_eq!(nr, 0);
        // Zero in v3 of a triangle rotates away.
        let mut tri = MFace { v1: 1, v2: 2, v3: 0, v4: 0, ..Default::default() };
        let (nr, swap) = mesh_mface_index_validate(&mut tri, 3);
        assert_eq!(nr, 3);
        assert_eq!(tri.v3, 1);
        assert_eq!(swap, Some([1, 2, 0, 3]));
    }

    #[test]
    fn strip_loose_and_cd_flag() {
        let mut mesh = Mesh {
            mfaces: vec![
                MFace { v1: 0, v2: 1, v3: 0, v4: 0, ..Default::default() },
                MFace { v1: 0, v2: 1, v3: 2, v4: 0, ..Default::default() },
            ],
            mverts: vec![MVert { bweight: 5, ..Default::default() }],
            medges: vec![MEdge { crease: 9, ..Default::default() }],
            ..Default::default()
        };
        mesh_strip_loose_faces(&mut mesh);
        assert_eq!(mesh.mfaces.len(), 1);
        mesh_do_versions_cd_flag_init(&mut mesh);
        assert_eq!(
            mesh.cd_flag,
            ME_CDFLAG_VERT_BWEIGHT | ME_CDFLAG_EDGE_CREASE
        );
    }

    #[test]
    fn skin_round_trip() {
        let mut mesh = Mesh {
            skin_radii: Some(vec![[0.25, 0.25], [0.5, 0.5]]),
            skin_flags: Some(vec![MVERT_SKIN_ROOT, MVERT_SKIN_LOOSE]),
            ..Default::default()
        };
        mesh_skin_to_generic(&mut mesh);
        assert!(mesh.attributes.contains_key("skin_modifier_radius"));
        mesh_skin_to_legacy(&mut mesh);
        assert_eq!(mesh.skin_flags, Some(vec![MVERT_SKIN_ROOT, MVERT_SKIN_LOOSE]));
    }
}
