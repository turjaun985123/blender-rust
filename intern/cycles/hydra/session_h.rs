//! Rust port of `intern/cycles/hydra/session.h`: declaration of the
//! render-param session wrapper and its scene lock.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/session.h";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written-partial: HdRenderParam base, Cycles Session/Scene and mutex are stand-ins";

pub const DEFAULT_STAGE_METERS_PER_UNIT: f64 = 0.01;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AovBinding { pub name: String, pub buffer: Option<String> }

/// RAII scene lock stand-in: records lock depth for the session.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SceneLock { pub locked: bool, pub scene_present: bool }
impl SceneLock {
    pub fn acquire(scene_present: bool) -> Self { Self { locked: true, scene_present } }
    pub fn release(&mut self) { self.locked = false; }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HdCyclesSession {
    pub own_session: bool,
    pub keep_nodes: bool,
    pub stage_meters_per_unit: f64,
    pub aov_bindings: Vec<AovBinding>,
    pub display_aov_binding: Option<AovBinding>,
}
impl HdCyclesSession {
    /// Wrap an externally-owned session (file reader): nodes are kept.
    pub fn from_existing(keep_nodes: bool) -> Self {
        Self { own_session: false, keep_nodes,
               stage_meters_per_unit: DEFAULT_STAGE_METERS_PER_UNIT,
               aov_bindings: Vec::new(), display_aov_binding: None }
    }
    /// Own a freshly created session.
    pub fn owned() -> Self {
        Self { own_session: true, keep_nodes: false,
               stage_meters_per_unit: DEFAULT_STAGE_METERS_PER_UNIT,
               aov_bindings: Vec::new(), display_aov_binding: None }
    }
    pub fn set_stage_meters_per_unit(&mut self, v: f64) {
        self.stage_meters_per_unit = v;
    }
    pub fn interface() -> &'static [&'static str] {
        &["UpdateScene", "GetStageMetersPerUnit", "SetStageMetersPerUnit",
          "GetDisplayAovBinding", "SetDisplayAovBinding", "GetAovBindings",
          "SyncAovBindings", "RemoveAovBinding"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ownership_variants() {
        assert!(!HdCyclesSession::from_existing(true).own_session);
        assert!(HdCyclesSession::owned().own_session);
        assert_eq!(HdCyclesSession::owned().stage_meters_per_unit, 0.01);
        let mut lock = SceneLock::acquire(true);
        lock.release();
        assert!(!lock.locked);
    }
}
