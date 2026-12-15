//! Rust port of upstream Blender file
//! `extern/gmock/include/gmock/gmock-function-mocker.h`
//! (GoogleMock, third-party; Google Inc., BSD-3-Clause).
//!
//! Upstream commit: 7d892b4e. The original is almost entirely the
//! `MOCK_METHOD` preprocessor machinery (plus deprecated `MOCK_METHODn`
//! / `MOCK_CONST_METHODn`): spec validation (`ValidateSpec`), const /
//! override / final / noexcept / ref / Calltype detection, and code
//! generation of the mock method + its `FunctionMocker` member. The
//! Rust port implements spec parsing/validation substantively and
//! provides a `mock_method!` macro_rules analogue that generates a
//! method descriptor; full method generation needs the spec-builders
//! `FunctionMocker`, modelled here by [`MockMethodDescriptor`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "extern/gmock/include/gmock/gmock-function-mocker.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 519;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: MOCK_METHODn/MOCK_CONST_METHODn legacy macros and C++ overload/code generation unported";

/// `internal::PrefixOf(a, b)`: is `a` a prefix of `b` (constexpr).
pub const fn prefix_of(a: &[u8], b: &[u8]) -> bool {
    if a.is_empty() {
        return true;
    }
    if b.is_empty() || a[0] != b[0] {
        return false;
    }
    // Iterative form of the recursive original (const-compatible).
    let mut i = 1;
    while i < a.len() {
        if i >= b.len() || a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}
/// `internal::StartsWith(prefix, str)`.
pub const fn starts_with(prefix: &str, s: &str) -> bool {
    prefix.len() <= s.len() && prefix_of(prefix.as_bytes(), s.as_bytes())
}
/// `internal::EndsWith(suffix, str)`.
pub const fn ends_with(suffix: &str, s: &str) -> bool {
    if suffix.len() > s.len() {
        return false;
    }
    let offset = s.len() - suffix.len();
    let mut i = 0;
    while i < suffix.len() {
        if suffix.as_bytes()[i] != s.as_bytes()[offset + i] {
            return false;
        }
        i += 1;
    }
    true
}
/// `internal::Equals(a, b)`.
pub const fn equals(a: &str, b: &str) -> bool {
    a.len() == b.len() && prefix_of(a.as_bytes(), b.as_bytes())
}

/// One element of a `MOCK_METHOD` spec tuple, e.g. `(const, override)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpecElement {
    Const,
    Override,
    Final,
    Noexcept,
    /// `noexcept(expr)`.
    NoexceptExpr(String),
    /// `ref(&)`.
    RefLvalue,
    /// `ref(&&)`.
    RefRvalue,
    /// `Calltype(...)`, e.g. `Calltype(__stdcall)`.
    Calltype(String),
}

/// `internal::ValidateSpec(spec)`: exactly the accepted spellings.
pub fn validate_spec(spec: &str) -> bool {
    equals("const", spec)
        || equals("override", spec)
        || equals("final", spec)
        || equals("noexcept", spec)
        || (starts_with("noexcept(", spec) && ends_with(")", spec))
        || equals("ref(&)", spec)
        || equals("ref(&&)", spec)
        || (starts_with("Calltype(", spec) && ends_with(")", spec))
}

/// Parse one spec element; `None` if `ValidateSpec` would reject it.
pub fn parse_spec_element(spec: &str) -> Option<SpecElement> {
    if !validate_spec(spec) {
        return None;
    }
    Some(match spec {
        "const" => SpecElement::Const,
        "override" => SpecElement::Override,
        "final" => SpecElement::Final,
        "noexcept" => SpecElement::Noexcept,
        "ref(&)" => SpecElement::RefLvalue,
        "ref(&&)" => SpecElement::RefRvalue,
        _ if starts_with("noexcept(", spec) => {
            SpecElement::NoexceptExpr(spec["noexcept(".len()..spec.len() - 1].to_owned())
        }
        _ => SpecElement::Calltype(spec["Calltype(".len()..spec.len() - 1].to_owned()),
    })
}

/// A whole parsed spec tuple, with the queries the code generator makes
/// (`GMOCK_INTERNAL_HAS_CONST` etc.).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MethodSpec {
    pub elements: Vec<SpecElement>,
}
impl MethodSpec {
    /// Parse `(const, override)`-style input (parentheses optional).
    pub fn parse(text: &str) -> Result<Self, String> {
        let inner = text.trim().trim_start_matches('(').trim_end_matches(')').trim();
        let mut elements = Vec::new();
        if !inner.is_empty() {
            // Split on top-level commas (no nested parens beyond one level
            // occur in valid specs, but noexcept(expr) may contain commas
            // in theory; track depth anyway).
            let mut depth = 0i32;
            let mut start = 0usize;
            let bytes = inner.as_bytes();
            let mut parts = Vec::new();
            for (i, &c) in bytes.iter().enumerate() {
                match c {
                    b'(' => depth += 1,
                    b')' => depth -= 1,
                    b',' if depth == 0 => {
                        parts.push(&inner[start..i]);
                        start = i + 1;
                    }
                    _ => {}
                }
            }
            parts.push(&inner[start..]);
            for part in parts {
                let part = part.trim();
                match parse_spec_element(part) {
                    Some(e) => elements.push(e),
                    None => return Err(format!(
                        "invalid MOCK_METHOD spec element: {part:?}")),
                }
            }
        }
        Ok(Self { elements })
    }
    pub fn has_const(&self) -> bool {
        self.elements.contains(&SpecElement::Const)
    }
    pub fn has_override(&self) -> bool {
        self.elements.contains(&SpecElement::Override)
    }
    pub fn has_final(&self) -> bool {
        self.elements.contains(&SpecElement::Final)
    }
    pub fn is_noexcept(&self) -> bool {
        self.elements.iter().any(|e| matches!(
            e, SpecElement::Noexcept | SpecElement::NoexceptExpr(_)))
    }
    pub fn ref_qualifier(&self) -> Option<&SpecElement> {
        self.elements.iter().find(|e| matches!(
            e, SpecElement::RefLvalue | SpecElement::RefRvalue))
    }
    pub fn calltype(&self) -> Option<&str> {
        self.elements.iter().find_map(|e| match e {
            SpecElement::Calltype(c) => Some(c.as_str()),
            _ => None,
        })
    }
}

/// `ThisRefAdjuster`: adjusts `this` constness/ref-qualification for the
/// generated method. In Rust this is the receiver kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiverKind {
    Ref,
    RefMut,
    Value,
}
impl ReceiverKind {
    pub fn from_spec(spec: &MethodSpec) -> Self {
        match spec.ref_qualifier() {
            Some(SpecElement::RefRvalue) => ReceiverKind::Value,
            _ if spec.has_const() => ReceiverKind::Ref,
            _ => ReceiverKind::RefMut,
        }
    }
}

/// What `MOCK_METHOD(Ret, Name, (Args...), (Spec...))` generates,
/// reduced to its descriptor: name, arity, spec, receiver.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MockMethodDescriptor {
    pub return_type: String,
    pub name: String,
    pub argument_types: Vec<String>,
    pub spec: MethodSpec,
}
impl MockMethodDescriptor {
    pub fn new(
        return_type: &str, name: &str, argument_types: &[&str], spec: MethodSpec,
    ) -> Self {
        Self {
            return_type: return_type.to_owned(),
            name: name.to_owned(),
            argument_types: argument_types.iter().map(|s| s.to_string()).collect(),
            spec,
        }
    }
    pub fn arity(&self) -> usize { self.argument_types.len() }
    pub fn receiver(&self) -> ReceiverKind {
        ReceiverKind::from_spec(&self.spec)
    }
    /// Name of the generated `FunctionMocker` member
    /// (`GMOCK_MOCKER_(arity, constness, name)` in the original).
    pub fn mocker_member_name(&self) -> String {
        format!("gmock_{}_{}{}", self.name, self.arity(),
                if self.spec.has_const() { "_const" } else { "" })
    }
    pub fn signature(&self) -> String {
        format!("{} {}({}){}", self.return_type, self.name,
                self.argument_types.join(", "),
                if self.spec.has_const() { " const" } else { "" })
    }
}

/// `mock_method!(Ret, Name, (Arg, ...), (spec, ...))` — macro_rules
/// analogue of `MOCK_METHOD`, expanding to a [`MockMethodDescriptor`].
/// Wrong-arity forms fail to match any rule, mirroring
/// `GMOCK_INTERNAL_WRONG_ARITY`'s static_assert.
#[macro_export]
macro_rules! mock_method {
    ($ret:expr, $name:expr, ($($arg:expr),* $(,)?)) => {
        $crate::MockMethodDescriptor::new(
            $ret, $name, &[$($arg),*], $crate::MethodSpec::default())
    };
    ($ret:expr, $name:expr, ($($arg:expr),* $(,)?), ($($spec:expr),* $(,)?)) => {{
        let spec_text = concat!("(", $(concat!($spec, ",")),* ")");
        $crate::MockMethodDescriptor::new(
            $ret, $name, &[$($arg),*],
            $crate::MethodSpec::parse(spec_text)
                .expect("invalid MOCK_METHOD spec"))
    }};
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_spec_spellings() {
        for ok in ["const", "override", "final", "noexcept",
                   "noexcept(true)", "ref(&)", "ref(&&)",
                   "Calltype(__stdcall)"] {
            assert!(validate_spec(ok), "{ok}");
        }
        for bad in ["volatile", "noexceptx", "ref()", "calltype(x)", ""] {
            assert!(!validate_spec(bad), "{bad}");
        }
    }
    #[test]
    fn parse_and_query_spec() {
        let spec = MethodSpec::parse("(const, override, noexcept)").unwrap();
        assert!(spec.has_const() && spec.has_override() && spec.is_noexcept());
        assert!(!spec.has_final());
        assert_eq!(ReceiverKind::from_spec(&spec), ReceiverKind::Ref);
        assert!(MethodSpec::parse("(bogus)").is_err());
        let d = MockMethodDescriptor::new("int", "Foo", &["int", "bool"], spec);
        assert_eq!(d.arity(), 2);
        assert_eq!(d.mocker_member_name(), "gmock_Foo_2_const");
        assert_eq!(d.signature(), "int Foo(int, bool) const");
    }
}
