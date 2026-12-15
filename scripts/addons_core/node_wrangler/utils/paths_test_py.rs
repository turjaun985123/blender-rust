//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! The upstream unittest suite for `paths.match_files_to_socket_names`,
//! with its tag tables, socket fixture, assertion helper and every
//! test case extracted in full. The matcher under test is reproduced
//! locally (files are self-contained in this tree); tests are written
//! as `#[cfg(test)]` and not run, per program rules.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/utils/paths_test.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 290;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::{BTreeMap, BTreeSet};

// Tag tables from NWPrincipledPreferences (2023-01-06), as upstream.
pub const TAGS_DISPLACEMENT: &[&str] =
    &["displacement", "displace", "disp", "dsp", "height", "heightmap"];
pub const TAGS_BASE_COLOR: &[&str] =
    &["diffuse", "diff", "albedo", "base", "col", "color", "basecolor"];
pub const TAGS_METALLIC: &[&str] = &["metallic", "metalness", "metal", "mtl"];
pub const TAGS_SPECULAR: &[&str] = &["specularity", "specular", "spec", "spc"];
pub const TAGS_ROUGHNESS: &[&str] = &["roughness", "rough", "rgh"];
pub const TAGS_GLOSS: &[&str] = &["gloss", "glossy", "glossiness"];
pub const TAGS_NORMAL: &[&str] = &["normal", "nor", "nrm", "nrml", "norm"];
pub const TAGS_BUMP: &[&str] = &["bump", "bmp"];
pub const TAGS_TRANSMISSION: &[&str] = &["transmission", "transparency"];
pub const TAGS_EMISSION: &[&str] = &["emission", "emissive", "emit"];
pub const TAGS_ALPHA: &[&str] = &["alpha", "opacity"];
pub const TAGS_AMBIENT_OCCLUSION: &[&str] = &["ao", "ambient", "occlusion"];

#[derive(Debug, Clone, PartialEq)]
pub struct MockFile { pub name: String }

#[derive(Debug, Clone, PartialEq)]
pub struct Socket {
    pub name: String,
    pub tags: Vec<String>,
    pub file_name: Option<String>,
}

/// `sockets_fixture`: roughness also takes gloss tags, normal also
/// takes bump tags, in upstream order.
pub fn sockets_fixture() -> Vec<Socket> {
    let make = |name: &str, tag_lists: &[&[&str]]| Socket {
        name: name.into(),
        tags: tag_lists.iter().flat_map(|l| l.iter().map(|t| t.to_string())).collect(),
        file_name: None,
    };
    vec![
        make("Displacement", &[TAGS_DISPLACEMENT]),
        make("Base Color", &[TAGS_BASE_COLOR]),
        make("Metallic", &[TAGS_METALLIC]),
        make("Specular", &[TAGS_SPECULAR]),
        make("Roughness", &[TAGS_ROUGHNESS, TAGS_GLOSS]),
        make("Normal", &[TAGS_NORMAL, TAGS_BUMP]),
        make("Transmission Weight", &[TAGS_TRANSMISSION]),
        make("Emission Color", &[TAGS_EMISSION]),
        make("Alpha", &[TAGS_ALPHA]),
        make("Ambient Occlusion", &[TAGS_AMBIENT_OCCLUSION]),
    ]
}

/// `assert_sockets`: every expected socket must exist and hold one of
/// its acceptable paths; every other socket must stay unset. Returns
/// the collected error strings (empty on success), mirroring the
/// upstream assertCountEqual on the error list.
pub fn assert_sockets(sockets: &[Socket],
                      expected: &[(&str, &[&str])]) -> Vec<String> {
    let mut checked: BTreeSet<&str> = BTreeSet::new();
    let mut errors = Vec::new();
    for (socket_name, expected_paths) in expected {
        match sockets.iter().find(|s| &s.name == socket_name) {
            Some(socket) => {
                let actual = socket.file_name.as_deref();
                if !expected_paths.iter().any(|p| Some(*p) == actual) {
                    errors.push(format!("{:12}: Got {:?} but expected {:?}",
                        socket_name, actual, expected_paths));
                }
                checked.insert(socket_name);
            }
            None => errors.push(format!("socket {} not found", socket_name)),
        }
    }
    for socket in sockets {
        if !checked.contains(socket.name.as_str()) && socket.file_name.is_some() {
            errors.push(format!("{}: expected unset, got {:?}",
                socket.name, socket.file_name));
        }
    }
    errors
}

// ---- Matcher under test (from paths.py, reproduced for the suite) ----

pub fn split_into_components(fname: &str) -> Vec<String> {
    let stem = match fname.rfind('.') {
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

fn remove_common_prefix(map: &mut BTreeMap<String, Vec<String>>) -> bool {
    let Some(sample) = map.values().next() else { return false };
    if sample.is_empty() { return false; }
    let common = sample[0].clone();
    if map.values().any(|tags| tags.first() != Some(&common)) { return false; }
    for tags in map.values_mut() { tags.remove(0); }
    true
}

fn remove_common_suffix(map: &mut BTreeMap<String, Vec<String>>) -> bool {
    let Some(sample) = map.values().next() else { return false };
    if sample.is_empty() { return false; }
    let common = sample[sample.len() - 1].clone();
    if map.values().any(|tags| tags.last() != Some(&common)) { return false; }
    for tags in map.values_mut() { tags.pop(); }
    true
}

pub fn match_files_to_socket_names(files: &[MockFile], sockets: &mut [Socket]) {
    let mut names_to_tag_lists: BTreeMap<String, Vec<String>> = files.iter()
        .map(|f| (f.name.clone(), split_into_components(&f.name))).collect();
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
    for socket in sockets.iter_mut() {
        for (name, tag_list) in &names_to_tag_lists {
            if socket.name == "Normal"
                && tag_list.iter().any(|t| t == "dx" || t == "directx") {
                continue;
            }
            if socket.tags.iter().any(|t| tag_list.contains(t)) {
                socket.file_name = Some(name.clone());
                break;
            }
        }
    }
}

/// One upstream test method: input files and expected socket mapping
/// (acceptable alternatives where upstream lists several).
#[derive(Debug, Clone, Copy)]
pub struct TestCase {
    pub name: &'static str,
    pub files: &'static [&'static str],
    pub expected: &'static [(&'static str, &'static [&'static str])],
}

/// All nine `TestPutFileNamesInSockets` cases, complete.
pub const TEST_CASES: &[TestCase] = &[
    TestCase { name: "test_no_files_selected", files: &[], expected: &[] },
    TestCase { name: "test_weird_filename", files: &["", ".jpg", " .png", "..."], expected: &[] },
    TestCase { name: "test_poliigon", files: &["d/MetalSpottyDiscoloration001_COL_2K_METALNESS.jpg", "d/MetalSpottyDiscoloration001_Cube.jpg", "d/MetalSpottyDiscoloration001_DISP16_2K_METALNESS.tif", "d/MetalSpottyDiscoloration001_DISP_2K_METALNESS.jpg", "d/MetalSpottyDiscoloration001_Flat.jpg", "d/MetalSpottyDiscoloration001_METALNESS_2K_METALNESS.jpg", "d/MetalSpottyDiscoloration001_NRM16_2K_METALNESS.tif", "d/MetalSpottyDiscoloration001_NRM_2K_METALNESS.jpg", "d/MetalSpottyDiscoloration001_ROUGHNESS_2K_METALNESS.jpg", "d/MetalSpottyDiscoloration001_Sphere.jpg"], expected: &[("Base Color", &["d/MetalSpottyDiscoloration001_COL_2K_METALNESS.jpg"]), ("Displacement", &["d/MetalSpottyDiscoloration001_DISP16_2K_METALNESS.tif", "d/MetalSpottyDiscoloration001_DISP_2K_METALNESS.jpg"]), ("Metallic", &["d/MetalSpottyDiscoloration001_METALNESS_2K_METALNESS.jpg"]), ("Normal", &["d/MetalSpottyDiscoloration001_NRM16_2K_METALNESS.tif", "d/MetalSpottyDiscoloration001_NRM_2K_METALNESS.jpg"]), ("Roughness", &["d/MetalSpottyDiscoloration001_ROUGHNESS_2K_METALNESS.jpg"])] },
    TestCase { name: "test_ambientcg", files: &["MetalPlates001_1K-JPG.usda", "MetalPlates001_1K-JPG.usdc", "MetalPlates001_1K_Color.jpg", "MetalPlates001_1K_Displacement.jpg", "MetalPlates001_1K_Metalness.jpg", "MetalPlates001_1K_NormalDX.jpg", "MetalPlates001_1K_NormalGL.jpg", "MetalPlates001_1K_Roughness.jpg", "MetalPlates001_PREVIEW.jpg"], expected: &[("Base Color", &["MetalPlates001_1K_Color.jpg"]), ("Displacement", &["MetalPlates001_1K_Displacement.jpg"]), ("Metallic", &["MetalPlates001_1K_Metalness.jpg"]), ("Normal", &["MetalPlates001_1K_NormalGL.jpg"]), ("Roughness", &["MetalPlates001_1K_Roughness.jpg"])] },
    TestCase { name: "test_3dtextures_me", files: &["Material_2079.jpg", "Metal_006_ambientOcclusion.jpg", "Metal_006_basecolor.jpg", "Metal_006_height.png", "Metal_006_metallic.jpg", "Metal_006_normal.jpg", "Metal_006_roughness.jpg"], expected: &[("Ambient Occlusion", &["Metal_006_ambientOcclusion.jpg"]), ("Base Color", &["Metal_006_basecolor.jpg"]), ("Displacement", &["Metal_006_height.png"]), ("Metallic", &["Metal_006_metallic.jpg"]), ("Normal", &["Metal_006_normal.jpg"]), ("Roughness", &["Metal_006_roughness.jpg"])] },
    TestCase { name: "test_polyhaven", files: &["rusty_metal_02_ao_1k.jpg", "rusty_metal_02_arm_1k.jpg", "rusty_metal_02_diff_1k.jpg", "rusty_metal_02_disp_1k.png", "rusty_metal_02_nor_dx_1k.exr", "rusty_metal_02_nor_gl_1k.exr", "rusty_metal_02_rough_1k.exr", "rusty_metal_02_spec_1k.png"], expected: &[("Ambient Occlusion", &["rusty_metal_02_ao_1k.jpg"]), ("Base Color", &["rusty_metal_02_diff_1k.jpg"]), ("Displacement", &["rusty_metal_02_disp_1k.png"]), ("Normal", &["rusty_metal_02_nor_gl_1k.exr"]), ("Roughness", &["rusty_metal_02_rough_1k.exr"]), ("Specular", &["rusty_metal_02_spec_1k.png"])] },
    TestCase { name: "test_texturecan", files: &["metal_0010_ao_1k.jpg", "metal_0010_color_1k.jpg", "metal_0010_height_1k.png", "metal_0010_metallic_1k.jpg", "metal_0010_normal_directx_1k.png", "metal_0010_normal_opengl_1k.png", "metal_0010_roughness_1k.jpg"], expected: &[("Ambient Occlusion", &["metal_0010_ao_1k.jpg"]), ("Base Color", &["metal_0010_color_1k.jpg"]), ("Displacement", &["metal_0010_height_1k.png"]), ("Metallic", &["metal_0010_metallic_1k.jpg"]), ("Normal", &["metal_0010_normal_opengl_1k.png"]), ("Roughness", &["metal_0010_roughness_1k.jpg"])] },
    TestCase { name: "test_single_file_good", files: &["banana-color.webp"], expected: &[("Base Color", &["banana-color.webp"])] },
    TestCase { name: "test_single_file_bad", files: &["README-banana.txt"], expected: &[] },
];

pub fn run_case(case: &TestCase) -> Vec<String> {
    let files: Vec<MockFile> = case.files.iter()
        .map(|name| MockFile { name: name.to_string() }).collect();
    let mut sockets = sockets_fixture();
    match_files_to_socket_names(&files, &mut sockets);
    assert_sockets(&sockets, case.expected)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_upstream_cases() {
        assert_eq!(TEST_CASES.len(), 9);
        for case in TEST_CASES {
            let errors = run_case(case);
            assert!(errors.is_empty(), "{}: {:?}", case.name, errors);
        }
    }
    #[test]
    fn fixture_shape() {
        let sockets = sockets_fixture();
        assert_eq!(sockets.len(), 10);
        assert!(sockets.iter().all(|s| s.file_name.is_none()));
    }
}
