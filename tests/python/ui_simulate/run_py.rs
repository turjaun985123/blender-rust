//! Outer runner: argument parsing, test discovery, per-test Blender command,
//! environment and result reporting as pure logic.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/run.py";
pub const ORIGINAL_LINES: u32 = 204;
pub const STATUS: &str = "written-partial: subprocess/parallel execution replaced by command construction and result aggregation";
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Args { pub blender: String, pub tests: Vec<String>, pub jobs: i64,
    pub keep_open: bool, pub list_tests: bool,
    pub step_command_pre: Option<String>, pub step_command_post: Option<String> }
pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut a = Args{blender:String::new(),tests:vec![],jobs:1,keep_open:false,
        list_tests:false,step_command_pre:None,step_command_post:None};
    let mut i = 0;
    while i < argv.len() {
        let (flag, inline) = match argv[i].split_once('=') {
            Some((f,v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (argv[i].clone(), None),
        };
        let mut value = |i: &mut usize| -> Result<String,String> {
            if let Some(v) = &inline { return Ok(v.clone()); }
            *i += 1; argv.get(*i).cloned().ok_or_else(|| format!("{flag} needs a value"))
        };
        match flag.as_str() {
            "--blender" => a.blender = value(&mut i)?,
            "--tests" => { a.tests.push(value(&mut i)?);
                while i+1 < argv.len() && !argv[i+1].starts_with("--") { i+=1; a.tests.push(argv[i].clone()); } }
            "--jobs"|"-j" => a.jobs = value(&mut i)?.parse().map_err(|_| "jobs must be int")?,
            "--keep-open" => a.keep_open = true,
            "--list-tests" => a.list_tests = true,
            "--step-command-pre" => a.step_command_pre = Some(value(&mut i)?),
            "--step-command-post" => a.step_command_post = Some(value(&mut i)?),
            other => return Err(format!("unknown argument {other}")),
        }
        i += 1;
    }
    if a.blender.is_empty() { return Err("--blender required".into()); }
    if a.tests.is_empty() { return Err("--tests required".into()); }
    Ok(a)
}
/// Test ids from module name -> public function names, sorted like upstream.
pub fn all_test_ids(modules: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    let mut ids = Vec::new();
    for (file, fns) in modules {
        if file.starts_with("test_") && file.ends_with(".py") {
            let stem = file.trim_end_matches(".py");
            let mut sorted = fns.clone(); sorted.sort();
            for f in sorted { if !f.starts_with('_') { ids.push(format!("{stem}.{f}")); } }
        }
    }
    ids
}
pub fn select_tests(requested: &[String], available: &[String]) -> Result<Vec<String>, String> {
    if requested.first().map(|s| s.as_str()) == Some("*") { return Ok(available.to_vec()); }
    for t in requested {
        if !available.contains(t) { return Err(format!("{t} not found in {available:?}")); }
    }
    Ok(requested.to_vec())
}
pub fn shlex_split(s: &str) -> Vec<String> {
    let mut out=Vec::new(); let mut cur=String::new(); let mut quote: Option<char>=None;
    for c in s.chars() {
        match quote {
            Some(q) if c==q => quote=None,
            Some(_) => cur.push(c),
            None if c=='\'' || c=='"' => quote=Some(c),
            None if c.is_whitespace() => { if !cur.is_empty() { out.push(std::mem::take(&mut cur)); } }
            None => cur.push(c),
        }
    }
    if !cur.is_empty() { out.push(cur); } out
}
pub fn test_command(args: &Args, directory: &str, test_id: &str) -> Vec<String> {
    let mut cmd = shlex_split(&args.blender);
    cmd.extend(["--enable-event-simulate","--factory-startup","--python"].iter().map(|s|s.to_string()));
    cmd.push(format!("{directory}/run_blender_setup.py"));
    cmd.push("--".into()); cmd.push("--tests".into()); cmd.push(test_id.into());
    if args.keep_open { cmd.push("--keep-open".into()); }
    if let Some(c) = &args.step_command_pre { cmd.push("--step-command-pre".into()); cmd.push(c.clone()); }
    if let Some(c) = &args.step_command_post { cmd.push("--step-command-post".into()); cmd.push(c.clone()); }
    cmd
}
pub fn child_env(base: &BTreeMap<String,String>, empty_user_dir: &str) -> BTreeMap<String,String> {
    let mut env = base.clone();
    env.insert("LSAN_OPTIONS".into(), "exitcode=0".into());
    env.insert("DBUS_SESSION_BUS_ADDRESS".into(), "/dev/null".into());
    env.insert("BLENDER_USER_RESOURCES".into(), empty_user_dir.into());
    env
}
pub fn report(results: &[(String,bool)]) -> Vec<String> {
    let failed = results.iter().filter(|(_,ok)| !ok).count();
    let mut lines = vec![format!("{} tests, {} failed", results.len(), failed)];
    for (id, ok) in results { lines.push(format!("{} {}", if *ok {"OK:  "} else {"FAIL:"}, id)); }
    lines
}
#[cfg(test)]
mod tests {
    use super::*;
    fn argv(v: &[&str]) -> Vec<String> { v.iter().map(|s|s.to_string()).collect() }
    #[test] fn parse_full() {
        let a = parse_args(&argv(&["--blender=blender.bin","--tests","test_undo.text_editor_simple",
            "--jobs","4","--keep-open","--step-command-pre=gvim +{line} {file}"])).unwrap();
        assert_eq!(a.jobs, 4); assert!(a.keep_open);
        assert_eq!(a.tests, vec!["test_undo.text_editor_simple"]);
        assert!(parse_args(&argv(&["--tests","*"])).is_err());
        assert!(parse_args(&argv(&["--blender=b"])).is_err());
    }
    #[test] fn discovery_and_selection() {
        let mods = BTreeMap::from([
            ("test_undo.py".into(), vec!["text_editor_simple".into(),"_helper".into()]),
            ("run.py".into(), vec!["main".into()]),
            ("test_render.py".into(), vec!["interactive".into()])]);
        let ids = all_test_ids(&mods);
        assert_eq!(ids, vec!["test_render.interactive","test_undo.text_editor_simple"]);
        assert_eq!(select_tests(&argv(&["*"]), &ids).unwrap(), ids);
        assert!(select_tests(&argv(&["test_nope.x"]), &ids).is_err());
    }
    #[test] fn command_env_report() {
        let a = parse_args(&argv(&["--blender","blender --debug","--tests","*","--keep-open"])).unwrap();
        let cmd = test_command(&a, "/ui", "test_undo.text_editor_simple");
        assert_eq!(&cmd[..2], &["blender","--debug"]);
        assert!(cmd.iter().any(|c| c=="--enable-event-simulate"));
        assert!(cmd.iter().any(|c| c.ends_with("run_blender_setup.py")));
        assert_eq!(cmd.last().unwrap(), "--keep-open");
        let env = child_env(&BTreeMap::new(), "/tmp/empty");
        assert_eq!(env["DBUS_SESSION_BUS_ADDRESS"], "/dev/null");
        assert_eq!(env["BLENDER_USER_RESOURCES"], "/tmp/empty");
        assert_eq!(report(&[("a".into(),true),("b".into(),false)]),
            vec!["2 tests, 1 failed","OK:   a","FAIL: b"]);
    }
}
