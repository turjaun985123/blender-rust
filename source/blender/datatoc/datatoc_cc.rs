//! Rust port of upstream Blender file `source/blender/datatoc/datatoc.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/datatoc/datatoc.cc";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written";


use std::path::Path;

pub const USAGE: &str = "Usage: datatoc <data_file_from> <data_file_to> [<symbol_name_override>]";

/// arg_basename: after the last '/' or '\\', whichever is later.
pub fn arg_basename(s: &str) -> &str {
    let cut = s.rfind(['/', '\\']).map(|i| i + 1).unwrap_or(0);
    &s[cut..]
}

/// Symbol name: override or basename; leading '.' dropped, remaining '.' -> '_'.
pub fn symbol_name(input: &str, override_name: Option<&str>) -> String {
    let base = override_name.unwrap_or_else(|| arg_basename(input));
    let base = base.strip_prefix('.').unwrap_or(base);
    base.replace('.', "_")
}

/// Render the generated C source exactly as upstream (32 bytes per line,
/// `%3d,` per byte, trailing NUL not counted in the size).
pub fn render_c(name: &str, data: &[u8]) -> String {
    let mut out = String::new();
    out += &format!("/* DataToC output of file <{name}> */\n\n");
    out += &format!("extern const int datatoc_{name}_size;\n");
    out += &format!("extern const char datatoc_{name}[];\n\n");
    out += &format!("const int datatoc_{name}_size = {};\n", data.len());
    out += &format!("const char datatoc_{name}[] = {{\n");
    let size = data.len();
    for (i, b) in data.iter().enumerate() {
        // Upstream counts down with post-decrement: newline when the
        // decremented remaining count % 32 == 31 (32 bytes per line).
        let remaining_after_decrement = size - i - 1;
        if remaining_after_decrement % 32 == 31 { out.push('\n'); }
        out += &format!("{:3},", *b as i8);
    }
    out += "0\n};\n\n";
    out
}

#[derive(Debug, PartialEq, Eq)]
pub enum DatatocError { Usage, OpenInput(String), CreateDirs(String), OpenOutput(String) }
impl DatatocError {
    pub fn message(&self) -> String {
        match self {
            Self::Usage => USAGE.into(),
            Self::OpenInput(p) => format!("Unable to open input <{p}>"),
            Self::CreateDirs(m) => m.clone(),
            Self::OpenOutput(p) => format!("Unable to open output <{p}>"),
        }
    }
    pub fn exit_code(&self) -> i32 { 1 }
}

/// main(): argc must be 3 or 4 (program + 2 or 3 args).
pub fn run(args: &[String]) -> Result<(), DatatocError> {
    if args.len() < 3 || args.len() > 4 { return Err(DatatocError::Usage); }
    let (input, output) = (&args[1], &args[2]);
    let data = std::fs::read(input)
        .map_err(|_| DatatocError::OpenInput(input.clone()))?;
    let name = symbol_name(input, args.get(3).map(|s| s.as_str()));
    // Create parent dirs here; doing it in CMake spawned thousands of instances.
    if let Some(parent) = Path::new(output).parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| DatatocError::CreateDirs(
                format!("Unable to create {} : {e}", parent.display())))?;
        }
    }
    std::fs::write(output, render_c(&name, &data))
        .map_err(|_| DatatocError::OpenOutput(output.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn names() {
        assert_eq!(arg_basename("a/b\\c.txt"), "c.txt");
        assert_eq!(arg_basename("plain"), "plain");
        assert_eq!(symbol_name("x/.hidden.dat", None), "hidden_dat");
        assert_eq!(symbol_name("x/y.dat", Some("my.sym")), "my_sym");
    }
    #[test] fn render() {
        let c = render_c("a", &[65, 200]);
        assert!(c.contains("const int datatoc_a_size = 2;"));
        assert!(c.contains(" 65, -56,0\n};"));
        assert_eq!(run(&["datatoc".into()]), Err(DatatocError::Usage));
    }
}
