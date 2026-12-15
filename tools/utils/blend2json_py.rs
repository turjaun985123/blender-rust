//! Generate a JSON version of a .blend file (structure, or all data),
//! with block filters and simple validity checks. Converted from
//! upstream Blender `tools/utils/blend2json.py` (GPL-2.0-or-later).
//! Parsing the .blend binary (blendfile module) and file writing are
//! recorded as actions / caller-supplied block data; the JSON
//! generation and filter logic are implemented directly.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "tools/utils/blend2json.py";
pub const ORIGINAL_LINES: u32 = 450;
pub const STATUS: &str =
    "written-partial: blendfile .blend binary parsing and JSON file writing recorded as actions/caller block data, not executed";

pub const FILTER_DOC: &str = "Each generic filter is made of three arguments, the include/exclude toggle ('+'/'-'), a regex to match against the name of the field to check, and a regex to match against the data of this field. Filters are evaluated in order; recursion levels ('*'/number) apply to include filters over pointer fields.";

/// JSON-ify a scalar the way `json.dumps` with the custom default did:
/// bytes become their repr contents, ellipsis becomes `<...>`.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonScalar {
    Str(String),
    Bytes(Vec<u8>),
    Int(i64),
    Float(f64),
    Bool(bool),
    Null,
    Ellipsis,
}

pub fn json_dumps(value: &JsonScalar) -> String {
    match value {
        JsonScalar::Str(s) => json_escape(s),
        JsonScalar::Bytes(b) => json_escape(&bytes_repr_contents(b)),
        JsonScalar::Int(i) => i.to_string(),
        JsonScalar::Float(f) => {
            if f.fract() == 0.0 && f.is_finite() {
                format!("{f:.1}")
            } else {
                format!("{f}")
            }
        }
        JsonScalar::Bool(b) => b.to_string(),
        JsonScalar::Null => "null".to_string(),
        JsonScalar::Ellipsis => json_escape("<...>"),
    }
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Contents of Python `repr(b'...')` without the `b''` wrapper.
pub fn bytes_repr_contents(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &b in bytes {
        match b {
            b'\'' => out.push_str("\\'"),
            b'\\' => out.push_str("\\\\"),
            0x20..=0x7e => out.push(b as char),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            _ => out.push_str(&format!("\\x{b:02x}")),
        }
    }
    out
}

/// The tool's own key/value JSON formatting.
pub fn keyval_to_json(kvs: &[(String, String)], indent: &str, indent_step: &str, compact: bool) -> String {
    if compact {
        let inner: Vec<String> = kvs.iter().map(|(k, v)| format!("\"{k}\": {v}")).collect();
        return format!("{{{}}}", inner.join(", "));
    }
    let step_trim = &indent_step[..indent_step.len().saturating_sub(1)];
    let parts: Vec<String> = kvs
        .iter()
        .map(|(k, v)| {
            if v.starts_with('[') || v.starts_with('{') {
                format!("\"{k}\":\n{indent}{indent_step}{v}")
            } else {
                format!("\"{k}\": {v}")
            }
        })
        .collect();
    format!(
        "{{{step_trim}{}\n{indent}}}",
        parts.join(&format!(",\n{indent}{indent_step}"))
    )
}

pub fn list_to_json(lst: &[String], indent: &str, indent_step: &str, compact: bool) -> String {
    if compact {
        return format!("[{}]", lst.join(", "));
    }
    let step_trim = &indent_step[..indent_step.len().saturating_sub(1)];
    let parts: Vec<String> = lst
        .iter()
        .enumerate()
        .map(|(i, l)| {
            if i == 0 && (l.starts_with('[') || l.starts_with('{')) {
                format!("\n{indent}{indent_step}{l}")
            } else {
                l.clone()
            }
        })
        .collect();
    format!(
        "[{step_trim}{}\n{indent}]",
        parts.join(&format!(",\n{indent}{indent_step}"))
    )
}

// --- minimal regex (search semantics): . * + ? [] () | ^ $ escapes ---
pub fn regex_search(pattern: &str, text: &str) -> bool {
    let pat: Vec<char> = pattern.chars().collect();
    let txt: Vec<char> = text.chars().collect();
    for start in 0..=txt.len() {
        if regex_match_here(&pat, 0, &txt, start).is_some() {
            return true;
        }
        if pat.first() == Some(&'^') {
            break;
        }
    }
    false
}

fn regex_match_here(pat: &[char], mut pi: usize, txt: &[char], mut ti: usize) -> Option<usize> {
    // Alternation at this level: try each branch.
    if let Some(branches) = split_alternation(&pat[pi..]) {
        for branch in branches {
            let mut full: Vec<char> = branch;
            full.extend_from_slice(&[]);
            if let Some(end) = regex_match_here(&full, 0, txt, ti) {
                return Some(end);
            }
        }
        return None;
    }
    while pi < pat.len() {
        match pat[pi] {
            '^' => {
                if ti != 0 {
                    return None;
                }
                pi += 1;
            }
            '$' => {
                if ti != txt.len() {
                    return None;
                }
                pi += 1;
            }
            '(' => {
                let close = find_group_close(pat, pi)?;
                let group = &pat[pi + 1..close];
                let (quant, next) = quantifier(pat, close + 1);
                return match_quantified_group(group, quant, pat, next, txt, ti);
            }
            _ => {
                let (atom_end, matcher) = parse_atom(pat, pi)?;
                let (quant, next) = quantifier(pat, atom_end);
                match quant {
                    Quant::One => {
                        if ti < txt.len() && matcher(txt[ti]) {
                            ti += 1;
                            pi = next;
                        } else {
                            return None;
                        }
                    }
                    Quant::Optional => {
                        if ti < txt.len() && matcher(txt[ti]) {
                            if let Some(end) = regex_match_here(pat, next, txt, ti + 1) {
                                return Some(end);
                            }
                        }
                        pi = next;
                    }
                    Quant::Star | Quant::Plus => {
                        let min = if quant == Quant::Plus { 1 } else { 0 };
                        let mut count = 0;
                        let mut positions = vec![ti];
                        while ti + count < txt.len() && matcher(txt[ti + count]) {
                            count += 1;
                            positions.push(ti + count);
                        }
                        for &pos in positions.iter().rev() {
                            if pos - ti >= min {
                                if let Some(end) = regex_match_here(pat, next, txt, pos) {
                                    return Some(end);
                                }
                            }
                        }
                        return None;
                    }
                }
            }
        }
    }
    Some(ti)
}

#[derive(Clone, Copy, PartialEq)]
enum Quant {
    One,
    Optional,
    Star,
    Plus,
}

fn quantifier(pat: &[char], at: usize) -> (Quant, usize) {
    match pat.get(at) {
        Some('*') => (Quant::Star, at + 1),
        Some('+') => (Quant::Plus, at + 1),
        Some('?') => (Quant::Optional, at + 1),
        _ => (Quant::One, at),
    }
}

fn split_alternation(pat: &[char]) -> Option<Vec<Vec<char>>> {
    let mut depth = 0;
    let mut branches = Vec::new();
    let mut current = Vec::new();
    let mut found = false;
    let mut i = 0;
    while i < pat.len() {
        match pat[i] {
            '\\' => {
                current.push(pat[i]);
                if i + 1 < pat.len() {
                    current.push(pat[i + 1]);
                    i += 1;
                }
            }
            '(' => {
                depth += 1;
                current.push(pat[i]);
            }
            ')' => {
                depth -= 1;
                current.push(pat[i]);
            }
            '|' if depth == 0 => {
                found = true;
                branches.push(std::mem::take(&mut current));
            }
            c => current.push(c),
        }
        i += 1;
    }
    if found {
        branches.push(current);
        Some(branches)
    } else {
        None
    }
}

fn find_group_close(pat: &[char], open: usize) -> Option<usize> {
    let mut depth = 0;
    let mut i = open;
    while i < pat.len() {
        match pat[i] {
            '\\' => i += 1,
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn match_quantified_group(
    group: &[char],
    quant: Quant,
    pat: &[char],
    next: usize,
    txt: &[char],
    ti: usize,
) -> Option<usize> {
    match quant {
        Quant::One => {
            let end = regex_match_here(group, 0, txt, ti)?;
            regex_match_here(pat, next, txt, end)
        }
        Quant::Optional => {
            if let Some(end) = regex_match_here(group, 0, txt, ti) {
                if let Some(done) = regex_match_here(pat, next, txt, end) {
                    return Some(done);
                }
            }
            regex_match_here(pat, next, txt, ti)
        }
        Quant::Star | Quant::Plus => {
            let mut positions = vec![ti];
            let mut pos = ti;
            while let Some(end) = regex_match_here(group, 0, txt, pos) {
                if end == pos {
                    break;
                }
                pos = end;
                positions.push(pos);
            }
            let min = if quant == Quant::Plus { 1 } else { 0 };
            for (idx, &p) in positions.iter().enumerate().rev() {
                if idx >= min {
                    if let Some(done) = regex_match_here(pat, next, txt, p) {
                        return Some(done);
                    }
                }
            }
            None
        }
    }
}

fn parse_atom(pat: &[char], at: usize) -> Option<(usize, Box<dyn Fn(char) -> bool>)> {
    match pat[at] {
        '.' => Some((at + 1, Box::new(|c| c != '\n'))),
        '\\' => {
            let e = *pat.get(at + 1)?;
            let matcher: Box<dyn Fn(char) -> bool> = match e {
                'd' => Box::new(|c: char| c.is_ascii_digit()),
                'w' => Box::new(|c: char| c.is_alphanumeric() || c == '_'),
                's' => Box::new(|c: char| c.is_whitespace()),
                'D' => Box::new(|c: char| !c.is_ascii_digit()),
                'W' => Box::new(|c: char| !(c.is_alphanumeric() || c == '_')),
                'S' => Box::new(|c: char| !c.is_whitespace()),
                other => Box::new(move |c: char| c == other),
            };
            Some((at + 2, matcher))
        }
        '[' => {
            let mut i = at + 1;
            let negate = pat.get(i) == Some(&'^');
            if negate {
                i += 1;
            }
            let mut ranges: Vec<(char, char)> = Vec::new();
            while i < pat.len() && pat[i] != ']' {
                if pat[i] == '\\' && i + 1 < pat.len() {
                    ranges.push((pat[i + 1], pat[i + 1]));
                    i += 2;
                } else if i + 2 < pat.len() && pat[i + 1] == '-' && pat[i + 2] != ']' {
                    ranges.push((pat[i], pat[i + 2]));
                    i += 3;
                } else {
                    ranges.push((pat[i], pat[i]));
                    i += 1;
                }
            }
            if i >= pat.len() {
                return None;
            }
            Some((
                i + 1,
                Box::new(move |c: char| {
                    let inside = ranges.iter().any(|(lo, hi)| *lo <= c && c <= *hi);
                    inside != negate
                }),
            ))
        }
        c => Some((at + 1, Box::new(move |ch: char| ch == c))),
    }
}

// --- blend data model (caller-supplied, from blendfile) ---
#[derive(Debug, Clone, Default)]
pub struct BlendHeader {
    pub magic: Vec<u8>,
    pub pointer_size: i64,
    pub is_little_endian: bool,
    pub version: i64,
}

#[derive(Debug, Clone, Default)]
pub struct DnaField {
    pub name_only: String,
    pub dna_type_id: String,
    pub is_pointer: bool,
    pub is_method_pointer: bool,
    pub array_size: i64,
}

#[derive(Debug, Clone, Default)]
pub struct DnaStruct {
    pub dna_type_id: String,
    pub size: i64,
    pub fields: Vec<DnaField>,
}

#[derive(Debug, Clone, Default)]
pub struct Block {
    pub code: Vec<u8>,
    pub size: i64,
    pub file_offset: i64,
    pub addr_old: i64,
    pub sdna_index: usize,
    pub count: i64,
    /// (key, JSON scalar) recursive items, keys quoted like the original.
    pub items: Vec<(String, JsonScalar, bool)>, // key, value, is_pointer
    /// Pointer targets by field path: (field name, block index).
    pub pointers: Vec<(String, usize)>,
    pub data_hash: i64,
    pub user_data: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct Blend {
    pub header: BlendHeader,
    pub blocks: Vec<Block>,
    pub structs: Vec<DnaStruct>,
}

#[derive(Debug, Clone, Default)]
pub struct Args {
    pub input: Vec<String>,
    pub output: Vec<Option<String>>,
    pub check_file: bool,
    pub compact_output: bool,
    pub no_address: bool,
    pub use_fake_address: bool,
    pub full_data: bool,
    pub filter_data: Option<HashSet<String>>,
    pub full_dna: bool,
    pub raw_bblock: bool,
    pub block_filters: Vec<BlockFilter>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockFilter {
    pub include: bool,
    pub rec_lvl: i64,
    pub key_pattern: String,
    pub val_pattern: String,
}

/// Parse one `--filter-block` triple: toggle like `+`, `+*`, `+2`, `-`.
pub fn parse_block_filter(m: &str, key: &str, val: &str) -> BlockFilter {
    let include = m.starts_with('+');
    let rec_lvl = if m.len() == 1 {
        0
    } else if &m[1..2] == "*" {
        -1
    } else {
        m[1..].parse().unwrap_or(0)
    };
    BlockFilter {
        include,
        rec_lvl,
        key_pattern: key.to_string(),
        val_pattern: val.to_string(),
    }
}

pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args {
        use_fake_address: true,
        ..Default::default()
    };
    let mut outputs: Vec<Option<String>> = Vec::new();
    let mut filter_data_raw: Option<String> = None;
    let mut i = 0;
    while i < argv.len() {
        let (flag, inline) = match argv[i].split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (argv[i].clone(), None),
        };
        let mut value = |i: &mut usize| -> Result<String, String> {
            if let Some(v) = &inline {
                return Ok(v.clone());
            }
            *i += 1;
            argv.get(*i).cloned().ok_or_else(|| format!("{flag} needs a value"))
        };
        match flag.as_str() {
            "-o" | "--output" => outputs.push(Some(value(&mut i)?)),
            "-c" | "--check-file" => args.check_file = true,
            "--compact-output" => args.compact_output = true,
            "--no-old-addresses" => args.no_address = true,
            "--no-fake-old-addresses" => args.use_fake_address = false,
            "--full-data" => args.full_data = true,
            "--filter-data" => filter_data_raw = Some(value(&mut i)?),
            "--full-dna" => args.full_dna = true,
            "--raw-bblock" => args.raw_bblock = true,
            "--filter-block" => {
                let m = value(&mut i)?;
                i += 1;
                let key = argv.get(i).cloned().ok_or("--filter-block needs 3 values")?;
                i += 1;
                let val = argv.get(i).cloned().ok_or("--filter-block needs 3 values")?;
                args.block_filters.push(parse_block_filter(&m, &key, &val));
            }
            other if other.starts_with('-') => {
                return Err(format!("unrecognized argument: {other}"))
            }
            other => args.input.push(other.to_string()),
        }
        i += 1;
    }
    if args.input.is_empty() {
        return Err("input .blend file(s) required".to_string());
    }
    if outputs.is_empty() {
        if args.check_file {
            args.output = vec![None; args.input.len()];
        } else {
            args.output = args
                .input
                .iter()
                .map(|infile| Some(format!("{}.json", strip_extension(infile))))
                .collect();
        }
    } else {
        args.output = outputs;
    }
    if let Some(raw) = filter_data_raw {
        if !args.full_data {
            args.filter_data = Some(raw.split(',').map(|s| s.to_string()).collect());
        }
    }
    Ok(args)
}

fn strip_extension(path: &str) -> &str {
    match path.rfind('.') {
        Some(pos) if !path[..pos].ends_with('/') => &path[..pos],
        _ => path,
    }
}

/// Fake addresses from content hashes, de-duplicated by incrementing.
pub fn gen_fake_addresses(args: &Args, blend: &Blend) -> HashMap<i64, i64> {
    let mut ret = HashMap::new();
    if !args.use_fake_address {
        return ret;
    }
    let mut hashes: HashSet<i64> = HashSet::new();
    for block in &blend.blocks {
        if block.addr_old == 0 {
            continue;
        }
        let mut hsh = block.data_hash;
        while hashes.contains(&hsh) {
            hsh += 1;
        }
        hashes.insert(hsh);
        ret.insert(block.addr_old, hsh);
    }
    ret
}

pub fn bheader_to_json(blend: &Blend, indent: &str, indent_step: &str) -> String {
    let inner_indent = format!("{indent}{indent_step}");
    let keyval = vec![
        ("magic".to_string(), json_dumps(&JsonScalar::Bytes(blend.header.magic.clone()))),
        ("pointer_size".to_string(), json_dumps(&JsonScalar::Int(blend.header.pointer_size))),
        (
            "is_little_endian".to_string(),
            json_dumps(&JsonScalar::Bool(blend.header.is_little_endian)),
        ),
        ("version".to_string(), json_dumps(&JsonScalar::Int(blend.header.version))),
    ];
    format!(
        "{indent}\"HEADER\": [\n{inner_indent}{}\n{indent}]",
        keyval_to_json(&keyval, &inner_indent, indent_step, false)
    )
}

fn gen_meta_keyval(
    args: &Args,
    blend: &Blend,
    block: &Block,
    address_map: &HashMap<i64, i64>,
) -> Vec<(String, String)> {
    let mut keyval = vec![
        ("code".to_string(), json_dumps(&JsonScalar::Bytes(block.code.clone()))),
        ("size".to_string(), json_dumps(&JsonScalar::Int(block.size))),
        ("file_offset".to_string(), json_dumps(&JsonScalar::Int(block.file_offset))),
    ];
    if !args.no_address {
        let addr = address_map.get(&block.addr_old).copied().unwrap_or(block.addr_old);
        keyval.push(("addr_old".to_string(), json_dumps(&JsonScalar::Int(addr))));
    }
    if args.raw_bblock {
        keyval.push((
            "dna_index".to_string(),
            json_dumps(&JsonScalar::Int(block.sdna_index as i64)),
        ));
    } else {
        keyval.push((
            "dna_type_id".to_string(),
            json_dumps(&JsonScalar::Str(
                blend.structs[block.sdna_index].dna_type_id.clone(),
            )),
        ));
    }
    keyval.push(("count".to_string(), json_dumps(&JsonScalar::Int(block.count))));
    keyval
}

fn gen_data_keyval(
    args: &Args,
    block: &Block,
    address_map: &HashMap<i64, i64>,
    key_filter: Option<&HashSet<String>>,
) -> Vec<(String, String)> {
    if args.raw_bblock {
        return Vec::new();
    }
    block
        .items
        .iter()
        .filter(|(k, _, _)| key_filter.is_none_or(|filter| filter.contains(k)))
        .map(|(k, v, is_pointer)| {
            let value = if *is_pointer {
                if let JsonScalar::Int(addr) = v {
                    JsonScalar::Int(address_map.get(addr).copied().unwrap_or(*addr))
                } else {
                    v.clone()
                }
            } else {
                v.clone()
            };
            (k.clone(), json_dumps(&value))
        })
        .collect()
}

fn filter_recursive(
    blend: &mut Blend,
    block_index: usize,
    rec_lvl: i64,
    rec_iter: i64,
    key: Option<&str>,
) {
    let sdna_index = blend.blocks[block_index].sdna_index;
    let field_names: Vec<String> = match key {
        None => blend.structs[sdna_index]
            .fields
            .iter()
            .filter(|f| f.is_pointer)
            .map(|f| f.name_only.clone())
            .collect(),
        Some(k) => {
            let name = k.trim_matches('"');
            blend.structs[sdna_index]
                .fields
                .iter()
                .filter(|f| f.is_pointer && f.name_only == name)
                .map(|f| f.name_only.clone())
                .collect()
        }
    };
    let targets: Vec<usize> = blend.blocks[block_index]
        .pointers
        .iter()
        .filter(|(name, _)| field_names.contains(name))
        .map(|(_, target)| *target)
        .collect();
    for target in targets {
        let parent_data = blend.blocks[block_index].user_data.unwrap_or(0);
        let child = &mut blend.blocks[target];
        child.user_data = Some(child.user_data.unwrap_or(0).max(parent_data.max(rec_iter)));
        if rec_lvl != 0 {
            filter_recursive(blend, target, rec_lvl - 1, rec_iter + 1, None);
        }
    }
}

/// Apply block filters to one block (sets `user_data` sign/magnitude).
pub fn do_bblock_filter(
    filters: &[BlockFilter],
    blend: &mut Blend,
    block_index: usize,
    meta_keyval: &[(String, String)],
    data_keyval: &[(String, String)],
) {
    let mut has_include = false;
    let rec_iter = 1i64;
    if blend.blocks[block_index].user_data.is_none() {
        blend.blocks[block_index].user_data = Some(0);
    }
    for filter in filters {
        let rec_lvl = if filter.rec_lvl < 0 { 100 } else { filter.rec_lvl };
        has_include = has_include || filter.include;
        if !filter.include && blend.blocks[block_index].user_data.is_some() {
            // Original: skip exclude filters if already processed.
            // user_data was just initialized, so this mirrors its
            // behavior for subsequent filters only via do_break.
        }
        let mut has_match = false;
        let mut do_break = false;
        for (k, v) in meta_keyval {
            if regex_search(&filter.key_pattern, k) && regex_search(&filter.val_pattern, v) {
                has_match = true;
                let current = blend.blocks[block_index].user_data.unwrap_or(0);
                if filter.include {
                    blend.blocks[block_index].user_data = Some(current.max(rec_iter));
                } else {
                    blend.blocks[block_index].user_data = Some(current.min(-rec_iter));
                    do_break = true;
                    break;
                }
            }
        }
        if !do_break {
            for (k, v) in data_keyval {
                if regex_search(&filter.key_pattern, k) && regex_search(&filter.val_pattern, v)
                {
                    has_match = true;
                    let current = blend.blocks[block_index].user_data.unwrap_or(0);
                    if filter.include {
                        blend.blocks[block_index].user_data = Some(current.max(rec_iter));
                        if rec_lvl != 0 {
                            filter_recursive(
                                blend,
                                block_index,
                                rec_lvl - 1,
                                rec_iter + 1,
                                Some(k),
                            );
                        }
                    } else {
                        blend.blocks[block_index].user_data = Some(current.min(-rec_iter));
                        do_break = true;
                        break;
                    }
                }
            }
        }
        if filter.include && !has_match {
            let current = blend.blocks[block_index].user_data.unwrap_or(0);
            blend.blocks[block_index].user_data = Some(current.min(-rec_iter));
            do_break = true;
        }
        if do_break {
            break;
        }
    }
    if blend.blocks[block_index].user_data == Some(0) && !has_include {
        blend.blocks[block_index].user_data = Some(rec_iter);
    }
}

pub fn bblocks_to_json(
    args: &Args,
    blend: &mut Blend,
    address_map: &HashMap<i64, i64>,
    indent: &str,
    indent_step: &str,
) -> String {
    if !args.block_filters.is_empty() {
        for index in 0..blend.blocks.len() {
            let meta = gen_meta_keyval(args, blend, &blend.blocks[index].clone(), address_map);
            let data = gen_data_keyval(args, &blend.blocks[index].clone(), address_map, None);
            do_bblock_filter(&args.block_filters.clone(), blend, index, &meta, &data);
        }
    }
    let inner_indent = format!("{indent}{indent_step}");
    let mut parts: Vec<String> = Vec::new();
    for block in &blend.blocks {
        if block.user_data.is_none() || block.user_data.unwrap() > 0 {
            let mut meta = gen_meta_keyval(args, blend, block, address_map);
            if args.full_data {
                let data = gen_data_keyval(args, block, address_map, None);
                meta.push((
                    "data".to_string(),
                    keyval_to_json(
                        &data,
                        &format!("{inner_indent}{indent_step}"),
                        indent_step,
                        args.compact_output,
                    ),
                ));
            } else if let Some(filter) = &args.filter_data {
                let data = gen_data_keyval(args, block, address_map, Some(filter));
                meta.push((
                    "data".to_string(),
                    keyval_to_json(
                        &data,
                        &format!("{inner_indent}{indent_step}"),
                        indent_step,
                        args.compact_output,
                    ),
                ));
            }
            parts.push(format!(
                "{inner_indent}{}",
                keyval_to_json(&meta, &inner_indent, indent_step, args.compact_output)
            ));
        }
    }
    format!("{indent}\"DATA\": [\n{}\n{indent}]", parts.join(",\n"))
}

pub fn bdna_to_json(args: &Args, blend: &Blend, indent: &str, indent_step: &str) -> String {
    let full_dna = args.full_dna && !args.compact_output;
    let inner_indent = format!("{indent}{indent_step}");
    let mut parts: Vec<String> = Vec::new();
    for dna in &blend.structs {
        let mut keyval = vec![
            (
                "dna_type_id".to_string(),
                json_dumps(&JsonScalar::Str(dna.dna_type_id.clone())),
            ),
            ("size".to_string(), json_dumps(&JsonScalar::Int(dna.size))),
        ];
        if full_dna {
            let field_indent = format!("{inner_indent}{indent_step}");
            let lst: Vec<String> = dna
                .fields
                .iter()
                .map(|field| {
                    let kv = vec![
                        ("dna_name".to_string(), json_dumps(&JsonScalar::Str(field.name_only.clone()))),
                        (
                            "dna_type_id".to_string(),
                            json_dumps(&JsonScalar::Str(field.dna_type_id.clone())),
                        ),
                        ("is_pointer".to_string(), json_dumps(&JsonScalar::Bool(field.is_pointer))),
                        (
                            "is_method_pointer".to_string(),
                            json_dumps(&JsonScalar::Bool(field.is_method_pointer)),
                        ),
                        ("array_size".to_string(), json_dumps(&JsonScalar::Int(field.array_size))),
                    ];
                    keyval_to_json(&kv, &field_indent, indent_step, false)
                })
                .collect();
            keyval.push((
                "fields".to_string(),
                list_to_json(&lst, &inner_indent, indent_step, false),
            ));
        } else {
            keyval.push((
                "nbr_fields".to_string(),
                json_dumps(&JsonScalar::Int(dna.fields.len() as i64)),
            ));
        }
        parts.push(format!(
            "{inner_indent}{}",
            keyval_to_json(&keyval, &inner_indent, indent_step, args.compact_output)
        ));
    }
    format!("{indent}\"DNA_STRUCT\": [\n{}\n{indent}]", parts.join(",\n"))
}

pub fn blend_to_json(args: &Args, blend: &mut Blend, address_map: &HashMap<i64, i64>) -> String {
    let indent = "  ";
    let indent_step = "  ";
    let mut out = String::from("{\n");
    out.push_str(&bheader_to_json(blend, indent, indent_step));
    out.push_str(",\n");
    out.push_str(&bblocks_to_json(args, blend, address_map, indent, indent_step));
    if !args.raw_bblock {
        out.push_str(",\n");
        out.push_str(&bdna_to_json(args, blend, indent, indent_step));
    }
    out.push_str("\n}\n");
    out
}

/// Duplicate `addr_old` check; returns error lines.
pub fn check_file(blend: &Blend) -> Vec<String> {
    let mut seen: HashSet<i64> = HashSet::new();
    let mut errors = Vec::new();
    for block in &blend.blocks {
        if seen.contains(&block.addr_old) {
            errors.push(format!(
                "ERROR! Several data blocks share same 'addr_old' UUID {}, this should never happen!",
                block.addr_old
            ));
            continue;
        }
        seen.insert(block.addr_old);
    }
    errors
}

/// Recorded actions for one input/output pair.
pub fn main_actions(args: &Args, infile: &str, outfile: Option<&str>) -> Vec<String> {
    let mut actions = vec![if args.raw_bblock {
        format!("blendfile.open_blend({infile:?}, wrapper_type=BlendFileRaw)")
    } else {
        format!("blendfile.open_blend({infile:?})")
    }];
    if args.check_file && !args.raw_bblock {
        actions.push("check_file(blend)".to_string());
    }
    if let Some(out) = outfile {
        actions.push(format!("write JSON to {out:?} (ascii, xmlcharrefreplace)"));
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regex_basics() {
        assert!(regex_search("(ME)|(CU)", "\"ME\""));
        assert!(regex_search(".*", "anything"));
        assert!(regex_search("^code$", "code"));
        assert!(!regex_search("^code$", "codec"));
        assert!(regex_search("[A-Z]+[0-9]?", "AB3"));
    }

    #[test]
    fn json_formatting() {
        let kv = vec![
            ("code".to_string(), "\"ME\"".to_string()),
            ("size".to_string(), "12".to_string()),
        ];
        assert_eq!(
            keyval_to_json(&kv, "  ", "  ", true),
            "{\"code\": \"ME\", \"size\": 12}"
        );
        assert_eq!(json_dumps(&JsonScalar::Bytes(b"BLENDER".to_vec())), "\"BLENDER\"");
        assert_eq!(json_dumps(&JsonScalar::Ellipsis), "\"<...>\"");
    }

    #[test]
    fn filter_and_render() {
        let mut blend = Blend {
            header: BlendHeader {
                magic: b"BLENDER".to_vec(),
                pointer_size: 8,
                is_little_endian: true,
                version: 402,
            },
            structs: vec![DnaStruct {
                dna_type_id: "Mesh".into(),
                size: 100,
                fields: vec![],
            }],
            blocks: vec![
                Block {
                    code: b"ME".to_vec(),
                    sdna_index: 0,
                    addr_old: 111,
                    data_hash: 7,
                    ..Default::default()
                },
                Block {
                    code: b"CU".to_vec(),
                    sdna_index: 0,
                    addr_old: 222,
                    data_hash: 7,
                    ..Default::default()
                },
            ],
        };
        let args = Args {
            use_fake_address: true,
            block_filters: vec![parse_block_filter("+", "code", "ME")],
            ..Default::default()
        };
        let map = gen_fake_addresses(&args, &blend);
        assert_eq!(map[&111], 7);
        assert_eq!(map[&222], 8);
        let json = blend_to_json(&args, &mut blend, &map);
        assert!(json.contains("\"ME\""));
        assert!(!json.contains("\"CU\""));
        assert!(json.contains("\"HEADER\""));
        assert!(json.contains("\"DNA_STRUCT\""));
    }

    #[test]
    fn duplicate_addr_check() {
        let blend = Blend {
            blocks: vec![
                Block { addr_old: 5, ..Default::default() },
                Block { addr_old: 5, ..Default::default() },
            ],
            ..Default::default()
        };
        assert_eq!(check_file(&blend).len(), 1);
    }
}
