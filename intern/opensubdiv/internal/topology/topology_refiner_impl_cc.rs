//! Rust port of upstream Blender file `intern/opensubdiv/internal/topology/topology_refiner_impl.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/topology/topology_refiner_impl.cc";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

//! TopologyRefinerImpl constructor (refiner = nullptr) and destructor
//! (delete refiner).

#[derive(Clone, Debug, Default)]
pub struct TopologyRefinerStandIn { pub num_base_faces: i32 }

#[derive(Clone, Debug, Default)]
pub struct TopologyRefinerImpl {
    pub topology_refiner: Option<Box<TopologyRefinerStandIn>>,
    pub settings_is_adaptive: bool,
    pub settings_level: i32,
    pub base_verts_num: i32,
}
impl TopologyRefinerImpl {
    pub fn new() -> Self {
        Self { topology_refiner: None, ..Self::default() }
    }
    // Destructor deletes topology_refiner: Drop of the Box.
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn starts_null() {
        assert!(TopologyRefinerImpl::new().topology_refiner.is_none());
    }
}
