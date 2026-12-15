//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/shader_tool.cc`.
//!
//! Self-contained; not module-wired. Written, not run (write-only program).
//! The `shader_tool` command-line driver: argument handling, include-file
//! listing, recursive external-symbol scanning, language selection
//! (including the legacy-BSL fallback list), conversion, and writing the
//! output / metadata / infos / depfile. Filesystem and processor are local
//! stand-ins behind traits so the driver logic is testable without I/O.

use std::collections::HashSet;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/shader_tool.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 257;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: CLI driver, language selection, symbol scanning and depfile logic mirrored; filesystem and SourceProcessor/metadata are trait stand-ins";

pub const USAGE: &str =
    "Usage: shader_tool <data_file_from> <data_file_to> <metadata_file_to> <infos_file_to> <dep_file_to> <include_dir1> <include_dir2> ...";

/// Minimum argc (program + 5 files; include dirs follow).
pub const MIN_ARGC: usize = 6;

/// BSL files still routed to the legacy compiler by name.
pub const LEGACY_BSL_FILES: &[&str] = &[
    "gpu_shader_material_radial_tiling.bsl.hh",
    "gpu_shader_material_tex_voronoi.bsl.hh",
];

/// Directory fragments whose BSL files use the new compiler; BSL files
/// outside all of them fall back to legacy (`BLENDER_GLSL`).
pub const NEW_BSL_DIRS: &[&str] = &[
    "gpu/shaders/",
    "draw/intern/shaders/",
    "workbench/shaders/",
    "overlay/shaders/",
    "select/shaders/",
    "eevee/shaders/",
    "gpencil/shaders/",
    "compositor/shaders/",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Unknown,
    Cpp,
    Msl,
    Glsl,
    Bsl,
    Info,
    BlenderGlsl,
    Il,
}

pub fn language_from_filename(filename: &str) -> Language {
    if filename.ends_with(".msl") {
        Language::Msl
    } else if filename.ends_with(".glsl") {
        Language::Glsl
    } else if filename.ends_with(".bsl.hh") {
        Language::Bsl
    } else if filename.ends_with("_infos.hh") {
        Language::Info
    } else if filename.ends_with(".hh") {
        Language::Cpp
    } else {
        Language::Unknown
    }
}

/// Language actually used for conversion: build-time GLSL is blender-GLSL,
/// and non-ported BSL falls back to the legacy compiler.
pub fn effective_language(filename: &str) -> Language {
    let language = language_from_filename(filename);
    if language == Language::Glsl {
        return Language::BlenderGlsl;
    }
    if language == Language::Bsl {
        let legacy_by_name = LEGACY_BSL_FILES.iter().any(|f| filename.ends_with(f));
        let outside_new_dirs = NEW_BSL_DIRS.iter().all(|d| !filename.contains(d));
        if legacy_by_name || outside_new_dirs {
            return Language::BlenderGlsl;
        }
    }
    language
}

/// Parsed command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub input_file: String,
    pub output_file: String,
    pub metadata_file: String,
    pub infos_file: String,
    pub dep_file: String,
    pub include_dirs: Vec<String>,
}

impl Args {
    pub fn parse(argv: &[String]) -> Result<Self, String> {
        if argv.len() < MIN_ARGC {
            return Err(USAGE.to_string());
        }
        Ok(Self {
            input_file: argv[1].clone(),
            output_file: argv[2].clone(),
            metadata_file: argv[3].clone(),
            infos_file: argv[4].clone(),
            dep_file: argv[5].clone(),
            include_dirs: argv[6..].to_vec(),
        })
    }
    pub fn is_info(&self) -> bool {
        self.input_file.ends_with("infos.hh") || self.input_file.ends_with(".bsl.hh")
    }
}

/// Filesystem stand-in.
pub trait FileSystem {
    /// Regular files directly inside `dir` (full paths).
    fn list_dir(&self, dir: &str) -> Vec<String>;
    fn read(&self, path: &str) -> Option<String>;
    fn create_directories(&mut self, path: &str) -> Result<(), String>;
    fn write(&mut self, path: &str, content: &str) -> Result<(), String>;
}

/// In-memory filesystem for tests / embedding.
#[derive(Debug, Default)]
pub struct MemoryFileSystem {
    pub files: std::collections::HashMap<String, String>,
    pub directories: HashSet<String>,
}

impl FileSystem for MemoryFileSystem {
    fn list_dir(&self, dir: &str) -> Vec<String> {
        let prefix = if dir.ends_with('/') { dir.to_string() } else { format!("{dir}/") };
        self.files
            .keys()
            .filter(|p| p.starts_with(&prefix) && !p[prefix.len()..].contains('/'))
            .cloned()
            .collect()
    }
    fn read(&self, path: &str) -> Option<String> {
        self.files.get(path).cloned()
    }
    fn create_directories(&mut self, path: &str) -> Result<(), String> {
        self.directories.insert(path.to_string());
        Ok(())
    }
    fn write(&mut self, path: &str, content: &str) -> Result<(), String> {
        self.files.insert(path.to_string(), content.to_string());
        Ok(())
    }
}

/// Only header / shader files may be included.
pub fn is_includable(filename: &str) -> bool {
    filename.contains(".hh") || filename.contains(".msl") || filename.contains(".glsl")
}

pub fn list_files<F: FileSystem>(fs: &F, dir: &str) -> Vec<String> {
    fs.list_dir(dir).into_iter().filter(|f| is_includable(f)).collect()
}

/// Metadata stand-in: dependencies plus symbol/template collections.
#[derive(Debug, Default, Clone)]
pub struct Metadata {
    pub dependencies: Vec<String>,
    pub symbol_table: Vec<String>,
    pub template_definitions: Vec<String>,
    pub visited_files: Vec<String>,
}

impl Metadata {
    pub fn serialize(&self, function_name: &str) -> String {
        let mut out = format!(
            "static void {function_name}(GPUSource &source, GPUFunctionDictionary *g_functions, GPUPrintFormatMap *g_formats) {{\n"
        );
        for dep in &self.dependencies {
            out.push_str(&format!("  source.add_dependency(\"{dep}\");\n"));
        }
        out.push_str("  UNUSED_VARS(source, g_functions, g_formats);\n}\n");
        out
    }
    pub fn serialize_infos(&self) -> String {
        String::new()
    }
}

/// Processor stand-in (the real one is `SourceProcessor`).
pub trait Processor {
    fn parse_include_and_symbols(&mut self, source: &str, filename: &str, language: Language) -> Metadata;
    fn convert(
        &mut self,
        source: &str,
        filename: &str,
        language: Language,
        external: &Metadata,
    ) -> (String, Metadata, Option<String>);
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Recursively scan included files for external symbols. Exits (Err) when an
/// included file is missing or unreadable, mirroring `exit(1)` upstream.
pub fn scan_external_symbols<F: FileSystem, P: Processor>(
    fs: &F,
    processor: &mut P,
    file_list: &[String],
    visited_files: &mut Vec<String>,
    file_buffer: &str,
    file_name_: &str,
) -> Result<Metadata, String> {
    let language = language_from_filename(file_name_);
    let mut include_data = processor.parse_include_and_symbols(file_buffer, file_name_, language);
    let mut errors = Vec::new();
    for dep in include_data.dependencies.clone() {
        let file = file_list.iter().find(|f| file_name(f) == dep).cloned();
        match file {
            None => errors.push(format!("Error: Included file not found {dep}")),
            Some(file) if !visited_files.contains(&file) => {
                visited_files.push(file.clone());
                match fs.read(&file) {
                    None => errors.push(format!("Error: Could not open file {file}")),
                    Some(buffer) => {
                        let source = scan_external_symbols(
                            fs,
                            processor,
                            file_list,
                            visited_files,
                            &buffer,
                            &file,
                        )?;
                        include_data.symbol_table.extend(source.symbol_table);
                        include_data.template_definitions.extend(source.template_definitions);
                    }
                }
            }
            Some(_) => {}
        }
    }
    if errors.is_empty() {
        Ok(include_data)
    } else {
        Err(errors.join("\n"))
    }
}

/// Escape a path for depfile syntax (spaces get a backslash).
pub fn escape_path(filepath: &str) -> String {
    filepath.replace(' ', "\\ ")
}

pub fn depfile_content(output_file: &str, visited_files: &[String]) -> String {
    let mut out = format!("{output_file} : ");
    for file in visited_files {
        out.push_str(&escape_path(file));
        out.push(' ');
    }
    out.push('\n');
    out
}

/// `metadata_<name>_tmp` with dots replaced by underscores.
pub fn metadata_function_name(filename: &str) -> String {
    format!("metadata_{}_tmp", file_name(filename)).replace('.', "_")
}

fn parent_dir(path: &str) -> &str {
    match path.rfind('/') {
        Some(i) => &path[..i],
        None => "",
    }
}

/// Driver body; returns the process exit code (0 ok, 1 on error).
pub fn run<F: FileSystem, P: Processor>(
    fs: &mut F,
    processor: &mut P,
    argv: &[String],
    stderr: &mut Vec<String>,
) -> i32 {
    let args = match Args::parse(argv) {
        Ok(args) => args,
        Err(usage) => {
            stderr.push(usage);
            return 1;
        }
    };
    let Some(input) = fs.read(&args.input_file) else {
        stderr.push(format!("Error: Could not open input file {}", args.input_file));
        return 1;
    };
    // Create output directories here rather than in the build system
    // (several thousand cmake instances would be significant overhead).
    let parent = parent_dir(&args.output_file);
    if !parent.is_empty() {
        if let Err(e) = fs.create_directories(parent) {
            stderr.push(format!("Unable to create {parent} : {e}"));
            return 1;
        }
    }
    for path in [&args.output_file, &args.metadata_file, &args.infos_file, &args.dep_file] {
        if fs.write(path, "").is_err() {
            stderr.push(format!("Error: Could not open output file {path}"));
            return 1;
        }
    }

    let mut file_list = Vec::new();
    for dir in &args.include_dirs {
        file_list.extend(list_files(fs, dir));
    }

    let language = effective_language(&args.input_file);
    let mut visited_files = vec![args.input_file.clone()];
    let external_symbols = if language == Language::BlenderGlsl {
        match scan_external_symbols(fs, processor, &file_list, &mut visited_files, &input, &args.input_file) {
            Ok(metadata) => metadata,
            Err(e) => {
                stderr.push(e);
                return 1;
            }
        }
    } else {
        Metadata::default()
    };

    let (result, metadata, error) =
        processor.convert(&input, &args.input_file, language, &external_symbols);

    let _ = fs.write(&args.output_file, &result);
    let _ = fs.write(&args.metadata_file, &metadata.serialize(&metadata_function_name(&args.input_file)));
    if args.is_info() {
        let _ = fs.write(&args.infos_file, &metadata.serialize_infos());
    }
    if !metadata.visited_files.is_empty() {
        visited_files = metadata.visited_files.clone();
    }
    let _ = fs.write(&args.dep_file, &depfile_content(&args.output_file, &visited_files));

    if let Some(error) = error {
        stderr.push(error);
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeProcessor;
    impl Processor for FakeProcessor {
        fn parse_include_and_symbols(&mut self, source: &str, _f: &str, _l: Language) -> Metadata {
            let mut metadata = Metadata::default();
            for line in source.lines() {
                if let Some(rest) = line.trim().strip_prefix("#include \"") {
                    if let Some(dep) = rest.strip_suffix('"') {
                        metadata.dependencies.push(dep.to_string());
                    }
                }
            }
            metadata
        }
        fn convert(
            &mut self,
            source: &str,
            _f: &str,
            _l: Language,
            _e: &Metadata,
        ) -> (String, Metadata, Option<String>) {
            (source.to_string(), Metadata::default(), None)
        }
    }

    #[test]
    fn args_and_language() {
        assert!(Args::parse(&["shader_tool".to_string()]).is_err());
        assert_eq!(effective_language("a.glsl"), Language::BlenderGlsl);
        assert_eq!(effective_language("gpu/shaders/a.bsl.hh"), Language::Bsl);
        assert_eq!(effective_language("other/a.bsl.hh"), Language::BlenderGlsl);
        assert_eq!(
            effective_language("eevee/shaders/gpu_shader_material_tex_voronoi.bsl.hh"),
            Language::BlenderGlsl
        );
        assert_eq!(metadata_function_name("x/y.bsl.hh"), "metadata_y_bsl_hh_tmp");
    }

    #[test]
    fn depfile_escapes_spaces() {
        assert_eq!(depfile_content("out file", &["a b.hh".into()]), "out file : a\\ b.hh \n");
    }

    #[test]
    fn run_end_to_end() {
        let mut fs = MemoryFileSystem::default();
        fs.files.insert("in/a.glsl".into(), "#include \"b.hh\"\nint x;".into());
        fs.files.insert("inc/b.hh".into(), "int y;".into());
        fs.files.insert("inc/skip.txt".into(), "no".into());
        let argv: Vec<String> = ["shader_tool", "in/a.glsl", "out/a.out", "out/a.meta", "out/a.info", "out/a.dep", "inc"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let mut stderr = Vec::new();
        assert_eq!(run(&mut fs, &mut FakeProcessor, &argv, &mut stderr), 0, "{stderr:?}");
        assert!(fs.files["out/a.dep"].contains("inc/b.hh"));
        assert!(fs.files.contains_key("out/a.meta"));
    }

    #[test]
    fn missing_include_fails() {
        let mut fs = MemoryFileSystem::default();
        fs.files.insert("a.glsl".into(), "#include \"nope.hh\"".into());
        let argv: Vec<String> = ["shader_tool", "a.glsl", "o", "m", "i", "d"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let mut stderr = Vec::new();
        assert_eq!(run(&mut fs, &mut FakeProcessor, &argv, &mut stderr), 1);
        assert!(stderr.iter().any(|e| e.contains("Included file not found")));
    }
}
