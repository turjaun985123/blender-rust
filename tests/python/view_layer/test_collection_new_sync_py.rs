//! New-collection syncing into an existing view layer.
pub const ORIGINAL_PATH: &str = "tests/python/view_layer/test_collection_new_sync.py";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";
use std::collections::BTreeSet;

#[derive(Clone, Debug)]
pub struct Collection { pub name: String, pub children: Vec<Collection> }
#[derive(Clone, Debug)]
pub struct ViewLayer { pub name: String, pub root: Collection }
impl ViewLayer {
    pub fn child_names(&self) -> BTreeSet<String> {
        self.root.children.iter().map(|c| c.name.clone()).collect()
    }
    /// Outliner collection_new: appends the next numbered collection.
    pub fn collection_new(&mut self) -> &'static str {
        let n = self.root.children.len() + 1;
        self.root.children.push(Collection { name: format!("Collection {n}"), children: vec![] });
        "FINISHED"
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_view_layer_syncing() {
        let mut layer = ViewLayer { name: "All".into(), root: Collection {
            name: "Master Collection".into(),
            children: vec![Collection{name:"Collection 1".into(),children:vec![]}] } };
        assert_eq!(layer.root.name, "Master Collection");
        assert_eq!(layer.child_names(), BTreeSet::from(["Collection 1".to_string()]));
        assert_eq!(layer.collection_new(), "FINISHED");
        assert_eq!(layer.child_names(),
            BTreeSet::from(["Collection 1".to_string(), "Collection 2".to_string()]));
    }
}
