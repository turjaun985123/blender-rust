//! Rust mirror of upstream `blender_project_config.cc` (commit 7d892b4e):
//! reading/writing `.blender_project/project.toml`.
//!
//! Upstream uses the toml11 library, RNA enum tables and the global
//! preferences asset-library list. Here a small TOML subset parser/writer
//! covering exactly this schema is implemented instead, asset libraries are
//! returned as data rather than registered in preferences, and non-UTF-8
//! paths use the same byte-array encoding as upstream `TomlByteString`.
//! Omitted: full TOML grammar (inline tables, dotted keys, datetimes as
//! values are recognised only for error messages), RNA/preferences hooks.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/blender_project_config.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 589;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: toml11/RNA/preferences replaced by schema-subset TOML codec";

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const BLENDER_PROJECT_CONFIG_DIR: &str = ".blender_project";
pub const BLENDER_PROJECT_CONFIG_FILE: &str = "project.toml";
/// Schema version of the project config; only bumped on breaking changes.
pub const PROJECT_SCHEMA_VERSION: i64 = 1;

/* ------------------------------------------------------------------ */
/* TOML value subset.                                                  */

#[derive(Clone, Debug, PartialEq)]
pub enum TomlValue {
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Array(Vec<TomlValue>),
    Table(Vec<(String, TomlValue)>),
    /// Datetime-shaped token, kept only so type errors can name it.
    Datetime(String),
}

impl TomlValue {
    pub fn get(&self, key: &str) -> Option<&TomlValue> {
        match self {
            TomlValue::Table(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            TomlValue::String(s) => Some(s),
            _ => None,
        }
    }

    /// `TomlByteString`: a string, or an array of byte values when the path
    /// is not valid UTF-8.
    pub fn as_byte_string(&self) -> Option<Vec<u8>> {
        match self {
            TomlValue::String(s) => Some(s.as_bytes().to_vec()),
            TomlValue::Array(items) => {
                let mut bytes = Vec::with_capacity(items.len());
                for item in items {
                    match item {
                        TomlValue::Integer(v) if (0..=255).contains(v) => bytes.push(*v as u8),
                        _ => return None,
                    }
                }
                Some(bytes)
            }
            _ => None,
        }
    }
}

/// `toml_type_name`.
pub fn toml_type_name(value: &TomlValue) -> &'static str {
    match value {
        TomlValue::Boolean(_) => "boolean",
        TomlValue::Integer(_) => "integer",
        TomlValue::Float(_) => "float",
        TomlValue::String(_) => "string",
        TomlValue::Array(_) => "array",
        TomlValue::Table(_) => "table",
        TomlValue::Datetime(_) => "offset datetime",
    }
}

fn byte_string_value(bytes: &[u8]) -> TomlValue {
    match std::str::from_utf8(bytes) {
        Ok(s) => TomlValue::String(s.to_owned()),
        Err(_) => TomlValue::Array(
            bytes
                .iter()
                .map(|b| TomlValue::Integer(*b as i64))
                .collect(),
        ),
    }
}

/* ------------------------------------------------------------------ */
/* Minimal TOML parser for this schema: `key = value` lines,           */
/* `[[array]]` table arrays, strings/ints/floats/bools/arrays.         */

pub fn parse_toml(input: &str) -> Result<TomlValue, String> {
    let mut root: Vec<(String, TomlValue)> = Vec::new();
    // Current [[section]] being filled, if any.
    let mut section: Option<(String, Vec<(String, TomlValue)>)> = None;

    let flush = |root: &mut Vec<(String, TomlValue)>,
                 section: &mut Option<(String, Vec<(String, TomlValue)>)>| {
        if let Some((name, entries)) = section.take() {
            let table = TomlValue::Table(entries);
            match root.iter_mut().find(|(k, _)| *k == name) {
                Some((_, TomlValue::Array(items))) => items.push(table),
                _ => root.push((name, TomlValue::Array(vec![table]))),
            }
        }
    };

    for (line_no, raw_line) in input.lines().enumerate() {
        let line = strip_comment(raw_line).trim().to_owned();
        if line.is_empty() {
            continue;
        }
        if let Some(inner) = line.strip_prefix("[[").and_then(|s| s.strip_suffix("]]")) {
            flush(&mut root, &mut section);
            section = Some((inner.trim().to_owned(), Vec::new()));
            continue;
        }
        if line.starts_with('[') {
            return Err(format!("line {}: unsupported table header", line_no + 1));
        }
        let Some(eq) = find_unquoted(&line, '=') else {
            return Err(format!("line {}: expected key = value", line_no + 1));
        };
        let key = line[..eq].trim().trim_matches('"').to_owned();
        let value = parse_toml_value(line[eq + 1..].trim())
            .map_err(|e| format!("line {}: {e}", line_no + 1))?;
        match &mut section {
            Some((_, entries)) => entries.push((key, value)),
            None => root.push((key, value)),
        }
    }
    flush(&mut root, &mut section);
    Ok(TomlValue::Table(root))
}

fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        match ch {
            '\\' if in_string => escaped = !escaped,
            '"' if !escaped => in_string = !in_string,
            '#' if !in_string => return &line[..index],
            _ => escaped = false,
        }
    }
    line
}

fn find_unquoted(text: &str, needle: char) -> Option<usize> {
    let mut in_string = false;
    for (index, ch) in text.char_indices() {
        match ch {
            '"' => in_string = !in_string,
            c if c == needle && !in_string => return Some(index),
            _ => {}
        }
    }
    None
}

fn parse_toml_value(text: &str) -> Result<TomlValue, String> {
    let text = text.trim();
    if text == "true" {
        return Ok(TomlValue::Boolean(true));
    }
    if text == "false" {
        return Ok(TomlValue::Boolean(false));
    }
    if let Some(inner) = text.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        return Ok(TomlValue::String(unescape_basic_string(inner)?));
    }
    if let Some(inner) = text.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
        return Ok(TomlValue::String(inner.to_owned()));
    }
    if let Some(inner) = text.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        let mut items = Vec::new();
        for part in split_top_level(inner) {
            let part = part.trim();
            if !part.is_empty() {
                items.push(parse_toml_value(part)?);
            }
        }
        return Ok(TomlValue::Array(items));
    }
    if let Ok(int) = text.replace('_', "").parse::<i64>() {
        return Ok(TomlValue::Integer(int));
    }
    if let Ok(float) = text.replace('_', "").parse::<f64>() {
        // TOML floats must contain '.' or an exponent (or be inf/nan).
        if text.contains(['.', 'e', 'E']) || matches!(text, "inf" | "-inf" | "nan") {
            return Ok(TomlValue::Float(float));
        }
    }
    if text.chars().next().is_some_and(|c| c.is_ascii_digit()) && text.contains(['-', ':']) {
        return Ok(TomlValue::Datetime(text.to_owned()));
    }
    Err(format!("unrecognised value: {text}"))
}

fn split_top_level(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut in_string = false;
    let mut start = 0usize;
    for (index, ch) in text.char_indices() {
        match ch {
            '"' => in_string = !in_string,
            '[' if !in_string => depth += 1,
            ']' if !in_string => depth -= 1,
            ',' if !in_string && depth == 0 => {
                parts.push(text[start..index].to_owned());
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(text[start..].to_owned());
    parts
}

fn unescape_basic_string(text: &str) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                let code = u32::from_str_radix(&hex, 16)
                    .map_err(|_| "invalid \\u escape".to_owned())?;
                out.push(char::from_u32(code).ok_or("invalid unicode escape")?);
            }
            _ => return Err("invalid escape sequence".to_owned()),
        }
    }
    Ok(out)
}

fn escape_basic_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn format_value(value: &TomlValue) -> String {
    match value {
        TomlValue::Boolean(b) => b.to_string(),
        TomlValue::Integer(i) => i.to_string(),
        TomlValue::Float(f) => {
            if f.fract() == 0.0 && f.is_finite() {
                format!("{f:.1}")
            } else {
                f.to_string()
            }
        }
        TomlValue::String(s) => escape_basic_string(s),
        TomlValue::Array(items) => {
            let inner: Vec<String> = items.iter().map(format_value).collect();
            format!("[{}]", inner.join(", "))
        }
        TomlValue::Table(_) => String::new(),
        TomlValue::Datetime(s) => s.clone(),
    }
}

/// Serialise a root table the way `toml::format` does for this schema:
/// scalar keys first, then `[[array]]` sections.
pub fn format_toml(root: &TomlValue) -> String {
    let TomlValue::Table(entries) = root else {
        return String::new();
    };
    let mut out = String::new();
    for (key, value) in entries {
        if !matches!(value, TomlValue::Array(items) if items.iter().all(|i| matches!(i, TomlValue::Table(_))) && !items.is_empty())
        {
            out.push_str(&format!("{key} = {}\n", format_value(value)));
        }
    }
    for (key, value) in entries {
        if let TomlValue::Array(items) = value {
            if items.is_empty() || !items.iter().all(|i| matches!(i, TomlValue::Table(_))) {
                continue;
            }
            for item in items {
                out.push_str(&format!("\n[[{key}]]\n"));
                if let TomlValue::Table(fields) = item {
                    for (field_key, field_value) in fields {
                        out.push_str(&format!("{field_key} = {}\n", format_value(field_value)));
                    }
                }
            }
        }
    }
    out
}

/* ------------------------------------------------------------------ */
/* Project config model.                                               */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectVariableType {
    String,
    Int,
    Float,
}

impl ProjectVariableType {
    fn toml_id(self) -> &'static str {
        match self {
            Self::String => "STRING",
            Self::Int => "INTEGER",
            Self::Float => "FLOAT",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProjectVariableStringSubtype {
    #[default]
    None,
    Filepath,
}

impl ProjectVariableStringSubtype {
    fn toml_id(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::Filepath => "FILEPATH",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProjectVariableValue {
    String(Vec<u8>),
    Int(i64),
    Float(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectVariable {
    pub name: String,
    pub var_type: ProjectVariableType,
    pub value: ProjectVariableValue,
    pub subtype: ProjectVariableStringSubtype,
    pub description: String,
}

/// `eAssetImportMethod` identifiers as stored in TOML.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetImportMethod {
    Link,
    Append,
    AppendReuse,
    Pack,
}

impl AssetImportMethod {
    fn from_id(id: &str) -> Option<Self> {
        match id {
            "LINK" => Some(Self::Link),
            "APPEND" => Some(Self::Append),
            "APPEND_REUSE" => Some(Self::AppendReuse),
            "PACK" => Some(Self::Pack),
            _ => None,
        }
    }

    fn toml_id(self) -> &'static str {
        match self {
            Self::Link => "LINK",
            Self::Append => "APPEND",
            Self::AppendReuse => "APPEND_REUSE",
            Self::Pack => "PACK",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AssetLibraryKind {
    Local {
        path: Vec<u8>,
        use_relative_path: bool,
        uuid: String,
        /// Set when the stored UUID failed to parse: library is disabled
        /// and the bad string kept for the UI, as upstream.
        invalid_uuid: Option<String>,
    },
    Remote {
        url: String,
        access_token: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectAssetLibrary {
    pub name: String,
    pub import_method: AssetImportMethod,
    pub kind: AssetLibraryKind,
}

/// The loaded project (mirrors the parts of `bke::BlenderProject` plus the
/// project-defined asset libraries that upstream registers in preferences).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlenderProjectConfig {
    pub name: String,
    pub root_path: String,
    pub ocio_config_path: Vec<u8>,
    pub splash_image_path: Vec<u8>,
    pub variables: Vec<ProjectVariable>,
    pub asset_libraries: Vec<ProjectAssetLibrary>,
    pub is_dirty: bool,
}

fn is_valid_variable_name(name: &str) -> bool {
    !name.is_empty()
        && !name.as_bytes()[0].is_ascii_digit()
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn find_string<'a>(table: &'a TomlValue, key: &str) -> Result<&'a str, String> {
    table
        .get(key)
        .and_then(TomlValue::as_str)
        .ok_or_else(|| format!("missing or non-string key '{key}'"))
}

/// `TomlProjectVariable::from_toml` with its validation errors.
fn toml_project_variable_from_toml(v: &TomlValue) -> Result<ProjectVariable, String> {
    let name = find_string(v, "name")?.to_owned();
    if !is_valid_variable_name(&name) {
        return Err(format!(
            "Invalid variable name: \"{name}\". Variable names can not be empty, must not \
             start with a digit, and must contain only alphanumeric characters and underscores."
        ));
    }
    let type_id = find_string(v, "type")?;
    let var_type = match type_id {
        "INTEGER" => ProjectVariableType::Int,
        "FLOAT" => ProjectVariableType::Float,
        "STRING" => ProjectVariableType::String,
        other => {
            return Err(format!(
                "invalid value for 'type' expected \"INTEGER\", \"FLOAT\", or \"STRING\", \
                 but got \"{other}\""
            ))
        }
    };
    let value = v.get("value").ok_or("missing key 'value'")?;
    let mut subtype = ProjectVariableStringSubtype::None;
    let parsed_value = match var_type {
        ProjectVariableType::Int => match value {
            TomlValue::Integer(i) => ProjectVariableValue::Int(*i),
            other => {
                return Err(format!(
                    "Actual and declared type of project variable \"value\" do not match. \
                     Got \"{}\", expected an integer",
                    toml_type_name(other)
                ))
            }
        },
        ProjectVariableType::Float => match value {
            TomlValue::Float(f) => ProjectVariableValue::Float(*f),
            other => {
                return Err(format!(
                    "Actual and declared type of project variable \"value\" do not match. \
                     Got \"{}\", expected a float",
                    toml_type_name(other)
                ))
            }
        },
        ProjectVariableType::String => {
            let subtype_id = find_string(v, "subtype")?;
            subtype = match subtype_id {
                "NONE" => ProjectVariableStringSubtype::None,
                "FILEPATH" => ProjectVariableStringSubtype::Filepath,
                other => {
                    return Err(format!(
                        "invalid value for 'subtype' expected \"NONE\" or \"FILEPATH\", \
                         but got \"{other}\""
                    ))
                }
            };
            // File paths may be stored as a byte array (TomlByteString).
            let bytes = if subtype == ProjectVariableStringSubtype::Filepath {
                value.as_byte_string()
            } else {
                value.as_str().map(|s| s.as_bytes().to_vec())
            };
            match bytes {
                Some(bytes) => ProjectVariableValue::String(bytes),
                None => {
                    return Err(format!(
                        "Actual and declared type of project variable \"value\" do not match. \
                         Got \"{}\", expected a string",
                        toml_type_name(value)
                    ))
                }
            }
        }
    };
    let description = v
        .get("description")
        .and_then(TomlValue::as_str)
        .unwrap_or("")
        .to_owned();
    Ok(ProjectVariable {
        name,
        var_type,
        value: parsed_value,
        subtype,
        description,
    })
}

/// `project_variable_add`: append, uniquifying the name like
/// `BlenderProject::new_variable` does.
fn project_variable_add(project: &mut BlenderProjectConfig, mut variable: ProjectVariable) {
    if project.variables.iter().any(|v| v.name == variable.name) {
        let base = variable.name.clone();
        let mut counter = 1u32;
        loop {
            let candidate = format!("{base}_{counter:03}");
            if !project.variables.iter().any(|v| v.name == candidate) {
                variable.name = candidate;
                break;
            }
            counter += 1;
        }
    }
    project.variables.push(variable);
}

fn is_valid_uuid(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    parts.len() == 5
        && [8, 4, 4, 4, 12]
            .iter()
            .zip(&parts)
            .all(|(len, part)| part.len() == *len && part.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// `TomlAssetLibrary::from_toml`.
fn toml_asset_library_from_toml(v: &TomlValue) -> Result<ProjectAssetLibrary, String> {
    let name = find_string(v, "name")?.to_owned();
    let import_id = find_string(v, "import_method")?;
    let import_method = AssetImportMethod::from_id(import_id).ok_or_else(|| {
        format!(
            "invalid value for 'import_method. \"{import_id}\" is not a valid import method"
        )
    })?;
    if v.get("url").is_some() {
        return Ok(ProjectAssetLibrary {
            name,
            import_method,
            kind: AssetLibraryKind::Remote {
                url: find_string(v, "url")?.to_owned(),
                access_token: v
                    .get("access_token")
                    .and_then(TomlValue::as_str)
                    .unwrap_or("")
                    .to_owned(),
            },
        });
    }
    let path = v
        .get("path")
        .and_then(TomlValue::as_byte_string)
        .ok_or("missing or invalid key 'path'")?;
    let use_relative_path = match v.get("use_relative_path") {
        Some(TomlValue::Boolean(b)) => *b,
        _ => return Err("missing or non-boolean key 'use_relative_path'".to_owned()),
    };
    let uuid = v
        .get("uuid")
        .and_then(TomlValue::as_str)
        .unwrap_or("")
        .to_owned();
    let invalid_uuid = if !uuid.is_empty() && !is_valid_uuid(&uuid) {
        Some(uuid.clone())
    } else {
        None
    };
    Ok(ProjectAssetLibrary {
        name,
        import_method,
        kind: AssetLibraryKind::Local {
            path,
            use_relative_path,
            uuid,
            invalid_uuid,
        },
    })
}

/// `create_blender_project_from_toml` (throws upstream; `Err` here).
pub fn create_blender_project_from_toml(
    toml_path: &Path,
    project_root_path: &str,
) -> Result<BlenderProjectConfig, String> {
    let text = std::fs::read_to_string(toml_path)
        .map_err(|e| format!("Failed to open file: {}: {e}", toml_path.display()))?;
    let config = parse_toml(&text)?;
    let version = match config.get("schema_version") {
        Some(TomlValue::Integer(v)) => *v,
        _ => return Err("missing or non-integer key 'schema_version'".to_owned()),
    };
    if version > PROJECT_SCHEMA_VERSION {
        return Err(format!(
            "Too new project schema version! expected a value equal or below: \
             {PROJECT_SCHEMA_VERSION}"
        ));
    }
    // Older versions would be upgraded here; schema 1 is the first.
    let name = find_string(&config, "name")?.to_owned();
    if name.is_empty() {
        return Err(
            "Couldn't initialize the project because the project name was empty".to_owned(),
        );
    }
    let mut project = BlenderProjectConfig {
        name,
        root_path: project_root_path.to_owned(),
        is_dirty: true,
        ..Default::default()
    };
    if let Some(ocio) = config.get("ocio_config") {
        project.ocio_config_path = ocio
            .as_byte_string()
            .ok_or("invalid 'ocio_config' value")?;
    }
    if let Some(TomlValue::Array(variables)) = config.get("variables") {
        for variable in variables {
            let parsed = toml_project_variable_from_toml(variable)?;
            project_variable_add(&mut project, parsed);
        }
    }
    if let Some(TomlValue::Array(libraries)) = config.get("asset_libraries") {
        for library in libraries {
            project
                .asset_libraries
                .push(toml_asset_library_from_toml(library)?);
        }
    }
    if let Some(splash) = config.get("splash_image") {
        project.splash_image_path = splash
            .as_byte_string()
            .ok_or("invalid 'splash_image' value")?;
    }
    project.is_dirty = false;
    Ok(project)
}

/// `project_variables_to_toml`.
fn project_variables_to_toml(project: &BlenderProjectConfig) -> TomlValue {
    let mut array = Vec::new();
    for variable in &project.variables {
        let mut table = vec![
            ("name".to_owned(), TomlValue::String(variable.name.clone())),
            (
                "type".to_owned(),
                TomlValue::String(variable.var_type.toml_id().to_owned()),
            ),
        ];
        match &variable.value {
            ProjectVariableValue::Int(v) => {
                table.push(("value".to_owned(), TomlValue::Integer(*v)));
            }
            ProjectVariableValue::Float(v) => {
                table.push(("value".to_owned(), TomlValue::Float(*v)));
            }
            ProjectVariableValue::String(bytes) => {
                let value = if variable.subtype == ProjectVariableStringSubtype::Filepath {
                    byte_string_value(bytes)
                } else {
                    TomlValue::String(String::from_utf8_lossy(bytes).into_owned())
                };
                table.push(("value".to_owned(), value));
                table.push((
                    "subtype".to_owned(),
                    TomlValue::String(variable.subtype.toml_id().to_owned()),
                ));
            }
        }
        if !variable.description.is_empty() {
            table.push((
                "description".to_owned(),
                TomlValue::String(variable.description.clone()),
            ));
        }
        array.push(TomlValue::Table(table));
    }
    TomlValue::Array(array)
}

/// `project_asset_libraries_to_toml`.
fn project_asset_libraries_to_toml(project: &BlenderProjectConfig) -> TomlValue {
    let mut array = Vec::new();
    for library in &project.asset_libraries {
        let mut table = vec![
            ("name".to_owned(), TomlValue::String(library.name.clone())),
            (
                "import_method".to_owned(),
                TomlValue::String(library.import_method.toml_id().to_owned()),
            ),
        ];
        match &library.kind {
            AssetLibraryKind::Remote { url, access_token } => {
                table.push(("url".to_owned(), TomlValue::String(url.clone())));
                if !access_token.is_empty() {
                    table.push((
                        "access_token".to_owned(),
                        TomlValue::String(access_token.clone()),
                    ));
                }
            }
            AssetLibraryKind::Local {
                path,
                use_relative_path,
                uuid,
                ..
            } => {
                table.push(("path".to_owned(), byte_string_value(path)));
                table.push((
                    "use_relative_path".to_owned(),
                    TomlValue::Boolean(*use_relative_path),
                ));
                table.push(("uuid".to_owned(), TomlValue::String(uuid.clone())));
            }
        }
        array.push(TomlValue::Table(table));
    }
    TomlValue::Array(array)
}

/// `create_toml_from_blender_project`.
pub fn create_toml_from_blender_project(project: &BlenderProjectConfig) -> TomlValue {
    let mut table = vec![
        (
            "schema_version".to_owned(),
            TomlValue::Integer(PROJECT_SCHEMA_VERSION),
        ),
        ("name".to_owned(), TomlValue::String(project.name.clone())),
    ];
    if !project.ocio_config_path.is_empty() {
        table.push((
            "ocio_config".to_owned(),
            byte_string_value(&project.ocio_config_path),
        ));
    }
    if !project.variables.is_empty() {
        table.push(("variables".to_owned(), project_variables_to_toml(project)));
    }
    if !project.asset_libraries.is_empty() {
        table.push((
            "asset_libraries".to_owned(),
            project_asset_libraries_to_toml(project),
        ));
    }
    if !project.splash_image_path.is_empty() {
        table.push((
            "splash_image".to_owned(),
            byte_string_value(&project.splash_image_path),
        ));
    }
    TomlValue::Table(table)
}

fn config_toml_path(root_path: &str) -> PathBuf {
    Path::new(root_path)
        .join(BLENDER_PROJECT_CONFIG_DIR)
        .join(BLENDER_PROJECT_CONFIG_FILE)
}

/// `BKE_blender_project_config_file_write`. `on_saved` stands in for the
/// recent-projects update (skipped in background mode upstream).
pub fn bke_blender_project_config_file_write(
    project: &mut BlenderProjectConfig,
    background: bool,
    mut on_saved: impl FnMut(&BlenderProjectConfig),
) -> bool {
    let config_dir = Path::new(&project.root_path).join(BLENDER_PROJECT_CONFIG_DIR);
    if std::fs::create_dir_all(&config_dir).is_err() {
        return false;
    }
    let toml_path = config_dir.join(BLENDER_PROJECT_CONFIG_FILE);
    let text = format_toml(&create_toml_from_blender_project(project));
    if std::fs::write(&toml_path, text).is_err() {
        return false;
    }
    project.is_dirty = false;
    if !background {
        on_saved(project);
    }
    true
}

/// `BKE_blender_project_config_autosave`: only when the user preference
/// enables project saving and the project is dirty.
pub fn bke_blender_project_config_autosave(
    project: Option<&mut BlenderProjectConfig>,
    pref_project_save: bool,
    background: bool,
) -> bool {
    if !pref_project_save {
        return false;
    }
    match project {
        Some(project) if project.is_dirty => {
            bke_blender_project_config_file_write(project, background, |_| {})
        }
        _ => false,
    }
}

/// `BKE_blender_project_init_from_root_path`.
pub fn bke_blender_project_init_from_root_path(
    project_root_path: &str,
) -> Result<BlenderProjectConfig, String> {
    if !Path::new(project_root_path).is_dir() {
        return Err(format!(
            "Project root path '{project_root_path}', is not a directory"
        ));
    }
    let toml_path = config_toml_path(project_root_path);
    if !toml_path.is_file() {
        return Err("Project has no project.toml file".to_owned());
    }
    // On error upstream clears any partially created project.
    create_blender_project_from_toml(&toml_path, project_root_path)
        .map_err(|e| format!("Failed loading project from toml: \n{e}"))
}

/// Ordered map view of a parsed config, for callers that want raw access.
pub fn config_as_map(config: &TomlValue) -> BTreeMap<String, TomlValue> {
    match config {
        TomlValue::Table(entries) => entries.iter().cloned().collect(),
        _ => BTreeMap::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_project() -> BlenderProjectConfig {
        BlenderProjectConfig {
            name: "My Project".into(),
            root_path: "/tmp/proj".into(),
            ocio_config_path: b"/tmp/Caf\xe9/config.ocio".to_vec(),
            splash_image_path: Vec::new(),
            variables: vec![
                ProjectVariable {
                    name: "Count".into(),
                    var_type: ProjectVariableType::Int,
                    value: ProjectVariableValue::Int(3),
                    subtype: ProjectVariableStringSubtype::None,
                    description: "how many".into(),
                },
                ProjectVariable {
                    name: "MyPath".into(),
                    var_type: ProjectVariableType::String,
                    value: ProjectVariableValue::String(b"/tmp/Caf\xe9".to_vec()),
                    subtype: ProjectVariableStringSubtype::Filepath,
                    description: String::new(),
                },
            ],
            asset_libraries: vec![ProjectAssetLibrary {
                name: "Library".into(),
                import_method: AssetImportMethod::Append,
                kind: AssetLibraryKind::Local {
                    path: b"/tmp/Caf\xe9".to_vec(),
                    use_relative_path: false,
                    uuid: String::new(),
                    invalid_uuid: None,
                },
            }],
            is_dirty: true,
        }
    }

    #[test]
    fn toml_roundtrip_with_non_utf8_paths() {
        let project = sample_project();
        let text = format_toml(&create_toml_from_blender_project(&project));
        let parsed = parse_toml(&text).unwrap();
        // Rebuild through the file-based loader using a temp dir.
        let dir = std::env::temp_dir().join("bk10_project_config_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(BLENDER_PROJECT_CONFIG_DIR)).unwrap();
        std::fs::write(
            dir.join(BLENDER_PROJECT_CONFIG_DIR).join(BLENDER_PROJECT_CONFIG_FILE),
            &text,
        )
        .unwrap();
        let loaded =
            bke_blender_project_init_from_root_path(dir.to_str().unwrap()).unwrap();
        assert_eq!(loaded.name, "My Project");
        assert_eq!(loaded.ocio_config_path, b"/tmp/Caf\xe9/config.ocio");
        assert_eq!(loaded.variables.len(), 2);
        assert_eq!(loaded.variables[0].value, ProjectVariableValue::Int(3));
        assert_eq!(
            loaded.variables[1].value,
            ProjectVariableValue::String(b"/tmp/Caf\xe9".to_vec())
        );
        assert_eq!(loaded.asset_libraries.len(), 1);
        assert!(!loaded.is_dirty);
        assert_eq!(parsed.get("schema_version"), Some(&TomlValue::Integer(1)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn validation_errors() {
        let bad_name = parse_toml(
            "schema_version = 1\nname = \"P\"\n[[variables]]\nname = \"9bad\"\n\
             type = \"INTEGER\"\nvalue = 1\n",
        )
        .unwrap();
        let TomlValue::Array(vars) = bad_name.get("variables").unwrap() else {
            panic!("variables array");
        };
        assert!(toml_project_variable_from_toml(&vars[0]).is_err());

        let mismatch = parse_toml(
            "[[variables]]\nname = \"V\"\ntype = \"INTEGER\"\nvalue = \"text\"\n",
        )
        .unwrap();
        let TomlValue::Array(vars) = mismatch.get("variables").unwrap() else {
            panic!("variables array");
        };
        let err = toml_project_variable_from_toml(&vars[0]).unwrap_err();
        assert!(err.contains("expected an integer"), "{err}");
    }
}
