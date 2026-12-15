//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_undo_system.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Undo stack/types/steps. Omissions: memfile encode/decode and ID
//! remapping internals; stack navigation, grouping and limits ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_undo_system.hh";
pub const ORIGINAL_LINES: u32 = 423;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UndoEncodeHints(pub u32);
impl UndoEncodeHints {
    pub const NONE: Self = Self(0);
    pub const PRE_MEMFILE_CHANGES: Self = Self(1 << 1);
    pub const HAS_MEMFILE_CHANGES_ONLY: Self = Self(1 << 2);
}
#[derive(Clone, Debug, Default)]
pub struct UndoRefId { pub has_ptr: bool, pub name: String, pub library_filepath_abs: String }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UndoStepDir { Redo = 1, Undo = -1, Invalid = 0 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UndoPushReturn(pub u32);
pub const UNDO_PUSH_RET_FAILURE: UndoPushReturn = UndoPushReturn(0);
pub const UNDO_PUSH_RET_SUCCESS: UndoPushReturn = UndoPushReturn(1 << 0);
pub const UNDO_PUSH_RET_OVERRIDE_CHANGED: UndoPushReturn = UndoPushReturn(1 << 1);
pub const UNDOTYPE_FLAG_NEED_CONTEXT_FOR_ENCODE: u32 = 1 << 0;
pub const UNDOTYPE_FLAG_DECODE_ACTIVE_STEP: u32 = 1 << 1;
pub const UNDOTYPE_FLAG_ENCODE_PRE_MEMFILE_SUPPORTED: u32 = 1 << 2;
#[derive(Clone, Debug, Default)]
pub struct UndoType {
    pub identifier: String, pub flags: u32, pub step_size: usize,
    pub hooks: Vec<&'static str>,
}
pub const UNDOSYS_TYPE_IMAGE: &str = "Image";
pub const UNDOSYS_TYPE_MEMFILE: &str = "MemFile";
pub const UNDOSYS_TYPE_PAINTCURVE: &str = "PaintCurve";
pub const UNDOSYS_TYPE_PARTICLE: &str = "Particle";
pub const UNDOSYS_TYPE_SCULPT: &str = "Sculpt";
pub const UNDOSYS_TYPE_TEXT: &str = "Text";
pub fn undosys_type_is_memfile_skip(identifier: &str) -> bool {
    identifier == UNDOSYS_TYPE_IMAGE
}
#[derive(Clone, Debug, Default)]
pub struct UndoStep {
    pub name: String, pub type_identifier: String, pub data_size: usize,
    pub skip: bool, pub use_memfile_step: bool, pub use_old_bmain_data: bool,
    pub is_applied: bool,
}
#[derive(Clone, Debug, Default)]
pub struct UndoStack {
    pub steps: Vec<UndoStep>, pub step_active: Option<usize>,
    pub step_active_memfile: Option<usize>, pub step_init: Option<usize>,
    pub group_level: i32,
}
impl UndoStack {
    pub fn new() -> Self { Self::default() }
    pub fn clear(&mut self) { *self = Self::default(); }
    pub fn clear_active(&mut self) {
        if let Some(active) = self.step_active {
            self.steps.truncate(active + 1);
        }
    }
    pub fn has_undo(&self, name: Option<&str>) -> bool {
        match self.step_active {
            Some(i) => i > 0 && name.map(|n| self.steps[..i].iter().any(|s| s.name == n))
                .unwrap_or(true),
            None => false,
        }
    }
    pub fn has_redo(&self) -> bool {
        self.step_active.map(|i| i + 1 < self.steps.len()).unwrap_or(false)
    }
    pub fn group_begin(&mut self) { self.group_level += 1; }
    pub fn group_end(&mut self) { self.group_level = (self.group_level - 1).max(0); }
    pub fn step_push_init(&mut self, name: &str, type_identifier: &str) -> usize {
        self.clear_active();
        self.steps.push(UndoStep { name: name.into(),
            type_identifier: type_identifier.into(), is_applied: true, ..Default::default() });
        self.step_active = Some(self.steps.len() - 1);
        self.steps.len() - 1
    }
    pub fn step_find_by_type(&self, identifier: &str) -> Option<usize> {
        self.steps.iter().rposition(|s| s.type_identifier == identifier)
    }
    pub fn step_find_by_name(&self, name: &str) -> Option<usize> {
        self.steps.iter().rposition(|s| s.name == name)
    }
    pub fn active_with_type(&self, identifier: &str) -> Option<usize> {
        let active = self.step_active?;
        if self.steps[active].type_identifier == identifier { Some(active) } else { None }
    }
    pub fn step_load_data(&mut self, target: usize) -> bool {
        if target >= self.steps.len() { return false; }
        self.step_active = Some(target);
        for (i, s) in self.steps.iter_mut().enumerate() { s.is_applied = i <= target; }
        true
    }
    pub fn step_undo(&mut self) -> bool {
        match self.step_active {
            Some(i) if i > 0 => self.step_load_data(i - 1),
            _ => false,
        }
    }
    pub fn step_redo(&mut self) -> bool {
        match self.step_active {
            Some(i) if i + 1 < self.steps.len() => self.step_load_data(i + 1),
            _ => false,
        }
    }
    pub fn step_same_type_next(&self, index: usize) -> Option<usize> {
        let id = &self.steps.get(index)?.type_identifier;
        (index + 1..self.steps.len()).find(|i| &self.steps[*i].type_identifier == id)
    }
    pub fn step_same_type_prev(&self, index: usize) -> Option<usize> {
        let id = &self.steps.get(index)?.type_identifier;
        (0..index).rev().find(|i| &self.steps[*i].type_identifier == id)
    }
    pub fn limit_steps_and_memory(&mut self, max_steps: i32, memory_limit: usize) {
        while (max_steps > 0 && self.steps.len() > max_steps as usize)
            || (memory_limit > 0
                && self.steps.iter().map(|s| s.data_size).sum::<usize>() > memory_limit
                && self.steps.len() > 1) {
            self.steps.remove(0);
            let dec = |o: &mut Option<usize>| {
                if let Some(v) = o { *v = v.saturating_sub(1); }
            };
            dec(&mut self.step_active); dec(&mut self.step_active_memfile);
            dec(&mut self.step_init);
        }
    }
    pub fn print(&self) -> String {
        self.steps.iter().enumerate().map(|(i, s)| format!(
            "{i}: {} ({}){}", s.name, s.type_identifier,
            if Some(i) == self.step_active { " *" } else { "" }))
            .collect::<Vec<_>>().join("\n")
    }
}
#[derive(Default)]
pub struct UndoTypeRegistry { types: Vec<UndoType> }
impl UndoTypeRegistry {
    pub fn append(&mut self, t: UndoType) { self.types.push(t); }
    pub fn foreach<F: FnMut(&UndoType) -> bool>(&self, mut f: F) -> bool {
        for t in &self.types { if !f(t) { return false; } }
        true
    }
    pub fn free_all(&mut self) { self.types.clear(); }
    pub fn from_identifier(&self, id: &str) -> Option<&UndoType> {
        self.types.iter().find(|t| t.identifier == id)
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn stack_navigation() {
        let mut s = UndoStack::new();
        s.step_push_init("Init", UNDOSYS_TYPE_MEMFILE);
        s.step_push_init("Move", UNDOSYS_TYPE_MEMFILE);
        assert!(s.has_undo(None) && !s.has_redo());
        assert!(s.step_undo() && s.has_redo());
        assert!(s.step_redo());
        s.limit_steps_and_memory(1, 0);
        assert_eq!(s.steps.len(), 1);
    }
}
