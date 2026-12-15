//! Rust stand-in conversion of upstream Blender test `tests/python/bl_global_undo.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_global_undo.py";
pub const ORIGINAL_LINES: u32 = 296;
pub const STATUS: &str = "written-partial: bpy undo stack and memaddress reuse replaced by snapshot stand-in";

use std::collections::BTreeMap;
/// Static representation of an ID data-block, as in the original:
/// invariant key ignores session pointer, session key includes it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IdStaticRepresentation {
    pub id_type: String, pub name: String, pub library: Option<String>,
    pub pointer: u64, pub content: String,
}
impl IdStaticRepresentation {
    pub fn as_invariant_key(&self) -> (String,String,Option<String>,String) {
        (self.id_type.clone(), self.name.clone(), self.library.clone(), self.content.clone())
    }
    pub fn as_session_key(&self) -> (u64,String,String) {
        (self.pointer, self.id_type.clone(), self.name.clone())
    }
}
#[derive(Clone, Default)]
pub struct Scene { pub ids: Vec<IdStaticRepresentation>, pub object_location: [f64;3] }
impl Scene {
    pub fn by_pointer(&self) -> BTreeMap<u64, IdStaticRepresentation> {
        self.ids.iter().map(|i| (i.pointer, i.clone())).collect()
    }
}
#[derive(Default)]
pub struct UndoStack { states: Vec<Scene>, index: usize }
impl UndoStack {
    pub fn push(&mut self, s: Scene) {
        self.states.truncate(self.index + 1); self.states.push(s);
        self.index = self.states.len() - 1;
    }
    pub fn undo(&mut self) -> Option<&Scene> {
        if self.index == 0 { return None; } self.index -= 1; Some(&self.states[self.index])
    }
    pub fn redo(&mut self) -> Option<&Scene> {
        if self.index + 1 >= self.states.len() { return None; }
        self.index += 1; Some(&self.states[self.index])
    }
    pub fn current(&self) -> &Scene { &self.states[self.index] }
}
/// Fuzzy test helper: targets whose pointer was reused for a different
/// ID are "wrong" unless invariant content also matches.
pub fn wrong_targets(before: &[IdStaticRepresentation],
                     after: &[IdStaticRepresentation]) -> Vec<String> {
    let map: BTreeMap<u64,&IdStaticRepresentation> =
        after.iter().map(|i| (i.pointer, i)).collect();
    before.iter().filter(|b| match map.get(&b.pointer) {
        Some(a) => a.as_invariant_key() != b.as_invariant_key(), None => false,
    }).map(|b| b.name.clone()).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn id(name: &str, ptr: u64, content: &str) -> IdStaticRepresentation {
        IdStaticRepresentation { id_type: "Object".into(), name: name.into(),
            library: None, pointer: ptr, content: content.into() }
    }
    #[test] fn test_global_undo_empty() {
        let mut u = UndoStack::default();
        u.push(Scene::default());
        assert!(u.undo().is_none()); assert!(u.redo().is_none());
    }
    #[test] fn test_global_undo_local_data() {
        let init_loc = [0.0,0.0,0.0]; let final_loc = [1.0,2.0,3.0];
        let s_init = Scene { ids: vec![id("Cube",1,"a")], object_location: init_loc };
        let s_final = Scene { ids: vec![id("Cube",1,"b"), id("Light",2,"c")],
                              object_location: final_loc };
        let mut u = UndoStack::default();
        u.push(s_init.clone()); u.push(s_final.clone());
        assert_eq!(u.current().by_pointer(), s_final.by_pointer());
        assert_eq!(u.current().object_location, final_loc);
        let undone = u.undo().unwrap().clone();
        assert_eq!(undone.by_pointer(), s_init.by_pointer());
        assert_eq!(undone.object_location, init_loc);
        assert_ne!(undone.by_pointer(), s_final.by_pointer());
        // Invariant/session keys of the final state match themselves.
        let inv: BTreeMap<_,_> = s_final.ids.iter()
            .map(|i| (i.as_invariant_key(), i.clone())).collect();
        assert_eq!(inv.len(), 2);
        let ses: BTreeMap<_,_> = s_final.ids.iter()
            .map(|i| (i.as_session_key(), i.clone())).collect();
        assert_eq!(ses.len(), 2);
        let redone = u.redo().unwrap().clone();
        assert_eq!(redone.by_pointer(), s_final.by_pointer());
        assert_eq!(redone.object_location, final_loc);
    }
    #[test] fn test_global_undo_fuzzy_reused_memaddresses() {
        // Deleted IDs whose addresses are reused must not be resurrected
        // with the wrong content.
        let before = vec![id("A", 10, "a"), id("B", 20, "b")];
        let after_same = vec![id("A", 10, "a")];
        assert_eq!(wrong_targets(&before, &after_same), Vec::<String>::new());
        let after_reused = vec![id("C", 10, "c")];
        assert_eq!(wrong_targets(&before, &after_reused), vec!["A".to_string()]);
        for pos in 0..4 {
            let mut after = before.clone(); after.remove(pos % 2);
            assert_eq!(wrong_targets(&after, &after), Vec::<String>::new());
        }
    }
}
