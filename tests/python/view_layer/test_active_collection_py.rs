//! Active-collection index walk over a stand-in layer-collection tree.
pub const ORIGINAL_PATH: &str = "tests/python/view_layer/test_active_collection.py";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written";

#[derive(Clone, Debug)]
pub struct LayerCollection { pub name: String, pub objects: Vec<String>, pub children: Vec<LayerCollection> }
impl LayerCollection {
    pub fn new(name: &str) -> Self { Self { name: name.into(), objects: vec![], children: vec![] } }
    pub fn flatten_names(&self, out: &mut Vec<String>) {
        out.push(self.name.clone());
        for c in &self.children { c.flatten_names(out); }
    }
}
#[derive(Clone, Debug)]
pub struct ViewLayer { pub name: String, pub root: LayerCollection, pub active_index: usize }
impl ViewLayer {
    pub fn active_name(&self) -> Option<String> {
        let mut names = Vec::new(); self.root.flatten_names(&mut names);
        names.into_iter().nth(self.active_index)
    }
}
/// layers.blend renamed collections 1..5, plus sub-zero/scorpion under "1"
/// (holding T.3b / T.3c), and the same sub-tree linked into a fresh layer.
pub fn fixture() -> ViewLayer {
    let mut scorpion = LayerCollection::new("scorpion"); scorpion.objects.push("T.3c".into());
    let mut subzero = LayerCollection::new("sub-zero"); subzero.objects.push("T.3b".into());
    subzero.children.push(scorpion.clone());
    let mut one = LayerCollection::new("1"); one.children.push(subzero.clone());
    let mut root = LayerCollection::new("Master Collection");
    root.children = vec![one, LayerCollection::new("2"), LayerCollection::new("3"),
                         LayerCollection::new("4"), LayerCollection::new("5"), subzero];
    ViewLayer { name: "Fresh new Layer".into(), root, active_index: 0 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_active_collection() {
        let mut layer = fixture();
        let lookup = ["Master Collection","1","sub-zero","scorpion","2","3","4","5","sub-zero","scorpion"];
        for (i, name) in lookup.iter().enumerate() {
            layer.active_index = i;
            assert_eq!(layer.active_name().as_deref(), Some(*name), "index {i}");
        }
    }
}
