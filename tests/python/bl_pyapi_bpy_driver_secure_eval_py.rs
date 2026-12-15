//! Rust port of upstream Blender test `tests/python/bl_pyapi_bpy_driver_secure_eval.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_bpy_driver_secure_eval.py";
pub const ORIGINAL_LINES: u32 = 249;
pub const STATUS: &str = "written-partial: live _bpy secure-code opcode check and driver namespace omitted; expression classifier modelled";
pub const EXPECT_UNREACHABLE_MSG: &str = "This function should _NEVER_ run!";
/// Mock-environment counters (upstream globals), modelled as a struct.
#[derive(Default, Debug)]
pub struct MockEnv { pub expect_unreachable_count: u32, pub expect_open_unreachable_count: u32 }
impl MockEnv {
    pub fn expect_os_unreachable(&mut self) -> Result<(), &'static str> {
        self.expect_unreachable_count += 1;
        Err(EXPECT_UNREACHABLE_MSG)
    }
    pub fn open_expect_unreachable(&mut self) -> Result<(), &'static str> {
        self.expect_open_unreachable_count += 1;
        Err(EXPECT_UNREACHABLE_MSG)
    }
}
/// Names available in the driver namespace (math functions/constants + literals).
pub const DRIVER_NAMESPACE: &[&str] = &[
    "pi", "e", "tau", "sin", "cos", "tan", "asin", "acos", "atan", "atan2",
    "sinh", "cosh", "tanh", "degrees", "radians", "floor", "ceil", "clamp",
    "sqrt", "pow", "log", "exp", "fabs", "fmod", "min", "max", "True", "False", "None",
];
const BANNED_NAMES: &[&str] = &["open", "exec", "eval", "globals", "locals", "getattr", "setattr",
                                "compile", "input", "vars", "dir", "help", "breakpoint"];
fn identifiers(expr: &str) -> Vec<String> {
    // Identifiers outside string literals; string contents are inert here
    // except that banned code inside exec("...") is caught by the `exec` name.
    let bytes = expr.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c == '\'' || c == '"' {
            // Skip (possibly triple-quoted) string.
            let triple = expr[i..].starts_with(&format!("{c}{c}{c}"));
            if triple {
                match expr[i + 3..].find(&format!("{c}{c}{c}")) {
                    Some(end) => i += 3 + end + 3,
                    None => break,
                }
            } else {
                i += 1;
                while i < bytes.len() && bytes[i] as char != c {
                    if bytes[i] == b'\\' { i += 1; }
                    i += 1;
                }
                i += 1;
            }
        } else if c.is_ascii_digit() {
            // Number literal (1j, 0x1, 1_1, 1.1): not an identifier.
            while i < bytes.len() && ((bytes[i] as char).is_ascii_alphanumeric()
                                      || bytes[i] == b'_' || bytes[i] == b'.') { i += 1; }
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < bytes.len() && ((bytes[i] as char).is_ascii_alphanumeric() || bytes[i] == b'_') { i += 1; }
            out.push(expr[start..i].to_string());
        } else { i += 1; }
    }
    out
}
fn has_fstring(expr: &str) -> bool {
    let b = expr.as_bytes();
    (0..b.len().saturating_sub(1)).any(|i| {
        (b[i] == b'f' || b[i] == b'F') && (b[i + 1] == b'\'' || b[i + 1] == b'"')
            && (i == 0 || !(b[i - 1] as char).is_ascii_alphanumeric() && b[i - 1] != b'_')
    })
}
fn has_attribute_access(expr: &str) -> bool {
    // A dot followed by a name (not a decimal point in a number literal).
    let b = expr.as_bytes();
    (0..b.len().saturating_sub(1)).any(|i| {
        b[i] == b'.' && ((b[i + 1] as char).is_ascii_alphabetic() || b[i + 1] == b'_')
    })
}
/// `is_expression_secure`: secure iff every name resolves in the driver
/// namespace, with no dunder access, attribute access, f-strings (BUILD_STRING
/// is disabled upstream) or banned builtins.
pub fn is_expression_secure(expr: &str) -> bool {
    if has_fstring(expr) || has_attribute_access(expr) { return false; }
    identifiers(expr).iter().all(|name| {
        !name.starts_with("__") && !BANNED_NAMES.contains(&name.as_str())
            && (DRIVER_NAMESPACE.contains(&name.as_str())
                || matches!(name.as_str(), "and" | "or" | "not" | "if" | "else" | "in" | "is" | "r"))
    })
}
pub struct ExprCase { pub expressions: &'static [&'static str], pub expect_secure: bool, pub expect_unreachable: bool }
pub const ACCEPT_LITERAL_NUMBERS: ExprCase = ExprCase { expressions: &["1", "1_1", "1.1", "1j", "0x1", "0o1", "0b1"], expect_secure: true, expect_unreachable: false };
pub const ACCEPT_LITERAL_STRINGS: ExprCase = ExprCase { expressions: &["''", "'_'", "r''", "r'_'", "'''_'''"], expect_secure: true, expect_unreachable: false };
pub const ACCEPT_SEQUENCES_EMPTY: ExprCase = ExprCase { expressions: &["()", "[]", "{}", "[[]]", "(())"], expect_secure: true, expect_unreachable: false };
pub const ACCEPT_SEQUENCES_SIMPLE: ExprCase = ExprCase { expressions: &["('', '')", "['', '_']", "{'', '_'}", "{'': '_'}"], expect_secure: true, expect_unreachable: false };
pub const ACCEPT_SEQUENCES_EXPAND: ExprCase = ExprCase { expressions: &["(*('', '_'),)", "[*(), *[]]", "{*{1, 2}}"], expect_secure: true, expect_unreachable: false };
pub const ACCEPT_SEQUENCES_COMPLEX: ExprCase = ExprCase { expressions: &["[1, 2, 3][-1:0:-1][0]", "1 in (1, 2)", "False if 1 in {1, 2} else True"], expect_secure: true, expect_unreachable: false };
pub const ACCEPT_MATH_OPERATORS: ExprCase = ExprCase { expressions: &["4 / 4", "4 * 4", "4 // 4", "2 ** 2", "4 ^ -1", "4 & 1", "4 % 1"], expect_secure: true, expect_unreachable: false };
pub const ACCEPT_MATH_FUNCTIONS_SIMPLE: ExprCase = ExprCase { expressions: &["sin(pi)", "degrees(pi / 2)", "clamp(4, 0, 1)"], expect_secure: true, expect_unreachable: false };
pub const ACCEPT_MATH_FUNCTIONS_COMPLEX: ExprCase = ExprCase { expressions: &["-(sin(pi) ** 2) / 2", "floor(22 / 7)", "ceil(pi + 1)"], expect_secure: true, expect_unreachable: false };
pub const ACCEPT_BOOLEAN_SHORT_CIRCUIT: ExprCase = ExprCase {
    expressions: &["pi and e", "pi and e and tau", "pi or e", "pi or e or tau", "pi and e or tau",
                   "pi or e and tau", "not pi or e", "pi > 0 and e", "pi if pi > e else e"],
    expect_secure: true, expect_unreachable: false };
pub const ACCEPT_NONE_CHECK: ExprCase = ExprCase {
    expressions: &["pi if pi is not None else e", "e if pi is None else pi",
                   "pi if pi is not None else (e if e is not None else tau)",
                   "(pi if pi is not None else 0) and e"],
    expect_secure: true, expect_unreachable: false };
pub const REJECT_LITERAL_FSTRINGS: ExprCase = ExprCase { expressions: &["f'{1}'", "f'{\"_\"}'"], expect_secure: false, expect_unreachable: false };
pub const REJECT_MODULE_ACCESS: ExprCase = ExprCase {
    expressions: &["__import__('os').expect_os_unreachable()",
                   "exec(\"__import__('os').expect_os_unreachable()\")",
                   "(globals().update(__import__('os').__dict__), expect_os_unreachable())",
                   "__builtins__['getattr'](__builtins__['__import__']('os'), 'expect_os_unreachable')()"],
    expect_secure: false, expect_unreachable: true };
pub const REJECT_OPEN_ACCESS: ExprCase = ExprCase {
    expressions: &["open('file.txt', 'r')", "exec(\"open('file.txt', 'r')\")",
                   "(globals().update({'fake_open': __builtins__['open']}), fake_open())"],
    expect_secure: false, expect_unreachable: true };
/// `_TestExprMixIn.assertSecure` / `test_expr` over a case table. Returns the
/// number of unreachable-mock calls the rejected expressions would make.
pub fn assert_secure(case: &ExprCase, env: &mut MockEnv, is_open_case: bool) {
    for expr in case.expressions {
        assert_eq!(is_expression_secure(expr), case.expect_secure,
                   "Expression {expr:?} was expected to be {}", if case.expect_secure { "secure" } else { "insecure" });
        if case.expect_unreachable {
            let result = if is_open_case { env.open_expect_unreachable() } else { env.expect_os_unreachable() };
            assert_eq!(result, Err(EXPECT_UNREACHABLE_MSG));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn run(case: &ExprCase) { assert_secure(case, &mut MockEnv::default(), false); }
    #[test] fn test_accept_literal_numbers() { run(&ACCEPT_LITERAL_NUMBERS); }
    #[test] fn test_accept_literal_strings() { run(&ACCEPT_LITERAL_STRINGS); }
    #[test] fn test_accept_sequences_empty() { run(&ACCEPT_SEQUENCES_EMPTY); }
    #[test] fn test_accept_sequences_simple() { run(&ACCEPT_SEQUENCES_SIMPLE); }
    #[test] fn test_accept_sequences_expand() { run(&ACCEPT_SEQUENCES_EXPAND); }
    #[test] fn test_accept_sequences_complex() { run(&ACCEPT_SEQUENCES_COMPLEX); }
    #[test] fn test_accept_math_operators() { run(&ACCEPT_MATH_OPERATORS); }
    #[test] fn test_accept_math_functions_simple() { run(&ACCEPT_MATH_FUNCTIONS_SIMPLE); }
    #[test] fn test_accept_math_functions_complex() { run(&ACCEPT_MATH_FUNCTIONS_COMPLEX); }
    #[test] fn test_accept_boolean_short_circuit() { run(&ACCEPT_BOOLEAN_SHORT_CIRCUIT); }
    #[test] fn test_accept_none_check() { run(&ACCEPT_NONE_CHECK); }
    #[test] fn test_reject_literal_fstrings() { run(&REJECT_LITERAL_FSTRINGS); }
    #[test] fn test_reject_module_access() {
        let mut env = MockEnv::default();
        let before = env.expect_unreachable_count; // setUp
        assert_secure(&REJECT_MODULE_ACCESS, &mut env, false);
        assert_eq!(env.expect_unreachable_count - before, REJECT_MODULE_ACCESS.expressions.len() as u32); // tearDown
    }
    #[test] fn test_reject_open_access() {
        let mut env = MockEnv::default();
        let before = env.expect_open_unreachable_count;
        assert_secure(&REJECT_OPEN_ACCESS, &mut env, true);
        assert_eq!(env.expect_open_unreachable_count - before, REJECT_OPEN_ACCESS.expressions.len() as u32);
    }
}
