//! register_cli_command example: sysinfo command dumping bpy.app attributes.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.utils.register_cli_command.0.py";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written-partial: bpy CLI command registration and bpy.app values (filter/format logic written)";
pub const COMMAND_NAME: &str = "sysinfo"; pub const HELP_TEXT: &str = "Print system information & exit!";
pub const WIDTH: usize = 80; pub const INDENT: usize = 2;
pub const SKIPPED_ATTRS: &[&str] = &["handlers", "build_cflags", "build_cxxflags"];
#[derive(Clone, Debug, PartialEq)] pub enum AppValue { Text(String), Bytes(Vec<u8>),
    Tuple(Vec<(String, String)>), Other(String) }
/// Which bpy.app attributes are printed: not private, not skipped, and
/// either build_* or tuple-valued. Bytes decode as UTF-8 ignoring errors;
/// tuples become a dict of their public non-callable members (pre-formatted
/// here as name/value pairs).
pub fn format_sysinfo(version_string: &str, platform: &str, machine: &str,
        cpu_count: Option<usize>, attrs: &[(&str, AppValue)]) -> String {
    let mut out = format!("Blender {}\nRunning on: {}-{}\nProcessors: {:?}\n\n",
        version_string, platform, machine, cpu_count);
    for (attr, value) in attrs {
        if attr.starts_with('_') || SKIPPED_ATTRS.contains(attr) { continue; }
        let is_tuple = matches!(value, AppValue::Tuple(_));
        if !attr.starts_with("build_") && !is_tuple { continue; }
        let text = match value { AppValue::Text(s) => s.clone(),
            AppValue::Bytes(b) => String::from_utf8_lossy(b).into_owned(),
            AppValue::Tuple(members) => { let inner: Vec<String> = members.iter()
                    .filter(|(k, _)| !k.starts_with('_') && !k.starts_with("n_"))
                    .map(|(k, v)| format!("{:?}: {}", k, v)).collect();
                format!("{{{}}}", inner.join(", ")) }
            AppValue::Other(s) => s.clone() };
        let indented: Vec<String> = text.lines().map(|l| format!("{}{}", " ".repeat(INDENT), l)).collect();
        out.push_str(&format!("{}:\n{}\n\n", attr, indented.join("\n"))); }
    out }
pub fn sysinfo_command(argv: &[&str]) -> (i64, Option<&'static str>) {
    if argv.first() == Some(&"--help") { (0, Some(HELP_TEXT)) } else { (0, None) } }
pub fn register() -> Vec<&'static str> { vec!["register_cli_command(sysinfo, sysinfo_command)"] }
pub fn unregister() -> Vec<&'static str> { vec!["unregister_cli_command(cmd) for cmd in cli_commands",
    "cli_commands.clear()"] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn filtering() { let attrs = vec![("_private", AppValue::Text("x".into())),
            ("handlers", AppValue::Text("x".into())), ("build_hash", AppValue::Bytes(b"abc".to_vec())),
            ("version", AppValue::Tuple(vec![("major".into(), "4".into()), ("n_x".into(), "1".into())])),
            ("other", AppValue::Text("skip".into()))];
        let text = format_sysinfo("4.4.0", "Linux", "x86_64", Some(8), &attrs);
        assert!(text.contains("build_hash:\n  abc")); assert!(text.contains("\"major\": 4"));
        assert!(!text.contains("skip")); assert_eq!(sysinfo_command(&["--help"]).1, Some(HELP_TEXT)); } }
