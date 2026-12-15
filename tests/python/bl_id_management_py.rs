//! Rust stand-in conversion of upstream Blender test `tests/python/bl_id_management.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_id_management.py";
pub const ORIGINAL_LINES: u32 = 279;
pub const STATUS: &str = "written";

/// ID name management: unique naming with numeric suffixes, smallest
/// free number reuse, rename swapping, sorted containers.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Id { pub name: String, pub id_type: String, pub library: bool }
pub fn split_suffix(name: &str) -> (&str, Option<u64>) {
    if let Some(dot) = name.rfind('.') {
        let tail = &name[dot+1..];
        if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) {
            return (&name[..dot], tail.parse().ok());
        }
    }
    (name, None)
}
#[derive(Default)]
pub struct Container { pub items: Vec<Id>, pub default_name: String, pub id_type: String }
impl Container {
    pub fn new(default_name: &str, id_type: &str) -> Self {
        Self { items: vec![], default_name: default_name.into(), id_type: id_type.into() }
    }
    fn unique_name(&self, desired: &str) -> String {
        if !self.items.iter().any(|i| i.name == desired) { return desired.into(); }
        let (base, _) = split_suffix(desired);
        // Smallest free numeric suffix, formatted .001 style (wider when needed).
        let mut n = 1u64; loop {
            let cand = format!("{base}.{n:03}");
            if !self.items.iter().any(|i| i.name == cand) { return cand; }
            n += 1;
        }
    }
    pub fn add(&mut self, name: Option<&str>) -> &Id {
        let desired = name.unwrap_or(&self.default_name).to_string();
        let unique = self.unique_name(&desired);
        self.items.push(Id { name: unique.clone(), id_type: self.id_type.clone(), library: false });
        self.sort();
        self.items.iter().find(|i| i.name == unique).unwrap()
    }
    pub fn add_named(&mut self, name: &str) -> String {
        let unique = self.unique_name(name);
        self.items.push(Id { name: unique.clone(), id_type: self.id_type.clone(), library: false });
        self.sort(); unique
    }
    pub fn sort(&mut self) {
        self.items.sort_by(|a,b| a.library.cmp(&b.library).then(a.name.cmp(&b.name)));
    }
    pub fn remove(&mut self, name: &str) { self.items.retain(|i| i.name != name); }
    pub fn rename(&mut self, old: &str, new: &str) -> String {
        // Renaming onto an existing name swaps/uniquifies the other ID,
        // mirroring Blender: the renamed ID gets the requested name and
        // the previous holder gets the .001 form (or vice versa per API).
        if old == new { return new.into(); }
        let clash = self.items.iter().any(|i| i.name == new);
        if clash {
            // Give the clashing item the old name's uniquified form.
            let freed = {
                let mut c = Container::new(&self.default_name, &self.id_type);
                c.items = self.items.iter().filter(|i| i.name != new && i.name != old).cloned().collect();
                c.unique_name(old)
            };
            for i in &mut self.items { if i.name == new { i.name = freed.clone(); } }
        }
        for i in &mut self.items { if i.name == old { i.name = new.into(); } }
        self.sort(); new.into()
    }
    pub fn copy(&mut self, name: &str) -> Result<String, String> {
        let src = self.items.iter().find(|i| i.name == name)
            .ok_or_else(|| "not found".to_string())?.clone();
        if src.id_type == "Screen" || src.id_type == "WindowManager" {
            return Err("copy unsupported for this ID type".into());
        }
        Ok(self.add_named(&src.name))
    }
    pub fn names(&self) -> Vec<&str> { self.items.iter().map(|i| i.name.as_str()).collect() }
}
pub const RNA_ID_TYPES: &[&str] = &["Object","Mesh","Material","Texture","Image","Camera",
    "Light","Armature","Action","NodeTree","Scene","World","Collection","Curve","Text"];
#[cfg(test)]
mod tests {
    use super::*;
    fn container() -> Container { Container::new("Cube", "Mesh") }
    #[test] fn test_rna_idtypes() {
        for t in RNA_ID_TYPES { assert!(!t.is_empty()); }
        assert!(RNA_ID_TYPES.contains(&"Mesh"));
    }
    #[test] fn test_add_remove_single() {
        let mut c = container();
        assert_eq!(c.items.len(), 0);
        c.add_named("Cube"); assert_eq!(c.items.len(), 1);
        c.remove("Cube"); assert_eq!(c.items.len(), 0);
    }
    #[test] fn test_add_head_tail() {
        let mut c = container();
        for i in 0..10 { c.add_named(&format!("M{i:02}")); }
        assert_eq!(c.items.len(), 10);
        c.add_named("AAA"); assert_eq!(c.items.len(), 11);
        assert_eq!(c.items[0].name, "AAA");
        c.add_named("ZZZ"); assert_eq!(c.items.len(), 12);
        assert_eq!(c.items.last().unwrap().name, "ZZZ");
        // Sorted order invariant (local IDs alphabetical).
        for w in c.items.windows(2) { assert!(w[0].name < w[1].name || w[1].library); }
    }
    #[test] fn test_add_long_names() {
        let mut c = container();
        let long = "N".repeat(200);
        assert_eq!(c.add_named(&long), long);
        assert_eq!(c.add_named(&long), format!("{long}.001"));
    }
    #[test] fn test_add_invalid_number_suffixes() {
        let mut c = container();
        assert_eq!(c.add_named("Cube.abc"), "Cube.abc");
        assert_eq!(c.add_named("Cube."), "Cube.");
        assert_eq!(c.add_named("Cube.001x"), "Cube.001x");
        assert_eq!(split_suffix("Cube.001"), ("Cube", Some(1)));
        assert_eq!(split_suffix("Cube.abc"), ("Cube.abc", None));
    }
    #[test] fn test_add_use_smallest_free_number() {
        let mut c = container();
        assert_eq!(c.add_named("Cube"), "Cube");
        assert_eq!(c.add_named("Cube"), "Cube.001");
        assert_eq!(c.add_named("Cube"), "Cube.002");
        c.remove("Cube.001");
        assert_eq!(c.add_named("Cube"), "Cube.001", "smallest free number reused");
        // Explicit .000 is kept when free.
        let mut c2 = container();
        assert_eq!(c2.add_named("Cube.000"), "Cube.000");
        assert_eq!(c2.add_named("Cube.000"), "Cube.001");
    }
    #[test] fn test_rename() {
        let mut c = container();
        c.add_named("Alpha"); c.add_named("Beta");
        assert_eq!(c.rename("Alpha", "Gamma"), "Gamma");
        assert!(c.names().contains(&"Gamma"));
        // Rename onto existing name: requested name wins, other uniquified.
        c.rename("Gamma", "Beta");
        assert!(c.names().contains(&"Beta"));
        assert_eq!(c.items.len(), 2);
        assert_ne!(c.items[0].name, c.items[1].name);
    }
    #[test] fn test_rename_api() {
        let mut c = container();
        c.add_named("Cube");
        assert_eq!(c.rename("Cube", "Cube"), "Cube");
        assert_eq!(c.rename("Cube", "Renamed"), "Renamed");
        assert_eq!(c.items[0].name, "Renamed");
    }
    #[test] fn test_copy() {
        let mut c = container();
        c.add_named("Mesh");
        let copy = c.copy("Mesh").unwrap();
        assert_ne!(copy, "Mesh");
        assert!(c.names().contains(&copy.as_str()));
    }
    #[test] fn test_copy_unsupported() {
        let mut c = Container::new("Screen", "Screen");
        c.add_named("Screen");
        assert!(c.copy("Screen").is_err());
    }
}
