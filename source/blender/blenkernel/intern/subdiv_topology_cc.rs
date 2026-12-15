//! Querying the topology refiner for face-varying channel count.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_topology.cc";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written-partial: OpenSubdiv TopologyRefinerImpl base-level FVar query modelled as trait (no OpenSubdiv in self-contained file)";

pub trait TopologyRefiner {
    fn base_level_num_fvar_channels(&self) -> i32;
}

/// `None` mirrors a build without OpenSubdiv, for which original returns 0.
#[derive(Clone, Debug, Default)]
pub struct Subdiv<R> {
    pub topology_refiner: Option<R>,
}

pub fn topology_num_fvar_layers_get<R: TopologyRefiner>(subdiv: &Subdiv<R>) -> i32 {
    match &subdiv.topology_refiner {
        Some(r) => r.base_level_num_fvar_channels(),
        None => 0,
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct StaticRefiner {
    pub num_fvar_channels: i32,
}
impl TopologyRefiner for StaticRefiner {
    fn base_level_num_fvar_channels(&self) -> i32 {
        self.num_fvar_channels
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts() {
        let s = Subdiv {
            topology_refiner: Some(StaticRefiner {
                num_fvar_channels: 3,
            }),
        };
        assert_eq!(topology_num_fvar_layers_get(&s), 3);
        let none: Subdiv<StaticRefiner> = Subdiv::default();
        assert_eq!(topology_num_fvar_layers_get(&none), 0);
    }
}
