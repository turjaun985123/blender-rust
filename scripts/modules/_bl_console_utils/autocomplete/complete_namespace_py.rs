//! Namespace/index completion. rlcompleter and eval of live objects are
//! stand-ins (namespace model below); the branching logic is ported.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_console_utils/autocomplete/complete_namespace.py";
pub const ORIGINAL_LINES: u32 = 192;
pub const STATUS: &str = "written-partial: rlcompleter/eval of live Python objects (namespace stand-in)";
pub const RE_INCOMPLETE_INDEX: &str = r"(.*?)\[[^\]]+$";
pub const TEMP: &str = "__tEmP__";
pub const TEMP_N: usize = 8;
/// Stand-in for a Python object in the console namespace.
#[derive(Clone, Debug, PartialEq)]
pub enum PyObj {
    Dict(Vec<PyKey>),
    List(usize),
    StructSeq(usize),
    Callable,
    Module,
    Basic(&'static str), // "bool" | "float" | "int" | "str"
    Other { attrs: Vec<String> },
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PyKey { Int(i64), Str(String) }
impl PyKey {
    pub fn repr(&self) -> String {
        match self { PyKey::Int(i) => i.to_string(), PyKey::Str(s) => format!("{s:?}").replace('"', "'") }
    }
}
impl PyObj {
    pub fn is_dict(&self) -> bool { matches!(self, PyObj::Dict(_)) }
    pub fn is_struct_seq(&self) -> bool { matches!(self, PyObj::StructSeq(_)) }
    pub fn has_getitem(&self) -> bool {
        matches!(self, PyObj::Dict(_) | PyObj::List(_) | PyObj::StructSeq(_))
    }
    pub fn is_callable(&self) -> bool { matches!(self, PyObj::Callable) }
    pub fn is_basic(&self) -> bool { matches!(self, PyObj::Basic(_)) }
    pub fn len(&self) -> Option<usize> {
        match self { PyObj::List(n) | PyObj::StructSeq(n) => Some(*n),
            PyObj::Dict(k) => Some(k.len()), _ => None }
    }
}
pub type Namespace = std::collections::HashMap<String, PyObj>;
/// Keyword names rlcompleter also completes.
pub const KEYWORDS: &[&str] = &["False", "None", "True", "and", "as", "assert", "async",
    "await", "break", "class", "continue", "def", "del", "elif", "else", "except",
    "finally", "for", "from", "global", "if", "import", "in", "is", "lambda",
    "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield"];
/// complete_names: rlcompleter equivalent over the stand-in namespace.
/// Dotted words complete attributes of the resolved object; callables get
/// a trailing '(' as rlcompleter does.
/// Builtin names rlcompleter completes (callables get '(').
pub const BUILTINS: &[&str] = &["abs(", "all(", "any(", "bin(", "bool(", "bytes(",
    "callable(", "chr(", "dict(", "dir(", "divmod(", "enumerate(", "eval(", "exec(",
    "filter(", "float(", "format(", "frozenset(", "getattr(", "globals(", "hasattr(",
    "hash(", "help(", "hex(", "id(", "input(", "int(", "isinstance(", "iter(", "len(",
    "list(", "locals(", "map(", "max(", "min(", "next(", "object(", "oct(", "open(",
    "ord(", "pow(", "print(", "range(", "repr(", "reversed(", "round(", "set(",
    "setattr(", "slice(", "sorted(", "str(", "sum(", "super(", "tuple(", "type(",
    "vars(", "zip("];
pub fn complete_names(word: &str, namespace: &Namespace) -> Vec<String> {
    let mut matches: Vec<String> = Vec::new();
    if let Some(dot) = word.rfind('.') {
        let (base, prefix) = (&word[..dot], &word[dot + 1..]);
        if let Some(obj) = eval_simple(base, namespace) {
            let attrs: Vec<String> = match &obj {
                PyObj::Other { attrs } => attrs.clone(),
                PyObj::List(_) => vec!["index(".into(), "insert(".into(), "append(".into(),
                    "extend(".into(), "pop(".into(), "remove(".into(), "sort(".into()],
                PyObj::Dict(_) => vec!["get(".into(), "items(".into(), "keys(".into(), "values(".into()],
                _ => Vec::new(),
            };
            for a in attrs {
                if a.starts_with(prefix) { matches.push(format!("{base}.{a}")); }
            }
        }
    } else {
        for name in namespace.keys() {
            if name.starts_with(word) {
                let suffix = match namespace.get(name) {
                    Some(PyObj::Callable) => "(", _ => "",
                };
                matches.push(format!("{name}{suffix}"));
            }
        }
        for kw in KEYWORDS {
            if kw.starts_with(word) { matches.push(kw.to_string()); }
        }
        for b in BUILTINS {
            if b.starts_with(word) { matches.push(b.to_string()); }
        }
    }
    matches.sort();
    matches.dedup();
    matches
}
/// Eval of the simple forms used here: a name, or name[index] chains.
pub fn eval_simple(expr: &str, namespace: &Namespace) -> Option<PyObj> {
    let expr = expr.trim();
    if let Some(obj) = namespace.get(expr) { return Some(obj.clone()); }
    // name[...] -> element type unknown; model list-of-lists by nesting via
    // Other with no attrs is wrong for index completion, so callers that
    // need the element pass obj explicitly (as the original allows).
    None
}
pub fn complete_indices(word: &str, obj: Option<&PyObj>, base: Option<&str>,
                        namespace: &Namespace) -> Vec<String> {
    let base = base.unwrap_or(word);
    let owned;
    let obj = match obj {
        Some(o) => o,
        None => match eval_simple(base, namespace) {
            Some(o) => { owned = o; &owned }
            None => return Vec::new(),
        },
    };
    if !obj.has_getitem() { return Vec::new(); }
    let mut matches: Vec<String> = Vec::new();
    if let PyObj::Dict(keys) = obj {
        let mut sorted = keys.clone();
        // Python sorts keys; mixed int/str keys would raise there. Keep
        // ints before strings to stay total.
        sorted.sort_by(|a, b| match (a, b) {
            (PyKey::Int(x), PyKey::Int(y)) => x.cmp(y),
            (PyKey::Str(x), PyKey::Str(y)) => x.cmp(y),
            (PyKey::Int(_), PyKey::Str(_)) => std::cmp::Ordering::Less,
            (PyKey::Str(_), PyKey::Int(_)) => std::cmp::Ordering::Greater,
        });
        for k in &sorted { matches.push(format!("{base}[{}]", k.repr())); }
    } else {
        let Some(n) = obj.len() else { return Vec::new() };
        for idx in 0..n { matches.push(format!("{base}[{idx}]")); }
    }
    if word != base {
        matches.retain(|m| m.starts_with(word));
    }
    matches
}
fn incomplete_index_base(word: &str) -> Option<String> {
    // RE_INCOMPLETE_INDEX: (.*?)\[[^\]]+$
    let open = word.rfind('[')?;
    let tail = &word[open + 1..];
    if tail.is_empty() || tail.contains(']') { return None; }
    Some(word[..open].to_string())
}
pub fn complete(word: &str, namespace: &Namespace, private: bool) -> Vec<String> {
    complete_with_obj(word, namespace, private, None)
}
pub fn complete_with_obj(word: &str, namespace: &Namespace, private: bool,
                         resolved: Option<&PyObj>) -> Vec<String> {
    if word.is_empty() { return Vec::new(); }
    let mut matches: Vec<String>;
    if let Some(base) = incomplete_index_base(word) {
        matches = complete_indices(word, resolved, Some(&base), namespace);
    } else if !word.contains('[') {
        matches = complete_names(word, namespace);
    } else if word.ends_with(']') {
        matches = vec![word.to_string()];
    } else if word.contains('.') {
        let (obj_expr, attr) = word.rsplit_once('.').unwrap();
        if eval_simple(obj_expr, namespace).is_none() && resolved.is_none() {
            return Vec::new();
        }
        let mut ns = namespace.clone();
        if let Some(o) = resolved.or_else(|| namespace.get(obj_expr)) {
            ns.insert(TEMP.to_string(), o.clone());
        }
        matches = complete_names(&format!("{TEMP}.{attr}"), &ns)
            .iter().map(|m| format!("{obj_expr}{}", &m[TEMP_N..])).collect();
    } else {
        return Vec::new();
    }
    if matches.is_empty() { return Vec::new(); }
    if matches.len() == 1 && matches[0] == word {
        let Some(obj) = resolved.cloned().or_else(|| eval_simple(word, namespace)) else {
            return Vec::new();
        };
        if obj.is_basic() { return Vec::new(); }
        if obj.has_getitem() && !obj.is_struct_seq() {
            matches = complete_indices(word, Some(&obj), None, namespace);
        } else if obj.is_callable() {
            matches = vec![format!("{word}(")];
        } else {
            matches = vec![format!("{word}.")];
        }
    }
    let public: Vec<String> = matches.iter().filter(|m| !m.contains("._")).cloned().collect();
    if private {
        let privates: Vec<String> = matches.iter().filter(|m| m.contains("._")).cloned().collect();
        [public, privates].concat()
    } else {
        public
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn indices_and_names() {
        let mut ns = Namespace::new();
        ns.insert("foo".into(), PyObj::List(5));
        assert_eq!(complete_indices("foo", None, None, &ns),
            vec!["foo[0]", "foo[1]", "foo[2]", "foo[3]", "foo[4]"]);
        let mut ns2 = Namespace::new();
        ns2.insert("foo".into(), PyObj::List(14));
        assert_eq!(complete("foo[1", &ns2, true),
            vec!["foo[1]", "foo[10]", "foo[11]", "foo[12]", "foo[13]"]);
        assert_eq!(complete_names("fo", &{
            let mut n = Namespace::new();
            n.insert("foo".into(), PyObj::Basic("str")); n
        }), vec!["foo", "for", "format("]);
    } }
