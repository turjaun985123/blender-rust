//! Operator-run isolation: repeatedly comment out `run_op(...)` lines
//! while the command keeps producing the expected exit code.

pub const ORIGINAL_PATH: &str = "tests/utils/bl_run_operators_isolate.py";
pub const ORIGINAL_LINES: u32 = 224;
pub const STATUS: &str = "written";

pub const RUN_OP_PREFIX: &str = "run_op(";
pub const CTX_PREFIX: &str = "ctx_";

pub fn trim_to_last_session(lines: &[String]) -> Vec<String> {
    let ctx_indices: Vec<usize> = lines.iter().enumerate()
        .filter(|(_, line)| line.starts_with(CTX_PREFIX)).map(|(i, _)| i).collect();
    if ctx_indices.len() < 2 { return lines.to_vec(); }
    let mut out: Vec<String> = lines[..ctx_indices[0]].to_vec();
    out.extend_from_slice(&lines[*ctx_indices.last().unwrap()..]);
    out
}

pub fn shlex_split(command: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in command.chars() {
        if escaped { current.push(ch); escaped = false; continue; }
        match quote {
            Some(q) => {
                if ch == q { quote = None; } else { current.push(ch); }
            }
            None => match ch {
                '\'' | '"' => quote = Some(ch),
                '\\' => escaped = true,
                c if c.is_whitespace() => {
                    if !current.is_empty() { out.push(std::mem::take(&mut current)); }
                }
                c => current.push(c),
            },
        }
    }
    if !current.is_empty() { out.push(current); }
    out
}

pub fn run_command(command: &str, verbose: bool) -> i32 {
    let parts = shlex_split(command);
    if parts.is_empty() { return 1; }
    match std::process::Command::new(&parts[0]).args(&parts[1..]).output() {
        Ok(output) => {
            if verbose {
                print!("{}", String::from_utf8_lossy(&output.stdout));
                eprint!("{}", String::from_utf8_lossy(&output.stderr));
            }
            match output.status.code() {
                Some(code) => code,
                None => {
                    // Signal-killed: normalize like a shell (128 + signal).
                    #[cfg(unix)]
                    {
                        use std::os::unix::process::ExitStatusExt;
                        128 + output.status.signal().unwrap_or(0)
                    }
                    #[cfg(not(unix))]
                    { 1 }
                }
            }
        }
        Err(_) => 1,
    }
}

pub fn is_run_op_line(line: &str) -> bool { line.starts_with(RUN_OP_PREFIX) }
pub fn comment_line(line: &str) -> String { format!("# {}", line) }

#[derive(Clone, Debug, PartialEq)]
pub struct Args {
    pub command: String,
    pub script: String,
    pub exit_code: i32,
    pub all_sessions: bool,
    pub keep_comments: bool,
    pub verbose: bool,
}
impl Default for Args {
    fn default() -> Self {
        Self { command: String::new(), script: String::new(), exit_code: 0,
            all_sessions: false, keep_comments: false, verbose: false }
    }
}
pub fn argparse_create(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--command" => { i += 1; args.command = argv.get(i).cloned().ok_or("missing --command value")?; }
            "--script" => { i += 1; args.script = argv.get(i).cloned().ok_or("missing --script value")?; }
            "--exit-code" => { i += 1; args.exit_code = argv.get(i).and_then(|v| v.parse().ok()).ok_or("invalid --exit-code")?; }
            "--all-sessions" => args.all_sessions = true,
            "--keep-comments" => args.keep_comments = true,
            "--verbose" => args.verbose = true,
            other => return Err(format!("unknown argument {}", other)),
        }
        i += 1;
    }
    if args.command.is_empty() { return Err("--command is required".into()); }
    if args.script.is_empty() { return Err("--script is required".into()); }
    Ok(args)
}

/// Core isolation loop over an in-memory script. `run` receives the
/// current script text and returns the command exit code. Lines that can
/// be commented out without changing the exit code stay commented.
pub fn isolate<F: FnMut(&str) -> i32>(
    lines: &[String], expected_exit_code: i32, keep_comments: bool, run: &mut F,
) -> Result<Vec<String>, String> {
    let baseline = run(&lines.join(""));
    if baseline != expected_exit_code {
        return Err(format!("Baseline exit-code was {}, expected {}, aborting.", baseline, expected_exit_code));
    }
    let mut current: Vec<String> = lines.to_vec();
    let mut commented: Vec<bool> = vec![false; lines.len()];
    loop {
        let candidates: Vec<usize> = current.iter().enumerate()
            .filter(|(i, l)| !commented[*i] && is_run_op_line(l))
            .map(|(i, _)| i).collect();
        if candidates.is_empty() { break; }
        let mut progress = false;
        for index in candidates {
            let original = current[index].clone();
            current[index] = comment_line(&original);
            if run(&current.join("")) == expected_exit_code {
                commented[index] = true;
                progress = true;
            } else {
                current[index] = original;
            }
        }
        if !progress { break; }
    }
    if !keep_comments {
        current = current.into_iter().enumerate()
            .filter(|(i, _)| !commented[*i]).map(|(_, l)| l).collect();
    }
    Ok(current)
}

pub fn main_with<F: FnMut(&str) -> i32>(args: &Args, run: &mut F) -> i32 {
    let backup = format!("{}.backup", args.script);
    let Ok(text) = std::fs::read_to_string(&args.script) else { return 1 };
    if std::path::Path::new(&backup).exists() {
        println!("Backup {} already exists, keeping it.", backup);
    } else if std::fs::write(&backup, &text).is_ok() {
        println!("Backed up original script to {}.", backup);
    }
    let mut lines: Vec<String> = text.lines().map(|l| format!("{}\n", l)).collect();
    if !args.all_sessions {
        let trimmed = trim_to_last_session(&lines);
        if trimmed.len() != lines.len() {
            println!("Trimmed to the last session ({} lines).", trimmed.len());
            lines = trimmed;
        }
    }
    let total = lines.iter().filter(|l| is_run_op_line(l)).count();
    println!("Found {} run_op(...) lines to isolate.", total);
    match isolate(&lines, args.exit_code, args.keep_comments, run) {
        Ok(result) => {
            let remaining = result.iter().filter(|l| is_run_op_line(l)).count();
            println!("Done: commented {} of {} run_op(...) lines.", total - remaining, total);
            if std::fs::write(&args.script, result.join("")).is_err() { return 1; }
            0
        }
        Err(message) => { println!("{}", message); 1 }
    }
}

pub fn main(argv: &[String]) -> i32 {
    let args = match argparse_create(argv) { Ok(a) => a, Err(e) => { eprintln!("{}", e); return 2; } };
    let command = args.command.clone();
    let verbose = args.verbose;
    main_with(&args, &mut |_script| run_command(&command, verbose))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn run_op_detection_and_commenting() {
        assert!(is_run_op_line("run_op(context, bpy.ops.mesh.primitive_cube_add)"));
        assert!(!is_run_op_line("# run_op(context)"));
        assert_eq!(comment_line("run_op(x)\n"), "# run_op(x)\n");
    }
    #[test]
    fn isolate_keeps_only_needed_lines() {
        let lines: Vec<String> = [
            "ctx_nop()\n", "run_op(a)\n", "run_op(b)\n", "run_op(c)\n",
        ].iter().map(|s| s.to_string()).collect();
        // Exit code 1 only while run_op(b) is active.
        let result = isolate(&lines, 1, false, &mut |script: &str| {
            if script.lines().any(|l| l == "run_op(b)") { 1 } else { 0 }
        }).expect("baseline matches");
        assert_eq!(result, vec!["ctx_nop()\n".to_string(), "run_op(b)\n".to_string()]);
    }
    #[test]
    fn shlex_splits_quoted_command() {
        assert_eq!(shlex_split("blender --python 'my script.py'"),
            vec!["blender".to_string(), "--python".to_string(), "my script.py".to_string()]);
    }
}
