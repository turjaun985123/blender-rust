//! Editor undo interface: grouped pushes, operator pushes, pop/redo,
//! undo operators, operator repeat, validity / redo / memfile
//! compatibility queries, edit-mode object restore helpers, and the
//! undo-system type registry. The stack model is real; memfile
//! encode/decode of Main is recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_undo.hh";
pub const ORIGINAL_LINES: u32 = 188;
pub const STATUS: &str = "written-partial: memfile encode/decode recorded as actions";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UndoEncodeHints(pub i32);
impl UndoEncodeHints {
    pub const NONE: Self = Self(0);
    pub fn is_legacy_compatible(self) -> bool { self.0 & 1 == 0 }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UndoAction {
    EncodeMemfile { name: String },
    DecodeMemfile { name: String },
    RegisterOperator(&'static str),
    RegisterUndoType(&'static str),
    RepeatOperator { idname: String },
    Warn(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct UndoStep {
    pub name: String,
    pub operator_idname: Option<String>,
    pub memfile_bytes: usize,
    pub grouped: bool,
    pub hints: UndoEncodeHints,
}

#[derive(Clone, Debug, Default)]
pub struct UndoStack {
    pub steps: Vec<UndoStep>,
    /// Index of the current state; steps after it are redo steps.
    pub active: Option<usize>,
    pub group_depth: u32,
    pub group_name: Option<String>,
    pub memfile_compatible: bool,
    pub changed_id_tags: Vec<u64>,
}
impl UndoStack {
    pub fn new() -> Self {
        Self { memfile_compatible: true, ..Default::default() }
    }
    pub fn is_state_valid(&self) -> bool {
        self.active.map(|i| i < self.steps.len()).unwrap_or(self.steps.is_empty())
    }
    pub fn group_begin(&mut self) { self.group_depth += 1; }
    pub fn group_end(&mut self) {
        self.group_depth = self.group_depth.saturating_sub(1);
        if self.group_depth == 0 { self.group_name = None; }
    }
    fn truncate_redo(&mut self) {
        if let Some(active) = self.active {
            self.steps.truncate(active + 1);
        } else {
            self.steps.clear();
        }
    }
    pub fn push(&mut self, name: &str, hints: UndoEncodeHints) -> UndoAction {
        self.truncate_redo();
        self.steps.push(UndoStep { name: name.into(), operator_idname: None,
            memfile_bytes: 0, grouped: self.group_depth > 0, hints });
        self.active = Some(self.steps.len() - 1);
        UndoAction::EncodeMemfile { name: name.into() }
    }
    pub fn push_op(&mut self, idname: &str, name: &str) -> UndoAction {
        self.truncate_redo();
        self.steps.push(UndoStep { name: name.into(),
            operator_idname: Some(idname.into()), memfile_bytes: 0,
            grouped: self.group_depth > 0, hints: UndoEncodeHints::NONE });
        self.active = Some(self.steps.len() - 1);
        UndoAction::EncodeMemfile { name: name.into() }
    }
    /// Grouped push: consecutive pushes inside one group collapse
    /// into the group's first step (name kept from the group).
    pub fn grouped_push(&mut self, name: &str, hints: UndoEncodeHints) -> Option<UndoAction> {
        if self.group_depth > 0 {
            if self.group_name.is_some() {
                // Already have the group step; refresh its encoding.
                return Some(UndoAction::EncodeMemfile {
                    name: self.group_name.clone().unwrap() });
            }
            self.group_name = Some(name.into());
        }
        Some(self.push(name, hints))
    }
    pub fn grouped_push_op(&mut self, idname: &str, name: &str) -> Option<UndoAction> {
        if self.group_depth > 0 && self.group_name.is_some() {
            return Some(UndoAction::EncodeMemfile {
                name: self.group_name.clone().unwrap() });
        }
        if self.group_depth > 0 { self.group_name = Some(name.into()); }
        Some(self.push_op(idname, name))
    }
    pub fn pop(&mut self) -> Option<UndoAction> {
        let active = self.active?;
        if active == 0 { return None; }
        self.active = Some(active - 1);
        Some(UndoAction::DecodeMemfile { name: self.steps[active - 1].name.clone() })
    }
    pub fn pop_op(&mut self, idname: &str) -> Option<UndoAction> {
        let active = self.active?;
        if self.steps[active].operator_idname.as_deref() != Some(idname) {
            return None;
        }
        self.pop()
    }
    pub fn redo(&mut self) -> Option<UndoAction> {
        let active = self.active?;
        if active + 1 >= self.steps.len() { return None; }
        self.active = Some(active + 1);
        Some(UndoAction::DecodeMemfile { name: self.steps[active + 1].name.clone() })
    }
    pub fn has_redo_step(&self) -> bool {
        self.active.map(|i| i + 1 < self.steps.len()).unwrap_or(false)
    }
    pub fn is_valid(&self, undoname: &str) -> bool {
        self.steps.iter().any(|s| s.name == undoname)
    }
    pub fn is_memfile_compatible(&self) -> bool { self.memfile_compatible }
    pub fn autosave_compatible(&self) -> bool {
        self.memfile_compatible && self.is_state_valid()
    }
    pub fn memfile_id_changed_tag(&mut self, id: u64) {
        if !self.changed_id_tags.contains(&id) {
            self.changed_id_tags.push(id);
        }
    }
    pub fn total_memory(&self) -> usize {
        self.steps.iter().map(|s| s.memfile_bytes).sum()
    }
    /// History entries for the undo-history operator menu.
    pub fn history(&self) -> Vec<(String, bool)> {
        self.steps.iter().enumerate()
            .map(|(i, s)| (s.name.clone(), Some(i) == self.active)).collect()
    }
}

pub const UNDO_OPERATORS: &[&str] = &[
    "ED_OT_undo", "ED_OT_undo_push", "ED_OT_redo",
    "ED_OT_undo_redo", "ED_OT_undo_history",
];
pub fn undo_operators_register() -> Vec<UndoAction> {
    UNDO_OPERATORS.iter().map(|id| UndoAction::RegisterOperator(id)).collect()
}

/// Repeat the last operator: only when the active step came from an
/// operator that supports repeat.
pub fn undo_operator_repeat(stack: &UndoStack, repeatable: &[&str]) -> Option<UndoAction> {
    let step = &stack.steps[stack.active?];
    let idname = step.operator_idname.as_ref()?;
    if repeatable.contains(&idname.as_str()) {
        Some(UndoAction::RepeatOperator { idname: idname.clone() })
    } else { None }
}

/// Legacy-undo compatibility for one RNA property: properties on IDs
/// with custom data need the new encode path.
pub fn undo_is_legacy_compatible_for_property(id_has_custom_data: bool,
                                              prop_is_pointer: bool)
                                              -> Option<UndoEncodeHints> {
    if id_has_custom_data && prop_is_pointer {
        None
    } else {
        Some(UndoEncodeHints::NONE)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct EditModeObject {
    pub object: u64,
    pub base: u64,
    pub in_edit_mode: bool,
    pub visible_in_view_layer: bool,
}
pub fn editmode_objects_from_view_layer(objects: &[EditModeObject]) -> Vec<u64> {
    objects.iter().filter(|o| o.in_edit_mode && o.visible_in_view_layer)
        .map(|o| o.object).collect()
}
pub fn editmode_bases_from_view_layer(objects: &[EditModeObject]) -> Vec<u64> {
    objects.iter().filter(|o| o.in_edit_mode && o.visible_in_view_layer)
        .map(|o| o.base).collect()
}

/// After undo, re-validate the edit-mode scene/view-layer pointers
/// against the windows; falls back to the reference scene.
pub fn object_editmode_validate_scene(window_scenes: &[u64], scene: Option<u64>,
                                      scene_ref: u64) -> u64 {
    match scene {
        Some(s) if window_scenes.contains(&s) => s,
        _ => scene_ref,
    }
}

/// Restore edit-mode flags on the objects that had them, by id.
pub fn object_editmode_restore(objects: &mut [EditModeObject], edit_ids: &[u64]) -> usize {
    let mut restored = 0;
    for obj in objects.iter_mut() {
        let was = obj.in_edit_mode;
        obj.in_edit_mode = edit_ids.contains(&obj.object);
        if obj.in_edit_mode && !was { restored += 1; }
    }
    restored
}

pub fn object_set_active_or_warn(objects: &[EditModeObject], object: u64,
                                 info: &str) -> Option<UndoAction> {
    if objects.iter().any(|o| o.object == object && o.visible_in_view_layer) {
        None
    } else {
        Some(UndoAction::Warn(format!(
            "Object {object} not in view layer ({info})")))
    }
}

pub const UNDO_TYPES: &[&str] = &[
    "MemFile", "Image", "Text", "Sculpt", "Armature", "Mesh", "Curve",
];
#[derive(Clone, Debug, Default)]
pub struct UndoSysRegistry { pub initialized: bool }
impl UndoSysRegistry {
    pub fn type_init(&mut self) -> Vec<UndoAction> {
        if self.initialized { return Vec::new(); }
        self.initialized = true;
        UNDO_TYPES.iter().map(|t| UndoAction::RegisterUndoType(t)).collect()
    }
    pub fn type_free(&mut self) { self.initialized = false; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn push_pop_redo_and_grouping() {
        let mut stack = UndoStack::new();
        stack.push("Original", UndoEncodeHints::NONE);
        stack.group_begin();
        stack.grouped_push("Move", UndoEncodeHints::NONE);
        stack.grouped_push("Move", UndoEncodeHints::NONE);
        stack.group_end();
        assert_eq!(stack.steps.len(), 2);
        assert!(stack.pop().is_some());
        assert!(stack.has_redo_step());
        assert!(stack.redo().is_some());
        assert!(!stack.has_redo_step());
        stack.pop();
        stack.push_op("OBJECT_OT_delete", "Delete");
        assert!(!stack.has_redo_step());
        assert_eq!(undo_operator_repeat(&stack, &["OBJECT_OT_delete"]),
            Some(UndoAction::RepeatOperator { idname: "OBJECT_OT_delete".into() }));
    }
    #[test]
    fn editmode_restore() {
        let mut objs = vec![
            EditModeObject { object: 1, base: 11, in_edit_mode: false, visible_in_view_layer: true },
            EditModeObject { object: 2, base: 12, in_edit_mode: true, visible_in_view_layer: true },
        ];
        assert_eq!(object_editmode_restore(&mut objs, &[1]), 1);
        assert_eq!(editmode_objects_from_view_layer(&objs), vec![1]);
    }
}
