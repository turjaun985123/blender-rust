//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/arg_parser.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Command-line parser: typed options (`-name value`), bool flags,
//! synonyms, option groups (only-one / mandatory), mandatory options,
//! positional file args, `-help`/`-h`/`--help` handling.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/arg_parser.h";
pub const ORIGINAL_LINES: u32 = 440;
pub const STATUS: &str = "written-partial: refOption external references and funcOption void* callback replaced by stored values and a help flag; exit-on-problems replaced by Result (throwOnProblems)";
use std::collections::BTreeMap;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason { Help, UnknownOpt, InvalidOpt }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArgParserException { reason: Reason }
impl ArgParserException {
    pub fn new(reason: Reason) -> Self { Self { reason } }
    pub fn reason(&self) -> Reason { self.reason }
    pub fn what(&self) -> &'static str {
        match self.reason {
            Reason::Help => "lemon::ArgParseException: ask for help",
            Reason::UnknownOpt => "lemon::ArgParseException: unknown option",
            Reason::InvalidOpt => "lemon::ArgParseException: invalid combination of options",
        }
    }
}
impl std::fmt::Display for ArgParserException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.what())
    }
}
impl std::error::Error for ArgParserException {}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum OptType { Unknown = 0, Bool = 1, String = 2, Double = 3, Integer = 4, Func = 5 }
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
pub struct GroupData {
    pub opts: Vec<String>,
    pub only_one: bool,
    pub mandatory: bool,
}
#[derive(Debug, Clone)]
pub struct OtherArg { pub name: String, pub help: String }

#[derive(Debug, Clone)]
pub struct ArgParser {
    argv: Vec<String>,
    command_name: String,
    opts: BTreeMap<String, ParData>,
    groups: BTreeMap<String, GroupData>,
    others_help: Vec<OtherArg>,
    file_args: Vec<String>,
    exit_on_problems: bool,
    pub help_requested: bool,
}
impl ArgParser {
    pub fn new(argv: Vec<String>) -> Self {
        let command_name = argv.first().cloned().unwrap_or_default();
        let mut p = Self { argv, command_name, opts: BTreeMap::new(),
                           groups: BTreeMap::new(), others_help: Vec::new(),
                           file_args: Vec::new(), exit_on_problems: true,
                           help_requested: false };
        p.func_option("-help", "Print a short help message");
        p.synonym("help", "-help");
        p.synonym("h", "-help");
        p
    }
    fn add(&mut self, name: &str, help: &str, value: OptValue,
           opt_type: OptType, mandatory: bool) -> &mut Self {
        self.opts.insert(name.to_string(), ParData {
            value, help: help.to_string(), mandatory, opt_type,
            ..Default::default()
        });
        self
    }
    pub fn int_option(&mut self, name: &str, help: &str, value: i32, obl: bool) -> &mut Self {
        self.add(name, help, OptValue::Integer(value), OptType::Integer, obl)
    }
    pub fn double_option(&mut self, name: &str, help: &str, value: f64, obl: bool) -> &mut Self {
        self.add(name, help, OptValue::Double(value), OptType::Double, obl)
    }
    pub fn bool_option(&mut self, name: &str, help: &str, value: bool, obl: bool) -> &mut Self {
        self.add(name, help, OptValue::Bool(value), OptType::Bool, obl)
    }
    pub fn string_option(&mut self, name: &str, help: &str, value: &str, obl: bool) -> &mut Self {
        self.add(name, help, OptValue::String(value.to_string()), OptType::String, obl)
    }
    /// `refOption` overloads: initial value taken by copy (bool refs
    /// are reset to false, as in the original); read back via getters.
    pub fn ref_option_int(&mut self, name: &str, help: &str, value: i32, obl: bool) -> &mut Self {
        self.int_option(name, help, value, obl)
    }
    pub fn ref_option_double(&mut self, name: &str, help: &str, value: f64, obl: bool) -> &mut Self {
        self.double_option(name, help, value, obl)
    }
    pub fn ref_option_bool(&mut self, name: &str, help: &str, _value: bool, obl: bool) -> &mut Self {
        self.bool_option(name, help, false, obl)
    }
    pub fn ref_option_string(&mut self, name: &str, help: &str, value: &str, obl: bool) -> &mut Self {
        self.string_option(name, help, value, obl)
    }
    pub fn func_option(&mut self, name: &str, help: &str) -> &mut Self {
        self.add(name, help, OptValue::Func, OptType::Func, false)
    }
    pub fn other(&mut self, name: &str, help: &str) -> &mut Self {
        self.others_help.push(OtherArg { name: name.to_string(), help: help.to_string() });
        self
    }
    pub fn option_group(&mut self, group: &str, opt: &str) -> &mut Self {
        let data = self.opts.get_mut(opt)
            .unwrap_or_else(|| panic!("Unknown option: '{opt}'"));
        assert!(!data.ingroup, "Option already in option group: '{opt}'");
        data.ingroup = true;
        self.groups.entry(group.to_string()).or_default().opts.push(opt.to_string());
        self
    }
    pub fn only_one_group(&mut self, group: &str) -> &mut Self {
        self.groups.entry(group.to_string()).or_default().only_one = true;
        self
    }
    pub fn mandatory_group(&mut self, group: &str) -> &mut Self {
        self.groups.entry(group.to_string()).or_default().mandatory = true;
        self
    }
    pub fn synonym(&mut self, syn: &str, opt: &str) -> &mut Self {
        assert!(self.opts.contains_key(opt), "Unknown option: '{opt}'");
        assert!(!self.opts.contains_key(syn), "Option already used: '{syn}'");
        self.opts.get_mut(opt).unwrap().has_syn = true;
        self.opts.insert(syn.to_string(), ParData {
            help: opt.to_string(), syn: true, ..Default::default()
        });
        self
    }
    pub fn command_name(&self) -> &str { &self.command_name }
    pub fn given(&self, op: &str) -> bool {
        self.opts.get(op).map(|d| d.set).unwrap_or(false)
    }
    pub fn files(&self) -> &[String] { &self.file_args }
    pub fn throw_on_problems(&mut self) -> &mut Self {
        self.exit_on_problems = false;
        self
    }
    fn resolve<'a>(&'a self, name: &str) -> Option<&'a ParData> {
        let data = self.opts.get(name)?;
        if data.syn { self.opts.get(&data.help) } else { Some(data) }
    }
    pub fn get_bool(&self, name: &str) -> bool {
        match &self.resolve(name).expect("unknown option").value {
            OptValue::Bool(b) => *b,
            _ => panic!("'{name}' is a bool option"),
        }
    }
    pub fn get_string(&self, name: &str) -> String {
        match &self.resolve(name).expect("unknown option").value {
            OptValue::String(s) => s.clone(),
            _ => panic!("'{name}' is a string option"),
        }
    }
    pub fn get_double(&self, name: &str) -> f64 {
        match &self.resolve(name).expect("unknown option").value {
            OptValue::Double(d) => *d,
            OptValue::Integer(i) => *i as f64,
            _ => panic!("'{name}' is a floating point option"),
        }
    }
    pub fn get_int(&self, name: &str) -> i32 {
        match &self.resolve(name).expect("unknown option").value {
            OptValue::Integer(i) => *i,
            _ => panic!("'{name}' is an integer option"),
        }
    }
    /// `operator[]` proxy (`RefType`).
    pub fn index<'a>(&'a self, name: &'a str) -> RefType<'a> {
        RefType { parser: self, name }
    }
    fn terminate(&self, reason: Reason) -> ArgParserException {
        ArgParserException::new(reason)
    }
    pub fn parse(&mut self) -> Result<&mut Self, ArgParserException> {
        let argv = self.argv.clone();
        let mut ar = 1;
        while ar < argv.len() {
            let arg = &argv[ar];
            if !arg.starts_with('-') || arg.len() == 1 {
                self.file_args.push(arg.clone());
            } else {
                let key = &arg[1..];
                let target = match self.opts.get(key) {
                    None => {
                        eprintln!("\nUnknown option: {arg}\n\nType '{} --help' to obtain a short summary on the usage.\n",
                                  self.command_name);
                        return Err(self.terminate(Reason::UnknownOpt));
                    }
                    Some(d) if d.syn => d.help.clone(),
                    Some(_) => key.to_string(),
                };
                let opt_type = self.opts[&target].opt_type;
                match opt_type {
                    OptType::Bool => self.opts.get_mut(&target).unwrap().value = OptValue::Bool(true),
                    OptType::Func => {
                        if target == "-help" { self.help_requested = true; }
                        eprint!("{}", self.help_text());
                        return Err(self.terminate(Reason::Help));
                    }
                    _ => {
                        ar += 1;
                        if ar >= argv.len() {
                            eprint!("{}", self.requires_value_text(arg, opt_type));
                            return Err(self.terminate(Reason::Help));
                        }
                        let val = &argv[ar];
                        let parsed = match opt_type {
                            OptType::String => Some(OptValue::String(val.clone())),
                            OptType::Integer => val.parse::<i32>().ok().map(OptValue::Integer),
                            OptType::Double => val.parse::<f64>().ok().map(OptValue::Double),
                            _ => None,
                        };
                        match parsed {
                            Some(v) => self.opts.get_mut(&target).unwrap().value = v,
                            None => {
                                eprint!("{}", self.requires_value_text(arg, opt_type));
                                return Err(self.terminate(Reason::Help));
                            }
                        }
                    }
                }
                self.opts.get_mut(&target).unwrap().set = true;
            }
            ar += 1;
        }
        self.check_mandatories()?;
        Ok(self)
    }
    pub fn run(&mut self) -> Result<&mut Self, ArgParserException> { self.parse() }
    fn requires_value_text(&self, arg: &str, t: OptType) -> String {
        let kind = match t {
            OptType::String => " string",
            OptType::Integer => "n integer",
            OptType::Double => " floating point",
            _ => "",
        };
        format!("Argument '{arg}' requires a{kind} value\n\n{}", self.help_text())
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
            Err(self.terminate(Reason::InvalidOpt))
        }
    }
    fn show_opt(&self, name: &str) -> String {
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
    fn show_help_opt(&self, name: &str) -> String {
        let data = &self.opts[name];
        if data.help.is_empty() || data.syn { return String::new(); }
        format!("  {}\n     {}\n", self.show_opt(name), data.help)
    }
    pub fn short_help(&self) -> String {
        const LINE_LEN: usize = 77;
        let indent = "    ";
        let mut out = format!("Usage:\n  {}", self.command_name);
        let mut pos = self.command_name.len() + 2;
        let mut push = |out: &mut String, pos: &mut usize, chunk: String| {
            if *pos + chunk.len() > LINE_LEN {
                out.push('\n');
                out.push_str(indent);
                *pos = indent.len();
            }
            *pos += chunk.len();
            out.push_str(&chunk);
        };
        for group in self.groups.values() {
            let inner = group.opts.iter().map(|o| self.show_opt(o))
                .collect::<Vec<_>>().join("|");
            let chunk = if group.mandatory { format!(" {inner}") }
                        else { format!(" [{inner}]") };
            push(&mut out, &mut pos, chunk);
        }
        for (name, data) in &self.opts {
            if !data.ingroup && !data.syn {
                let chunk = if data.mandatory { format!(" {}", self.show_opt(name)) }
                            else { format!(" [{}]", self.show_opt(name)) };
                push(&mut out, &mut pos, chunk);
            }
        }
        for other in &self.others_help {
            push(&mut out, &mut pos, format!(" {}", other.name));
        }
        out.push('\n');
        out
    }
    pub fn help_text(&self) -> String {
        let mut out = self.short_help();
        out.push_str("Where:\n");
        for other in &self.others_help {
            if !other.help.is_empty() {
                out.push_str(&format!("  {}\n     {}\n", other.name, other.help));
            }
        }
        for name in self.opts.keys() { out.push_str(&self.show_help_opt(name)); }
        out
    }
    pub fn show_help(&self) -> ArgParserException {
        eprint!("{}", self.help_text());
        self.terminate(Reason::Help)
    }
}
/// Conversion proxy returned by `operator[]`.
pub struct RefType<'a> { parser: &'a ArgParser, name: &'a str }
impl RefType<'_> {
    pub fn as_bool(&self) -> bool { self.parser.get_bool(self.name) }
    pub fn as_string(&self) -> String { self.parser.get_string(self.name) }
    pub fn as_double(&self) -> f64 { self.parser.get_double(self.name) }
    pub fn as_int(&self) -> i32 { self.parser.get_int(self.name) }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| s.to_string()).collect()
    }
    #[test]
    fn parse_typed_options() {
        let mut p = ArgParser::new(argv(&["prog", "-n", "42", "-x", "1.5",
                                          "-verbose", "-s", "hi", "file.txt", "-"]));
        p.int_option("n", "count", 0, false);
        p.double_option("x", "scale", 0.0, false);
        p.bool_option("verbose", "loud", false, false);
        p.string_option("s", "name", "", false);
        p.parse().unwrap();
        assert_eq!(p.index("n").as_int(), 42);
        assert_eq!(p.get_double("x"), 1.5);
        assert!(p.get_bool("verbose") && p.given("verbose"));
        assert_eq!(p.get_string("s"), "hi");
        assert_eq!(p.files(), &["file.txt".to_string(), "-".to_string()]);
        assert_eq!(p.command_name(), "prog");
    }
    #[test]
    fn synonyms_groups_mandatory() {
        let mut p = ArgParser::new(argv(&["prog", "-v"]));
        p.bool_option("verbose", "loud", false, false);
        p.synonym("v", "verbose");
        p.parse().unwrap();
        assert!(p.get_bool("verbose"));
        let mut p = ArgParser::new(argv(&["prog"]));
        p.int_option("need", "required", 0, true);
        assert_eq!(p.parse().unwrap_err().reason(), Reason::InvalidOpt);
        let mut p = ArgParser::new(argv(&["prog", "-a", "-b"]));
        p.bool_option("a", "", false, false);
        p.bool_option("b", "", false, false);
        p.option_group("g", "a");
        p.option_group("g", "b");
        p.only_one_group("g");
        assert_eq!(p.parse().unwrap_err().reason(), Reason::InvalidOpt);
    }
    #[test]
    fn unknown_and_help() {
        let mut p = ArgParser::new(argv(&["prog", "-nope"]));
        assert_eq!(p.parse().unwrap_err().reason(), Reason::UnknownOpt);
        let mut p = ArgParser::new(argv(&["prog", "--help"]));
        assert_eq!(p.parse().unwrap_err().reason(), Reason::Help);
        assert!(p.help_requested);
        let mut p = ArgParser::new(argv(&["prog", "-n", "abc"]));
        p.int_option("n", "count", 0, false);
        assert_eq!(p.parse().unwrap_err().reason(), Reason::Help);
        assert!(p.short_help().starts_with("Usage:\n  prog"));
        assert!(p.help_text().contains("-n int"));
    }
}
