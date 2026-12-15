//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Import an image sequence as a texture/image node.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/add_image_sequence.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 153;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator/file-browser/image loading omitted (operator descriptor, poll, sequence detection and frame math modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_add_sequence";
pub const BL_LABEL: &str = "Import Image Sequence";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
pub const POLL_TREE_TYPES: &[&str] = &["ShaderNodeTree", "CompositorNodeTree"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Property {
    pub name: &'static str,
    pub kind: &'static str,
    pub subtype: Option<&'static str>,
    pub label: Option<&'static str>,
    pub description: Option<&'static str>,
    pub default_bool: bool,
    pub default_int: i64,
    pub options: &'static [&'static str],
}
pub const PROPERTIES: &[Property] = &[
    Property { name: "directory", kind: "StringProperty",
        subtype: Some("DIR_PATH"), label: None, description: None,
        default_bool: false, default_int: 0, options: &[] },
    Property { name: "filename", kind: "StringProperty",
        subtype: Some("FILE_NAME"), label: None, description: None,
        default_bool: false, default_int: 0, options: &[] },
    Property { name: "files", kind: "CollectionProperty",
        subtype: None, label: None, description: None,
        default_bool: false, default_int: 0, options: &["HIDDEN", "SKIP_SAVE"] },
    Property { name: "relative_path", kind: "BoolProperty",
        subtype: None, label: Some("Relative Path"),
        description: Some("Set the file path relative to the blend file, when possible"),
        default_bool: true, default_int: 0, options: &[] },
    Property { name: "frame_start", kind: "IntProperty",
        subtype: None, label: Some("Start Frame"),
        description: Some("Global starting frame of the movie/sequence, assuming first picture has a #1"),
        default_bool: false, default_int: 1, options: &[] },
];
/// Draw layout: left-aligned relative_path then frame_start.
pub const DRAW_PROPERTIES: &[&str] = &["relative_path", "frame_start"];

pub fn poll(nw_check: bool, tree_type: &str) -> bool {
    nw_check && POLL_TREE_TYPES.contains(&tree_type)
}

pub fn node_type_for_tree(tree_type: &str) -> Result<&'static str, &'static str> {
    match tree_type {
        "SHADER" => Ok("ShaderNodeTexImage"),
        "COMPOSITING" => Ok("CompositorNodeImage"),
        _ => Err("Unsupported node tree type"),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceInfo {
    pub without_ext: String,
    pub extension: String,
    pub digit_count: usize,
    pub without_num: String,
    /// Glob pattern matching the sequence in the directory.
    pub glob_pattern: String,
    /// Name with frame digits replaced by hashes.
    pub name_with_hashes: String,
}

/// Analyse a filename as an image sequence: the stem must end in a
/// digit; the trailing digit run defines the frame-number width.
pub fn analyse_sequence(filename: &str) -> Result<SequenceInfo, String> {
    let (without_ext, extension) = match filename.rfind('.') {
        Some(i) => (&filename[..i], &filename[i + 1..]),
        None => (filename, ""),
    };
    if !without_ext.chars().last().map(|c| c.is_ascii_digit()).unwrap_or(false) {
        return Err(format!("{filename} does not seem to be part of a sequence"));
    }
    let digit_count = without_ext.chars().rev()
        .take_while(|c| c.is_ascii_digit()).count();
    let without_num = &without_ext[..without_ext.len() - digit_count];
    Ok(SequenceInfo {
        without_ext: without_ext.to_string(),
        extension: extension.to_string(),
        digit_count,
        without_num: without_num.to_string(),
        glob_pattern: format!("{}{}.{}",
                              without_num, "[0-9]".repeat(digit_count), extension),
        name_with_hashes: format!("{}{}.{}",
                                  without_num, "#".repeat(digit_count), extension),
    })
}

/// Frame offset from the first file in the sorted sequence: its frame
/// number minus one.
pub fn frame_offset(first_file_stem: &str, without_num: &str) -> Option<i64> {
    let digits = first_file_stem.strip_prefix(without_num)?;
    digits.parse::<i64>().ok().map(|n| n - 1)
}

/// Which filename to use: the active file if chosen and existing,
/// else the first selected file.
pub fn choose_filename(filename: &str, first_selected: &str,
                       active_exists: bool) -> Result<String, &'static str> {
    if first_selected.is_empty() && filename.is_empty() {
        return Err("No file chosen");
    }
    if !first_selected.is_empty() && (filename.is_empty() || !active_exists) {
        return Ok(first_selected.to_string());
    }
    Ok(filename.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sequence_analysis() {
        let info = analyse_sequence("render_0042.png").unwrap();
        assert_eq!(info.digit_count, 4);
        assert_eq!(info.without_num, "render_");
        assert_eq!(info.glob_pattern, "render_[0-9][0-9][0-9][0-9].png");
        assert_eq!(info.name_with_hashes, "render_####.png");
        assert!(analyse_sequence("render.png").is_err());
    }
    #[test]
    fn frame_math() {
        assert_eq!(frame_offset("render_0042", "render_"), Some(41));
        assert_eq!(choose_filename("", "", false), Err("No file chosen"));
        assert_eq!(choose_filename("a.png", "b.png", false).unwrap(), "b.png");
    }
}
