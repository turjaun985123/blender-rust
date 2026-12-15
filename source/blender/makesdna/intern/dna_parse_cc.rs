//! Rust port of upstream `source/blender/makesdna/intern/dna_parse.cc`.
//!
//! Parser for DNA header files used by `makesdna`. It understands the
//! basic subset of C/C++ needed for struct and member declarations;
//! code inside `#ifdef __cplusplus` blocks is skipped so more advanced
//! C++ never has to be parsed. Self-contained: neighbour types from
//! `dna_parse.h` and the member-id helper from `dna_utils` are
//! duplicated locally.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI32, Ordering};

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/intern/dna_parse.cc";
pub const ORIGINAL_LINES: usize = 859;
pub const STATUS: &str = "written";

/// Debug verbosity (`debugSDNA` upstream): 0 = errors only, higher
/// values trace found types/members. A global because upstream shares
/// it between `dna_parse.cc` and `makesdna.cc`.
pub static DEBUG_SDNA: AtomicI32 = AtomicI32::new(0);

fn debug_printf(level: i32, args: std::fmt::Arguments<'_>) {
    if DEBUG_SDNA.load(Ordering::Relaxed) > level {
        print!("{args}");
    }
}

// ---------------------------------------------------------------------
// Neighbour types (duplicated from dna_parse.h).
// ---------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedMember {
    pub type_name: String,
    pub member_name: String,
    pub alias_member_name: String,
    pub alignment: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedStruct {
    pub type_name: String,
    pub alias_type_name: String,
    pub members: Vec<ParsedMember>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedEnum {
    pub type_name: String,
    pub underlying_type: String,
}

/// Bare member identifier of a full member name (from `dna_utils`).
fn dna_member_id_string_ref(member_full: &str) -> &str {
    let bytes = member_full.as_bytes();
    let mut start = 0;
    while start < bytes.len() && !(bytes[start].is_ascii_alphanumeric() || bytes[start] == b'_') {
        start += 1;
    }
    let mut end = start;
    while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
        end += 1;
    }
    &member_full[start..end]
}

// ---------------------------------------------------------------------
// File I/O.
// ---------------------------------------------------------------------

/// All DNA header filenames. Upstream this list is generated at build
/// time from the `SRC_DNA_INC` CMake variable; the same list is
/// embedded here.
pub fn default_dna_header_filenames() -> &'static [&'static str] {
    &DEFAULT_DNA_HEADER_FILENAMES
}

static DEFAULT_DNA_HEADER_FILENAMES: &[&str] = &[
    "DNA_ID.h",
    "DNA_ID_enums.h",
    "DNA_action_types.h",
    "DNA_anim_enums.h",
    "DNA_anim_types.h",
    "DNA_armature_types.h",
    "DNA_asset_types.h",
    "DNA_attribute_types.h",
    "DNA_boid_types.h",
    "DNA_brush_enums.h",
    "DNA_brush_types.h",
    "DNA_cachefile_types.h",
    "DNA_camera_types.h",
    "DNA_cloth_types.h",
    "DNA_collection_types.h",
    "DNA_color_types.h",
    "DNA_colorband_types.h",
    "DNA_constraint_types.h",
    "DNA_curve_enums.h",
    "DNA_curve_types.h",
    "DNA_curveprofile_types.h",
    "DNA_curves_types.h",
    "DNA_customdata_types.h",
    "DNA_defs.h",
    "DNA_documentation.h",
    "DNA_dynamic_override_types.h",
    "DNA_dynamicpaint_types.h",
    "DNA_effect_types.h",
    "DNA_fileglobal_types.h",
    "DNA_fluid_types.h",
    "DNA_freestyle_types.h",
    "DNA_gpencil_legacy_types.h",
    "DNA_gpu_types.h",
    "DNA_grease_pencil_modifier_types.h",
    "DNA_grease_pencil_types.h",
    "DNA_image_enums.h",
    "DNA_image_types.h",
    "DNA_key_types.h",
    "DNA_lattice_types.h",
    "DNA_layer_types.h",
    "DNA_light_types.h",
    "DNA_lightprobe_types.h",
    "DNA_lineart_types.h",
    "DNA_linestyle_types.h",
    "DNA_listBase.h",
    "DNA_mask_types.h",
    "DNA_material_types.h",
    "DNA_mesh_types.h",
    "DNA_meshdata_types.h",
    "DNA_meta_types.h",
    "DNA_modifier_enums.h",
    "DNA_modifier_types.h",
    "DNA_movieclip_types.h",
    "DNA_nla_types.h",
    "DNA_node_tree_interface_types.h",
    "DNA_node_types.h",
    "DNA_object_enums.h",
    "DNA_object_fluidsim_types.h",
    "DNA_object_force_types.h",
    "DNA_object_types.h",
    "DNA_outliner_types.h",
    "DNA_packedFile_types.h",
    "DNA_particle_types.h",
    "DNA_pointcache_types.h",
    "DNA_pointcloud_types.h",
    "DNA_rigidbody_types.h",
    "DNA_scene_enums.h",
    "DNA_scene_types.h",
    "DNA_screen_types.h",
    "DNA_sdna_types.h",
    "DNA_sequence_types.h",
    "DNA_session_uid_types.h",
    "DNA_shader_fx_types.h",
    "DNA_sound_types.h",
    "DNA_space_enums.h",
    "DNA_space_types.h",
    "DNA_speaker_types.h",
    "DNA_text_types.h",
    "DNA_texture_types.h",
    "DNA_theme_types.h",
    "DNA_tracking_types.h",
    "DNA_userdef_enums.h",
    "DNA_userdef_types.h",
    "DNA_uuid_types.h",
    "DNA_vec_types.h",
    "DNA_vfont_types.h",
    "DNA_view2d_types.h",
    "DNA_view3d_enums.h",
    "DNA_view3d_types.h",
    "DNA_viewer_path_types.h",
    "DNA_volume_types.h",
    "DNA_windowmanager_enums.h",
    "DNA_windowmanager_types.h",
    "DNA_workspace_types.h",
    "DNA_world_types.h",
    "DNA_xr_types.h",
];

fn read_file_data(filepath: &str) -> Option<Vec<u8>> {
    std::fs::read(filepath).ok()
}

// ---------------------------------------------------------------------
// Token stream. A token kind is an identifier, a number, or one ASCII
// character (its byte value).
// ---------------------------------------------------------------------

pub type TokenKind = i32;
pub const TOKEN_IDENTIFIER: TokenKind = 256;
pub const TOKEN_NUMBER: TokenKind = 257;
pub const TOKEN_END: TokenKind = 258;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct TokenStream {
    tokens: Vec<Token>,
    pos: i64,
}

impl TokenStream {
    pub fn append(&mut self, token: Token) {
        self.tokens.push(token);
    }

    pub fn at_end(&self) -> bool {
        self.pos >= self.tokens.len() as i64
    }

    pub fn kind(&self, offset: i64) -> TokenKind {
        let index = self.pos + offset;
        if index >= 0 && (index as usize) < self.tokens.len() {
            self.tokens[index as usize].kind
        } else {
            TOKEN_END
        }
    }

    pub fn peek(&self, offset: i64) -> &Token {
        &self.tokens[(self.pos + offset) as usize]
    }

    pub fn consume(&mut self) -> Token {
        let token = self.tokens[self.pos as usize].clone();
        self.pos += 1;
        token
    }

    pub fn advance(&mut self) {
        self.pos += 1;
    }

    pub fn consume_kind(&mut self, kind: TokenKind) -> bool {
        if self.kind(0) == kind {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    pub fn consume_keyword(&mut self, keyword: &str) -> bool {
        if self.kind(0) == TOKEN_IDENTIFIER && self.peek(0).text == keyword {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    /// Consume a sequence of tokens whose concatenated text equals
    /// `expr` (spaces in `expr` are ignored), only on a full match.
    pub fn consume_expression(&mut self, expr: &str) -> bool {
        let mut rest = expr;
        let mut count: i64 = 0;
        while !rest.is_empty() {
            if self.kind(count) == TOKEN_END {
                return false;
            }
            if let Some(stripped) = rest.strip_prefix(' ') {
                rest = stripped;
                continue;
            }
            let text = &self.peek(count).text;
            match rest.strip_prefix(text.as_str()) {
                Some(stripped) => rest = stripped,
                None => return false,
            }
            count += 1;
        }
        self.pos += count;
        true
    }
}

// ---------------------------------------------------------------------
// Tokenizer.
// ---------------------------------------------------------------------

fn is_identifier_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_'
}

fn is_identifier_continuation(c: u8) -> bool {
    is_identifier_start(c) || c.is_ascii_digit()
}

/// Turn a DNA header into a token stream. Comments and string literals
/// are discarded; `::` scope separators stay part of identifiers.
fn tokenize_dna_header(source: &[u8]) -> TokenStream {
    let mut stream = TokenStream::default();
    let mut cur = 0usize;
    let end = source.len();

    while cur < end {
        let c = source[cur];

        if matches!(c, b' ' | b'\t' | b'\n' | b'\r') {
            cur += 1;
            continue;
        }
        // C++ style comment.
        if c == b'/' && cur + 1 < end && source[cur + 1] == b'/' {
            cur += 2;
            while cur < end && source[cur] != b'\n' {
                cur += 1;
            }
            continue;
        }
        // C style comment.
        if c == b'/' && cur + 1 < end && source[cur + 1] == b'*' {
            cur += 2;
            while cur + 1 < end && !(source[cur] == b'*' && source[cur + 1] == b'/') {
                cur += 1;
            }
            if cur + 1 < end {
                cur += 2;
            }
            continue;
        }
        // String literal.
        if c == b'"' {
            cur += 1;
            while cur < end && source[cur] != b'"' {
                if source[cur] == b'\\' && cur + 1 < end {
                    cur += 1;
                }
                cur += 1;
            }
            if cur < end {
                cur += 1;
            }
            continue;
        }
        // Identifier, including `::` scope separators.
        if is_identifier_start(c) {
            let begin = cur;
            while cur < end && is_identifier_continuation(source[cur]) {
                cur += 1;
            }
            while cur + 1 < end && source[cur] == b':' && source[cur + 1] == b':' {
                cur += 2;
                while cur < end && is_identifier_continuation(source[cur]) {
                    cur += 1;
                }
            }
            stream.append(Token {
                kind: TOKEN_IDENTIFIER,
                text: String::from_utf8_lossy(&source[begin..cur]).into_owned(),
            });
            continue;
        }
        // Number.
        if c.is_ascii_digit() {
            let begin = cur;
            while cur < end && source[cur].is_ascii_digit() {
                cur += 1;
            }
            stream.append(Token {
                kind: TOKEN_NUMBER,
                text: String::from_utf8_lossy(&source[begin..cur]).into_owned(),
            });
            continue;
        }
        // Anything else is a single-character token.
        stream.append(Token {
            kind: c as TokenKind,
            text: (c as char).to_string(),
        });
        cur += 1;
    }
    stream
}

/// Strip tokens that parsing should ignore: `#ifdef __cplusplus`
/// blocks and a couple of DNA macros.
fn strip_ignored_tokens(mut stream: TokenStream) -> TokenStream {
    let mut stripped = TokenStream::default();
    while !stream.at_end() {
        if stream.consume_expression("#ifdef __cplusplus")
            || stream.consume_expression("#if defined(__cplusplus)")
        {
            while !stream.at_end() && !stream.consume_expression("#endif") {
                stream.advance();
            }
            continue;
        }
        if stream.consume_keyword("DNA_DEPRECATED") {
            continue;
        }
        if stream.consume_keyword("DNA_DEFINE_CXX_METHODS") {
            while !stream.at_end() && stream.kind(0) != ')' as TokenKind {
                stream.advance();
            }
            if !stream.at_end() {
                stream.advance();
            }
            continue;
        }
        let token = stream.consume();
        stripped.append(token);
    }
    stripped
}

// ---------------------------------------------------------------------
// Name validation.
// ---------------------------------------------------------------------

fn is_valid_type_name(type_name: &str, filepath: &str) -> bool {
    if type_name.is_empty() {
        eprintln!("File '{filepath}' contains struct we can't parse \"{type_name}\"");
        return false;
    }
    if type_name == "long" || type_name == "ulong" {
        eprintln!(
            "File '{filepath}' contains use of \"{type_name}\" in DNA struct which is not allowed"
        );
        return false;
    }
    true
}

fn is_valid_member_name(name: &str, filepath: &str) -> bool {
    let name_strip = dna_member_id_string_ref(name);

    // Only `_pad...` variables may start with an underscore.
    if name_strip.starts_with('_') && !name_strip.starts_with("_pad") {
        eprintln!(
            "File '{filepath}': only '_pad' variables can start with an underscore, found '{name}'"
        );
        return false;
    }
    if let Some(rest) = name_strip.strip_prefix("pad") {
        // `pad` followed by a lowercase letter may be part of a word
        // (there is a `pad_rot_angle` preference); allow that.
        if rest.as_bytes().first().is_some_and(|c| c.is_ascii_lowercase()) {
            return true;
        }
        if rest.chars().all(|c| c.is_ascii_digit() || c == '_') {
            eprintln!(
                "File '{filepath}': padding variables must be formatted '_pad[number]', found '{name}'"
            );
            return false;
        }
    }
    true
}

// ---------------------------------------------------------------------
// Parser.
// ---------------------------------------------------------------------

/// Consume a balanced `open ... close` group; current token is `open`.
fn skip_balanced(stream: &mut TokenStream, open: TokenKind, close: TokenKind) {
    stream.advance();
    let mut depth = 1;
    while !stream.at_end() && depth > 0 {
        let kind = stream.consume().kind;
        if kind == open {
            depth += 1;
        } else if kind == close {
            depth -= 1;
        }
    }
}

/// Skip a member default initializer, from after `=` until `,`/`;`.
fn skip_initializer(stream: &mut TokenStream) {
    let mut depth = 0;
    while !stream.at_end() {
        let kind = stream.kind(0);
        if depth == 0 && (kind == ',' as TokenKind || kind == ';' as TokenKind) {
            return;
        }
        if kind == '{' as TokenKind || kind == '(' as TokenKind {
            depth += 1;
        } else if kind == '}' as TokenKind || kind == ')' as TokenKind {
            depth -= 1;
        }
        stream.advance();
    }
}

/// Append array `[size]` suffixes to `out`.
fn append_array_suffix(stream: &mut TokenStream, out: &mut String) {
    while !stream.at_end() && stream.kind(0) == '[' as TokenKind {
        out.push('[');
        stream.advance();
        let mut depth = 1;
        while !stream.at_end() && depth > 0 {
            let token = stream.consume();
            out.push_str(&token.text);
            if token.kind == '[' as TokenKind {
                depth += 1;
            } else if token.kind == ']' as TokenKind {
                depth -= 1;
            }
        }
    }
}

/// Append template `<...>` arguments to `out`.
fn append_template_suffix(stream: &mut TokenStream, out: &mut String) {
    if !stream.consume_kind('<' as TokenKind) {
        return;
    }
    out.push('<');
    let mut depth = 1;
    while !stream.at_end() && depth > 0 {
        let token = stream.consume();
        out.push_str(&token.text);
        if token.kind == '<' as TokenKind {
            depth += 1;
        } else if token.kind == '>' as TokenKind {
            depth -= 1;
        }
    }
}

/// Parse `(*name)(args)` (function pointer) or `(*name)[N][M]`
/// (multi-dimensional array pointer); both are stored as `(*name)()`.
fn parse_paren_declaration(stream: &mut TokenStream, out: &mut String) -> bool {
    stream.advance();
    out.push('(');
    while stream.consume_kind('*' as TokenKind) {
        out.push('*');
    }
    if stream.at_end() || stream.kind(0) != TOKEN_IDENTIFIER {
        return false;
    }
    out.push_str(&stream.consume().text);
    if !stream.consume_kind(')' as TokenKind) {
        return false;
    }
    out.push(')');

    if !stream.at_end() && stream.kind(0) == '(' as TokenKind {
        skip_balanced(stream, '(' as TokenKind, ')' as TokenKind);
    } else {
        while !stream.at_end() && stream.kind(0) == '[' as TokenKind {
            skip_balanced(stream, '[' as TokenKind, ']' as TokenKind);
        }
    }
    out.push_str("()");
    true
}

/// Parse one member declaration into its canonical full name.
fn parse_member_declaration(stream: &mut TokenStream, out: &mut String) -> bool {
    out.clear();
    while stream.consume_kind('*' as TokenKind) {
        out.push('*');
    }
    if !stream.at_end() && stream.kind(0) == '(' as TokenKind {
        return parse_paren_declaration(stream, out);
    }
    if stream.at_end() || stream.kind(0) != TOKEN_IDENTIFIER {
        return false;
    }
    out.push_str(&stream.consume().text);
    append_array_suffix(stream, out);
    true
}

/// Parse the body of a struct (the opening `{` is already consumed).
fn parse_struct_body(
    stream: &mut TokenStream,
    filepath: &str,
    parsed_struct: &mut ParsedStruct,
) -> bool {
    while !stream.at_end() && stream.kind(0) != '}' as TokenKind {
        while stream.consume_keyword("struct")
            || stream.consume_keyword("unsigned")
            || stream.consume_keyword("const")
        {}

        if stream.at_end() || stream.kind(0) != TOKEN_IDENTIFIER {
            eprintln!("File '{filepath}' contains a member declaration that can't be parsed");
            return false;
        }

        // Type name plus any template arguments (e.g. `ListBaseT<Foo>`);
        // substitution later rewrites templated names to canonical form.
        let mut type_name = stream.consume().text;
        append_template_suffix(stream, &mut type_name);
        if !is_valid_type_name(&type_name, filepath) {
            return false;
        }
        debug_printf(1, format_args!("\t|\t|\tfound type {type_name} ("));

        // Comma-separated declarations terminated by `;`.
        loop {
            let mut member_name = String::new();
            if !parse_member_declaration(stream, &mut member_name) {
                eprintln!("File '{filepath}' contains a member declaration that can't be parsed");
                return false;
            }
            if !is_valid_member_name(&member_name, filepath) {
                return false;
            }
            debug_printf(1, format_args!("{member_name} ||"));
            parsed_struct.members.push(ParsedMember {
                type_name: type_name.clone(),
                member_name,
                alias_member_name: String::new(),
                alignment: 0,
            });

            if stream.consume_kind('=' as TokenKind) {
                skip_initializer(stream);
            }
            if stream.consume_kind(';' as TokenKind) {
                break;
            }
            if !stream.consume_kind(',' as TokenKind) {
                eprintln!("File '{filepath}' contains a member declaration that can't be parsed");
                return false;
            }
        }
        debug_printf(1, format_args!(")\n"));
    }
    if !stream.consume_kind('}' as TokenKind) {
        eprintln!("File '{filepath}' contains a struct without a closing brace");
        return false;
    }
    true
}

/// Skip a struct body up to its matching `}` (opening brace consumed).
fn skip_struct_body(stream: &mut TokenStream) {
    let mut depth = 1;
    while !stream.at_end() && depth > 0 {
        let kind = stream.consume().kind;
        if kind == '{' as TokenKind {
            depth += 1;
        } else if kind == '}' as TokenKind {
            depth -= 1;
        }
    }
}

/// Parse an enum declaration with its underlying type (`enum` consumed).
fn parse_enum_declaration(
    stream: &mut TokenStream,
    filepath: &str,
    enums: &mut Vec<ParsedEnum>,
) -> bool {
    stream.consume_keyword("class");
    stream.consume_keyword("struct");

    let mut name = String::new();
    if !stream.at_end() && stream.kind(0) == TOKEN_IDENTIFIER {
        name = stream.consume().text;
    }

    let mut underlying_type = String::new();
    if stream.consume_kind(':' as TokenKind) {
        if stream.at_end() || stream.kind(0) != TOKEN_IDENTIFIER {
            eprintln!(
                "File '{filepath}' contains enum '{name}' with unparseable underlying type"
            );
            return false;
        }
        underlying_type = stream.consume().text;
    }

    if !stream.consume_kind(';' as TokenKind) {
        if stream.at_end() || stream.kind(0) != '{' as TokenKind {
            return true;
        }
        skip_balanced(stream, '{' as TokenKind, '}' as TokenKind);
    }

    if !name.is_empty() {
        enums.push(ParsedEnum {
            type_name: name,
            underlying_type,
        });
    }
    true
}

fn parse_dna_header(
    filepath: &str,
    structs: &mut Vec<ParsedStruct>,
    enums: &mut Vec<ParsedEnum>,
) -> bool {
    let Some(buffer) = read_file_data(filepath) else {
        eprintln!("Can't read file {filepath}");
        return false;
    };

    let mut stream = strip_ignored_tokens(tokenize_dna_header(&buffer));
    let mut skip_next_struct = false;

    while !stream.at_end() {
        // `# #` markers flag the next struct definition to be skipped.
        if stream.kind(0) == '#' as TokenKind && stream.kind(1) == '#' as TokenKind {
            stream.advance();
            stream.advance();
            skip_next_struct = true;
            continue;
        }
        if stream.consume_keyword("enum") {
            if !parse_enum_declaration(&mut stream, filepath, enums) {
                return false;
            }
            continue;
        }
        if !stream.consume_keyword("struct") {
            stream.advance();
            continue;
        }
        if stream.kind(0) != TOKEN_IDENTIFIER {
            continue;
        }
        let name = stream.consume().text;
        if !stream.consume_kind('{' as TokenKind) {
            continue;
        }
        if skip_next_struct {
            skip_next_struct = false;
            skip_struct_body(&mut stream);
            continue;
        }
        if !is_valid_type_name(&name, filepath) {
            return false;
        }
        let mut parsed_struct = ParsedStruct {
            type_name: name,
            alias_type_name: String::new(),
            members: Vec::new(),
        };
        debug_printf(
            1,
            format_args!("\t|\t|-- detected struct {}\n", parsed_struct.type_name),
        );
        if !parse_struct_body(&mut stream, filepath, &mut parsed_struct) {
            return false;
        }
        structs.push(parsed_struct);
    }
    true
}

/// Extract structs, their members, and enums from DNA headers.
/// `base_directory` is prepended verbatim to each include filename.
pub fn parse_dna_headers(
    base_directory: &str,
    structs: &mut Vec<ParsedStruct>,
    enums: &mut Vec<ParsedEnum>,
    include_files: &[&str],
) -> bool {
    for filename in include_files {
        let path = format!("{base_directory}{filename}");
        if !parse_dna_header(&path, structs, enums) {
            return false;
        }
    }
    true
}

/// Parse one header from an in-memory source string. Convenience for
/// tests and embedders; upstream only parses from files.
pub fn parse_dna_header_source(
    source: &str,
    filepath: &str,
    structs: &mut Vec<ParsedStruct>,
    enums: &mut Vec<ParsedEnum>,
) -> bool {
    // Reuse the file path logic by way of a temporary token stream is
    // not possible without duplicating the driver loop, so this entry
    // point duplicates that loop over the given source.
    let mut stream = strip_ignored_tokens(tokenize_dna_header(source.as_bytes()));
    let mut skip_next_struct = false;
    while !stream.at_end() {
        if stream.kind(0) == '#' as TokenKind && stream.kind(1) == '#' as TokenKind {
            stream.advance();
            stream.advance();
            skip_next_struct = true;
            continue;
        }
        if stream.consume_keyword("enum") {
            if !parse_enum_declaration(&mut stream, filepath, enums) {
                return false;
            }
            continue;
        }
        if !stream.consume_keyword("struct") {
            stream.advance();
            continue;
        }
        if stream.kind(0) != TOKEN_IDENTIFIER {
            continue;
        }
        let name = stream.consume().text;
        if !stream.consume_kind('{' as TokenKind) {
            continue;
        }
        if skip_next_struct {
            skip_next_struct = false;
            skip_struct_body(&mut stream);
            continue;
        }
        if !is_valid_type_name(&name, filepath) {
            return false;
        }
        let mut parsed_struct = ParsedStruct {
            type_name: name,
            alias_type_name: String::new(),
            members: Vec::new(),
        };
        if !parse_struct_body(&mut stream, filepath, &mut parsed_struct) {
            return false;
        }
        structs.push(parsed_struct);
    }
    true
}

// ---------------------------------------------------------------------
// Type substitution.
// ---------------------------------------------------------------------

/// `ListBaseT<...>` -> `ListBase`.
fn substitute_listbase_t(member: &mut ParsedMember) {
    if member.type_name.starts_with("ListBaseT<") && member.type_name.ends_with('>') {
        member.type_name = "ListBase".to_owned();
    }
}

/// Mapping from C++ vector/matrix types to C arrays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CppVectorMatrixTypeMap {
    pub cpp_type: &'static str,
    pub scalar: &'static str,
    pub dimensions: [i32; 2],
    pub alignment: i32,
}

/// Alignments: vectors align like their scalar (4); matrices whose
/// element count is a multiple of 4 align to 16, others to 4, matching
/// the `MatBase` alignment rule upstream.
pub static CPP_ARRAY_TYPE_MAPPINGS: &[CppVectorMatrixTypeMap] = &[
    CppVectorMatrixTypeMap { cpp_type: "int2", scalar: "int", dimensions: [2, 0], alignment: 4 },
    CppVectorMatrixTypeMap { cpp_type: "int3", scalar: "int", dimensions: [3, 0], alignment: 4 },
    CppVectorMatrixTypeMap { cpp_type: "int4", scalar: "int", dimensions: [4, 0], alignment: 4 },
    CppVectorMatrixTypeMap { cpp_type: "float2", scalar: "float", dimensions: [2, 0], alignment: 4 },
    CppVectorMatrixTypeMap { cpp_type: "float3", scalar: "float", dimensions: [3, 0], alignment: 4 },
    CppVectorMatrixTypeMap { cpp_type: "float4", scalar: "float", dimensions: [4, 0], alignment: 4 },
    CppVectorMatrixTypeMap { cpp_type: "float2x2", scalar: "float", dimensions: [2, 2], alignment: 16 },
    CppVectorMatrixTypeMap { cpp_type: "float3x3", scalar: "float", dimensions: [3, 3], alignment: 4 },
    CppVectorMatrixTypeMap { cpp_type: "float4x4", scalar: "float", dimensions: [4, 4], alignment: 16 },
];

fn substitute_vector_or_matrix(member: &mut ParsedMember) {
    let Some(mapping) = CPP_ARRAY_TYPE_MAPPINGS
        .iter()
        .find(|mapping| member.type_name == mapping.cpp_type)
    else {
        return;
    };
    if member.member_name.is_empty() {
        return;
    }
    member.type_name = mapping.scalar.to_owned();
    member.alignment = mapping.alignment;

    // Pointer members keep no array suffix: `float3x3 *var` stays
    // `float *var`, like `float (*var)[3][3]` stored as `(*var)()`.
    let first = member.member_name.as_bytes()[0];
    if first != b'*' && first != b'(' {
        member.member_name.push('[');
        member
            .member_name
            .push(char::from_digit(mapping.dimensions[0] as u32, 10).unwrap());
        member.member_name.push(']');
        if mapping.dimensions[1] != 0 {
            member.member_name.push('[');
            member
                .member_name
                .push(char::from_digit(mapping.dimensions[1] as u32, 10).unwrap());
            member.member_name.push(']');
        }
    }
}

/// Replace a member type matching an enum with its underlying type.
fn substitute_enum(
    parsed_struct: &ParsedStruct,
    member: &mut ParsedMember,
    enum_map: &HashMap<String, ParsedEnum>,
) -> bool {
    let Some(parsed_enum) = enum_map.get(&member.type_name) else {
        return true;
    };
    if parsed_enum.underlying_type.is_empty() {
        eprintln!(
            "Struct '{}' member '{}' uses enum '{}' without an explicit underlying type",
            parsed_struct.type_name, member.member_name, parsed_enum.type_name
        );
        return false;
    }
    member.type_name = parsed_enum.underlying_type.clone();
    true
}

/// Map modern C integer type names to old SDNA names. Note upstream
/// maps both `int32_t` and `uint32_t` to `int`.
fn substitute_sdna_integer_type(member: &mut ParsedMember) {
    const INTEGER_TYPE_ALIASES: &[(&str, &str)] = &[
        ("uint8_t", "uchar"),
        ("int16_t", "short"),
        ("uint16_t", "ushort"),
        ("int32_t", "int"),
        ("uint32_t", "int"),
    ];
    for (alias, sdna_name) in INTEGER_TYPE_ALIASES {
        if member.type_name == *alias {
            member.type_name = (*sdna_name).to_owned();
            break;
        }
    }
}

/// Convert C++ types to plain C types understood by DNA.
/// `for_rna` is accepted for signature compatibility and unused,
/// exactly as upstream.
pub fn substitute_cpp_types(
    structs: &mut [ParsedStruct],
    enums: &[ParsedEnum],
    _for_rna: bool,
) -> bool {
    let mut enum_map: HashMap<String, ParsedEnum> = HashMap::with_capacity(enums.len());
    for parsed_enum in enums {
        enum_map.insert(parsed_enum.type_name.clone(), parsed_enum.clone());
    }

    for parsed_struct in structs.iter_mut() {
        // Split borrow: member substitution needs the struct name for
        // diagnostics while mutating members.
        let struct_name = parsed_struct.type_name.clone();
        let diag_struct = ParsedStruct {
            type_name: struct_name,
            alias_type_name: String::new(),
            members: Vec::new(),
        };
        for member in &mut parsed_struct.members {
            substitute_listbase_t(member);
            substitute_vector_or_matrix(member);
            if !substitute_enum(&diag_struct, member, &enum_map) {
                return false;
            }
            substitute_sdna_integer_type(member);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(source: &str) -> (Vec<ParsedStruct>, Vec<ParsedEnum>, bool) {
        let mut structs = Vec::new();
        let mut enums = Vec::new();
        let ok = parse_dna_header_source(source, "test.h", &mut structs, &mut enums);
        (structs, enums, ok)
    }

    #[test]
    fn default_headers_are_the_dna_list() {
        let files = default_dna_header_filenames();
        assert_eq!(files.len(), 96);
        assert_eq!(files[0], "DNA_ID.h");
        assert!(files.contains(&"DNA_listBase.h"));
        assert_eq!(files[files.len() - 1], "DNA_xr_types.h");
    }

    #[test]
    fn parses_struct_members_and_decorators() {
        let (structs, _enums, ok) = parse(
            "struct ListBase { void *first_, *last_; };\n\
             struct Test { void *next, *prev; char name[258]; short flag; int _pad1; \
             float (*func)(); };\n",
        );
        assert!(ok);
        assert_eq!(structs.len(), 2);
        let members: Vec<(&str, &str)> = structs[1]
            .members
            .iter()
            .map(|m| (m.type_name.as_str(), m.member_name.as_str()))
            .collect();
        assert_eq!(
            members,
            [
                ("void", "*next"),
                ("void", "*prev"),
                ("char", "name[258]"),
                ("short", "flag"),
                ("int", "_pad1"),
                ("float", "(*func)()"),
            ]
        );
    }

    #[test]
    fn skips_marked_structs_and_cxx_blocks() {
        let (structs, _enums, ok) = parse(
            "#\n#\nstruct Runtime { int foo; };\n\
             struct Kept {\n#ifdef __cplusplus\n  Kept() = default;\n#endif\n  int tag;\n};\n",
        );
        assert!(ok);
        assert_eq!(structs.len(), 1);
        assert_eq!(structs[0].type_name, "Kept");
        assert_eq!(structs[0].members[0].member_name, "tag");
    }

    #[test]
    fn parses_enums_and_substitutes_types() {
        let (mut structs, enums, ok) = parse(
            "enum class TestEnum8 : int8_t { A = 0, B = 1 };\n\
             struct S { TestEnum8 e; float3 co; float4x4 mat; ListBaseT<Foo> list; \
             uint32_t flags; };\n",
        );
        assert!(ok);
        assert_eq!(enums.len(), 1);
        assert_eq!(enums[0].underlying_type, "int8_t");
        assert!(substitute_cpp_types(&mut structs, &enums, false));
        let members: Vec<(&str, &str, i32)> = structs[0]
            .members
            .iter()
            .map(|m| (m.type_name.as_str(), m.member_name.as_str(), m.alignment))
            .collect();
        assert_eq!(
            members,
            [
                ("int8_t", "e", 0),
                ("float", "co[3]", 4),
                ("float", "mat[4][4]", 16),
                ("ListBase", "list", 0),
                ("int", "flags", 0),
            ]
        );
    }

    #[test]
    fn rejects_long_and_bad_padding_names() {
        let (_s, _e, ok) = parse("struct S { long value; };");
        assert!(!ok);
        let (_s, _e, ok) = parse("struct S { int pad1; };");
        assert!(!ok);
        let (_s, _e, ok) = parse("struct S { int _hidden; };");
        assert!(!ok);
    }

    #[test]
    fn enum_without_underlying_type_fails_substitution() {
        let (mut structs, enums, ok) =
            parse("enum Plain { A };\nstruct S { Plain p; };\n");
        assert!(ok);
        assert!(!substitute_cpp_types(&mut structs, &enums, false));
    }
}
