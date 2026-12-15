//! Rust conversion of `source/blender/draw/tests/draw_testing.hh`.
//!
//! Upstream this header declares one GoogleTest fixture class per GPU
//! backend (OpenGL, Metal, Vulkan), each deriving from the matching GPU test
//! fixture, plus macros that register a plain `test_<name>()` function once
//! per enabled backend. Here the fixtures become one [`DrawTestFixture`]
//! parameterised by [`Backend`], and the macro expansion becomes the pure
//! function [`expanded_cases`], so registration is data a test runner can
//! inspect instead of preprocessor output. Backend availability is modelled
//! by [`Backend::is_compiled_in`], mirroring the upstream build flags: a
//! backend that is not compiled in registers no cases at all.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/tests/draw_testing.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 63;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// GPU backend a draw test fixture runs against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Backend {
    OpenGl,
    Metal,
    Vulkan,
}

impl Backend {
    /// All backends upstream defines a fixture for, in header order.
    pub const ALL: [Backend; 3] = [Backend::OpenGl, Backend::Metal, Backend::Vulkan];

    /// Fixture class name upstream uses for this backend.
    pub fn fixture_name(self) -> &'static str {
        match self {
            Backend::OpenGl => "DrawOpenGLTest",
            Backend::Metal => "DrawMetalTest",
            Backend::Vulkan => "DrawVulkanTest",
        }
    }

    /// Registration macro upstream uses for this backend.
    pub fn macro_name(self) -> &'static str {
        match self {
            Backend::OpenGl => "DRAW_OPENGL_TEST",
            Backend::Metal => "DRAW_METAL_TEST",
            Backend::Vulkan => "DRAW_VULKAN_TEST",
        }
    }

    /// Build flag that enables this backend's fixture upstream.
    pub fn build_flag(self) -> &'static str {
        match self {
            Backend::OpenGl => "WITH_OPENGL_BACKEND",
            Backend::Metal => "WITH_METAL_BACKEND",
            Backend::Vulkan => "WITH_VULKAN_BACKEND",
        }
    }

    /// Whether this backend is compiled in. The stand-in build enables all
    /// three so every case is at least registered; a real backend port
    /// narrows this to the backends it can actually create a context for.
    pub fn is_compiled_in(self) -> bool {
        match self {
            Backend::OpenGl | Backend::Metal | Backend::Vulkan => true,
        }
    }
}

/// Lifecycle state of a draw test fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureState {
    /// Constructed, `SetUp` not yet run.
    Fresh,
    /// GPU context created and draw mutexes initialised.
    Ready,
    /// `TearDown` has run; the fixture must not be reused.
    TornDown,
}

/// Why a fixture lifecycle transition was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureError {
    /// `SetUp` called on a fixture that is not fresh.
    SetupOutOfOrder,
    /// `TearDown` called before `SetUp` or twice.
    TeardownOutOfOrder,
    /// Backend not compiled into this build.
    BackendUnavailable,
}

/// Base fixture for draw test cases: sets up and tears down the GPU part
/// around each test, exactly the role of the upstream fixture classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawTestFixture {
    pub backend: Backend,
    pub state: FixtureState,
    /// Nesting depth of the draw-engine mutex initialisation this fixture
    /// holds (1 while ready, 0 otherwise).
    pub mutex_depth: u32,
}

impl DrawTestFixture {
    pub fn new(backend: Backend) -> Self {
        Self {
            backend,
            state: FixtureState::Fresh,
            mutex_depth: 0,
        }
    }

    /// Mirror of upstream `SetUp`: base GPU fixture first, then the draw
    /// mutexes. Rejects a second setup and unavailable backends.
    pub fn set_up(&mut self) -> Result<(), FixtureError> {
        if !self.backend.is_compiled_in() {
            return Err(FixtureError::BackendUnavailable);
        }
        if self.state != FixtureState::Fresh {
            return Err(FixtureError::SetupOutOfOrder);
        }
        self.mutex_depth += 1;
        self.state = FixtureState::Ready;
        Ok(())
    }

    /// Mirror of upstream `TearDown`: draw mutexes first, then the base GPU
    /// fixture — the reverse order of [`Self::set_up`].
    pub fn tear_down(&mut self) -> Result<(), FixtureError> {
        if self.state != FixtureState::Ready {
            return Err(FixtureError::TeardownOutOfOrder);
        }
        self.mutex_depth = self.mutex_depth.saturating_sub(1);
        self.state = FixtureState::TornDown;
        Ok(())
    }

    pub fn is_ready(&self) -> bool {
        self.state == FixtureState::Ready
    }
}

/// One registered test case after macro expansion: a fixture plus the plain
/// test function it forwards to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredCase {
    pub backend: Backend,
    pub fixture: &'static str,
    /// Case name as written in the registration macro.
    pub name: String,
    /// Plain function the case body calls (`test_<name>` upstream).
    pub function: String,
}

/// Expand one `DRAW_TEST(name)` registration: one case per compiled-in
/// backend, in header order. A backend that is not compiled in contributes
/// nothing, matching the empty upstream macro definition.
pub fn expanded_cases(name: &str) -> Vec<RegisteredCase> {
    Backend::ALL
        .iter()
        .filter(|backend| backend.is_compiled_in())
        .map(|backend| RegisteredCase {
            backend: *backend,
            fixture: backend.fixture_name(),
            name: name.to_string(),
            function: format!("test_{name}"),
        })
        .collect()
}

/// Expand a whole list of `DRAW_TEST` registrations.
pub fn expanded_suite(names: &[&str]) -> Vec<RegisteredCase> {
    names.iter().flat_map(|name| expanded_cases(name)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_backend_has_fixture_macro_and_flag() {
        for backend in Backend::ALL {
            assert!(backend.fixture_name().starts_with("Draw"));
            assert!(backend.macro_name().starts_with("DRAW_"));
            assert!(backend.build_flag().starts_with("WITH_"));
        }
    }

    #[test]
    fn fixture_lifecycle_is_ordered() {
        let mut fixture = DrawTestFixture::new(Backend::Vulkan);
        assert_eq!(fixture.tear_down(), Err(FixtureError::TeardownOutOfOrder));
        fixture.set_up().unwrap();
        assert!(fixture.is_ready());
        assert_eq!(fixture.mutex_depth, 1);
        assert_eq!(fixture.set_up(), Err(FixtureError::SetupOutOfOrder));
        fixture.tear_down().unwrap();
        assert_eq!(fixture.mutex_depth, 0);
        assert_eq!(fixture.tear_down(), Err(FixtureError::TeardownOutOfOrder));
        assert_eq!(fixture.set_up(), Err(FixtureError::SetupOutOfOrder));
    }

    #[test]
    fn draw_test_expands_once_per_backend() {
        let cases = expanded_cases("draw_pass_simple_draw");
        assert_eq!(cases.len(), Backend::ALL.len());
        assert!(cases
            .iter()
            .all(|case| case.function == "test_draw_pass_simple_draw"));
        let suite = expanded_suite(&["a", "b"]);
        assert_eq!(suite.len(), 2 * Backend::ALL.len());
    }
}
