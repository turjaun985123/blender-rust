//! Check call sites pass arrays at least as large as the callee's declared parameter array size (via clang).
//!
//! Converted from upstream Blender `tools/check_source/clang_array_check.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/clang_array_check.py";
pub const ORIGINAL_LINES: u32 = 398;
pub const STATUS: &str = "written-partial: libclang AST walking is caller-supplied; token washing, size extraction, registry and call validation are implemented";

/// Predefined function argument array sizes: `(function, arg index, size)`.
pub const DEFS_PRECALC: &[(&str, usize, i64)] = &[
    ("glColor3bv", 0, 3),
    ("glColor4bv", 0, 4),
    ("glColor3ubv", 0, 3),
    ("glColor4ubv", 0, 4),
    ("glColor3usv", 0, 3),
    ("glColor4usv", 0, 4),
    ("glColor3fv", 0, 3),
    ("glColor4fv", 0, 4),
    ("glColor3dv", 0, 3),
    ("glColor4dv", 0, 4),
    ("glVertex2fv", 0, 2),
    ("glVertex3fv", 0, 3),
    ("glVertex4fv", 0, 4),
    ("glEvalCoord1fv", 0, 1),
    ("glEvalCoord1dv", 0, 1),
    ("glEvalCoord2fv", 0, 2),
    ("glEvalCoord2dv", 0, 2),
    ("glRasterPos2dv", 0, 2),
    ("glRasterPos3dv", 0, 3),
    ("glRasterPos4dv", 0, 4),
    ("glRasterPos2fv", 0, 2),
    ("glRasterPos3fv", 0, 3),
    ("glRasterPos4fv", 0, 4),
    ("glRasterPos2sv", 0, 2),
    ("glRasterPos3sv", 0, 3),
    ("glRasterPos4sv", 0, 4),
    ("glTexCoord2fv", 0, 2),
    ("glTexCoord3fv", 0, 3),
    ("glTexCoord4fv", 0, 4),
    ("glTexCoord2dv", 0, 2),
    ("glTexCoord3dv", 0, 3),
    ("glTexCoord4dv", 0, 4),
    ("glNormal3fv", 0, 3),
    ("glNormal3dv", 0, 3),
    ("glNormal3bv", 0, 3),
    ("glNormal3iv", 0, 3),
    ("glNormal3sv", 0, 3),
    ("immVertex2iv", 1, 2),
    ("immVertex2fv", 1, 2),
    ("immVertex3fv", 1, 3),
    ("immAttr2fv", 1, 2),
    ("immAttr3fv", 1, 3),
    ("immAttr4fv", 1, 4),
    ("immAttr4ubv", 1, 4),
    ("immUniform2fv", 1, 2),
    ("immUniform3fv", 1, 3),
    ("immUniform4fv", 1, 4),
    ("immUniformColor3fv", 0, 3),
    ("immUniformColor4fv", 0, 4),
    ("immUniformColor3ubv", 1, 3),
    ("immUniformColor4ubv", 1, 4),
    ("immUniformColor3fvAlpha", 0, 3),
    ("immUniformColor4fvAlpha", 0, 4),
];

use std::collections::BTreeMap;

pub const USE_LAZY_INIT: bool = true;
pub const USE_EXACT_COMPARE: bool = false;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Keyword,
    Comment,
    Literal,
    Punctuation,
    Identifier,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub spelling: String,
}

impl Token {
    pub fn new(kind: TokenKind, spelling: &str) -> Self {
        Self { kind, spelling: spelling.to_string() }
    }
}

/// Wash parameter tokens: drop a trailing `,`/`)`/`;`, qualifiers
/// (`const`/`restrict`/`volatile`/`__*`) and comments.
pub fn function_parm_wash_tokens(tokens: &[Token]) -> Vec<Token> {
    let mut tokens = tokens.to_vec();
    if let Some(last) = tokens.last() {
        if last.kind == TokenKind::Punctuation && matches!(last.spelling.as_str(), "," | ")" | ";") {
            tokens.pop();
        }
    }
    tokens
        .into_iter()
        .filter(|t| match t.kind {
            TokenKind::Keyword => {
                !matches!(t.spelling.as_str(), "const" | "restrict" | "volatile")
                    && !t.spelling.starts_with("__")
            }
            TokenKind::Comment => false,
            _ => true,
        })
        .collect()
}

/// Array size from trailing `[ N ]` tokens, or -1 when not an array.
pub fn parm_size(tokens: &[Token]) -> i64 {
    let tokens = function_parm_wash_tokens(tokens);
    if tokens.len() >= 3 {
        let (a, b, c) = (&tokens[tokens.len() - 3], &tokens[tokens.len() - 2], &tokens[tokens.len() - 1]);
        if a.kind == TokenKind::Punctuation
            && a.spelling == "["
            && b.kind == TokenKind::Literal
            && b.spelling.chars().all(|c| c.is_ascii_digit())
            && c.kind == TokenKind::Punctuation
            && c.spelling == "]"
        {
            return b.spelling.parse().unwrap_or(-1);
        }
    }
    -1
}

/// A function parameter as supplied by the caller's clang walk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parm {
    pub is_constant_array: bool,
    pub tokens: Vec<Token>,
}

/// Map of argument index -> declared array size for one function.
pub fn function_get_arg_sizes(parms: &[Parm]) -> BTreeMap<usize, i64> {
    let mut arg_sizes = BTreeMap::new();
    for (i, parm) in parms.iter().enumerate() {
        if parm.is_constant_array {
            let size = parm_size(&parm.tokens);
            if size != -1 {
                arg_sizes.insert(i, size);
            }
        }
    }
    arg_sizes
}

/// Registry of known function sizes; lazy entries hold the parameter
/// list until first lookup (upstream `USE_LAZY_INIT`).
#[derive(Debug, Default)]
pub struct Defs {
    resolved: BTreeMap<String, BTreeMap<usize, i64>>,
    lazy: BTreeMap<String, Vec<Parm>>,
}

impl Defs {
    pub fn new() -> Self {
        Self::default()
    }

    /// First pass: cache every function declaration, then let the
    /// predefined table override.
    pub fn register_function(&mut self, name: &str, parms: Vec<Parm>) {
        if USE_LAZY_INIT {
            self.lazy.insert(name.to_string(), parms);
        } else {
            self.resolved.insert(name.to_string(), function_get_arg_sizes(&parms));
        }
    }

    pub fn apply_precalc(&mut self) {
        for (name, index, size) in DEFS_PRECALC {
            self.lazy.remove(*name);
            self.resolved.entry(name.to_string()).or_default().insert(*index, *size);
        }
    }

    pub fn lookup(&mut self, func_id: &str) -> BTreeMap<usize, i64> {
        if USE_LAZY_INIT {
            if let Some(parms) = self.lazy.remove(func_id) {
                let sizes = function_get_arg_sizes(&parms);
                self.resolved.insert(func_id.to_string(), sizes);
            }
        }
        self.resolved.get(func_id).cloned().unwrap_or_default()
    }
}

/// One call-site argument as supplied by the caller's clang walk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallArg {
    /// The single child declaration reference, when the argument is one.
    pub decl: Option<Parm>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallSite {
    pub func_id: String,
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub args: Vec<CallArg>,
}

/// Validate one call: for each argument with a known required size,
/// the passed array must not be smaller (or must match exactly when
/// `USE_EXACT_COMPARE`). Size 0 (`float *a`) and 1 are exempt.
pub fn validate_call(defs: &mut Defs, call: &CallSite, filepath: &str) -> Vec<String> {
    let mut errors = Vec::new();
    if call.func_id.is_empty() {
        return errors;
    }
    let sizes = defs.lookup(&call.func_id);
    if sizes.is_empty() {
        return errors;
    }
    for (i, arg) in call.args.iter().enumerate() {
        let Some(size_def) = sizes.get(&i).copied() else { continue };
        let Some(decl) = &arg.decl else { continue };
        if !decl.is_constant_array {
            continue;
        }
        let size = parm_size(&decl.tokens);
        if size == -1 || size == 0 || size == 1 {
            continue;
        }
        let is_err = if USE_EXACT_COMPARE { size != size_def } else { size < size_def };
        if is_err {
            errors.push(format!(
                "{}:{}:{}: argument {} is size {}, should be {} (from {})",
                call.file,
                call.line,
                call.column,
                i + 1,
                size,
                size_def,
                filepath
            ));
        }
    }
    errors
}

/// Environment the tool expects for the clang bindings.
pub fn env_warnings(bind_dir: Option<&str>, lib_dir: Option<&str>) -> Vec<String> {
    let mut warnings = Vec::new();
    if bind_dir.is_none() {
        warnings.push("$CLANG_BIND_DIR python binding dir not set".to_string());
    }
    if lib_dir.is_none() {
        warnings.push("$CLANG_LIB_DIR clang lib dir not set".to_string());
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parm(size: &str) -> Parm {
        Parm {
            is_constant_array: true,
            tokens: vec![
                Token::new(TokenKind::Keyword, "const"),
                Token::new(TokenKind::Identifier, "float"),
                Token::new(TokenKind::Identifier, "v"),
                Token::new(TokenKind::Punctuation, "["),
                Token::new(TokenKind::Literal, size),
                Token::new(TokenKind::Punctuation, "]"),
                Token::new(TokenKind::Punctuation, ","),
            ],
        }
    }
    #[test]
    fn sizes_and_validation() {
        assert_eq!(parm_size(&parm("3").tokens), 3);
        let mut defs = Defs::new();
        defs.register_function("draw", vec![parm("4")]);
        defs.apply_precalc();
        let call = CallSite {
            func_id: "draw".into(),
            file: "a.c".into(),
            line: 10,
            column: 5,
            args: vec![CallArg { decl: Some(parm("2")) }],
        };
        let errors = validate_call(&mut defs, &call, "a.c");
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("argument 1 is size 2, should be 4"));
        // Predefined GL sizes resolve without registration.
        assert_eq!(defs.lookup("glVertex3fv").get(&0), Some(&3));
        assert_eq!(env_warnings(None, Some("/lib")).len(), 1);
    }
}
