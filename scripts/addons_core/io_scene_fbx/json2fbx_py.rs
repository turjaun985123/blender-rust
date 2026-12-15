//! Rust port of `io_scene_fbx/json2fbx.py`: convert the JSON element tree
//! produced by `fbx2json` back into a binary FBX file.
//!
//! Input nodes are `[id, [data, ...], "data_types", [subtree, ...]]`;
//! `data_types` aligns with `data`: Z int8, Y int16, B bool, C char,
//! I int32, F float32, D float64, L int64, R bytes, S string, and
//! f/i/d/l/b/c for float32/int32/float64/int64/bool/byte arrays.
//! The original delegated writing to `encode_bin`; the binary writer is
//! implemented here so the conversion is complete standalone.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_fbx/json2fbx.py";
pub const ORIGINAL_LINES: u32 = 165;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<Json>),
    Dict(Vec<(String, Json)>),
}

impl Json {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Int(i) => Some(*i as f64),
            Json::Float(f) => Some(*f),
            Json::Bool(b) => Some(*b as i64 as f64),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Int(i) => Some(*i),
            Json::Float(f) => Some(*f as i64),
            Json::Bool(b) => Some(*b as i64),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self { Json::Str(s) => Some(s), _ => None }
    }
    pub fn as_list(&self) -> Option<&[Json]> {
        match self { Json::List(l) => Some(l), _ => None }
    }
}

/// Minimal JSON parser sufficient for fbx2json output.
pub fn parse_json_text(text: &str) -> Result<Json, String> {
    let bytes = text.as_bytes();
    let mut pos = 0usize;
    let value = parse_value(bytes, &mut pos)?;
    skip_ws(bytes, &mut pos);
    if pos != bytes.len() {
        return Err(format!("trailing data at byte {pos}"));
    }
    Ok(value)
}

fn skip_ws(b: &[u8], pos: &mut usize) {
    while *pos < b.len() && matches!(b[*pos], b' ' | b'\t' | b'\n' | b'\r') {
        *pos += 1;
    }
}

fn parse_value(b: &[u8], pos: &mut usize) -> Result<Json, String> {
    skip_ws(b, pos);
    match b.get(*pos) {
        Some(b'[') => {
            *pos += 1;
            let mut items = Vec::new();
            skip_ws(b, pos);
            if b.get(*pos) == Some(&b']') {
                *pos += 1;
                return Ok(Json::List(items));
            }
            loop {
                items.push(parse_value(b, pos)?);
                skip_ws(b, pos);
                match b.get(*pos) {
                    Some(b',') => *pos += 1,
                    Some(b']') => {
                        *pos += 1;
                        return Ok(Json::List(items));
                    }
                    _ => return Err(format!("expected , or ] at byte {}", *pos)),
                }
            }
        }
        Some(b'{') => {
            *pos += 1;
            let mut items = Vec::new();
            skip_ws(b, pos);
            if b.get(*pos) == Some(&b'}') {
                *pos += 1;
                return Ok(Json::Dict(items));
            }
            loop {
                let key = match parse_value(b, pos)? {
                    Json::Str(s) => s,
                    _ => return Err("object key must be a string".into()),
                };
                skip_ws(b, pos);
                if b.get(*pos) != Some(&b':') {
                    return Err(format!("expected : at byte {}", *pos));
                }
                *pos += 1;
                let value = parse_value(b, pos)?;
                items.push((key, value));
                skip_ws(b, pos);
                match b.get(*pos) {
                    Some(b',') => *pos += 1,
                    Some(b'}') => {
                        *pos += 1;
                        return Ok(Json::Dict(items));
                    }
                    _ => return Err(format!("expected , or }} at byte {}", *pos)),
                }
            }
        }
        Some(b'"') => Ok(Json::Str(parse_string(b, pos)?)),
        Some(_) if b[*pos..].starts_with(b"true") => {
            *pos += 4;
            Ok(Json::Bool(true))
        }
        Some(_) if b[*pos..].starts_with(b"false") => {
            *pos += 5;
            Ok(Json::Bool(false))
        }
        Some(_) if b[*pos..].starts_with(b"null") => {
            *pos += 4;
            Ok(Json::Null)
        }
        Some(_) => parse_number(b, pos),
        None => Err("unexpected end of JSON".into()),
    }
}

fn parse_string(b: &[u8], pos: &mut usize) -> Result<String, String> {
    // b[*pos] == '"'
    *pos += 1;
    let mut out = String::new();
    loop {
        match b.get(*pos) {
            None => return Err("unterminated string".into()),
            Some(b'"') => {
                *pos += 1;
                return Ok(out);
            }
            Some(b'\\') => {
                *pos += 1;
                match b.get(*pos) {
                    Some(b'"') => out.push('"'),
                    Some(b'\\') => out.push('\\'),
                    Some(b'/') => out.push('/'),
                    Some(b'b') => out.push('\u{0008}'),
                    Some(b'f') => out.push('\u{000c}'),
                    Some(b'n') => out.push('\n'),
                    Some(b'r') => out.push('\r'),
                    Some(b't') => out.push('\t'),
                    Some(b'u') => {
                        let hex = std::str::from_utf8(
                            b.get(*pos + 1..*pos + 5).ok_or("bad \\u escape")?,
                        )
                        .map_err(|e| e.to_string())?;
                        let mut code = u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
                        *pos += 4;
                        // Surrogate pair.
                        if (0xd800..0xdc00).contains(&code)
                            && b.get(*pos + 1..*pos + 3) == Some(b"\\u".as_slice())
                        {
                            let hex2 = std::str::from_utf8(
                                b.get(*pos + 3..*pos + 7).ok_or("bad surrogate")?,
                            )
                            .map_err(|e| e.to_string())?;
                            let low = u32::from_str_radix(hex2, 16).map_err(|e| e.to_string())?;
                            code = 0x10000 + ((code - 0xd800) << 10) + (low - 0xdc00);
                            *pos += 6;
                        }
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    }
                    _ => return Err("bad string escape".into()),
                }
                *pos += 1;
            }
            Some(_) => {
                let rest = std::str::from_utf8(&b[*pos..]).map_err(|e| e.to_string())?;
                let c = rest.chars().next().ok_or("unterminated string")?;
                out.push(c);
                *pos += c.len_utf8();
            }
        }
    }
}

fn parse_number(b: &[u8], pos: &mut usize) -> Result<Json, String> {
    let start = *pos;
    while *pos < b.len() && matches!(b[*pos], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
        *pos += 1;
    }
    let text = std::str::from_utf8(&b[start..*pos]).map_err(|e| e.to_string())?;
    if text.contains(['.', 'e', 'E']) {
        text.parse::<f64>().map(Json::Float).map_err(|e| e.to_string())
    } else {
        text.parse::<i64>().map(Json::Int).map_err(|e| e.to_string())
    }
}

/// One FBX element under construction (the `encode_bin.FBXElem` role).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FbxElem {
    pub id: Vec<u8>,
    /// (type code, encoded property bytes after the code)
    pub props: Vec<(u8, Vec<u8>)>,
    pub elems: Vec<FbxElem>,
}

impl FbxElem {
    pub fn new(id: Vec<u8>) -> Self {
        Self { id, props: Vec::new(), elems: Vec::new() }
    }
    pub fn add_bool(&mut self, v: bool) { self.props.push((b'B', vec![v as u8])); }
    pub fn add_char(&mut self, v: u8) { self.props.push((b'C', vec![v])); }
    pub fn add_int8(&mut self, v: i8) { self.props.push((b'Z', vec![v as u8])); }
    pub fn add_int16(&mut self, v: i16) { self.props.push((b'Y', v.to_le_bytes().to_vec())); }
    pub fn add_int32(&mut self, v: i32) { self.props.push((b'I', v.to_le_bytes().to_vec())); }
    pub fn add_int64(&mut self, v: i64) { self.props.push((b'L', v.to_le_bytes().to_vec())); }
    pub fn add_float32(&mut self, v: f32) { self.props.push((b'F', v.to_le_bytes().to_vec())); }
    pub fn add_float64(&mut self, v: f64) { self.props.push((b'D', v.to_le_bytes().to_vec())); }
    pub fn add_bytes(&mut self, v: &[u8]) {
        let mut data = (v.len() as u32).to_le_bytes().to_vec();
        data.extend_from_slice(v);
        self.props.push((b'R', data));
    }
    pub fn add_string(&mut self, v: &[u8]) {
        let mut data = (v.len() as u32).to_le_bytes().to_vec();
        data.extend_from_slice(v);
        self.props.push((b'S', data));
    }
    fn add_array(&mut self, code: u8, count: usize, raw: Vec<u8>) {
        let mut data = Vec::with_capacity(12 + raw.len());
        data.extend_from_slice(&(count as u32).to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes()); // encoding: raw
        data.extend_from_slice(&(raw.len() as u32).to_le_bytes());
        data.extend_from_slice(&raw);
        self.props.push((code, data));
    }
    pub fn add_int32_array(&mut self, v: &[i32]) {
        self.add_array(b'i', v.len(), v.iter().flat_map(|x| x.to_le_bytes()).collect());
    }
    pub fn add_int64_array(&mut self, v: &[i64]) {
        self.add_array(b'l', v.len(), v.iter().flat_map(|x| x.to_le_bytes()).collect());
    }
    pub fn add_float32_array(&mut self, v: &[f32]) {
        self.add_array(b'f', v.len(), v.iter().flat_map(|x| x.to_le_bytes()).collect());
    }
    pub fn add_float64_array(&mut self, v: &[f64]) {
        self.add_array(b'd', v.len(), v.iter().flat_map(|x| x.to_le_bytes()).collect());
    }
    pub fn add_bool_array(&mut self, v: &[bool]) {
        self.add_array(b'b', v.len(), v.iter().map(|x| *x as u8).collect());
    }
    pub fn add_byte_array(&mut self, v: &[u8]) {
        self.add_array(b'c', v.len(), v.to_vec());
    }
}

pub fn elem_empty(parent: Option<&mut FbxElem>, name: Vec<u8>) -> FbxElem {
    let elem = FbxElem::new(name);
    if let Some(parent) = parent {
        parent.elems.push(elem.clone());
    }
    elem
}

/// Decode the escaped byte-string form fbx2json emits for `C`/`R`
/// (the original `eval`s a bytes literal; escapes are decoded here).
pub fn decode_escaped_bytes(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() {
            match b[i + 1] {
                b'x' if i + 3 < b.len() => {
                    if let Ok(v) = u8::from_str_radix(&s[i + 2..i + 4], 16) {
                        out.push(v);
                        i += 4;
                        continue;
                    }
                    out.push(b[i]);
                    i += 1;
                }
                b'n' => { out.push(b'\n'); i += 2; }
                b'r' => { out.push(b'\r'); i += 2; }
                b't' => { out.push(b'\t'); i += 2; }
                b'0' => { out.push(0); i += 2; }
                b'\\' => { out.push(b'\\'); i += 2; }
                b'\'' => { out.push(b'\''); i += 2; }
                b'"' => { out.push(b'"'); i += 2; }
                _ => { out.push(b[i]); i += 1; }
            }
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

fn numbers<T>(data: &Json, conv: impl Fn(&Json) -> Option<T>) -> Result<Vec<T>, String> {
    data.as_list()
        .ok_or("array property data is not a list")?
        .iter()
        .map(|v| conv(v).ok_or_else(|| "array element has wrong type".to_string()))
        .collect()
}

/// Recursive conversion; returns the FBX version if this subtree
/// contains the `FBXVersion` element, else 0.
pub fn parse_json_rec(json_node: &Json) -> Result<(FbxElem, i64), String> {
    let node = json_node.as_list().ok_or("json node is not a list")?;
    if node.len() != 4 {
        return Err(format!("json node has {} items, expected 4", node.len()));
    }
    let name = node[0].as_str().ok_or("element id is not a string")?;
    let data = node[1].as_list().ok_or("element data is not a list")?;
    let data_types = node[2].as_str().ok_or("data_types is not a string")?;
    let children = node[3].as_list().ok_or("subtree is not a list")?;
    if data_types.len() != data.len() {
        return Err("data_types length does not match data length".into());
    }
    let mut ver = 0i64;
    let mut elem = FbxElem::new(name.as_bytes().to_vec());
    for (d, dt) in data.iter().zip(data_types.bytes()) {
        match dt {
            b'B' => elem.add_bool(d.as_i64().ok_or("bool prop")? != 0),
            b'C' => {
                let bytes = decode_escaped_bytes(d.as_str().ok_or("char prop")?);
                elem.add_char(*bytes.first().ok_or("empty char prop")?);
            }
            b'Z' => elem.add_int8(d.as_i64().ok_or("int8 prop")? as i8),
            b'Y' => elem.add_int16(d.as_i64().ok_or("int16 prop")? as i16),
            b'I' => elem.add_int32(d.as_i64().ok_or("int32 prop")? as i32),
            b'L' => elem.add_int64(d.as_i64().ok_or("int64 prop")?),
            b'F' => elem.add_float32(d.as_f64().ok_or("float32 prop")? as f32),
            b'D' => elem.add_float64(d.as_f64().ok_or("float64 prop")?),
            b'R' => elem.add_bytes(&decode_escaped_bytes(d.as_str().ok_or("bytes prop")?)),
            b'S' => {
                let s = d.as_str().ok_or("string prop")?;
                // "::" is the JSON-side stand-in for the \x00\x01 separator.
                let replaced = s.replace("::", "\u{0000}\u{0001}");
                elem.add_string(replaced.as_bytes());
            }
            b'i' => elem.add_int32_array(&numbers(d, |v| v.as_i64().map(|x| x as i32))?),
            b'l' => elem.add_int64_array(&numbers(d, |v| v.as_i64())?),
            b'f' => elem.add_float32_array(&numbers(d, |v| v.as_f64().map(|x| x as f32))?),
            b'd' => elem.add_float64_array(&numbers(d, |v| v.as_f64())?),
            b'b' => elem.add_bool_array(&numbers(d, |v| v.as_i64().map(|x| x != 0))?),
            b'c' => elem.add_byte_array(&numbers(d, |v| v.as_i64().map(|x| x as u8))?),
            _ => return Err(format!("unknown data type {}", dt as char)),
        }
    }
    if name == "FBXVersion" {
        if data_types != "I" {
            return Err("FBXVersion must be a single int32".into());
        }
        ver = data[0].as_i64().ok_or("FBXVersion value")?;
    }
    for child in children {
        let (child_elem, child_ver) = parse_json_rec(child)?;
        if child_ver != 0 {
            ver = child_ver;
        }
        elem.elems.push(child_elem);
    }
    Ok((elem, ver))
}

pub fn parse_json(json_root: &Json) -> Result<(FbxElem, i64), String> {
    let mut root = FbxElem::new(Vec::new());
    let mut ver = 0i64;
    for node in json_root.as_list().ok_or("json root is not a list")? {
        let (elem, node_ver) = parse_json_rec(node)?;
        if node_ver != 0 {
            ver = node_ver;
        }
        root.elems.push(elem);
    }
    Ok((root, ver))
}

pub const HEAD_MAGIC: &[u8] = b"Kaydara FBX Binary\x20\x20\x00\x1a\x00";

fn write_elem(out: &mut Vec<u8>, elem: &FbxElem, wide: bool) {
    let header_len = if wide { 25 } else { 13 };
    let prop_len: usize = elem.props.iter().map(|(_, data)| 1 + data.len()).sum();
    let start = out.len();
    // Reserve header, fill end offset after writing the body.
    out.resize(start + header_len, 0);
    out.extend_from_slice(&elem.id);
    for (code, data) in &elem.props {
        out.push(*code);
        out.extend_from_slice(data);
    }
    if !elem.elems.is_empty() {
        for child in &elem.elems {
            write_elem(out, child, wide);
        }
        out.resize(out.len() + header_len, 0); // null sentinel
    }
    let end = out.len() as u64;
    if wide {
        out[start..start + 8].copy_from_slice(&end.to_le_bytes());
        out[start + 8..start + 16].copy_from_slice(&(elem.props.len() as u64).to_le_bytes());
        out[start + 16..start + 24].copy_from_slice(&(prop_len as u64).to_le_bytes());
        out[start + 24] = elem.id.len() as u8;
    } else {
        out[start..start + 4].copy_from_slice(&(end as u32).to_le_bytes());
        out[start + 4..start + 8].copy_from_slice(&(elem.props.len() as u32).to_le_bytes());
        out[start + 8..start + 12].copy_from_slice(&(prop_len as u32).to_le_bytes());
        out[start + 12] = elem.id.len() as u8;
    }
}

/// Serialize the element tree as binary FBX (the `encode_bin.write` role).
pub fn write_fbx(root: &FbxElem, fbx_version: i64) -> Vec<u8> {
    let wide = fbx_version >= 7500;
    let mut out = HEAD_MAGIC.to_vec();
    out.extend_from_slice(&(fbx_version as u32).to_le_bytes());
    for elem in &root.elems {
        write_elem(&mut out, elem, wide);
    }
    out.resize(out.len() + if wide { 25 } else { 13 }, 0);
    out
}

/// Convert one JSON file to a sibling `.fbx` file.
pub fn json2fbx(path: &std::path::Path) -> Result<i64, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let json_root = parse_json_text(&text)?;
    let (root, version) = parse_json(&json_root)?;
    let out_path = path.with_extension("fbx");
    std::fs::write(&out_path, write_fbx(&root, version)).map_err(|e| e.to_string())?;
    Ok(version)
}

pub const USAGE: &str = "json2fbx [FILES]... -- write a binary FBX file for each JSON argument";

/// CLI entry: `--help` prints usage; each file is converted, failures are
/// reported per file and do not stop the rest.
pub fn main(args: &[String]) -> Vec<Result<i64, String>> {
    if args.iter().any(|a| a == "--help") {
        println!("{USAGE}");
        return Vec::new();
    }
    args.iter()
        .map(|arg| {
            let result = json2fbx(std::path::Path::new(arg));
            if let Err(e) = &result {
                eprintln!("Failed to convert {arg:?}, error: {e}");
            }
            result
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn convert_tree_and_version() {
        let json = parse_json_text(
            r#"[["FBXHeaderExtension", [], "", [["FBXVersion", [7400], "I", []]]],
                ["Model", [123, "Cube::Model"], "LS", []]]"#,
        )
        .unwrap();
        let (root, ver) = parse_json(&json).unwrap();
        assert_eq!(ver, 7400);
        let bytes = write_fbx(&root, ver);
        assert!(bytes.starts_with(HEAD_MAGIC));
        // String separator :: became \x00\x01.
        assert!(bytes.windows(4).any(|w| w == b"Cube"));
        assert!(bytes.windows(2).any(|w| w == [0u8, 1]));
    }
    #[test]
    fn escaped_bytes() {
        assert_eq!(decode_escaped_bytes(r"\x00\x01abc"), vec![0, 1, b'a', b'b', b'c']);
    }
}
