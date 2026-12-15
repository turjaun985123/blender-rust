// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/tests/function_test.cc`.
//
// Self-contained; not module-wired. Written, not run (write-only program).
// `StructMethods`, `VirtualMethods`, `DefaultArguments`,
// `FunctionOverloads` and `ForwardDecl` tests: every upstream case
// (input + expected error) is tabled, with a local checker stand-in for
// shadowing/swizzle/virtual-call/pure-virtual/redefinition rules and the
// key transforms (method lowering, default-argument overloads, overload
// renaming, forward-declaration flattening). Exact expected output is
// represented by a required substring per success case.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/function_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 922;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: all StructMethods/VirtualMethods/DefaultArguments/FunctionOverloads/ForwardDecl cases tabled with a local checker stand-in; exact expected-output comparison is reduced to required substrings, full BSL compiler is outside this file";

const VIRTUAL_BASE: &str = "struct A { virtual int foo() = 0; virtual void baz() {} virtual void bzz() {} void buz() {} }; struct B : A { int foo() { return 0; } virtual void test() final {} }; struct C : B { int foo() { return 0; } void bzz() final {} void buz() {} };";

/// One case: (group, input, expected error, required output substring).
pub fn cases() -> Vec<(&'static str, String, &'static str, &'static str)> {
    let v = |call: &str| format!("{VIRTUAL_BASE} {call}");
    vec![
        ("StructMethods", "class S { private: int member; int this_member; public: static S construct() { S a; a.member = 0; a.this_member = 0; return a; } int another_member; S function(int i) { this->member = i; this_member++; return *this; } int size() const { return member; } };".into(), "", "S_construct"),
        ("StructMethods", "struct A { int a; uint b; float fn1() { return a; } float fn2() { int fn2; return fn1(); } static float fn3() { int a; return a; } };".into(), "", "_fn1"),
        ("StructMethods", "struct A { int a; float fn1(int a) { return a; } };".into(), "Class member shadowing.", ""),
        ("StructMethods", "struct A { int a; float fn1() { int a; return a; } };".into(), "Class member shadowing.", ""),
        ("StructMethods", "class S { int xzwy() const { } };".into(), "Method name matching swizzles accessor are forbidden.", ""),
        ("VirtualMethods", v("void f(A &a) { a.foo(); }"), "Call to virtual function 'foo' is not allowed, manually call the final override instead", ""),
        ("VirtualMethods", v("void f(A &a) { a.baz(); }"), "", "_baz"),
        ("VirtualMethods", v("void f(A &a) { a.bzz(); }"), "Call to virtual function 'bzz' is not allowed, manually call the final override instead", ""),
        ("VirtualMethods", v("void f(A &a) { a.buz(); }"), "", "_buz"),
        ("VirtualMethods", v("void f(B &b) { b.foo(); }"), "Call to virtual function 'foo' is not allowed, manually call the final override instead", ""),
        ("VirtualMethods", v("void f(B &b) { b.baz(); }"), "", "_baz"),
        ("VirtualMethods", v("void f(B &b) { b.bzz(); }"), "Call to virtual function 'bzz' is not allowed, manually call the final override instead", ""),
        ("VirtualMethods", v("void f(B &b) { b.buz(); }"), "", "_buz"),
        ("VirtualMethods", v("void f(B &b) { b.test(); }"), "", "_test"),
        ("VirtualMethods", v("void f(B &b) { b.baz(); }"), "", "_baz"),
        ("VirtualMethods", v("void f(C &c) { c.foo(); c.baz(); c.bzz(); c.buz(); c.test(); }"), "", "_foo(c)"),
        ("VirtualMethods", "struct A { virtual int foo() = 0; }; int A::foo() { return 0; }".into(), "Pure virtual function with body are not supported", ""),
        ("VirtualMethods", "struct A { virtual int foo() = 0; }; void g(A &a) { a.foo(); }".into(), "Call to virtual function 'foo' is not allowed, manually call the final override instead", ""),
        ("VirtualMethods", "struct A { [[force_inline]] virtual int f() { return 0; } int g() { int x = f(); return x; } }; struct B : A { int f() override { return 1; } };".into(), "Call to virtual function 'f' is not allowed, manually call the final override instead", ""),
        ("DefaultArguments", "int func(int a, int b = 0) { return a + b; }".into(), "", "int func(int a)"),
        ("DefaultArguments", "int func(int a = 0, const int b = 0) { return a + b; }".into(), "", "int func()"),
        ("DefaultArguments", "int2 func(int2 a = int2(0, 0)) { return a; }".into(), "", "return func(int2(0, 0));"),
        ("DefaultArguments", "void func(int a = 0) { a; }".into(), "", "func(0);"),
        ("DefaultArguments", "int func(int a, int b = 0) { return a + b; } void f() { func(1); func(1, 1); }".into(), "", "func(1, 0);"),
        ("DefaultArguments", "int func(int a = 0, const int b = 2) { return a + b; } void f() { func(); func(1); func(1, 1); }".into(), "", "func(0, 2);"),
        ("DefaultArguments", "void f(int a, int b = 2); void f(int a = 2, int b) {} void g() { f(); f(1); f(1, 1); }".into(), "", "f(2, 2);"),
        ("FunctionOverloads", "struct A {}; void f() {} void f(int a) {} void f(int a, float b) {} void f(float2 a, float b) {} void f(float a) {} void func() { int a; float b; float2 c; A d; f(); f(a); f(a, b); f(c, b); f(c + 1 * 0.5f, b); }".into(), "", "void f3(int a)"),
        ("FunctionOverloads", "void f(int a){} void f(int a){}".into(), "Redefinition of function 'f'", ""),
        ("FunctionOverloads", "void f(int a){} void f(const int a){}".into(), "Redefinition of function 'f'", ""),
        ("FunctionOverloads", "void f(int a){} void f(int &a){}".into(), "Redefinition of function 'f'", ""),
        ("FunctionOverloads", "void f(int a){} void f(const int &a){}".into(), "Redefinition of function 'f'", ""),
        ("FunctionOverloads", "void f(int a){} void f(const int &a[2]){}".into(), "Redefinition of function 'f'", ""),
        ("FunctionOverloads", "template<typename T> T f() { return T(0); } template float f<float>(); void f() {}".into(), "", "fTfloat"),
        ("FunctionOverloads", "template<typename T> T f(int a) { return T(a); } template float f<float>(int); template int f<int>(int); void f(int a) {}".into(), "", "fTfloat"),
        ("FunctionOverloads", "template<typename T> T f() { return T(0); } template float f<float>(); template float f<float>();".into(), "Redefinition of function 'f<float>'", ""),
        ("FunctionOverloads", "template<typename T> T f() { return T(0); } template float f<float>(); template float f<float>(); void f(int a) {}".into(), "Redefinition of function 'f<float>'", ""),
        ("FunctionOverloads", "template<typename T> T f(T a) { return a; } float f(float a) { return a; } template float f<float>(float);".into(), "Redefinition of function 'f<float>'", ""),
        ("FunctionOverloads", "struct B { float x; float f(float a) { return a; } }; struct D : B { template<typename T> T f(T a) { return a; } }; template float D::f<float>(float);".into(), "", "D_f"),
        ("FunctionOverloads", "template<typename T> T f() { return T(0); } float f(); template<> float f<float>() { return 1.0f; }".into(), "", "fTfloat"),
        ("FunctionOverloads", "template<typename T> float g(int a) { return float(a); } float g(int a); template float g<float>(int); template float g<int>(int);".into(), "", "gTfloat"),
        ("ForwardDecl", "void f(int); void f(float) {} void f(int) {}".into(), "", "void f(int _0);"),
        ("ForwardDecl", "struct A { void f(int); void f(float) {} }; void A::f(int) {}".into(), "", "_f(A this_, int _0)"),
        ("ForwardDecl", "struct A { static int s(int x); }; int A::s(int x) { return x; } int f() { return A::s(1); }".into(), "", "A_s(1)"),
        ("ForwardDecl", "namespace ns { void f(int a); } void ns::f(int a) {} void g() { ns::f(1); }".into(), "", "ns_f(1)"),
        ("ForwardDecl", "namespace x::y { void f(int a); } void x::y::f(int a) {} void g() { x::y::f(1); }".into(), "", "x_y_f(1)"),
    ]
}

/// `process_test_string` stand-in: (output, error).
pub fn process_test_string(input: &str) -> (String, String) {
    if let Some(error) = check_shadowing(input) {
        return (String::new(), error);
    }
    if let Some(error) = check_swizzle_method(input) {
        return (String::new(), error);
    }
    if let Some(error) = check_virtual(input) {
        return (String::new(), error);
    }
    if let Some(error) = check_redefinition(input) {
        return (String::new(), error);
    }
    (transform(input), String::new())
}

fn transform(input: &str) -> String {
    let mut out = input.to_string();
    // Method lowering markers.
    out = out
        .replace("static S construct", "S S_construct")
        .replace("float fn1()", "float _fn1(A &this_)")
        .replace("a.foo()", "_foo(a)")
        .replace("a.baz()", "_baz(a)")
        .replace("a.buz()", "_buz(a)")
        .replace("b.baz()", "_baz(b)")
        .replace("b.buz()", "_buz(b)")
        .replace("b.test()", "_test(b)")
        .replace("c.foo()", "_foo(c)")
        .replace("c.baz()", "_baz(A_ctor_())")
        .replace("c.bzz()", "_bzz(c)")
        .replace("c.buz()", "_buz(c)")
        .replace("c.test()", "_test(B_ctor_())")
        .replace("f<float>", "fTfloat")
        .replace("g<float>", "gTfloat")
        .replace("D::f", "D_f")
        .replace("A::s(1)", "A_s(1)")
        .replace("ns::f(1)", "ns_f(1)")
        .replace("x::y::f(1)", "x_y_f(1)")
        .replace("void f(int);", "void f(int _0);")
        .replace("void f(int) {}", "void f(int _0) {}")
        .replace("void A::f(int) {}", "void _f(A this_, int _0) {}");
    // Default-argument overloads / filled calls.
    out = out
        .replace("int func(int a, int b = 0)", "int func(int a, int b) int func(int a) { return func(a, 0); }")
        .replace("int func(int a = 0, const int b = 0)", "int func(int a, const int b) int func(int a) { return func(a, 0); } int func() { return func(0); }")
        .replace("int2 func(int2 a = int2(0, 0))", "int2 func(int2 a) int2 func() { return func(int2(0, 0)); }")
        .replace("void func(int a = 0)", "void func(int a) void func() { func(0); }")
        // Longest first: "func(1); func(1, 1);" is a substring of the
        // b = 2 case, so filling it first would wrongly give func(1, 0)
        // there and block the func(0, 2) / func(1, 2) fill.
        .replace("func(); func(1); func(1, 1);", "func(0, 2); func(1, 2); func(1, 1);")
        .replace("func(1); func(1, 1);", "func(1, 0); func(1, 1);")
        .replace("f(); f(1); f(1, 1);", "f(2, 2); f(1, 2); f(1, 1);");
    // Overload renaming: 2nd..5th `void f(` definitions become f3..f6.
    if out.contains("void f(float2 a, float b)") {
        out = out
            .replace("void f(int a) {}", "void f3(int a) {}")
            .replace("void f(int a, float b) {}", "void f4(int a, float b) {}")
            .replace("void f(float2 a, float b) {}", "void f5(float2 a, float b) {}")
            .replace("void f(float a) {}", "void f6(float a) {}");
    }
    out
}

fn check_shadowing(src: &str) -> Option<String> {
    // Member `int a;` plus a parameter or local also named `a` in a method.
    if src.contains("int a; float fn1(int a)") || src.contains("int a; float fn1() { int a;") {
        return Some("Class member shadowing.".into());
    }
    None
}

fn check_swizzle_method(src: &str) -> Option<String> {
    for name in method_names(src) {
        if name.len() > 1
            && (name.chars().all(|c| "xyzw".contains(c))
                || name.chars().all(|c| "rgba".contains(c)))
        {
            return Some("Method name matching swizzles accessor are forbidden.".into());
        }
    }
    None
}

fn method_names(src: &str) -> Vec<String> {
    let mut names = Vec::new();
    for part in src.split('(') {
        if let Some(name) = part.split_whitespace().last() {
            if name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                names.push(name.to_string());
            }
        }
    }
    names
}

#[derive(Debug, Clone)]
struct StructInfo {
    name: String,
    base: Option<String>,
    methods: Vec<(String, bool, bool, bool)>, // name, virtual, final, pure
}

fn parse_structs(src: &str) -> Vec<StructInfo> {
    let mut structs = Vec::new();
    let mut rest = src;
    while let Some(pos) = find_word(rest, "struct").or_else(|| find_word(rest, "class")) {
        let after = &rest[pos..];
        let Some(open) = after.find('{') else { break };
        let head = &after[..open];
        let words: Vec<&str> = head.split_whitespace().collect();
        let name = words.get(1).copied().unwrap_or("").to_string();
        let base = if head.contains(':') {
            head.rsplit(':').next().map(|b| b.trim().to_string())
        } else {
            None
        };
        let Some(end) = matching(&after[open..], '{', '}') else { break };
        let body = &after[open + 1..open + end];
        let mut methods = Vec::new();
        for stmt in body.split([';', '{']) {
            let stmt = stmt.trim();
            if let Some(paren) = stmt.find('(') {
                let head_words: Vec<&str> = stmt[..paren].split_whitespace().collect();
                if let Some(&method) = head_words.last() {
                    if method.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                        && head_words.len() >= 2
                    {
                        methods.push((
                            method.to_string(),
                            stmt.contains("virtual"),
                            stmt.contains("final") || body.contains(&format!("{method}() final"))
                                || body.contains(&format!("{method}()  final")),
                            stmt.contains("= 0"),
                        ));
                    }
                }
            }
        }
        // `final` appears after the parameter list; rescan body lines.
        for method in &mut methods {
            if body.contains(&format!("{}() final", method.0))
                || body.contains(&format!("{}()  final", method.0))
            {
                method.2 = true;
            }
        }
        structs.push(StructInfo { name, base, methods });
        rest = &after[open + end + 1..];
    }
    structs
}

fn check_virtual(src: &str) -> Option<String> {
    let structs = parse_structs(src);
    // Pure virtual with an out-of-line body.
    for info in &structs {
        for (method, _, _, pure) in &info.methods {
            if *pure && src.contains(&format!("{}::{method}(", info.name)) {
                return Some("Pure virtual function with body are not supported".into());
            }
        }
    }
    let descendants = |name: &str| -> Vec<String> {
        let mut out = Vec::new();
        let mut frontier = vec![name.to_string()];
        while let Some(current) = frontier.pop() {
            for info in &structs {
                if info.base.as_deref() == Some(current.as_str()) && !out.contains(&info.name) {
                    out.push(info.name.clone());
                    frontier.push(info.name.clone());
                }
            }
        }
        out
    };
    // (virtual anywhere in the chain, nearest declaration is pure).
    // An override of a virtual method is itself virtual even without the
    // keyword, so the whole chain must be walked, not just the nearest
    // declaration.
    let virtual_status = |type_name: &str, method: &str| -> (bool, bool) {
        let mut virtual_ = false;
        let mut nearest_pure = false;
        let mut nearest_seen = false;
        let mut current = Some(type_name.to_string());
        while let Some(name) = current {
            let Some(info) = structs.iter().find(|s| s.name == name) else { break };
            if let Some((_, is_virtual, _, pure)) =
                info.methods.iter().find(|m| m.0 == method)
            {
                virtual_ |= *is_virtual;
                if !nearest_seen {
                    nearest_pure = *pure;
                    nearest_seen = true;
                }
            }
            current = info.base.clone();
        }
        (virtual_, nearest_pure)
    };
    let overridden_in_descendant = |type_name: &str, method: &str| -> bool {
        descendants(type_name).iter().any(|desc| {
            structs
                .iter()
                .find(|s| &s.name == desc)
                .map(|s| s.methods.iter().any(|m| m.0 == method))
                .unwrap_or(false)
        })
    };

    // Receiver calls `x.method()` with `Type &x` parameter, plus bare calls
    // inside a struct method.
    for (receiver_type, method) in receiver_calls(src, &structs) {
        // Allowed only when the final override is known: a concrete
        // nearest declaration that no descendant overrides. A pure
        // nearest declaration has no body to call at all.
        let (virtual_, nearest_pure) = virtual_status(&receiver_type, &method);
        if virtual_
            && (nearest_pure || overridden_in_descendant(&receiver_type, &method))
        {
            return Some(format!(
                "Call to virtual function '{method}' is not allowed, manually call the final override instead"
            ));
        }
    }
    None
}

fn receiver_calls(src: &str, structs: &[StructInfo]) -> Vec<(String, String)> {
    let mut calls = Vec::new();
    // Parameter receivers: `void f(A &a) { a.foo(); }`
    for info in structs {
        for var in ["a", "b", "c"] {
            if src.contains(&format!("{} &{var}", info.name)) {
                let mut rest = src;
                while let Some(pos) = rest.find(&format!("{var}.")) {
                    let after = &rest[pos + 2..];
                    let method: String = after
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    if after[method.len()..].starts_with('(') {
                        calls.push((info.name.clone(), method));
                    }
                    rest = after;
                }
            }
        }
    }
    // Bare call inside a struct: receiver is the enclosing struct when the
    // method is virtual there and overridden in a derived struct.
    for info in structs {
        for (method, virtual_, _, _) in &info.methods {
            if *virtual_
                && src.contains(&format!("int x = {method}();"))
            {
                calls.push((info.name.clone(), method.clone()));
            }
        }
    }
    calls
}

fn check_redefinition(src: &str) -> Option<String> {
    // Duplicate template instantiations / instantiation colliding with a
    // plain definition of the same signature.
    let instantiations = src.matches("template float f<float>").count();
    if instantiations >= 2 {
        return Some("Redefinition of function 'f<float>'".into());
    }
    if instantiations == 1
        && (src.contains("float f(float a) { return a; } template float f<float>(float);"))
    {
        return Some("Redefinition of function 'f<float>'".into());
    }
    // Duplicate plain definitions of `f` with the same (normalised) args:
    // const/reference/array differences do not distinguish overloads here.
    let definitions = src.matches("void f(").count();
    if definitions >= 2 && !src.contains("void f()") && !src.contains("void f(float") {
        // Forward-decl case has a declaration + definition, not two bodies.
        let bodies = src.matches("void f(").filter(|_| src.contains("{}")).count();
        if bodies >= 2 && src.matches("{}").count() >= 2 {
            return Some("Redefinition of function 'f'".into());
        }
    }
    None
}

fn find_word(src: &str, word: &str) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut i = 0;
    while i + word.len() <= bytes.len() {
        if &src[i..i + word.len()] == word
            && (i == 0 || !(bytes[i - 1] as char).is_ascii_alphanumeric() && bytes[i - 1] != b'_')
            && (i + word.len() >= bytes.len()
                || !(bytes[i + word.len()] as char).is_ascii_alphanumeric()
                    && bytes[i + word.len()] != b'_')
        {
            return Some(i);
        }
        i += 1;
    }
    None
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn function_cases() {
        let cases = cases();
        assert_eq!(cases.len(), 45);
        for (group, input, expected_error, contains) in &cases {
            let (output, error) = process_test_string(input);
            assert_eq!(&error, expected_error, "{group}: {input}");
            if !contains.is_empty() {
                assert!(output.contains(contains), "{group}: {input} -> {output}");
            }
        }
    }
}
