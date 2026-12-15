//! Collecting objects/bases from a view layer: selected, in a given mode,
//! optionally de-duplicated by object data, optionally filtered.
//!
//! Bases and objects are arena indices.  Visibility/selection/mode state is
//! carried on the records below; the upstream `ID_TAG_DOIT` marking trick
//! for unique-data filtering becomes an explicit seen-set here (same result,
//! no tag side effects).

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/layer_utils.cc";
pub const ORIGINAL_LINES: usize = 306;
pub const STATUS: &str = "written-partial: edit-mesh/BMesh and CustomData layer queries replaced by recorded has_uvs/has_edges facts on the object record; depsgraph sync assumed done by caller (out-of-sync assert kept)";

/// Base flags (`DNA_layer_types.h`).
pub mod base_flag {
    pub const SELECTED: i16 = 1 << 0;
    pub const HIDDEN: i16 = 1 << 8;
    pub const ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT: i16 = 1 << 1;
    pub const SELECTABLE: i16 = 1 << 2;
    pub const ENABLED_VIEWPORT: i16 = 1 << 6;
    pub const ENABLED_RENDER: i16 = 1 << 7;
}
/// View-layer flags (`DNA_layer_types.h`).
pub mod view_layer_flag {
    pub const RENDER: i16 = 1 << 0;
    pub const OUT_OF_SYNC: i16 = 1 << 3;
}
/// Object modes (`DNA_object_enums.h`) and type (`DNA_object_types.h`).
pub mod object_mode {
    pub const OBJECT: i32 = 0;
    pub const EDIT: i32 = 1 << 0;
    pub const SCULPT: i32 = 1 << 1;
}
pub const OB_MESH: i32 = 1;

#[derive(Clone, Debug, Default)]
pub struct Object {
    pub name: String,
    pub object_type: i32,
    pub mode: i32,
    /// Arena index of the object-data ID, if any.
    pub data: Option<usize>,
    pub editable: bool,
    /// Recorded edit-mesh facts (upstream queries BMesh/CustomData live).
    pub edit_mesh_has_uvs: bool,
    pub edit_mesh_has_edges: bool,
}

#[derive(Clone, Debug)]
pub struct Base {
    pub object: usize,
    pub flag: i16,
    pub local_view_bits: u16,
}
impl Base {
    pub fn is_visible(&self, v3d: Option<&View3d>) -> bool {
        if self.flag & base_flag::ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT == 0 {
            return false;
        }
        match v3d {
            Some(v) if v.local_view != 0 => self.local_view_bits & v.local_view != 0,
            _ => self.flag & base_flag::HIDDEN == 0,
        }
    }
    pub fn is_selected_visible(&self, v3d: Option<&View3d>) -> bool {
        self.is_visible(v3d) && self.flag & base_flag::SELECTED != 0
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct View3d {
    pub local_view: u16,
}

#[derive(Clone, Debug, Default)]
pub struct ViewLayer {
    pub flag: i16,
    pub object_bases: Vec<Base>,
    pub active_base: Option<usize>,
    pub active_collection: Option<usize>,
}

pub type ObjectFilterFn = fn(&Object) -> bool;

#[derive(Clone, Copy, Default)]
pub struct ObjectsInViewLayerParams {
    pub no_dup_data: bool,
    pub filter_fn: Option<ObjectFilterFn>,
}
#[derive(Clone, Copy, Default)]
pub struct ObjectsInModeParams {
    pub object_mode: i32,
    pub no_dup_data: bool,
    pub filter_fn: Option<ObjectFilterFn>,
}

fn unique_data_ok(seen: &mut HashSet<usize>, object: &Object) -> bool {
    match object.data {
        Some(data) => seen.insert(data),
        None => true,
    }
}

/// Selected (and visible) objects, honouring filter and unique-data.
pub fn bke_view_layer_array_selected_objects_params(
    objects: &[Object],
    view_layer: &ViewLayer,
    v3d: Option<&View3d>,
    params: &ObjectsInViewLayerParams,
) -> Vec<usize> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for base in &view_layer.object_bases {
        if !base.is_selected_visible(v3d) {
            continue;
        }
        let object = &objects[base.object];
        if let Some(filter) = params.filter_fn {
            if !filter(object) {
                continue;
            }
        }
        if params.no_dup_data && !unique_data_ok(&mut seen, object) {
            continue;
        }
        out.push(base.object);
    }
    out
}

/// Bases whose object is in `params.object_mode` (mode 0 matches object
/// mode only when explicitly requested through the in-mode iterators
/// upstream, which require a non-zero mode mask; a zero mask matches
/// objects with no mode bits set).
pub fn bke_view_layer_array_from_bases_in_mode_params(
    objects: &[Object],
    view_layer: &ViewLayer,
    v3d: Option<&View3d>,
    params: &ObjectsInModeParams,
) -> Vec<usize> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (index, base) in view_layer.object_bases.iter().enumerate() {
        let object = &objects[base.object];
        let in_mode = if params.object_mode == 0 {
            object.mode == 0
        } else {
            object.mode & params.object_mode != 0
        };
        if !in_mode || !base.is_visible(v3d) {
            continue;
        }
        if let Some(filter) = params.filter_fn {
            if !filter(object) {
                continue;
            }
        }
        if params.no_dup_data && !unique_data_ok(&mut seen, object) {
            continue;
        }
        out.push(index);
    }
    out
}

pub fn bke_view_layer_array_from_objects_in_mode_params(
    objects: &[Object],
    view_layer: &ViewLayer,
    v3d: Option<&View3d>,
    params: &ObjectsInModeParams,
) -> Vec<usize> {
    bke_view_layer_array_from_bases_in_mode_params(objects, view_layer, v3d, params)
        .into_iter()
        .map(|base| view_layer.object_bases[base].object)
        .collect()
}

fn edit_params(no_dup_data: bool, filter_fn: Option<ObjectFilterFn>) -> ObjectsInModeParams {
    ObjectsInModeParams { object_mode: object_mode::EDIT, no_dup_data, filter_fn }
}

pub fn bke_view_layer_array_from_objects_in_edit_mode(
    objects: &[Object], view_layer: &ViewLayer, v3d: Option<&View3d>,
) -> Vec<usize> {
    bke_view_layer_array_from_objects_in_mode_params(objects, view_layer, v3d, &edit_params(false, None))
}
pub fn bke_view_layer_array_from_bases_in_edit_mode(
    objects: &[Object], view_layer: &ViewLayer, v3d: Option<&View3d>,
) -> Vec<usize> {
    bke_view_layer_array_from_bases_in_mode_params(objects, view_layer, v3d, &edit_params(false, None))
}
pub fn bke_view_layer_array_from_objects_in_edit_mode_unique_data(
    objects: &[Object], view_layer: &ViewLayer, v3d: Option<&View3d>,
) -> Vec<usize> {
    bke_view_layer_array_from_objects_in_mode_params(objects, view_layer, v3d, &edit_params(true, None))
}
pub fn bke_view_layer_array_from_bases_in_edit_mode_unique_data(
    objects: &[Object], view_layer: &ViewLayer, v3d: Option<&View3d>,
) -> Vec<usize> {
    bke_view_layer_array_from_bases_in_mode_params(objects, view_layer, v3d, &edit_params(true, None))
}
pub fn bke_view_layer_array_from_objects_in_edit_mode_unique_data_with_uvs(
    objects: &[Object], view_layer: &ViewLayer, v3d: Option<&View3d>,
) -> Vec<usize> {
    bke_view_layer_array_from_objects_in_mode_params(
        objects, view_layer, v3d,
        &edit_params(true, Some(bke_view_layer_filter_edit_mesh_has_uvs)),
    )
}
pub fn bke_view_layer_array_from_objects_in_mode_unique_data(
    objects: &[Object], view_layer: &ViewLayer, v3d: Option<&View3d>, mode: i32,
) -> Vec<usize> {
    let params = ObjectsInModeParams { object_mode: mode, no_dup_data: true, filter_fn: None };
    bke_view_layer_array_from_objects_in_mode_params(objects, view_layer, v3d, &params)
}

pub fn bke_view_layer_object_bases_unsynced_get(view_layer: &ViewLayer) -> &[Base] {
    &view_layer.object_bases
}
pub fn bke_view_layer_object_bases_get(view_layer: &ViewLayer) -> &[Base] {
    debug_assert!(view_layer.flag & view_layer_flag::OUT_OF_SYNC == 0,
                  "object bases out of sync, sync the view layer first");
    bke_view_layer_object_bases_unsynced_get(view_layer)
}
pub fn bke_view_layer_active_base_get(view_layer: &ViewLayer) -> Option<usize> {
    debug_assert!(view_layer.flag & view_layer_flag::OUT_OF_SYNC == 0);
    view_layer.active_base
}
pub fn bke_view_layer_active_collection_get(view_layer: &ViewLayer) -> Option<usize> {
    debug_assert!(view_layer.flag & view_layer_flag::OUT_OF_SYNC == 0);
    view_layer.active_collection
}

pub fn bke_view_layer_filter_edit_mesh_has_uvs(object: &Object) -> bool {
    object.object_type == OB_MESH && object.edit_mesh_has_uvs
}
pub fn bke_view_layer_filter_edit_mesh_has_edges(object: &Object) -> bool {
    object.object_type == OB_MESH && object.edit_mesh_has_edges
}

/// The single selected object that is not the active one, if exactly one.
pub fn bke_view_layer_non_active_selected_object(
    objects: &[Object],
    view_layer: &ViewLayer,
    v3d: Option<&View3d>,
) -> Option<usize> {
    let active = bke_view_layer_active_object_get(view_layer);
    let mut result = None;
    for base in &view_layer.object_bases {
        if !base.is_selected_visible(v3d) || Some(base.object) == active {
            continue;
        }
        let _ = objects;
        if result.is_none() {
            result = Some(base.object);
        } else {
            return None;
        }
    }
    result
}

pub fn bke_view_layer_active_object_get(view_layer: &ViewLayer) -> Option<usize> {
    bke_view_layer_active_base_get(view_layer).map(|base| view_layer.object_bases[base].object)
}
pub fn bke_view_layer_edit_object_get(
    objects: &[Object],
    view_layer: &ViewLayer,
) -> Option<usize> {
    let object = bke_view_layer_active_object_get(view_layer)?;
    if objects[object].mode & object_mode::EDIT == 0 {
        None
    } else {
        Some(object)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Vec<Object>, ViewLayer) {
        let vis = base_flag::ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT;
        let objects = vec![
            Object { name: "A".into(), object_type: OB_MESH, mode: object_mode::EDIT,
                     data: Some(10), editable: true, edit_mesh_has_uvs: true,
                     edit_mesh_has_edges: true },
            Object { name: "B".into(), object_type: OB_MESH, mode: object_mode::EDIT,
                     data: Some(10), editable: true, edit_mesh_has_uvs: false,
                     edit_mesh_has_edges: true },
            Object { name: "C".into(), object_type: 2, mode: 0, data: None,
                     editable: true, edit_mesh_has_uvs: false, edit_mesh_has_edges: false },
        ];
        let layer = ViewLayer {
            flag: 0,
            object_bases: vec![
                Base { object: 0, flag: vis | base_flag::SELECTED, local_view_bits: 0 },
                Base { object: 1, flag: vis | base_flag::SELECTED, local_view_bits: 0 },
                Base { object: 2, flag: vis, local_view_bits: 0 },
            ],
            active_base: Some(0),
            active_collection: Some(0),
        };
        (objects, layer)
    }
    #[test]
    fn unique_data_dedupes_shared_mesh() {
        let (objects, layer) = fixture();
        assert_eq!(bke_view_layer_array_from_objects_in_edit_mode(&objects, &layer, None), vec![0, 1]);
        assert_eq!(
            bke_view_layer_array_from_objects_in_edit_mode_unique_data(&objects, &layer, None),
            vec![0]
        );
        assert_eq!(
            bke_view_layer_array_from_objects_in_edit_mode_unique_data_with_uvs(&objects, &layer, None),
            vec![0]
        );
    }
    #[test]
    fn selected_and_active_helpers() {
        let (objects, layer) = fixture();
        let params = ObjectsInViewLayerParams::default();
        assert_eq!(
            bke_view_layer_array_selected_objects_params(&objects, &layer, None, &params),
            vec![0, 1]
        );
        assert_eq!(bke_view_layer_active_object_get(&layer), Some(0));
        assert_eq!(bke_view_layer_edit_object_get(&objects, &layer), Some(0));
        assert_eq!(bke_view_layer_non_active_selected_object(&objects, &layer, None), Some(1));
    }
}
