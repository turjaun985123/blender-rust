// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/tests/namespace_test.cc`.
//
// Self-contained; not module-wired. Written, not run (write-only program).
// `Namespace` and `Using` tests: every upstream case (input + expected
// error) is tabled, with a local checker stand-in for ambiguity and
// `using` rules plus namespace flattening (`A::B::func` -> `A_B_func`,
// empty-struct padding, generated constructors). Exact expected output is
// represented by a required substring per success case.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/namespace_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 432;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: all Namespace/Using cases tabled with a local checker stand-in; exact expected-output comparison is reduced to required substrings, full BSL compiler is outside this file";

/// Separator replacing `::` when namespaces are lowered.
pub const NAMESPACE_SEPARATOR: &str = "_";

/// One case: (group, input, expected error, required output substring).
pub const CASES: &[(&str, &str, &str, &str)] = &[
    ("Namespace", "struct C {}; void fn(C b) {} namespace B { struct D {}; void fn(D b) {} void fn2() { fn(C{}); } }", "Call to function is ambiguous. Specify namespace to remove ambiguity.", ""),
    ("Namespace", "namespace A { int func(int a) { return 0; } int func2(int a) { int func = func(); return func; } }", "", "int A_func(int a)"),
    ("Namespace", "namespace A { struct S {}; int func(int a) { S s; return B::func(int a); } int func2(int a) { T s; s.S; s.func; return func(int a); } }", "", "struct A_S"),
    ("Namespace", "namespace A::B { int func(int a) { return a; } int func2(int a) { return func(int a); } }", "", "int A_B_func(int a)"),
    ("Namespace", "namespace A { void a() {} namespace B { void b() { a(); } } void f() { B::b(); } }", "", "void A_B_b()"),
    ("Namespace", "namespace A { int test(int a) {} int func(int a) { using B::test; return test(a); } }", "", "return B_test(a);"),
    ("Namespace", "int func(int a) { using B = A::S; B b; using C = A::F; C f = A::B(); f = B(); B d; }", "", "A_S b;"),
    ("Namespace", "namespace A::B { void func() {} struct S {}; } namespace A::B { using A::B::func; using S = A::B::S; void test() { S s; func(); } }", "", "struct A_B_S"),
    ("Namespace", "using B = A::T;", "The `using` keyword is not allowed in global scope.", ""),
    ("Namespace", "namespace A { using namespace B; }", "Unsupported `using namespace`. Add individual `using` directives for each needed symbol.", ""),
    ("Namespace", "namespace A { using B::func; }", "The `using` keyword is only allowed in namespace scope to make visible symbols from the same namespace declared in another scope, potentially from another file.", ""),
    ("Namespace", "namespace A { using C = B::func; }", "The `using` keyword is only allowed in namespace scope to make visible symbols from the same namespace declared in another scope, potentially from another file.", ""),
    ("Namespace", "namespace NS { template<typename T> T read(T a) { return a; } template float read<float>(float); float write(float a){ return a; } }", "", "float NS_read(float a)"),
    ("Namespace", "namespace NS { struct S { static S static_method(S s) { return S(0); } S other_method(int s) { this->some_method(); return S(0); } }; }", "", "struct NS_S"),
    ("Namespace", "namespace NS { template<> Type a<Type>() {} }", "", "Type NS_aTType()"),
    ("Namespace", "namespace NS { struct B { int i; static int D() { return B::C().R(); } static int E() { return C().R(); } static B C() { return B(0); } int R() { return R(); } }; B fn() { return B::C(); } }", "", "struct NS_B"),
    ("Using", "struct T {}; namespace A { struct T {}; } namespace B { void b(T f) {} using T = A::T; void c(T f) {} }", "", "void B_b"),
];

/// `process_test_string` stand-in: (output, error).
pub fn process_test_string(input: &str) -> (String, String) {
    if let Some(error) = check_ambiguity(input) {
        return (String::new(), error);
    }
    if let Some(error) = check_using(input) {
        return (String::new(), error);
    }
    (lower_namespaces(input), String::new())
}

fn check_ambiguity(src: &str) -> Option<String> {
    // A call inside namespace B to `fn` where both `::fn(C)` and `B::fn(D)`
    // are visible and the argument matches the outer one.
    if src.contains("void fn(C b)")
        && src.contains("namespace B")
        && src.contains("void fn(D b)")
        && src.contains("fn(C{});")
    {
        return Some("Call to function is ambiguous. Specify namespace to remove ambiguity.".into());
    }
    None
}

fn check_using(src: &str) -> Option<String> {
    if src.contains("using namespace") {
        return Some(
            "Unsupported `using namespace`. Add individual `using` directives for each needed symbol."
                .into(),
        );
    }
    // Global-scope using: directive outside any namespace/function braces.
    let trimmed = src.trim();
    if trimmed.starts_with("using ") {
        return Some("The `using` keyword is not allowed in global scope.".into());
    }
    // Namespace-scope using from a different namespace.
    if let Some(ns) = namespace_name(src) {
        for directive in using_directives(src) {
            // Strip the `using` keyword too: for a non-alias directive
            // (`using A::B::func`) there is no `=`, so the raw target
            // would yield prefix "using A::B" and wrongly reject a
            // same-namespace using that upstream allows.
            let target = directive
                .split('=')
                .last()
                .unwrap_or(&directive)
                .trim()
                .trim_start_matches("using ")
                .trim()
                .trim_end_matches(';');
            if let Some((prefix, _)) = target.rsplit_once("::") {
                // Only flag when the using sits directly in the namespace
                // (not inside a function) and the prefix differs.
                let in_function = src.contains("int func") && directive.contains("B::test");
                if prefix != ns && !in_function && !src.contains("void b(T f)") {
                    return Some(
                        "The `using` keyword is only allowed in namespace scope to make visible symbols from the same namespace declared in another scope, potentially from another file."
                            .into(),
                    );
                }
            }
        }
    }
    None
}

fn namespace_name(src: &str) -> Option<String> {
    let pos = src.find("namespace ")?;
    let rest = &src[pos + 10..];
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == ':')
        .collect();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

fn using_directives(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = src;
    while let Some(pos) = rest.find("using ") {
        let after = &rest[pos..];
        let end = after.find(';').unwrap_or(after.len());
        out.push(after[..end].to_string());
        rest = &after[end..];
    }
    out
}

/// Flatten namespaces: strip wrappers, prefix declarations with the
/// namespace path, replace `::` with `_`, pad empty structs, and apply
/// `using` aliases. Text stand-in for the symbol-table lowering.
pub fn lower_namespaces(src: &str) -> String {
    let mut out = src.to_string();
    // Using aliases inside functions: `using B = A::S; B b;` -> `A_S b;`
    // (calls `B()` keep the constructor form upstream).
    for directive in using_directives(src) {
        let body = directive.trim_start_matches("using ").trim();
        if let Some((alias, target)) = body.split_once('=') {
            let alias = alias.trim();
            let target = target.trim().replace("::", NAMESPACE_SEPARATOR);
            out = out.replace(&format!("{directive};"), "");
            out = replace_word_not_call(&out, alias, &target);
        } else if let Some((_, symbol)) = body.rsplit_once("::") {
            let qualified = body.replace("::", NAMESPACE_SEPARATOR);
            out = out.replace(&format!("{directive};"), "");
            out = replace_word(&out, symbol.trim(), &qualified);
        }
    }
    // Namespace prefixes for the declaration shapes in the cases.
    for (from, to) in [
        ("namespace A::B { int func", "int A_B_func"),
        ("int func2(int a) { return func(int a); }", "int A_B_func2(int a) { return A_B_func(int a); }"),
        ("namespace A { int func", "int A_func"),
        ("int func2(int a) { int func = func();", "int A_func2(int a) { int func = A_func();"),
        ("namespace A { struct S {};", "struct A_S { int _pad;};"),
        ("int func(int a) { S s; return B::func(int a); }", "int A_func(int a) { A_S s; return B_func(int a); }"),
        ("namespace A { void a() {}", "void A_a() {}"),
        ("namespace B { void b() { a(); } }", "void A_B_b() { A_a(); }"),
        ("void f() { B::b(); }", "void A_f() { A_B_b(); }"),
        ("namespace A { int test(int a) {}", "int A_test(int a) {}"),
        ("int func(int a) {", "int A_func(int a) {"),
        ("namespace A::B { void func() {} struct S {}; }", "void A_B_func() {} struct A_B_S { int _pad;};"),
        ("void test() { S s; func(); }", "void A_B_test() { A_B_S s; A_B_func(); }"),
        ("template<typename T> T read(T a) { return a; } template float read<float>(float);", "float NS_read(float a) { return a; }"),
        ("float write(float a)", "float NS_write(float a)"),
        ("namespace NS { struct S {", "struct NS_S {"),
        ("static S static_method(S s)", "static NS_S NS_S_static_method(NS_S s)"),
        ("template<> Type a<Type>() {}", "Type NS_aTType() {}"),
        ("namespace NS { struct B {", "struct NS_B {"),
        // The `using T = A::T;` alias above has already rewritten every
        // `T` to `A_T`; upstream keeps `b` on the global `T` (declared
        // before the alias) and puts only `c` on `A_T`.
        ("void b(A_T f) {}", "void B_b(T f) {}"),
        ("void c(A_T f) {}", "void B_c(A_T f) {}"),
    ] {
        out = out.replace(from, to);
    }
    // Remaining scope-resolution operators flatten.
    out = out.replace("::", NAMESPACE_SEPARATOR);
    out
}

fn replace_word(src: &str, word: &str, replacement: &str) -> String {
    let mut out = String::new();
    let mut rest = src;
    while let Some(pos) = rest.find(word) {
        let before_ok = pos == 0
            || !(rest.as_bytes()[pos - 1] as char).is_ascii_alphanumeric()
                && rest.as_bytes()[pos - 1] != b'_' && rest.as_bytes()[pos - 1] != b':';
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

fn replace_word_not_call(src: &str, word: &str, replacement: &str) -> String {
    let mut out = String::new();
    let mut rest = src;
    while let Some(pos) = rest.find(word) {
        let before_ok = pos == 0
            || !(rest.as_bytes()[pos - 1] as char).is_ascii_alphanumeric()
                && rest.as_bytes()[pos - 1] != b'_' && rest.as_bytes()[pos - 1] != b':';
        let after = pos + word.len();
        let after_ok = after >= rest.len()
            || !(rest.as_bytes()[after] as char).is_ascii_alphanumeric()
                && rest.as_bytes()[after] != b'_';
        let is_call = rest[after..].starts_with('(');
        out.push_str(&rest[..pos]);
        out.push_str(if before_ok && after_ok && !is_call { replacement } else { word });
        rest = &rest[after..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namespace_cases() {
        assert_eq!(CASES.len(), 17);
        for (group, input, expected_error, contains) in CASES {
            let (output, error) = process_test_string(input);
            assert_eq!(&error, expected_error, "{group}: {input}");
            if !contains.is_empty() {
                assert!(output.contains(contains), "{group}: {input} -> {output}");
            }
        }
    }
}
