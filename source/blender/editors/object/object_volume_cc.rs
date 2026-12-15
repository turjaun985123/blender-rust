//! Rust mirror of `source/blender/editors/object/object_volume.cc`:
//! add/import volume operator definitions and import planning logic
//! (sequence detection, naming) over stand-in types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_volume.cc";
pub const ORIGINAL_LINES: u32 = 184;
pub const STATUS: &str =
    "written-partial: OpenVDB grid loading, file-selector UI and DNA volume/object creation replaced by stand-ins";

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flags: &'static [&'static str],
    pub props: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Add Volume", idname: "OBJECT_OT_volume_add",
        description: "Add a volume object to the scene", poll: "ED_operator_objectmode",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &[] },
    OperatorDef { name: "Import OpenVDB Volume", idname: "OBJECT_OT_volume_import",
        description: "Import OpenVDB volume file", poll: "ED_operator_objectmode",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
        props: &["filepath", "directory", "files", "relative_path", "use_sequence_detection"] },
];
pub const FILESEL_FILE_TYPES: &[&str] = &["FILE_TYPE_FOLDER", "FILE_TYPE_VOLUME"];
pub const FILESEL_FLAGS: &[&str] = &[
    "WM_FILESEL_FILEPATH", "WM_FILESEL_DIRECTORY", "WM_FILESEL_FILES", "WM_FILESEL_RELPATH",
];
pub const USE_SEQUENCE_DETECTION_DEFAULT: bool = true;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VolumeData {
    pub name: String,
    pub filepath: String,
    pub is_sequence: bool,
    pub frame_start: i32,
    pub frame_end: i32,
    pub grids: Vec<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct VolumeObject {
    pub name: String,
    pub location: [f32; 3],
    pub volume: VolumeData,
}

pub fn unique_name(base: &str, existing: &[String]) -> String {
    if !existing.iter().any(|n| n == base) {
        return base.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{base}.{i:03}");
        if !existing.iter().any(|n| n == &candidate) {
            return candidate;
        }
    }
    format!("{base}.999")
}

/// `object_volume_add_exec`: empty volume object at the cursor.
pub fn volume_add(cursor: [f32; 3], existing_names: &[String]) -> VolumeObject {
    let name = unique_name("Volume", existing_names);
    VolumeObject {
        name: name.clone(),
        location: cursor,
        volume: VolumeData { name, ..Default::default() },
    }
}

fn file_part(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Split `name_####.vdb` / `name_0001.vdb` into (stem, frame, digits, ext).
pub fn split_frame_number(filename: &str) -> Option<(String, Option<i32>, usize, String)> {
    let (stem, ext) = match filename.rfind('.') {
        Some(i) => (&filename[..i], &filename[i..]),
        None => (filename, ""),
    };
    let bytes = stem.as_bytes();
    let mut start = stem.len();
    while start > 0 && bytes[start - 1] == b'#' {
        start -= 1;
    }
    if start < stem.len() {
        return Some((stem[..start].to_string(), None, stem.len() - start, ext.to_string()));
    }
    start = stem.len();
    while start > 0 && bytes[start - 1].is_ascii_digit() {
        start -= 1;
    }
    if start == stem.len() || start == 0 {
        return None;
    }
    let frame: i32 = stem[start..].parse().ok()?;
    Some((stem[..start].to_string(), Some(frame), stem.len() - start, ext.to_string()))
}

pub fn sequence_pattern(filepath: &str) -> Option<String> {
    let dir_end = filepath.len() - file_part(filepath).len();
    let (stem, _, digits, ext) = split_frame_number(file_part(filepath))?;
    Some(format!("{}{}{}{}", &filepath[..dir_end], stem, "#".repeat(digits), ext))
}

/// Frame range among sibling names matching `filepath`'s pattern.
pub fn detect_sequence(filepath: &str, siblings: &[String]) -> Option<(i32, i32)> {
    let (stem, _, digits, ext) = split_frame_number(file_part(filepath))?;
    let mut frames: Vec<i32> = siblings
        .iter()
        .filter_map(|s| split_frame_number(file_part(s)))
        .filter(|(st, f, d, e)| *st == stem && f.is_some() && *d == digits && *e == ext)
        .filter_map(|(_, f, _, _)| f)
        .collect();
    frames.sort_unstable();
    frames.dedup();
    match (frames.first(), frames.last()) {
        (Some(&a), Some(&b)) if frames.len() > 1 => Some((a, b)),
        _ => None,
    }
}

/// `volume_import_exec` planning: one object per selected file.
pub fn volume_import(
    filepaths: &[String],
    use_sequence_detection: bool,
    siblings: &[String],
    cursor: [f32; 3],
    existing_names: &[String],
) -> Vec<VolumeObject> {
    let mut taken: Vec<String> = existing_names.to_vec();
    let mut out = Vec::new();
    for path in filepaths {
        let filename = file_part(path);
        let stem = split_frame_number(filename)
            .map(|(s, _, _, _)| s.trim_end_matches(['_', '-', '.']).to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| filename.trim_end_matches(".vdb").to_string());
        let name = unique_name(&stem, &taken);
        taken.push(name.clone());
        let seq = if use_sequence_detection { detect_sequence(path, siblings) } else { None };
        out.push(VolumeObject {
            name: name.clone(),
            location: cursor,
            volume: VolumeData {
                name,
                filepath: if seq.is_some() {
                    sequence_pattern(path).unwrap_or_else(|| path.clone())
                } else {
                    path.clone()
                },
                is_sequence: seq.is_some(),
                frame_start: seq.map_or(0, |(a, _)| a),
                frame_end: seq.map_or(0, |(_, b)| b),
                grids: Vec::new(),
            },
        });
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportInvoke {
    Execute,
    OpenFileSelector { initial_filepath: String },
}
/// Invoke opens the selector (starting in the texture dir) unless a
/// filepath property is already set.
pub fn volume_import_invoke(filepath_set: bool, texture_dir: &str) -> ImportInvoke {
    if filepath_set {
        ImportInvoke::Execute
    } else {
        ImportInvoke::OpenFileSelector { initial_filepath: texture_dir.to_string() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_splitting_and_pattern() {
        assert_eq!(split_frame_number("smoke_0042.vdb"),
            Some(("smoke_".into(), Some(42), 4, ".vdb".into())));
        assert_eq!(sequence_pattern("/tmp/smoke_0042.vdb").unwrap(), "/tmp/smoke_####.vdb");
        assert_eq!(split_frame_number("cloud.vdb"), None);
    }
    #[test]
    fn import_detects_sequence() {
        let siblings: Vec<String> = (1..=3).map(|i| format!("smoke_{i:04}.vdb")).collect();
        let objs = volume_import(&["/v/smoke_0001.vdb".into()], true, &siblings, [0.0; 3], &[]);
        assert!(objs[0].volume.is_sequence);
        assert_eq!((objs[0].volume.frame_start, objs[0].volume.frame_end), (1, 3));
        assert_eq!(objs[0].name, "smoke");
    }
    #[test]
    fn add_uses_unique_name() {
        let ob = volume_add([1.0, 2.0, 3.0], &["Volume".into()]);
        assert_eq!(ob.name, "Volume.001");
        assert_eq!(ob.location, [1.0, 2.0, 3.0]);
    }
}
