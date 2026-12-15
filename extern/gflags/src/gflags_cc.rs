//! gflags core: registry, argv parsing, flag files, env expansion.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/gflags/src/gflags.cc";
pub const ORIGINAL_LINES: u32 = 2050;
pub const STATUS: &str = "written-partial: flagfile/fromenv expansion, undefok, recursive flag-file includes and exit-on-error reporting simplified to Result returns";

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlagValueKind { Bool, Int32, Uint32, Int64, Uint64, Double, String }
impl FlagValueKind {
    pub fn type_name(self) -> &'static str {
        match self { Self::Bool=>"bool", Self::Int32=>"int32", Self::Uint32=>"uint32",
            Self::Int64=>"int64", Self::Uint64=>"uint64", Self::Double=>"double", Self::String=>"string" }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum FlagValue { Bool(bool), Int32(i32), Uint32(u32), Int64(i64), Uint64(u64), Double(f64), Str(String) }
impl FlagValue {
    pub fn kind(&self) -> FlagValueKind {
        match self { Self::Bool(_)=>FlagValueKind::Bool, Self::Int32(_)=>FlagValueKind::Int32,
            Self::Uint32(_)=>FlagValueKind::Uint32, Self::Int64(_)=>FlagValueKind::Int64,
            Self::Uint64(_)=>FlagValueKind::Uint64, Self::Double(_)=>FlagValueKind::Double,
            Self::Str(_)=>FlagValueKind::String }
    }
    pub fn to_string_value(&self) -> String {
        match self { Self::Bool(v)=>v.to_string(), Self::Int32(v)=>v.to_string(),
            Self::Uint32(v)=>v.to_string(), Self::Int64(v)=>v.to_string(),
            Self::Uint64(v)=>v.to_string(), Self::Double(v)=>format!("{v}"), Self::Str(v)=>v.clone() }
    }
    /// Parse `text` as this value's kind (upstream FlagValue::ParseFrom).
    pub fn parse_from(&mut self, text: &str) -> Result<(), String> {
        let bad = || format!("invalid value '{text}' for {}", self.kind().type_name());
        *self = match self {
            Self::Bool(_) => Self::Bool(parse_bool(text).ok_or_else(bad)?),
            Self::Int32(_) => Self::Int32(text.parse().map_err(|_| bad())?),
            Self::Uint32(_) => Self::Uint32(parse_uint(text).filter(|v| *v <= u32::MAX as u64).ok_or_else(bad)? as u32),
            Self::Int64(_) => Self::Int64(text.parse().map_err(|_| bad())?),
            Self::Uint64(_) => Self::Uint64(parse_uint(text).ok_or_else(bad)?),
            Self::Double(_) => Self::Double(text.parse().map_err(|_| bad())?),
            Self::Str(_) => Self::Str(text.to_string()),
        };
        Ok(())
    }
}
pub fn parse_bool(text: &str) -> Option<bool> {
    match text.to_ascii_lowercase().as_str() {
        "1"|"t"|"true"|"y"|"yes" => Some(true),
        "0"|"f"|"false"|"n"|"no" => Some(false),
        _ => None,
    }
}
fn parse_uint(text: &str) -> Option<u64> {
    if let Some(h) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).ok()
    } else if let Some(o) = text.strip_prefix('0').filter(|r| r.len() > 1 && r.bytes().all(|b| b.is_ascii_digit())) {
        u64::from_str_radix(o, 8).ok()
    } else { text.parse().ok() }
}

#[derive(Clone, Debug)]
pub struct CommandLineFlag {
    pub name: String,
    pub help: String,
    pub filename: String,
    pub value: FlagValue,
    pub default_value: FlagValue,
    pub modified: bool,
    pub validator: Option<fn(&str, &FlagValue) -> bool>,
}
impl CommandLineFlag {
    pub fn new(name: &str, help: &str, filename: &str, default: FlagValue) -> Self {
        Self { name: name.into(), help: help.into(), filename: filename.into(),
               value: default.clone(), default_value: default, modified: false, validator: None }
    }
    pub fn set(&mut self, text: &str) -> Result<String, String> {
        let old = self.value.to_string_value();
        let mut next = self.value.clone();
        next.parse_from(text)?;
        if let Some(v) = self.validator {
            if !v(&self.name, &next) { return Err(format!("validation failed for --{}", self.name)); }
        }
        self.value = next; self.modified = true;
        Ok(old)
    }
    pub fn is_default(&self) -> bool { !self.modified }
}

#[derive(Clone, Debug, Default)]
pub struct FlagRegistry {
    flags: BTreeMap<String, CommandLineFlag>,
    pub argv: Vec<String>,
    pub usage: String,
    pub version: String,
    pub undefok: Vec<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ParseOutcome { pub remaining: Vec<String>, pub errors: Vec<String>, pub set_count: usize }

impl FlagRegistry {
    pub fn new() -> Self {
        let mut r = Self::default();
        // Built-in flags defined at the top of upstream gflags.cc.
        r.define(CommandLineFlag::new("flagfile", "load flags from file", "gflags.cc", FlagValue::Str(String::new())));
        r.define(CommandLineFlag::new("fromenv", "set flags from the environment", "gflags.cc", FlagValue::Str(String::new())));
        r.define(CommandLineFlag::new("tryfromenv", "set flags from the environment if present", "gflags.cc", FlagValue::Str(String::new())));
        r.define(CommandLineFlag::new("undefok", "comma-separated list of flag names that it is okay to specify on the command line even if the program does not define a flag with that name", "gflags.cc", FlagValue::Str(String::new())));
        r
    }
    pub fn define(&mut self, flag: CommandLineFlag) { self.flags.insert(flag.name.clone(), flag); }
    pub fn get(&self, name: &str) -> Option<&CommandLineFlag> { self.flags.get(name) }
    pub fn all(&self) -> Vec<&CommandLineFlag> { self.flags.values().collect() }
    pub fn set_option(&mut self, name: &str, value: &str) -> Result<String, String> {
        match self.flags.get_mut(name) {
            Some(f) => f.set(value),
            None if self.undefok.iter().any(|u| u == name) => Ok(String::new()),
            None => Err(format!("unknown flag --{name}")),
        }
    }
    /// Look up with '-'/'_' equivalence, as upstream does for flag names.
    fn lookup_mut(&mut self, name: &str) -> Option<&mut CommandLineFlag> {
        if self.flags.contains_key(name) { return self.flags.get_mut(name); }
        let alt = name.replace('-', "_");
        self.flags.get_mut(&alt)
    }
    /// Parse argv[1..]; recognised flags are consumed when `remove_flags`,
    /// everything after `--` is positional. Bool flags accept
    /// --flag, --noflag, --flag=true; others --flag=value or --flag value.
    pub fn parse(&mut self, argv: &[String], remove_flags: bool) -> ParseOutcome {
        self.argv = argv.to_vec();
        let mut remaining = Vec::new();
        if !argv.is_empty() { remaining.push(argv[0].clone()); }
        let mut errors = Vec::new();
        let mut set_count = 0usize;
        let mut i = 1;
        let mut positional_only = false;
        while i < argv.len() {
            let arg = &argv[i];
            if positional_only || !arg.starts_with('-') || arg == "-" {
                remaining.push(arg.clone()); i += 1; continue;
            }
            if arg == "--" { positional_only = true; i += 1; continue; }
            let body = arg.trim_start_matches('-');
            let (raw_name, inline_val) = match body.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (body, None),
            };
            // --no<flag> negation for bools.
            let neg_target = raw_name.strip_prefix("no").filter(|rest| {
                matches!(self.flags.get(*rest).map(|f| &f.value), Some(FlagValue::Bool(_)))
            });
            let (name, negated) = if self.lookup_mut(raw_name).is_none() {
                match neg_target { Some(rest) => (rest, true), None => (raw_name, false) }
            } else { (raw_name, false) };
            let is_bool = matches!(self.flags.get(name).map(|f| &f.value), Some(FlagValue::Bool(_)));
            if self.flags.contains_key(name) || self.flags.contains_key(&name.replace('-', "_")) {
                let value = if negated && inline_val.is_none() {
                    "false".to_string()
                } else if let Some(v) = inline_val {
                    v
                } else if is_bool {
                    "true".to_string()
                } else if i + 1 < argv.len() {
                    i += 1; argv[i].clone()
                } else {
                    errors.push(format!("flag --{name} requires a value")); i += 1; continue;
                };
                match self.lookup_mut(name).map(|f| f.set(&value)) {
                    Some(Ok(_)) => set_count += 1,
                    Some(Err(e)) => errors.push(e),
                    None => errors.push(format!("unknown flag --{name}")),
                }
                if !remove_flags { remaining.push(arg.clone()); }
            } else if self.undefok.iter().any(|u| u == raw_name) {
                if !remove_flags { remaining.push(arg.clone()); }
            } else {
                errors.push(format!("unknown flag --{raw_name}"));
                if !remove_flags { remaining.push(arg.clone()); }
            }
            i += 1;
        }
        ParseOutcome { remaining, errors, set_count }
    }
    /// Apply `name=value` lines (flagfile format; '#' comments, blanks skip).
    pub fn read_from_flags_text(&mut self, text: &str) -> Vec<String> {
        let mut errors = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            let line = line.trim_start_matches('-');
            match line.split_once('=') {
                Some((n, v)) => if let Err(e) = self.set_option(n.trim(), v.trim()) { errors.push(e); },
                None => if let Err(e) = self.set_option(line, "true") { errors.push(e); },
            }
        }
        errors
    }
    pub fn flags_into_string(&self) -> String {
        self.flags.values().map(|f| format!("--{}={}\n", f.name, f.value.to_string_value())).collect()
    }
    /// Set named flags from environment variables FLAGS_<name> style:
    /// upstream uses the flag name itself as the variable name.
    pub fn set_from_env(&mut self, names: &[&str], required: bool) -> Vec<String> {
        let mut errors = Vec::new();
        for name in names {
            match std::env::var(name) {
                Ok(v) => if let Err(e) = self.set_option(name, &v) { errors.push(e); },
                Err(_) if required => errors.push(format!("environment variable {name} not set")),
                Err(_) => {}
            }
        }
        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reg() -> FlagRegistry {
        let mut r = FlagRegistry::new();
        r.define(CommandLineFlag::new("count", "n", "t.cc", FlagValue::Int32(1)));
        r.define(CommandLineFlag::new("verbose", "v", "t.cc", FlagValue::Bool(false)));
        r.define(CommandLineFlag::new("name", "s", "t.cc", FlagValue::Str("x".into())));
        r
    }
    #[test]
    fn parse_forms() {
        let mut r = reg();
        let argv: Vec<String> = ["prog", "--count=5", "--verbose", "--noname", "pos", "--", "--count=9"]
            .iter().map(|s| s.to_string()).collect();
        // --noname is not a bool negation target error path: name is string.
        let out = r.parse(&argv, true);
        assert_eq!(r.get("count").unwrap().value, FlagValue::Int32(5));
        assert_eq!(r.get("verbose").unwrap().value, FlagValue::Bool(true));
        assert_eq!(out.remaining, vec!["prog", "pos", "--count=9"]);
        assert_eq!(out.errors.len(), 1);
    }
    #[test]
    fn negation_and_space_value() {
        let mut r = reg();
        let argv: Vec<String> = ["p", "--noverbose", "--name", "hello"].iter().map(|s| s.to_string()).collect();
        let out = r.parse(&argv, true);
        assert!(out.errors.is_empty());
        assert_eq!(r.get("name").unwrap().value, FlagValue::Str("hello".into()));
    }
    #[test]
    fn flagfile_text() {
        let mut r = reg();
        let errs = r.read_from_flags_text("# c\n--count=8\nverbose=true\nbogus=1\n");
        assert_eq!(errs.len(), 1);
        assert_eq!(r.get("count").unwrap().value, FlagValue::Int32(8));
    }
}
