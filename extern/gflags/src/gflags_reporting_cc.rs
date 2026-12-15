//! gflags help reporting: usage text, module filtering, XML help.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/gflags/src/gflags_reporting.cc";
pub const ORIGINAL_LINES: u32 = 442;
pub const STATUS: &str = "written-partial: XML help schema details and package/module inference from filenames simplified";

#[derive(Clone, Debug, PartialEq)]
pub struct FlagInfo {
    pub name: String, pub flag_type: String, pub description: String,
    pub default_value: String, pub current_value: String, pub filename: String,
}
#[derive(Clone, Debug, Default)]
pub struct HelpFlags {
    pub help: bool, pub helpfull: bool, pub helpshort: bool,
    pub helpon: String, pub helpmatch: String, pub helppackage: bool,
    pub helpxml: bool, pub version: bool,
}
impl HelpFlags {
    pub fn any(&self) -> bool {
        self.help || self.helpfull || self.helpshort || !self.helpon.is_empty()
            || !self.helpmatch.is_empty() || self.helppackage || self.helpxml || self.version
    }
}
pub fn describe_flag(f: &FlagInfo) -> String {
    format!("    -{} ({}); default: {};\n      type: {}", f.name, f.description, f.default_value, f.flag_type)
}
fn module_of(filename: &str) -> &str {
    filename.rsplit('/').next().unwrap_or(filename)
}
fn package_of(filename: &str) -> &str {
    match filename.rfind('/') { Some(i) => &filename[..i], None => "" }
}
/// Flags shown for the requested help mode. `main_file` is argv0's module.
pub fn select_flags<'a>(flags: &'a [FlagInfo], help: &HelpFlags, main_file: &str) -> Vec<&'a FlagInfo> {
    if help.help || help.helpfull || help.helpxml { return flags.iter().collect(); }
    if help.helpshort {
        return flags.iter().filter(|f| module_of(&f.filename) == module_of(main_file)).collect();
    }
    if !help.helpon.is_empty() {
        let mods: Vec<&str> = help.helpon.split(',').map(str::trim).collect();
        return flags.iter().filter(|f| mods.contains(&module_of(&f.filename))).collect();
    }
    if !help.helpmatch.is_empty() {
        return flags.iter().filter(|f| f.filename.contains(&help.helpmatch)).collect();
    }
    if help.helppackage {
        let pkg = package_of(main_file);
        return flags.iter().filter(|f| package_of(&f.filename) == pkg).collect();
    }
    Vec::new()
}
pub fn show_usage(argv0: &str, usage: &str, flags: &[FlagInfo], restrict: Option<&str>) -> String {
    let mut out = String::new();
    if !usage.is_empty() { out.push_str(usage); out.push('\n'); }
    out.push_str(&format!("{argv0}: flag definitions:\n"));
    let mut current_file = "";
    for f in flags {
        if let Some(r) = restrict { if !f.filename.contains(r) { continue; } }
        if f.filename != current_file {
            current_file = &f.filename;
            out.push_str(&format!("\n  Flags from {}:\n", f.filename));
        }
        out.push_str(&describe_flag(f));
        out.push('\n');
    }
    out
}
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
     .replace('"', "&quot;").replace('\'', "&apos;")
}
pub fn help_xml(program: &str, usage: &str, flags: &[FlagInfo]) -> String {
    let mut out = String::from("<?xml version=\"1.0\"?>\n<AllFlags>\n");
    out.push_str(&format!("  <program>{}</program>\n", xml_escape(program)));
    out.push_str(&format!("  <usage>{}</usage>\n", xml_escape(usage)));
    for f in flags {
        out.push_str("  <flag>\n");
        for (tag, val) in [("file", &f.filename), ("name", &f.name), ("meaning", &f.description),
                           ("default", &f.default_value), ("current", &f.current_value), ("type", &f.flag_type)] {
            out.push_str(&format!("    <{tag}>{}</{tag}>\n", xml_escape(val)));
        }
        out.push_str("  </flag>\n");
    }
    out.push_str("</AllFlags>\n");
    out
}
/// HandleCommandLineHelpFlags: text to print and whether to exit after.
pub fn handle_help_flags(help: &HelpFlags, argv0: &str, usage: &str, version: &str,
                         flags: &[FlagInfo], main_file: &str) -> Option<String> {
    if help.version { return Some(format!("{argv0} version {version}\n")); }
    if !help.any() { return None; }
    let selected: Vec<FlagInfo> = select_flags(flags, help, main_file).into_iter().cloned().collect();
    if help.helpxml { return Some(help_xml(argv0, usage, &selected)); }
    Some(show_usage(argv0, usage, &selected, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn flags() -> Vec<FlagInfo> {
        vec![
            FlagInfo { name: "a".into(), flag_type: "bool".into(), description: "A <x>".into(),
                       default_value: "false".into(), current_value: "true".into(), filename: "src/main.cc".into() },
            FlagInfo { name: "b".into(), flag_type: "int32".into(), description: "B".into(),
                       default_value: "1".into(), current_value: "1".into(), filename: "lib/util.cc".into() },
        ]
    }
    #[test]
    fn short_and_match() {
        let h = HelpFlags { helpshort: true, ..Default::default() };
        assert_eq!(select_flags(&flags(), &h, "src/main.cc").len(), 1);
        let h = HelpFlags { helpmatch: "lib".into(), ..Default::default() };
        assert_eq!(select_flags(&flags(), &h, "src/main.cc")[0].name, "b");
    }
    #[test]
    fn xml_escapes() {
        let x = help_xml("p", "u", &flags());
        assert!(x.contains("A &lt;x&gt;"));
        assert!(x.contains("<name>b</name>"));
    }
}
