//! Generate Python type stubs (.pyi) from RST API documentation.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/sphinx_stub_gen.py";
pub const ORIGINAL_LINES: u32 = 1961;
pub const STATUS: &str = "written-partial: docutils RST parsing replaced by a line-based directive parser (extraction, type conversion, rendering and main flow written)";
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
pub const ALL: &[&str] = &["main"];
pub const USE_SHARED_RNA_ENUM_ITEMS_STATIC: bool = true;
pub const ENUM_ALIASES_MODULE: &str = "_rna_enums";
pub const API_DIRECTIVES: &[&str] = &["class", "function", "data", "attribute",
    "method", "staticmethod", "classmethod"];
pub const MODULE_DIRECTIVES: &[&str] = &["module", "currentmodule"];
pub const TRANSPARENT_DIRECTIVES: &[&str] = &["details"];
pub const PRESERVED_ROLES: &[&str] = &["class", "attr", "meth", "func", "data", "mod", "obj", "ref"];
pub const EXCLUDED_MODULES: &[&str] = &["aud", "aud.*"];
pub const CLASS_BASES: &[(&str, &str, &[(&str, &str)])] = &[
    ("mathutils", "Color", &[("Sequence[float]", "collections.abc")]),
    ("mathutils", "Euler", &[("Sequence[float]", "collections.abc")]),
    ("mathutils", "Quaternion", &[("Sequence[float]", "collections.abc")]),
    ("mathutils", "Vector", &[("Sequence[float]", "collections.abc")]),
    ("mathutils", "Matrix", &[("Sequence[Sequence[float]]", "collections.abc")])];
pub const SEQUENCE_ELEM_TYPES: &[(&str, &str, &str)] = &[
    ("mathutils", "Color", "float"), ("mathutils", "Euler", "float"),
    ("mathutils", "Quaternion", "float"), ("mathutils", "Vector", "float"),
    ("mathutils", "Matrix", "Vector")];
/// Non-builtin entries of STDLIB_TYPE_MODULES (builtin classes map to "builtins").
pub const STDLIB_TYPE_MODULES: &[(&str, &str)] = &[("Any", "typing"), ("BinaryIO", "typing"),
    ("Literal", "typing"), ("Self", "typing"), ("Buffer", "collections.abc"),
    ("Callable", "collections.abc"), ("Generator", "collections.abc"),
    ("Iterable", "collections.abc"), ("Iterator", "collections.abc"),
    ("MutableSequence", "collections.abc"), ("Sequence", "collections.abc"),
    ("ModuleType", "types")];
pub fn stdlib_module(name: &str) -> Option<&'static str> {
    STDLIB_TYPE_MODULES.iter().find(|(n, _)| *n == name).map(|(_, m)| *m)
        .or_else(|| if is_builtin_type(name) { Some("builtins") } else { None }) }
fn is_builtin_type(name: &str) -> bool { matches!(name, "bool" | "bytearray" | "bytes" |
    "complex" | "dict" | "float" | "frozenset" | "int" | "list" | "object" | "range" |
    "set" | "slice" | "str" | "tuple" | "type" | "memoryview" | "property" |
    "classmethod" | "staticmethod" | "super" | "enumerate" | "filter" | "map" |
    "reversed" | "zip" | "BaseException" | "Exception") }
#[derive(Clone, Debug, Default, PartialEq)] pub struct State { pub parse_errors: usize,
    pub structure_errors: usize, pub undocumented_errors: usize, pub type_ref_errors: usize,
    pub dotted_ref_errors: BTreeSet<(String, String)> }
#[derive(Clone, Debug, Default, PartialEq)] pub struct MethodInfo { pub name: String,
    pub params: String, pub return_type: Option<String>, pub is_static: bool,
    pub is_classmethod: bool, pub is_overload: bool,
    pub body_param_types: BTreeMap<String, String> }
#[derive(Clone, Debug, Default, PartialEq)] pub struct AttrInfo { pub name: String,
    pub type_str: Option<String> }
#[derive(Clone, Debug, Default, PartialEq)] pub struct ClassInfo { pub name: String,
    pub init_params: Option<String>, pub bases: Vec<String>,
    pub init_param_types: BTreeMap<String, String>, pub methods: Vec<MethodInfo>,
    pub attributes: Vec<AttrInfo> }
#[derive(Clone, Debug, Default, PartialEq)] pub struct FunctionInfo { pub name: String,
    pub params: String, pub return_type: Option<String>,
    pub body_param_types: BTreeMap<String, String> }
#[derive(Clone, Debug, Default, PartialEq)] pub struct DataInfo { pub name: String,
    pub type_str: Option<String> }
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)] pub struct TypeRefError {
    pub reference: String, pub module: String, pub defined_in: Vec<String>, pub is_ambiguous: bool }
#[derive(Clone, Debug, Default, PartialEq)] pub struct ModuleInfo { pub name: String,
    pub classes: Vec<ClassInfo>, pub functions: Vec<FunctionInfo>, pub data: Vec<DataInfo> }
#[derive(Clone, Debug, Default)] pub struct ClassLocations {
    pub module_names: BTreeSet<String>,
    pub module_from_class_name: BTreeMap<String, Vec<String>> }
impl ClassLocations {
    pub fn new(modules: &BTreeMap<String, ModuleInfo>) -> Self { let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (mod_name, module) in modules { for cls in &module.classes {
            let names = map.entry(cls.name.clone()).or_default();
            if !names.contains(mod_name) { names.push(mod_name.clone()); } } }
        Self { module_names: modules.keys().cloned().collect(), module_from_class_name: map } }
    pub fn modules_defining(&self, name: &str) -> Vec<String> {
        self.module_from_class_name.get(name).cloned().unwrap_or_default() }
    pub fn module_of(&self, reference: &str, current_module: &str) -> Option<String> {
        let (module, name) = match reference.rfind('.') {
            Some(i) => (&reference[..i], &reference[i + 1..]), None => ("", reference) };
        let defined = self.modules_defining(name);
        if !module.is_empty() { return if defined.iter().any(|m| m == module) {
            Some(module.to_string()) } else { None }; }
        if defined.iter().any(|m| m == current_module) { return Some(current_module.to_string()); }
        if defined.len() == 1 { Some(defined[0].clone()) } else { None } }
}
pub fn is_word_char(c: char) -> bool { c.is_alphanumeric() || c == '_' }
pub fn split_leading_ident(s: &str) -> (String, String) {
    let end = s.find(|c: char| !is_word_char(c)).unwrap_or(s.len());
    (s[..end].to_string(), s[end..].to_string()) }
pub fn params_startswith(params: &str, name: &str) -> bool {
    params.starts_with(name) && (params.len() == name.len()
        || !is_word_char(params[name.len()..].chars().next().unwrap())) }
pub fn contains_word(text: &str, word: &str) -> bool { let mut pos = 0;
    while let Some(found) = text[pos..].find(word) { let idx = pos + found;
        let before_ok = idx == 0 || { let c = text[..idx].chars().last().unwrap();
            !is_word_char(c) && c != '.' };
        let after_ok = idx + word.len() >= text.len()
            || !is_word_char(text[idx + word.len()..].chars().next().unwrap());
        if before_ok && after_ok { return true; } pos = idx + 1; } false }
pub fn replace_class_roles(text: &str, f: impl Fn(&str) -> String) -> String {
    let marker = ":class:`"; let mut parts = String::new(); let mut pos = 0;
    while let Some(found) = text[pos..].find(marker) { let idx = pos + found;
        parts.push_str(&text[pos..idx]); let start = idx + marker.len();
        match text[start..].find('`') { Some(end) => { parts.push_str(&f(&text[start..start + end]));
                pos = start + end + 1; }
            None => { parts.push_str(&text[idx..]); pos = text.len(); break; } } }
    parts.push_str(&text[pos..]); parts }
pub fn iter_class_roles(text: &str) -> Vec<String> { let mut out = Vec::new();
    replace_class_roles(text, |r| { out.push(r.to_string()); String::new() }); out }
pub fn find_rna_enum_words(text: &str) -> Vec<String> { let marker = "rna_enum_";
    let mut out = Vec::new(); let mut pos = 0;
    while let Some(found) = text[pos..].find(marker) { let idx = pos + found;
        if idx > 0 && is_word_char(text[..idx].chars().last().unwrap()) { pos = idx + 1; continue; }
        let mut end = idx + marker.len();
        while end < text.len() && is_word_char(text[end..].chars().next().unwrap()) {
            end += text[end..].chars().next().unwrap().len_utf8(); }
        out.push(text[idx..end].to_string()); pos = end; } out }
pub fn parse_bracket_pair(text: &str) -> Option<(String, String)> {
    let bracket = text.find('[')?; if !text.ends_with(']') { return None; }
    let (name, element) = (&text[..bracket], &text[bracket + 1..text.len() - 1]);
    if name.is_empty() || element.is_empty()
        || !name.chars().all(is_word_char) || !element.chars().all(is_word_char) { return None; }
    Some((name.to_string(), element.to_string())) }
pub fn strip_outer_parens(params: &str) -> Result<&str, String> {
    if params.starts_with('(') && params.ends_with(')') { Ok(&params[1..params.len() - 1]) }
    else { Err(format!("Input is expected to be wrapped by parentheses: {}", params)) } }
/// Split a parameter list on top-level commas.
pub fn split_params(inner: &str) -> Vec<String> { let mut out = Vec::new();
    let (mut depth, mut start) = (0i64, 0usize);
    for (i, ch) in inner.char_indices() { match ch { '(' | '[' | '{' => depth += 1,
        ')' | ']' | '}' => depth -= 1, ',' if depth == 0 => {
            out.push(inner[start..i].trim().to_string()); start = i + 1; } _ => {} } }
    let last = inner[start..].trim(); if !last.is_empty() { out.push(last.to_string()); } out }
pub fn param_name(param: &str) -> String { let param = param.trim().trim_start_matches('*');
    split_leading_ident(param).0 }
/// split_signature: `(params) -> RetType` (params kept verbatim, trimmed).
pub fn split_signature(sig: &str) -> (String, Option<String>) { let sig = sig.trim();
    if sig.is_empty() { return ("()".into(), None); }
    // Find the matching close paren of the leading group.
    let mut depth = 0i64; let mut close = None;
    for (i, ch) in sig.char_indices() { match ch { '(' => depth += 1,
        ')' => { depth -= 1; if depth == 0 { close = Some(i); break; } } _ => {} } }
    match close { Some(i) => { let rest = sig[i + 1..].trim();
            let ret = rest.strip_prefix("->").map(|r| r.trim().to_string());
            (sig[..=i].to_string(), ret) }
        None => (sig.to_string(), None) } }
/// Root identifiers in default values: `(b=IntegrationType.MEAN, d=print)`.
pub fn extract_default_root_names(params: &str) -> BTreeSet<String> { let mut names = BTreeSet::new();
    let inner = strip_outer_parens(params).unwrap_or(params);
    for param in split_params(inner) { if let Some((_, default)) = param.split_once('=') {
        let chars: Vec<char> = default.chars().collect(); let mut i = 0;
        while i < chars.len() { if is_word_char(chars[i]) && !chars[i].is_ascii_digit() {
                let start = i; while i < chars.len() && is_word_char(chars[i]) { i += 1; }
                let ident: String = chars[start..i].iter().collect();
                if !matches!(ident.as_str(), "True" | "False" | "None") { names.insert(ident); }
                // Skip the attribute chain: only the root is recorded.
                while i < chars.len() && chars[i] == '.' { i += 1;
                    while i < chars.len() && is_word_char(chars[i]) { i += 1; } } }
            else { i += 1; } } } }
    names }
#[derive(Clone, Debug, PartialEq)] pub struct Directive { pub kind: String, pub argument: String,
    pub indent: usize, pub line: usize, pub noindex: bool,
    pub fields: BTreeMap<String, String> }
/// Line-based RST directive scan: `.. kind:: argument` plus indented
/// `:field:` entries and the `:noindex:` option. Transparent directives
/// (details) are skipped so their content surfaces at the parent level.
pub fn scan_directives(source: &str) -> Vec<Directive> { let lines: Vec<&str> = source.lines().collect();
    let mut directives = Vec::new(); let mut i = 0;
    while i < lines.len() { let line = lines[i];
        let indent = line.len() - line.trim_start().len();
        let trimmed = line.trim_start();
        let parsed = trimmed.strip_prefix(".. ").and_then(|rest| {
            let (kind, argument) = rest.split_once("::")?;
            Some((kind.trim().to_string(), argument.trim().to_string())) });
        match parsed { Some((kind, argument)) if API_DIRECTIVES.contains(&kind.as_str())
                || MODULE_DIRECTIVES.contains(&kind.as_str()) => {
                let mut fields = BTreeMap::new(); let mut noindex = false;
                let mut j = i + 1;
                while j < lines.len() { let body = lines[j];
                    if body.trim().is_empty() { j += 1; continue; }
                    let body_indent = body.len() - body.trim_start().len();
                    if body_indent <= indent { break; }
                    let text = body.trim();
                    if text == ":noindex:" { noindex = true; }
                    else if text.starts_with(':') { if let Some(end) = text[1..].find(':') {
                        let name = &text[1..1 + end];
                        let value = text[1 + end + 1..].trim();
                        if !value.is_empty() { fields.insert(name.to_string(), value.to_string()); }
                        else { // value on following indented lines
                            let mut collected = Vec::new(); let mut k = j + 1;
                            while k < lines.len() && (lines[k].trim().is_empty()
                                || lines[k].len() - lines[k].trim_start().len() > body_indent) {
                                if !lines[k].trim().is_empty() { collected.push(lines[k].trim()); }
                                k += 1; }
                            fields.insert(name.to_string(), collected.join(" ")); j = k - 1; } } }
                    j += 1; }
                // :noindex: on a non-callable drops the directive.
                let is_callable = matches!(kind.as_str(), "method" | "staticmethod" | "classmethod");
                if !(noindex && !is_callable) { directives.push(Directive { kind, argument,
                    indent, line: i + 1, noindex, fields }); }
                i += 1; }
            _ => i += 1 } }
    directives }
fn body_param_types(fields: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    fields.iter().filter_map(|(k, v)| k.strip_prefix("type ")
        .map(|name| (name.to_string(), v.clone()))).collect() }
pub fn check_params_consistent(qual_name: &str, params: &str,
        fields: &BTreeMap<String, String>, source_name: &str, state: &mut State) -> Vec<String> {
    let inner = strip_outer_parens(params).unwrap_or("");
    let mut warnings = Vec::new(); let mut arg_names = BTreeSet::new();
    let mut variadic = false;
    for param in split_params(inner) { if param == "/" || param == "*" { continue; }
        if param.starts_with('*') { variadic = true; continue; }
        let name = param_name(&param); if name.is_empty() { continue; }
        arg_names.insert(name.clone());
        let has_param = fields.contains_key(&format!("param {}", name));
        let has_type = fields.contains_key(&format!("type {}", name));
        let issue = if !has_param && !has_type { Some(format!("param '{}' is undocumented", name)) }
            else if !has_param { Some(format!("param '{}' has no :param:", name)) }
            else if !has_type { Some(format!("param '{}' has no :type:", name)) } else { None };
        if let Some(issue) = issue { state.undocumented_errors += 1;
            warnings.push(format!("Warning: {}: {}: {}", source_name, qual_name, issue)); } }
    if !variadic { for key in fields.keys() { for prefix in ["param ", "type "] {
        if let Some(pname) = key.strip_prefix(prefix) { if !arg_names.contains(pname) {
            state.undocumented_errors += 1;
            warnings.push(format!("Warning: {}: {}: orphan ':{}{}:' (no matching argument)",
                source_name, qual_name, prefix, pname)); } break; } } } }
    warnings }
fn extract_callable(directive: &Directive, class_name: Option<&str>,
        source_name: &str, state: &mut State)
        -> (String, String, Option<String>, BTreeMap<String, String>) {
    let (name, rest) = split_leading_ident(&directive.argument);
    let (params, mut return_type) = split_signature(rest.trim());
    if return_type.is_none() { return_type = directive.fields.get("rtype").cloned(); }
    let qual = match class_name { Some(c) => format!("{}.{}", c, name), None => name.clone() };
    check_params_consistent(&qual, &params, &directive.fields, source_name, state);
    (name, params, return_type, body_param_types(&directive.fields)) }
/// extract_class: bases vs constructor params. A parenthesised list of bare
/// identifiers is bases, unless a single identifier has a `:type:` field
/// (then it is a constructor parameter, e.g. KDTree(size)); defaults/`/`
/// make it constructor params.
pub fn extract_class(directive: &Directive, children: &[Directive],
        source_name: &str, state: &mut State) -> ClassInfo {
    let (name, rest) = split_leading_ident(&directive.argument);
    let rest = rest.trim().to_string();
    let init_param_types = body_param_types(&directive.fields);
    let (mut init_params, mut bases) = (None, Vec::new());
    if rest.starts_with('(') { let inner = strip_outer_parens(&rest).unwrap_or("");
        let parts = split_params(inner);
        let bare_idents: Vec<String> = parts.iter().map(|p| param_name(p)).collect();
        let all_bare = parts.iter().all(|p| !p.is_empty()
            && p.chars().all(is_word_char));
        if all_bare && !parts.is_empty() { bases = bare_idents; }
        else if !inner.is_empty() { init_params = Some(rest.clone()); } }
    if bases.len() == 1 && init_params.is_none() && init_param_types.contains_key(&bases[0]) {
        init_params = Some(rest.clone()); bases = Vec::new(); }
    else if !bases.is_empty() && init_params.is_none()
        && bases.iter().any(|b| init_param_types.contains_key(b)) {
        state.structure_errors += 1; }
    if let Some(params) = &init_params {
        check_params_consistent(&name, params, &directive.fields, source_name, state); }
    let mut cls = ClassInfo { name: name.clone(), init_params, bases,
        init_param_types, methods: Vec::new(), attributes: Vec::new() };
    for child in children { match child.kind.as_str() {
        "method" | "staticmethod" | "classmethod" => {
            let (mname, params, return_type, types) =
                extract_callable(child, Some(&name), source_name, state);
            cls.methods.push(MethodInfo { name: mname, params, return_type,
                is_static: child.kind == "staticmethod",
                is_classmethod: child.kind == "classmethod",
                is_overload: child.noindex, body_param_types: types }); }
        "attribute" | "data" => cls.attributes.push(AttrInfo {
            name: child.argument.trim().to_string(),
            type_str: child.fields.get("type").cloned() }),
        _ => {} } }
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for method in &cls.methods { *counts.entry(method.name.clone()).or_default() += 1; }
    for method in &mut cls.methods { if counts[&method.name] > 1 { method.is_overload = true; } }
    cls }
/// parse_rst_file: top-level directives only; class children are the
/// directives indented under the class.
pub fn parse_rst(source: &str, source_name: &str, state: &mut State) -> ModuleInfo {
    let directives = scan_directives(source);
    let mut module = ModuleInfo::default();
    let min_indent = directives.iter().map(|d| d.indent).min().unwrap_or(0);
    let mut i = 0;
    while i < directives.len() { let directive = &directives[i];
        if directive.indent > min_indent { i += 1; continue; }
        match directive.kind.as_str() {
            "module" | "currentmodule" => module.name = directive.argument.clone(),
            "class" => { let mut children = Vec::new(); let mut j = i + 1;
                while j < directives.len() && directives[j].indent > directive.indent {
                    children.push(directives[j].clone()); j += 1; }
                module.classes.push(extract_class(directive, &children, source_name, state));
                i = j; continue; }
            "function" => { let (name, params, return_type, types) =
                    extract_callable(directive, None, source_name, state);
                module.functions.push(FunctionInfo { name, params, return_type,
                    body_param_types: types }); }
            "method" | "staticmethod" | "classmethod" => { state.structure_errors += 1; }
            "data" => module.data.push(DataInfo { name: directive.argument.trim().to_string(),
                type_str: directive.fields.get("type").cloned() }),
            _ => {} }
        i += 1; }
    module }
/// parse_enum_items over (label, field names) extracted from enum RST files.
pub fn parse_enum_items(files: &[(String, String)]) -> BTreeMap<String, Vec<String>> {
    let mut map = BTreeMap::new();
    for (_, source) in files { let mut label = None;
        for line in source.lines() { let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix(".. _") {
                let name = rest.trim_end_matches(':');
                if name.starts_with("rna_enum_") { label = Some(name.to_string()); break; } } }
        let Some(label) = label else { continue };
        let mut items = Vec::new();
        for line in source.lines() { let trimmed = line.trim();
            if trimmed.starts_with(':') { if let Some(end) = trimmed[1..].find(':') {
                items.push(trimmed[1..1 + end].to_string()); } } }
        if !items.is_empty() { map.insert(label, items); } }
    map }
pub fn render_enum_aliases(enum_alias_map: &BTreeMap<String, Vec<String>>) -> Option<String> {
    if enum_alias_map.is_empty() { return None; }
    let mut lines = vec!["# Auto-generated by sphinx_stub_gen.py - do not edit".to_string(),
        "from __future__ import annotations".into(), String::new(),
        "from typing import Literal, TypeAlias".into(), String::new()];
    for (name, items) in enum_alias_map { lines.push(format!("{}: TypeAlias = Literal[{}]",
        name, items.iter().map(|v| format!("'{}'", v)).collect::<Vec<_>>().join(", "))); }
    Some(lines.join("\n") + "\n") }
pub type Imports = BTreeSet<(String, String)>;
pub fn resolve_class_ref(fqn: &str, imports: &mut Imports, current_module: &str,
        locations: &ClassLocations) -> String {
    let (module, short) = match fqn.rfind('.') {
        Some(i) => (&fqn[..i], &fqn[i + 1..]), None => ("", fqn) };
    let mut actual = locations.module_of(fqn, current_module);
    if actual.is_none() { actual = Some(module.to_string());
        if let Some(stdlib) = stdlib_module(short) {
            if module.is_empty() || module == stdlib {
                actual = Some(if stdlib == "builtins" { String::new() } else { stdlib.into() }); } } }
    if let Some(actual) = actual { if !actual.is_empty() && actual != current_module {
        imports.insert((actual, short.to_string())); } }
    short.to_string() }
pub fn track_stdlib_imports(text: &str, imports: &mut Imports) {
    let text = replace_class_roles(text, |_| String::new());
    for (name, module) in STDLIB_TYPE_MODULES {
        if *module != "builtins" && contains_word(&text, name) {
            imports.insert((module.to_string(), name.to_string())); } } }
pub fn track_imports(text: &str, imports: &mut Imports, current_module: &str,
        locations: &ClassLocations, enum_alias_map: &BTreeMap<String, Vec<String>>) {
    if text.contains("rna_enum_") { for word in find_rna_enum_words(text) {
        if enum_alias_map.contains_key(&word) {
            imports.insert((ENUM_ALIASES_MODULE.into(), word)); } } }
    for name in ["bpy_prop_collection", "bpy_prop_array", "bpy_struct"] {
        if text.contains(name) { if let Some(loc) = locations.module_of(name, current_module) {
            if loc != current_module { imports.insert((loc, name.into())); } } } }
    for mod_name in ["collections.abc", "contextlib", "datetime", "mathutils", "sys", "bpy"] {
        if text.contains(&format!("{}.", mod_name)) {
            imports.insert(("__bare__".into(), mod_name.into())); } } }
pub fn resolve_dotted_refs(text: &str, locations: &ClassLocations, current_module: &str,
        imports: &mut Imports, state: &mut State) -> String {
    let mut out = String::new(); let mut rest = text;
    while !rest.is_empty() { let ch = rest.chars().next().unwrap();
        if ch.is_lowercase() && (out.is_empty()
                || !is_word_char(out.chars().last().unwrap())) {
            // Read a dotted identifier chain.
            let mut end = 0; let bytes: Vec<char> = rest.chars().collect();
            while end < bytes.len() { while end < bytes.len() && is_word_char(bytes[end]) { end += 1; }
                if end < bytes.len() && bytes[end] == '.' { end += 1; } else { break; } }
            let fqn: String = bytes[..end].iter().collect();
            let fqn = fqn.trim_end_matches('.');
            if let Some(dot) = fqn.rfind('.') { let final_part = &fqn[dot + 1..];
                if final_part.len() >= 2 && final_part.chars().next().unwrap().is_uppercase() {
                    if let Some(module) = locations.module_of(fqn, current_module) {
                        if module != current_module {
                            imports.insert((module, final_part.to_string())); }
                        out.push_str(final_part); rest = &rest[fqn.len()..]; continue; }
                    else if locations.module_names.contains(&fqn[..dot]) {
                        state.dotted_ref_errors.insert((fqn.to_string(),
                            current_module.to_string())); } } }
            out.push_str(fqn); rest = &rest[fqn.len()..]; }
        else { out.push(ch); rest = &rest[ch.len_utf8()..]; } }
    out }
pub fn strip_collection_wrappers(text: &str,
        collection_element_map: &BTreeMap<String, String>) -> String {
    let mut out = String::new(); let mut rest = text;
    while !rest.is_empty() { let (ident, tail) = split_leading_ident(rest);
        if !ident.is_empty() && collection_element_map.contains_key(&ident)
            && tail.starts_with('[') {
            if let Some(close) = tail.find(']') { let element = &tail[1..close];
                if !element.is_empty() && element.chars().all(is_word_char) {
                    out.push_str(&ident); rest = &tail[close + 1..]; continue; } } }
        let ch = rest.chars().next().unwrap(); out.push(ch); rest = &rest[ch.len_utf8()..]; }
    out }
pub fn convert_rst_type(type_str: &str, imports: &mut Imports, current_module: &str,
        locations: &ClassLocations, enum_alias_map: &BTreeMap<String, Vec<String>>,
        collection_element_map: &BTreeMap<String, String>, state: &mut State) -> String {
    if type_str.is_empty() { imports.insert(("typing".into(), "Any".into())); return "Any".into(); }
    track_stdlib_imports(type_str, imports);
    let mut result = type_str.to_string();
    if result.contains(":class:") { let mut collected = Imports::new();
        result = replace_class_roles(&result, |r| {
            let mut local = Imports::new();
            let resolved = resolve_class_ref(r, &mut local, current_module, locations);
            collected.extend(local); resolved });
        imports.extend(collected); }
    result = result.replace("``", "");
    result = resolve_dotted_refs(&result, locations, current_module, imports, state);
    track_imports(&result, imports, current_module, locations, enum_alias_map);
    strip_collection_wrappers(result.trim(), collection_element_map) }
pub fn convert_params_types(params: &str, imports: &mut Imports, current_module: &str,
        locations: &ClassLocations, enum_alias_map: &BTreeMap<String, Vec<String>>) -> String {
    track_stdlib_imports(params, imports);
    let mut result = params.to_string();
    if result.contains(":class:") { let mut collected = Imports::new();
        result = replace_class_roles(&result, |r| { let mut local = Imports::new();
            let resolved = resolve_class_ref(r, &mut local, current_module, locations);
            collected.extend(local); resolved });
        imports.extend(collected); }
    track_imports(&result, imports, current_module, locations, enum_alias_map);
    result }
/// augment_params: annotate unannotated params from :type: fields; skipped
/// entirely when any parameter already has an annotation.
pub fn augment_params(params: &str, body_types: &BTreeMap<String, String>,
        imports: &mut Imports, current_module: &str, locations: &ClassLocations,
        enum_alias_map: &BTreeMap<String, Vec<String>>,
        collection_element_map: &BTreeMap<String, String>, state: &mut State) -> String {
    if body_types.is_empty() { return params.to_string(); }
    let inner = strip_outer_parens(params).unwrap_or(params);
    let parts = split_params(inner);
    let has_annotation = parts.iter().any(|p| { let before_default = p.split('=').next().unwrap();
        before_default.contains(':') });
    if has_annotation { return params.to_string(); }
    let mut changed = false;
    let rendered: Vec<String> = parts.iter().map(|part| {
        let name = param_name(part);
        match body_types.get(&name) { Some(type_str) => { changed = true;
                let annotation = convert_rst_type(type_str, imports, current_module,
                    locations, enum_alias_map, collection_element_map, state);
                match part.split_once('=') { Some((head, default)) =>
                        format!("{}: {} ={}", head.trim_end(), annotation, default),
                    None => format!("{}: {}", part, annotation) } }
            None => part.clone() } }).collect();
    if changed { format!("({})", rendered.join(", ")) } else { params.to_string() } }
pub fn sort_classes_by_hierarchy(classes: &[ClassInfo]) -> Vec<ClassInfo> {
    let by_name: BTreeMap<&str, &ClassInfo> = classes.iter().map(|c| (c.name.as_str(), c)).collect();
    let mut result = Vec::new(); let mut written = BTreeSet::new();
    fn visit(cls: &ClassInfo, by_name: &BTreeMap<&str, &ClassInfo>,
            written: &mut BTreeSet<String>, result: &mut Vec<ClassInfo>) {
        if !written.insert(cls.name.clone()) { return; }
        for base in &cls.bases { if let Some(base_cls) = by_name.get(base.as_str()) {
            visit(base_cls, by_name, written, result); } }
        result.push(cls.clone()); }
    for cls in classes { visit(cls, &by_name, &mut written, &mut result); } result }
pub fn is_module_excluded(name: &str) -> bool { EXCLUDED_MODULES.iter().any(|pattern| {
    match pattern.strip_suffix(".*") { Some(prefix) => name.starts_with(&format!("{}.", prefix)),
        None => name == *pattern } }) }
pub fn build_collection_element_map(modules: &BTreeMap<String, ModuleInfo>)
        -> BTreeMap<String, String> { let mut defined: BTreeSet<&str> = modules.values()
        .flat_map(|m| m.classes.iter().map(|c| c.name.as_str())).collect();
    defined.remove("bpy_prop_collection"); defined.remove("bpy_prop_array");
    let mut map = BTreeMap::new();
    for module in modules.values() { for cls in &module.classes { for attr in &cls.attributes {
        if let Some(type_str) = &attr.type_str {
            let clean = replace_class_roles(type_str,
                |r| r.rsplit('.').next().unwrap_or(r).to_string());
            if let Some((wrapper, element)) = parse_bracket_pair(&clean) {
                if defined.contains(wrapper.as_str()) {
                    map.entry(wrapper).or_insert(element); } } } } } }
    map }
pub fn collect_class_refs(type_str: Option<&str>, out: &mut BTreeSet<String>) {
    if let Some(type_str) = type_str { out.extend(iter_class_roles(type_str)); } }
pub fn find_type_ref_errors(modules: &BTreeMap<String, ModuleInfo>,
        locations: &ClassLocations) -> Vec<TypeRefError> { let mut errors = Vec::new();
    for (mod_name, module) in modules { let mut referenced = BTreeSet::new();
        for cls in &module.classes { for attr in &cls.attributes {
                collect_class_refs(attr.type_str.as_deref(), &mut referenced); }
            for method in &cls.methods {
                collect_class_refs(method.return_type.as_deref(), &mut referenced);
                for v in method.body_param_types.values() {
                    collect_class_refs(Some(v), &mut referenced); } }
            for v in cls.init_param_types.values() {
                collect_class_refs(Some(v), &mut referenced); } }
        for func in &module.functions {
            collect_class_refs(func.return_type.as_deref(), &mut referenced);
            for v in func.body_param_types.values() {
                collect_class_refs(Some(v), &mut referenced); } }
        for data in &module.data { collect_class_refs(data.type_str.as_deref(), &mut referenced); }
        for reference in referenced { let (module_part, name) = match reference.rfind('.') {
                Some(i) => (&reference[..i], &reference[i + 1..]), None => ("", reference.as_str()) };
            if let Some(stdlib) = stdlib_module(name) {
                if module_part.is_empty() || module_part == stdlib { continue; } }
            if locations.module_of(&reference, mod_name).is_none() {
                let defined_in = locations.modules_defining(name);
                errors.push(TypeRefError { is_ambiguous: !reference.contains('.')
                        && defined_in.len() > 1,
                    reference, module: mod_name.clone(), defined_in }); } } }
    errors }
pub fn get_submodules(module_name: &str, all_modules: &BTreeMap<String, ModuleInfo>) -> Vec<String> {
    let prefix = format!("{}.", module_name);
    all_modules.keys().filter(|name| name.starts_with(&prefix)
        && !name[prefix.len()..].contains('.'))
        .map(|name| name[prefix.len()..].to_string()).collect() }

pub struct RenderContext<'a> { pub locations: &'a ClassLocations,
    pub enum_alias_map: &'a BTreeMap<String, Vec<String>>,
    pub collection_element_map: &'a BTreeMap<String, String> }
fn write_method(method: &MethodInfo, imports: &mut Imports, current_module: &str,
        ctx: &RenderContext, has_items_method: bool, state: &mut State) -> String {
    let mut params = convert_params_types(&method.params, imports, current_module,
        ctx.locations, ctx.enum_alias_map);
    if !method.body_param_types.is_empty() { params = augment_params(&params,
        &method.body_param_types, imports, current_module, ctx.locations,
        ctx.enum_alias_map, ctx.collection_element_map, state); }
    let ret_type = match &method.return_type { Some(t) => convert_rst_type(t, imports,
            current_module, ctx.locations, ctx.enum_alias_map, ctx.collection_element_map, state),
        None => "None".to_string() };
    if method.name == "__getitem__" && !method.is_overload
        && !matches!(ret_type.as_str(), "float" | "int" | "bool" | "str" | "None" | "Any") {
        imports.insert(("typing".into(), "overload".into()));
        let mut out = format!("    @overload\n    def __getitem__(self, key: int, /) -> {}: ...\n", ret_type);
        if has_items_method { out.push_str(&format!(
            "    @overload\n    def __getitem__(self, key: str, /) -> {}: ...\n", ret_type)); }
        out.push_str(&format!(
            "    @overload\n    def __getitem__(self, key: slice, /) -> list[{}]: ...\n", ret_type));
        return out; }
    let mut inner = strip_outer_parens(&params).unwrap_or("").to_string();
    let mut out = String::new();
    if method.is_overload { imports.insert(("typing".into(), "overload".into()));
        out.push_str("    @overload\n"); }
    if method.is_static { out.push_str("    @staticmethod\n"); }
    else if method.is_classmethod { out.push_str("    @classmethod\n");
        if !params_startswith(&inner, "cls") {
            inner = if inner.is_empty() { "cls".into() } else { format!("cls, {}", inner) }; } }
    else { if !params_startswith(&inner, "self") {
            inner = if inner.is_empty() { "self".into() } else { format!("self, {}", inner) }; }
        if method.name.starts_with("__") && method.name.ends_with("__")
            && !matches!(method.name.as_str(), "__init__" | "__new__" | "__call__")
            && inner.contains(',') && !inner.contains('*') && !inner.contains('/') {
            inner.push_str(", /"); } }
    out.push_str(&format!("    def {}({}) -> {}: ...\n", method.name, inner, ret_type));
    out }
fn write_attribute(attr: &AttrInfo, imports: &mut Imports, current_module: &str,
        ctx: &RenderContext, state: &mut State) -> Option<String> {
    if attr.name.is_empty() || !attr.name.chars().all(is_word_char)
        || attr.name.chars().next().unwrap().is_ascii_digit() { return None; }
    let type_ann = match &attr.type_str { Some(t) => convert_rst_type(t, imports,
            current_module, ctx.locations, ctx.enum_alias_map, ctx.collection_element_map, state),
        None => { imports.insert(("typing".into(), "Any".into())); "Any".into() } };
    Some(format!("    {}: {} = ...\n", attr.name, type_ann)) }
fn write_class(cls: &ClassInfo, imports: &mut Imports, current_module: &str,
        ctx: &RenderContext, state: &mut State) -> String {
    let mut bases: Vec<String> = Vec::new(); let mut seen = BTreeSet::new();
    if let Some((_, _, override_bases)) = CLASS_BASES.iter()
            .find(|(m, c, _)| *m == current_module && *c == cls.name) {
        for (base_str, import_mod) in *override_bases {
            if seen.insert(base_str.to_string()) { bases.push(base_str.to_string());
                imports.insert((import_mod.to_string(),
                    base_str.split('[').next().unwrap().to_string())); } } }
    for base in &cls.bases { if seen.insert(base.clone()) { bases.push(base.clone()); } }
    let mut resolved: Vec<String> = Vec::new();
    for base in &bases { if let Some(loc) = ctx.locations.module_of(base, current_module) {
            if loc != current_module { imports.insert((loc, base.clone())); } }
        resolved.push(base.clone()); }
    let is_generic = matches!(cls.name.as_str(), "bpy_prop_array" | "bpy_prop_collection");
    if is_generic { imports.insert(("typing".into(), "Generic".into()));
        imports.insert(("typing".into(), "TypeVar".into()));
        resolved.push("Generic[_T]".into()); }
    let mut out = if resolved.is_empty() { format!("class {}:\n", cls.name) }
        else { format!("class {}({}):\n", cls.name, resolved.join(", ")) };
    let mut has_members = false;
    if let Some(init_params) = &cls.init_params {
        let mut params = convert_params_types(init_params, imports, current_module,
            ctx.locations, ctx.enum_alias_map);
        if !cls.init_param_types.is_empty() { params = augment_params(&params,
            &cls.init_param_types, imports, current_module, ctx.locations,
            ctx.enum_alias_map, ctx.collection_element_map, state); }
        out.push_str(&format!("    def __init__(self, {}) -> None: ...\n",
            strip_outer_parens(&params).unwrap_or("")));
        has_members = true; }
    let sequence_elem = SEQUENCE_ELEM_TYPES.iter()
        .find(|(m, c, _)| *m == current_module && *c == cls.name).map(|(_, _, e)| *e);
    let wrapper_elem = ctx.collection_element_map.get(&cls.name).cloned();
    let skip_getitem = is_generic || wrapper_elem.is_some() || sequence_elem.is_some();
    let has_items = cls.methods.iter().any(|m| m.name == "items");
    for method in &cls.methods {
        if skip_getitem && matches!(method.name.as_str(), "__iter__" | "__getitem__") { continue; }
        out.push_str(&write_method(method, imports, current_module, ctx, has_items, state));
        has_members = true; }
    let mut overload_block = |out: &mut String, imports: &mut Imports,
            elem: &str, slice_type: &str, with_str_key: bool| {
        imports.insert(("typing".into(), "overload".into()));
        imports.insert(("collections.abc".into(), "Iterator".into()));
        out.push_str(&format!("    @overload\n    def __getitem__(self, key: int, /) -> {}: ...\n", elem));
        if with_str_key { out.push_str(&format!(
            "    @overload\n    def __getitem__(self, key: str, /) -> {}: ...\n", elem)); }
        out.push_str(&format!(
            "    @overload\n    def __getitem__(self, key: slice, /) -> {}: ...\n", slice_type));
        out.push_str(&format!("    def __iter__(self) -> Iterator[{}]: ...\n", elem)); };
    if cls.name == "bpy_prop_array" {
        overload_block(&mut out, imports, "_T", "tuple[_T, ...]", false); has_members = true; }
    if cls.name == "bpy_prop_collection" {
        overload_block(&mut out, imports, "_T", "list[_T]", true); has_members = true; }
    if let Some(elem) = &wrapper_elem {
        if let Some(loc) = ctx.locations.module_of(elem, current_module) {
            if loc != current_module { imports.insert((loc, elem.clone())); } }
        let slice_type = format!("list[{}]", elem);
        overload_block(&mut out, imports, elem, &slice_type, true); has_members = true; }
    if let Some(elem) = sequence_elem {
        if let Some(loc) = ctx.locations.module_of(elem, current_module) {
            if loc != current_module { imports.insert((loc, elem.to_string())); } }
        let slice_type = format!("tuple[{}, ...]", elem);
        overload_block(&mut out, imports, elem, &slice_type, false); has_members = true; }
    for attr in &cls.attributes {
        if let Some(line) = write_attribute(attr, imports, current_module, ctx, state) {
            out.push_str(&line); has_members = true; } }
    if !has_members { out.push_str("    ...\n"); }
    out }
fn write_function(func: &FunctionInfo, imports: &mut Imports, current_module: &str,
        ctx: &RenderContext, state: &mut State) -> String {
    let mut params = convert_params_types(&func.params, imports, current_module,
        ctx.locations, ctx.enum_alias_map);
    if !func.body_param_types.is_empty() { params = augment_params(&params,
        &func.body_param_types, imports, current_module, ctx.locations,
        ctx.enum_alias_map, ctx.collection_element_map, state); }
    let ret_type = match &func.return_type { Some(t) => convert_rst_type(t, imports,
            current_module, ctx.locations, ctx.enum_alias_map, ctx.collection_element_map, state),
        None => "None".to_string() };
    format!("def {}({}) -> {}: ...\n", func.name,
        strip_outer_parens(&params).unwrap_or(""), ret_type) }
fn write_data(data: &DataInfo, imports: &mut Imports, current_module: &str,
        ctx: &RenderContext, state: &mut State) -> String {
    let type_ann = match &data.type_str { Some(t) => convert_rst_type(t, imports,
            current_module, ctx.locations, ctx.enum_alias_map, ctx.collection_element_map, state),
        None => { imports.insert(("typing".into(), "Any".into())); "Any".into() } };
    format!("{}: {}\n", data.name, type_ann) }
/// render_stub: body first (collecting imports), then the import header with
/// cross-stub imports under TYPE_CHECKING and runtime-default imports promoted.
pub fn render_stub(module: &ModuleInfo, ctx: &RenderContext,
        all_modules: &BTreeMap<String, ModuleInfo>, state: &mut State) -> String {
    let current_module = module.name.as_str();
    let mut imports = Imports::new(); let mut body = String::new();
    for cls in sort_classes_by_hierarchy(&module.classes) {
        body.push_str(&write_class(&cls, &mut imports, current_module, ctx, state));
        body.push('\n'); }
    for func in &module.functions {
        body.push_str(&write_function(func, &mut imports, current_module, ctx, state)); }
    for data in &module.data {
        body.push_str(&write_data(data, &mut imports, current_module, ctx, state)); }
    for sub in get_submodules(current_module, all_modules) {
        body.push_str(&format!("from {} import {} as {}\n", current_module, sub, sub)); }
    let stub_module_names: BTreeSet<String> = all_modules.keys().cloned()
        .chain(std::iter::once(ENUM_ALIASES_MODULE.to_string())).collect();
    let mut runtime_default_names = BTreeSet::new();
    for cls in &module.classes { if let Some(params) = &cls.init_params {
            runtime_default_names.extend(extract_default_root_names(params)); }
        for method in &cls.methods {
            runtime_default_names.extend(extract_default_root_names(&method.params)); } }
    for func in &module.functions {
        runtime_default_names.extend(extract_default_root_names(&func.params)); }
    for name in &runtime_default_names {
        if let Some(loc) = ctx.locations.module_of(name, current_module) {
            if loc != current_module { imports.insert((loc, name.clone())); } } }
    let local_classes: BTreeSet<&str> = module.classes.iter().map(|c| c.name.as_str()).collect();
    // Name-clash report.
    let mut name_modules: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (mod_name, name) in &imports { if mod_name != "__bare__" && mod_name != current_module {
        name_modules.entry(name).or_default().insert(mod_name); } }
    for (name, mods) in &name_modules { let mut mods: BTreeSet<&str> = mods.clone();
        if local_classes.contains(name) {
            mods.retain(|m| stub_module_names.contains(*m)); mods.insert(current_module); }
        if mods.len() > 1 { state.type_ref_errors += 1; } }
    let bare_stdlib: Vec<&str> = imports.iter()
        .filter(|(m, n)| m == "__bare__"
            && (!stub_module_names.contains(n) || runtime_default_names.contains(n)))
        .map(|(_, n)| n.as_str()).collect();
    let bare_stub: Vec<&str> = imports.iter()
        .filter(|(m, n)| m == "__bare__" && stub_module_names.contains(n)
            && !runtime_default_names.contains(n)).map(|(_, n)| n.as_str()).collect();
    let mut stdlib_groups: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut stub_groups: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (mod_name, name) in &imports {
        if mod_name == "typing" || mod_name == current_module || mod_name == "__bare__" { continue; }
        if local_classes.contains(name.as_str()) { continue; }
        let is_stub = stub_module_names.contains(mod_name)
            && !runtime_default_names.contains(name);
        if is_stub { stub_groups.entry(mod_name).or_default().insert(name); }
        else { stdlib_groups.entry(mod_name).or_default().insert(name); } }
    let mut typing_names: BTreeSet<&str> = imports.iter()
        .filter(|(m, _)| m == "typing").map(|(_, n)| n.as_str()).collect();
    let needs_type_checking = !bare_stub.is_empty() || !stub_groups.is_empty();
    if needs_type_checking { typing_names.insert("TYPE_CHECKING"); }
    let has_imports = !typing_names.is_empty() || !bare_stdlib.is_empty()
        || !stdlib_groups.is_empty() || needs_type_checking;
    let mut header = String::from(
        "# Auto-generated by sphinx_stub_gen.py - do not edit\nfrom __future__ import annotations\n\n");
    if !typing_names.is_empty() { header.push_str(&format!("from typing import {}\n",
        typing_names.iter().copied().collect::<Vec<_>>().join(", "))); }
    for name in &bare_stdlib { header.push_str(&format!("import {}\n", name)); }
    for (mod_name, names) in &stdlib_groups { header.push_str(&format!("from {} import {}\n",
        mod_name, names.iter().copied().collect::<Vec<_>>().join(", "))); }
    if needs_type_checking { header.push_str("\nif TYPE_CHECKING:\n");
        for name in &bare_stub { header.push_str(&format!("    import {}\n", name)); }
        for (mod_name, names) in &stub_groups { header.push_str(&format!(
            "    from {} import {}\n", mod_name,
            names.iter().copied().collect::<Vec<_>>().join(", "))); } }
    if has_imports { header.push('\n'); }
    if imports.contains(&("typing".into(), "TypeVar".into())) {
        header.push_str("_T = TypeVar('_T')\n\n"); }
    header + &body }
pub fn stub_path(output_dir: &Path, module_name: &str) -> PathBuf {
    let mut path = output_dir.to_path_buf();
    for part in module_name.split('.') { path.push(part); }
    path.push("__init__.pyi"); path }
#[derive(Clone, Debug, Default, PartialEq)] pub struct Args { pub build_dir: Option<String>,
    pub output_dir: Option<String>, pub verbose: bool, pub strict_docs: bool }
pub fn parse_args(argv: &[&str]) -> Result<Args, String> { let mut args = Args::default();
    let mut i = 0; while i < argv.len() { match argv[i] {
        "-o" | "--output" => { i += 1; args.output_dir = Some(argv.get(i)
            .ok_or("--output needs a value")?.to_string()); }
        "-v" | "--verbose" => args.verbose = true,
        "--strict-docs" => args.strict_docs = true,
        other if other.starts_with("--output=") => args.output_dir = Some(other[9..].to_string()),
        other => args.build_dir = Some(other.to_string()) } i += 1; }
    Ok(args) }
/// main() module assembly: merge same-name modules, drop bpy.context/bpy.data,
/// create implied parents, type context/data on the bpy package.
pub fn assemble_modules(parsed: Vec<ModuleInfo>) -> BTreeMap<String, ModuleInfo> {
    let mut modules: BTreeMap<String, ModuleInfo> = BTreeMap::new();
    for module in parsed { if module.name.is_empty() { continue; }
        match modules.get_mut(&module.name) { Some(existing) => {
                existing.classes.extend(module.classes);
                existing.functions.extend(module.functions);
                existing.data.extend(module.data); }
            None => { modules.insert(module.name.clone(), module); } } }
    modules.remove("bpy.context"); modules.remove("bpy.data");
    let names: Vec<String> = modules.keys().cloned().collect();
    for name in &names { let parts: Vec<&str> = name.split('.').collect();
        for i in 1..parts.len() { let parent = parts[..i].join(".");
            modules.entry(parent.clone()).or_insert_with(|| ModuleInfo {
                name: parent, ..ModuleInfo::default() }); } }
    if let Some(bpy) = modules.get_mut("bpy") {
        bpy.data.push(DataInfo { name: "context".into(),
            type_str: Some(":class:`bpy.types.Context`".into()) });
        bpy.data.push(DataInfo { name: "data".into(),
            type_str: Some(":class:`bpy.types.BlendData`".into()) }); }
    modules }
/// main() exit-code rules after rendering/validation.
pub fn exit_code(state: &State, validation_code: i64, strict_docs: bool) -> i64 {
    if state.type_ref_errors > 0 { return 1; }
    if validation_code != 0 { return 1; }
    if state.parse_errors > 0 { return 1; }
    if state.structure_errors > 0 { return 1; }
    if state.undocumented_errors > 0 && strict_docs { return 1; }
    0 }
pub fn main_steps() -> Vec<&'static str> { vec!["setup_docutils_once", "parse_args",
    "refuse non-empty output dir", "parse_enum_items(bpy_types_enum_items)",
    "parse_rst_file per *.rst (skip index/excluded)", "assemble_modules",
    "build_collection_element_map", "render all stubs",
    "find_type_ref_errors + dotted_ref_errors", "write enum aliases + stubs",
    "validate_stubs", "report parse/structure/undocumented errors"] }
#[cfg(test)] mod tests { use super::*;
    fn sample_module() -> ModuleInfo { let mut state = State::default();
        parse_rst(".. module:: bpy.types\n\n.. class:: Object(ID)\n\n   .. attribute:: name\n\n      :type: str\n\n   .. method:: select_set(state)\n\n      :param state: Select state.\n      :type state: bool\n      :rtype: None\n",
            "bpy.types.rst", &mut state) }
    #[test] fn parse_and_render() { let module = sample_module();
        assert_eq!(module.name, "bpy.types"); assert_eq!(module.classes[0].bases, vec!["ID"]);
        let modules = assemble_modules(vec![module]);
        let locations = ClassLocations::new(&modules);
        let enum_map = BTreeMap::new(); let collection_map = build_collection_element_map(&modules);
        let ctx = RenderContext { locations: &locations, enum_alias_map: &enum_map,
            collection_element_map: &collection_map };
        let mut state = State::default();
        let stub = render_stub(&modules["bpy.types"], &ctx, &modules, &mut state);
        assert!(stub.contains("class Object(ID):"), "{}", stub);
        assert!(stub.contains("name: str = ..."), "{}", stub);
        assert!(stub.contains("def select_set(self, state: bool) -> None: ..."), "{}", stub); }
    #[test] fn type_conversion() { let modules = assemble_modules(vec![sample_module()]);
        let locations = ClassLocations::new(&modules);
        let mut imports = Imports::new(); let mut state = State::default();
        let converted = convert_rst_type(":class:`bpy.types.Object` | None", &mut imports,
            "other", &locations, &BTreeMap::new(), &BTreeMap::new(), &mut state);
        assert_eq!(converted, "Object | None");
        assert!(imports.contains(&("bpy.types".into(), "Object".into())));
        assert!(is_module_excluded("aud.types")); assert!(!is_module_excluded("bpy.types")); }
    #[test] fn hierarchy() { let classes = vec![
            ClassInfo { name: "Child".into(), bases: vec!["Base".into()], ..ClassInfo::default() },
            ClassInfo { name: "Base".into(), ..ClassInfo::default() }];
        let sorted = sort_classes_by_hierarchy(&classes);
        assert_eq!(sorted[0].name, "Base"); } }
