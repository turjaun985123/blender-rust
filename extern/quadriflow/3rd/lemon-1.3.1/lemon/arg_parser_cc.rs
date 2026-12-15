//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/arg_parser.cc`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Implementation side of ArgParser: option registration storage,
//! `parse` loop, mandatory/group checking, usage/help formatting and
//! the unknown-option / requires-value diagnostics, over plain specs.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/arg_parser.cc";
pub const ORIGINAL_LINES: u32 = 473;
pub const STATUS: &str = "written-partial: exit(1) on problems and void* func callbacks replaced by Result and a help flag; heap-owned option values replaced by enum storage";
use std::collections::BTreeMap;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason { Help, UnknownOpt, InvalidOpt }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArgParserException { reason: Reason }
impl ArgParserException {
    pub fn new(reason: Reason) -> Self { Self { reason } }
    pub fn reason(&self) -> Reason { self.reason }
}
impl std::fmt::Display for ArgParserException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self.reason {
            Reason::Help => "lemon::ArgParseException: ask for help",
            Reason::UnknownOpt => "lemon::ArgParseException: unknown option",
            Reason::InvalidOpt => "lemon::ArgParseException: invalid combination of options",
        })
    }
}
impl std::error::Error for ArgParserException {}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptType { Unknown, Bool, String, Double, Integer, Func }
#[derive(Debug, Clone, PartialEq)]
pub enum OptValue { Bool(bool), String(String), Double(f64), Integer(i32), Func, None }
#[derive(Debug, Clone)]
pub struct ParData {
    pub value: OptValue,
    pub help: String,
    pub mandatory: bool,
    pub opt_type: OptType,
    pub set: bool,
    pub ingroup: bool,
    pub has_syn: bool,
    pub syn: bool,
}
impl Default for ParData {
    fn default() -> Self {
        Self { value: OptValue::None, help: String::new(), mandatory: false,
               opt_type: OptType::Unknown, set: false, ingroup: false,
               has_syn: false, syn: false }
    }
}
#[derive(Debug, Clone, Default)]
pub struct GroupData { pub opts: Vec<String>, pub only_one: bool, pub mandatory: bool }
#[derive(Debug, Clone)]
pub struct OtherArg { pub name: String, pub help: String }

/// Parser state corresponding to the .cc translation unit's methods.
#[derive(Debug, Clone)]
pub struct ArgParserImpl {
    pub command_name: String,
    pub opts: BTreeMap<String, ParData>,
    pub groups: BTreeMap<String, GroupData>,
    pub others_help: Vec<OtherArg>,
    pub file_args: Vec<String>,
    pub exit_on_problems: bool,
    pub help_requested: bool,
}
impl ArgParserImpl {
    /// Constructor: registers `-help` with synonyms `help` and `h`.
    pub fn new(argv0: &str) -> Self {
        let mut p = Self { command_name: argv0.to_string(), opts: BTreeMap::new(),
                           groups: BTreeMap::new(), others_help: Vec::new(),
                           file_args: Vec::new(), exit_on_problems: true,
                           help_requested: false };
        p.func_option("-help", "Print a short help message");
        p.synonym("help", "-help");
        p.synonym("h", "-help");
        p
    }
    fn insert(&mut self, name: &str, help: &str, value: OptValue,
              opt_type: OptType, mandatory: bool) {
        self.opts.insert(name.to_string(), ParData {
            value, help: help.to_string(), mandatory, opt_type, ..Default::default()
        });
    }
    pub fn int_option(&mut self, name: &str, help: &str, value: i32, obl: bool) {
        self.insert(name, help, OptValue::Integer(value), OptType::Integer, obl);
    }
    pub fn double_option(&mut self, name: &str, help: &str, value: f64, obl: bool) {
        self.insert(name, help, OptValue::Double(value), OptType::Double, obl);
    }
    pub fn bool_option(&mut self, name: &str, help: &str, value: bool, obl: bool) {
        self.insert(name, help, OptValue::Bool(value), OptType::Bool, obl);
    }
    pub fn string_option(&mut self, name: &str, help: &str, value: &str, obl: bool) {
        self.insert(name, help, OptValue::String(value.to_string()), OptType::String, obl);
    }
    /// refOption overloads (bool reference is reset to false).
    pub fn ref_option_int(&mut self, n: &str, h: &str, v: i32, o: bool) { self.int_option(n, h, v, o); }
    pub fn ref_option_double(&mut self, n: &str, h: &str, v: f64, o: bool) { self.double_option(n, h, v, o); }
    pub fn ref_option_bool(&mut self, n: &str, h: &str, _v: bool, o: bool) { self.bool_option(n, h, false, o); }
    pub fn ref_option_string(&mut self, n: &str, h: &str, v: &str, o: bool) { self.string_option(n, h, v, o); }
    pub fn func_option(&mut self, name: &str, help: &str) {
        self.insert(name, help, OptValue::Func, OptType::Func, false);
    }
    pub fn option_group(&mut self, group: &str, opt: &str) {
        let data = self.opts.get_mut(opt)
            .unwrap_or_else(|| panic!("Unknown option: '{opt}'"));
        assert!(!data.ingroup, "Option already in option group: '{opt}'");
        data.ingroup = true;
        self.groups.entry(group.to_string()).or_default().opts.push(opt.to_string());
    }
    pub fn only_one_group(&mut self, group: &str) {
        self.groups.entry(group.to_string()).or_default().only_one = true;
    }
    pub fn mandatory_group(&mut self, group: &str) {
        self.groups.entry(group.to_string()).or_default().mandatory = true;
    }
    pub fn synonym(&mut self, syn: &str, opt: &str) {
        assert!(self.opts.contains_key(opt), "Unknown option: '{opt}'");
        assert!(!self.opts.contains_key(syn), "Option already used: '{syn}'");
        self.opts.get_mut(opt).unwrap().has_syn = true;
        self.opts.insert(syn.to_string(), ParData {
            help: opt.to_string(), syn: true, ..Default::default()
        });
    }
    pub fn other(&mut self, name: &str, help: &str) {
        self.others_help.push(OtherArg { name: name.to_string(), help: help.to_string() });
    }
    /// `show(os, opt)`: `-name|-syn int|num|str`.
    pub fn show_opt(&self, name: &str) -> String {
        let data = &self.opts[name];
        let mut s = format!("-{name}");
        if data.has_syn {
            for (syn, d) in &self.opts {
                if d.syn && d.help == name { s.push_str(&format!("|-{syn}")); }
            }
        }
        s.push_str(match data.opt_type {
            OptType::String => " str",
            OptType::Integer => " int",
            OptType::Double => " num",
            _ => "",
        });
        s
    }
    pub fn show_group(&self, group: &str) -> String {
        self.groups[group].opts.iter().map(|o| self.show_opt(o))
            .collect::<Vec<_>>().join("|")
    }
    pub fn show_help_opt(&self, name: &str) -> String {
        let data = &self.opts[name];
        if data.help.is_empty() || data.syn { return String::new(); }
        format!("  {}\n     {}\n", self.show_opt(name), data.help)
    }
    pub fn show_help_other(&self, other: &OtherArg) -> String {
        if other.help.is_empty() { String::new() }
        else { format!("  {}\n     {}\n", other.name, other.help) }
    }
    /// Usage line wrapped at 77 columns, 4-space continuation indent.
    pub fn short_help(&self) -> String {
        const LINE_LEN: usize = 77;
        let indent = "    ";
        let mut out = format!("Usage:\n  {}", self.command_name);
        let mut pos = self.command_name.len() + 2;
        let mut chunks: Vec<String> = Vec::new();
        for (name, group) in &self.groups {
            let inner = self.show_group(name);
            chunks.push(if group.mandatory { format!(" {inner}") }
                        else { format!(" [{inner}]") });
        }
        for (name, data) in &self.opts {
            if !data.ingroup && !data.syn {
                chunks.push(if data.mandatory { format!(" {}", self.show_opt(name)) }
                            else { format!(" [{}]", self.show_opt(name)) });
            }
        }
        for other in &self.others_help { chunks.push(format!(" {}", other.name)); }
        for chunk in chunks {
            if pos + chunk.len() > LINE_LEN {
                out.push('\n');
                out.push_str(indent);
                pos = indent.len();
            }
            pos += chunk.len();
            out.push_str(&chunk);
        }
        out.push('\n');
        out
    }
    pub fn help_text(&self) -> String {
        let mut out = self.short_help();
        out.push_str("Where:\n");
        for other in &self.others_help { out.push_str(&self.show_help_other(other)); }
        for name in self.opts.keys() { out.push_str(&self.show_help_opt(name)); }
        out
    }
    pub fn unknown_opt(&self, arg: &str) -> ArgParserException {
        eprintln!("\nUnknown option: {arg}\n\nType '{} --help' to obtain a short summary on the usage.\n",
                  self.command_name);
        ArgParserException::new(Reason::UnknownOpt)
    }
    pub fn requires_value(&self, arg: &str, t: OptType) -> ArgParserException {
        let kind = match t {
            OptType::String => " string",
            OptType::Integer => "n integer",
            OptType::Double => " floating point",
            _ => "",
        };
        eprintln!("Argument '{arg}' requires a{kind} value\n");
        eprint!("{}", self.help_text());
        ArgParserException::new(Reason::Help)
    }
    pub fn check_mandatories(&self) -> Result<(), ArgParserException> {
        let mut ok = true;
        let mut out = String::new();
        for (name, data) in &self.opts {
            if data.mandatory && !data.set {
                if ok {
                    out.push_str(&format!(
                        "{}: The following mandatory arguments are missing.\n",
                        self.command_name));
                }
                ok = false;
                out.push_str(&self.show_help_opt(name));
            }
        }
        for group in self.groups.values() {
            if group.mandatory || group.only_one {
                let set = group.opts.iter()
                    .filter(|o| self.opts.get(*o).map(|d| d.set).unwrap_or(false))
                    .count();
                if group.mandatory && set == 0 {
                    out.push_str(&format!(
                        "{}: At least one of the following arguments is mandatory.\n",
                        self.command_name));
                    ok = false;
                    for o in &group.opts { out.push_str(&self.show_help_opt(o)); }
                }
                if group.only_one && set > 1 {
                    out.push_str(&format!(
                        "{}: At most one of the following arguments can be given.\n",
                        self.command_name));
                    ok = false;
                    for o in &group.opts { out.push_str(&self.show_help_opt(o)); }
                }
            }
        }
        if ok { Ok(()) } else {
            eprint!("{out}\nType '{} --help' to obtain a short summary on the usage.\n\n",
                    self.command_name);
            Err(ArgParserException::new(Reason::InvalidOpt))
        }
    }
    /// The `parse` loop over argv[1..].
    pub fn parse(&mut self, argv: &[String]) -> Result<(), ArgParserException> {
        let mut ar = 1;
        while ar < argv.len() {
            let arg = argv[ar].clone();
            if !arg.starts_with('-') || arg.len() == 1 {
                self.file_args.push(arg);
            } else {
                let key = &arg[1..];
                let target = match self.opts.get(key) {
                    None => return Err(self.unknown_opt(&arg)),
                    Some(d) if d.syn => d.help.clone(),
                    Some(_) => key.to_string(),
                };
                let opt_type = self.opts[&target].opt_type;
                match opt_type {
                    OptType::Bool => {
                        self.opts.get_mut(&target).unwrap().value = OptValue::Bool(true);
                    }
                    OptType::Func => {
                        if target == "-help" { self.help_requested = true; }
                        eprint!("{}", self.help_text());
                        return Err(ArgParserException::new(Reason::Help));
                    }
                    _ => {
                        ar += 1;
                        if ar >= argv.len() {
                            return Err(self.requires_value(&arg, opt_type));
                        }
                        let val = &argv[ar];
                        let parsed = match opt_type {
                            OptType::String => Some(OptValue::String(val.clone())),
                            // istringstream >> int, requiring full consumption
                            OptType::Integer => val.parse::<i32>().ok().map(OptValue::Integer),
                            OptType::Double => val.parse::<f64>().ok().map(OptValue::Double),
                            _ => None,
                        };
                        match parsed {
                            Some(v) => self.opts.get_mut(&target).unwrap().value = v,
                            None => return Err(self.requires_value(&arg, opt_type)),
                        }
                    }
                }
                self.opts.get_mut(&target).unwrap().set = true;
            }
            ar += 1;
        }
        self.check_mandatories()
    }
    pub fn given(&self, op: &str) -> bool {
        self.opts.get(op).map(|d| d.set).unwrap_or(false)
    }
    pub fn value(&self, op: &str) -> Option<&OptValue> {
        let data = self.opts.get(op)?;
        if data.syn { self.opts.get(&data.help).map(|d| &d.value) }
        else { Some(&data.value) }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| s.to_string()).collect()
    }
    #[test]
    fn parse_and_format() {
        let mut p = ArgParserImpl::new("prog");
        p.int_option("n", "count", 0, false);
        p.bool_option("verbose", "loud", false, false);
        p.synonym("v", "verbose");
        p.other("FILE", "input file");
        p.parse(&argv(&["prog", "-n", "3", "-v", "in.txt"])).unwrap();
        assert_eq!(p.value("n"), Some(&OptValue::Integer(3)));
        assert_eq!(p.value("verbose"), Some(&OptValue::Bool(true)));
        assert_eq!(p.file_args, vec!["in.txt".to_string()]);
        assert!(p.short_help().starts_with("Usage:\n  prog"));
        assert!(p.help_text().contains("-verbose|-v"));
        assert!(p.help_text().contains("input file"));
    }
    #[test]
    fn errors() {
        let mut p = ArgParserImpl::new("prog");
        assert_eq!(p.parse(&argv(&["prog", "-zz"])).unwrap_err().reason(),
                   Reason::UnknownOpt);
        let mut p = ArgParserImpl::new("prog");
        p.int_option("n", "count", 0, false);
        assert_eq!(p.parse(&argv(&["prog", "-n"])).unwrap_err().reason(), Reason::Help);
        let mut p = ArgParserImpl::new("prog");
        p.bool_option("a", "", false, false);
        p.bool_option("b", "", false, false);
        p.option_group("g", "a");
        p.option_group("g", "b");
        p.mandatory_group("g");
        assert_eq!(p.parse(&argv(&["prog"])).unwrap_err().reason(), Reason::InvalidOpt);
        let mut p = ArgParserImpl::new("prog");
        assert_eq!(p.parse(&argv(&["prog", "-h"])).unwrap_err().reason(), Reason::Help);
        assert!(p.help_requested);
    }
}
