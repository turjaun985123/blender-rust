//! Rust conversion of `source/blender/draw/tests/draw_testing.cc`.
//!
//! Upstream this file implements `SetUp`/`TearDown` for the three backend
//! fixtures declared in the companion header: the base GPU fixture runs
//! first on setup and last on teardown, with the draw-engine mutexes
//! initialised in between. Here that ordering is an explicit, inspectable
//! event log ([`FixtureEvent`]) driven through a shared [`DrawMutexState`]
//! stand-in for the engine-wide mutexes, so a runner can verify the exact
//! sequence — and that mutex initialisation is balanced — without a GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/tests/draw_testing.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// GPU backend whose fixture implementation is being exercised. Mirrors the
/// three fixture classes of the companion header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Backend {
    OpenGl,
    Metal,
    Vulkan,
}

impl Backend {
    pub const ALL: [Backend; 3] = [Backend::OpenGl, Backend::Metal, Backend::Vulkan];

    pub fn fixture_name(self) -> &'static str {
        match self {
            Backend::OpenGl => "DrawOpenGLTest",
            Backend::Metal => "DrawMetalTest",
            Backend::Vulkan => "DrawVulkanTest",
        }
    }
}

/// One step of fixture setup/teardown, in the order upstream performs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureEvent {
    /// Base GPU fixture `SetUp` (context creation).
    GpuSetUp(Backend),
    /// Draw-engine mutexes initialised.
    MutexesInit,
    /// Draw-engine mutexes released.
    MutexesExit,
    /// Base GPU fixture `TearDown` (context destruction).
    GpuTearDown(Backend),
}

/// Stand-in for the engine-wide draw mutexes: a nesting counter, since
/// several fixtures may be alive over a suite run but each init must be
/// matched by exactly one exit.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DrawMutexState {
    pub depth: u32,
    pub total_inits: u32,
    pub total_exits: u32,
}

impl DrawMutexState {
    pub fn init(&mut self) {
        self.depth += 1;
        self.total_inits += 1;
    }

    /// Release one nesting level. Returns `false` (and changes nothing) if
    /// the mutexes were never initialised — the unbalanced-teardown bug
    /// this stand-in exists to catch.
    pub fn exit(&mut self) -> bool {
        if self.depth == 0 {
            return false;
        }
        self.depth -= 1;
        self.total_exits += 1;
        true
    }

    pub fn is_balanced(&self) -> bool {
        self.depth == 0 && self.total_inits == self.total_exits
    }
}

/// Why a fixture transition was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureError {
    SetupOutOfOrder,
    TeardownOutOfOrder,
    MutexUnderflow,
}

/// One backend fixture instance with its event log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawFixture {
    pub backend: Backend,
    pub is_set_up: bool,
    pub events: Vec<FixtureEvent>,
}

impl DrawFixture {
    pub fn new(backend: Backend) -> Self {
        Self {
            backend,
            is_set_up: false,
            events: Vec::new(),
        }
    }

    /// Upstream `SetUp`: base GPU fixture first, then draw mutexes.
    pub fn set_up(&mut self, mutexes: &mut DrawMutexState) -> Result<(), FixtureError> {
        if self.is_set_up {
            return Err(FixtureError::SetupOutOfOrder);
        }
        self.events.push(FixtureEvent::GpuSetUp(self.backend));
        mutexes.init();
        self.events.push(FixtureEvent::MutexesInit);
        self.is_set_up = true;
        Ok(())
    }

    /// Upstream `TearDown`: draw mutexes first, then base GPU fixture.
    pub fn tear_down(&mut self, mutexes: &mut DrawMutexState) -> Result<(), FixtureError> {
        if !self.is_set_up {
            return Err(FixtureError::TeardownOutOfOrder);
        }
        if !mutexes.exit() {
            return Err(FixtureError::MutexUnderflow);
        }
        self.events.push(FixtureEvent::MutexesExit);
        self.events.push(FixtureEvent::GpuTearDown(self.backend));
        self.is_set_up = false;
        Ok(())
    }
}

/// Run one full fixture cycle for `backend` against shared mutex state and
/// return the recorded event sequence.
pub fn run_fixture_cycle(
    backend: Backend,
    mutexes: &mut DrawMutexState,
) -> Result<Vec<FixtureEvent>, FixtureError> {
    let mut fixture = DrawFixture::new(backend);
    fixture.set_up(mutexes)?;
    fixture.tear_down(mutexes)?;
    Ok(fixture.events)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_teardown_order_matches_upstream() {
        for backend in Backend::ALL {
            let mut mutexes = DrawMutexState::default();
            let events = run_fixture_cycle(backend, &mut mutexes).unwrap();
            assert_eq!(
                events,
                vec![
                    FixtureEvent::GpuSetUp(backend),
                    FixtureEvent::MutexesInit,
                    FixtureEvent::MutexesExit,
                    FixtureEvent::GpuTearDown(backend),
                ]
            );
            assert!(mutexes.is_balanced());
        }
    }

    #[test]
    fn shared_mutexes_balance_across_backends() {
        let mut mutexes = DrawMutexState::default();
        for backend in Backend::ALL {
            run_fixture_cycle(backend, &mut mutexes).unwrap();
        }
        assert_eq!(mutexes.total_inits, 3);
        assert!(mutexes.is_balanced());
    }

    #[test]
    fn out_of_order_transitions_are_rejected() {
        let mut mutexes = DrawMutexState::default();
        let mut fixture = DrawFixture::new(Backend::OpenGl);
        assert_eq!(
            fixture.tear_down(&mut mutexes),
            Err(FixtureError::TeardownOutOfOrder)
        );
        fixture.set_up(&mut mutexes).unwrap();
        assert_eq!(
            fixture.set_up(&mut mutexes),
            Err(FixtureError::SetupOutOfOrder)
        );
        fixture.tear_down(&mut mutexes).unwrap();
        assert!(mutexes.is_balanced());
        assert!(!DrawMutexState::default().exit());
    }
}
