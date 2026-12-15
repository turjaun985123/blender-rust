//! Rust mirror of `extern/gflags/src/gflags/gflags_declare.h`.
//! Upstream: gflags 2.2.1, BSD-3-Clause, Copyright (c) 1999 Google Inc.
//! (Blender vendoring forces GFLAGS_IS_A_DLL off.) Declares flag types
//! and `DECLARE_<type>(name)` macros; here: typed value enum, a
//! declaration record per macro, and a registry resolving declarations
//! against definitions (the `fL<short>` namespaces become `FlagKind`).
pub const ORIGINAL_PATH: &str = "extern/gflags/src/gflags/gflags_declare.h";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written";
pub const GFLAGS_NAMESPACE: &str = "google";
pub const GFLAGS_IS_A_DLL: bool = false;
pub const fn gflags_dll_decl(is_msvc: bool) -> &'static str {
    if GFLAGS_IS_A_DLL && is_msvc { "__declspec(dllimport)" } else { "" } }
pub const fn gflags_dll_declare_flag(is_msvc: bool) -> &'static str { gflags_dll_decl(is_msvc) }

pub type Int32 = i32; pub type Uint32 = u32;
pub type Int64 = i64; pub type Uint64 = u64;
/// `fLS::clstring` — saved meaning of `std::string` at include time.
pub type ClString = String;

/// Flag kinds behind DECLARE_bool/int32/uint32/int64/uint64/double/string.
/// `short_tag` is the `fL<shorttype>` namespace suffix (B/I/U/I64/U64/D/S).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FlagKind { Bool, Int32, Uint32, Int64, Uint64, Double, String }
impl FlagKind {
    pub fn short_tag(self) -> &'static str { match self {
        Self::Bool => "B", Self::Int32 => "I", Self::Uint32 => "U",
        Self::Int64 => "I64", Self::Uint64 => "U64", Self::Double => "D",
        Self::String => "S" } }
    pub fn type_name(self) -> &'static str { match self {
        Self::Bool => "bool", Self::Int32 => "int32", Self::Uint32 => "uint32",
        Self::Int64 => "int64", Self::Uint64 => "uint64",
        Self::Double => "double", Self::String => "string" } }
    pub fn from_type_name(s: &str) -> Option<Self> { Some(match s {
        "bool" => Self::Bool, "int32" => Self::Int32, "uint32" => Self::Uint32,
        "int64" => Self::Int64, "uint64" => Self::Uint64,
        "double" => Self::Double, "string" => Self::String, _ => return None }) }
}
#[derive(Debug, Clone, PartialEq)]
pub enum FlagValue { Bool(bool), Int32(Int32), Uint32(Uint32),
    Int64(Int64), Uint64(Uint64), Double(f64), String(ClString) }
impl FlagValue {
    pub fn kind(&self) -> FlagKind { match self {
        Self::Bool(_) => FlagKind::Bool, Self::Int32(_) => FlagKind::Int32,
        Self::Uint32(_) => FlagKind::Uint32, Self::Int64(_) => FlagKind::Int64,
        Self::Uint64(_) => FlagKind::Uint64, Self::Double(_) => FlagKind::Double,
        Self::String(_) => FlagKind::String } }
    /// Parse a command-line textual value for this kind (gflags accepts
    /// true/false/1/0/t/f/y/n/yes/no for bools, case-insensitive).
    pub fn parse(kind: FlagKind, text: &str) -> Result<Self, String> {
        let bad = || format!("invalid {} value: {text:?}", kind.type_name());
        Ok(match kind {
            FlagKind::Bool => Self::Bool(match text.to_ascii_lowercase().as_str() {
                "true"|"1"|"t"|"y"|"yes" => true,
                "false"|"0"|"f"|"n"|"no" => false, _ => return Err(bad()) }),
            FlagKind::Int32 => Self::Int32(text.parse().map_err(|_| bad())?),
            FlagKind::Uint32 => Self::Uint32(text.parse().map_err(|_| bad())?),
            FlagKind::Int64 => Self::Int64(text.parse().map_err(|_| bad())?),
            FlagKind::Uint64 => Self::Uint64(text.parse().map_err(|_| bad())?),
            FlagKind::Double => Self::Double(text.parse().map_err(|_| bad())?),
            FlagKind::String => Self::String(text.to_string()),
        })
    }
    pub fn to_text(&self) -> String { match self {
        Self::Bool(v) => v.to_string(), Self::Int32(v) => v.to_string(),
        Self::Uint32(v) => v.to_string(), Self::Int64(v) => v.to_string(),
        Self::Uint64(v) => v.to_string(), Self::Double(v) => v.to_string(),
        Self::String(v) => v.clone() } }
}
/// One `DECLARE_<kind>(name)` expansion: extern `FLAGS_<name>` living in
/// namespace `fL<tag>` (string flags are references, hence `by_ref`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlagDeclaration { pub name: String, pub kind: FlagKind }
impl FlagDeclaration {
    pub fn new(kind: FlagKind, name: &str) -> Self {
        Self { name: name.to_string(), kind } }
    pub fn symbol(&self) -> String { format!("FLAGS_{}", self.name) }
    pub fn namespace(&self) -> String { format!("fL{}", self.kind.short_tag()) }
    pub fn by_ref(&self) -> bool { self.kind == FlagKind::String }
    pub fn cpp_expansion(&self) -> String {
        if self.by_ref() {
            format!("namespace fLS {{ extern {}::clstring& {}; }} using fLS::{};",
                    "fLS", self.symbol(), self.symbol())
        } else {
            format!("namespace {} {{ extern {} {}; }} using {}::{};",
                    self.namespace(), self.kind.type_name(), self.symbol(),
                    self.namespace(), self.symbol())
        }
    }
}
macro_rules! declare_ctor { ($fn_name:ident, $kind:expr) => {
    pub fn $fn_name(name: &str) -> FlagDeclaration { FlagDeclaration::new($kind, name) } } }
declare_ctor!(declare_bool, FlagKind::Bool);
declare_ctor!(declare_int32, FlagKind::Int32);
declare_ctor!(declare_uint32, FlagKind::Uint32);
declare_ctor!(declare_int64, FlagKind::Int64);
declare_ctor!(declare_uint64, FlagKind::Uint64);
declare_ctor!(declare_double, FlagKind::Double);
declare_ctor!(declare_string, FlagKind::String);

/// Registry pairing declarations with definitions; a declaration whose
/// kind disagrees with its definition is a link-time error in C++ and
/// a reported mismatch here.
#[derive(Debug, Default)]
pub struct DeclarationRegistry {
    declarations: Vec<FlagDeclaration>,
    definitions: Vec<(String, FlagValue)>,
}
impl DeclarationRegistry {
    pub fn new() -> Self { Self::default() }
    pub fn declare(&mut self, d: FlagDeclaration) { self.declarations.push(d); }
    pub fn define(&mut self, name: &str, value: FlagValue) {
        self.definitions.push((name.to_string(), value)); }
    pub fn resolve(&self, name: &str) -> Result<&FlagValue, String> {
        let decl = self.declarations.iter().find(|d| d.name == name);
        let def = self.definitions.iter().find(|(n, _)| n == name)
            .map(|(_, v)| v).ok_or_else(|| format!("FLAGS_{name} declared but not defined"))?;
        if let Some(d) = decl {
            if d.kind != def.kind() {
                return Err(format!("FLAGS_{name}: declared {} but defined {}",
                    d.kind.type_name(), def.kind().type_name()));
            }
        }
        Ok(def)
    }
    pub fn unresolved(&self) -> Vec<&str> {
        self.declarations.iter()
            .filter(|d| !self.definitions.iter().any(|(n, _)| n == &d.name))
            .map(|d| d.name.as_str()).collect() }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn declare_and_resolve() {
        let mut r = DeclarationRegistry::new();
        r.declare(declare_int32("port")); r.declare(declare_string("host"));
        r.define("port", FlagValue::parse(FlagKind::Int32, "8080").unwrap());
        assert_eq!(r.resolve("port").unwrap().to_text(), "8080");
        assert_eq!(r.unresolved(), vec!["host"]);
        assert!(declare_string("host").by_ref());
        assert_eq!(FlagValue::parse(FlagKind::Bool, "yes").unwrap(), FlagValue::Bool(true)); } }
