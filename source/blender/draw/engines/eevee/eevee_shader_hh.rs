//! Eevee shader module interface: shader kinds, load groups, specialization keys.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_shader.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 308;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU shader compilation, node-tree codegen and async specialization jobs are described, not executed";

/// Which family a compiled program belongs to. The distinction drives
/// which create-info amendments and bindings a pipeline receives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShaderType {
    /// Fixed engine program known at startup (film, shadow, probes...).
    Static,
    /// Program generated from a material node tree.
    Material,
    /// Program generated from the world node tree.
    World,
    /// Compute program used for culling / LUT / precompute work.
    Compute,
}

/// Bit flags selecting groups of static programs to load on demand.
/// Loading is lazy: a group is only requested when a pass needs it, so
/// a viewport that never uses volumes never pays for volume shaders.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShaderGroups(pub u32);
impl ShaderGroups {
    pub const NONE: Self = Self(0);
    pub const DEFERRED: Self = Self(1 << 0);
    pub const FORWARD: Self = Self(1 << 1);
    pub const SHADOW: Self = Self(1 << 2);
    pub const VOLUME: Self = Self(1 << 3);
    pub const PROBE: Self = Self(1 << 4);
    pub const FILM: Self = Self(1 << 5);
    pub const RAYTRACE: Self = Self(1 << 6);
    pub const DEBUG: Self = Self(1 << 7);
    pub const ALL: Self = Self(0xff);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn union(self, other: Self) -> Self { Self(self.0 | other.0) }
    pub fn without(self, other: Self) -> Self { Self(self.0 & !other.0) }
    pub fn is_empty(self) -> bool { self.0 == 0 }
    /// Groups still missing from `loaded`, i.e. what a load call must do.
    pub fn missing_from(self, loaded: Self) -> Self { self.without(loaded) }
    pub fn count(self) -> u32 { self.0.count_ones() }
}

/// One named static program: its create-info name plus the group that
/// gates loading it. Tables of these replace stringly-typed lookups.
#[derive(Clone, Copy, Debug)]
pub struct StaticShaderDesc {
    pub create_info_name: &'static str,
    pub group: ShaderGroups,
    pub kind: ShaderType,
}
pub const STATIC_SHADERS: &[StaticShaderDesc] = &[
    StaticShaderDesc { create_info_name: "eevee_deferred_eval", group: ShaderGroups::DEFERRED, kind: ShaderType::Static },
    StaticShaderDesc { create_info_name: "eevee_deferred_combine", group: ShaderGroups::DEFERRED, kind: ShaderType::Static },
    StaticShaderDesc { create_info_name: "eevee_forward_resolve", group: ShaderGroups::FORWARD, kind: ShaderType::Static },
    StaticShaderDesc { create_info_name: "eevee_shadow_page_tile_store", group: ShaderGroups::SHADOW, kind: ShaderType::Compute },
    StaticShaderDesc { create_info_name: "eevee_volume_scatter", group: ShaderGroups::VOLUME, kind: ShaderType::Compute },
    StaticShaderDesc { create_info_name: "eevee_volume_resolve", group: ShaderGroups::VOLUME, kind: ShaderType::Static },
    StaticShaderDesc { create_info_name: "eevee_sphere_probe_bake", group: ShaderGroups::PROBE, kind: ShaderType::Compute },
    StaticShaderDesc { create_info_name: "eevee_film_frag", group: ShaderGroups::FILM, kind: ShaderType::Static },
    StaticShaderDesc { create_info_name: "eevee_ray_tile_classify", group: ShaderGroups::RAYTRACE, kind: ShaderType::Compute },
    StaticShaderDesc { create_info_name: "eevee_debug_draw", group: ShaderGroups::DEBUG, kind: ShaderType::Static },
];
pub fn static_shader_desc(name: &str) -> Option<&'static StaticShaderDesc> {
    STATIC_SHADERS.iter().find(|d| d.create_info_name == name)
}

/// Identity of one specialization variant: the same base program with
/// different compile-time constants is a different GPU program, so the
/// cache key must capture every constant that was baked in.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SpecializationsKey {
    pub base_name: String,
    /// Sorted (name, value) constant pairs; sorting makes equality
    /// independent of the order constants were requested in.
    pub constants: Vec<(String, i64)>,
}
impl SpecializationsKey {
    pub fn new(base_name: impl Into<String>, mut constants: Vec<(String, i64)>) -> Self {
        constants.sort();
        constants.dedup_by(|a, b| a.0 == b.0);
        Self { base_name: base_name.into(), constants }
    }
    pub fn constant(&self, name: &str) -> Option<i64> {
        self.constants.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }
    /// Stable textual form, handy for logs and cache file names.
    pub fn label(&self) -> String {
        let mut s = self.base_name.clone();
        for (n, v) in &self.constants { s.push_str(&format!("|{n}={v}")); }
        s
    }
}

/// Lifecycle of a requested specialization variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecializationState { NotRequested, Compiling, Ready, Failed }

/// Book-keeping half of the shader module: which groups are loaded,
/// which variants exist, and what is still compiling. The actual GPU
/// compilation is a backend concern outside this mirror.
#[derive(Debug, Default)]
pub struct ShaderModule {
    pub loaded_groups: ShaderGroups,
    pub variants: Vec<(SpecializationsKey, SpecializationState)>,
    pub compile_errors: Vec<String>,
}
impl ShaderModule {
    pub fn new() -> Self { Self::default() }
    /// Request static groups; returns the groups that were not loaded
    /// yet (the work a real backend would now perform).
    pub fn static_shaders_load(&mut self, request: ShaderGroups) -> ShaderGroups {
        let missing = request.missing_from(self.loaded_groups);
        self.loaded_groups = self.loaded_groups.union(request);
        missing
    }
    pub fn group_ready(&self, group: ShaderGroups) -> bool {
        self.loaded_groups.contains(group)
    }
    /// Register a variant request. Returns true when it is already
    /// usable; with `block_until_ready` a compiling variant is treated
    /// as ready-to-wait-for rather than as a miss.
    pub fn request_specializations(&mut self, key: SpecializationsKey, block_until_ready: bool) -> bool {
        if let Some((_, state)) = self.variants.iter().find(|(k, _)| *k == key) {
            return *state == SpecializationState::Ready
                || (block_until_ready && *state == SpecializationState::Compiling);
        }
        self.variants.push((key, SpecializationState::Compiling));
        false
    }
    pub fn mark_ready(&mut self, key: &SpecializationsKey) {
        if let Some((_, s)) = self.variants.iter_mut().find(|(k, _)| k == key) {
            *s = SpecializationState::Ready;
        }
    }
    pub fn mark_failed(&mut self, key: &SpecializationsKey, error: String) {
        if let Some((_, s)) = self.variants.iter_mut().find(|(k, _)| k == key) {
            *s = SpecializationState::Failed;
        }
        self.compile_errors.push(error);
    }
    pub fn pending_count(&self) -> usize {
        self.variants.iter().filter(|(_, s)| *s == SpecializationState::Compiling).count()
    }
    pub fn reset(&mut self) { *self = Self::default(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_track_missing_work() {
        let mut m = ShaderModule::new();
        assert_eq!(m.static_shaders_load(ShaderGroups::SHADOW), ShaderGroups::SHADOW);
        assert_eq!(m.static_shaders_load(ShaderGroups::SHADOW), ShaderGroups::NONE);
        assert!(m.group_ready(ShaderGroups::SHADOW));
    }
    #[test]
    fn specialization_key_is_order_insensitive() {
        let a = SpecializationsKey::new("p", vec![("b".into(), 2), ("a".into(), 1)]);
        let b = SpecializationsKey::new("p", vec![("a".into(), 1), ("b".into(), 2)]);
        assert_eq!(a, b);
        assert_eq!(a.constant("b"), Some(2));
    }
    #[test]
    fn variant_lifecycle() {
        let mut m = ShaderModule::new();
        let k = SpecializationsKey::new("p", vec![]);
        assert!(!m.request_specializations(k.clone(), false));
        assert!(m.request_specializations(k.clone(), true));
        m.mark_ready(&k);
        assert!(m.request_specializations(k, false));
        assert_eq!(m.pending_count(), 0);
    }
}
