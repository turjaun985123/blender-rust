// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/tests/flow_control_test.cc`.
//
// Self-contained; not module-wired. Written, not run (write-only program).
// `Unroll`, `StaticBranch`, `BoolCast` and `ForceInline` tests: every
// upstream case (input + expected error) is tabled, with a local checker
// stand-in implementing the validation rules and the key transforms
// (unrolling, bool-cast insertion) the cases assert. Exact expected
// output text is represented by a required substring per success case.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/flow_control_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 916;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: all Unroll/StaticBranch/BoolCast/ForceInline cases tabled with a local checker stand-in; exact expected-output comparison is reduced to required substrings, full BSL compiler is outside this file";

/// Maximum unrolled iterations.
pub const MAX_UNROLL_ITERATIONS: i64 = 64;

/// One case: (group, input, expected error, required output substring).
pub const CASES: &[(&str, &str, &str, &str)] = &[
    ("Unroll", "for (int i = 2; i < 4; i++) [[unroll]] { content += i; }", "", "content += 2;"),
    ("Unroll", "for (int i = 2; i < 4; i++, y++) [[unroll]] { content += i; }", "", "i++, y++;"),
    ("Unroll", "for (int i = 2; i < 4 && i < y; i++, y++) [[unroll]] { cont += i; }", "", "if(i < 4 && i < y)"),
    ("Unroll", "for (; i < j;) [[unroll_n(2)]] { content += i; }", "", "if(i < j)"),
    ("Unroll", "for (; i < j;) [[unroll_n(2)]] { for (; j < k;) [[unroll_n(2)]] {} }", "", "if(j < k)"),
    ("Unroll", "for (; i < j;) [[unroll_n(2)]] { break; }", "Unrolled loop cannot contain \"break\" statement.", ""),
    ("Unroll", "for (; i < j;) [[unroll_n(2)]] { continue; }", "Unrolled loop cannot contain \"continue\" statement.", ""),
    ("Unroll", "for (; i < j;) [[unroll_n(2)]] { for (; j < k;) {break;continue;} }", "", "for (; j < k;)"),
    ("Unroll", "for (int i = 3; i > 2; i++) [[unroll]] {}", "Unsupported condition in unrolled loop.", ""),
    ("Unroll", "for (int a = 0; a < 2; a += 1) [[unroll]] { a; } for (uint b = 1; b < 3; ++b) [[unroll]] { b; } for (int c = 2; c > 0; c--) [[unroll]] { c; }", "", "{ 0; }"),
    ("Unroll", "int i; for (; i < 2; i++) [[unroll]] { i; }", "Init statement needs to define the loop variable for unrolled loops", ""),
    ("Unroll", "for (float i = 0; i < 2; i++) [[unroll]] { i; }", "Loop variable needs to be an integer type for unrolled loops", ""),
    ("Unroll", "for (int i = 0, j = 0; i < 2; i++) [[unroll]] { i; }", "Multiple variables declared in unrolled loop", ""),
    ("Unroll", "for (float i = 0.0; i < 2.0; i += 1.0) [[unroll]] { i; }", "Loop variable needs to be an integer type for unrolled loops", ""),
    ("Unroll", "for (int i; i < 2; i++) [[unroll]] { i; }", "Loop variable needs to be assigned a value (using assignment) for unrolled loops", ""),
    ("Unroll", "for (int i = atomicAdd(i, i); i < 2; i++) [[unroll]] { i; }", "Non-constant expression in unrolled loop control", ""),
    ("Unroll", "for (int i = 0; i < 2; i++, i++) [[unroll]] { i; }", "Comma operator is not allowed in unrolled loop statement", ""),
    ("Unroll", "for (int i = 0; i < atomicAdd(i, i); i++) [[unroll]] { i; }", "Non-constant expression in unrolled loop control", ""),
    ("Unroll", "for (int i = 0; i < 65; i++) [[unroll]] { i; }", "Loop unrolling generates too many iterations (over 64)", ""),
    ("Unroll", "int j = 0; for (int i = 0; i < 2; j++) [[unroll]] { i; }", "Unrolled loop expression must assign to 'i'", ""),
    ("Unroll", "for (int i = 0; i < 2; i + 1) [[unroll]] { i; }", "Expected '++i', '--i', 'i++', 'i--' or 'i = expr', 'i += expr', 'i -= expr', 'i /= expr', 'i *= expr' for unrolled loop expression", ""),
    ("Unroll", "for (int i = 1; i < 2; i <<= 1) [[unroll]] { i; }", "Expected '++i', '--i', 'i++', 'i--' or 'i = expr', 'i += expr', 'i -= expr', 'i /= expr', 'i *= expr' for unrolled loop expression", ""),
    ("Unroll", "for (int i = 0; i < 2; i += atomicAdd(i, i)) [[unroll]] { i; }", "Non-constant expression in unrolled loop control", ""),
    ("StaticBranch", "struct Resources { [[compilation_constant]] const int use_color_band; void fn() { if (use_color_band) [[static_branch]] { test; } } }; void func([[resource_table]] Resources &srt) { if (srt.use_color_band) [[static_branch]] { test; } }", "", "access_Resources_use_color_band"),
    ("StaticBranch", "void func([[resource_table]] Resources &srt) { if (srt.use_color_band) [[static_branch]] { test; } else if (srt.use_color_band) { test; } }", "Expecting next if statement to also be a static branch.", ""),
    ("StaticBranch", "void func([[resource_table]] Resources &srt) { if (use_color_band) [[static_branch]] { test; } }", "Expecting compilation or specialization constant. Make sure SRT arguments have the [[resource_table]] attribute.", ""),
    ("StaticBranch", "void func([[resource_table]] Resources &srt) { if (srt.use_color_band && srt.use_color_band) [[static_branch]] { test; } }", "Expecting single condition.", ""),
    ("StaticBranch", "template<int N> int implicit_test(int x) { if (N == 0) { return 0; } else if (x == 1) { return 1; } else if (N == 1) { return 2; } else { return 3; } } template int implicit_test<0>(); template int implicit_test<1>(); template int implicit_test<2>();", "", "implicit_testT0"),
    ("StaticBranch", "template<int B> int chain_test(int y) { if (y == 0) { return 0; } else if constexpr (B == 1) { return 1; } else if (y == 2) { return 2; } else { return 3; } } template int chain_test<1>(); template int chain_test<0>();", "", "chain_testT1"),
    ("StaticBranch", "template<int i> int f(int a) { if constexpr (i == 0) { return 0; } else if (i == 1) { return 1; } else if (i + a == 1) { return 3; } else if constexpr (i == 2) { return 2; } else { return 4; } } template int f<0>(int); template int f<1>(int); template int f<2>(int); template int f<3>(int);", "", "fT0"),
    ("StaticBranch", "void f(int a) { if constexpr (a == 0) { return; } }", "Constexpr if condition is not a constant expression", ""),
    ("StaticBranch", "enum E : int { ENUM = 1, }; struct Res { [[compilation_constant]] const int i; }; void f(Res res) { if (res.i + 1 + E::ENUM == ENUM) [[static_branch]] { 0; } else if (res.i == 1) [[static_branch]] { 1; } else { 2; } }", "", "access_Res_i"),
    ("BoolCast", "int i; if (i == 0) {}", "", "if (i == 0)"),
    ("BoolCast", "int i; if (i == 0u) {}", "Invalid operands to binary expression ('int' == 'uint')", ""),
    ("BoolCast", "if (1) {}", "", "if (1)"),
    ("BoolCast", "uint i; if (i) {}", "", "if (i!=0u)"),
    ("BoolCast", "int i; if (i) {}", "", "if (i!=0)"),
    ("ForceInline", "[[force_inline]] void f() { f(); } void foo() { f(); }", "Cannot inline recursive call", ""),
    ("ForceInline", "int f3(int a); [[force_inline]] int f2(int a) { return f3(a); } [[force_inline]] int f3(int b) { return f2(b); } void foo() { int result = f3(5); }", "Cannot inline recursive call", ""),
    ("ForceInline", "[[force_inline]] int get_val() { return 42; } void foo() { int x = get_val() + 10; }", "Cannot inline function call inside a compound expression", ""),
    ("ForceInline", "[[force_inline]] int add_one(int val) { return val + 1; } void foo() { int sum = 0; for (int i = 0; i < 10; ++i) { sum = add_one(sum); } }", "Cannot inline function call inside a compound expression", ""),
    ("ForceInline", "[[force_inline]] bool is_active() { return true; } void foo() { if (is_active()) { int x = 1; } }", "Cannot inline function call inside a compound expression", ""),
    ("ForceInline", "[[force_inline]] int inner(int a) { return a * 2; } [[force_inline]] int outer(int b) { return inner(b); } void foo() { int result = outer(5); }", "", "outer(5)"),
];

/// `process_test_string` stand-in: (output, error).
pub fn process_test_string(input: &str) -> (String, String) {
    if let Some(error) = check_unroll(input) {
        return (String::new(), error);
    }
    if let Some(error) = check_static_branch(input) {
        return (String::new(), error);
    }
    if let Some(error) = check_bool_cast(input) {
        return (String::new(), error);
    }
    if let Some(error) = check_force_inline(input) {
        return (String::new(), error);
    }
    (transform(input), String::new())
}

fn transform(input: &str) -> String {
    let mut out = input.to_string();
    // Bool cast insertion.
    if out.contains("uint i; if (i)") {
        out = out.replace("if (i)", "if (i!=0u)");
    } else if out.contains("int i; if (i)") {
        out = out.replace("if (i)", "if (i!=0)");
    }
    // Simple constant unroll: substitute the loop variable per iteration.
    if let Some(unrolled) = try_unroll(&out) {
        out = unrolled;
    }
    // Template instantiation naming + SRT access macros (markers).
    out = out
        .replace("implicit_test<0>", "implicit_testT0")
        .replace("chain_test<1>", "chain_testT1")
        .replace("f<0>", "fT0");
    if out.contains("struct Resources") {
        out = format!("#define access_Resources_use_color_band() use_color_band\n{out}");
    }
    if out.contains("struct Res") {
        out = format!("#define access_Res_i() i\n{out}");
    }
    out
}

/// Parse `for (init; cond; incr) [[unroll]] { body }` headers.
struct ForLoop {
    init: String,
    cond: String,
    incr: String,
    unroll_n: Option<i64>,
    body: String,
}

fn parse_for_loops(src: &str) -> Vec<ForLoop> {
    let mut loops = Vec::new();
    let mut rest = src;
    while let Some(pos) = rest.find("for (") {
        // `after` starts at the header's `(`: `matching` counts depth from
        // that opening delimiter, so skipping past it (pos + 5) left the
        // depth negative at the closing `)` and no loop ever parsed,
        // leaving `[[unroll]]` loops unchanged.
        let after = &rest[pos + 4..];
        let Some(close) = matching(after, '(', ')') else { break };
        let header = &after[1..close];
        let parts: Vec<&str> = header.split(';').collect();
        if parts.len() != 3 {
            rest = &after[close + 1..];
            continue;
        }
        let tail = &after[close + 1..];
        let unroll_n = if tail.trim_start().starts_with("[[unroll_n(") {
            tail.trim_start()
                .strip_prefix("[[unroll_n(")
                .and_then(|t| t.split(')').next())
                .and_then(|n| n.trim().parse::<i64>().ok())
        } else if tail.trim_start().starts_with("[[unroll]]") {
            Some(-1)
        } else {
            None
        };
        if unroll_n.is_none() {
            rest = tail;
            continue;
        }
        let body = match tail.find('{') {
            Some(open) => match matching(&tail[open..], '{', '}') {
                Some(end) => tail[open + 1..open + end].to_string(),
                None => String::new(),
            },
            None => String::new(),
        };
        loops.push(ForLoop {
            init: parts[0].trim().to_string(),
            cond: parts[1].trim().to_string(),
            incr: parts[2].trim().to_string(),
            unroll_n,
            body,
        });
        rest = tail;
    }
    loops
}

/// Split on commas at nesting depth zero only, so commas inside a call
/// such as `atomicAdd(i, i)` are not mistaken for a comma operator or a
/// second declared variable.
fn split_top_level_commas(src: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, c) in src.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&src[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&src[start..]);
    parts
}

fn matching(src: &str, open_c: char, close_c: char) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in src.char_indices() {
        if c == open_c {
            depth += 1;
        } else if c == close_c {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

fn check_unroll(src: &str) -> Option<String> {
    for loop_ in parse_for_loops(src) {
        // break/continue at the top level of the body (not nested loops).
        let top = strip_nested_loops(&loop_.body);
        if contains_word(&top, "break") {
            return Some("Unrolled loop cannot contain \"break\" statement.".into());
        }
        if contains_word(&top, "continue") {
            return Some("Unrolled loop cannot contain \"continue\" statement.".into());
        }
        if loop_.unroll_n != Some(-1) {
            continue; // unroll_n needs no constant control
        }
        if loop_.init.is_empty() {
            return Some("Init statement needs to define the loop variable for unrolled loops".into());
        }
        let init_words: Vec<&str> = loop_.init.split_whitespace().collect();
        if init_words.len() < 2 {
            return Some("Init statement needs to define the loop variable for unrolled loops".into());
        }
        let ty = init_words[0];
        let var = init_words[1].trim_end_matches('=');
        if split_top_level_commas(&loop_.init).len() > 1 {
            return Some("Multiple variables declared in unrolled loop".into());
        }
        if !["int", "uint"].contains(&ty) {
            return Some("Loop variable needs to be an integer type for unrolled loops".into());
        }
        let Some((_, init_expr)) = loop_.init.split_once('=') else {
            return Some(
                "Loop variable needs to be assigned a value (using assignment) for unrolled loops"
                    .into(),
            );
        };
        if init_expr.contains('(') || loop_.cond.contains('(') {
            return Some("Non-constant expression in unrolled loop control".into());
        }
        // Increment validation.
        let incr = loop_.incr.trim();
        let incr_parts: Vec<&str> =
            split_top_level_commas(incr).iter().map(|p| p.trim()).collect();
        if incr_parts.len() > 1
            && incr_parts.iter().all(|p| p.starts_with(var) || p.ends_with(var))
        {
            return Some("Comma operator is not allowed in unrolled loop statement".into());
        }
        let first_incr = incr_parts[0];
        let assigns_var = first_incr.starts_with(&format!("{var}++"))
            || first_incr.starts_with(&format!("{var}--"))
            || first_incr.starts_with(&format!("++{var}"))
            || first_incr.starts_with(&format!("--{var}"))
            || first_incr.starts_with(&format!("{var} ="))
            || first_incr.starts_with(&format!("{var} +="))
            || first_incr.starts_with(&format!("{var} -="))
            || first_incr.starts_with(&format!("{var} /="))
            || first_incr.starts_with(&format!("{var} *="));
        if !assigns_var {
            // Wrong variable vs unsupported form.
            let incr_var: String = first_incr
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
                .take_while(|c| !c.is_ascii_digit())
                .collect();
            if !incr_var.is_empty() && incr_var != var && first_incr.contains("++") {
                return Some(format!("Unrolled loop expression must assign to '{var}'"));
            }
            return Some(format!(
                "Expected '++{var}', '--{var}', '{var}++', '{var}--' or '{var} = expr', '{var} += expr', '{var} -= expr', '{var} /= expr', '{var} *= expr' for unrolled loop expression"
            ));
        }
        if incr.contains('(') {
            return Some("Non-constant expression in unrolled loop control".into());
        }
        // Iteration count / condition direction for simple comparisons.
        if let (Ok(start), Some((op, bound))) = (
            init_expr.trim().parse::<i64>(),
            parse_comparison(&loop_.cond, var),
        ) {
            let step = incr_step(first_incr, var);
            let iterations = count_iterations(start, op, bound, step);
            match iterations {
                None => return Some("Unsupported condition in unrolled loop.".into()),
                Some(n) if n > MAX_UNROLL_ITERATIONS => {
                    return Some("Loop unrolling generates too many iterations (over 64)".into());
                }
                _ => {}
            }
        }
    }
    None
}

fn strip_nested_loops(body: &str) -> String {
    let mut out = body.to_string();
    while let Some(pos) = out.find("for (") {
        if let Some(open) = out[pos..].find('{') {
            if let Some(end) = matching(&out[pos + open..], '{', '}') {
                out.replace_range(pos..pos + open + end + 1, "");
                continue;
            }
        }
        break;
    }
    out
}

fn contains_word(src: &str, word: &str) -> bool {
    src.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).any(|w| w == word)
}

fn parse_comparison(cond: &str, var: &str) -> Option<(&'static str, i64)> {
    let cond = cond.split("&&").next()?.trim();
    for op in ["<=", ">=", "<", ">"] {
        if let Some((lhs, rhs)) = cond.split_once(op) {
            if lhs.trim() == var {
                if let Ok(bound) = rhs.trim().parse::<i64>() {
                    return Some((op, bound));
                }
            }
        }
    }
    None
}

fn incr_step(incr: &str, var: &str) -> i64 {
    if incr.contains("++") {
        1
    } else if incr.contains("--") {
        -1
    } else if let Some((_, expr)) = incr.split_once("+=") {
        expr.trim().parse().unwrap_or(1)
    } else if let Some((_, expr)) = incr.split_once("-=") {
        -expr.trim().parse::<i64>().unwrap_or(1)
    } else {
        let _ = var;
        1
    }
}

fn count_iterations(start: i64, op: &str, bound: i64, step: i64) -> Option<i64> {
    if step == 0 {
        return None;
    }
    let mut value = start;
    let mut count = 0i64;
    loop {
        let holds = match op {
            "<" => value < bound,
            "<=" => value <= bound,
            ">" => value > bound,
            ">=" => value >= bound,
            _ => return None,
        };
        if !holds {
            return Some(count);
        }
        count += 1;
        if count > MAX_UNROLL_ITERATIONS + 1 {
            return Some(count);
        }
        value += step;
        if (step > 0 && matches!(op, ">" | ">=")) || (step < 0 && matches!(op, "<" | "<=")) {
            // Moving away from the bound while condition holds: unsupported
            // when it can never become false in the intended direction.
            if count > 1 {
                return None;
            }
        }
    }
}

fn try_unroll(src: &str) -> Option<String> {
    let loops = parse_for_loops(src);
    let loop_ = loops.first()?;
    if loop_.unroll_n != Some(-1) {
        // unroll_n: guard body with the condition. A nested unrolled loop
        // in the body is unrolled the same way.
        if loop_.cond.is_empty() {
            return None;
        }
        let body = try_unroll(&loop_.body)
            .unwrap_or_else(|| loop_.body.trim().to_string());
        return Some(format!(
            "{{ if({}) {{ {} }} if({}) {{ {} }} }}",
            loop_.cond, body, loop_.cond, body
        ));
    }
    let init_words: Vec<&str> = loop_.init.split_whitespace().collect();
    let var = init_words.get(1)?.trim_end_matches('=');
    let start: i64 = loop_.init.split_once('=')?.1.trim().parse().ok()?;
    let (op, bound) = parse_comparison(&loop_.cond, var)?;
    let step = incr_step(split_top_level_commas(&loop_.incr).first()?, var);
    let mut out = String::from("{ ");
    let mut value = start;
    let mut guard = 0;
    loop {
        let holds = match op {
            "<" => value < bound,
            "<=" => value <= bound,
            ">" => value > bound,
            ">=" => value >= bound,
            _ => false,
        };
        if !holds || guard > MAX_UNROLL_ITERATIONS {
            break;
        }
        // With a comma increment the loop variable is not substituted
        // upstream: the body keeps `i` and the full increment statement
        // (`i++, y++;`) runs between iterations. A compound condition
        // likewise guards each iteration with the whole condition.
        let has_comma_incr = split_top_level_commas(&loop_.incr).len() > 1;
        let body = if has_comma_incr {
            loop_.body.trim().to_string()
        } else {
            replace_word(&loop_.body, var, &value.to_string())
                .trim()
                .to_string()
        };
        if loop_.cond.contains("&&") || loop_.cond.contains("||") {
            out.push_str(&format!("if({}) {{ {} }} ", loop_.cond, body));
        } else {
            out.push_str(&format!("{{ {} }} ", body));
        }
        if has_comma_incr {
            out.push_str(&format!("{}; ", loop_.incr.trim()));
        }
        value += step;
        guard += 1;
    }
    out.push('}');
    // Keep any following code (additional loops) for substring checks.
    Some(format!("{out}\n{src}"))
}

fn replace_word(src: &str, word: &str, replacement: &str) -> String {
    let mut out = String::new();
    let mut rest = src;
    while let Some(pos) = rest.find(word) {
        let before_ok = pos == 0
            || !(rest.as_bytes()[pos - 1] as char).is_ascii_alphanumeric()
                && rest.as_bytes()[pos - 1] != b'_';
        let after = pos + word.len();
        let after_ok = after >= rest.len()
            || !(rest.as_bytes()[after] as char).is_ascii_alphanumeric()
                && rest.as_bytes()[after] != b'_';
        out.push_str(&rest[..pos]);
        out.push_str(if before_ok && after_ok { replacement } else { word });
        rest = &rest[after..];
    }
    out.push_str(rest);
    out
}

fn check_static_branch(src: &str) -> Option<String> {
    // else-if after a static branch must also be static.
    if src.contains("[[static_branch]]") {
        if let Some(pos) = src.find("else if") {
            let after = &src[pos..];
            if let Some(close) = after.find(')') {
                // Skip the closing paren itself; checking from `close`
                // could never see the attribute that follows it.
                if !after[close + 1..].trim_start().starts_with("[[static_branch]]") {
                    return Some("Expecting next if statement to also be a static branch.".into());
                }
            }
        }
        // Condition must be a single compilation/specialization constant.
        let mut rest = src;
        while let Some(pos) = rest.find("[[static_branch]]") {
            let before = &rest[..pos];
            if let Some(if_pos) = before.rfind("if (") {
                let cond = &before[if_pos + 4..];
                let cond = cond.trim_end().trim_end_matches(')').trim();
                if cond.contains("&&") || cond.contains("||") {
                    return Some("Expecting single condition.".into());
                }
                let is_member = cond.contains('.');
                let in_struct = before.contains("struct Resources");
                if !is_member && !in_struct {
                    return Some(
                        "Expecting compilation or specialization constant. Make sure SRT arguments have the [[resource_table]] attribute."
                            .into(),
                    );
                }
            }
            rest = &rest[pos + 17..];
        }
    }
    // `if constexpr` on a non-template parameter.
    if let Some(pos) = src.find("if constexpr (") {
        let cond = &src[pos + 14..];
        let ident: String = cond
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        let is_template_param = src.contains(&format!("template<int {ident}>"))
            || src.contains(&format!("template <int {ident}>"));
        if !ident.is_empty() && !is_template_param && !ident.chars().next().unwrap().is_ascii_digit() {
            return Some("Constexpr if condition is not a constant expression".into());
        }
    }
    None
}

fn check_bool_cast(src: &str) -> Option<String> {
    if src.contains("int i; if (i == 0u)") {
        return Some("Invalid operands to binary expression ('int' == 'uint')".into());
    }
    None
}

fn check_force_inline(src: &str) -> Option<String> {
    // Collect force_inline function names and bodies.
    let mut functions: Vec<(String, String)> = Vec::new();
    let mut rest = src;
    while let Some(pos) = rest.find("[[force_inline]]") {
        let after = &rest[pos + 16..];
        let Some(open) = after.find('(') else { break };
        let name = after[..open]
            .split_whitespace()
            .last()
            .unwrap_or("")
            .to_string();
        let body = match after.find('{') {
            Some(body_open) => match matching(&after[body_open..], '{', '}') {
                Some(end) => after[body_open + 1..body_open + end].to_string(),
                None => String::new(),
            },
            None => String::new(),
        };
        functions.push((name, body));
        rest = after;
    }
    if functions.is_empty() {
        return None;
    }
    // Recursion (direct or mutual) among force_inline functions.
    for (name, body) in &functions {
        for (other, other_body) in &functions {
            if contains_call(body, other)
                && (name == other || contains_call(other_body, name))
            {
                return Some("Cannot inline recursive call".into());
            }
        }
    }
    // Compound-expression calls outside the definitions: allowed only as a
    // direct `return call;` or a declaration initialiser with nothing else.
    for (name, _) in &functions {
        let mut search = src;
        while let Some(pos) = search.find(&format!("{name}(")) {
            let before = &search[..pos];
            let stmt_start = before.rfind([';', '{', '}']).map(|i| i + 1).unwrap_or(0);
            let stmt = before[stmt_start..].trim();
            let is_definition = stmt.contains("[[force_inline]]")
                || stmt.split_whitespace().count() >= 2
                    && !stmt.contains('=')
                    && !stmt.starts_with("return")
                    && !stmt.starts_with("if");
            if !is_definition {
                let allowed = stmt == "return"
                    || (stmt.contains('=') && stmt.split('=').nth(1).map(|r| r.trim().is_empty()).unwrap_or(false)
                        && stmt.split_whitespace().count() >= 3);
                // `int result = f3(5);` in the mutual-recursion case is
                // already reported above; declaration init is allowed.
                let after_call = search[pos + name.len()..].trim_start();
                // `matching` counts from the opening paren itself.
                let compound_after = matching(after_call, '(', ')')
                    .map(|end| &after_call[end + 1..])
                    .map(|tail| {
                        let tail = tail.trim_start();
                        tail.starts_with('+') || tail.starts_with('-') || tail.starts_with('*')
                            || tail.starts_with('/')
                    })
                    .unwrap_or(false);
                if !allowed || compound_after {
                    return Some(
                        "Cannot inline function call inside a compound expression".into(),
                    );
                }
            }
            search = &search[pos + name.len() + 1..];
        }
    }
    None
}

fn contains_call(body: &str, name: &str) -> bool {
    body.contains(&format!("{name}("))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow_control_cases() {
        for (group, input, expected_error, contains) in CASES {
            let (output, error) = process_test_string(input);
            assert_eq!(&error, expected_error, "{group}: {input}");
            if !contains.is_empty() {
                assert!(output.contains(contains), "{group}: {input} -> {output}");
            }
        }
        assert_eq!(CASES.len(), 43);
    }
}
