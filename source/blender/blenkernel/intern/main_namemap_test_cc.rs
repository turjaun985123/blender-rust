//! Rust port of `main_namemap_test.cc`: the global name-map uniqueness
//! scenario, run against a self-contained model of ID creation and the
//! global name map (the full implementation lives in the
//! `main_namemap_cc` port; files here are self-contained).

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/main_namemap_test.cc";
pub const ORIGINAL_LINES: usize = 102;
pub const STATUS: &str = "written-partial: gtest harness and real BKE_id_new ID creation replaced by a local model; the global_map_uniqueness scenario and its assertions are ported";

/// ID types used by the scenario.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdType {
    Library,
    Collection,
    Object,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Id {
    pub id_type: IdType,
    pub name: String,
    /// Owning library index, `None` for local IDs.
    pub library: Option<usize>,
}

/// Split `Foo.001` into (`Foo`, 1); no numeric suffix means value 0.
fn split_name_number(name: &str) -> (String, u32) {
    if let Some(dot) = name.rfind('.') {
        let suffix = &name[dot + 1..];
        if !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(value) = suffix.parse::<u32>() {
                return (name[..dot].to_string(), value);
            }
        }
    }
    (name.to_string(), 0)
}

fn format_name(base: &str, value: u32) -> String {
    if value == 0 {
        base.to_string()
    } else {
        format!("{base}.{value:03}")
    }
}

/// Minimal Main with local-scope uniquification on creation and a
/// global name map counting (type, base, value) across all libraries.
#[derive(Default)]
pub struct Main {
    pub ids: Vec<Id>,
    /// Global map: (type, base) -> value -> use count.
    global_counts: HashMap<(IdType, String), HashMap<u32, usize>>,
}

impl Main {
    pub fn new() -> Self {
        Main::default()
    }

    pub fn count(&self, id_type: IdType) -> usize {
        self.ids.iter().filter(|id| id.id_type == id_type).count()
    }

    fn register_global(&mut self, id: &Id) {
        let (base, value) = split_name_number(&id.name);
        *self
            .global_counts
            .entry((id.id_type, base))
            .or_default()
            .entry(value)
            .or_insert(0) += 1;
    }

    fn unregister_global(&mut self, id: &Id) {
        let (base, value) = split_name_number(&id.name);
        if let Some(values) = self.global_counts.get_mut(&(id.id_type, base)) {
            if let Some(count) = values.get_mut(&value) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    values.remove(&value);
                }
            }
        }
    }

    /// `BKE_id_new` / `BKE_id_new_in_lib`: uniquify within the
    /// (type, library) scope, then register globally.
    pub fn id_new(&mut self, id_type: IdType, library: Option<usize>, name: &str) -> usize {
        let (base, requested) = split_name_number(name);
        let taken: Vec<u32> = self
            .ids
            .iter()
            .filter(|id| id.id_type == id_type && id.library == library)
            .filter_map(|id| {
                let (other_base, value) = split_name_number(&id.name);
                (other_base == base).then_some(value)
            })
            .collect();
        let value = if !taken.contains(&requested) {
            requested
        } else {
            (1..).find(|v| !taken.contains(v)).expect("free suffix")
        };
        let id = Id { id_type, name: format_name(&base, value), library };
        self.register_global(&id);
        self.ids.push(id);
        self.ids.len() - 1
    }

    /// `BKE_main_namemap_remove_id`.
    pub fn namemap_remove_id(&mut self, index: usize) {
        let id = self.ids[index].clone();
        self.unregister_global(&id);
    }

    /// `BKE_main_global_namemap_get_unique_name`: rename the ID to the
    /// smallest globally unused suffix for its base name.
    pub fn global_get_unique_name(&mut self, index: usize) {
        let id = self.ids[index].clone();
        let (base, _) = split_name_number(&id.name);
        let used = self
            .global_counts
            .get(&(id.id_type, base.clone()))
            .cloned()
            .unwrap_or_default();
        let value = if !used.contains_key(&0) {
            0
        } else {
            (1..).find(|v| !used.contains_key(v)).expect("free suffix")
        };
        self.ids[index].name = format_name(&base, value);
        let renamed = self.ids[index].clone();
        self.register_global(&renamed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Port of `BMainNameMapTest.global_map_uniqueness`.
    #[test]
    fn global_map_uniqueness() {
        let mut bmain = Main::new();
        assert_eq!(bmain.count(IdType::Library), 0);
        assert_eq!(bmain.count(IdType::Collection), 0);
        assert_eq!(bmain.count(IdType::Object), 0);

        let lib_1 = bmain.id_new(IdType::Library, None, "Library");
        assert_eq!(bmain.ids[lib_1].name, "Library");
        let lib_2 = bmain.id_new(IdType::Library, None, "Library");
        assert_eq!(bmain.ids[lib_2].name, "Library.001");

        let coll_1 = bmain.id_new(IdType::Collection, None, "IDName");
        assert_eq!(bmain.ids[coll_1].name, "IDName");
        let coll_2 = bmain.id_new(IdType::Collection, None, "IDName");
        assert_eq!(bmain.ids[coll_2].name, "IDName.001");

        let ob_1 = bmain.id_new(IdType::Object, None, "IDName");
        assert_eq!(bmain.ids[ob_1].name, "IDName");
        let ob_2 = bmain.id_new(IdType::Object, None, "IDName");
        assert_eq!(bmain.ids[ob_2].name, "IDName.001");

        let ob_1_lib_1 = bmain.id_new(IdType::Object, Some(lib_1), "IDName");
        assert_eq!(bmain.ids[ob_1_lib_1].name, "IDName");
        let ob_2_lib_1 = bmain.id_new(IdType::Object, Some(lib_1), "IDName");
        assert_eq!(bmain.ids[ob_2_lib_1].name, "IDName.001");

        let ob_1_lib_2 = bmain.id_new(IdType::Object, Some(lib_2), "IDName");
        assert_eq!(bmain.ids[ob_1_lib_2].name, "IDName");
        let ob_2_lib_2 = bmain.id_new(IdType::Object, Some(lib_2), "IDName");
        assert_eq!(bmain.ids[ob_2_lib_2].name, "IDName.001");
        let ob_3_lib_2 = bmain.id_new(IdType::Object, Some(lib_2), "IDName.003");
        assert_eq!(bmain.ids[ob_3_lib_2].name, "IDName.003");

        // Globally unique name for ob_1_lib_1: values 0, 1 and 3 are in
        // use across libraries, so it becomes IDName.002.
        bmain.namemap_remove_id(ob_1_lib_1);
        bmain.global_get_unique_name(ob_1_lib_1);
        assert_eq!(bmain.ids[ob_1_lib_1].name, "IDName.002");

        // Then ob_2_lib_1: 0..3 all used, so IDName.004.
        bmain.namemap_remove_id(ob_2_lib_1);
        bmain.global_get_unique_name(ob_2_lib_1);
        assert_eq!(bmain.ids[ob_2_lib_1].name, "IDName.004");
    }
}
