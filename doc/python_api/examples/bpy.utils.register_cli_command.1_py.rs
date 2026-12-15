//! register_cli_command example: keyconfig_export with argparse options.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.utils.register_cli_command.1.py";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: bpy CLI command registration, keyconfig_init and export operator (arg parsing written)";
pub const COMMAND_NAME: &str = "keyconfig_export";
pub const DESCRIPTION: &str = "Write key-configuration to a file.";
#[derive(Clone, Debug, Default, PartialEq)] pub struct Args { pub output: Option<String>, pub all: bool }
pub fn prog_name(argv0: &str) -> String {
    format!("{} --command keyconfig_export", argv0.rsplit('/').next().unwrap_or(argv0)) }
/// argparse spec: -o/--output required, -a/--all store_true.
pub fn parse_args(argv: &[&str]) -> Result<Args, String> { let mut args = Args::default();
    let mut i = 0; while i < argv.len() { match argv[i] {
        "-o" | "--output" => { i += 1; args.output = Some(argv.get(i)
            .ok_or("argument -o/--output: expected one argument")?.to_string()); }
        "-a" | "--all" => args.all = true,
        other if other.starts_with("--output=") => args.output = Some(other[9..].to_string()),
        other => return Err(format!("unrecognized arguments: {}", other)), } i += 1; }
    if args.output.is_none() { return Err("the following arguments are required: -o/--output".into()); }
    Ok(args) }
/// keyconfig_export(): init keyconfig, run the export operator, return 0.
pub fn keyconfig_export(argv: &[&str]) -> Result<(i64, Vec<String>), String> {
    let args = parse_args(argv)?;
    Ok((0, vec!["keyconfig_init()".into(),
        format!("ops.preferences.keyconfig_export(filepath={:?}, all={})",
            args.output.unwrap(), if args.all { "True" } else { "False" })])) }
pub fn register() -> Vec<&'static str> { vec!["register_cli_command(keyconfig_export, keyconfig_export)"] }
pub fn unregister() -> Vec<&'static str> { vec!["unregister_cli_command(cmd) for cmd in cli_commands",
    "cli_commands.clear()"] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn args() { assert_eq!(parse_args(&["-o", "k.py", "-a"]).unwrap(),
            Args { output: Some("k.py".into()), all: true });
        assert!(parse_args(&[]).is_err()); assert_eq!(keyconfig_export(&["--output=k.py"]).unwrap().0, 0); } }
