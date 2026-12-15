//! Rust mirror of upstream `intern/cycles/scene/osl.cpp`.
//!
//! OSL manager lifecycle, shading-system initialisation tables,
//! shader filepath/bytecode loading decisions, OSL node creation from
//! query parameters, and the compiler's graph-to-layer translation
//! rules over stand-in records. Real OSL execution is a plan.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/osl.cpp";
pub const ORIGINAL_LINES: u32 = 1747;
pub const STATUS: &str = "written-partial";
// Omissions: real OSL/LLVM/JIT compilation and execution, shading
// and texture systems (tables/plans only), device kernel loading,
// OIIO image handling, task-pool threading (order modelled), exact
// MD5 filepath hash (FNV-1a hex stand-in; behaviour preserved).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

pub static TEXTURE_SHARED_UNIQUE_ID: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ShaderType { Surface = 0, Volume = 1, Displacement = 2, Bump = 3 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OslShaderInfo {
    pub has_query: bool,
    pub has_surface_emission: bool,
    pub has_surface_transparent: bool,
    pub has_surface_bssrdf: bool,
}

/// Closure detection by quoted-name substring search in bytecode.
pub fn detect_closures(bytecode: &str) -> OslShaderInfo {
    OslShaderInfo {
        has_query: true,
        has_surface_emission: bytecode.contains("\"emission\""),
        has_surface_transparent: bytecode.contains("\"transparent\""),
        has_surface_bssrdf: bytecode.contains("\"bssrdf\""),
    }
}

/// Filepath hash stand-in (upstream MD5 over path + mtime).
pub fn shader_filepath_hash(filepath: &str, modified_time: u64) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in filepath.bytes().chain(modified_time.to_le_bytes()) {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:016x}", hash)
}

/// Ray-type table: 16 low-word + 16 high-word entries.
pub const RAY_TYPES_LOW: &[&str] = &[
    "camera", "refraction", "diffuse", "glossy", "volume_scatter",
    "shadow", "shadow", "__unused__", "__unused__", "__unused__",
    "__unused__", "__unused__", "__unused__", "__unused__",
    "__unused__", "__unused__",
];
pub const RAY_TYPES_HIGH: &[&str] = &[
    "reflection", "singular", "transparent", "importance_bake",
    "diffuse_ancestor", "__unused__", "__unused__", "__unused__",
    "__unused__", "__unused__", "__unused__", "__unused__",
    "__unused__", "__unused__", "__unused__", "__unused__",
];
pub fn ray_type_table() -> Vec<String> {
    let mut table = Vec::with_capacity(32);
    for i in 0..16 {
        table.push(format!("{}|{}", RAY_TYPES_LOW[i], RAY_TYPES_HIGH[i]));
    }
    // Upstream registers 32 entries (low and high words separately).
    let mut entries: Vec<String> =
        RAY_TYPES_LOW.iter().map(|s| s.to_string()).collect();
    entries.extend(RAY_TYPES_HIGH.iter().map(|s| s.to_string()));
    let _ = table;
    entries
}
/// Colorspace interop mapping for shading-system init.
pub const COLORSPACE_MAP: &[(&str, &str)] = &[
    ("lin_rec709_scene", "Rec709"),
    ("lin_rec2020_scene", "HDTV"),
    ("lin_ap1_scene", "ACEScg"),
];
pub const DEFAULT_GROUPDATA_ALLOC: i32 = 2048;
pub fn groupdata_alloc(env_value: Option<&str>) -> i32 {
    env_value.and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_GROUPDATA_ALLOC)
}
/// Shading-system attributes set at init.
pub const SS_ATTRIBUTES: &[(&str, &str)] = &[
    ("lockgeom", "1"), ("commonspace", "world"),
    ("searchpath:shader", "<shader_path>"), ("greedyjit", "1"),
];
/// Builtin textures inserted into render services.
pub const BUILTIN_TEXTURES: &[(&str, &str)] =
    &[("@ao", "AO"), ("@bevel", "BEVEL")];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceOslState {
    pub device_type: String,
    pub has_osl_globals: bool,
    pub use_shading: bool,
    pub use_camera: bool,
    pub has_ss: bool,
    pub has_camera_state: bool,
    pub surface_states: usize,
    pub volume_states: usize,
    pub displacement_states: usize,
    pub bump_states: usize,
    pub has_background_state: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OslManager {
    pub with_osl: bool,
    pub need_update: bool,
    pub loaded_shaders: BTreeMap<String, OslShaderInfo>,
    /// Device types with a shading system.
    pub ss_map: Vec<String>,
    pub shared_ss_use_counts: BTreeMap<String, usize>,
}
impl OslManager {
    pub fn new(with_osl: bool) -> Self {
        Self { with_osl, need_update: true, ..Default::default() }
    }
    pub fn tag_update(&mut self) { self.need_update = true; }
    pub fn need_update(&self) -> bool { self.with_osl && self.need_update }
    pub fn reset(&mut self) {
        self.shading_system_free();
        self.tag_update();
    }
    pub fn shading_system_free(&mut self) {
        self.ss_map.clear();
        self.shared_ss_use_counts.retain(|_, count| *count > 1);
        self.loaded_shaders.clear();
    }
    /// No-op when a shading system already exists; otherwise one per
    /// OSL device, sharing by device type.
    pub fn shading_system_init(&mut self, osl_device_types: &[&str]) {
        if !self.with_osl || !self.ss_map.is_empty() { return; }
        for device_type in osl_device_types {
            if !self.ss_map.iter().any(|t| t == device_type) {
                self.ss_map.push(device_type.to_string());
            }
            *self.shared_ss_use_counts
                .entry(device_type.to_string()).or_insert(0) += 1;
        }
    }
    pub fn get_shading_system(&self, device_type: &str) -> bool {
        self.ss_map.iter().any(|t| t == device_type)
    }
    /// Returns builtin textures to insert, when applicable.
    pub fn device_update_pre(&mut self, shader_manager_use_osl: bool,
                             camera_script_name: &str,
                             osl_device_types: &[&str])
        -> Vec<(&'static str, &'static str)> {
        if shader_manager_use_osl || !camera_script_name.is_empty() {
            self.shading_system_init(osl_device_types);
        }
        if !self.need_update { return Vec::new(); }
        if shader_manager_use_osl {
            BUILTIN_TEXTURES.to_vec()
        } else {
            Vec::new()
        }
    }
    pub fn shader_test_loaded(&self, hash: &str) -> bool {
        self.loaded_shaders.contains_key(hash)
    }
    pub fn shader_loaded_info(&self, hash: &str) -> Option<OslShaderInfo> {
        self.loaded_shaders.get(hash).copied()
    }
    pub fn shader_load_bytecode(&mut self, hash: &str, bytecode: &str)
        -> String {
        self.tag_update();
        let info = detect_closures(bytecode);
        self.loaded_shaders.insert(hash.to_string(), info);
        hash.to_string()
    }
}

/// Camera shader-group parameter layout: (name, kind, float offset,
/// has derivatives).
pub const CAMERA_PARAMS: &[(&str, &str, usize, bool)] = &[
    ("position", "point", 0, true),
    ("dPdx", "vector", 3, false),
    ("dPdy", "vector", 6, false),
    ("direction", "vector", 9, true),
    ("dDdx", "vector", 12, false),
    ("dDdy", "vector", 15, false),
    ("throughput", "color", 18, false),
];
pub fn camera_has_explicit_derivs(param_names: &[&str]) -> bool {
    param_names.iter().any(|n| matches!(*n, "dPdx" | "dPdy" | "dDdx" | "dDdy"))
}

/// Shader filepath loading decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShaderLoadPlan {
    AlreadyLoaded(String),
    CompileOsl { oso_path: String },
    LoadOso { oso_path: String },
    LoadUserShader { oso_path: String },
    Unknown,
}
pub fn shader_load_filepath_plan(filepath: &str, oso_exists: bool,
                                 oso_older_than_osl: bool,
                                 already_loaded_hash: Option<&str>,
                                 user_shaders_path: &str)
    -> ShaderLoadPlan {
    let ext = if filepath.len() >= 4 {
        &filepath[filepath.len() - 4..]
    } else {
        ""
    };
    if ext == ".osl" {
        let oso_path = format!("{}.oso", &filepath[..filepath.len() - 4]);
        if oso_exists {
            if let Some(hash) = already_loaded_hash {
                return ShaderLoadPlan::AlreadyLoaded(hash.to_string());
            }
        }
        if !oso_exists || oso_older_than_osl {
            return ShaderLoadPlan::CompileOsl { oso_path };
        }
        return ShaderLoadPlan::LoadOso { oso_path };
    }
    if ext == ".oso" {
        return ShaderLoadPlan::LoadOso { oso_path: filepath.to_string() };
    }
    if !filepath.contains('/') && !filepath.contains('\\') {
        return ShaderLoadPlan::LoadUserShader {
            oso_path: format!("{}/{}.oso", user_shaders_path, filepath),
        };
    }
    ShaderLoadPlan::Unknown
}

/// osl_compile command plan.
pub fn osl_compile_args(input: &str, output: &str, shader_path: &str)
    -> Vec<String> {
    vec![
        "-o".to_string(), output.to_string(),
        format!("-I{}", shader_path),
        format!("{}/stdcycles.h", shader_path),
        input.to_string(),
    ]
}

/// Thread-info pool: reuse pooled info for the same shading system.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OslThreadInfoPool {
    pub pooled: Vec<String>,
    pub created: usize,
    pub destroyed: usize,
}
impl OslThreadInfoPool {
    pub fn acquire(&mut self, ss_id: &str) -> String {
        if let Some(pos) = self.pooled.iter().position(|s| s == ss_id) {
            self.pooled.remove(pos)
        } else {
            self.created += 1;
            ss_id.to_string()
        }
    }
    pub fn release(&mut self, ss_id: &str) {
        self.pooled.push(ss_id.to_string());
    }
    pub fn destroy_all(&mut self) {
        self.destroyed += self.pooled.len();
        self.pooled.clear();
    }
}

/// Group optimisation runs inline except on Windows/macOS (task pool).
pub fn optimize_group_uses_task_pool(platform: &str) -> bool {
    matches!(platform, "windows" | "macos")
}

// ---------------------------------------------------------------------
// OSL node creation from query parameters.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OslQueryParam {
    pub name: String,
    pub is_output: bool,
    pub is_closure: bool,
    /// Vec semantics: "color"/"point"/"vector"/"normal"/other.
    pub vec_semantics: String,
    pub scalar_kind: String, // "int"/"float"/"string"/other
    pub has_valid_default: bool,
    pub float3_default: [f32; 3],
    pub float_default: f32,
    pub int_default: i32,
    pub string_default: String,
    pub is_varlen_array: bool,
    pub is_struct: bool,
    pub array_len: i32,
    pub widget_metadata: String,
    pub mtlx_default_geomprop: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OslNodeSocket {
    pub name: String,
    pub kind: String,
    pub link_flag: String,
    pub float3_default: [f32; 3],
    pub float_default: f32,
    pub int_default: i32,
    pub string_default: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OslNodeRecord {
    pub inputs: Vec<OslNodeSocket>,
    pub outputs: Vec<OslNodeSocket>,
    pub bytecode_hash: String,
    pub filepath: String,
}
pub fn geomprop_link_flag(prop: &str) -> &'static str {
    match prop {
        "Nobject" => "LINK_TEXTURE_NORMAL",
        "Nworld" => "LINK_NORMAL",
        "Pobject" => "LINK_TEXTURE_GENERATED",
        "Pworld" => "LINK_POSITION",
        "Tworld" => "LINK_TANGENT",
        "UV0" => "LINK_TEXTURE_UV",
        _ => "",
    }
}
pub fn osl_node_from_query(params: &[OslQueryParam], filepath: &str,
                           bytecode_hash: &str) -> OslNodeRecord {
    let mut node = OslNodeRecord::default();
    for param in params {
        if param.is_varlen_array || param.is_struct || param.array_len > 1 {
            continue;
        }
        let kind = if param.is_closure {
            "CLOSURE".to_string()
        } else if matches!(param.vec_semantics.as_str(),
                           "color" | "point" | "vector" | "normal") {
            param.vec_semantics.to_uppercase()
        } else if matches!(param.scalar_kind.as_str(),
                           "int" | "float" | "string") {
            param.scalar_kind.to_uppercase()
        } else {
            continue;
        };
        let mut socket = OslNodeSocket {
            name: param.name.clone(), kind,
            float3_default: param.float3_default,
            float_default: param.float_default,
            int_default: param.int_default,
            string_default: param.string_default.clone(),
            ..Default::default()
        };
        if param.is_output {
            node.outputs.push(socket);
        } else {
            if !param.has_valid_default || param.widget_metadata == "null" {
                socket.link_flag = "LINK_OSL_INITIALIZER".to_string();
            }
            let geomprop = geomprop_link_flag(&param.mtlx_default_geomprop);
            if !geomprop.is_empty() {
                socket.link_flag = geomprop.to_string();
            }
            node.inputs.push(socket);
        }
    }
    if !bytecode_hash.is_empty() {
        node.bytecode_hash = bytecode_hash.to_string();
    } else {
        node.filepath = filepath.to_string();
    }
    node
}

/// Attribute id: name hash (ustring hash stand-in).
pub fn attribute_id_from_name(name: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in name.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
pub fn osl_attribute_name(std: i32) -> &'static str {
    match std {
        1 => "position", 2 => "radius", 3 => "vertex_normal",
        5 => "uv", 10 => "vertex_color", 11 => "generated",
        16 => "particle", 23 => "density", 24 => "color",
        _ => "",
    }
}

// ---------------------------------------------------------------------
// Compiler rules.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphNodeFacts {
    pub id: usize,
    pub type_name: String,
    pub is_output: bool,
    pub is_bump: bool,
    pub has_bump_from_displacement: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphInputFacts {
    pub name: String,
    pub svm_internal: bool,
    pub linked_from_bump: bool,
    pub link_flag: String,
    pub constant_folded_in: bool,
    pub kind: String,
}
pub fn node_id(node: &GraphNodeFacts) -> String {
    format!("node_{}_{}", node.type_name, node.id)
}
pub fn compatible_input_name(name: &str, output_names: &[&str]) -> String {
    let stripped: String = name.chars().filter(|c| *c != ' ').collect();
    if output_names.contains(&stripped.as_str()) {
        format!("{}In", stripped)
    } else {
        stripped
    }
}
pub fn compatible_output_name(name: &str, input_names: &[&str]) -> String {
    let stripped: String = name.chars().filter(|c| *c != ' ').collect();
    if input_names.contains(&stripped.as_str()) {
        format!("{}Out", stripped)
    } else {
        stripped
    }
}
pub fn node_skip_input(node: &GraphNodeFacts, input: &GraphInputFacts,
                       current_type: ShaderType) -> bool {
    if input.svm_internal { return true; }
    if node.is_output {
        return match input.name.as_str() {
            "Surface" => current_type != ShaderType::Surface,
            "Volume" => current_type != ShaderType::Volume,
            "Displacement" => current_type != ShaderType::Displacement,
            "Normal" => current_type != ShaderType::Bump,
            _ => false,
        };
    }
    if node.is_bump && input.name == "Height" { return true; }
    if current_type == ShaderType::Displacement && input.linked_from_bump {
        return true;
    }
    false
}
/// Whether an unlinked input is passed as a parameter in `add`.
pub fn pass_as_parameter(input: &GraphInputFacts, linked: bool) -> bool {
    if linked { return false; }
    if input.link_flag == "LINK_OSL_INITIALIZER"
        && !input.constant_folded_in {
        return false;
    }
    matches!(input.kind.as_str(),
             "COLOR" | "POINT" | "VECTOR" | "NORMAL" | "FLOAT" | "INT"
             | "STRING")
}
/// Socket kind to OSL parameter kind mapping (parameter(node, name)).
pub fn parameter_kind_for_socket(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "BOOLEAN" => "int",
        "FLOAT" => "float",
        "INT" => "int",
        "COLOR" => "color",
        "VECTOR" => "vector",
        "POINT" => "point",
        "NORMAL" => "normal",
        "POINT2" => "point2",
        "STRING" | "ENUM" => "string",
        "TRANSFORM" => "matrix_transposed",
        "BOOLEAN_ARRAY" => "int_array",
        "FLOAT_ARRAY" => "float_array",
        "INT_ARRAY" => "int_array",
        "COLOR_ARRAY" => "color_array",
        "VECTOR_ARRAY" => "vector_array",
        "POINT_ARRAY" => "point_array",
        "NORMAL_ARRAY" => "normal_array",
        "POINT2_ARRAY" => "point2_array",
        "STRING_ARRAY" => "string_array",
        "TRANSFORM_ARRAY" => "matrix_array_transposed",
        _ => return None,
    })
}
pub fn shader_group_name(shader_name: &str) -> String {
    format!("shader_{}", attribute_id_from_name(shader_name))
}
/// Unique SVM texture parameter name from the atomic counter.
pub fn svm_texture_name() -> String {
    let id = TEXTURE_SHARED_UNIQUE_ID.fetch_add(1, Ordering::SeqCst);
    format!("@svm{}", id)
}
/// Feature flags detected while generating nodes, per shader type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GeneratedFeatures {
    pub transparent: bool,
    pub raytrace: bool,
    pub spatial_varying: bool,
    pub bssrdf: bool,
    pub bssrdf_bump: bool,
    pub bump: bool,
    pub dispersion: bool,
}
/// Dependency order: depth-first, dependencies before dependents,
/// respecting skipped inputs. `links[node]` = dependency node ids.
pub fn find_dependencies(root: usize, links: &BTreeMap<usize, Vec<usize>>)
    -> Vec<usize> {
    fn visit(node: usize, links: &BTreeMap<usize, Vec<usize>>,
             done: &mut Vec<usize>) {
        if done.contains(&node) { return; }
        if let Some(deps) = links.get(&node) {
            for dep in deps.clone() { visit(dep, links, done); }
        }
        if !done.contains(&node) { done.push(node); }
    }
    let mut done = Vec::new();
    visit(root, links, &mut done);
    done
}
/// Output input name compiled for each shader type.
pub fn output_input_for_type(shader_type: ShaderType) -> &'static str {
    match shader_type {
        ShaderType::Surface => "Surface",
        ShaderType::Volume => "Volume",
        ShaderType::Displacement => "Displacement",
        ShaderType::Bump => "Normal",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closure_detection_and_hash() {
        let info = detect_closures("... \"emission\" ... \"bssrdf\"");
        assert!(info.has_surface_emission && info.has_surface_bssrdf);
        assert!(!info.has_surface_transparent);
        assert_ne!(shader_filepath_hash("a.osl", 1),
                   shader_filepath_hash("a.osl", 2));
    }
    #[test]
    fn manager_lifecycle() {
        let mut manager = OslManager::new(true);
        assert!(manager.need_update());
        manager.shading_system_init(&["cpu", "cuda", "cpu"]);
        assert_eq!(manager.ss_map.len(), 2);
        // Second init is a no-op.
        manager.shading_system_init(&["metal"]);
        assert_eq!(manager.ss_map.len(), 2);
        let textures = manager.device_update_pre(true, "", &["cpu"]);
        assert_eq!(textures.len(), 2);
        manager.need_update = false;
        assert!(manager.device_update_pre(true, "", &["cpu"]).is_empty());
    }
    #[test]
    fn ray_types_and_groupdata() {
        assert_eq!(ray_type_table().len(), 32);
        assert_eq!(groupdata_alloc(None), 2048);
        assert_eq!(groupdata_alloc(Some("4096")), 4096);
        assert_eq!(groupdata_alloc(Some("junk")), 2048);
        assert!(camera_has_explicit_derivs(&["position", "dPdx"]));
        assert!(!camera_has_explicit_derivs(&["position"]));
    }
    #[test]
    fn filepath_plan() {
        assert!(matches!(
            shader_load_filepath_plan("a/b.osl", false, false, None, "/u"),
            ShaderLoadPlan::CompileOsl { .. }));
        assert!(matches!(
            shader_load_filepath_plan("a/b.osl", true, false, Some("h"), "/u"),
            ShaderLoadPlan::AlreadyLoaded(_)));
        assert!(matches!(
            shader_load_filepath_plan("a/b.oso", true, false, None, "/u"),
            ShaderLoadPlan::LoadOso { .. }));
        assert!(matches!(
            shader_load_filepath_plan("myshader", false, false, None, "/u"),
            ShaderLoadPlan::LoadUserShader { .. }));
        assert_eq!(shader_load_filepath_plan("a/b.txt", false, false, None, "/u"),
                   ShaderLoadPlan::Unknown);
    }
    #[test]
    fn osl_node_creation() {
        let params = vec![
            OslQueryParam { name: "Color".into(), vec_semantics: "color".into(),
                            has_valid_default: true, ..Default::default() },
            OslQueryParam { name: "N".into(), vec_semantics: "normal".into(),
                            mtlx_default_geomprop: "Nworld".into(),
                            ..Default::default() },
            OslQueryParam { name: "Skip".into(), is_varlen_array: true,
                            vec_semantics: "color".into(),
                            ..Default::default() },
            OslQueryParam { name: "Closure".into(), is_output: true,
                            is_closure: true, ..Default::default() },
        ];
        let node = osl_node_from_query(&params, "x.osl", "");
        assert_eq!(node.inputs.len(), 2);
        assert_eq!(node.outputs.len(), 1);
        assert_eq!(node.inputs[1].link_flag, "LINK_NORMAL");
        assert_eq!(node.filepath, "x.osl");
    }
    #[test]
    fn compiler_rules() {
        let output = GraphNodeFacts { id: 1, type_name: "output".into(),
                                      is_output: true, ..Default::default() };
        let surface = GraphInputFacts { name: "Surface".into(),
                                        ..Default::default() };
        assert!(!node_skip_input(&output, &surface, ShaderType::Surface));
        assert!(node_skip_input(&output, &surface, ShaderType::Volume));
        assert_eq!(compatible_input_name("My Color", &["MyColor"]),
                   "MyColorIn");
        assert_eq!(compatible_output_name("Color", &["Color"]), "ColorOut");
        assert_eq!(parameter_kind_for_socket("ENUM"), Some("string"));
        assert_eq!(parameter_kind_for_socket("CLOSURE"), None);
        let mut links = BTreeMap::new();
        links.insert(3usize, vec![1, 2]);
        links.insert(2usize, vec![1]);
        assert_eq!(find_dependencies(3, &links), vec![1, 2, 3]);
        assert!(svm_texture_name().starts_with("@svm"));
    }
}
