// Rust port of upstream Blender file
// `source/blender/blenkernel/intern/editmesh.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
// EditMesh lifecycle (create/copy/free), BMesh access rules for
// original vs evaluated meshes, shape-key position selection,
// vertex-reference remapping for parent/hook users, looptri
// tessellation, and cage/deformed coordinate gathering.
// Omissions: depsgraph evaluation and modifier stacks are reduced
// to caller-supplied evaluated/cage meshes and flags; tessellation
// is fan triangulation (upstream uses ear-clipping with partial
// updates); loop-normal spaces are a dirty flag, not real lnorspace.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/editmesh.cc";
pub const ORIGINAL_LINES: u32 = 389;
pub const STATUS: &str = "written-partial";

pub type Float3 = [f32; 3];

pub const ID_TAG_NO_MAIN: u32 = 1 << 9;
pub const ID_TAG_COPIED_ON_EVAL: u32 = 1 << 10;

pub const ME_WRAPPER_TYPE_MDATA: i32 = 0;
pub const ME_WRAPPER_TYPE_BMESH: i32 = 1;
pub const ME_WRAPPER_TYPE_SUBD: i32 = 2;

pub const PARVERT1: i32 = 5;
pub const PARVERT3: i32 = 7;

/// Local BMesh stand-in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BMesh {
    pub vert_coords: Vec<Float3>,
    pub faces: Vec<Vec<usize>>,
    pub shapenr: i32,
    pub lnorspace_dirty: bool,
}

impl BMesh {
    pub fn totvert(&self) -> usize {
        self.vert_coords.len()
    }
    pub fn totface(&self) -> usize {
        self.faces.len()
    }
    pub fn totloop(&self) -> usize {
        self.faces.iter().map(Vec::len).sum()
    }
}

/// `EditMesh`: owns the BMesh plus tessellation and edit settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditMesh {
    pub bm: Option<BMesh>,
    /// Looptris as loop-index triples (loop index = running corner id).
    pub looptris: Vec<[usize; 3]>,
    pub selectmode: i32,
    pub mat_nr: i32,
    pub shapenr: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyBlock {
    pub data: Option<Vec<Float3>>,
    pub totelem: usize,
}

/// Local Mesh stand-in (runtime edit-mesh + shape keys + tags).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub id_tag: u32,
    pub vert_positions: Vec<Float3>,
    pub edit_mesh: Option<Box<EditMesh>>,
    /// Identity token so eval/orig edit-mesh sharing can be tested.
    pub edit_mesh_id: u64,
    pub wrapper_type: i32,
    pub deformed_only: bool,
    pub key_blocks: Vec<KeyBlock>,
    /// Mapped-vert source for cage gathering: `(orig_index, co)` in
    /// iteration order, duplicates included (mirror/array copies).
    pub mapped_verts: Vec<(i32, Float3)>,
}

impl Mesh {
    pub fn verts_num(&self) -> usize {
        self.vert_positions.len()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModifierData {
    pub is_hook: bool,
    pub hook_indexar: Vec<i32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Object {
    pub is_mesh: bool,
    /// Index into a mesh table, when `data` is a mesh.
    pub data_mesh: Option<usize>,
    pub parent_mesh: Option<usize>,
    pub partype: i32,
    pub par1: i32,
    pub par2: i32,
    pub par3: i32,
    pub modifiers: Vec<ModifierData>,
    pub edit_mesh: Option<Box<EditMesh>>,
}

/* ------------------------------------------------------------------ */
/* Shape-key positions                                                 */

/// The active key block, or `None` for base positions: no edit mesh,
/// `shapenr == 0`, missing block, empty data, or a block whose
/// element count no longer matches the topology all fall back.
pub fn edit_mesh_active_key_block(mesh: &Mesh) -> Option<&KeyBlock> {
    let em = mesh.edit_mesh.as_ref()?;
    if em.shapenr == 0 || mesh.key_blocks.is_empty() {
        return None;
    }
    let key_block = mesh.key_blocks.get((em.shapenr - 1) as usize)?;
    match &key_block.data {
        Some(_) if key_block.totelem == mesh.verts_num() => Some(key_block),
        _ => None,
    }
}

pub fn edit_mesh_positions(mesh: &Mesh) -> &[Float3] {
    if let Some(key_block) = edit_mesh_active_key_block(mesh) {
        if let Some(data) = &key_block.data {
            return data;
        }
    }
    &mesh.vert_positions
}

/* ------------------------------------------------------------------ */
/* Lifecycle                                                           */

pub fn bke_editmesh_create(bm: BMesh) -> EditMesh {
    let shapenr = bm.shapenr;
    EditMesh {
        bm: Some(bm),
        looptris: Vec::new(),
        selectmode: 0,
        mat_nr: 0,
        shapenr,
    }
}

/// Deep copy; looptris are deliberately NOT copied (backup copies
/// tessellate lazily only if restored).
pub fn bke_editmesh_copy(em: &EditMesh) -> EditMesh {
    EditMesh {
        bm: em.bm.clone(),
        looptris: Vec::new(),
        selectmode: em.selectmode,
        mat_nr: em.mat_nr,
        shapenr: em.shapenr,
    }
}

pub fn bke_editmesh_from_object<'a>(ob: &'a Object, mesh: &'a Mesh) -> Option<&'a EditMesh> {
    debug_assert!(ob.is_mesh);
    mesh.edit_mesh.as_deref()
}

fn bmesh_visible(mesh: &Mesh) -> bool {
    if mesh.edit_mesh.is_none() {
        return false;
    }
    // Evaluation-created meshes only expose the BMesh when they wrap it.
    if (mesh.id_tag & ID_TAG_NO_MAIN) != 0 && (mesh.id_tag & ID_TAG_COPIED_ON_EVAL) == 0 {
        return mesh.wrapper_type == ME_WRAPPER_TYPE_BMESH;
    }
    true
}

pub fn bke_editmesh_bmesh_get(mesh: &Mesh) -> Option<&BMesh> {
    if bmesh_visible(mesh) {
        mesh.edit_mesh.as_ref().and_then(|em| em.bm.as_ref())
    } else {
        None
    }
}

pub fn bke_editmesh_bmesh_get_for_write(mesh: &mut Mesh) -> Option<&mut BMesh> {
    if !bmesh_visible(mesh) {
        return None;
    }
    debug_assert_eq!(mesh.id_tag & ID_TAG_NO_MAIN, 0, "only originals edit the BMesh");
    mesh.edit_mesh.as_mut().and_then(|em| em.bm.as_mut())
}

/// Upstream `ensure` is currently identical to `get_for_write`.
pub fn bke_editmesh_bmesh_ensure(mesh: &mut Mesh) -> Option<&mut BMesh> {
    bke_editmesh_bmesh_get_for_write(mesh)
}

/// Whether evaluated-to-original element mapping is available.
pub fn bke_editmesh_eval_orig_map_available(mesh_eval: &Mesh, mesh_orig: Option<&Mesh>) -> bool {
    let Some(mesh_orig) = mesh_orig else {
        return false;
    };
    if std::ptr::eq(mesh_eval, mesh_orig) {
        return true;
    }
    mesh_eval.edit_mesh.is_some() && mesh_eval.edit_mesh_id == mesh_orig.edit_mesh_id
}

/* ------------------------------------------------------------------ */
/* Vertex references (parent / hook)                                   */

fn is_vert_parent_of(ob: &Object, mesh_index: usize) -> bool {
    ob.parent_mesh == Some(mesh_index) && (ob.partype == PARVERT1 || ob.partype == PARVERT3)
}

fn has_vert_index_hook(ob: &Object, mesh_index: usize) -> bool {
    ob.data_mesh == Some(mesh_index) && ob.modifiers.iter().any(|md| md.is_hook)
}

/// Indices of objects referencing `mesh` vertices by index.
pub fn mesh_find_objects_with_vert_references(objects: &[Object], mesh_index: usize) -> Vec<usize> {
    objects
        .iter()
        .enumerate()
        .filter(|(_, ob)| is_vert_parent_of(ob, mesh_index) || has_vert_index_hook(ob, mesh_index))
        .map(|(i, _)| i)
        .collect()
}

/// Remap parent vertex indices (removed verts keep their index) and
/// hook index arrays (removed verts are dropped).
pub fn mesh_remap_object_vert_indices(
    objects: &mut [Object],
    object_indices: &[usize],
    mesh_index: usize,
    old_to_new_verts: &[i32],
) {
    let remap = |index: i32| -> Option<i32> {
        old_to_new_verts
            .get(index as usize)
            .copied()
            .filter(|&new| new != -1)
    };
    for &object_index in object_indices {
        let ob = &mut objects[object_index];
        if is_vert_parent_of(ob, mesh_index) {
            for par in [&mut ob.par1, &mut ob.par2, &mut ob.par3] {
                if let Some(new) = remap(*par) {
                    *par = new;
                }
            }
        }
        if !has_vert_index_hook(ob, mesh_index) {
            continue;
        }
        for md in &mut ob.modifiers {
            if md.is_hook {
                md.hook_indexar = md
                    .hook_indexar
                    .iter()
                    .filter_map(|&old| remap(old))
                    .collect();
            }
        }
    }
}

/* ------------------------------------------------------------------ */
/* Looptris                                                            */

/// `poly_to_tri_count`.
pub fn poly_to_tri_count(totface: usize, totloop: usize) -> usize {
    totloop.saturating_sub(2 * totface)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TessellationParams {
    pub face_normals: bool,
}

fn fan_triangulate(bm: &BMesh) -> Vec<[usize; 3]> {
    let mut looptris = Vec::with_capacity(poly_to_tri_count(bm.totface(), bm.totloop()));
    let mut loop_start = 0usize;
    for face in &bm.faces {
        for i in 1..face.len().saturating_sub(1) {
            looptris.push([loop_start, loop_start + i, loop_start + i + 1]);
        }
        loop_start += face.len();
    }
    looptris
}

pub fn bke_editmesh_looptris_calc_ex(em: &mut EditMesh, bm: &BMesh, _params: &TessellationParams) {
    em.looptris = fan_triangulate(bm);
}

pub fn bke_editmesh_looptris_calc(em: &mut EditMesh, bm: &BMesh) {
    bke_editmesh_looptris_calc_ex(em, bm, &TessellationParams { face_normals: false });
}

pub fn bke_editmesh_looptris_and_normals_calc(em: &mut EditMesh, bm: &mut BMesh) {
    bke_editmesh_looptris_calc_ex(em, bm, &TessellationParams { face_normals: true });
    bm.lnorspace_dirty = true;
}

/// Partial update: only faces in `changed_faces` are re-triangulated;
/// the rest of the existing looptri array is kept. Asserts the array
/// already has the full tessellation size, like upstream.
pub fn bke_editmesh_looptris_calc_with_partial_ex(
    em: &mut EditMesh,
    bm: &BMesh,
    changed_faces: &[usize],
    _params: &TessellationParams,
) {
    debug_assert_eq!(em.looptris.len(), poly_to_tri_count(bm.totface(), bm.totloop()));
    debug_assert!(bm.totface() == 0 || !em.looptris.is_empty());
    let fresh = fan_triangulate(bm);
    // Map face -> its looptri range in the fresh tessellation.
    let mut tri_start = 0usize;
    for (face_index, face) in bm.faces.iter().enumerate() {
        let tri_count = face.len().saturating_sub(2);
        if changed_faces.contains(&face_index) {
            em.looptris[tri_start..tri_start + tri_count]
                .copy_from_slice(&fresh[tri_start..tri_start + tri_count]);
        }
        tri_start += tri_count;
    }
}

pub fn bke_editmesh_looptris_calc_with_partial(
    em: &mut EditMesh,
    bm: &BMesh,
    changed_faces: &[usize],
) {
    bke_editmesh_looptris_calc_with_partial_ex(
        em,
        bm,
        changed_faces,
        &TessellationParams { face_normals: false },
    );
}

pub fn bke_editmesh_looptris_and_normals_calc_with_partial(
    em: &mut EditMesh,
    bm: &mut BMesh,
    changed_faces: &[usize],
) {
    bke_editmesh_looptris_calc_with_partial_ex(
        em,
        bm,
        changed_faces,
        &TessellationParams { face_normals: true },
    );
    bm.lnorspace_dirty = true;
}

pub fn bke_editmesh_free_data(em: &mut EditMesh) {
    em.looptris = Vec::new();
    em.bm = None;
}

/* ------------------------------------------------------------------ */
/* Cage / deformed coordinates                                         */

struct CageUserData {
    totvert: usize,
    positions_cage: Vec<Float3>,
    visited: Vec<bool>,
}

fn cage_mapped_verts_callback(data: &mut CageUserData, index: i32, co: Float3) {
    if index >= 0 && (index as usize) < data.totvert && !data.visited[index as usize] {
        data.visited[index as usize] = true;
        data.positions_cage[index as usize] = co;
    }
}

/// Cage coordinates: first mapped coordinate per original vertex
/// wins (mirror/array duplicates are ignored). Unvisited verts stay
/// at the origin, as with upstream's zero-initialized array.
pub fn bke_editmesh_vert_coords_alloc(bm: &BMesh, cage: &Mesh) -> Vec<Float3> {
    let mut data = CageUserData {
        totvert: bm.totvert(),
        positions_cage: vec![[0.0; 3]; bm.totvert()],
        visited: vec![false; bm.totvert()],
    };
    for &(index, co) in &cage.mapped_verts {
        cage_mapped_verts_callback(&mut data, index, co);
    }
    data.positions_cage
}

pub enum DeformedCoords<'a> {
    /// Deformed-only cage: borrow its positions.
    Borrowed(&'a [Float3]),
    /// Edit-mesh final: caller uses BMesh coords directly (empty).
    UseBmeshCoords,
    /// Constructive modifiers: freshly allocated cage coords.
    Allocated(Vec<Float3>),
}

/// Decision tree of `BKE_editmesh_vert_coords_when_deformed` with
/// depsgraph results supplied by the caller.
pub fn bke_editmesh_vert_coords_when_deformed<'a>(
    bm: &BMesh,
    mesh_cage: Option<&'a Mesh>,
    editmesh_eval_final: Option<&Mesh>,
) -> DeformedCoords<'a> {
    if let Some(cage) = mesh_cage {
        if cage.deformed_only {
            debug_assert_eq!(cage.verts_num(), bm.totvert());
            return DeformedCoords::Borrowed(&cage.vert_positions);
        }
    }
    if let Some(final_mesh) = editmesh_eval_final {
        if final_mesh.wrapper_type == ME_WRAPPER_TYPE_BMESH {
            return DeformedCoords::UseBmeshCoords;
        }
    }
    match mesh_cage {
        Some(cage) => DeformedCoords::Allocated(bke_editmesh_vert_coords_alloc(bm, cage)),
        None => DeformedCoords::Allocated(vec![[0.0; 3]; bm.totvert()]),
    }
}

pub fn bke_editmesh_vert_coords_alloc_orco(bm: &BMesh) -> Vec<Float3> {
    bm.vert_coords.clone()
}

pub fn bke_editmesh_lnorspace_update(bm: &mut BMesh) {
    bm.lnorspace_dirty = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_bm() -> BMesh {
        BMesh {
            vert_coords: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2, 3]],
            shapenr: 0,
            lnorspace_dirty: false,
        }
    }

    #[test]
    fn copy_drops_looptris() {
        let mut em = bke_editmesh_create(quad_bm());
        let bm = em.bm.clone().unwrap();
        bke_editmesh_looptris_calc(&mut em, &bm);
        assert_eq!(em.looptris.len(), 2);
        let copy = bke_editmesh_copy(&em);
        assert!(copy.looptris.is_empty());
        assert_eq!(copy.bm, em.bm);
    }

    #[test]
    fn evaluated_mesh_hides_bmesh_unless_wrapping() {
        let mut mesh = Mesh {
            id_tag: ID_TAG_NO_MAIN,
            wrapper_type: ME_WRAPPER_TYPE_MDATA,
            edit_mesh: Some(Box::new(bke_editmesh_create(quad_bm()))),
            ..Default::default()
        };
        assert!(bke_editmesh_bmesh_get(&mesh).is_none());
        mesh.wrapper_type = ME_WRAPPER_TYPE_BMESH;
        assert!(bke_editmesh_bmesh_get(&mesh).is_some());
        mesh.id_tag |= ID_TAG_COPIED_ON_EVAL;
        mesh.wrapper_type = ME_WRAPPER_TYPE_MDATA;
        assert!(bke_editmesh_bmesh_get(&mesh).is_some());
    }

    #[test]
    fn remap_parent_and_hook() {
        let mut objects = vec![
            Object {
                parent_mesh: Some(0),
                partype: PARVERT3,
                par1: 0,
                par2: 1,
                par3: 2,
                ..Default::default()
            },
            Object {
                data_mesh: Some(0),
                modifiers: vec![ModifierData { is_hook: true, hook_indexar: vec![0, 1, 2, 3] }],
                ..Default::default()
            },
        ];
        let refs = mesh_find_objects_with_vert_references(&objects, 0);
        assert_eq!(refs, vec![0, 1]);
        // Vert 1 removed, others shifted: par1 0->0, par2 removed so
        // keeps index 1 (upstream), par3 2->1.
        mesh_remap_object_vert_indices(&mut objects, &refs, 0, &[0, -1, 1, 2]);
        assert_eq!((objects[0].par1, objects[0].par2, objects[0].par3), (0, 1, 1));
        assert_eq!(objects[1].modifiers[0].hook_indexar, vec![0, 1, 2]);
    }

    #[test]
    fn cage_first_visit_wins() {
        let bm = quad_bm();
        let cage = Mesh {
            mapped_verts: vec![(0, [9.0, 0.0, 0.0]), (0, [5.0, 0.0, 0.0]), (-1, [1.0; 3])],
            ..Default::default()
        };
        let coords = bke_editmesh_vert_coords_alloc(&bm, &cage);
        assert_eq!(coords[0], [9.0, 0.0, 0.0]);
        assert_eq!(coords[1], [0.0, 0.0, 0.0]);
    }
}
