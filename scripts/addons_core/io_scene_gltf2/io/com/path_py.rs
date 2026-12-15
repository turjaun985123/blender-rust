//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! URI/path conversion for glTF resources.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/com/path.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 19;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// URI to filesystem path: backslash separators tolerated, percent
/// decoding, lexical normalisation.
pub fn uri_to_path(uri: &str) -> String {
    let uri = uri.replace('\\', "/");
    normalize_path(&percent_decode(&uri))
}

/// Filesystem path to URI: normalise, forward slashes, percent-encode
/// (urllib.parse.quote with its default safe set: alphanumerics,
/// `_.-~` and `/`).
pub fn path_to_uri(path: &str) -> String {
    let normalized = normalize_path(&path.replace('\\', "/"));
    percent_encode(&normalized)
}

pub fn normalize_path(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|p| *p != "..") { parts.pop(); }
                else if !absolute { parts.push(".."); }
            }
            s => parts.push(s),
        }
    }
    let body = parts.join("/");
    if absolute { format!("/{body}") }
    else if body.is_empty() { ".".to_string() }
    else { body }
}

pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push(h * 16 + l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9'
            | b'_' | b'.' | b'-' | b'~' | b'/' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uri_round_trip() {
        assert_eq!(uri_to_path("textures/my%20wood.png"), "textures/my wood.png");
        assert_eq!(uri_to_path(r"textures\wood.png"), "textures/wood.png");
        assert_eq!(path_to_uri("textures/my wood.png"), "textures/my%20wood.png");
        assert_eq!(uri_to_path("./a/../b.png"), "b.png");
    }
}
