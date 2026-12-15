//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Pure filename classification logic; no bpy involved upstream.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/utils/paths.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 169;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::{BTreeMap, BTreeSet};

/// Split a filename into lowercase components: strip the extension,
/// remove digits, split CamelCase, replace common separators with
/// spaces, split and lowercase. Empty components are kept, matching
/// upstream `str.split(" ")` behaviour.
pub fn split_into_components(fname: &str) -> Vec<String> {
    let stem = match fname.rfind('.') {
        // os.path.splitext: a leading dot does not start an extension.
        Some(i) if i > 0 => &fname[..i],
        _ => fname,
    };
    let no_digits: String = stem.chars().filter(|c| !c.is_ascii_digit()).collect();
    let mut spaced = String::new();
    let chars: Vec<char> = no_digits.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        if i > 0 && chars[i - 1].is_ascii_lowercase() && c.is_ascii_uppercase() {
            spaced.push(' ');
        }
        spaced.push(*c);
    }
    for sep in ["_", ".", "-", "__", "--", "#"] {
        spaced = spaced.replace(sep, " ");
    }
    spaced.split(' ').map(|c| c.to_lowercase()).collect()
}

/// Remove a common first tag from every list; true when removed.
/// Empty mapping or empty sample list returns false. (Upstream would
/// raise on a later empty list; here that also returns false.)
pub fn remove_common_prefix(names_to_tag_lists: &mut BTreeMap<String, Vec<String>>) -> bool {
    let Some(sample) = names_to_tag_lists.values().next() else { return false };
    if sample.is_empty() { return false; }
    let common = sample[0].clone();
    if names_to_tag_lists.values().any(|tags| tags.first() != Some(&common)) {
        return false;
    }
    for tags in names_to_tag_lists.values_mut() { tags.remove(0); }
    true
}

/// Remove a common last tag from every list; true when removed.
pub fn remove_common_suffix(names_to_tag_lists: &mut BTreeMap<String, Vec<String>>) -> bool {
    let Some(sample) = names_to_tag_lists.values().next() else { return false };
    if sample.is_empty() { return false; }
    let common = sample[sample.len() - 1].clone();
    if names_to_tag_lists.values().any(|tags| tags.last() != Some(&common)) {
        return false;
    }
    for tags in names_to_tag_lists.values_mut() { tags.pop(); }
    true
}

/// A socket for classification: name, tags, selected file name.
#[derive(Debug, Clone, PartialEq)]
pub struct Socket {
    pub name: String,
    pub tags: Vec<String>,
    pub file_name: Option<String>,
}

/// Map file names to cleaned tag lists: repeatedly strip common
/// prefixes/suffixes and drop names matching no socket tag, while
/// more than one name remains and something keeps changing.
pub fn files_to_clean_file_names_for_sockets(
    files: &[String], sockets: &[Socket]) -> BTreeMap<String, Vec<String>> {
    let mut names_to_tag_lists: BTreeMap<String, Vec<String>> = files.iter()
        .map(|name| (name.clone(), split_into_components(name))).collect();
    let all_tags: BTreeSet<&str> = sockets.iter()
        .flat_map(|s| s.tags.iter().map(|t| t.as_str())).collect();
    while names_to_tag_lists.len() > 1 {
        let mut changed = false;
        changed |= remove_common_prefix(&mut names_to_tag_lists);
        changed |= remove_common_suffix(&mut names_to_tag_lists);
        let to_remove: Vec<String> = names_to_tag_lists.iter()
            .filter(|(_, tags)| !tags.iter().any(|t| all_tags.contains(t.as_str())))
            .map(|(name, _)| name.clone()).collect();
        for name in to_remove {
            names_to_tag_lists.remove(&name);
            changed = true;
        }
        if !changed { break; }
    }
    names_to_tag_lists
}

/// Match files to sockets by tag intersection, filling each socket's
/// file name with the first matching file. Normal sockets skip
/// DirectX-tagged files (`dx`/`directx`); Blender wants GL normals.
pub fn match_files_to_socket_names(files: &[String], sockets: &mut [Socket]) {
    let names_to_tag_lists = files_to_clean_file_names_for_sockets(files, sockets);
    for socket in sockets.iter_mut() {
        for (name, tag_list) in &names_to_tag_lists {
            if socket.name == "Normal"
                && (tag_list.iter().any(|t| t == "dx")
                    || tag_list.iter().any(|t| t == "directx")) {
                continue;
            }
            if socket.tags.iter().any(|t| tag_list.contains(t)) {
                socket.file_name = Some(name.clone());
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_components() {
        assert_eq!(split_into_components("WallTexture_diff_2k.002.jpg"),
            vec!["wall", "texture", "diff", "k"]);
    }
    #[test]
    fn match_skips_directx_normal() {
        let files = vec!["Metal_1K_NormalDX.jpg".to_string(),
                         "Metal_1K_NormalGL.jpg".to_string(),
                         "Metal_1K_Color.jpg".to_string()];
        let mut sockets = vec![
            Socket { name: "Base Color".into(),
                tags: vec!["color".into()], file_name: None },
            Socket { name: "Normal".into(),
                tags: vec!["normal".into()], file_name: None },
        ];
        match_files_to_socket_names(&files, &mut sockets);
        assert_eq!(sockets[0].file_name.as_deref(), Some("Metal_1K_Color.jpg"));
        assert_eq!(sockets[1].file_name.as_deref(), Some("Metal_1K_NormalGL.jpg"));
    }
}
