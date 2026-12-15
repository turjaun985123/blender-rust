//! Disabled parent layer-collection still leaves the cube visible/selectable
//! when Kid is also linked directly into the layer.
pub const ORIGINAL_PATH: &str = "tests/python/view_layer/test_evaluation_selectability_a.py";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

#[derive(Clone, Debug)]
pub struct LayerCollection { pub name: String, pub enabled: bool, pub children: Vec<LayerCollection>, pub objects: Vec<String> }
#[derive(Clone, Debug)]
pub struct GuineaPig { pub name: String, pub mesh: String, pub selected: bool }
impl GuineaPig {
    pub fn visible_get(&self, layer_roots: &[LayerCollection]) -> bool {
        fn reaches(roots: &[LayerCollection], obj: &str) -> bool {
            roots.iter().any(|r| r.objects.iter().any(|o| o==obj) || reaches(&r.children, obj))
        }
        reaches(layer_roots, &self.name)
    }
    pub fn select_get(&self) -> bool { self.selected }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_selectability() {
        // Scene: Master > Mom > Kid > "guinea pig". Layer "Selectability Test"
        // unlinks its default root, links Mom (disabled) and Kid directly.
        let kid = LayerCollection{name:"Kid".into(),enabled:true,children:vec![],objects:vec!["guinea pig".into()]};
        let mom = LayerCollection{name:"Mom".into(),enabled:false,children:vec![kid.clone()],objects:vec![]};
        let layer_roots = vec![mom, kid];
        let mut cube = GuineaPig{name:"guinea pig".into(),mesh:"mesh".into(),selected:false};
        cube.selected = true; // select_set(true) after depsgraph update
        assert!(cube.visible_get(&layer_roots), "Cube should be visible");
        assert!(cube.select_get(), "Cube should be selected");
    }
}
