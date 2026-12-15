//! Moving a same-named collection next to its namesake forces a rename.
pub const ORIGINAL_PATH: &str = "tests/python/view_layer/test_collection_rename_b.py";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Collections { pub names: Vec<String>, pub parents: Vec<Option<usize>> }
impl Collections {
    /// master{ one="Collection", two="Collection.001"{ sub="Collection" } }
    pub fn setup() -> (Self, HashMap<&'static str, usize>) {
        let c = Self { names: vec!["Master Collection".into(),"Collection".into(),
                                   "Collection.001".into(),"Collection".into()],
                       parents: vec![None,Some(0),Some(0),Some(2)] };
        assert_eq!(c.names[1], c.names[3]);
        (c, HashMap::from([("master",0),("one",1),("two",2),("sub",3)]))
    }
    fn reparent(&mut self, idx: usize, parent: usize) {
        self.parents[idx]=Some(parent);
        if self.names.iter().enumerate().any(|(i,n)| i!=idx && *n==self.names[idx] && self.parents[i]==Some(parent)) {
            self.names[idx]=format!("{}.001", self.names[idx]);
        }
    }
    pub fn move_above(&mut self, idx: usize, target: usize) { let p=self.parents[target].unwrap(); self.reparent(idx,p); }
    pub fn move_below(&mut self, idx: usize, target: usize) { let p=self.parents[target].unwrap(); self.reparent(idx,p); }
    pub fn move_into(&mut self, idx: usize, target: usize) { self.reparent(idx,target); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_move_above() { let (mut c,m)=Collections::setup();
        c.move_above(m["sub"], m["one"]); assert_ne!(c.names[m["one"]], c.names[m["sub"]]); }
    #[test] fn test_move_below() { let (mut c,m)=Collections::setup();
        c.move_below(m["sub"], m["one"]); assert_ne!(c.names[m["one"]], c.names[m["sub"]]); }
    #[test] fn test_move_into() { let (mut c,m)=Collections::setup();
        c.move_into(m["sub"], m["master"]); assert_ne!(c.names[m["one"]], c.names[m["sub"]]); }
}
