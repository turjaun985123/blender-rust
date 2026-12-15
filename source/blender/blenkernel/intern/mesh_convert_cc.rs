//! Conversions between mesh and other geometry: curve display lists to
//! mesh, mesh boundary/loose edges to curve polylines, mesh <-> point
//! cloud attribute transfer, object-type dispatch for "mesh from object",
//! and moving an evaluated (nomain) mesh into a Main mesh / shape key.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_convert.cc";
pub const ORIGINAL_LINES: usize = 1227;
pub const STATUS: &str = "written-partial: depsgraph evaluation, curve bevel/taper displist generation, metaball polygonization, subdivision wrapper and Main/ID user-count management are caller responsibilities represented by input enums/structs; generic attribute copy is a local typed map";

use std::collections::BTreeMap;

pub type Vec3 = [f32; 3];

// DispList types/flags verified against BKE_displist.h.
pub const DL_POLY: i32 = 0;
pub const DL_SEGM: i32 = 1;
pub const DL_SURF: i32 = 2;
pub const DL_INDEX3: i32 = 4;
pub const DL_VERTS: i32 = 7;
pub const DL_CYCL_U: i32 = 1 << 0;
pub const DL_CYCL_V: i32 = 1 << 1;
// Curve/Nurb flags verified against DNA_curve_enums.h.
pub const CU_TEXSPACE_FLAG_AUTO: u8 = 1 << 0;
pub const CU_SMOOTH: i32 = 1 << 0;
pub const CU_NURB_CYCLIC: i16 = 1 << 0;
pub const CU_NURB_ENDPOINT: i16 = 1 << 1;
/// BezTriple select flag (DNA_curve_enums.h BEZT_FLAG_SELECT).
pub const SELECT: u8 = 1 << 0;

/// One evaluated curve display list.
#[derive(Clone, Debug, Default)]
pub struct DispList {
    pub kind: i32,
    /// Points per part (nr) and number of parts.
    pub nr: usize,
    pub parts: usize,
    pub flag: i32,
    /// Runtime flags; CU_SMOOTH marks smooth shading.
    pub rt: i32,
    /// Material index for generated faces.
    pub col: i32,
    pub verts: Vec<Vec3>,
    /// Triangle indices for DL_INDEX3.
    pub index: Vec<i32>,
}

#[derive(Clone, Debug, Default)]
pub struct CurveSettings {
    /// True when 2D fill is on (DL_INDEX3 carries the fill instead).
    pub do_2d_fill: bool,
    pub is_surface_object: bool,
    pub texspace_flag: u8,
    pub texspace_location: Vec3,
    pub texspace_size: Vec3,
    pub materials: Vec<Option<String>>,
}

/// Local mesh (duplicated neighbour type).
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub name: String,
    pub positions: Vec<Vec3>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub material_indices: Vec<i32>,
    pub sharp_faces: Vec<bool>,
    /// Active/default UV map ("UVMap" from curve conversion).
    pub uv_map: Vec<[f32; 2]>,
    pub active_uv_map: Option<String>,
    pub default_uv_map: Option<String>,
    pub texspace_flag: u8,
    pub texspace_location: Vec3,
    pub texspace_size: Vec3,
    pub materials: Vec<Option<String>>,
    pub act_face: i32,
    /// Named point-domain attributes for point-cloud transfer.
    pub point_attributes: BTreeMap<String, AttributeData>,
    pub select_vert: Option<Vec<bool>>,
    /// Shape-key layers moved in from evaluation, by uid.
    pub shape_key_layers: Vec<(i32, String, Vec<Vec3>)>,
    pub loose_verts_none: bool,
    pub loose_edges_none: bool,
    pub no_overlapping_topology: bool,
}

impl Mesh {
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    fn face_range(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face] as usize..self.face_offsets[face + 1] as usize
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttributeData {
    Bool(Vec<bool>),
    Float(Vec<f32>),
    Float3(Vec<Vec3>),
    Int(Vec<i32>),
}

/// Rebuild edges from faces (keeping existing loose edges first when
/// `keep_loose` semantics apply upstream via mesh_calc_edges).
fn calc_edges_from_faces(mesh: &mut Mesh) {
    let mut edges: Vec<[i32; 2]> = Vec::new();
    let mut lookup: std::collections::HashMap<(i32, i32), i32> = std::collections::HashMap::new();
    mesh.corner_edges = vec![0; mesh.corner_verts.len()];
    for face in 0..mesh.faces_num() {
        let range = mesh.face_range(face);
        let size = range.end - range.start;
        for i in 0..size {
            let a = mesh.corner_verts[range.start + i];
            let b = mesh.corner_verts[range.start + (i + 1) % size];
            let key = if a < b { (a, b) } else { (b, a) };
            let edge = *lookup.entry(key).or_insert_with(|| {
                edges.push([a, b]);
                (edges.len() - 1) as i32
            });
            mesh.corner_edges[range.start + i] = edge;
        }
    }
    // Preserve pre-existing loose edges not used by faces.
    let used: std::collections::HashSet<(i32, i32)> = lookup.keys().copied().collect();
    for edge in &mesh.edges {
        let key = if edge[0] < edge[1] { (edge[0], edge[1]) } else { (edge[1], edge[0]) };
        if !used.contains(&key) {
            edges.push(*edge);
        }
    }
    mesh.edges = edges;
}

/// `mesh_nurbs_displist_to_mesh`: segments/polylines become edges,
/// DL_INDEX3 becomes triangles, DL_SURF grids become quads, with a UVMap
/// and material/sharp-face data per generated face.
pub fn mesh_nurbs_displist_to_mesh(curve: &CurveSettings, dispbase: &[DispList]) -> Mesh {
    let conv_polys = !curve.do_2d_fill || curve.is_surface_object;
    // Count first, mirroring upstream allocation sizing.
    let (mut totvert, mut totedge, mut faces_num, mut totloop) = (0usize, 0usize, 0usize, 0usize);
    for dl in dispbase {
        match dl.kind {
            DL_SEGM => {
                totvert += dl.parts * dl.nr;
                totedge += dl.parts * dl.nr.saturating_sub(1);
            }
            DL_POLY if conv_polys => {
                totvert += dl.parts * dl.nr;
                totedge += dl.parts * dl.nr;
            }
            DL_SURF if dl.parts != 0 => {
                totvert += dl.parts * dl.nr;
                let tot = ((if dl.flag & DL_CYCL_U != 0 { 1 } else { 0 }) + dl.nr.saturating_sub(1))
                    * ((if dl.flag & DL_CYCL_V != 0 { 1 } else { 0 }) + dl.parts.saturating_sub(1));
                faces_num += tot;
                totloop += tot * 4;
            }
            DL_INDEX3 => {
                totvert += dl.nr;
                faces_num += dl.parts;
                totloop += dl.parts * 3;
            }
            _ => {}
        }
    }
    let mut mesh = Mesh {
        face_offsets: vec![0],
        texspace_size: [1.0; 3],
        act_face: -1,
        ..Default::default()
    };
    if totvert == 0 {
        return mesh;
    }
    mesh.positions.reserve(totvert);
    mesh.edges.reserve(totedge);
    mesh.corner_verts.reserve(totloop);
    mesh.uv_map.reserve(totloop);
    mesh.active_uv_map = Some("UVMap".to_string());
    mesh.default_uv_map = Some("UVMap".to_string());
    let _ = faces_num;

    for dl in dispbase {
        let is_smooth = dl.rt & CU_SMOOTH != 0;
        match dl.kind {
            DL_SEGM | DL_POLY => {
                if dl.kind == DL_POLY && !conv_polys {
                    continue;
                }
                let startvert = mesh.positions.len() as i32;
                mesh.positions.extend_from_slice(&dl.verts[..(dl.parts * dl.nr).min(dl.verts.len())]);
                for part in 0..dl.parts {
                    let ofs = (part * dl.nr) as i32;
                    if dl.kind == DL_SEGM {
                        for b in 1..dl.nr {
                            mesh.edges.push([
                                startvert + ofs + b as i32 - 1,
                                startvert + ofs + b as i32,
                            ]);
                        }
                    } else {
                        for b in 0..dl.nr {
                            let next = if b == dl.nr - 1 { 0 } else { b + 1 };
                            mesh.edges.push([
                                startvert + ofs + b as i32,
                                startvert + ofs + next as i32,
                            ]);
                        }
                    }
                }
            }
            DL_INDEX3 => {
                let startvert = mesh.positions.len() as i32;
                mesh.positions.extend_from_slice(&dl.verts[..dl.nr.min(dl.verts.len())]);
                for part in 0..dl.parts {
                    let index = &dl.index[part * 3..part * 3 + 3];
                    // Winding flips: (0, 2, 1).
                    let corners = [
                        startvert + index[0],
                        startvert + index[2],
                        startvert + index[1],
                    ];
                    for &corner in &corners {
                        mesh.corner_verts.push(corner);
                        let u = if dl.nr > 1 {
                            (corner - startvert) as f32 / (dl.nr - 1) as f32
                        } else {
                            0.0
                        };
                        mesh.uv_map.push([u, 0.0]);
                    }
                    mesh.face_offsets.push(mesh.corner_verts.len() as i32);
                    mesh.material_indices.push(dl.col);
                    mesh.sharp_faces.push(!is_smooth);
                }
            }
            DL_SURF => {
                let startvert = mesh.positions.len() as i32;
                mesh.positions
                    .extend_from_slice(&dl.verts[..(dl.parts * dl.nr).min(dl.verts.len())]);
                let nr = dl.nr as i32;
                for a in 0..dl.parts as i32 {
                    if dl.flag & DL_CYCL_V == 0 && a == dl.parts as i32 - 1 {
                        break;
                    }
                    let (mut p1, mut p2, mut p3, mut p4, mut b);
                    if dl.flag & DL_CYCL_U != 0 {
                        p1 = startvert + nr * a;
                        p2 = p1 + nr - 1;
                        p3 = p1 + nr;
                        p4 = p2 + nr;
                        b = 0;
                    } else {
                        p2 = startvert + nr * a;
                        p1 = p2 + 1;
                        p4 = p2 + nr;
                        p3 = p1 + nr;
                        b = 1;
                    }
                    if dl.flag & DL_CYCL_V != 0 && a == dl.parts as i32 - 1 {
                        p3 -= dl.parts as i32 * nr;
                        p4 -= dl.parts as i32 * nr;
                    }
                    while b < nr {
                        let corners = [p1, p3, p4, p2];
                        let mut orco_u = dl.nr as i32 - 1;
                        let mut orco_v = dl.parts as i32 - 1;
                        if dl.flag & DL_CYCL_U != 0 {
                            orco_u += 1;
                            if dl.flag & DL_CYCL_V != 0 {
                                orco_v += 1;
                            }
                        } else if dl.flag & DL_CYCL_V != 0 {
                            orco_v += 1;
                        }
                        for (i, &corner) in corners.iter().enumerate() {
                            mesh.corner_verts.push(corner);
                            let v = corner - startvert;
                            let mut uv = [
                                (v / nr) as f32 / orco_v.max(1) as f32,
                                (v % nr) as f32 / orco_u.max(1) as f32,
                            ];
                            if (i == 1 || i == 2) && uv[0] == 0.0 {
                                uv[0] = 1.0;
                            }
                            if (i == 0 || i == 1) && uv[1] == 0.0 {
                                uv[1] = 1.0;
                            }
                            mesh.uv_map.push(uv);
                        }
                        mesh.face_offsets.push(mesh.corner_verts.len() as i32);
                        mesh.material_indices.push(dl.col);
                        mesh.sharp_faces.push(!is_smooth);
                        p4 = p3;
                        p3 += 1;
                        p2 = p1;
                        p1 += 1;
                        b += 1;
                    }
                }
            }
            _ => {}
        }
    }
    mesh.corner_edges = vec![0; mesh.corner_verts.len()];
    if mesh.faces_num() != 0 {
        calc_edges_from_faces(&mut mesh);
    }
    mesh
}

fn mesh_copy_texture_space_from_curve_type(curve: &CurveSettings, mesh: &mut Mesh) {
    mesh.texspace_flag = curve.texspace_flag & !CU_TEXSPACE_FLAG_AUTO;
    mesh.texspace_location = curve.texspace_location;
    mesh.texspace_size = curve.texspace_size;
}

pub fn mesh_new_nomain_from_curve_displist(curve: &CurveSettings, dispbase: &[DispList]) -> Mesh {
    let mut mesh = mesh_nurbs_displist_to_mesh(curve, dispbase);
    mesh_copy_texture_space_from_curve_type(curve, &mut mesh);
    mesh.materials = curve.materials.clone();
    mesh
}

/// One polyline spline produced from mesh edges.
#[derive(Clone, Debug, PartialEq)]
pub struct NurbPolyline {
    pub points: Vec<Vec3>,
    pub closed: bool,
    pub order_u: i32,
    pub flag_u: i16,
    pub resolution_u: i32,
    /// Per-point select flag / radius / weight (all set upstream).
    pub point_flags: Vec<u8>,
}

/// `BKE_mesh_to_curve_nurblist`: collect edges used by exactly
/// `edge_users_test` faces (0 = loose, 1 = boundary) and chain them into
/// polylines by extending either end.
pub fn mesh_to_curve_nurblist(mesh: &Mesh, edge_users_test: i32) -> Vec<NurbPolyline> {
    let mut edge_users = vec![0i32; mesh.edges.len()];
    for face in 0..mesh.faces_num() {
        for corner in mesh.face_range(face) {
            let edge = mesh.corner_edges[corner];
            if edge >= 0 && (edge as usize) < edge_users.len() {
                edge_users[edge as usize] += 1;
            }
        }
    }
    let mut remaining: Vec<[i32; 2]> = mesh
        .edges
        .iter()
        .enumerate()
        .filter(|(i, _)| edge_users[*i] == edge_users_test)
        .map(|(_, edge)| *edge)
        .collect();

    let mut nurbs = Vec::new();
    while let Some(first) = remaining.pop() {
        let mut polyline: Vec<i32> = vec![first[0], first[1]];
        let mut start_vert = first[0];
        let mut end_vert = first[1];
        let mut ok = true;
        while ok {
            ok = false;
            let mut i = remaining.len();
            while i > 0 {
                i -= 1;
                let edge = remaining[i];
                if edge[0] == end_vert {
                    end_vert = edge[1];
                    polyline.push(end_vert);
                } else if edge[1] == end_vert {
                    end_vert = edge[0];
                    polyline.push(end_vert);
                } else if edge[0] == start_vert {
                    start_vert = edge[1];
                    polyline.insert(0, start_vert);
                } else if edge[1] == start_vert {
                    start_vert = edge[0];
                    polyline.insert(0, start_vert);
                } else {
                    continue;
                }
                remaining.remove(i);
                ok = true;
            }
        }
        let closed = start_vert == end_vert;
        if closed {
            polyline.pop();
        }
        nurbs.push(NurbPolyline {
            points: polyline.iter().map(|&v| mesh.positions[v as usize]).collect(),
            closed,
            order_u: 4,
            flag_u: CU_NURB_ENDPOINT | if closed { CU_NURB_CYCLIC } else { 0 },
            resolution_u: 12,
            point_flags: vec![SELECT; polyline.len()],
        });
    }
    nurbs
}

/// `BKE_mesh_to_curve` core: loose edges first, then boundary edges.
/// `None` when no polylines exist (object stays a mesh upstream).
pub fn mesh_to_curve(mesh: &Mesh) -> Option<Vec<NurbPolyline>> {
    let mut nurbs = mesh_to_curve_nurblist(mesh, 0);
    nurbs.extend(mesh_to_curve_nurblist(mesh, 1));
    if nurbs.is_empty() { None } else { Some(nurbs) }
}

#[derive(Clone, Debug, Default)]
pub struct PointCloud {
    pub positions: Vec<Vec3>,
    pub attributes: BTreeMap<String, AttributeData>,
    pub selection: Option<Vec<bool>>,
    pub materials: Vec<Option<String>>,
}

/// `BKE_mesh_to_pointcloud`: point attributes copy across (selection
/// attributes renamed `.select_vert` -> `.selection`).
pub fn mesh_to_pointcloud(mesh: &Mesh) -> PointCloud {
    let mut cloud = PointCloud {
        positions: mesh.positions.clone(),
        materials: mesh.materials.clone(),
        ..Default::default()
    };
    for (name, data) in &mesh.point_attributes {
        if matches!(name.as_str(), ".select_vert" | ".select_edge" | ".select_poly") {
            continue;
        }
        cloud.attributes.insert(name.clone(), data.clone());
    }
    cloud.selection = mesh.select_vert.clone();
    cloud
}

/// `BKE_pointcloud_to_mesh`: inverse transfer.
pub fn pointcloud_to_mesh(cloud: &PointCloud) -> Mesh {
    let mut mesh = Mesh {
        positions: cloud.positions.clone(),
        face_offsets: vec![0],
        materials: cloud.materials.clone(),
        act_face: -1,
        ..Default::default()
    };
    for (name, data) in &cloud.attributes {
        if name == ".selection" {
            continue;
        }
        mesh.point_attributes.insert(name.clone(), data.clone());
    }
    mesh.select_vert = cloud.selection.clone();
    mesh
}

/// Object kinds `BKE_mesh_new_from_object` dispatches on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    Font,
    CurvesLegacy,
    Surface,
    Metaball,
    Mesh,
    Other,
}

/// Inputs already evaluated by the caller (depsgraph work upstream).
pub enum EvaluatedGeometry {
    Mesh(Mesh),
    CurveDisplist(CurveSettings, Vec<DispList>),
    /// Curves geometry converted to wire edges (positions + edge pairs).
    WireCurves(Vec<Vec3>, Vec<[i32; 2]>),
    Empty,
}

/// `BKE_mesh_new_from_object` dispatch: curve-like objects convert their
/// display list / wire curves, metaballs use the evaluated mesh (empty
/// when unevaluated), meshes copy. Object material-slot overrides apply
/// last. Returns `None` for non-geometry objects.
pub fn mesh_new_from_object(
    kind: ObjectKind,
    evaluated: EvaluatedGeometry,
    object_material_overrides: &[Option<String>],
    object_matbits: &[bool],
) -> Option<Mesh> {
    let mut mesh = match (kind, evaluated) {
        (ObjectKind::Font | ObjectKind::CurvesLegacy | ObjectKind::Surface, EvaluatedGeometry::Mesh(mesh)) => mesh,
        (ObjectKind::Font | ObjectKind::CurvesLegacy | ObjectKind::Surface, EvaluatedGeometry::CurveDisplist(curve, disp)) => {
            mesh_new_nomain_from_curve_displist(&curve, &disp)
        }
        (ObjectKind::Font | ObjectKind::CurvesLegacy | ObjectKind::Surface, EvaluatedGeometry::WireCurves(positions, edges)) => {
            Mesh { positions, edges, face_offsets: vec![0], act_face: -1, ..Default::default() }
        }
        (ObjectKind::Metaball, EvaluatedGeometry::Mesh(mesh)) => mesh,
        (ObjectKind::Metaball, _) => Mesh { face_offsets: vec![0], act_face: -1, ..Default::default() },
        (ObjectKind::Mesh, EvaluatedGeometry::Mesh(mesh)) => mesh,
        (ObjectKind::Mesh, _) => return None,
        (ObjectKind::Other, _) => return None,
        _ => return None,
    };
    let slots = mesh.materials.len().min(object_material_overrides.len());
    for i in 0..slots {
        if object_matbits.get(i).copied().unwrap_or(false) {
            mesh.materials[i] = object_material_overrides[i].clone();
        }
    }
    Some(mesh)
}

#[derive(Clone, Debug)]
pub struct KeyBlock {
    pub uid: i32,
    pub name: String,
    pub coords: Vec<Vec3>,
}

fn keyblock_ensure_from_uid<'a>(blocks: &'a mut Vec<KeyBlock>, uid: i32, name: &str) -> &'a mut KeyBlock {
    if let Some(pos) = blocks.iter().position(|kb| kb.uid == uid) {
        return &mut blocks[pos];
    }
    blocks.push(KeyBlock { uid, name: name.to_string(), coords: Vec::new() });
    blocks.last_mut().unwrap()
}

/// Move evaluated shape-key layers into key blocks; the active block takes
/// current positions. Blocks missing data are zero-filled at mesh size.
pub fn move_shapekey_layers_to_keyblocks(
    mesh: &Mesh,
    blocks: &mut Vec<KeyBlock>,
    active_uid: i32,
) {
    for (uid, name, coords) in &mesh.shape_key_layers {
        let kb = keyblock_ensure_from_uid(blocks, *uid, name);
        kb.coords = if *uid == active_uid {
            mesh.positions.clone()
        } else {
            coords.clone()
        };
    }
    for kb in blocks.iter_mut() {
        if kb.coords.len() != mesh.positions.len() {
            kb.coords = vec![[0.0; 3]; mesh.positions.len()];
        }
    }
}

/// `BKE_mesh_nomain_to_mesh`: replace `dst` geometry/metadata with `src`,
/// preserving dst materials and (optionally) processing shape keys.
/// Returns an error string when shape keys were lost to a vert-count
/// change, mirroring the upstream warning + key removal.
pub fn mesh_nomain_to_mesh(
    src: Mesh,
    dst: &mut Mesh,
    key_blocks: Option<&mut Vec<KeyBlock>>,
    active_key_uid: i32,
    process_shape_keys: bool,
) -> Option<String> {
    let verts_num_changed = dst.positions.len() != src.positions.len();
    let materials = dst.materials.clone();
    let name = dst.name.clone();
    let act_face = if src.act_face >= 0 && (src.act_face as usize) < src.faces_num() {
        src.act_face
    } else {
        -1
    };
    let hints = (src.loose_verts_none, src.loose_edges_none, src.no_overlapping_topology);
    *dst = src;
    dst.materials = materials;
    dst.name = name;
    dst.act_face = act_face;
    dst.loose_verts_none = hints.0;
    dst.loose_edges_none = hints.1;
    dst.no_overlapping_topology = hints.2;

    if process_shape_keys {
        if let Some(blocks) = key_blocks {
            if !dst.shape_key_layers.is_empty() {
                let mesh_snapshot = dst.clone();
                move_shapekey_layers_to_keyblocks(&mesh_snapshot, blocks, active_key_uid);
            } else if verts_num_changed {
                blocks.clear();
                return Some("Shape key data lost when replacing mesh".to_string());
            }
        }
    }
    None
}

/// `BKE_mesh_nomain_to_meshkey`: copy positions into a key block when
/// vertex counts match.
pub fn mesh_nomain_to_meshkey(src: &Mesh, dst: &Mesh, kb: &mut KeyBlock) {
    if src.positions.is_empty()
        || dst.positions.is_empty()
        || dst.positions.len() != src.positions.len()
    {
        return;
    }
    kb.coords = src.positions.clone();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segm() -> DispList {
        DispList {
            kind: DL_SEGM,
            nr: 3,
            parts: 1,
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            ..Default::default()
        }
    }

    #[test]
    fn displist_segments_and_triangles() {
        let curve = CurveSettings::default();
        let mesh = mesh_nurbs_displist_to_mesh(&curve, &[segm()]);
        assert_eq!(mesh.positions.len(), 3);
        assert_eq!(mesh.edges, vec![[0, 1], [1, 2]]);
        assert_eq!(mesh.faces_num(), 0);

        let tri = DispList {
            kind: DL_INDEX3,
            nr: 3,
            parts: 1,
            col: 2,
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            index: vec![0, 1, 2],
            ..Default::default()
        };
        let mesh = mesh_nurbs_displist_to_mesh(&curve, &[tri]);
        assert_eq!(mesh.corner_verts, vec![0, 2, 1]); // flipped winding
        assert_eq!(mesh.material_indices, vec![2]);
        assert_eq!(mesh.sharp_faces, vec![true]);
        assert_eq!(mesh.edges.len(), 3);
    }

    #[test]
    fn displist_surface_grid() {
        let curve = CurveSettings { is_surface_object: true, ..Default::default() };
        let surf = DispList {
            kind: DL_SURF,
            nr: 2,
            parts: 2,
            rt: CU_SMOOTH,
            verts: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [1.0, 1.0, 0.0],
            ],
            ..Default::default()
        };
        let mesh = mesh_nurbs_displist_to_mesh(&curve, &[surf]);
        assert_eq!(mesh.faces_num(), 1);
        assert_eq!(mesh.corner_verts.len(), 4);
        assert_eq!(mesh.sharp_faces, vec![false]);
        assert_eq!(mesh.uv_map.len(), 4);
    }

    #[test]
    fn mesh_to_curve_chains_boundary() {
        // Single quad: all 4 edges are boundary, forming a closed loop.
        let mesh = Mesh {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0]],
            face_offsets: vec![0, 4],
            corner_verts: vec![0, 1, 2, 3],
            corner_edges: vec![0, 1, 2, 3],
            ..Default::default()
        };
        let nurbs = mesh_to_curve(&mesh).expect("polylines");
        assert_eq!(nurbs.len(), 1);
        assert!(nurbs[0].closed);
        assert_eq!(nurbs[0].points.len(), 4);
        assert_eq!(nurbs[0].flag_u, CU_NURB_ENDPOINT | CU_NURB_CYCLIC);
    }

    #[test]
    fn pointcloud_round_trip() {
        let mut mesh = Mesh {
            positions: vec![[0.0; 3], [1.0, 0.0, 0.0]],
            face_offsets: vec![0],
            select_vert: Some(vec![true, false]),
            ..Default::default()
        };
        mesh.point_attributes
            .insert("radius".to_string(), AttributeData::Float(vec![0.5, 0.25]));
        let cloud = mesh_to_pointcloud(&mesh);
        assert_eq!(cloud.selection, Some(vec![true, false]));
        let back = pointcloud_to_mesh(&cloud);
        assert_eq!(back.positions, mesh.positions);
        assert_eq!(back.select_vert, Some(vec![true, false]));
        assert!(back.point_attributes.contains_key("radius"));
    }

    #[test]
    fn nomain_to_mesh_preserves_materials_and_keys() {
        let mut dst = Mesh {
            name: "Main".to_string(),
            positions: vec![[0.0; 3]],
            face_offsets: vec![0],
            materials: vec![Some("Mat".to_string())],
            ..Default::default()
        };
        let mut src = Mesh {
            positions: vec![[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            face_offsets: vec![0],
            act_face: 5,
            ..Default::default()
        };
        src.shape_key_layers = vec![(7, "Basis".to_string(), vec![[0.0; 3], [0.0; 3]])];
        let mut blocks = vec![KeyBlock { uid: 7, name: "Basis".to_string(), coords: vec![] }];
        let warning = mesh_nomain_to_mesh(src, &mut dst, Some(&mut blocks), 7, true);
        assert_eq!(warning, None);
        assert_eq!(dst.name, "Main");
        assert_eq!(dst.materials, vec![Some("Mat".to_string())]);
        assert_eq!(dst.act_face, -1);
        assert_eq!(blocks[0].coords, dst.positions); // active block = positions
    }
}
