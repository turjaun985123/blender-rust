//! glog Itanium C++ demangler (no-allocation upstream design).
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/src/demangle.cc";
pub const ORIGINAL_LINES: u32 = 1356;
pub const STATUS: &str = "written-partial: Itanium subset (names, nested, templates, builtin/pointer/ref/const types, operators, special names); substitutions S_/S<seq>_, lambdas, decltype, float literals and abi-tags not ported";

/// Operator abbreviations (kOperatorList subset, two-letter codes).
pub const OPERATORS: &[(&str, &str)] = &[
    ("nw", "operator new"), ("na", "operator new[]"),
    ("dl", "operator delete"), ("da", "operator delete[]"),
    ("ps", "operator+"), ("ng", "operator-"), ("ad", "operator&"),
    ("de", "operator*"), ("co", "operator~"), ("pl", "operator+"),
    ("mi", "operator-"), ("ml", "operator*"), ("dv", "operator/"),
    ("rm", "operator%"), ("an", "operator&"), ("or", "operator|"),
    ("eo", "operator^"), ("aS", "operator="), ("pL", "operator+="),
    ("mI", "operator-="), ("mL", "operator*="), ("dV", "operator/="),
    ("rM", "operator%="), ("aN", "operator&="), ("oR", "operator|="),
    ("eO", "operator^="), ("ls", "operator<<"), ("rs", "operator>>"),
    ("lS", "operator<<="), ("rS", "operator>>="), ("eq", "operator=="),
    ("ne", "operator!="), ("lt", "operator<"), ("gt", "operator>"),
    ("le", "operator<="), ("ge", "operator>="), ("nt", "operator!"),
    ("aa", "operator&&"), ("oo", "operator||"), ("pp", "operator++"),
    ("mm", "operator--"), ("cm", "operator,"), ("pm", "operator->*"),
    ("pt", "operator->"), ("cl", "operator()"), ("ix", "operator[]"),
    ("qu", "operator?"), ("st", "operator sizeof"), ("sz", "operator sizeof"),
    ("at", "operator alignof"), ("az", "operator alignof"),
];
/// Builtin type codes (kBuiltinTypeList).
pub const BUILTIN_TYPES: &[(u8, &str)] = &[
    (b'v', "void"), (b'w', "wchar_t"), (b'b', "bool"), (b'c', "char"),
    (b'a', "signed char"), (b'h', "unsigned char"), (b's', "short"),
    (b't', "unsigned short"), (b'i', "int"), (b'j', "unsigned int"),
    (b'l', "long"), (b'm', "unsigned long"), (b'x', "long long"),
    (b'y', "unsigned long long"), (b'n', "__int128"),
    (b'o', "unsigned __int128"), (b'f', "float"), (b'd', "double"),
    (b'e', "long double"), (b'g', "__float128"), (b'z', "..."),
];
/// Well-known substitutions (kSubstitutionList).
pub const SUBSTITUTIONS: &[(&str, &str)] = &[
    ("St", "std::"), ("Sa", "std::allocator"),
    ("Sb", "std::basic_string"), ("Ss", "std::basic_string<char>"),
    ("Si", "std::basic_istream<char>"), ("So", "std::basic_ostream<char>"),
    ("Sd", "std::basic_iostream<char>"),
];

struct Parser<'a> { text: &'a [u8], pos: usize }
impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> { self.text.get(self.pos).copied() }
    fn bump(&mut self) -> Option<u8> { let c = self.peek()?; self.pos += 1; Some(c) }
    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) { self.pos += 1; true } else { false }
    }
    fn number(&mut self) -> Option<usize> {
        let start = self.pos;
        let mut n: usize = 0;
        while let Some(c) = self.peek() {
            if !c.is_ascii_digit() { break; }
            n = n.checked_mul(10)?.checked_add((c - b'0') as usize)?;
            self.pos += 1;
        }
        (self.pos > start).then_some(n)
    }
    fn source_name(&mut self) -> Option<String> {
        let len = self.number()?;
        let end = self.pos.checked_add(len)?;
        let slice = self.text.get(self.pos..end)?;
        let name = std::str::from_utf8(slice).ok()?.to_string();
        self.pos = end;
        // Anonymous namespace marker upstream renders specially.
        Some(if name == "_GLOBAL__N_1" { "(anonymous namespace)".into() } else { name })
    }
    fn template_args(&mut self) -> Option<String> {
        if !self.eat(b'I') { return None; }
        let mut args = Vec::new();
        while !self.eat(b'E') {
            if self.peek().is_none() { return None; }
            // Literal template argument: L<type><value>E.
            if self.eat(b'L') {
                let _ty = self.ty()?;
                let start = self.pos;
                while let Some(c) = self.peek() {
                    if c == b'E' { break; }
                    self.pos += 1;
                }
                args.push(String::from_utf8_lossy(&self.text[start..self.pos]).into_owned());
                if !self.eat(b'E') { return None; }
            } else {
                args.push(self.ty()?);
            }
        }
        Some(format!("<{}>", args.join(", ")))
    }
    fn unqualified_name(&mut self) -> Option<String> {
        // Operator name: two letters from the table.
        if self.pos + 1 < self.text.len() {
            let two = std::str::from_utf8(&self.text[self.pos..self.pos + 2]).ok()?;
            if let Some((_, op)) = OPERATORS.iter().find(|(code, _)| *code == two) {
                // Only when not a source name (digits handled below).
                if !self.text[self.pos].is_ascii_digit() {
                    self.pos += 2;
                    return Some(op.to_string());
                }
            }
        }
        // Ctor/dtor: C1/C2/C3, D0/D1/D2/D5 — caller supplies class name
        // via marker; here emit placeholder resolved in nested_name.
        if matches!(self.peek(), Some(b'C') | Some(b'D')) {
            let kind = self.bump()?;
            let digit = self.bump()?;
            if digit.is_ascii_digit() {
                return Some(if kind == b'C' { "\u{1}ctor".into() } else { "\u{1}dtor".into() });
            }
            return None;
        }
        self.source_name()
    }
    fn nested_name(&mut self) -> Option<String> {
        if !self.eat(b'N') { return None; }
        // CV/ref qualifiers on member functions.
        let mut quals = String::new();
        loop {
            match self.peek() {
                Some(b'K') => { self.pos += 1; quals.push_str(" const"); }
                Some(b'V') => { self.pos += 1; quals.push_str(" volatile"); }
                Some(b'R') => { self.pos += 1; quals.push_str(" &"); }
                Some(b'O') => { self.pos += 1; quals.push_str(" &&"); }
                _ => break,
            }
        }
        let mut parts: Vec<String> = Vec::new();
        while !self.eat(b'E') {
            if self.peek().is_none() { return None; }
            if self.peek() == Some(b'S') {
                parts.push(self.substitution()?);
                continue;
            }
            let mut part = self.unqualified_name()?;
            if part == "\u{1}ctor" || part == "\u{1}dtor" {
                let class = parts.last().cloned().unwrap_or_default();
                let class = class.split('<').next().unwrap_or(&class).to_string();
                part = if part.ends_with("ctor") { class } else { format!("~{class}") };
            }
            if self.peek() == Some(b'I') { part.push_str(&self.template_args()?); }
            parts.push(part);
        }
        if parts.is_empty() { return None; }
        Some(format!("{}{}", parts.join("::"), quals))
    }
    fn substitution(&mut self) -> Option<String> {
        let start = self.pos;
        if !self.eat(b'S') { return None; }
        let c = self.bump()?;
        let code = [b'S', c];
        let code = std::str::from_utf8(&code).ok()?;
        if let Some((_, text)) = SUBSTITUTIONS.iter().find(|(k, _)| *k == code) {
            return Some(text.trim_end_matches("::").to_string());
        }
        self.pos = start;
        None
    }
    fn name(&mut self) -> Option<String> {
        match self.peek()? {
            b'N' => self.nested_name(),
            b'S' => {
                // St<unqualified> = std::<name>
                if self.text.get(self.pos..self.pos + 2) == Some(b"St") {
                    self.pos += 2;
                    let mut inner = self.unqualified_name()?;
                    if self.peek() == Some(b'I') { inner.push_str(&self.template_args()?); }
                    Some(format!("std::{inner}"))
                } else { self.substitution() }
            }
            b'Z' => {
                // Local name Z<encoding>E<name>: render inner name.
                self.pos += 1;
                let _outer = self.name()?;
                // Skip outer function args up to E at depth 0 (approx).
                let mut depth = 0i32;
                while let Some(c) = self.bump() {
                    match c { b'I' => depth += 1, b'E' if depth == 0 => break,
                              b'E' => depth -= 1, _ => {} }
                }
                self.name()
            }
            _ => {
                let mut n = self.unqualified_name()?;
                if self.peek() == Some(b'I') { n.push_str(&self.template_args()?); }
                Some(n)
            }
        }
    }
    fn ty(&mut self) -> Option<String> {
        match self.peek()? {
            b'P' => { self.pos += 1; Some(format!("{}*", self.ty()?)) }
            b'R' => { self.pos += 1; Some(format!("{}&", self.ty()?)) }
            b'O' => { self.pos += 1; Some(format!("{}&&", self.ty()?)) }
            b'K' => { self.pos += 1; Some(format!("{} const", self.ty()?)) }
            b'V' => { self.pos += 1; Some(format!("{} volatile", self.ty()?)) }
            b'A' => {
                self.pos += 1;
                let n = self.number();
                if !self.eat(b'_') { return None; }
                let inner = self.ty()?;
                Some(match n { Some(n) => format!("{inner} [{n}]"), None => format!("{inner} []") })
            }
            b'F' => {
                self.pos += 1;
                let _ = self.eat(b'Y');
                let ret = self.ty()?;
                let mut params = Vec::new();
                while !self.eat(b'E') {
                    if self.peek().is_none() { return None; }
                    params.push(self.ty()?);
                }
                Some(format!("{ret} ({})", params.join(", ")))
            }
            b'S' => self.substitution().or_else(|| self.name()),
            b'N' => self.nested_name(),
            c if c.is_ascii_digit() => {
                let mut n = self.source_name()?;
                if self.peek() == Some(b'I') { n.push_str(&self.template_args()?); }
                Some(n)
            }
            c => {
                let (_, text) = BUILTIN_TYPES.iter().find(|(code, _)| *code == c)?;
                self.pos += 1;
                Some(text.to_string())
            }
        }
    }
}
/// Strip clone suffixes like .isra.0 / .constprop.1 (upstream
/// IsFunctionCloneSuffix handling: demangle the base name).
fn strip_clone_suffix(mangled: &str) -> &str {
    match mangled.find('.') {
        Some(i) => &mangled[..i],
        None => mangled,
    }
}
/// Demangle an Itanium symbol; None when not mangled/invalid.
/// Function argument types render as "(int, char*)"; a lone void
/// parameter list renders "()". Data symbols have no parens.
pub fn demangle(mangled: &str) -> Option<String> {
    let text = strip_clone_suffix(mangled);
    let rest = text.strip_prefix("_Z").or_else(|| text.strip_prefix("__Z"))?;
    if rest.is_empty() { return None; }
    // Special names: _ZTV vtable, _ZTI typeinfo, _ZTS typeinfo name,
    // _ZTh/_ZTc thunks.
    for (prefix, label) in [("TV", "vtable for "), ("TI", "typeinfo for "),
                            ("TS", "typeinfo name for ")] {
        if let Some(inner) = rest.strip_prefix(prefix) {
            let mut p = Parser { text: inner.as_bytes(), pos: 0 };
            return Some(format!("{label}{}", p.ty()?));
        }
    }
    let mut p = Parser { text: rest.as_bytes(), pos: 0 };
    let name = p.name()?;
    if p.pos == rest.len() { return Some(name); }
    // Bare function type: parameter types (template functions carry a
    // return type first upstream; not distinguished in this subset).
    let mut params = Vec::new();
    while p.pos < rest.len() {
        params.push(p.ty()?);
    }
    if params.len() == 1 && params[0] == "void" { params.clear(); }
    // Member cv/ref qualifiers belong after the parameter list.
    let (base, quals) = [" const", " volatile", " &&", " &"].iter()
        .find_map(|q| name.strip_suffix(q).map(|b| (b.to_string(), *q)))
        .unwrap_or((name, ""));
    Some(format!("{base}({}){quals}", params.join(", ")))
}
/// Buffer form matching demangle.h contract.
pub fn demangle_into(mangled: &str, out: &mut [u8]) -> bool {
    match demangle(mangled) {
        Some(text) if text.len() + 1 <= out.len() => {
            out[..text.len()].copy_from_slice(text.as_bytes());
            out[text.len()] = 0;
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plain_and_args() {
        assert_eq!(demangle("_Z3foov").unwrap(), "foo()");
        assert_eq!(demangle("_Z3fooic").unwrap(), "foo(int, char)");
        assert_eq!(demangle("_Z3foo").unwrap(), "foo");
        assert_eq!(demangle("foo"), None);
    }
    #[test]
    fn nested_ctor_dtor() {
        assert_eq!(demangle("_ZN3Bar3bazEd").unwrap(), "Bar::baz(double)");
        assert_eq!(demangle("_ZN3BarC1Ev").unwrap(), "Bar::Bar()");
        assert_eq!(demangle("_ZN3BarD1Ev").unwrap(), "Bar::~Bar()");
        assert_eq!(demangle("_ZNK3Bar3getEv").unwrap(), "Bar::get() const");
    }
    #[test]
    fn templates_and_types() {
        assert_eq!(demangle("_Z3maxIiET_S0_S0_"), None); // S0_ unported, honest None
        assert_eq!(demangle("_ZNSt6vectorIiE9push_backERKi").unwrap(),
                   "std::vector<int>::push_back(int const&)");
        assert_eq!(demangle("_Z1fPKc").unwrap(), "f(char const*)");
        assert_eq!(demangle("_ZTV3Bar").unwrap(), "vtable for Bar");
    }
    #[test]
    fn operators_and_clone() {
        assert_eq!(demangle("_ZN3BarplERKS_"), None); // S_ unported
        assert_eq!(demangle("_Zplii").unwrap(), "operator+(int, int)");
        assert_eq!(demangle("_Z3foov.isra.0").unwrap(), "foo()");
    }
}
