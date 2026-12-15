//! Conversion of upstream Blender build file `build_files/build_environment/cmake/usd.cmake`.
//!
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments, searches, external projects and other commands are
//! recorded in tables below; CMake execution itself is not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/build_environment/cmake/usd.cmake";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 231;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: string value production recorded as actions, not evaluated";

use std::collections::{BTreeMap, BTreeSet};

/// Stand-in for the CMake variable environment: name -> value template
/// already expanded. `ENV:NAME` keys stand in for `$ENV{NAME}`.
pub type Env = BTreeMap<String, String>;

/// One variable assignment from the original, in source order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assignment {
    pub name: &'static str,
    /// Value as a `${...}` template (list items space-joined).
    pub value: &'static str,
    /// `set`, `append`, `prepend`, `option` or `unset`.
    pub mode: &'static str,
    /// Guarding condition expression; empty means unconditional.
    pub condition: &'static str,
    /// Empty at top level; `function:name` / `macro:name` inside a body.
    pub scope: &'static str,
    /// Cache type when the original used `CACHE`, else empty.
    pub cache: &'static str,
}

/// A non-assignment command recorded as an action: it is described, not
/// executed, by this conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action {
    pub command: &'static str,
    pub subject: &'static str,
    pub arguments: &'static [&'static str],
    pub condition: &'static str,
    pub scope: &'static str,
}

/// Expand `${VAR}`, `${${VAR}}` and `$ENV{VAR}` templates against `env`.
/// Unknown variables expand to empty, as in CMake. Generator expressions
/// (`$<...>`) are left untouched.
pub fn expand(template: &str, env: &Env) -> String {
    let mut out = String::with_capacity(template.len());
    let bytes = template.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if template[i..].starts_with("$ENV{") || template[i..].starts_with("${") {
            let env_ref = template[i..].starts_with("$ENV{");
            let open = if env_ref { i + 5 } else { i + 2 };
            let mut depth = 1usize;
            let mut j = open;
            while j < bytes.len() && depth > 0 {
                if template[j..].starts_with("${") { depth += 1; j += 2; continue; }
                if bytes[j] == b'}' { depth -= 1; if depth == 0 { break; } }
                j += 1;
            }
            if depth == 0 {
                let inner = expand(&template[open..j], env);
                let key = if env_ref { format!("ENV:{inner}") } else { inner };
                if let Some(v) = env.get(&key) { out.push_str(v); }
                i = j + 1;
                continue;
            }
        }
        let ch_len = template[i..].chars().next().map_or(1, |c| c.len_utf8());
        out.push_str(&template[i..i + ch_len]);
        i += ch_len;
    }
    out
}

/// CMake truthiness of an already-expanded value.
pub fn truthy(value: &str) -> bool {
    let v = value.trim();
    if v.is_empty() { return false; }
    let up = v.to_ascii_uppercase();
    if matches!(up.as_str(), "0" | "OFF" | "NO" | "FALSE" | "N" | "IGNORE" | "NOTFOUND")
        || up.ends_with("-NOTFOUND") {
        return false;
    }
    if let Ok(n) = v.parse::<f64>() { return n != 0.0; }
    true
}

fn tokenize_condition(cond: &str) -> Vec<String> {
    let mut toks = Vec::new();
    let chars: Vec<char> = cond.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() { i += 1; continue; }
        if c == '(' || c == ')' { toks.push(c.to_string()); i += 1; continue; }
        if c == '"' {
            let mut s = String::new(); i += 1;
            while i < chars.len() && chars[i] != '"' { s.push(chars[i]); i += 1; }
            i += 1; toks.push(format!("\"{s}\"")); continue;
        }
        let mut s = String::new();
        let mut depth = 0i32;
        while i < chars.len() {
            let c = chars[i];
            if depth == 0 && (c.is_whitespace() || c == '(' || c == ')') { break; }
            if c == '{' { depth += 1; }
            if c == '}' { depth -= 1; }
            s.push(c); i += 1;
        }
        toks.push(s);
    }
    toks
}

struct CondParser<'a> {
    toks: Vec<String>,
    pos: usize,
    env: &'a Env,
    paths: &'a BTreeSet<String>,
}

impl<'a> CondParser<'a> {
    fn peek(&self) -> Option<&str> { self.toks.get(self.pos).map(String::as_str) }
    fn next(&mut self) -> Option<String> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() { self.pos += 1; }
        t
    }
    fn resolve(&self, tok: &str) -> String {
        if let Some(q) = tok.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            return expand(q, self.env);
        }
        let expanded = expand(tok, self.env);
        if expanded != tok { return expanded; }
        // Bare names dereference when defined, as in CMake `if()`.
        if let Some(v) = self.env.get(tok) { return v.clone(); }
        tok.to_string()
    }
    fn parse_or(&mut self) -> bool {
        let mut v = self.parse_and();
        while self.peek() == Some("OR") { self.next(); let r = self.parse_and(); v = v || r; }
        v
    }
    fn parse_and(&mut self) -> bool {
        let mut v = self.parse_unary();
        while self.peek() == Some("AND") { self.next(); let r = self.parse_unary(); v = v && r; }
        v
    }
    fn parse_unary(&mut self) -> bool {
        if self.peek() == Some("NOT") { self.next(); return !self.parse_unary(); }
        self.parse_primary()
    }
    fn parse_primary(&mut self) -> bool {
        match self.next() {
            None => false,
            Some(t) if t == "(" => {
                let v = self.parse_or();
                if self.peek() == Some(")") { self.next(); }
                v
            }
            Some(t) if t == "DEFINED" => match self.next() {
                Some(name) => {
                    if let Some(env_name) = name.strip_prefix("ENV{").and_then(|s| s.strip_suffix('}')) {
                        self.env.contains_key(&format!("ENV:{env_name}"))
                    } else if let Some(cache_name) = name.strip_prefix("CACHE{").and_then(|s| s.strip_suffix('}')) {
                        self.env.contains_key(cache_name)
                    } else {
                        self.env.contains_key(&expand(&name, self.env))
                    }
                }
                None => false,
            },
            Some(t) if matches!(t.as_str(), "EXISTS" | "IS_DIRECTORY" | "IS_SYMLINK" | "IS_ABSOLUTE") => {
                match self.next() {
                    Some(p) => {
                        let path = self.resolve(&p);
                        if t == "IS_ABSOLUTE" { path.starts_with('/') || path.contains(":/") }
                        else { self.paths.contains(&path) }
                    }
                    None => false,
                }
            }
            Some(t) if matches!(t.as_str(), "TARGET" | "COMMAND" | "POLICY" | "TEST") => {
                match self.next() {
                    Some(name) => self.env.contains_key(&format!("{t}:{name}")),
                    None => false,
                }
            }
            Some(lhs) => {
                if let Some(op) = self.peek().map(str::to_string) {
                    if is_comparison(&op) {
                        self.next();
                        let rhs = self.next().unwrap_or_default();
                        return compare(&op, &self.resolve(&lhs), &self.resolve(&rhs), &rhs, self.env);
                    }
                }
                // Bare/quoted single argument: truthiness, where an
                // undefined bare name is false.
                if lhs.starts_with('"') || lhs.contains("${") {
                    truthy(&self.resolve(&lhs))
                } else if let Some(v) = self.env.get(&lhs) {
                    truthy(v)
                } else {
                    matches!(lhs.to_ascii_uppercase().as_str(), "ON" | "YES" | "TRUE" | "Y")
                        || lhs.parse::<f64>().map_or(false, |n| n != 0.0)
                }
            }
        }
    }
}

fn is_comparison(op: &str) -> bool {
    matches!(op, "STREQUAL" | "STRLESS" | "STRGREATER" | "STRLESS_EQUAL" | "STRGREATER_EQUAL"
        | "EQUAL" | "LESS" | "GREATER" | "LESS_EQUAL" | "GREATER_EQUAL" | "MATCHES" | "IN_LIST"
        | "VERSION_EQUAL" | "VERSION_LESS" | "VERSION_GREATER" | "VERSION_LESS_EQUAL"
        | "VERSION_GREATER_EQUAL" | "PATH_EQUAL")
}

fn compare(op: &str, lhs: &str, rhs: &str, rhs_raw: &str, env: &Env) -> bool {
    match op {
        "STREQUAL" | "PATH_EQUAL" => lhs == rhs,
        "STRLESS" => lhs < rhs,
        "STRGREATER" => lhs > rhs,
        "STRLESS_EQUAL" => lhs <= rhs,
        "STRGREATER_EQUAL" => lhs >= rhs,
        "IN_LIST" => env.get(rhs_raw).map_or(false, |list| {
            list.split([';', ' ']).any(|item| item == lhs)
        }),
        "MATCHES" => matches_simple(lhs, rhs),
        _ if op.starts_with("VERSION_") => {
            let ord = compare_versions(lhs, rhs);
            match op {
                "VERSION_EQUAL" => ord == std::cmp::Ordering::Equal,
                "VERSION_LESS" => ord == std::cmp::Ordering::Less,
                "VERSION_GREATER" => ord == std::cmp::Ordering::Greater,
                "VERSION_LESS_EQUAL" => ord != std::cmp::Ordering::Greater,
                _ => ord != std::cmp::Ordering::Less,
            }
        }
        _ => {
            let (a, b) = (lhs.parse::<f64>(), rhs.parse::<f64>());
            match (a, b) {
                (Ok(a), Ok(b)) => match op {
                    "EQUAL" => a == b,
                    "LESS" => a < b,
                    "GREATER" => a > b,
                    "LESS_EQUAL" => a <= b,
                    _ => a >= b,
                },
                _ => match op {
                    "EQUAL" => lhs == rhs,
                    "LESS" => lhs < rhs,
                    "GREATER" => lhs > rhs,
                    "LESS_EQUAL" => lhs <= rhs,
                    _ => lhs >= rhs,
                },
            }
        }
    }
}

/// Dotted-version comparison over numeric components.
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let pa: Vec<&str> = a.split(['.', '-', '_']).collect();
    let pb: Vec<&str> = b.split(['.', '-', '_']).collect();
    for i in 0..pa.len().max(pb.len()) {
        let x = pa.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        let y = pb.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        match x.cmp(&y) {
            std::cmp::Ordering::Equal => continue,
            other => return other,
        }
    }
    std::cmp::Ordering::Equal
}

/// Simplified `MATCHES`: `^`/`$` anchors and `.*` wildcards only; other
/// regex syntax is treated literally.
fn matches_simple(text: &str, pattern: &str) -> bool {
    let anchored_start = pattern.starts_with('^');
    let anchored_end = pattern.ends_with('$');
    let core = pattern.trim_start_matches('^').trim_end_matches('$');
    let parts: Vec<&str> = core.split(".*").collect();
    let mut pos = 0usize;
    for (idx, part) in parts.iter().enumerate() {
        if part.is_empty() { continue; }
        match text[pos..].find(part) {
            Some(found) => {
                if idx == 0 && anchored_start && found != 0 { return false; }
                pos += found + part.len();
            }
            None => return false,
        }
    }
    !anchored_end || pos == text.len() || core.ends_with(".*")
}

/// Evaluate a recorded condition against stand-in variables and the set
/// of paths that exist. Empty condition holds. `FOREACH ...` guards
/// (loop bodies) never hold at top level.
pub fn condition_holds(condition: &str, env: &Env, existing_paths: &BTreeSet<String>) -> bool {
    let cond = condition.trim();
    if cond.is_empty() { return true; }
    if cond.contains("FOREACH ") { return false; }
    let mut parser = CondParser { toks: tokenize_condition(cond), pos: 0, env, paths: existing_paths };
    parser.parse_or()
}

/// Apply top-level assignments in source order over `initial`, honouring
/// conditions. Function/macro bodies and loop bodies are not applied.
pub fn resolved_assignments(initial: &Env, existing_paths: &BTreeSet<String>) -> Env {
    let mut env = initial.clone();
    for a in ASSIGNMENTS {
        if !a.scope.is_empty() { continue; }
        if !condition_holds(a.condition, &env, existing_paths) { continue; }
        let name = expand(a.name, &env);
        match a.mode {
            "unset" => { env.remove(&name); }
            "append" | "prepend" => {
                let value = expand(a.value, &env);
                let old = env.get(&name).cloned().unwrap_or_default();
                let joined = if old.is_empty() { value }
                    else if a.mode == "append" { format!("{old} {value}") }
                    else { format!("{value} {old}") };
                env.insert(name, joined);
            }
            "option" => {
                if !env.contains_key(&name) {
                    let value = expand(a.value, &env);
                    env.insert(name, value);
                }
            }
            _ => {
                let value = expand(a.value, &env);
                env.insert(name, value);
            }
        }
    }
    env
}

/// Recorded actions whose condition holds in `env` (top level only).
pub fn active_actions<'a>(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'a Action> {
    ACTIONS.iter()
        .filter(|a| a.scope.is_empty() && condition_holds(a.condition, env, existing_paths))
        .collect()
}


/// One `ExternalProject_Add` declaration, as data. Downloading,
/// configuring and building it are recorded, not performed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalProject {
    pub name: &'static str,
    pub condition: &'static str,
    pub scope: &'static str,
    pub url: &'static str,
    pub url_hash: &'static str,
    pub prefix: &'static str,
    pub install_dir: &'static str,
    pub download_dir: &'static str,
    pub source_dir: &'static str,
    pub binary_dir: &'static str,
    pub cmake_args: &'static [&'static str],
    pub configure_command: &'static [&'static str],
    pub build_command: &'static [&'static str],
    pub install_command: &'static [&'static str],
    pub patch_command: &'static [&'static str],
    pub depends: &'static [&'static str],
    /// Remaining keyword sections as `KEY=value` templates.
    pub other: &'static [&'static str],
}

/// External projects whose condition holds in `env`.
pub fn active_external_projects(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'static ExternalProject> {
    EXTERNAL_PROJECTS.iter()
        .filter(|p| p.scope.is_empty() && condition_holds(p.condition, env, existing_paths))
        .collect()
}

/// `add_dependencies` targets recorded for `target` in active actions.
pub fn dependencies_of(target: &str, env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'static str> {
    let mut out = Vec::new();
    for action in active_actions(env, existing_paths) {
        if action.command == "add_dependencies" && action.subject == target {
            out.extend(action.arguments.iter().copied());
        }
    }
    out
}

/// Active `harvest(...)` actions (library harvesting into the deps tree).
pub fn harvest_actions<'a>(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'a Action> {
    active_actions(env, existing_paths).into_iter().filter(|a| a.command == "harvest").collect()
}


/// Every variable assignment in the original, in source order.
pub const ASSIGNMENTS: &[Assignment] = &[
    Assignment { name: "USD_CXX_FLAGS", value: "${CMAKE_CXX_FLAGS} /DOIIO_STATIC_DEFINE /DOSL_STATIC_DEFINE", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "USD_CXX_FLAGS", value: "${USD_CXX_FLAGS} /DOIIO_NO_SSE", mode: "set", condition: "(WIN32) AND (BLENDER_PLATFORM_ARM)", scope: "", cache: "" },
    Assignment { name: "USD_OIIO_CMAKE_DEFINES", value: "-DOIIO_LIBRARIES=${LIBDIR}/openimageio/lib/OpenImageIO_d${LIBEXT}^^${LIBDIR}/openimageio/lib/OpenImageIO_util_d${LIBEXT}", mode: "set", condition: "(WIN32) AND (BUILD_MODE STREQUAL Debug)", scope: "", cache: "" },
    Assignment { name: "USD_PLATFORM_FLAGS", value: "${USD_OIIO_CMAKE_DEFINES} -DCMAKE_CXX_FLAGS=${USD_CXX_FLAGS} -DCMAKE_SHARED_LINKER_FLAGS_INIT=/LIBPATH:${LIBDIR}/tbb/lib -DPython_FIND_REGISTRY=NEVER -DPython3_EXECUTABLE=${PYTHON_BINARY}", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "USD_PLATFORM_FLAGS", value: "-DPXR_USE_DEBUG_PYTHON=ON", mode: "append", condition: "(WIN32) AND (BUILD_MODE STREQUAL Debug)", scope: "", cache: "" },
    Assignment { name: "USD_PLATFORM_FLAGS", value: "-DOPENVDB_LIBRARY=${LIBDIR}/openvdb/lib/openvdb_d.lib", mode: "append", condition: "(WIN32) AND (BUILD_MODE STREQUAL Debug)", scope: "", cache: "" },
    Assignment { name: "USD_PLATFORM_FLAGS", value: "-DCMAKE_MSVC_DEBUG_INFORMATION_FORMAT=''", mode: "append", condition: "(WIN32) AND (BUILD_MODE STREQUAL Debug)", scope: "", cache: "" },
    Assignment { name: "USD_PLATFORM_FLAGS", value: "-DPython3_ROOT_DIR=${LIBDIR}/python/ -DPYTHON_INCLUDE_DIR=${LIBDIR}/python/include/python${PYTHON_SHORT_VERSION}/ -DPYTHON_LIBRARY=${LIBDIR}/tbb/lib/${LIBPREFIX}${TBB_LIBRARY}${SHAREDLIBEXT}", mode: "set", condition: "(NOT (WIN32) AND (UNIX))", scope: "", cache: "" },
    Assignment { name: "USD_SHARED_LINKER_FLAGS", value: "-Xlinker -undefined -Xlinker dynamic_lookup", mode: "set", condition: "(NOT (WIN32) AND (UNIX)) AND (APPLE)", scope: "", cache: "" },
    Assignment { name: "USD_PLATFORM_FLAGS", value: "-DCMAKE_SHARED_LINKER_FLAGS=${USD_SHARED_LINKER_FLAGS}", mode: "append", condition: "(NOT (WIN32) AND (UNIX)) AND (APPLE)", scope: "", cache: "" },
    Assignment { name: "USD_PLATFORM_FLAGS", value: "-DPXR_ENABLE_VULKAN_SUPPORT=ON", mode: "append", condition: "(NOT APPLE)", scope: "", cache: "" },
    Assignment { name: "USD_EXTRA_ARGS", value: "${USD_PLATFORM_FLAGS} -DOPENSUBDIV_ROOT_DIR=${LIBDIR}/opensubdiv -DOpenImageIO_ROOT=${LIBDIR}/openimageio -DMaterialX_ROOT=${LIBDIR}/materialx -DOPENEXR_LIBRARIES=${LIBDIR}/imath/lib/${LIBPREFIX}Imath${OPENEXR_VERSION_POSTFIX}${SHAREDLIBEXT} -DOPENEXR_INCLUDE_DIR=${LIBDIR}/imath/include -DImath_DIR=${LIBDIR}/imath/lib/cmake/Imath -DOPENVDB_LOCATION=${LIBDIR}/openvdb -DPXR_SET_INTERNAL_NAMESPACE=${USD_NAMESPACE} -DPXR_ENABLE_PYTHON_SUPPORT=ON -DPXR_USE_PYTHON_3=ON -DPXR_BUILD_IMAGING=ON -DPXR_BUILD_TESTS=OFF -DPXR_BUILD_EXAMPLES=OFF -DPXR_BUILD_TUTORIALS=OFF -DPXR_BUILD_USDVIEW=OFF -DPXR_ENABLE_HDF5_SUPPORT=OFF -DPXR_ENABLE_MATERIALX_SUPPORT=ON -DPXR_ENABLE_OPENVDB_SUPPORT=ON -DPYTHON_EXECUTABLE=${PYTHON_BINARY} -DPython3_EXECUTABLE=${PYTHON_BINARY} -DPXR_BUILD_MONOLITHIC=ON -DPXR_ENABLE_OSL_SUPPORT=OFF -DPXR_ENABLE_GL_SUPPORT=ON -DPXR_BUILD_OPENIMAGEIO_PLUGIN=ON -DPXR_BUILD_OPENCOLORIO_PLUGIN=OFF -DPXR_ENABLE_PTEX_SUPPORT=OFF -DPXR_BUILD_USD_TOOLS=OFF -DCMAKE_DEBUG_POSTFIX=_d -DBUILD_SHARED_LIBS=ON -DTBB_DIR=${LIBDIR}/tbb/lib/cmake/TBB -DTBB_INCLUDE_DIRS=${LIBDIR}/tbb/include -DTBB_LIBRARIES=${LIBDIR}/tbb/lib/${LIBPREFIX}${TBB_LIBRARY}${SHAREDLIBEXT} -DTBB_LIBRARIES_DEBUG=${LIBDIR}/tbb/lib/${LIBPREFIX}${TBB_LIBRARY}${SHAREDLIBEXT} -DTBB_LIBRARIES_RELEASE=${LIBDIR}/tbb/lib/${LIBPREFIX}${TBB_LIBRARY}${SHAREDLIBEXT} -DVulkanHeaders_ROOT=${LIBDIR}/vulkan_headers -DVulkanLoader_ROOT=${LIBDIR}/vulkan_loader -DVulkanUtilityLibraries_ROOT=${LIBDIR}/vulkan_headers -DVulkanMemoryAllocator_ROOT=${LIBDIR}/vulkan_memory_allocator -DShaderC_ROOT=${LIBDIR}/shaderc -DSpirvReflect_ROOT=${LIBDIR}/spirv_reflect", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "USD_EXTRA_ARGS", value: "-DTBB_LIBRARIES_DEBUG=${LIBDIR}/tbb/lib/${LIBPREFIX}${TBB_LIBRARY}${SHAREDLIBEXT}", mode: "append", condition: "(NOT WIN32)", scope: "", cache: "" },
    Assignment { name: "PXR_LIB_PREFIX", value: "", mode: "set", condition: "(NOT WIN32) AND (USD_VERSION VERSION_LESS 21.11)", scope: "", cache: "" },
    Assignment { name: "PXR_LIB_PREFIX", value: "usd_", mode: "set", condition: "(NOT WIN32) AND (NOT (USD_VERSION VERSION_LESS 21.11))", scope: "", cache: "" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
    Action { command: "string", subject: "REPLACE", arguments: &[".", "_", "USD_NAMESPACE", "pxrBlender_v${USD_VERSION}"], condition: "", scope: "" },
    Action { command: "add_dependencies", subject: "external_usd", arguments: &["external_tbb", "external_opensubdiv", "external_python", "external_openimageio", "external_materialx", "external_vulkan_loader", "external_vulkan_headers", "external_vulkan_memory_allocator", "external_vulkan_utility_libraries", "external_shaderc", "external_spirv_reflect", "external_openvdb"], condition: "", scope: "" },
    Action { command: "externalproject_add_step", subject: "external_usd", arguments: &["after_install", "COMMAND", "${CMAKE_COMMAND}", "-E", "copy_directory", "${LIBDIR}/usd", "${HARVEST_TARGET}/usd", "DEPENDEES", "install"], condition: "(WIN32) AND (BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "externalproject_add_step", subject: "external_usd", arguments: &["after_install", "COMMAND", "${CMAKE_COMMAND}", "-E", "copy_directory", "${LIBDIR}/usd/lib/site-packages", "${HARVEST_TARGET}/usd/lib/debug/site-packages", "COMMAND", "${CMAKE_COMMAND}", "-E", "copy", "${LIBDIR}/usd/lib/usd_ms_d.dll", "${HARVEST_TARGET}/usd/lib/usd_ms_d.dll", "COMMAND", "${CMAKE_COMMAND}", "-E", "copy", "${LIBDIR}/usd/lib/usd_ms_d.lib", "${HARVEST_TARGET}/usd/lib/usd_ms_d.lib", "DEPENDEES", "install"], condition: "(WIN32) AND (BUILD_MODE STREQUAL Debug)", scope: "" },
    Action { command: "harvest", subject: "external_usd", arguments: &["usd/include", "usd/include", "*.h"], condition: "(NOT (WIN32))", scope: "" },
    Action { command: "harvest", subject: "external_usd", arguments: &["usd/include", "usd/include", "*.hpp"], condition: "(NOT (WIN32))", scope: "" },
    Action { command: "harvest_rpath_lib", subject: "external_usd", arguments: &["usd/lib", "usd/lib", "libusd_ms${SHAREDLIBEXT}"], condition: "(NOT (WIN32))", scope: "" },
    Action { command: "harvest", subject: "external_usd", arguments: &["usd/lib/usd", "usd/lib/usd", "*"], condition: "(NOT (WIN32))", scope: "" },
    Action { command: "harvest_rpath_python", subject: "external_usd", arguments: &["usd/lib/python${PYTHON_SHORT_VERSION}/site-packages/pxr", "python/lib/python${PYTHON_SHORT_VERSION}/site-packages/pxr", "*"], condition: "(NOT (WIN32))", scope: "" },
    Action { command: "harvest", subject: "external_usd", arguments: &["usd/plugin", "usd/plugin", "*"], condition: "(NOT (WIN32))", scope: "" },
];

/// Every external project declared in the original, in source order.
pub const EXTERNAL_PROJECTS: &[ExternalProject] = &[
    ExternalProject {
        name: "external_usd",
        condition: "",
        scope: "",
        url: "file://${PACKAGE_DIR}/${USD_FILE}",
        url_hash: "${USD_HASH_TYPE}=${USD_HASH} CMAKE_GENERATOR ${PLATFORM_ALT_GENERATOR}",
        prefix: "${BUILD_DIR}/usd",
        install_dir: "${LIBDIR}/usd",
        download_dir: "${DOWNLOAD_DIR}",
        source_dir: "",
        binary_dir: "",
        cmake_args: &["-DCMAKE_INSTALL_PREFIX=${LIBDIR}/usd", "-Wno-dev", "${DEFAULT_CMAKE_FLAGS}", "${USD_EXTRA_ARGS}"],
        configure_command: &[],
        build_command: &[],
        install_command: &[],
        patch_command: &["${PATCH_CMD}", "-p", "1", "-d", "${BUILD_DIR}/usd/src/external_usd", "<", "${PATCH_DIR}/usd.diff", "&&", "${PATCH_CMD}", "-p", "1", "-d", "${BUILD_DIR}/usd/src/external_usd", "<", "${PATCH_DIR}/usd_core_profile.diff", "&&", "${PATCH_CMD}", "-p", "1", "-d", "${BUILD_DIR}/usd/src/external_usd", "<", "${PATCH_DIR}/usd_ctor.diff", "&&", "${PATCH_CMD}", "-p", "1", "-d", "${BUILD_DIR}/usd/src/external_usd", "<", "${PATCH_DIR}/usd_noboost.diff", "&&", "${PATCH_CMD}", "-p", "1", "-d", "${BUILD_DIR}/usd/src/external_usd", "<", "${PATCH_DIR}/usd_no_vulkan_sdk.diff", "&&", "${CMAKE_COMMAND}", "-E", "remove", "${BUILD_DIR}/usd/src/external_usd/pxr/imaging/hgiVulkan/vk_mem_alloc.h", "&&", "${PATCH_CMD}", "-p", "1", "-d", "${BUILD_DIR}/usd/src/external_usd", "<", "${PATCH_DIR}/usd_storm_vulkan.diff", "&&", "${PATCH_CMD}", "-p", "1", "-d", "${BUILD_DIR}/usd/src/external_usd", "<", "${PATCH_DIR}/usd_vulkan_headless_3931.diff"],
        depends: &[],
        other: &["LIST_SEPARATOR=^^"],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity() {
        assert_eq!(ORIGINAL_PATH, "build_files/build_environment/cmake/usd.cmake");
        assert_eq!(ORIGINAL_LINES, 231);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }

    #[test]
    fn expand_and_truthiness() {
        let mut env = Env::new();
        env.insert("ROOT".to_string(), "/opt/deps".to_string());
        env.insert("ENV:HOME".to_string(), "/home/tester".to_string());
        assert_eq!(expand("${ROOT}/lib", &env), "/opt/deps/lib");
        assert_eq!(expand("$ENV{HOME}/x", &env), "/home/tester/x");
        assert_eq!(expand("${MISSING}y", &env), "y");
        assert!(truthy("ON") && truthy("1") && !truthy("OFF") && !truthy("X-NOTFOUND"));
    }

    #[test]
    fn condition_evaluation() {
        let mut env = Env::new();
        env.insert("WIN32".to_string(), "TRUE".to_string());
        env.insert("BUILD_MODE".to_string(), "Debug".to_string());
        let paths = BTreeSet::new();
        assert!(condition_holds("", &env, &paths));
        assert!(condition_holds("WIN32", &env, &paths));
        assert!(!condition_holds("NOT WIN32", &env, &paths));
        assert!(condition_holds("BUILD_MODE STREQUAL Debug", &env, &paths));
        assert!(!condition_holds("APPLE", &env, &paths));
    }

    #[test]
    fn resolved_assignments_apply() {
        let env = resolved_assignments(&Env::new(), &BTreeSet::new());
        assert!(env.contains_key("USD_EXTRA_ARGS"));
    }

    #[test]
    fn external_projects_recorded() {
        assert_eq!(EXTERNAL_PROJECTS.len(), 1);
        assert!(EXTERNAL_PROJECTS.iter().all(|p| !p.name.is_empty()));
    }
}
