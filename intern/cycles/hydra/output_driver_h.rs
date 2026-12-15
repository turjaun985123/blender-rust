//! Rust port of `intern/cycles/hydra/output_driver.h`: declaration of the
//! output driver writing render tiles into Hydra AOV render buffers.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/output_driver.h";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written-partial: Cycles OutputDriver base and session pointer are stand-ins";

/// AOV names treated as ID passes when writing tiles.
pub const ID_AOVS: &[&str] = &["primId", "elementId", "instanceId"];
pub fn is_id_aov(name: &str) -> bool { ID_AOVS.contains(&name) }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HdCyclesOutputDriver {
    pub has_session: bool,
    pub tiles_written: u64,
    pub tiles_updated: u64,
}
impl HdCyclesOutputDriver {
    pub fn new(has_session: bool) -> Self {
        Self { has_session, ..Default::default() }
    }
    pub fn interface() -> &'static [&'static str] {
        &["write_render_tile", "update_render_tile"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn id_aovs() {
        assert!(is_id_aov("primId") && is_id_aov("instanceId"));
        assert!(!is_id_aov("color"));
    }
}
