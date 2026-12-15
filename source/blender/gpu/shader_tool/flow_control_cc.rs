// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/flow_control.cc`.
// Self-contained; not module-wired. Written, not run (write-only program).
// Loop unrolling (`[[unroll]]`, `[[unroll_n(n)]]`) and static branches
// (`if constexpr` / `[[static_branch]]` -> preprocessor conditionals).
// Token/scope parser is a text stand-in here.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/flow_control.cc";
pub const ORIGINAL_LINES: u32 = 352;
pub const STATUS: &str = "written-partial: token-pattern parser (text stand-in)";

#[derive(Clone, Debug, Default)]
pub struct SourceProcessor {
    pub errors: Vec<String>,
}
impl SourceProcessor {
    pub fn report_error(&mut self, message: &str) {
        self.errors.push(message.to_string());
    }

    pub fn lower_loop_unroll(&mut self, source: &str) -> String {
        let mut current = source.to_string();
        // Iterate: nested loops are processed in later passes.
        loop {
            let (next, changed) = self.unroll_pass(&current);
            current = next;
            if !changed { break; }
        }
        if current.contains("unroll") && current.contains("[[") {
            // Remaining unroll attributes have an incompatible format.
            if find_unroll_attr(&current).is_some() {
                self.report_error("Incompatible loop format for [[unroll]].");
            }
        }
        current
    }

    fn unroll_pass(&mut self, source: &str) -> (String, bool) {
        let Some(loop_) = find_unroll_loop(source) else {
            return (source.to_string(), false);
        };
        let args = parse_for_args(&loop_.args);
        let (init, cond, iter) = match args {
            Ok(a) => a,
            Err(msg) => {
                self.report_error(&msg);
                return (source.to_string(), false);
            }
        };
        // Body checks: no continue; break only inside a switch.
        if contains_word(&loop_.body, "continue") {
            self.report_error("Unrolled loop cannot contain \"continue\" statement.");
            return (source.to_string(), false);
        }
        if contains_word(&loop_.body, "break")
            && !contains_word(&loop_.body, "switch") {
            self.report_error("Unrolled loop cannot contain \"break\" statement.");
            return (source.to_string(), false);
        }

        let (iter_count, iter_init, iter_incr, trivial) = match loop_.count {
            Some(n) => (n, 0, 0, false),
            None => match analyze_trivial_loop(&init, &cond, &iter) {
                Ok(v) => (v.0, v.1, v.2, true),
                Err(msg) => {
                    self.report_error(&msg);
                    return (source.to_string(), false);
                }
            },
        };

        let mut replacement = String::from("{\n");
        if !trivial && !init.trim().is_empty() {
            replacement = format!("{{ {};\n", init.trim());
        }
        let var_name = loop_var_name(&init);
        let mut value = iter_init;
        for _ in 0..iter_count {
            if !trivial && !cond.trim().is_empty() {
                replacement += &format!("if({}) ", cond.trim());
            }
            let body = if trivial {
                replace_word(&loop_.body, &var_name, &value.to_string())
            } else {
                loop_.body.clone()
            };
            replacement += &format!("{{{body}}}\n");
            if !trivial && !iter.trim().is_empty() {
                replacement += &format!("{};\n", iter.trim());
            }
            value += iter_incr;
        }
        replacement += "}";
        let mut out = String::with_capacity(source.len());
        out.push_str(&source[..loop_.start]);
        out.push_str(&replacement);
        out.push_str(&source[loop_.end..]);
        (out, true)
    }

    pub fn lower_static_branch(&mut self, source: &str) -> String {
        // `if constexpr (...)` -> `if (...) [[static_branch]]`.
        let mut current = source.to_string();
        while let Some(pos) = find_word(&current, "constexpr") {
            let before = current[..pos].trim_end().to_string();
            if !before.ends_with("if") { break; }
            let after_kw = skip_ws(&current, pos + "constexpr".len());
            if current.as_bytes().get(after_kw) != Some(&b'(') { break; }
            let Some(cond_end) = matching(&current, after_kw, b'(', b')')
            else { break };
            let mut next = String::with_capacity(current.len() + 18);
            next.push_str(&before);
            next.push_str(&current[pos + "constexpr".len()..=cond_end]);
            next.push_str(" [[static_branch]]");
            next.push_str(&current[cond_end + 1..]);
            current = next;
        }
        // Then static_branch ifs become preprocessor conditionals.
        loop {
            let Some(branch) = find_static_branch(&current) else { break };
            let cond = branch.condition.trim();
            if cond.contains("&&") || cond.contains("||") {
                self.report_error("Expecting single condition.");
                break;
            }
            let (negated, inner) = match cond.strip_prefix('!') {
                Some(rest) => (true, rest.trim()),
                None => (false, cond),
            };
            let is_constexpr = matches!(inner, "true" | "false");
            let test = if is_constexpr {
                let val = (inner == "true") ^ negated;
                if val { "1".to_string() } else { "0".to_string() }
            } else if let Some(rest) = inner.strip_prefix("srt_access.") {
                // srt_access.<name>[(...)] -> SRT_CONSTANT_<name> ...
                let name_end = rest.find(|c: char| !c.is_ascii_alphanumeric()
                    && c != '_').unwrap_or(rest.len());
                let (name, tail) = rest.split_at(name_end);
                format!("{}SRT_CONSTANT_{name} {tail}",
                        if negated { "!" } else { "" })
            } else {
                self.report_error(
                    "Expecting compilation or specialization constant. Make sure \
                     SRT arguments have the [[resource_table]] attribute.");
                break;
            };
            let directive = if branch.after_else { "#elif " } else { "#if " };
            let mut replacement = format!("{directive}{test}\n{{{}}}", branch.body);
            if let Some(else_body) = &branch.else_body {
                if else_body.trim_start().starts_with("if") {
                    if !else_body.contains("static_branch") {
                        self.report_error(
                            "Expecting next if statement to also be a static branch.");
                    }
                    replacement += &format!("\n{else_body}");
                } else {
                    replacement += &format!("\n#else\n{{{else_body}}}\n#endif");
                }
            } else {
                replacement += "\n#endif";
            }
            let mut out = String::with_capacity(current.len());
            out.push_str(&current[..branch.start]);
            out.push_str(&replacement);
            out.push_str(&current[branch.end..]);
            current = out;
        }
        current
    }
}

#[derive(Clone, Debug)]
pub struct ArgParseResult {
    pub init: String,
    pub condition: String,
    pub iter: String,
}
pub fn parse_for_args(args: &str) -> Result<(String, String, String), String> {
    let parts: Vec<&str> = args.split(';').collect();
    if parts.len() != 3 {
        return Err("Invalid loop declaration.".to_string());
    }
    Ok((parts[0].to_string(), parts[1].to_string(), parts[2].to_string()))
}

fn loop_var_name(init: &str) -> String {
    // `int i = 0` -> `i`
    let words: Vec<&str> = init.split_whitespace().collect();
    if words.len() >= 2 { words[1].trim_end_matches('=').to_string() }
    else { String::new() }
}

/// Returns (count, init value, increment) for `[[unroll]]` loops.
pub fn analyze_trivial_loop(
    init: &str, cond: &str, iter: &str,
) -> Result<(i64, i64, i64), String> {
    let init_words: Vec<&str> = init.split_whitespace().collect();
    if init_words.len() < 4 {
        return Err("Expecting assignment here.".to_string());
    }
    if init_words[0] != "int" && init_words[0] != "uint" {
        return Err("Can only unroll integer based loop.".to_string());
    }
    if init_words[2] != "=" {
        return Err("Expecting assignment here.".to_string());
    }
    let var_name = init_words[1];
    let init_value: i64 = init_words[3].trim_end_matches(['u', 'U'])
        .parse().map_err(|_| "Expecting integer literal here.".to_string())?;

    let cond = cond.trim();
    if !cond.starts_with(var_name) {
        return Err("Non matching loop counter variable.".to_string());
    }
    let rest = cond[var_name.len()..].trim();
    let (op, end_str) = ["<=", ">=", "<", ">"].iter()
        .find_map(|op| rest.strip_prefix(op).map(|r| (*op, r.trim())))
        .ok_or_else(|| "Unsupported condition in unrolled loop.".to_string())?;
    let end_value: i64 = end_str.trim_end_matches(['u', 'U'])
        .parse().map_err(|_| "Expecting integer literal here.".to_string())?;

    let iter = iter.trim();
    if !iter.starts_with(var_name) {
        return Err("Non matching loop counter variable.".to_string());
    }
    let iter_op = iter[var_name.len()..].trim();
    let incr = match iter_op {
        "++" => {
            if op == ">" || op == ">=" {
                return Err("Unsupported condition in unrolled loop.".into());
            }
            1
        }
        "--" => {
            if op == "<" || op == "<=" {
                return Err("Unsupported condition in unrolled loop.".into());
            }
            -1
        }
        _ => return Err("Unsupported loop expression. Expecting ++ or --.".into()),
    };
    let mut count = (end_value - init_value).abs();
    if op == ">=" || op == "<=" { count += 1; }
    Ok((count, init_value, incr))
}

#[derive(Clone, Debug)]
struct UnrollLoop {
    start: usize,
    end: usize,
    args: String,
    body: String,
    count: Option<i64>,
}
fn find_unroll_attr(s: &str) -> Option<usize> {
    s.find("[[unroll")
}
fn find_unroll_loop(s: &str) -> Option<UnrollLoop> {
    // for (args) [[unroll]] { body }  |  for (args) [[unroll_n(n)]] { body }
    let mut search = 0;
    loop {
        let pos = find_word(&s[search..], "for")? + search;
        let after = skip_ws(s, pos + 3);
        if s.as_bytes().get(after) != Some(&b'(') {
            search = pos + 3;
            continue;
        }
        let args_end = matching(s, after, b'(', b')')?;
        let args = s[after + 1..args_end].to_string();
        let attr = skip_ws(s, args_end + 1);
        if !s[attr..].starts_with("[[unroll") {
            search = pos + 3;
            continue;
        }
        let attr_end = s[attr..].find("]]")? + attr + 2;
        let attr_text = &s[attr..attr_end];
        let count = if let Some(open) = attr_text.find("unroll_n(") {
            let num = &attr_text[open + 9..];
            let num = num.trim_end_matches(|c| c == ')' || c == ']');
            Some(num.trim().parse::<i64>().ok()?)
        } else if attr_text.contains("[unroll]") || attr_text == "[[unroll]]" {
            None
        } else {
            search = pos + 3;
            continue;
        };
        let body_open = skip_ws(s, attr_end);
        if s.as_bytes().get(body_open) != Some(&b'{') {
            search = pos + 3;
            continue;
        }
        let body_end = matching(s, body_open, b'{', b'}')?;
        return Some(UnrollLoop {
            start: pos,
            end: body_end + 1,
            args,
            body: s[body_open + 1..body_end].to_string(),
            count,
        });
    }
}

#[derive(Clone, Debug)]
struct StaticBranch {
    start: usize,
    end: usize,
    condition: String,
    body: String,
    else_body: Option<String>,
    after_else: bool,
}
fn find_static_branch(s: &str) -> Option<StaticBranch> {
    let mut search = 0;
    loop {
        let pos = find_word(&s[search..], "if")? + search;
        let after = skip_ws(s, pos + 2);
        if s.as_bytes().get(after) != Some(&b'(') {
            search = pos + 2;
            continue;
        }
        let cond_end = matching(s, after, b'(', b')')?;
        let attr = skip_ws(s, cond_end + 1);
        if !s[attr..].starts_with("[[static_branch]]") {
            search = pos + 2;
            continue;
        }
        let body_open = skip_ws(s, attr + "[[static_branch]]".len());
        if s.as_bytes().get(body_open) != Some(&b'{') {
            search = pos + 2;
            continue;
        }
        let body_end = matching(s, body_open, b'{', b'}')?;
        let mut end = body_end + 1;
        let mut else_body = None;
        let else_pos = skip_ws(s, end);
        if s[else_pos..].starts_with("else")
            && !is_ident(s.as_bytes().get(else_pos + 4).copied().unwrap_or(b' ')) {
            let else_after = skip_ws(s, else_pos + 4);
            if s.as_bytes().get(else_after) == Some(&b'{') {
                let else_end = matching(s, else_after, b'{', b'}')?;
                else_body = Some(s[else_after + 1..else_end].to_string());
                end = else_end + 1;
            } else {
                // else if ... : capture to end of that statement block.
                else_body = Some(s[else_after..].to_string());
                end = s.len();
            }
        }
        let after_else = s[..pos].trim_end().ends_with("else");
        return Some(StaticBranch {
            start: pos,
            end,
            condition: s[after + 1..cond_end].to_string(),
            body: s[body_open + 1..body_end].to_string(),
            else_body,
            after_else,
        });
    }
}

fn matching(s: &str, open: usize, open_c: u8, close_c: u8) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut depth = 0i32;
    for i in open..bytes.len() {
        if bytes[i] == open_c { depth += 1; }
        if bytes[i] == close_c {
            depth -= 1;
            if depth == 0 { return Some(i); }
        }
    }
    None
}
fn skip_ws(s: &str, mut i: usize) -> usize {
    while i < s.len() && s.as_bytes()[i].is_ascii_whitespace() { i += 1; }
    i
}
fn is_ident(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' }
pub fn find_word(s: &str, word: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i + word.len() <= bytes.len() {
        if &s[i..i + word.len()] == word
            && (i == 0 || !is_ident(bytes[i - 1]))
            && (i + word.len() == bytes.len() || !is_ident(bytes[i + word.len()])) {
            return Some(i);
        }
        i += 1;
    }
    None
}
pub fn contains_word(s: &str, word: &str) -> bool { find_word(s, word).is_some() }
pub fn replace_word(s: &str, word: &str, replacement: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = find_word(rest, word) {
        out.push_str(&rest[..pos]);
        out.push_str(replacement);
        rest = &rest[pos + word.len()..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unrolls_and_static_branch() {
        let mut proc = SourceProcessor::default();
        let out = proc.lower_loop_unroll(
            "for (int i = 0; i < 3; i++) [[unroll]] { sum += a[i]; }");
        assert!(out.contains("a[0]") && out.contains("a[2]"));
        assert!(!out.contains("for"));
        assert!(proc.errors.is_empty());
        let mut proc = SourceProcessor::default();
        let out = proc.lower_loop_unroll(
            "for (int i = 0; i < n; i++) [[unroll_n(2)]] { f(i); }");
        assert_eq!(out.matches("f(i)").count(), 2);
        let mut proc = SourceProcessor::default();
        let out = proc.lower_static_branch(
            "if (srt_access.use_foo) [[static_branch]] { a(); } else { b(); }");
        assert!(out.contains("#if SRT_CONSTANT_use_foo"));
        assert!(out.contains("#else") && out.contains("#endif"));
        let mut proc = SourceProcessor::default();
        // Upstream form: `if constexpr` alone; lowering inserts
        // `[[static_branch]]` itself (flow_control.cc:277-280).
        let out = proc.lower_static_branch(
            "if constexpr (true) { a(); }");
        assert!(out.contains("#if 1"));
    }
}
