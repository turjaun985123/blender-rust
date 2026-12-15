//! Conversion of upstream Blender build file `build_files/build_environment/cmake/ffmpeg.cmake`.
//!
//! Declares external project(s) external_ffmpeg.
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments and other commands are recorded in the tables below;
//! CMake execution itself is recorded as actions, not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/build_environment/cmake/ffmpeg.cmake";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 337;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::{BTreeMap, BTreeSet};
/// Stand-in CMake variable environment (`ENV:NAME` = `$ENV{NAME}`,
/// `TARGET:name`/`COMMAND:name` mark defined targets/commands).
pub type Env = BTreeMap<String, String>;
/// One assignment, in source order: `value` template (list items
/// space-joined), `mode` set/append/prepend/concat/concat_prepend/
/// option/unset, `condition` (empty = unconditional), `scope`
/// (empty = top level, else `function:name`), `cache` type if used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assignment { pub name: &'static str, pub value: &'static str, pub mode: &'static str,
    pub condition: &'static str, pub scope: &'static str, pub cache: &'static str }
/// A non-assignment command recorded as an action, not executed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action { pub command: &'static str, pub subject: &'static str,
    pub arguments: &'static [&'static str], pub condition: &'static str, pub scope: &'static str }
/// Expand `${VAR}`, nested `${${VAR}}`, `$ENV{VAR}`; unknown = empty.
pub fn expand(template: &str, env: &Env) -> String {
    let (b, mut out, mut i) = (template.as_bytes(), String::new(), 0);
    while i < b.len() {
        let env_ref = template[i..].starts_with("$ENV{");
        if env_ref || template[i..].starts_with("${") {
            let open = i + if env_ref { 5 } else { 2 };
            let (mut depth, mut j) = (1usize, open);
            while j < b.len() && depth > 0 {
                if template[j..].starts_with("${") { depth += 1; j += 2; continue; }
                if b[j] == b'}' { depth -= 1; if depth == 0 { break; } }
                j += 1;
            }
            if depth == 0 {
                let inner = expand(&template[open..j], env);
                let key = if env_ref { format!("ENV:{inner}") } else { inner };
                if let Some(v) = env.get(&key) { out.push_str(v); }
                i = j + 1; continue;
            }
        }
        let len = template[i..].chars().next().map_or(1, |c| c.len_utf8());
        out.push_str(&template[i..i + len]); i += len;
    }
    out
}
/// CMake truthiness of an already-expanded value.
pub fn truthy(value: &str) -> bool {
    let v = value.trim(); if v.is_empty() { return false; }
    let up = v.to_ascii_uppercase();
    if matches!(up.as_str(), "0"|"OFF"|"NO"|"FALSE"|"N"|"IGNORE"|"NOTFOUND") || up.ends_with("-NOTFOUND") { return false; }
    v.parse::<f64>().map_or(true, |n| n != 0.0)
}
fn tokenize(cond: &str) -> Vec<String> {
    let (cs, mut toks, mut i): (Vec<char>, Vec<String>, usize) = (cond.chars().collect(), Vec::new(), 0);
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() { i += 1; continue; }
        if c == '(' || c == ')' { toks.push(c.to_string()); i += 1; continue; }
        if c == '"' { let mut s = String::new(); i += 1;
            while i < cs.len() && cs[i] != '"' { s.push(cs[i]); i += 1; }
            i += 1; toks.push(format!("\"{s}\"")); continue; }
        let (mut s, mut depth) = (String::new(), 0i32);
        while i < cs.len() { let c = cs[i];
            if depth == 0 && (c.is_whitespace() || c == '(' || c == ')') { break; }
            if c == '{' { depth += 1; } else if c == '}' { depth -= 1; }
            s.push(c); i += 1; }
        toks.push(s);
    }
    toks
}
struct Parser<'a> { toks: Vec<String>, pos: usize, env: &'a Env, paths: &'a BTreeSet<String> }
impl Parser<'_> {
    fn peek(&self) -> Option<&str> { self.toks.get(self.pos).map(String::as_str) }
    fn next(&mut self) -> Option<String> { let t = self.toks.get(self.pos).cloned(); if t.is_some() { self.pos += 1; } t }
    fn resolve(&self, tok: &str) -> String {
        if let Some(q) = tok.strip_prefix('"').and_then(|s| s.strip_suffix('"')) { return expand(q, self.env); }
        let e = expand(tok, self.env); if e != tok { return e; }
        self.env.get(tok).cloned().unwrap_or_else(|| tok.to_string())
    }
    fn or(&mut self) -> bool { let mut v = self.and(); while self.peek() == Some("OR") { self.next(); let r = self.and(); v = v || r; } v }
    fn and(&mut self) -> bool { let mut v = self.unary(); while self.peek() == Some("AND") { self.next(); let r = self.unary(); v = v && r; } v }
    fn unary(&mut self) -> bool { if self.peek() == Some("NOT") { self.next(); !self.unary() } else { self.primary() } }
    fn primary(&mut self) -> bool {
        match self.next() {
            None => false,
            Some(t) if t == "(" => { let v = self.or(); if self.peek() == Some(")") { self.next(); } v }
            Some(t) if t == "DEFINED" => match self.next() {
                Some(name) => {
                    if let Some(e) = name.strip_prefix("ENV{").and_then(|s| s.strip_suffix('}')) { self.env.contains_key(&format!("ENV:{e}")) }
                    else if let Some(c) = name.strip_prefix("CACHE{").and_then(|s| s.strip_suffix('}')) { self.env.contains_key(c) }
                    else { self.env.contains_key(&expand(&name, self.env)) }
                }
                None => false,
            },
            Some(t) if matches!(t.as_str(), "EXISTS"|"IS_DIRECTORY"|"IS_SYMLINK"|"IS_ABSOLUTE"|"IS_NEWER_THAN") => {
                let p = self.next().map(|p| self.resolve(&p)).unwrap_or_default();
                if t == "IS_NEWER_THAN" { let _ = self.next(); }
                if t == "IS_ABSOLUTE" { p.starts_with('/') || p.contains(":/") } else { self.paths.contains(&p) }
            }
            Some(t) if matches!(t.as_str(), "TARGET"|"COMMAND"|"POLICY"|"TEST") =>
                self.next().map_or(false, |n| self.env.contains_key(&format!("{t}:{n}"))),
            Some(lhs) => {
                if let Some(op) = self.peek().map(str::to_string) {
                    if is_comparison(&op) { self.next(); let rhs = self.next().unwrap_or_default();
                        return compare(&op, &self.resolve(&lhs), &self.resolve(&rhs), &rhs, self.env); }
                }
                if lhs.starts_with('"') || lhs.contains("${") { truthy(&self.resolve(&lhs)) }
                else if let Some(v) = self.env.get(&lhs) { truthy(v) }
                else { matches!(lhs.to_ascii_uppercase().as_str(), "ON"|"YES"|"TRUE"|"Y") || lhs.parse::<f64>().map_or(false, |n| n != 0.0) }
            }
        }
    }
}
fn is_comparison(op: &str) -> bool { matches!(op, "STREQUAL"|"STRLESS"|"STRGREATER"|"STRLESS_EQUAL"|"STRGREATER_EQUAL"
    |"EQUAL"|"LESS"|"GREATER"|"LESS_EQUAL"|"GREATER_EQUAL"|"MATCHES"|"IN_LIST"|"VERSION_EQUAL"|"VERSION_LESS"
    |"VERSION_GREATER"|"VERSION_LESS_EQUAL"|"VERSION_GREATER_EQUAL"|"PATH_EQUAL") }
fn compare(op: &str, lhs: &str, rhs: &str, rhs_raw: &str, env: &Env) -> bool {
    use std::cmp::Ordering::*;
    if op == "IN_LIST" { return env.get(rhs_raw).map_or(false, |l| l.split([';', ' ']).any(|i| i == lhs)); }
    if op == "MATCHES" { return matches_simple(lhs, rhs); }
    let ord = if op.starts_with("VERSION_") { compare_versions(lhs, rhs) }
        else if op.starts_with("STR") || op == "PATH_EQUAL" { lhs.cmp(rhs) }
        else { match (lhs.parse::<f64>(), rhs.parse::<f64>()) {
            (Ok(a), Ok(b)) => a.partial_cmp(&b).unwrap_or(Equal), _ => lhs.cmp(rhs) } };
    match op { "STREQUAL"|"PATH_EQUAL"|"EQUAL"|"VERSION_EQUAL" => ord == Equal,
        "STRLESS"|"LESS"|"VERSION_LESS" => ord == Less,
        "STRGREATER"|"GREATER"|"VERSION_GREATER" => ord == Greater,
        "STRLESS_EQUAL"|"LESS_EQUAL"|"VERSION_LESS_EQUAL" => ord != Greater,
        _ => ord != Less }
}
/// Dotted-version comparison over numeric components.
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let (pa, pb): (Vec<&str>, Vec<&str>) = (a.split(['.', '-', '_']).collect(), b.split(['.', '-', '_']).collect());
    for i in 0..pa.len().max(pb.len()) {
        let x = pa.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        let y = pb.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        if x != y { return x.cmp(&y); }
    }
    std::cmp::Ordering::Equal
}
/// Simplified `MATCHES`: `^`/`$` anchors and `.*` wildcards only.
fn matches_simple(text: &str, pattern: &str) -> bool {
    let (a_start, a_end) = (pattern.starts_with('^'), pattern.ends_with('$'));
    let core = pattern.trim_start_matches('^').trim_end_matches('$');
    let mut pos = 0usize;
    for (idx, part) in core.split(".*").enumerate() {
        if part.is_empty() { continue; }
        match text[pos..].find(part) {
            Some(f) => { if idx == 0 && a_start && f != 0 { return false; } pos += f + part.len(); }
            None => return false,
        }
    }
    !a_end || pos == text.len() || core.ends_with(".*")
}
/// Evaluate a recorded condition; empty holds, `FOREACH` guards never
/// hold at top level (loop bodies are recorded, not unrolled).
pub fn condition_holds(condition: &str, env: &Env, existing_paths: &BTreeSet<String>) -> bool {
    let cond = condition.trim();
    if cond.is_empty() { return true; }
    if cond.contains("FOREACH ") { return false; }
    Parser { toks: tokenize(cond), pos: 0, env, paths: existing_paths }.or()
}
/// Apply top-level assignments in source order over `initial`.
pub fn resolved_assignments(initial: &Env, existing_paths: &BTreeSet<String>) -> Env {
    let mut env = initial.clone();
    for a in ASSIGNMENTS {
        if !a.scope.is_empty() || !condition_holds(a.condition, &env, existing_paths) { continue; }
        let name = expand(a.name, &env);
        match a.mode {
            "unset" => { env.remove(&name); }
            "option" => { if !env.contains_key(&name) { let v = expand(a.value, &env); env.insert(name, v); } }
            "append"|"prepend"|"concat"|"concat_prepend" => {
                let (value, old) = (expand(a.value, &env), env.get(&name).cloned().unwrap_or_default());
                let joined = match a.mode {
                    "append" if !old.is_empty() && !value.is_empty() => format!("{old} {value}"),
                    "prepend" if !old.is_empty() && !value.is_empty() => format!("{value} {old}"),
                    "concat" => format!("{old}{value}"), "concat_prepend" => format!("{value}{old}"),
                    _ if old.is_empty() => value, _ => old };
                env.insert(name, joined);
            }
            _ => { let v = expand(a.value, &env); env.insert(name, v); }
        }
    }
    env
}
/// Recorded top-level actions whose condition holds in `env`.
pub fn active_actions<'a>(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'a Action> {
    ACTIONS.iter().filter(|a| a.scope.is_empty() && condition_holds(a.condition, env, existing_paths)).collect()
}


/// One `ExternalProject_Add` declaration, as data (`other` = remaining
/// keyword sections as `KEY=value`); building it is not performed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalProject { pub name: &'static str, pub condition: &'static str, pub scope: &'static str,
    pub url: &'static str, pub url_hash: &'static str, pub prefix: &'static str,
    pub install_dir: &'static str, pub download_dir: &'static str,
    pub source_dir: &'static str, pub binary_dir: &'static str,
    pub cmake_args: &'static [&'static str], pub configure_command: &'static [&'static str],
    pub build_command: &'static [&'static str], pub install_command: &'static [&'static str],
    pub patch_command: &'static [&'static str], pub depends: &'static [&'static str],
    pub other: &'static [&'static str] }
/// External projects whose condition holds in `env`.
pub fn active_external_projects(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'static ExternalProject> {
    EXTERNAL_PROJECTS.iter().filter(|p| p.scope.is_empty() && condition_holds(p.condition, env, existing_paths)).collect()
}


/// `add_dependencies` targets recorded for `target` in active actions.
pub fn dependencies_of(target: &str, env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'static str> {
    active_actions(env, existing_paths).iter().filter(|a| a.command == "add_dependencies" && a.subject == target)
        .flat_map(|a| a.arguments.iter().copied()).collect()
}


/// Active `harvest(...)` actions (library harvesting into the deps tree).
pub fn harvest_actions<'a>(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'a Action> {
    active_actions(env, existing_paths).into_iter().filter(|a| a.command == "harvest").collect()
}

/// Every variable assignment in the original, in source order.
pub const ASSIGNMENTS: &[Assignment] = &[
    Assignment { name: "temp_LIBDIR", value: "${LIBDIR}", mode: "set", condition: "(NOT WIN32)", scope: "", cache: "" },
    Assignment { name: "LIBDIR_FLAG", value: "-L", mode: "set", condition: "(NOT WIN32)", scope: "", cache: "" },
    Assignment { name: "temp_LIBDIR", value: "${msys2_LIBDIR}", mode: "set", condition: "(NOT (NOT WIN32))", scope: "", cache: "" },
    Assignment { name: "LIBDIR_FLAG", value: "-LIBPATH:", mode: "set", condition: "(NOT (NOT WIN32))", scope: "", cache: "" },
    Assignment { name: "FFMPEG_CFLAGS", value: "\n-I${temp_LIBDIR}/lame/include \n-I${temp_LIBDIR}/openjpeg/include/ \n-I${temp_LIBDIR}/ogg/include \n-I${temp_LIBDIR}/vorbis/include \n-I${temp_LIBDIR}/theora/include \n-I${temp_LIBDIR}/opus/include \n-I${temp_LIBDIR}/vpx/include \n-I${temp_LIBDIR}/x264/include \n-I${temp_LIBDIR}/zlib/include \n-I${temp_LIBDIR}/aom/include \n-I${temp_LIBDIR}/x265/include \n-I${temp_LIBDIR}/vulkan_headers/include \n-I${temp_LIBDIR}/ffnvcodec/include", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_LDFLAGS", value: "\n${LIBDIR_FLAG}${temp_LIBDIR}/lame/lib \n${LIBDIR_FLAG}${temp_LIBDIR}/openjpeg/lib \n${LIBDIR_FLAG}${temp_LIBDIR}/ogg/lib \n${LIBDIR_FLAG}${temp_LIBDIR}/vorbis/lib \n${LIBDIR_FLAG}${temp_LIBDIR}/theora/lib \n${LIBDIR_FLAG}${temp_LIBDIR}/opus/lib \n${LIBDIR_FLAG}${temp_LIBDIR}/vpx/lib \n${LIBDIR_FLAG}${temp_LIBDIR}/x264/lib \n${LIBDIR_FLAG}${temp_LIBDIR}/x265/lib \n${LIBDIR_FLAG}${temp_LIBDIR}/zlib/lib \n${LIBDIR_FLAG}${temp_LIBDIR}/aom/lib", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_PATCH_FILE", value: "", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_CFLAGS", value: "\n${FFMPEG_CFLAGS} \n-I${temp_LIBDIR}/openjpeg_msvc/include/openjpeg-2.5 \n-I${temp_LIBDIR}/opus/include/opus \n-I${temp_LIBDIR}/amf/include \n-DOPJ_STATIC \n-MD \n-UHAVE_UNISTD_H", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "FFMPEG_LDFLAGS", value: "\n${FFMPEG_LDFLAGS} \n${LIBDIR_FLAG}${temp_LIBDIR}/openjpeg_msvc/lib \nucrt.lib", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "FFMPEG_PATCH_FILE", value: "${PATCH_DIR}/ffmpeg_windows.diff", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "FFMPEG_PATCH_FILE", value: "${PATCH_DIR}/ffmpeg.diff", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "FFMPEG_EXTRA_FLAGS", value: "--pkg-config-flags=--static --extra-cflags=${FFMPEG_CFLAGS} --extra-ldflags=${FFMPEG_LDFLAGS}", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_ENV", value: "", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_ENV", value: "PKG_CONFIG_PATH=\n${temp_LIBDIR}/openjpeg/lib/pkgconfig:\n${temp_LIBDIR}/x264/lib/pkgconfig:\n${temp_LIBDIR}/vorbis/lib/pkgconfig:\n${temp_LIBDIR}/ogg/lib/pkgconfig:\n${temp_LIBDIR}/vpx/lib/pkgconfig:\n${temp_LIBDIR}/theora/lib/pkgconfig:\n${temp_LIBDIR}/openjpeg/lib/pkgconfig:\n${temp_LIBDIR}/opus/lib/pkgconfig:\n${temp_LIBDIR}/aom/lib/pkgconfig:\n${temp_LIBDIR}/x265/lib/pkgconfig:\n${temp_LIBDIR}/ffnvcodec/lib/pkgconfig:", mode: "set", condition: "(NOT WIN32)", scope: "", cache: "" },
    Assignment { name: "temp_LIBDIR", value: "", mode: "unset", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_EXTRA_FLAGS", value: "${FFMPEG_EXTRA_FLAGS} --disable-static --enable-shared --enable-w32threads --disable-pthreads --enable-libopenjpeg --disable-mediafoundation --toolchain=msvc --target-os=win32", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "FFMPEG_EXTRA_FLAGS", value: "${FFMPEG_EXTRA_FLAGS} --arch=aarch64 --as=${DOWNLOAD_DIR}/msys2/msys64/usr/bin/gas-preprocessor.pl -arch aarch64 -as-type armasm -- armasm64 -nologo --cc=${LIBDIR}/llvm/bin/clang-cl.exe --cxx=${LIBDIR}/llvm/bin/clang-cl.exe --windres=${LIBDIR}/llvm/bin/llvm-rc.exe --nm=${LIBDIR}/llvm/bin/llvm-nm.exe --ar='${LIBDIR}/llvm/bin/llvm-ar.exe' --ranlib=${LIBDIR}/llvm/bin/llvm-ranlib.exe", mode: "set", condition: "(WIN32) AND (BLENDER_PLATFORM_ARM)", scope: "", cache: "" },
    Assignment { name: "FFMPEG_EXTRA_FLAGS", value: "${FFMPEG_EXTRA_FLAGS} --disable-inline-asm --arch=x86_64", mode: "set", condition: "(WIN32) AND (NOT (BLENDER_PLATFORM_ARM))", scope: "", cache: "" },
    Assignment { name: "FFMPEG_CONFIGURE_COMMAND", value: "${CONFIGURE_ENV_MSVC}", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "FFMPEG_EXTRA_FLAGS", value: "${FFMPEG_EXTRA_FLAGS} --enable-static --disable-shared --enable-libopenjpeg", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "FFMPEG_CONFIGURE_COMMAND", value: "${CONFIGURE_ENV_NO_PERL}", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "FFMPEG_EXTRA_FLAGS", value: "${FFMPEG_EXTRA_FLAGS} --x86asmexe=${LIBDIR}/nasm/bin/nasm", mode: "set", condition: "(UNIX)", scope: "", cache: "" },
    Assignment { name: "FFMPEG_EXTRA_FLAGS", value: "${FFMPEG_EXTRA_FLAGS} --target-os=darwin --enable-videotoolbox --disable-vulkan --x86asmexe=${LIBDIR}/nasm/bin/nasm --disable-nvenc --disable-nvdec --disable-amf", mode: "set", condition: "(APPLE)", scope: "", cache: "" },
    Assignment { name: "FFMPEG_EXTRA_FLAGS", value: "${FFMPEG_EXTRA_FLAGS} --enable-d3d11va --disable-videotoolbox --enable-vulkan", mode: "set", condition: "(NOT (APPLE) AND (WIN32))", scope: "", cache: "" },
    Assignment { name: "FFMPEG_EXTRA_FLAGS", value: "${FFMPEG_EXTRA_FLAGS} --disable-nvenc --disable-nvdec --disable-amf", mode: "set", condition: "(NOT (APPLE) AND (WIN32)) AND (BLENDER_PLATFORM_WINDOWS_ARM)", scope: "", cache: "" },
    Assignment { name: "FFMPEG_EXTRA_FLAGS", value: "${FFMPEG_EXTRA_FLAGS} --enable-nvenc --enable-nvdec --enable-amf", mode: "set", condition: "(NOT (APPLE) AND (WIN32)) AND (NOT (BLENDER_PLATFORM_WINDOWS_ARM))", scope: "", cache: "" },
    Assignment { name: "FFMPEG_EXTRA_FLAGS", value: "${FFMPEG_EXTRA_FLAGS} --x86asmexe=${LIBDIR}/nasm/bin/nasm --disable-videotoolbox --enable-nvdec --enable-nvenc --enable-vulkan --disable-amf", mode: "set", condition: "(NOT (APPLE) AND NOT (NOT (APPLE) AND (WIN32)) AND (UNIX))", scope: "", cache: "" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
    Action { command: "set_target_properties", subject: "external_ffmpeg", arguments: &["PROPERTIES", "FOLDER", "Mingw"], condition: "(MSVC)", scope: "" },
    Action { command: "add_dependencies", subject: "external_ffmpeg", arguments: &["external_zlib", "external_x264", "external_x265", "external_opus", "external_vpx", "external_theora", "external_vorbis", "external_ogg", "external_lame", "external_aom", "external_sndfile", "external_flac", "external_vulkan_headers"], condition: "", scope: "" },
    Action { command: "add_dependencies", subject: "external_ffmpeg", arguments: &["external_zlib", "external_openjpeg_msvc"], condition: "(WIN32)", scope: "" },
    Action { command: "add_dependencies", subject: "external_ffmpeg", arguments: &["external_llvm"], condition: "(WIN32) AND (BLENDER_PLATFORM_ARM)", scope: "" },
    Action { command: "add_dependencies", subject: "external_ffmpeg", arguments: &["external_nasm", "external_openjpeg"], condition: "(UNIX)", scope: "" },
    Action { command: "add_dependencies", subject: "external_ffmpeg", arguments: &["external_ffnvcodec"], condition: "(NOT APPLE AND NOT BLENDER_PLATFORM_WINDOWS_ARM)", scope: "" },
    Action { command: "add_dependencies", subject: "external_ffmpeg", arguments: &["external_amf"], condition: "(WIN32 AND NOT BLENDER_PLATFORM_WINDOWS_ARM)", scope: "" },
    Action { command: "externalproject_add_step", subject: "external_ffmpeg", arguments: &["after_install", "COMMAND", "${CMAKE_COMMAND}", "-E", "copy_directory", "${LIBDIR}/ffmpeg/include", "${HARVEST_TARGET}/ffmpeg/include", "COMMAND", "${CMAKE_COMMAND}", "-E", "copy_directory", "${LIBDIR}/ffmpeg/bin", "${HARVEST_TARGET}/ffmpeg/lib", "DEPENDEES", "install"], condition: "(WIN32) AND (BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "harvest", subject: "external_ffmpeg", arguments: &["ffmpeg/include", "ffmpeg/include", "*.h"], condition: "(NOT (WIN32))", scope: "" },
    Action { command: "harvest", subject: "external_ffmpeg", arguments: &["ffmpeg/lib", "ffmpeg/lib", "*.a"], condition: "(NOT (WIN32))", scope: "" },
];

/// Every external project declared in the original, in source order.
pub const EXTERNAL_PROJECTS: &[ExternalProject] = &[
    ExternalProject {
        name: "external_ffmpeg", condition: "", scope: "",
        url: "file://${PACKAGE_DIR}/${FFMPEG_FILE}", url_hash: "${FFMPEG_HASH_TYPE}=${FFMPEG_HASH}",
        prefix: "${BUILD_DIR}/ffmpeg", install_dir: "${LIBDIR}/ffmpeg",
        download_dir: "${DOWNLOAD_DIR}", source_dir: "", binary_dir: "",
        cmake_args: &["-DCMAKE_INSTALL_PREFIX=${LIBDIR}/ffmpeg", "${DEFAULT_CMAKE_FLAGS}"],
        configure_command: &["${FFMPEG_CONFIGURE_COMMAND}", "&&", "cd", "${BUILD_DIR}/ffmpeg/src/external_ffmpeg/", "&&", "${FFMPEG_ENV}", "${CONFIGURE_COMMAND_NO_TARGET}", "${FFMPEG_EXTRA_FLAGS}", "--disable-lzma", "--disable-vdpau", "--disable-bzlib", "--disable-libgsm", "--disable-libspeex", "--enable-libvpx", "--enable-libopus", "--prefix=${LIBDIR}/ffmpeg", "--enable-libtheora", "--enable-libvorbis", "--enable-zlib", "--enable-stripping", "--enable-runtime-cpudetect", "--disable-vaapi", "--disable-nonfree", "--enable-gpl", "--enable-libmp3lame", "--disable-librtmp", "--enable-libx264", "--enable-libx265", "--enable-libaom", "--disable-libopencore-amrnb", "--disable-libopencore-amrwb", "--disable-libdc1394", "--disable-version3", "--disable-debug", "--enable-optimizations", "--enable-ffplay", "--disable-openssl", "--disable-securetransport", "--disable-indev=avfoundation", "--disable-indev=qtkit", "--disable-sdl2", "--disable-gnutls", "--disable-libxcb", "--disable-xlib", "--disable-audiotoolbox", "--disable-cuvid", "--disable-indev=jack", "--disable-indev=alsa", "--disable-outdev=alsa", "--disable-sndio", "--disable-doc"],
        build_command: &["${FFMPEG_CONFIGURE_COMMAND}", "&&", "cd", "${BUILD_DIR}/ffmpeg/src/external_ffmpeg/", "&&", "make", "-j${MAKE_THREADS}"],
        install_command: &["${FFMPEG_CONFIGURE_COMMAND}", "&&", "cd", "${BUILD_DIR}/ffmpeg/src/external_ffmpeg/", "&&", "make", "install"],
        patch_command: &["${PATCH_CMD}", "--verbose", "-p", "1", "-N", "-d", "${BUILD_DIR}/ffmpeg/src/external_ffmpeg", "<", "${FFMPEG_PATCH_FILE}"],
        depends: &[],
        other: &[],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity_and_tables() {
        assert_eq!(ORIGINAL_PATH, "build_files/build_environment/cmake/ffmpeg.cmake");
        assert_eq!(ORIGINAL_LINES, 337);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
        assert_eq!(ASSIGNMENTS.len(), 27);
        assert_eq!(ACTIONS.len(), 10);
        assert_eq!(EXTERNAL_PROJECTS.len(), 1);
        assert!(EXTERNAL_PROJECTS.iter().all(|p| !p.name.is_empty()));
    }

    #[test]
    fn expand_truthiness_and_conditions() {
        let mut env = Env::new();
        env.insert("ROOT".to_string(), "/opt/deps".to_string());
        env.insert("WIN32".to_string(), "TRUE".to_string());
        env.insert("BUILD_MODE".to_string(), "Debug".to_string());
        let paths = BTreeSet::new();
        assert_eq!(expand("${ROOT}/lib", &env), "/opt/deps/lib");
        assert_eq!(expand("${MISSING}y", &env), "y");
        assert!(truthy("ON") && !truthy("OFF") && !truthy("X-NOTFOUND"));
        assert!(condition_holds("", &env, &paths));
        assert!(condition_holds("(WIN32) AND (BUILD_MODE STREQUAL Debug)", &env, &paths));
        assert!(!condition_holds("APPLE", &env, &paths));
        assert!(!condition_holds("NOT (WIN32)", &env, &paths));
    }
}
