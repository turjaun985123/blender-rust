//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Encoded image container with adjusted (unique, URI-safe) naming.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/exp/image_data.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 77;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::HashSet;
use std::hash::{Hash, Hasher};

/// Characters stripped from adjusted names.
pub const STRIPPED_CHARS: &str = "!#$&'()*+,/:;<>?@[\\]^`{|}~";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageData {
    data: Vec<u8>,
    mime_type: String,
    name: String,
    adjusted_name: Option<String>,
    uri: Option<String>,
}
impl ImageData {
    pub fn new(data: Vec<u8>, mime_type: &str, name: &str) -> Self {
        Self { data, mime_type: mime_type.to_string(), name: name.to_string(),
               adjusted_name: None, uri: None }
    }
    pub fn data(&self) -> &[u8] { &self.data }
    pub fn name(&self) -> &str { &self.name }
    pub fn byte_length(&self) -> usize { self.data.len() }
    pub fn uri(&self) -> Option<&str> { self.uri.as_deref() }
    pub fn set_uri(&mut self, uri: Option<String>) { self.uri = uri; }
    pub fn file_extension(&self) -> &'static str {
        match self.mime_type.as_str() {
            "image/jpeg" => ".jpg",
            "image/webp" => ".webp",
            "image/ktx2" => ".ktx2",
            _ => ".png",
        }
    }
    /// Dots become underscores, URI-hostile characters are removed.
    pub fn adjusted_name(&self) -> String {
        self.name.chars()
            .map(|c| if c == '.' { '_' } else { c })
            .filter(|c| !STRIPPED_CHARS.contains(*c))
            .collect()
    }
    /// Make the name unique against `names` by appending/replacing a
    /// trailing -<number> suffix, then add the file extension.
    /// Note: operates on the raw name, as in the original.
    pub fn set_adjusted_name(&mut self, names: &HashSet<String>) -> String {
        let mut name = self.name.clone();
        let mut count = 1u32;
        while names.contains(&format!("{}{}", name, self.file_extension())) {
            if let Some(stripped) = strip_numeric_suffix(&name) {
                name = format!("{stripped}-{count}");
            } else {
                name = format!("{name}-{count}");
            }
            count += 1;
        }
        let adjusted = format!("{}{}", name, self.file_extension());
        self.adjusted_name = Some(adjusted.clone());
        adjusted
    }
    pub fn get_adjusted_name(&self) -> Option<&str> {
        self.adjusted_name.as_deref()
    }
}
// Equality and hashing are by data only.
impl Hash for ImageData {
    fn hash<H: Hasher>(&self, state: &mut H) { self.data.hash(state); }
}

fn strip_numeric_suffix(name: &str) -> Option<&str> {
    let dash = name.rfind('-')?;
    let suffix = &name[dash + 1..];
    if !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()) {
        Some(&name[..dash])
    } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extensions_and_adjusting() {
        let img = ImageData::new(vec![1], "image/jpeg", "my.tex (1)");
        assert_eq!(img.file_extension(), ".jpg");
        assert_eq!(img.adjusted_name(), "my_tex 1");
        let ktx = ImageData::new(vec![], "image/ktx2", "a");
        assert_eq!(ktx.file_extension(), ".ktx2");
    }
    #[test]
    fn unique_naming() {
        let names: HashSet<String> =
            ["wood.png".into(), "wood-1.png".into()].into_iter().collect();
        let mut img = ImageData::new(vec![], "image/png", "wood");
        assert_eq!(img.set_adjusted_name(&names), "wood-2.png");
        let names: HashSet<String> = ["wood-3.png".into()].into_iter().collect();
        let mut img = ImageData::new(vec![], "image/png", "wood-3");
        assert_eq!(img.set_adjusted_name(&names), "wood-1.png");
    }
}
