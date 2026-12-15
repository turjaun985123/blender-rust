//! Private matrix interface: opaque matrix-state creation/discard, owned
//! by each GPU context.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_matrix_private.hh";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written-partial: matrix state body lives with the matrix unit";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MatrixStateHandle(pub u64);

#[derive(Debug, Default)]
pub struct MatrixStateRegistry {
    next: u64,
    live: Vec<MatrixStateHandle>,
}
impl MatrixStateRegistry {
    pub fn new() -> Self { Self { next: 1, live: Vec::new() } }
    pub fn create(&mut self) -> MatrixStateHandle {
        let handle = MatrixStateHandle(self.next);
        self.next += 1;
        self.live.push(handle);
        handle
    }
    pub fn discard(&mut self, handle: MatrixStateHandle) -> bool {
        if let Some(pos) = self.live.iter().position(|h| *h == handle) {
            self.live.remove(pos);
            true
        } else { false }
    }
    pub fn live_count(&self) -> usize { self.live.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_discard() {
        let mut registry = MatrixStateRegistry::new();
        let a = registry.create();
        let _b = registry.create();
        assert_eq!(registry.live_count(), 2);
        assert!(registry.discard(a));
        assert!(!registry.discard(a));
        assert_eq!(registry.live_count(), 1);
    }
}
