//! Unit-test process bootstrap: the ordered list of subsystems that
//! must be initialised before blenkernel tests run, and the matching
//! teardown. Order matters (logging/threads first, RNA after the ID
//! types it describes, icons last with a first-dynamic-id above every
//! static icon id).
//!
//! Self-contained conversion: the registry, ordering, idempotence and
//! partial-teardown logic are real; the subsystem entry points
//! themselves belong to their own modules and are invoked through the
//! `SubsystemHooks` trait supplied by the caller.

use std::collections::HashSet;
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/gtest_setup.cc";
pub const ORIGINAL_LINES: usize = 104;
pub const STATUS: &str = "written-partial: real subsystem init/exit bodies (CLG, threads, RNA, depsgraph, ImBuf, render engines, sound, FFTW, movie, sequencer, shader-fx, volumes, particles, materials, brush, node system, icons) live in their own modules and are reached only via SubsystemHooks; no global process state is touched";

/// First dynamic icon id handed to the icon system. Must exceed the
/// last static icon id, which is not visible from blenkernel.
pub const ICONS_FIRST_DYNAMIC_ID: i32 = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Subsystem {
    Logging,
    Threads,
    CppTypes,
    MultiFunction,
    IdTypes,
    IdPropertyStructTypes,
    Modifiers,
    SequencerModifiers,
    ShaderFx,
    Volumes,
    DepsgraphNodeTypes,
    Callbacks,
    AppDir,
    TaskScheduler,
    FftwFloat,
    ImBuf,
    Movie,
    Rna,
    RenderTextureRng,
    RenderEngines,
    NodeSystem,
    BrushSystem,
    ParticleRng,
    Sound,
    Materials,
    ImBufCache,
    Icons,
}

/// Setup order, exactly as the original sequence runs it.
pub const SETUP_ORDER: &[Subsystem] = &[
    Subsystem::Logging,
    Subsystem::Threads,
    Subsystem::CppTypes,
    Subsystem::MultiFunction,
    Subsystem::IdTypes,
    Subsystem::IdPropertyStructTypes,
    Subsystem::Modifiers,
    Subsystem::SequencerModifiers,
    Subsystem::ShaderFx,
    Subsystem::Volumes,
    Subsystem::DepsgraphNodeTypes,
    Subsystem::Callbacks,
    Subsystem::AppDir,
    Subsystem::TaskScheduler,
    Subsystem::FftwFloat,
    Subsystem::ImBuf,
    Subsystem::Movie,
    Subsystem::Rna,
    Subsystem::RenderTextureRng,
    Subsystem::RenderEngines,
    Subsystem::NodeSystem,
    Subsystem::BrushSystem,
    Subsystem::ParticleRng,
    Subsystem::Sound,
    Subsystem::Materials,
    Subsystem::ImBufCache,
    Subsystem::Icons,
];

/// Teardown order. Note it is *not* the reverse of setup: only the
/// subsystems with an exit entry point appear, in the original order.
pub const TEARDOWN_ORDER: &[Subsystem] = &[
    Subsystem::Icons,
    Subsystem::Materials,
    Subsystem::NodeSystem,
    Subsystem::Rna,
    Subsystem::Threads,
    Subsystem::RenderTextureRng,
    Subsystem::RenderEngines,
    Subsystem::TaskScheduler,
    Subsystem::BrushSystem,
    Subsystem::Sound,
    Subsystem::Callbacks,
    Subsystem::AppDir,
    Subsystem::ImBufCache,
    Subsystem::ImBuf,
    Subsystem::IdPropertyStructTypes,
    Subsystem::Logging,
];

impl Subsystem {
    pub fn name(self) -> &'static str {
        match self {
            Subsystem::Logging => "CLG",
            Subsystem::Threads => "threads",
            Subsystem::CppTypes => "cpp_types",
            Subsystem::MultiFunction => "multi_function",
            Subsystem::IdTypes => "idtype",
            Subsystem::IdPropertyStructTypes => "idprop_struct_types",
            Subsystem::Modifiers => "modifiers",
            Subsystem::SequencerModifiers => "sequencer_modifiers",
            Subsystem::ShaderFx => "shader_fx",
            Subsystem::Volumes => "volumes",
            Subsystem::DepsgraphNodeTypes => "depsgraph_node_types",
            Subsystem::Callbacks => "callbacks",
            Subsystem::AppDir => "appdir",
            Subsystem::TaskScheduler => "task_scheduler",
            Subsystem::FftwFloat => "fftw_float",
            Subsystem::ImBuf => "imbuf",
            Subsystem::Movie => "movie",
            Subsystem::Rna => "rna",
            Subsystem::RenderTextureRng => "render_texture_rng",
            Subsystem::RenderEngines => "render_engines",
            Subsystem::NodeSystem => "node_system",
            Subsystem::BrushSystem => "brush_system",
            Subsystem::ParticleRng => "particle_rng",
            Subsystem::Sound => "sound",
            Subsystem::Materials => "materials",
            Subsystem::ImBufCache => "imbuf_cache",
            Subsystem::Icons => "icons",
        }
    }
    pub fn has_teardown(self) -> bool {
        TEARDOWN_ORDER.contains(&self)
    }
}

/// Entry points owned by other modules. `icons_init` receives the
/// first dynamic icon id; everything else is parameterless.
pub trait SubsystemHooks {
    fn init(&mut self, subsystem: Subsystem);
    fn exit(&mut self, subsystem: Subsystem);
    fn icons_init(&mut self, first_dynamic_id: i32) {
        let _ = first_dynamic_id;
        self.init(Subsystem::Icons);
    }
}

/// Tracks which subsystems are up so setup/teardown are idempotent
/// and a teardown after a partial setup only exits what started.
#[derive(Default)]
pub struct GtestEnvironment {
    active: HashSet<Subsystem>,
    setup_done: bool,
}

impl GtestEnvironment {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_active(&self, subsystem: Subsystem) -> bool {
        self.active.contains(&subsystem)
    }
    pub fn active_count(&self) -> usize {
        self.active.len()
    }

    /// Run the full setup sequence once; later calls are no-ops
    /// (matching a process-wide test fixture).
    pub fn gtest_setup(&mut self, hooks: &mut dyn SubsystemHooks) {
        if self.setup_done {
            return;
        }
        for &subsystem in SETUP_ORDER {
            if subsystem == Subsystem::Icons {
                hooks.icons_init(ICONS_FIRST_DYNAMIC_ID);
            } else {
                hooks.init(subsystem);
            }
            self.active.insert(subsystem);
        }
        self.setup_done = true;
    }

    /// Exit, in teardown order, the subsystems that are still active
    /// and have an exit entry point. Subsystems without one stay
    /// marked active (they are process-lifetime registrations).
    pub fn gtest_teardown(&mut self, hooks: &mut dyn SubsystemHooks) {
        for &subsystem in TEARDOWN_ORDER {
            if self.active.remove(&subsystem) {
                hooks.exit(subsystem);
            }
        }
        self.setup_done = false;
    }
}

/// Process-wide environment, mirroring the original free functions.
static ENVIRONMENT: Mutex<Option<GtestEnvironment>> = Mutex::new(None);

pub fn gtest_setup(hooks: &mut dyn SubsystemHooks) {
    let mut guard = ENVIRONMENT.lock().unwrap_or_else(|e| e.into_inner());
    guard.get_or_insert_with(GtestEnvironment::new).gtest_setup(hooks);
}

pub fn gtest_teardown(hooks: &mut dyn SubsystemHooks) {
    let mut guard = ENVIRONMENT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(env) = guard.as_mut() {
        env.gtest_teardown(hooks);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Recorder {
        log: Vec<String>,
    }
    impl SubsystemHooks for Recorder {
        fn init(&mut self, s: Subsystem) {
            self.log.push(format!("init:{}", s.name()));
        }
        fn exit(&mut self, s: Subsystem) {
            self.log.push(format!("exit:{}", s.name()));
        }
        fn icons_init(&mut self, first: i32) {
            self.log.push(format!("icons:{first}"));
        }
    }

    #[test]
    fn setup_order_and_icons_id() {
        let mut env = GtestEnvironment::new();
        let mut rec = Recorder::default();
        env.gtest_setup(&mut rec);
        assert_eq!(rec.log.len(), SETUP_ORDER.len());
        assert_eq!(rec.log.first().unwrap(), "init:CLG");
        assert_eq!(rec.log.last().unwrap(), "icons:4096");
        // RNA comes after ID types; icons are last.
        let pos = |name: &str| rec.log.iter().position(|l| l.ends_with(name)).unwrap();
        assert!(pos("idtype") < pos("rna"));
        assert!(pos("imbuf") < pos("rna"));
        // Second setup is a no-op.
        env.gtest_setup(&mut rec);
        assert_eq!(rec.log.len(), SETUP_ORDER.len());
    }

    #[test]
    fn teardown_only_exits_what_has_exit() {
        let mut env = GtestEnvironment::new();
        let mut rec = Recorder::default();
        env.gtest_setup(&mut rec);
        rec.log.clear();
        env.gtest_teardown(&mut rec);
        assert_eq!(rec.log.len(), TEARDOWN_ORDER.len());
        assert_eq!(rec.log.first().unwrap(), "exit:icons");
        assert_eq!(rec.log.last().unwrap(), "exit:CLG");
        // Process-lifetime registrations remain marked active.
        assert!(env.is_active(Subsystem::IdTypes));
        assert!(!env.is_active(Subsystem::Rna));
        // Teardown again: nothing left with an exit point.
        rec.log.clear();
        env.gtest_teardown(&mut rec);
        assert!(rec.log.is_empty());
    }

    #[test]
    fn orders_are_consistent() {
        for s in TEARDOWN_ORDER {
            assert!(SETUP_ORDER.contains(s), "{s:?} torn down but never set up");
        }
        let mut seen = HashSet::new();
        for s in SETUP_ORDER {
            assert!(seen.insert(s), "duplicate setup {s:?}");
        }
    }
}
