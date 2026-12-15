//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_query_iter.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_query_iter.cc";
pub const ORIGINAL_LINES: usize = 558;
pub const STATUS: &str = "written-partial: dupli list generation and object visibility supplied as data; temp-object matrix setup modelled with determinant sign";

use std::collections::HashSet;

pub type ObjectId = u64;
pub type IdIndex = usize;

pub mod iter_flag {
    pub const LINKED_DIRECTLY: u32 = 1 << 0;
    pub const LINKED_INDIRECTLY: u32 = 1 << 1;
    pub const LINKED_VIA_SET: u32 = 1 << 2;
    pub const VISIBLE: u32 = 1 << 3;
    pub const DUPLI: u32 = 1 << 4;
    pub const FOR_RENDER_ENGINE: u32 =
        LINKED_DIRECTLY | LINKED_VIA_SET | VISIBLE | DUPLI;
}
pub mod object_flag {
    pub const DUPLIVERTS: i32 = 1 << 4;
    pub const DUPLIFACES: i32 = 1 << 9;
    pub const MBALL_TYPE: i32 = 5;
}
pub mod visibility {
    pub const SELF: i32 = 1 << 0;
    pub const INSTANCES: i32 = 1 << 1;
    pub const PARTICLES: i32 = 1 << 2;
    pub const ALL: i32 = SELF | INSTANCES | PARTICLES;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationMode { Viewport, Render }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkedState { Indirectly, ViaSet, Directly }

#[derive(Debug, Clone, PartialEq)]
pub struct ObjectState {
    pub original: ObjectId,
    pub evaluated: ObjectId,
    pub object_type: i32,
    pub transflag: i32,
    pub parent_transflag: Option<i32>,
    pub base_flag: i32,
    pub base_local_view_bits: u16,
    pub draw_type: i32,
    pub color: [f32; 4],
    pub select_id: i32,
    pub visibility: i32,
    pub has_geometry_set_eval: bool,
    pub data_id: Option<IdIndex>,
}
impl Default for ObjectState {
    fn default() -> Self {
        Self {
            original: 0,
            evaluated: 0,
            object_type: 0,
            transflag: 0,
            parent_transflag: None,
            base_flag: 0,
            base_local_view_bits: 0,
            draw_type: 0,
            color: [0.0; 4],
            select_id: 0,
            visibility: visibility::ALL,
            has_geometry_set_eval: false,
            data_id: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DupliObject {
    pub object: ObjectState,
    pub object_data_is_metaball: bool,
    pub object_data: Option<IdIndex>,
    pub dupli_type: i32,
    pub no_draw: bool,
    /// Row-major 4x4 instance matrix.
    pub matrix: [f32; 16],
    pub id_properties: Option<u64>,
    pub system_properties: Option<u64>,
}

/// Originals of duplicated-verts/faces instancers are hidden in render
/// (and for duplis generally), unless the dupli itself is of that kind.
pub fn object_hide_original(
    eval_mode: EvaluationMode,
    object: &ObjectState,
    dupli: Option<&DupliObject>,
) -> bool {
    if eval_mode == EvaluationMode::Render || dupli.is_some() {
        let hide_types = object_flag::DUPLIVERTS | object_flag::DUPLIFACES;
        let dupli_is_hide_type = dupli.map(|d| d.dupli_type & hide_types != 0).unwrap_or(false);
        if !dupli_is_hide_type {
            if let Some(parent_transflag) = object.parent_transflag {
                if parent_transflag & hide_types != 0 {
                    return true;
                }
            }
        }
    }
    false
}
pub fn iterator_object_is_visible(eval_mode: EvaluationMode, object: &ObjectState) -> bool {
    if object.object_type == object_flag::MBALL_TYPE {
        return true;
    }
    !object_hide_original(eval_mode, object, None)
}
pub fn iterator_dupli_is_visible(dupli: &DupliObject, eval_mode: EvaluationMode) -> bool {
    if dupli.no_draw {
        return false;
    }
    if dupli.object_data_is_metaball {
        return false;
    }
    if dupli.object.object_type != object_flag::MBALL_TYPE
        && object_hide_original(eval_mode, &dupli.object, Some(dupli))
    {
        return false;
    }
    true
}

pub const BASE_FROM_DUPLI: i32 = 1 << 8;
pub const BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT: i32 = 1 << 9;

/// Temporary object materialised from a dupli instance.
#[derive(Debug, Clone, PartialEq)]
pub struct TempObject {
    pub object: ObjectState,
    pub negative_scale: bool,
    pub object_to_world: [f32; 16],
    pub id_properties: Option<u64>,
    pub system_properties: Option<u64>,
}
fn determinant_sign_3x3(m: &[f32; 16]) -> bool {
    // Negative determinant of the upper 3x3 means negative scale.
    let det = m[0] * (m[5] * m[10] - m[6] * m[9])
        - m[1] * (m[4] * m[10] - m[6] * m[8])
        + m[2] * (m[4] * m[9] - m[5] * m[8]);
    det < 0.0
}
/// Build the temp object; `None` when it would not be visible at all.
pub fn iterator_temp_object_from_dupli(
    parent: &ObjectState,
    dupli: &DupliObject,
    do_matrix_setup: bool,
) -> Option<TempObject> {
    let mut object = dupli.object.clone();
    object.base_flag = parent.base_flag | BASE_FROM_DUPLI;
    object.base_local_view_bits = parent.base_local_view_bits;
    object.draw_type = object.draw_type.min(parent.draw_type);
    object.color = parent.color;
    object.select_id = parent.select_id;
    if dupli.object.data_id != dupli.object_data {
        object.data_id = dupli.object_data;
    }
    object.base_flag |= BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT;
    if object.visibility & (visibility::SELF | visibility::PARTICLES) == 0 {
        return None;
    }
    Some(TempObject {
        negative_scale: do_matrix_setup && determinant_sign_3x3(&dupli.matrix),
        object_to_world: if do_matrix_setup { dupli.matrix } else { [0.0; 16] },
        id_properties: dupli.id_properties,
        system_properties: dupli.system_properties,
        object,
    })
}
/// Free temp ID properties that were replaced (not shared with dupli).
/// Returns which property blocks the caller must free.
pub fn iterator_temp_object_free_properties(
    dupli: &DupliObject,
    temp: &mut TempObject,
) -> (bool, bool) {
    fn ensure(dupli_props: Option<u64>, temp_props: &mut Option<u64>) -> bool {
        match *temp_props {
            None => false,
            Some(p) if Some(p) == dupli_props => false,
            Some(_) => {
                *temp_props = None;
                true
            }
        }
    }
    (
        ensure(dupli.id_properties, &mut temp.id_properties),
        ensure(dupli.system_properties, &mut temp.system_properties),
    )
}

#[derive(Debug, Clone)]
pub struct IdNodeState {
    pub id_orig: IdIndex,
    pub id_cow: IdIndex,
    pub is_object: bool,
    pub is_visible_on_build: bool,
    pub linked_state: LinkedState,
    pub object: Option<ObjectState>,
    pub recalc: i32,
    pub node_tree_recalc: Option<i32>,
    pub duplis: Vec<DupliObject>,
    pub preview_duplis: Vec<DupliObject>,
}

#[derive(Debug, Clone, Default)]
pub struct ObjectIterSettings {
    pub flags: u32,
    pub included_objects: Option<HashSet<ObjectId>>,
    pub object_orig_with_preview: Option<ObjectId>,
}

/// One yielded item: a plain evaluated object or a dupli temp object.
#[derive(Debug, Clone, PartialEq)]
pub enum IterObject {
    Object(ObjectState),
    Dupli(TempObject),
}

/// Object iterator over ID nodes, expanding dupli instances when asked.
pub struct ObjectIterator<'a> {
    nodes: &'a [IdNodeState],
    settings: ObjectIterSettings,
    eval_mode: EvaluationMode,
    id_node_index: usize,
    next_object: Option<ObjectState>,
    dupli_parent: Option<ObjectState>,
    dupli_list: Vec<DupliObject>,
    dupli_next_index: Option<usize>,
    dupli_current: Option<DupliObject>,
    temp: Option<TempObject>,
}
impl<'a> ObjectIterator<'a> {
    pub fn begin(
        nodes: &'a [IdNodeState],
        settings: ObjectIterSettings,
        eval_mode: EvaluationMode,
    ) -> Self {
        Self {
            nodes,
            settings,
            eval_mode,
            id_node_index: 0,
            next_object: None,
            dupli_parent: None,
            dupli_list: Vec::new(),
            dupli_next_index: None,
            dupli_current: None,
            temp: None,
        }
    }
    fn duplis_init(&mut self, parent: ObjectState, list: Vec<DupliObject>) {
        if list.is_empty() {
            return;
        }
        self.dupli_parent = Some(parent);
        self.dupli_list = list;
        self.dupli_next_index = Some(0);
    }
    fn duplis_step(&mut self) -> bool {
        if self.dupli_list.is_empty() {
            return false;
        }
        while let Some(index) = self.dupli_next_index {
            let dupli = self.dupli_list[index].clone();
            self.dupli_next_index = if index + 1 < self.dupli_list.len() {
                Some(index + 1)
            } else {
                None
            };
            if !iterator_dupli_is_visible(&dupli, self.eval_mode) {
                continue;
            }
            if let Some(included) = &self.settings.included_objects {
                if !included.contains(&dupli.object.original) {
                    continue;
                }
            }
            if let (Some(current), Some(temp)) = (&self.dupli_current, &mut self.temp) {
                iterator_temp_object_free_properties(current, temp);
            }
            self.dupli_current = Some(dupli.clone());
            let parent = self.dupli_parent.clone().unwrap_or_default();
            if let Some(temp) = iterator_temp_object_from_dupli(&parent, &dupli, true) {
                self.temp = Some(temp);
                return true;
            }
        }
        if let (Some(current), Some(temp)) = (&self.dupli_current, &mut self.temp) {
            iterator_temp_object_free_properties(current, temp);
        }
        self.dupli_list.clear();
        self.dupli_parent = None;
        self.dupli_next_index = None;
        self.dupli_current = None;
        self.temp = None;
        false
    }
    fn objects_step(&mut self) -> bool {
        while self.id_node_index < self.nodes.len() {
            let node = &self.nodes[self.id_node_index];
            self.id_node_index += 1;
            if !node.is_visible_on_build || !node.is_object {
                continue;
            }
            let linked_flag = match node.linked_state {
                LinkedState::Directly => iter_flag::LINKED_DIRECTLY,
                LinkedState::ViaSet => iter_flag::LINKED_VIA_SET,
                LinkedState::Indirectly => iter_flag::LINKED_INDIRECTLY,
            };
            if self.settings.flags & linked_flag == 0 {
                continue;
            }
            let Some(object) = &node.object else { continue };
            if let Some(included) = &self.settings.included_objects {
                if !included.contains(&object.original) {
                    continue;
                }
            }
            let object = object.clone();
            if self.settings.object_orig_with_preview == Some(object.original) {
                self.duplis_init(object, node.preview_duplis.clone());
                return true;
            }
            let mut ob_visibility = visibility::ALL;
            if self.settings.flags & iter_flag::VISIBLE != 0 {
                ob_visibility = object.visibility;
                if !iterator_object_is_visible(self.eval_mode, &object) {
                    continue;
                }
            }
            if ob_visibility & visibility::INSTANCES != 0
                && self.settings.flags & iter_flag::DUPLI != 0
                && (object.transflag & (object_flag::DUPLIVERTS | object_flag::DUPLIFACES) != 0
                    || object.has_geometry_set_eval)
            {
                self.duplis_init(object.clone(), node.duplis.clone());
            }
            if ob_visibility & (visibility::SELF | visibility::PARTICLES) != 0 {
                self.next_object = Some(object);
            }
            return true;
        }
        false
    }
}
impl Iterator for ObjectIterator<'_> {
    type Item = IterObject;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(object) = self.next_object.take() {
                return Some(IterObject::Object(object));
            }
            if self.temp.is_some() {
                // Temp was produced by duplis_step on the previous pass.
                if let Some(temp) = self.temp.take() {
                    // Re-arm: next call continues with following duplis.
                    return Some(IterObject::Dupli(temp));
                }
            }
            if self.duplis_step() {
                continue;
            }
            if self.objects_step() {
                continue;
            }
            return None;
        }
    }
}

/// Viewer-path preview lookup: object + realtime modifier element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewerPathElem {
    Id { id: IdIndex, is_object: bool },
    Modifier { modifier_uid: u64, realtime: bool },
    Other,
}
pub fn find_object_with_preview_geometry(path: &[ViewerPathElem]) -> Option<IdIndex> {
    let Some(ViewerPathElem::Id { id, is_object }) = path.first() else { return None };
    if !is_object {
        return None;
    }
    match path.get(1) {
        Some(ViewerPathElem::Modifier { realtime: true, .. }) => Some(*id),
        _ => None,
    }
}

/// ID iterator; optionally only updated IDs (node-tree output counts).
pub struct IdIterator<'a> {
    nodes: &'a [IdNodeState],
    only_updated: bool,
    index: usize,
}
impl<'a> IdIterator<'a> {
    pub fn begin(nodes: &'a [IdNodeState], only_updated: bool, any_type_updated: bool) -> Self {
        let index = if nodes.is_empty() || (only_updated && !any_type_updated) {
            nodes.len()
        } else {
            0
        };
        Self { nodes, only_updated, index }
    }
    fn step(&self, node: &IdNodeState) -> Option<IdIndex> {
        if !self.only_updated && !node.is_visible_on_build {
            return None;
        }
        if self.only_updated && node.recalc == 0 {
            match node.node_tree_recalc {
                Some(recalc) if recalc & (1 << 25) != 0 => {}
                _ => return None,
            }
        }
        Some(node.id_cow)
    }
}
impl Iterator for IdIterator<'_> {
    type Item = IdIndex;
    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.nodes.len() {
            let node = &self.nodes[self.index];
            self.index += 1;
            if let Some(id) = self.step(node) {
                return Some(id);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(original: u64, linked: LinkedState) -> IdNodeState {
        IdNodeState {
            id_orig: original as usize,
            id_cow: (original + 100) as usize,
            is_object: true,
            is_visible_on_build: true,
            linked_state: linked,
            object: Some(ObjectState {
                original,
                evaluated: original + 100,
                ..ObjectState::default()
            }),
            recalc: 0,
            node_tree_recalc: None,
            duplis: Vec::new(),
            preview_duplis: Vec::new(),
        }
    }
    #[test]
    fn linked_state_filtering() {
        let nodes = vec![
            node(1, LinkedState::Directly),
            node(2, LinkedState::Indirectly),
            node(3, LinkedState::ViaSet),
        ];
        let settings = ObjectIterSettings {
            flags: iter_flag::LINKED_DIRECTLY | iter_flag::LINKED_VIA_SET,
            ..ObjectIterSettings::default()
        };
        let seen: Vec<u64> = ObjectIterator::begin(&nodes, settings, EvaluationMode::Viewport)
            .map(|item| match item {
                IterObject::Object(o) => o.original,
                IterObject::Dupli(t) => t.object.original,
            })
            .collect();
        assert_eq!(seen, vec![1, 3]);
    }
    #[test]
    fn id_iterator_updated_filter() {
        let mut nodes = vec![node(1, LinkedState::Directly), node(2, LinkedState::Directly)];
        nodes[1].recalc = 1;
        let seen: Vec<usize> = IdIterator::begin(&nodes, true, true).collect();
        assert_eq!(seen, vec![102]);
        let seen: Vec<usize> = IdIterator::begin(&nodes, false, false).collect();
        assert_eq!(seen, vec![101, 102]);
    }
    #[test]
    fn preview_path_rules() {
        let path = vec![
            ViewerPathElem::Id { id: 7, is_object: true },
            ViewerPathElem::Modifier { modifier_uid: 1, realtime: true },
        ];
        assert_eq!(find_object_with_preview_geometry(&path), Some(7));
        assert_eq!(find_object_with_preview_geometry(&path[..1]), None);
    }
}
