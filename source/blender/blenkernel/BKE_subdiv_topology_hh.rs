//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_subdiv_topology.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Topology queries on a Subdiv. Omissions: OpenSubdiv refiner; the
//! face-varying layer count is modelled on stored topology info.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_subdiv_topology.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Debug, Default)]
pub struct SubdivTopology { pub fvar_layers: i32, pub faces_num: i32, pub verts_num: i32 }
pub fn topology_num_fvar_layers_get(topology: Option<&SubdivTopology>) -> i32 {
    topology.map(|t| t.fvar_layers).unwrap_or(0)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn fvar_count() {
        assert_eq!(topology_num_fvar_layers_get(None), 0);
        assert_eq!(topology_num_fvar_layers_get(Some(&SubdivTopology {
            fvar_layers: 2, ..Default::default() })), 2);
    }
}
