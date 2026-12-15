//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_world.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! World datablock creation/evaluation. Omissions: DNA World and
//! depsgraph; creation registry and eval state ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_world.h";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Debug)]
pub struct World {
    pub name: String, pub color: [f32; 3], pub use_nodes: bool,
    pub evaluated: bool,
}
impl World {
    pub fn new(name: &str) -> Self { Self { name: name.into(), color: [0.05; 3],
        use_nodes: true, evaluated: false } }
    pub fn eval(&mut self) { self.evaluated = true; }
}
#[derive(Default)]
pub struct WorldRegistry { worlds: Vec<World> }
impl WorldRegistry {
    pub fn add(&mut self, name: &str) -> usize {
        let mut unique = name.to_string(); let mut i = 1;
        while self.worlds.iter().any(|w| w.name == unique) {
            unique = format!("{name}.{i:03}"); i += 1;
        }
        self.worlds.push(World::new(&unique));
        self.worlds.len() - 1
    }
    pub fn get_mut(&mut self, index: usize) -> Option<&mut World> { self.worlds.get_mut(index) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn add_and_eval() {
        let mut r = WorldRegistry::default();
        let i = r.add("World");
        r.get_mut(i).unwrap().eval();
        assert!(r.get_mut(i).unwrap().evaluated);
    }
}
