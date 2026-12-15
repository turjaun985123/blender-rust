//! Sibling-scoped collection renaming over a stand-in family tree.
pub const ORIGINAL_PATH: &str = "tests/python/view_layer/test_collection_rename_a.py";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written";
use std::collections::HashMap;

/// Arena tree: master > grandma{ mom{son,daughter}, uncle{cousin} }, grandpa.
#[derive(Clone, Debug)]
pub struct Collections { pub names: Vec<String>, pub parents: Vec<Option<usize>> }
impl Collections {
    pub fn setup_family() -> (Self, HashMap<&'static str, usize>) {
        let names = ["Master Collection","grandma","grandpa","mom","son","daughter","uncle","cousin"];
        let parents = vec![None,Some(0),Some(0),Some(1),Some(3),Some(3),Some(1),Some(6)];
        let lookup = names.iter().enumerate().skip(1).map(|(i,n)| (*n,i)).collect();
        (Self{names:names.iter().map(|s|s.to_string()).collect(),parents}, lookup)
    }
    fn sibling_clash(&self, idx: usize, name: &str) -> bool {
        self.names.iter().enumerate().any(|(i,n)| i!=idx && n==name && self.parents[i]==self.parents[idx])
    }
    /// Rename; sibling clash gets a numeric suffix, non-siblings may match.
    pub fn rename(&mut self, idx: usize, desired: &str) {
        if self.sibling_clash(idx, desired) {
            let mut k = 1;
            loop { let cand = format!("{desired}.{k:03}");
                if !self.sibling_clash(idx,&cand) { self.names[idx]=cand; return; } k+=1; }
        } else { self.names[idx]=desired.to_string(); }
    }
    pub fn add_child(&mut self, parent: usize, desired: &str) -> usize {
        self.names.push(String::new()); self.parents.push(Some(parent));
        let idx=self.names.len()-1; self.rename(idx,desired); idx
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_rename_a() { let (mut c,f)=Collections::setup_family();
        let d=c.names[f["daughter"]].clone(); c.rename(f["mom"],&d);
        assert_eq!(c.names[f["mom"]], c.names[f["daughter"]]); }
    #[test] fn test_rename_b() { let (mut c,f)=Collections::setup_family();
        let d=c.names[f["grandpa"]].clone(); c.rename(f["grandma"],&d);
        assert_ne!(c.names[f["grandma"]], c.names[f["grandpa"]]); }
    #[test] fn test_rename_c() { let (mut c,f)=Collections::setup_family();
        let d=c.names[f["daughter"]].clone(); c.rename(f["cousin"],&d);
        assert_eq!(c.names[f["cousin"]], c.names[f["daughter"]]); }
    #[test] fn test_rename_d() { let (mut c,f)=Collections::setup_family();
        let d=c.names[f["daughter"]].clone(); c.rename(f["son"],&d);
        assert_ne!(c.names[f["son"]], c.names[f["daughter"]]); }
    #[test] fn test_rename_e() { let (mut c,f)=Collections::setup_family();
        let d=c.names[f["grandpa"]].clone(); c.rename(f["grandma"],&d);
        assert_ne!(c.names[f["grandma"]], c.names[f["grandpa"]]); }
    #[test] fn test_add_equal_name_a() { let (mut c,f)=Collections::setup_family();
        let d=c.names[f["daughter"]].clone(); let other=c.add_child(f["mom"],&d);
        assert_ne!(c.names[other], c.names[f["daughter"]]); }
    #[test] fn test_add_equal_name_b() { let (mut c,f)=Collections::setup_family();
        let d=c.names[f["daughter"]].clone(); let aunt=c.add_child(f["grandma"],&d);
        assert_eq!(c.names[aunt], c.names[f["daughter"]]); }
    #[test] fn test_add_equal_name_c() { let (mut c,f)=Collections::setup_family();
        let d=c.names[f["mom"]].clone(); let aunt=c.add_child(f["grandma"],&d);
        assert_ne!(c.names[aunt], c.names[f["mom"]]); }
}
