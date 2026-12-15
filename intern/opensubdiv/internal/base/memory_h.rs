//! Rust port of upstream Blender file `intern/opensubdiv/internal/base/memory.h` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/base/memory.h";
pub const ORIGINAL_LINES: u32 = 14;
pub const STATUS: &str = "written";

//! Original only pulls in MEM_guardedalloc.h inside the
//! `blender::opensubdiv` namespace; it declares nothing of its own.
//! The guarded-allocator contract used by this module is modelled here.

/// Allocation tag passed to the guarded allocator (MEM_CXX_CLASS_ALLOC_FUNCS
/// names in this module: "TopologyRefinerImpl", "OpenSubdiv_EvaluatorCacheImpl").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AllocTag(pub &'static str);

pub const TAG_TOPOLOGY_REFINER_IMPL: AllocTag = AllocTag("TopologyRefinerImpl");
pub const TAG_EVALUATOR_CACHE_IMPL: AllocTag = AllocTag("OpenSubdiv_EvaluatorCacheImpl");

/// Stand-in for guarded allocation: boxed value plus its tag, freed on drop
/// (the MEM_new/MEM_delete pairing of the original).
#[derive(Debug)]
pub struct GuardedBox<T> { value: Box<T>, tag: AllocTag }
impl<T> GuardedBox<T> {
    pub fn new(value: T, tag: AllocTag) -> Self { Self { value: Box::new(value), tag } }
    pub fn tag(&self) -> AllocTag { self.tag }
    pub fn get(&self) -> &T { &self.value }
    pub fn get_mut(&mut self) -> &mut T { &mut self.value }
    pub fn into_inner(self) -> T { *self.value }
}
impl<T> std::ops::Deref for GuardedBox<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.value }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guarded_box_roundtrip() {
        let mut b = GuardedBox::new(3i32, TAG_TOPOLOGY_REFINER_IMPL);
        *b.get_mut() += 1;
        assert_eq!(*b, 4);
        assert_eq!(b.into_inner(), 4);
    }
}
