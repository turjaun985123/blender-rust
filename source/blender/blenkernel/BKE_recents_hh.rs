//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_recents.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Recently-used values persisted per section (e.g. last directories).
//! Omissions: on-disk JSON persistence (in-memory store with a
//! serialise/deserialise round-trip instead).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_recents.hh";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq)]
pub enum RecentValue { Text(String), Integer(i64), Float(f64), Bool(bool) }
#[derive(Default)]
pub struct RecentsStore {
    pub sections: HashMap<String, HashMap<String, RecentValue>>,
    pub initialized: bool,
    pub dirty: bool,
}
impl RecentsStore {
    pub fn init(&mut self) { self.initialized = true; }
    pub fn ensure_init(&mut self) { if !self.initialized { self.init(); } }
    pub fn get(&self, section: &str, key: &str) -> Option<&RecentValue> {
        self.sections.get(section)?.get(key)
    }
    pub fn set(&mut self, section: &str, key: &str, value: RecentValue) {
        self.ensure_init();
        self.sections.entry(section.into()).or_default().insert(key.into(), value);
        self.dirty = true;
    }
    pub fn remove(&mut self, section: &str, key: &str) {
        if let Some(s) = self.sections.get_mut(section) {
            if s.remove(key).is_some() { self.dirty = true; }
        }
    }
    pub fn remove_section(&mut self, section: &str) {
        if self.sections.remove(section).is_some() { self.dirty = true; }
    }
    /// Save = serialise to a simple line format; returns the payload.
    pub fn save(&mut self) -> String {
        self.dirty = false;
        let mut lines = Vec::new();
        let mut sections: Vec<_> = self.sections.iter().collect();
        sections.sort_by(|a, b| a.0.cmp(b.0));
        for (section, items) in sections {
            let mut items: Vec<_> = items.iter().collect();
            items.sort_by(|a, b| a.0.cmp(b.0));
            for (key, value) in items {
                let encoded = match value {
                    RecentValue::Text(s) => format!("s:{s}"),
                    RecentValue::Integer(i) => format!("i:{i}"),
                    RecentValue::Float(f) => format!("f:{f}"),
                    RecentValue::Bool(b) => format!("b:{b}"),
                };
                lines.push(format!("{section}\t{key}\t{encoded}"));
            }
        }
        lines.join("\n")
    }
    pub fn load(&mut self, payload: &str) {
        self.sections.clear();
        for line in payload.lines() {
            let mut parts = line.splitn(3, '\t');
            if let (Some(section), Some(key), Some(encoded)) =
                (parts.next(), parts.next(), parts.next()) {
                let value = if let Some(s) = encoded.strip_prefix("s:") {
                    RecentValue::Text(s.into())
                } else if let Some(s) = encoded.strip_prefix("i:") {
                    RecentValue::Integer(s.parse().unwrap_or(0))
                } else if let Some(s) = encoded.strip_prefix("f:") {
                    RecentValue::Float(s.parse().unwrap_or(0.0))
                } else if let Some(s) = encoded.strip_prefix("b:") {
                    RecentValue::Bool(s == "true")
                } else { continue };
                self.sections.entry(section.into()).or_default()
                    .insert(key.into(), value);
            }
        }
        self.initialized = true; self.dirty = false;
    }
}
/// A named section handle over a shared store.
pub struct Section<'a> {
    pub name: String,
    pub store: &'a Mutex<RecentsStore>,
}
impl<'a> Section<'a> {
    pub fn new(name: &str, store: &'a Mutex<RecentsStore>) -> Self {
        Self { name: name.into(), store }
    }
    pub fn get_text(&self, key: &str) -> Option<String> {
        match self.store.lock().unwrap().get(&self.name, key) {
            Some(RecentValue::Text(s)) => Some(s.clone()), _ => None,
        }
    }
    pub fn set_text(&self, key: &str, value: &str) {
        self.store.lock().unwrap().set(&self.name, key, RecentValue::Text(value.into()));
    }
    pub fn remove(&self, key: &str) { self.store.lock().unwrap().remove(&self.name, key); }
    pub fn remove_section(&self) { self.store.lock().unwrap().remove_section(&self.name); }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn recents_roundtrip() {
    let store = Mutex::new(RecentsStore::default());
    let section = Section::new("file", &store);
    section.set_text("last_dir", "/home/user");
    assert_eq!(section.get_text("last_dir").as_deref(), Some("/home/user"));
    let payload = store.lock().unwrap().save();
    let mut restored = RecentsStore::default();
    restored.load(&payload);
    assert_eq!(restored.get("file", "last_dir"),
               Some(&RecentValue::Text("/home/user".into())));
    section.remove("last_dir");
    assert!(section.get_text("last_dir").is_none());
} }
