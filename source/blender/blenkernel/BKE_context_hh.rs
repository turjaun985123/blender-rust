//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_context.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! `bContext`: the ambient window-manager + data state operators poll
//! and execute against, plus the typed data store (`CTX_store_*`) and
//! the `CTX_data_*` / `CTX_wm_*` accessors.
//! Omissions: RNA pointer plumbing, Python state and real window/space
//! types — values are ids and a small typed store; selection queries
//! run over caller-supplied object records.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_context.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 529;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

pub type Id = u64;

pub mod ctx_log_flag {
    pub const NONE: u32 = 0;
    pub const ALL: u32 = 0xffff;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextResult { NotFound, Found, FoundButWrongType }

#[derive(Clone, Debug, PartialEq)]
pub enum ContextValue {
    Pointer(Id),
    String(String),
    Int(i64),
    PointerList(Vec<Id>),
}

/// `bContextStore`: named values operators stash for later lookup.
#[derive(Clone, Debug, Default)]
pub struct ContextStore { entries: HashMap<String, ContextValue> }
impl ContextStore {
    pub fn add(&mut self, name: &str, value: ContextValue) {
        self.entries.insert(name.into(), value);
    }
    pub fn add_all(&mut self, other: &ContextStore) {
        for (k, v) in &other.entries { self.entries.insert(k.clone(), v.clone()); }
    }
    pub fn get(&self, name: &str) -> Option<&ContextValue> { self.entries.get(name) }
    pub fn ptr_lookup(&self, name: &str) -> Option<Id> {
        match self.entries.get(name) { Some(ContextValue::Pointer(id)) => Some(*id), _ => None }
    }
    pub fn string_lookup(&self, name: &str) -> Option<&str> {
        match self.entries.get(name) { Some(ContextValue::String(s)) => Some(s), _ => None }
    }
    pub fn int_lookup(&self, name: &str) -> Option<i64> {
        match self.entries.get(name) { Some(ContextValue::Int(i)) => Some(*i), _ => None }
    }
    pub fn result(&self, name: &str) -> ContextResult {
        if self.entries.contains_key(name) { ContextResult::Found } else { ContextResult::NotFound }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ObjectMode { #[default] Object, Edit, Sculpt, VertexPaint,
    WeightPaint, TexturePaint, Particle, Pose, GreasePencilEdit }
impl ObjectMode {
    pub fn as_str(&self) -> &'static str {
        match self { Self::Object => "OBJECT", Self::Edit => "EDIT_MESH",
            Self::Sculpt => "SCULPT", Self::VertexPaint => "VERTEX_PAINT",
            Self::WeightPaint => "WEIGHT_PAINT", Self::TexturePaint => "TEXTURE_PAINT",
            Self::Particle => "PARTICLE", Self::Pose => "POSE",
            Self::GreasePencilEdit => "EDIT_GREASE_PENCIL" }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectRecord {
    pub id: Id,
    pub selected: bool,
    pub visible: bool,
    pub editable: bool,
    pub selectable: bool,
    pub mode: ObjectMode,
}

#[derive(Clone, Debug, Default)]
pub struct BContext {
    // Window-manager side (`CTX_wm_*`).
    pub wm: Option<Id>,
    pub window: Option<Id>,
    pub workspace: Option<Id>,
    pub screen: Option<Id>,
    pub area: Option<Id>,
    pub region: Option<Id>,
    pub space_type: Option<String>,
    pub operator_poll_msg: Option<String>,
    pub interface_locked: bool,
    // Data side (`CTX_data_*`).
    pub main: Option<Id>,
    pub scene: Option<Id>,
    pub view_layer: Option<Id>,
    pub collection: Option<Id>,
    pub layer_collection: Option<Id>,
    pub active_object: Option<Id>,
    pub objects: Vec<ObjectRecord>,
    pub edit_object: Option<Id>,
    pub edit_image: Option<Id>,
    pub edit_text: Option<Id>,
    pub edit_movieclip: Option<Id>,
    pub edit_mask: Option<Id>,
    pub depsgraph: Option<Id>,
    pub tool_settings: Option<Id>,
    pub engine_type: Option<String>,
    pub store: ContextStore,
    pub logging_flag: u32,
    pub rna_write_disallowed: bool,
}
impl BContext {
    pub fn create() -> Self { Self::default() }
    pub fn copy(&self) -> Self { self.clone() }

    pub fn wm_manager(&self) -> Option<Id> { self.wm }
    pub fn wm_window(&self) -> Option<Id> { self.window }
    pub fn wm_workspace(&self) -> Option<Id> { self.workspace }
    pub fn wm_screen(&self) -> Option<Id> { self.screen }
    pub fn wm_area(&self) -> Option<Id> { self.area }
    pub fn wm_region(&self) -> Option<Id> { self.region }
    pub fn wm_space_data(&self) -> Option<&str> { self.space_type.as_deref() }
    pub fn wm_space_is(&self, space: &str) -> bool { self.space_type.as_deref() == Some(space) }
    pub fn wm_operator_poll_msg_set(&mut self, msg: &str) {
        self.operator_poll_msg = Some(msg.into());
    }
    pub fn wm_operator_poll_msg_get(&self) -> Option<&str> { self.operator_poll_msg.as_deref() }
    pub fn wm_operator_poll_msg_clear(&mut self) { self.operator_poll_msg = None; }
    pub fn wm_interface_locked(&self) -> bool { self.interface_locked }

    pub fn data_main(&self) -> Option<Id> { self.main }
    pub fn data_scene(&self) -> Option<Id> { self.scene }
    pub fn data_view_layer(&self) -> Option<Id> { self.view_layer }
    pub fn data_collection(&self) -> Option<Id> { self.collection }
    pub fn data_active_object(&self) -> Option<Id> { self.active_object }
    pub fn data_edit_object(&self) -> Option<Id> { self.edit_object }
    pub fn data_edit_image(&self) -> Option<Id> { self.edit_image }
    pub fn data_depsgraph_pointer(&self) -> Option<Id> { self.depsgraph }
    pub fn data_mode_enum(&self) -> ObjectMode {
        self.active_object
            .and_then(|id| self.objects.iter().find(|o| o.id == id))
            .map_or(ObjectMode::Object, |o| o.mode)
    }
    pub fn data_mode_string(&self) -> &'static str { self.data_mode_enum().as_str() }

    fn filter_objects(&self, pred: impl Fn(&ObjectRecord) -> bool) -> Vec<Id> {
        self.objects.iter().filter(|o| pred(o)).map(|o| o.id).collect()
    }
    pub fn data_selected_objects(&self) -> Vec<Id> { self.filter_objects(|o| o.selected) }
    pub fn data_selected_editable_objects(&self) -> Vec<Id> {
        self.filter_objects(|o| o.selected && o.editable)
    }
    pub fn data_editable_objects(&self) -> Vec<Id> { self.filter_objects(|o| o.editable) }
    pub fn data_visible_objects(&self) -> Vec<Id> { self.filter_objects(|o| o.visible) }
    pub fn data_selectable_objects(&self) -> Vec<Id> {
        self.filter_objects(|o| o.visible && o.selectable)
    }
    pub fn data_selected_ids(&self) -> Vec<Id> { self.data_selected_objects() }

    /// Generic member lookup (`CTX_data_pointer_get` family): the store
    /// first, then well-known data members by name.
    pub fn data_pointer_get(&self, member: &str) -> Option<Id> {
        if let Some(id) = self.store.ptr_lookup(member) { return Some(id); }
        match member {
            "main" => self.main, "scene" => self.scene,
            "view_layer" => self.view_layer, "collection" => self.collection,
            "active_object" | "object" => self.active_object,
            "edit_object" => self.edit_object, "depsgraph" => self.depsgraph,
            _ => None,
        }
    }
    pub fn data_string_get(&self, member: &str) -> Option<String> {
        if let Some(s) = self.store.string_lookup(member) { return Some(s.into()); }
        match member {
            "mode" => Some(self.data_mode_string().into()),
            "engine" => self.engine_type.clone(),
            _ => None,
        }
    }
    pub fn data_int_get(&self, member: &str) -> Option<i64> {
        self.store.int_lookup(member)
    }
    pub fn data_dir(&self) -> Vec<String> {
        let mut names: Vec<String> = self.store.entries.keys().cloned().collect();
        names.extend(["main","scene","view_layer","collection","active_object",
                      "edit_object","depsgraph","mode"].iter().map(|s| s.to_string()));
        names.sort(); names.dedup(); names
    }
    pub fn data_equals(&self, member: &str, value: &ContextValue) -> bool {
        self.store.get(member) == Some(value)
    }

    pub fn member_logging_flag_set(&mut self, flag: u32) { self.logging_flag = flag; }
    pub fn member_logging_flag_get(&self) -> u32 { self.logging_flag }
    pub fn member_logging_get(&self) -> bool { self.logging_flag != ctx_log_flag::NONE }
    pub fn rna_disallow_write_set(&mut self, disallow: bool) { self.rna_write_disallowed = disallow; }
    pub fn member_rna_write_check(&self) -> bool { !self.rna_write_disallowed }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn context_queries() {
        let mut c = BContext::create();
        c.scene = Some(1); c.active_object = Some(10);
        c.objects = vec![
            ObjectRecord { id: 10, selected: true, visible: true, editable: true,
                           selectable: true, mode: ObjectMode::Edit },
            ObjectRecord { id: 11, selected: false, visible: true, editable: false,
                           selectable: true, mode: ObjectMode::Object },
        ];
        assert_eq!(c.data_selected_objects(), vec![10]);
        assert_eq!(c.data_mode_string(), "EDIT_MESH");
        assert_eq!(c.data_pointer_get("scene"), Some(1));
        c.store.add("answer", ContextValue::Int(42));
        assert_eq!(c.data_int_get("answer"), Some(42));
        assert!(c.data_dir().contains(&"answer".to_string()));
        c.wm_operator_poll_msg_set("no active object");
        assert_eq!(c.wm_operator_poll_msg_get(), Some("no active object"));
    }
}
