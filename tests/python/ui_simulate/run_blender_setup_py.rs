//! In-Blender setup: argument parsing, GPU blocklist, exit policy, dispatch plan.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/run_blender_setup.py";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written-partial: bpy/gpu/easy_keys execution replaced by dispatch plan and exit-policy logic";

#[derive(Clone, Debug, PartialEq)]
pub struct Args { pub keep_open: bool, pub step_command_pre: Option<String>,
    pub step_command_post: Option<String>, pub tests: Vec<String> }
pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    // Arguments after the "--" separator, as Blender passes them.
    let start = argv.iter().position(|a| a=="--").map(|p| p+1).unwrap_or(0);
    let argv = &argv[start..];
    let mut a = Args{keep_open:false,step_command_pre:None,step_command_post:None,tests:vec![]};
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--keep-open" => a.keep_open = true,
            "--step-command-pre" => { i+=1; a.step_command_pre = argv.get(i).cloned(); }
            "--step-command-post" => { i+=1; a.step_command_post = argv.get(i).cloned(); }
            "--tests" => { while i+1 < argv.len() && !argv[i+1].starts_with("--") {
                i+=1; a.tests.push(argv[i].clone()); } }
            other => return Err(format!("unknown argument {other}")),
        }
        i += 1;
    }
    if a.tests.is_empty() { return Err("--tests required".into()); }
    Ok(a)
}
/// Windows AMD blocklist entries, unless either ignore env var is set.
pub fn blocklist(platform: &str, gpu_device: &str, gpu_backend: &str,
                 ignore_blocklist: bool, ignore_vendor: bool) -> Vec<&'static str> {
    let mut list = Vec::new();
    if !ignore_blocklist && !ignore_vendor && platform=="win32" && gpu_device=="AMD" {
        if gpu_backend=="VULKAN" { list.push("test_render"); }
        list.push("test_render.interactive_rendering_cycles");
    }
    list
}
pub fn is_blocked(test_id: &str, list: &[&str]) -> bool {
    let module = test_id.split('.').next().unwrap_or("");
    list.contains(&module) || list.contains(&test_id)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ExitAction { ExitOne, QuitBlender, StayOpenDisableSimulate }
/// Shared on_error/on_exit policy: a test that disabled event simulation
/// forces keep-open; otherwise quit (exit 1 on error / failed quit).
pub fn on_error(use_event_simulate: bool, keep_open: bool) -> ExitAction {
    if !use_event_simulate || keep_open { ExitAction::StayOpenDisableSimulate } else { ExitAction::ExitOne }
}
pub fn on_exit(use_event_simulate: bool, keep_open: bool) -> ExitAction {
    if !use_event_simulate || keep_open { ExitAction::StayOpenDisableSimulate } else { ExitAction::QuitBlender }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DispatchStep { pub module: String, pub function: String,
    pub reload_homefile_first: bool, pub blocked: bool }
pub fn dispatch_plan(tests: &[String], list: &[&str]) -> Vec<DispatchStep> {
    tests.iter().enumerate().map(|(i, id)| {
        let (module, function) = id.split_once('.').unwrap_or((id.as_str(), ""));
        DispatchStep{module:module.into(), function:function.into(),
            reload_homefile_first: i>0, blocked: is_blocked(id, list)}
    }).collect()
}
pub const SETUP_EFFECTS: &[&str] = &[
    "sys.path.insert(0, directory)",
    "preferences.view.show_developer_ui = True",
    "easy_keys.setup_default_preferences(preferences)",
];
#[cfg(test)]
mod tests {
    use super::*;
    fn argv(v: &[&str]) -> Vec<String> { v.iter().map(|s|s.to_string()).collect() }
    #[test] fn parse_after_separator() {
        let a = parse_args(&argv(&["--factory-startup","--","--tests","test_undo.x","--keep-open"])).unwrap();
        assert_eq!(a.tests, vec!["test_undo.x"]); assert!(a.keep_open);
        assert!(parse_args(&argv(&["--","--keep-open"])).is_err());
    }
    #[test] fn amd_windows_blocklist() {
        assert_eq!(blocklist("win32","AMD","VULKAN",false,false),
            vec!["test_render","test_render.interactive_rendering_cycles"]);
        assert_eq!(blocklist("win32","AMD","OPENGL",false,false),
            vec!["test_render.interactive_rendering_cycles"]);
        assert!(blocklist("linux","AMD","VULKAN",false,false).is_empty());
        assert!(blocklist("win32","AMD","VULKAN",true,false).is_empty());
        assert!(blocklist("win32","AMD","VULKAN",false,true).is_empty());
        assert!(is_blocked("test_render.anything", &["test_render"]));
    }
    #[test] fn exit_policy_and_plan() {
        assert_eq!(on_error(true,false), ExitAction::ExitOne);
        assert_eq!(on_error(false,false), ExitAction::StayOpenDisableSimulate);
        assert_eq!(on_exit(true,false), ExitAction::QuitBlender);
        assert_eq!(on_exit(true,true), ExitAction::StayOpenDisableSimulate);
        let plan = dispatch_plan(&argv(&["test_a.one","test_b.two"]), &[]);
        assert!(!plan[0].reload_homefile_first); assert!(plan[1].reload_homefile_first);
        assert_eq!((plan[1].module.as_str(), plan[1].function.as_str()), ("test_b","two"));
    }
}
