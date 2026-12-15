//! Rust equivalent of upstream `animdata_test.cc`: related-ID lookup tests.
//! Stand-ins: IDs are indices into a `Main`; a material/world owns a node tree.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/animdata_test.cc";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IdKind { Material, World, NodeTree, Other }

#[derive(Clone, Debug)]
pub struct Id {
    pub name: String,
    pub kind: IdKind,
    pub nodetree: Option<usize>,
    pub owner: Option<usize>,
}

#[derive(Default, Debug)]
pub struct Main { pub ids: Vec<Id> }

impl Main {
    pub fn new() -> Self { Self::default() }
    fn add(&mut self, name: &str, kind: IdKind) -> usize {
        self.ids.push(Id { name: name.into(), kind, nodetree: None, owner: None });
        self.ids.len() - 1
    }
    /// Owner plus its embedded node tree, as ID creation does for
    /// materials/worlds (they receive a default node tree).
    pub fn new_with_nodetree(&mut self, name: &str, kind: IdKind) -> usize {
        let owner = self.add(name, kind);
        let tree = self.add(&format!("{name}Tree"), IdKind::NodeTree);
        self.ids[owner].nodetree = Some(tree);
        self.ids[tree].owner = Some(owner);
        owner
    }
}

/// Itself plus embedded node tree, or (for a node tree) itself plus owner.
pub fn find_related_ids(main: &Main, id: usize) -> Vec<usize> {
    let mut related = vec![id];
    if let Some(tree) = main.ids[id].nodetree { related.push(tree); }
    if let Some(owner) = main.ids[id].owner {
        if !related.contains(&owner) { related.push(owner); }
    }
    related
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fixture { main: Main, material: usize, world: usize }
    fn fixture() -> Fixture {
        let mut main = Main::new();
        let material = main.new_with_nodetree("MAMaterial", IdKind::Material);
        let world = main.new_with_nodetree("WOWorld", IdKind::World);
        Fixture { main, material, world }
    }
    #[test]
    fn find_related_ids_material() {
        let f = fixture();
        let tree = f.main.ids[f.material].nodetree.unwrap();
        for start in [f.material, tree] {
            let related = find_related_ids(&f.main, start);
            assert!(related.contains(&f.material));
            assert!(related.contains(&tree));
        }
    }
    #[test]
    fn find_related_ids_world() {
        let f = fixture();
        let tree = f.main.ids[f.world].nodetree.expect("world has node tree");
        for start in [f.world, tree] {
            let related = find_related_ids(&f.main, start);
            assert!(related.contains(&f.world));
            assert!(related.contains(&tree));
        }
    }
    #[test]
    fn unrelated_id_is_alone() {
        let mut main = Main::new();
        let id = main.add("OBCube", IdKind::Other);
        assert_eq!(find_related_ids(&main, id), vec![id]);
    }
}
