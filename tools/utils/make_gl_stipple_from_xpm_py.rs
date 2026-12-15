//! Rust conversion of upstream Blender tool `tools/utils/make_gl_stipple_from_xpm.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils/make_gl_stipple_from_xpm.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 82;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Convert a 32x32 monochrome XPM (GIMP-written) to a GL stipple
/// definition. Returns the C text, or a skip message.
pub fn convert_xpm(name: &str, data: &str) -> Result<String, String> {
    let after = data.split_once('{').map(|(_, rest)| rest).unwrap_or("");
    let inner = after.rsplit_once('}').map(|(head, _)| head).unwrap_or(after);
    let flat = inner.replace('\n', "");
    let parts: Vec<&str> = flat.split(',').collect();
    if parts.len() < 3 { return Err(format!("Skipping {name:?}, malformed XPM")); }
    let header: Vec<i64> = parts[0].trim_matches('"').split_whitespace()
        .filter_map(|n| n.parse().ok()).collect();
    if header.len() < 3 || header[0] != 32 || header[1] != 32 || header[2] != 2 {
        return Err(format!("Skipping {name:?}, expected 32x32, monochrome, got {}", parts[0]));
    }
    // Second colour's character is at index 1 of its quoted entry.
    let col_2 = parts[2].chars().nth(1).unwrap_or('\0');
    let mut bits = String::new();
    for entry in &parts[3..] {
        let row = entry.trim().trim_matches('"');
        for c in row.chars() { bits.push(if c == col_2 { '1' } else { '0' }); }
    }
    if bits.len() != 1024 {
        return Err(format!("Skipping {name:?}, expected 1024 bits, got {}", bits.len()));
    }
    let var = name.rsplit('/').next().unwrap_or(name)
        .rsplit_once('.').map(|(stem, _)| stem).unwrap_or(name);
    let mut out = format!("GLubyte stipple_{var}[128] {{\n\t");
    for i in 0..128 {
        let byte = u8::from_str_radix(&bits[i * 8..i * 8 + 8], 2).unwrap_or(0);
        out.push_str(&format!("0x{byte:02x}"));
        if i != 127 { out.push_str(", "); }
        if (i + 1) % 8 == 0 { out.push_str("\n\t"); }
    }
    out.push_str("};\n");
    Ok(out)
}

pub fn xpm_files(args: &[String]) -> Vec<String> {
    args.iter().filter(|f| f.to_lowercase().ends_with(".xpm")).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn converts() {
        let mut xpm = String::from("static char *x[] = {\n\"32 32 2 1\",\n\". c #000000\",\n\"X c #ffffff\",\n");
        for _ in 0..32 { xpm.push_str(&format!("\"{}\",\n", "X".repeat(32))); }
        xpm.push_str("};\n");
        let out = convert_xpm("dots.xpm", &xpm).unwrap();
        assert!(out.starts_with("GLubyte stipple_dots[128]"));
        assert!(out.contains("0xff"));
    }
    #[test] fn skips_wrong_size() {
        assert!(convert_xpm("a.xpm", "{\"16 16 2 1\", \". c #0\", \"X c #1\"}").is_err());
    }
}
