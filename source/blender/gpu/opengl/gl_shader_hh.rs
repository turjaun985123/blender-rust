//! Rust mirror of `source/blender/gpu/opengl/gl_shader.hh`.
//! Source storage, program cache, compiler worker state machine and
//! log-parser declarations. Behaviour in the `.cc` mirror.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_shader.hh";
pub const ORIGINAL_LINES: u32 = 291;
pub const STATUS: &str = "written";

pub type GlUint = u32;
pub const GL_VERTEX_SHADER: u32 = 0x8B31;
pub const GL_GEOMETRY_SHADER: u32 = 0x8DD9;
pub const GL_FRAGMENT_SHADER: u32 = 0x8B30;
pub const GL_COMPUTE_SHADER: u32 = 0x91B9;
pub const GL_PROGRAM: u32 = 0x82E2;

/// `GLSource`: either owned source or a reference to a shared dependency
/// source (kept by name so specialization rebuilds can re-resolve it).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlSource {
    pub source: String,
    pub source_ref: Option<String>,
}
impl GlSource {
    /// Shared/dependency sources (recognised by filename marker in the
    /// .cc) are stored by reference; everything else is copied.
    pub fn from_ref_or_owned(text: &str, is_dependency: bool) -> Self {
        if is_dependency {
            Self { source: String::new(), source_ref: Some(text.into()) }
        } else {
            Self { source: text.into(), source_ref: None }
        }
    }
    pub fn as_str(&self) -> &str {
        self.source_ref.as_deref().unwrap_or(&self.source)
    }
}

/// `GLSources`: ordered stage sources.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlSources(pub Vec<GlSource>);
impl GlSources {
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn sources_get(&self) -> Vec<&str> {
        self.0.iter().map(GlSource::as_str).collect()
    }
    pub fn to_string_joined(&self) -> String {
        self.0.iter().map(GlSource::as_str).collect()
    }
}

/// `GLSourcesBaked`: one string per stage.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlSourcesBaked {
    pub comp: String,
    pub vert: String,
    pub geom: String,
    pub frag: String,
}
impl GlSourcesBaked {
    /// Bytes needed incl. NUL terminators for non-empty stages.
    pub fn size(&self) -> usize {
        [&self.comp, &self.vert, &self.geom, &self.frag].iter()
            .map(|s| if s.is_empty() { 0 } else { s.len() + 1 }).sum()
    }
    pub fn is_compute(&self) -> bool { !self.comp.is_empty() }
    pub fn has_geometry(&self) -> bool { !self.geom.is_empty() }
}

/// One compiled program variant (`GLShader::GLProgram`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlProgram {
    pub program_id: GlUint,
    pub vert_shader: GlUint,
    pub geom_shader: GlUint,
    pub frag_shader: GlUint,
    pub compute_shader: GlUint,
}
impl GlProgram {
    pub fn stage_ids(&self) -> [GlUint; 4] {
        [self.vert_shader, self.geom_shader, self.frag_shader, self.compute_shader]
    }
}

/// Specialization constant value (cache key element).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SpecValue(pub u32);

/// Declaration mirror of `GLShader`.
#[derive(Clone, Debug, Default)]
pub struct GlShaderDecl {
    pub name: String,
    /// Specialized variants keyed by constant values.
    pub program_cache: Vec<(Vec<SpecValue>, GlProgram)>,
    pub main_program_index: Option<usize>,
    pub is_codegen_only: bool,
    pub vertex_sources: GlSources,
    pub geometry_sources: GlSources,
    pub fragment_sources: GlSources,
    pub compute_sources: GlSources,
    pub specialization_constant_names: Vec<String>,
    pub compilation_failed: bool,
    pub debug_source: String,
}
impl GlShaderDecl {
    pub fn has_specialization_constants(&self) -> bool {
        !self.specialization_constant_names.is_empty()
    }
    pub fn is_compute(&self) -> bool {
        if !self.vertex_sources.is_empty() { return false; }
        if !self.compute_sources.is_empty() { return true; }
        self.main_program_index
            .and_then(|i| self.program_cache.get(i))
            .is_some_and(|(_, p)| p.compute_shader != 0)
    }
    pub fn get_sources(&self) -> GlSourcesBaked {
        GlSourcesBaked {
            comp: self.compute_sources.to_string_joined(),
            vert: self.vertex_sources.to_string_joined(),
            geom: self.geometry_sources.to_string_joined(),
            frag: self.fragment_sources.to_string_joined(),
        }
    }
}

/// Compiler worker state (`GLCompilerWorker::State`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkerState {
    CompilationRequested,
    CompilationReady,
    CompilationFinished,
    #[default]
    Available,
}
#[derive(Clone, Debug)]
pub struct GlCompilerWorkerDecl {
    pub state: WorkerState,
    pub compilation_start: f64,
    pub shared_name: String,
}
impl Default for GlCompilerWorkerDecl {
    fn default() -> Self {
        Self { state: WorkerState::Available, compilation_start: 0.0, shared_name: String::new() }
    }
}
/// `GLShaderCompiler` / `GLSubprocessShaderCompiler` configuration:
/// per-thread contexts, parallel compilations, specialization support.
#[derive(Clone, Copy, Debug)]
pub struct ShaderCompilerConfig {
    pub max_parallel_compilations: u32,
    pub per_thread_context: bool,
    pub supports_specialization: bool,
    pub subprocess: bool,
}
impl ShaderCompilerConfig {
    pub fn new(max_parallel: u32, subprocess: bool) -> Self {
        Self { max_parallel_compilations: max_parallel, per_thread_context: true,
               supports_specialization: true, subprocess }
    }
}
/// `GLLogParser` declaration (parse logic in gl_shader_log mirror).
#[derive(Clone, Copy, Debug, Default)]
pub struct GlLogParserDecl;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn baked_size_and_compute_detection() {
        let baked = GlSourcesBaked { vert: "v".into(), frag: "ff".into(),
                                     ..Default::default() };
        assert_eq!(baked.size(), 2 + 3);
        assert!(!baked.is_compute());
        let mut shader = GlShaderDecl::default();
        shader.compute_sources.0.push(GlSource::from_ref_or_owned("c", false));
        assert!(shader.is_compute());
        assert_eq!(shader.get_sources().comp, "c");
    }
    #[test]
    fn dependency_source_by_reference() {
        let s = GlSource::from_ref_or_owned("dep.glsl", true);
        assert!(s.source.is_empty());
        assert_eq!(s.as_str(), "dep.glsl");
    }
}
