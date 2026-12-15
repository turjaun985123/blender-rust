// Path template variables and evaluation: `{name}` / `{name:##.##}`
// substitution in file paths, with `{{` / `}}` brace escapes.
//
// Self-contained conversion of the upstream translation unit. The RNA /
// context / project-database plumbing is represented by plain data structs
// (`PropTemplateContext`, `BlenderProject`, `SceneTemplateData`) that the
// caller fills in; all parsing, formatting and variable-building logic is
// implemented here.

use std::collections::HashMap;
use std::ops::Range;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/path_templates.cc";
pub const ORIGINAL_LINES: usize = 1158;
pub const STATUS: &str = "written-partial: RNA/context/project-database access replaced by caller-filled data structs (PropTemplateContext/BlenderProject/SceneTemplateData); report-list logging returns formatted strings instead of BKE_report; translation of the \"Unsaved\" fallback left to caller";

/// Upstream `FILE_MAX` (DNA_space_enums.h / BLI_path_utils.hh).
pub const FILE_MAX: usize = 1024;
/// `PROP_PATH_SUPPORTS_TEMPLATES` (RNA_types.hh).
pub const PROP_PATH_SUPPORTS_TEMPLATES: u32 = 1 << 14;

/// Purpose of a templated path property (`PropertyPathTemplateType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PropertyPathTemplateType {
    None = 0,
    RenderOutput = 1,
    Project = 2,
}

/// Typed variable values; names are unique across all four kinds.
#[derive(Clone, Debug, Default)]
pub struct VariableMap {
    strings: HashMap<String, String>,
    filepaths: HashMap<String, String>,
    integers: HashMap<String, i64>,
    floats: HashMap<String, f64>,
}

impl VariableMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn contains(&self, name: &str) -> bool {
        self.strings.contains_key(name)
            || self.filepaths.contains_key(name)
            || self.integers.contains_key(name)
            || self.floats.contains_key(name)
    }

    pub fn remove(&mut self, name: &str) -> bool {
        self.strings.remove(name).is_some()
            || self.filepaths.remove(name).is_some()
            || self.integers.remove(name).is_some()
            || self.floats.remove(name).is_some()
    }

    pub fn add_string(&mut self, name: &str, value: &str) -> bool {
        if self.contains(name) {
            return false;
        }
        self.strings.insert(name.to_owned(), value.to_owned());
        true
    }

    pub fn add_filepath(&mut self, name: &str, value: &str) -> bool {
        if self.contains(name) {
            return false;
        }
        self.filepaths.insert(name.to_owned(), value.to_owned());
        true
    }

    pub fn add_integer(&mut self, name: &str, value: i64) -> bool {
        if self.contains(name) {
            return false;
        }
        self.integers.insert(name.to_owned(), value);
        true
    }

    pub fn add_float(&mut self, name: &str, value: f64) -> bool {
        if self.contains(name) {
            return false;
        }
        self.floats.insert(name.to_owned(), value);
        true
    }

    pub fn get_string(&self, name: &str) -> Option<&str> {
        self.strings.get(name).map(String::as_str)
    }

    pub fn get_filepath(&self, name: &str) -> Option<&str> {
        self.filepaths.get(name).map(String::as_str)
    }

    pub fn get_integer(&self, name: &str) -> Option<i64> {
        self.integers.get(name).copied()
    }

    pub fn get_float(&self, name: &str) -> Option<f64> {
        self.floats.get(name).copied()
    }

    /// Add the file name (extension stripped) of `full_path`, or `fallback`
    /// when the path has no file name component.
    pub fn add_filename_only(&mut self, var_name: &str, full_path: &str, fallback: &str) -> bool {
        let file_name = path_basename(full_path);
        if file_name.is_empty() {
            return self.add_filepath(var_name, fallback);
        }
        let stem = &file_name[..extension_or_end(file_name)];
        self.add_filepath(var_name, stem)
    }

    /// Add everything up to (and including the slash before) the file name,
    /// or `fallback` when there is no leading directory part.
    pub fn add_path_up_to_file(&mut self, var_name: &str, full_path: &str, fallback: &str) -> bool {
        if full_path.is_empty() {
            return self.add_filepath(var_name, fallback);
        }
        let base_start = full_path.len() - path_basename(full_path).len();
        if base_start == full_path.len() {
            // Trailing slash: the whole thing is a directory path.
            return self.add_filepath(var_name, full_path);
        }
        if base_start == 0 {
            return self.add_filepath(var_name, fallback);
        }
        self.add_filepath(var_name, &full_path[..base_start])
    }
}

/// Part after the last `/` or `\`.
fn path_basename(path: &str) -> &str {
    match path.rfind(['/', '\\']) {
        Some(i) => &path[i + 1..],
        None => path,
    }
}

/// Byte offset of the extension dot in a file name, or its length. A dot
/// only starts an extension once a non-dot, non-slash character preceded it
/// in the same component (so `.blendrc` has no extension).
fn extension_or_end(file_name: &str) -> usize {
    let mut ext = None;
    let mut has_non_ext = false;
    for (i, c) in file_name.char_indices() {
        match c {
            '.' => {
                if has_non_ext {
                    ext = Some(i);
                }
            }
            '/' | '\\' => {
                ext = None;
                has_non_ext = false;
            }
            _ => has_non_ext = true,
        }
    }
    ext.unwrap_or(file_name.len())
}

/// Replace characters that are unsafe in a single file-name component with
/// `_` (control characters and `/\?*:|"<>`), and forbid all-dots names.
pub fn make_safe_filename(name: &str) -> String {
    if name.is_empty() {
        return String::new();
    }
    let mut out: String = name
        .chars()
        .map(|c| {
            if ('\u{1}'..='\u{1f}').contains(&c) || "/\\?*:|\"<>".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    if out.chars().all(|c| c == '.') {
        out.replace_range(..1, "_");
    }
    #[cfg(windows)]
    {
        if out.ends_with('.') {
            out.replace_range(out.len() - 1.., "_");
        }
        let lower = out.to_ascii_lowercase();
        const RESERVED: &[&str] = &[
            "con", "prn", "aux", "null", "com1", "com2", "com3", "com4", "com5", "com6", "com7",
            "com8", "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8",
            "lpt9",
        ];
        for reserved in RESERVED {
            if lower == *reserved
                || (lower.starts_with(reserved) && lower.as_bytes()[reserved.len()] == b'.')
            {
                out.replace_range(..1, "_");
                break;
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorType {
    UnescapedCurlyBrace,
    VariableSyntax,
    FormatSpecifier,
    UnknownVariable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub error_type: ErrorType,
    /// Byte range of the offending expression in the template.
    pub byte_range: Range<usize>,
}

impl Error {
    pub fn new(error_type: ErrorType, start: usize, size: usize) -> Self {
        Self {
            error_type,
            byte_range: start..start + size,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpressionInfo<'a> {
    pub byte_range: Range<usize>,
    pub variable_name: &'a str,
}

/* ------------------------------------------------------------------ */
/* Variable builders                                                   */

#[derive(Clone, Debug, PartialEq)]
pub enum ProjectVariableValue {
    String(String),
    Filepath(String),
    Int(i64),
    Float(f64),
}

#[derive(Clone, Debug)]
pub struct ProjectVariable {
    pub name: String,
    pub value: ProjectVariableValue,
}

#[derive(Clone, Debug, Default)]
pub struct BlenderProject {
    pub name: String,
    pub root_path: String,
    pub variables: Vec<ProjectVariable>,
}

pub fn add_template_variables_for_project(variables: &mut VariableMap, project: &BlenderProject) {
    variables.add_string("project_name", &project.name);
    variables.add_filepath("project_root", &project.root_path);
    for var in &project.variables {
        match &var.value {
            ProjectVariableValue::String(v) => {
                variables.add_string(&var.name, v);
            }
            ProjectVariableValue::Filepath(v) => {
                variables.add_filepath(&var.name, v);
            }
            ProjectVariableValue::Int(v) => {
                variables.add_integer(&var.name, *v);
            }
            ProjectVariableValue::Float(v) => {
                variables.add_float(&var.name, *v);
            }
        }
    }
}

/// General variables: project variables plus blend-file name/dir, and the
/// library variants when the owning ID comes from a library file.
pub fn add_template_variables_general(
    variables: &mut VariableMap,
    blend_file_path: &str,
    library_blend_file_path: Option<&str>,
    project: Option<&BlenderProject>,
    unsaved_fallback: &str,
) {
    if let Some(project) = project {
        add_template_variables_for_project(variables, project);
    }
    variables.add_filename_only("blend_name", blend_file_path, unsaved_fallback);
    variables.add_path_up_to_file("blend_dir", blend_file_path, "./");
    if let Some(lib_path) = library_blend_file_path {
        variables.add_filename_only("blend_name_lib", lib_path, unsaved_fallback);
        variables.add_path_up_to_file("blend_dir_lib", lib_path, "./");
    }
}

/// Scene data needed for render-path variables.
#[derive(Clone, Debug)]
pub struct SceneTemplateData {
    pub name: String,
    pub camera_name: Option<String>,
    /// RenderData `xsch` / `ysch` / `size` (percent).
    pub xsch: i32,
    pub ysch: i32,
    pub size_percent: i32,
    pub frs_sec: i32,
    pub frs_sec_base: f32,
}

pub fn add_template_variables_for_render_path(
    variables: &mut VariableMap,
    scene: &SceneTemplateData,
) {
    let res_x = (scene.xsch * scene.size_percent) / 100;
    let res_y = (scene.ysch * scene.size_percent) / 100;
    variables.add_integer("resolution_x", i64::from(res_x));
    variables.add_integer("resolution_y", i64::from(res_y));
    variables.add_float(
        "fps",
        f64::from(scene.frs_sec) / f64::from(scene.frs_sec_base),
    );
    variables.add_string("scene_name", &scene.name);
    if let Some(camera) = &scene.camera_name {
        variables.add_string("camera_name", camera);
    }
}

pub fn add_template_variables_for_node(variables: &mut VariableMap, node_name: &str) {
    variables.add_string("node_name", node_name);
}

/// Everything `build_template_variables_for_prop` needs from the RNA /
/// context layer, gathered by the caller.
#[derive(Clone, Debug, Default)]
pub struct PropTemplateContext {
    /// Property flags; must contain `PROP_PATH_SUPPORTS_TEMPLATES`.
    pub property_flags: u32,
    pub template_type: PropertyPathTemplateType,
    pub blend_file_path: String,
    pub library_blend_file_path: Option<String>,
    pub project: Option<BlenderProject>,
    /// Scene owning the property, or the context scene as fallback.
    pub scene: Option<SceneTemplateData>,
    /// Name of the closest ancestor node, if any.
    pub node_name: Option<String>,
    pub unsaved_fallback: String,
}

impl Default for PropertyPathTemplateType {
    fn default() -> Self {
        Self::None
    }
}

pub fn build_template_variables_for_prop(ctx: &PropTemplateContext) -> Option<VariableMap> {
    if ctx.property_flags & PROP_PATH_SUPPORTS_TEMPLATES == 0 {
        return None;
    }
    let mut variables = VariableMap::new();
    match ctx.template_type {
        PropertyPathTemplateType::None => {
            add_template_variables_general(
                &mut variables,
                &ctx.blend_file_path,
                ctx.library_blend_file_path.as_deref(),
                ctx.project.as_ref(),
                &ctx.unsaved_fallback,
            );
        }
        PropertyPathTemplateType::RenderOutput => {
            add_template_variables_general(
                &mut variables,
                &ctx.blend_file_path,
                ctx.library_blend_file_path.as_deref(),
                ctx.project.as_ref(),
                &ctx.unsaved_fallback,
            );
            if let Some(scene) = &ctx.scene {
                add_template_variables_for_render_path(&mut variables, scene);
            }
        }
        PropertyPathTemplateType::Project => {
            if let Some(project) = &ctx.project {
                add_template_variables_for_project(&mut variables, project);
            }
        }
    }
    if let Some(node_name) = &ctx.node_name {
        add_template_variables_for_node(&mut variables, node_name);
    }
    Some(variables)
}

/* ------------------------------------------------------------------ */
/* Format specifiers                                                   */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FormatSpecifierType {
    None,
    Integer,
    Float,
    SyntaxError,
}

#[derive(Clone, Copy, Debug)]
struct FormatSpecifier {
    kind: FormatSpecifierType,
    integer_digit_count: Option<u8>,
    fractional_digit_count: Option<u8>,
}

impl FormatSpecifier {
    const NONE: Self = Self {
        kind: FormatSpecifierType::None,
        integer_digit_count: None,
        fractional_digit_count: None,
    };
    const SYNTAX_ERROR: Self = Self {
        kind: FormatSpecifierType::SyntaxError,
        integer_digit_count: None,
        fractional_digit_count: None,
    };
}

/// Parse the part after `:`: `###`, `.##` or `##.##`. Fractional digits are
/// mandatory for the float form.
fn parse_format_specifier(spec: &str) -> FormatSpecifier {
    if spec.is_empty() {
        return FormatSpecifier::SYNTAX_ERROR;
    }
    if spec.bytes().all(|b| b == b'#') {
        return FormatSpecifier {
            kind: FormatSpecifierType::Integer,
            integer_digit_count: Some(spec.len().min(255) as u8),
            fractional_digit_count: None,
        };
    }
    let dots = spec.bytes().filter(|&b| b == b'.').count();
    if dots == 1 && spec.bytes().all(|b| b == b'#' || b == b'.') {
        let dot = spec.find('.').unwrap();
        let (left, right) = (&spec[..dot], &spec[dot + 1..]);
        if right.is_empty() {
            return FormatSpecifier::SYNTAX_ERROR;
        }
        return FormatSpecifier {
            kind: FormatSpecifierType::Float,
            integer_digit_count: if left.is_empty() {
                None
            } else {
                Some(left.len().min(255) as u8)
            },
            fractional_digit_count: Some(right.len().min(255) as u8),
        };
    }
    FormatSpecifier::SYNTAX_ERROR
}

fn format_int_to_string(format: &FormatSpecifier, value: i64) -> String {
    match format.kind {
        FormatSpecifierType::None => value.to_string(),
        FormatSpecifierType::Integer => {
            let width = usize::from(format.integer_digit_count.unwrap_or(0));
            format!("{value:0width$}")
        }
        FormatSpecifierType::Float => {
            // Print the integer exactly (no float round-trip), then `.000`.
            let mut out = match format.integer_digit_count {
                Some(digits) => format!("{value:0width$}", width = usize::from(digits)),
                None => value.to_string(),
            };
            out.push('.');
            let frac = usize::from(format.fractional_digit_count.unwrap_or(0));
            out.extend(std::iter::repeat_n('0', frac));
            out
        }
        FormatSpecifierType::SyntaxError => String::new(),
    }
}

/// Shortest round-trip decimal, Python/`fmt`-style: scientific notation for
/// very large/small magnitudes, `.0` appended to whole numbers.
fn format_float_default(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0.0".to_owned()
        } else {
            "0.0".to_owned()
        };
    }
    // Rust's LowerExp gives the shortest mantissa: `d.dddde<exp>`.
    let sci = format!("{value:e}");
    let (mantissa, exp_str) = sci.split_once('e').unwrap();
    let exp: i32 = exp_str.parse().unwrap();
    let negative = mantissa.starts_with('-');
    let digits: String = mantissa.chars().filter(|c| c.is_ascii_digit()).collect();
    let sign = if negative { "-" } else { "" };
    if !(-4..16).contains(&exp) {
        let mut out = format!("{sign}{}", &digits[..1]);
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push_str(&format!("e{exp:+03}"));
        return out;
    }
    let mut out = String::from(sign);
    if exp >= 0 {
        let int_len = (exp + 1) as usize;
        if digits.len() <= int_len {
            out.push_str(&digits);
            out.extend(std::iter::repeat_n('0', int_len - digits.len()));
            out.push_str(".0");
        } else {
            out.push_str(&digits[..int_len]);
            out.push('.');
            out.push_str(&digits[int_len..]);
        }
    } else {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', (-exp - 1) as usize));
        out.push_str(&digits);
    }
    out
}

fn format_float_to_string(format: &FormatSpecifier, value: f64) -> String {
    match format.kind {
        FormatSpecifierType::None => format_float_default(value),
        FormatSpecifierType::Integer => {
            // Round half away from zero, like C `round`.
            format_int_to_string(format, value.round() as i64)
        }
        FormatSpecifierType::Float => {
            let frac = usize::from(format.fractional_digit_count.unwrap_or(0));
            match format.integer_digit_count {
                Some(int_digits) => {
                    let width = usize::from(int_digits) + frac + 1;
                    format!("{value:0width$.frac$}")
                }
                None => format!("{value:.frac$}"),
            }
        }
        FormatSpecifierType::SyntaxError => String::new(),
    }
}

pub fn path_template_format_float(format_specifier: &str, value: f64) -> Option<String> {
    let format = parse_format_specifier(format_specifier);
    if format.kind == FormatSpecifierType::SyntaxError {
        return None;
    }
    Some(format_float_to_string(&format, value))
}

pub fn path_template_format_int(format_specifier: &str, value: i64) -> Option<String> {
    let format = parse_format_specifier(format_specifier);
    if format.kind == FormatSpecifierType::SyntaxError {
        return None;
    }
    Some(format_int_to_string(&format, value))
}

/* ------------------------------------------------------------------ */
/* Tokenizer                                                           */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TokenType {
    VariableExpression,
    LeftCurlyBrace,
    RightCurlyBrace,
    VariableSyntaxError,
    UnescapedCurlyBraceError,
}

#[derive(Clone, Debug)]
struct Token {
    kind: TokenType,
    byte_range: Range<usize>,
    variable_name: Range<usize>,
    format: FormatSpecifier,
}

impl Token {
    fn simple(kind: TokenType, range: Range<usize>) -> Self {
        Self {
            kind,
            byte_range: range,
            variable_name: 0..0,
            format: FormatSpecifier::NONE,
        }
    }
}

fn next_token(path: &str, from_char: usize) -> Option<Token> {
    let bytes = path.as_bytes();
    let mut start: Option<usize> = None;
    let mut format_split: Option<usize> = None;
    let mut end: Option<usize> = None;

    let mut i = from_char;
    while i < bytes.len() {
        if start.is_none() && i + 1 < bytes.len() && bytes[i] == b'{' && bytes[i + 1] == b'{' {
            return Some(Token::simple(TokenType::LeftCurlyBrace, i..i + 2));
        }
        if start.is_none() && i + 1 < bytes.len() && bytes[i] == b'}' && bytes[i + 1] == b'}' {
            return Some(Token::simple(TokenType::RightCurlyBrace, i..i + 2));
        }
        if start.is_none() && bytes[i] == b'}' {
            return Some(Token::simple(TokenType::UnescapedCurlyBraceError, i..i + 1));
        }
        if bytes[i] == b'{' {
            if let Some(s) = start {
                return Some(Token::simple(TokenType::VariableSyntaxError, s..i));
            }
            start = Some(i);
            format_split = None;
            i += 1;
            continue;
        }
        if start.is_none() {
            i += 1;
            continue;
        }
        if bytes[i] == b':' {
            if format_split.is_none() {
                format_split = Some(i);
            }
            i += 1;
            continue;
        }
        if bytes[i] == b'}' {
            end = Some(i + 1);
            break;
        }
        i += 1;
    }

    let start = start?;
    let Some(end) = end else {
        return Some(Token::simple(
            TokenType::VariableSyntaxError,
            start..path.len(),
        ));
    };
    let mut token = Token::simple(TokenType::VariableExpression, start..end);
    match format_split {
        None => token.variable_name = start + 1..end - 1,
        Some(split) => {
            token.variable_name = start + 1..split;
            token.format = parse_format_specifier(&path[split + 1..end - 1]);
            if token.format.kind == FormatSpecifierType::SyntaxError {
                token.kind = TokenType::VariableSyntaxError;
            }
        }
    }
    Some(token)
}

pub fn next_template_variable_expression(
    text: &str,
    starting_offset: usize,
) -> Option<ExpressionInfo<'_>> {
    let mut offset = starting_offset;
    while let Some(token) = next_token(text, offset) {
        match token.kind {
            TokenType::LeftCurlyBrace | TokenType::RightCurlyBrace => {
                offset = token.byte_range.end;
            }
            TokenType::VariableExpression => {
                return Some(ExpressionInfo {
                    byte_range: token.byte_range,
                    variable_name: &text[token.variable_name],
                });
            }
            TokenType::VariableSyntaxError | TokenType::UnescapedCurlyBraceError => {
                return None;
            }
        }
    }
    None
}

fn parse_template(path: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut bytes_read = 0;
    while bytes_read < path.len() {
        let Some(token) = next_token(path, bytes_read) else {
            break;
        };
        bytes_read = token.byte_range.end;
        tokens.push(token);
    }
    tokens
}

fn token_to_syntax_error(token: &Token) -> Option<Error> {
    match token.kind {
        TokenType::VariableSyntaxError => Some(Error {
            error_type: if token.format.kind == FormatSpecifierType::SyntaxError {
                ErrorType::FormatSpecifier
            } else {
                ErrorType::VariableSyntax
            },
            byte_range: token.byte_range.clone(),
        }),
        TokenType::UnescapedCurlyBraceError => Some(Error {
            error_type: ErrorType::UnescapedCurlyBrace,
            byte_range: token.byte_range.clone(),
        }),
        _ => None,
    }
}

/* ------------------------------------------------------------------ */
/* Evaluation                                                          */

pub fn path_contains_template_syntax(path: &str) -> bool {
    path.contains(['{', '}'])
}

pub fn path_template_escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        escaped.push(c);
        if c == '{' || c == '}' {
            escaped.push(c);
        }
    }
    escaped
}

/// Evaluate `in_path`; when `out` is `None` this only validates. On error
/// the output content is unspecified (callers discard it).
fn eval_template(
    mut out: Option<&mut String>,
    in_path: &str,
    variables: &VariableMap,
) -> Vec<Error> {
    if let Some(out) = out.as_deref_mut() {
        out.clear();
    }
    let tokens = parse_template(in_path);
    if tokens.is_empty() {
        if let Some(out) = out {
            out.push_str(in_path);
        }
        return Vec::new();
    }

    let mut errors = Vec::new();
    let mut in_head = 0usize;
    for token in &tokens {
        if let Some(error) = token_to_syntax_error(token) {
            errors.push(error);
            continue;
        }
        let replacement: String = match token.kind {
            TokenType::LeftCurlyBrace => "{".to_owned(),
            TokenType::RightCurlyBrace => "}".to_owned(),
            TokenType::VariableExpression => {
                let name = &in_path[token.variable_name.clone()];
                if let Some(value) = variables.get_string(name) {
                    if token.format.kind != FormatSpecifierType::None {
                        errors.push(Error {
                            error_type: ErrorType::FormatSpecifier,
                            byte_range: token.byte_range.clone(),
                        });
                        continue;
                    }
                    make_safe_filename(&truncate_bytes(value, FILE_MAX - 1))
                } else if let Some(value) = variables.get_filepath(name) {
                    if token.format.kind != FormatSpecifierType::None {
                        errors.push(Error {
                            error_type: ErrorType::FormatSpecifier,
                            byte_range: token.byte_range.clone(),
                        });
                        continue;
                    }
                    truncate_bytes(value, FILE_MAX - 1)
                } else if let Some(value) = variables.get_integer(name) {
                    format_int_to_string(&token.format, value)
                } else if let Some(value) = variables.get_float(name) {
                    format_float_to_string(&token.format, value)
                } else {
                    errors.push(Error {
                        error_type: ErrorType::UnknownVariable,
                        byte_range: token.byte_range.clone(),
                    });
                    continue;
                }
            }
            TokenType::VariableSyntaxError | TokenType::UnescapedCurlyBraceError => continue,
        };
        if let Some(out) = out.as_deref_mut() {
            out.push_str(&in_path[in_head..token.byte_range.start]);
            out.push_str(&replacement);
        }
        in_head = token.byte_range.end;
    }
    if let Some(out) = out {
        out.push_str(&in_path[in_head..]);
    }
    errors
}

/// Truncate to at most `max_bytes`, on a char boundary.
fn truncate_bytes(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_owned();
    }
    let mut end = max_bytes;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_owned()
}

pub fn path_validate_template(path: &str, variables: &VariableMap) -> Vec<Error> {
    eval_template(None, path, variables)
}

/// Apply in place; result is truncated to `FILE_MAX - 1` bytes. On error
/// `path` is left unaltered.
pub fn path_apply_template(path: &mut String, variables: &VariableMap) -> Vec<Error> {
    path_apply_template_with_capacity(path, FILE_MAX, variables)
}

/// `capacity` includes the conceptual null terminator, as upstream.
pub fn path_apply_template_with_capacity(
    path: &mut String,
    capacity: usize,
    variables: &VariableMap,
) -> Vec<Error> {
    let mut evaluated = String::new();
    let errors = eval_template(Some(&mut evaluated), path, variables);
    if errors.is_empty() {
        *path = truncate_bytes(&evaluated, capacity.saturating_sub(1));
    }
    errors
}

/// Like `path_apply_template`, but the buffer may grow up to
/// `path_maxncpy` bytes (including terminator).
pub fn path_apply_template_alloc(
    path: &mut String,
    path_maxncpy: usize,
    variables: &VariableMap,
) -> Vec<Error> {
    let mut evaluated = String::new();
    let errors = eval_template(Some(&mut evaluated), path, variables);
    if !errors.is_empty() {
        return errors;
    }
    *path = truncate_bytes(&evaluated, path_maxncpy.saturating_sub(1));
    Vec::new()
}

pub fn path_template_error_to_string(error: &Error, path: &str) -> String {
    let subpath = &path[error.byte_range.clone()];
    match error.error_type {
        ErrorType::UnescapedCurlyBrace => format!("Unescaped curly brace '{subpath}'."),
        ErrorType::VariableSyntax => {
            format!("Invalid or incomplete template expression '{subpath}'.")
        }
        ErrorType::FormatSpecifier => {
            format!("Invalid format specifier in template expression '{subpath}'.")
        }
        ErrorType::UnknownVariable => {
            format!("Unknown variable referenced in template expression '{subpath}'.")
        }
    }
}

/// The message upstream sends to the report list.
pub fn report_path_template_errors(path: &str, errors: &[Error]) -> String {
    let mut message = format!("Parse errors in path '{path}':");
    for error in errors {
        message.push_str("\n- ");
        message.push_str(&path_template_error_to_string(error, path));
    }
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_variables() -> VariableMap {
        let mut v = VariableMap::new();
        v.add_string("hi", "hello");
        v.add_integer("the_answer", 42);
        v.add_integer("i_negative", -7);
        v.add_float("pi", std::f64::consts::PI);
        v.add_float("two", 2.0);
        v.add_float("huge", 2.0e32);
        v.add_float("tiny", 2.0e-33);
        v
    }

    fn applied(template: &str, variables: &VariableMap) -> (String, Vec<Error>) {
        let mut path = template.to_owned();
        let errors = path_apply_template(&mut path, variables);
        (path, errors)
    }

    #[test]
    fn variable_map_uniqueness_across_types() {
        let mut map = VariableMap::new();
        assert!(map.add_string("hello", "world"));
        assert!(!map.add_integer("hello", 2));
        assert!(!map.add_filepath("hello", "/x"));
        assert_eq!(map.get_string("hello"), Some("world"));
        assert_eq!(map.get_integer("hello"), None);
        assert!(map.remove("hello"));
        assert!(!map.contains("hello"));
        assert!(!map.remove("hello"));
    }

    #[test]
    fn filename_and_dir_helpers() {
        let mut map = VariableMap::new();
        assert!(map.add_filename_only("a", "/home/bob/scene.03.blend", "fallback"));
        assert_eq!(map.get_filepath("a"), Some("scene.03"));
        assert!(map.add_filename_only("b", "/home/bob/.scene_3", "fallback"));
        assert_eq!(map.get_filepath("b"), Some(".scene_3"));
        assert!(map.add_filename_only("c", "/home/bob/", "fallback"));
        assert_eq!(map.get_filepath("c"), Some("fallback"));
        assert!(map.add_path_up_to_file("d", "/home/bob/scene.blend", "fallback"));
        assert_eq!(map.get_filepath("d"), Some("/home/bob/"));
        assert!(map.add_path_up_to_file("e", "scene.blend", "fallback"));
        assert_eq!(map.get_filepath("e"), Some("fallback"));
        assert!(map.add_path_up_to_file("f", "/", "fallback"));
        assert_eq!(map.get_filepath("f"), Some("/"));
    }

    #[test]
    fn formatting() {
        let v = sample_variables();
        let (out, errors) = applied(
            "{the_answer:####}_{i_negative:####}_{pi:.####}_{pi:##.####}_{two}_{huge}_{tiny}",
            &v,
        );
        assert!(errors.is_empty());
        assert_eq!(out, "0042_-007_3.1416_03.1416_2.0_2e+32_2e-33");
        let (out, _) = applied("{the_answer:.###}_{i_negative:###.####}_{pi:##}", &v);
        assert_eq!(out, "42.000_-07.0000_03");
    }

    #[test]
    fn escapes_and_errors() {
        let v = sample_variables();
        let (out, errors) = applied("{hi}_{{hi}}", &v);
        assert!(errors.is_empty());
        assert_eq!(out, "hello_{hi}");

        let (out, errors) = applied("{hi}_{missing}", &v);
        assert_eq!(out, "{hi}_{missing}");
        assert_eq!(
            errors,
            vec![Error::new(ErrorType::UnknownVariable, 5, 9)]
        );

        let (_, errors) = applied("foo{hi", &v);
        assert_eq!(errors, vec![Error::new(ErrorType::VariableSyntax, 3, 3)]);

        let (_, errors) = applied("{hi:##}", &v);
        assert_eq!(
            errors,
            vec![Error::new(ErrorType::FormatSpecifier, 0, 7)]
        );

        let (_, errors) = applied("a}b", &v);
        assert_eq!(
            errors,
            vec![Error::new(ErrorType::UnescapedCurlyBrace, 1, 1)]
        );
    }

    #[test]
    fn string_sanitization_and_filepath_passthrough() {
        let mut v = VariableMap::new();
        v.add_string("sanitize", "./\\?*:|\"<>");
        v.add_filepath("path", "C:\\and/or/../nor/");
        let (out, errors) = applied("{sanitize}_{path}", &v);
        assert!(errors.is_empty());
        assert_eq!(out, ".__________C:\\and/or/../nor/");
    }

    #[test]
    fn escape_and_next_expression() {
        assert_eq!(path_template_escape("/a/{b}/c"), "/a/{{b}}/c");
        let info = next_template_variable_expression("x{{y}}{name:##}z", 0).unwrap();
        assert_eq!(info.variable_name, "name");
        assert_eq!(info.byte_range, 6..15);
        assert!(next_template_variable_expression("{broken", 0).is_none());
    }

    #[test]
    fn alloc_truncation() {
        let mut v = VariableMap::new();
        v.add_string("long", "This string is exactly 32 bytes_");
        let mut path = "foo{long}{long}bar".to_owned();
        let errors = path_apply_template_alloc(&mut path, 40, &v);
        assert!(errors.is_empty());
        assert_eq!(path.len(), 39);
    }

    #[test]
    fn builders() {
        let ctx = PropTemplateContext {
            property_flags: PROP_PATH_SUPPORTS_TEMPLATES,
            template_type: PropertyPathTemplateType::RenderOutput,
            blend_file_path: "/home/bob/scene.blend".to_owned(),
            scene: Some(SceneTemplateData {
                name: "Scene".to_owned(),
                camera_name: Some("Camera".to_owned()),
                xsch: 1920,
                ysch: 1080,
                size_percent: 50,
                frs_sec: 30,
                frs_sec_base: 1.001,
            }),
            unsaved_fallback: "Unsaved".to_owned(),
            ..Default::default()
        };
        let vars = build_template_variables_for_prop(&ctx).unwrap();
        assert_eq!(vars.get_filepath("blend_name"), Some("scene"));
        assert_eq!(vars.get_integer("resolution_x"), Some(960));
        assert_eq!(vars.get_string("camera_name"), Some("Camera"));
        let fps = vars.get_float("fps").unwrap();
        // frs_sec_base is a float upstream (DNA_scene_types.h), so the
        // double division is 30 / f64(1.001f32), not 30 / 1.001f64.
        assert!((fps - 29.970028570928392).abs() < 1e-12, "{fps}");
    }
}
