//! Listing generator: custom properties, hashing URL, filename versions.
//! Rust conversion of upstream Blender `tests/python/assets/remote_library/listing_generator_test.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/python/assets/remote_library/listing_generator_test.py";
pub const ORIGINAL_LINES: u32 = 452;
pub const STATUS: &str = "written-partial: bpy asset data and listing generator modules are stand-ins; property, hashing and version grouping modeled";


use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomPropertyType { String, Int, Float, Bool, Array, Group }
#[derive(Clone, Debug, PartialEq)]
pub enum PropValue {
    String(String), Int(i64), Float(f64), Bool(bool),
    Array(Vec<PropValue>), Group(Vec<CustomProperty>),
}
#[derive(Clone, Debug, PartialEq)]
pub struct CustomProperty {
    pub name: String, pub prop_type: CustomPropertyType,
    pub value: PropValue, pub itemtype: Option<CustomPropertyType>,
}
impl CustomProperty {
    pub fn new(name: &str, value: PropValue) -> Self {
        let (prop_type, itemtype) = match &value {
            PropValue::String(_) => (CustomPropertyType::String, None),
            PropValue::Int(_) => (CustomPropertyType::Int, None),
            PropValue::Float(_) => (CustomPropertyType::Float, None),
            PropValue::Bool(_) => (CustomPropertyType::Bool, None),
            PropValue::Group(_) => (CustomPropertyType::Group, None),
            PropValue::Array(items) => (CustomPropertyType::Array, items.first().map(|i| match i {
                PropValue::String(_) => CustomPropertyType::String,
                PropValue::Float(_) => CustomPropertyType::Float,
                PropValue::Int(_) => CustomPropertyType::Int,
                PropValue::Bool(_) => CustomPropertyType::Bool,
                _ => CustomPropertyType::Group,
            })),
        };
        Self { name: name.into(), prop_type, value, itemtype }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetMetadata { pub properties: Vec<CustomProperty> }
/// Empty property set -> no metadata.
pub fn get_asset_meta(props: Vec<CustomProperty>) -> Option<AssetMetadata> {
    if props.is_empty() { None } else { Some(AssetMetadata { properties: props }) }
}
fn value_json(v: &PropValue) -> String {
    match v {
        PropValue::String(s) => format!("\"{}\"", s.replace('\\',"\\\\").replace('"',"\\\"")),
        PropValue::Int(i) => i.to_string(),
        PropValue::Float(f) => f.to_string(),
        PropValue::Bool(b) => b.to_string(),
        PropValue::Array(items) => format!("[{}]", items.iter().map(value_json).collect::<Vec<_>>().join(",")),
        PropValue::Group(props) => format!("[{}]", props.iter().map(prop_json).collect::<Vec<_>>().join(",")),
    }
}
fn prop_json(p: &CustomProperty) -> String {
    format!("{{\"name\":\"{}\",\"value\":{}}}", p.name, value_json(&p.value))
}
pub fn metadata_to_json(meta: &AssetMetadata) -> String {
    format!("{{\"properties\":[{}]}}", meta.properties.iter().map(prop_json).collect::<Vec<_>>().join(","))
}
/// URL with hash query parameter; `sha1:` prefix stripped, hash percent-encoded.
pub fn hashing_url(url: &str, hash: &str) -> String {
    if hash.is_empty() { return url.to_string(); }
    let hash = hash.strip_prefix("sha1:").unwrap_or(hash);
    let encoded: String = hash.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        _ => format!("%{b:02X}"),
    }).collect();
    let sep = if url.contains('?') { '&' } else { '?' };
    format!("{url}{sep}hash={encoded}")
}
pub type BlenderVersion = Option<(u32, u32)>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileVersionInfo {
    pub path: String, pub blender_version_min: BlenderVersion, pub blender_version_until: BlenderVersion,
}
fn parse_marker(path: &str) -> (String, BlenderVersion) {
    // Split directory / filename / extension, handling both separators.
    let norm = path.replace('\\', "/");
    let (dir, file) = match norm.rfind('/') { Some(i) => (&norm[..i], &norm[i+1..]), None => ("", norm.as_str()) };
    let (stem, ext) = match file.rfind('.') { Some(i) => (&file[..i], &file[i..]), None => (file, "") };
    if let Some(at) = stem.rfind('@') {
        let marker = &stem[at+1..];
        let base = &stem[..at];
        if !base.is_empty() && marker.len() >= 2 && (marker.starts_with('b') || marker.starts_with('B')) {
            if let Some((maj, min)) = marker[1..].split_once('_') {
                if let (Ok(maj), Ok(min)) = (maj.parse::<u32>(), min.parse::<u32>()) {
                    if maj.to_string() == maj.to_string() && !maj.to_string().is_empty() {
                        return (format!("{dir}/{base}{ext}"), Some((maj, min)));
                    }
                }
            }
        }
    }
    (norm, None)
}
/// Group files by base name; each version is valid until the next version.
pub fn filenames_group_by_version_metadata(paths: &[String], case_sensitive: bool) -> Vec<FileVersionInfo> {
    let mut group_order: Vec<String> = Vec::new();
    let mut groups: BTreeMap<String, Vec<(String, BlenderVersion)>> = BTreeMap::new();
    for path in paths {
        let (base, version) = parse_marker(path);
        let key = if case_sensitive { base } else { base.to_lowercase() };
        if !groups.contains_key(&key) { group_order.push(key.clone()); }
        groups.entry(key).or_default().push((path.clone(), version));
    }
    let mut out = Vec::new();
    for key in group_order {
        let mut items = groups.remove(&key).unwrap();
        items.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        // Distinct sorted versions for `until` computation.
        let mut versions: Vec<BlenderVersion> = items.iter().map(|i| i.1).collect();
        versions.sort(); versions.dedup();
        for (path, min) in items {
            let until = versions.iter().copied().find(|v| *v > min && v.is_some()).flatten();
            // A lone markerless/malformed file has no bounds at all.
            let (min, until) = if versions.len() == 1 && min.is_none() { (None, None) } else { (min, until) };
            out.push(FileVersionInfo { path, blender_version_min: min, blender_version_until: until });
        }
    }
    out
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetBlenderVersions { pub min: String, pub until: Option<String> }
pub fn asset_versions_min_until(info: &FileVersionInfo, file_written_version: (u32,u32)) -> AssetBlenderVersions {
    let min = info.blender_version_min.map(|v| v.max(file_written_version)).unwrap_or(file_written_version);
    AssetBlenderVersions {
        min: format!("{}.{}", min.0, min.1),
        until: info.blender_version_until.map(|v| format!("{}.{}", v.0, v.1)),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_empty_metadata() { assert!(get_asset_meta(vec![]).is_none()); }
    #[test]
    fn test_plain_properties() {
        let meta = get_asset_meta(vec![
            CustomProperty::new("dimensions", PropValue::Array(vec![PropValue::Float(2.0);3])),
            CustomProperty::new("barcode", PropValue::String("155366".into())),
            CustomProperty::new("location", PropValue::String("café".into())),
            CustomProperty::new("size", PropValue::Float(32.7)),
            CustomProperty::new("count", PropValue::Int(47)),
            CustomProperty::new("amazing", PropValue::Bool(true)),
        ]).unwrap();
        assert_eq!(meta.properties[0].itemtype, Some(CustomPropertyType::Float));
        assert_eq!(meta.properties[1].prop_type, CustomPropertyType::String);
        assert_eq!(meta.properties[4].value, PropValue::Int(47));
    }
    #[test]
    fn test_group_properties() {
        let inner = CustomProperty::new("inputs", PropValue::Group(vec![
            CustomProperty::new("Socket_0", PropValue::Group(vec![
                CustomProperty::new("name", PropValue::String("Geometry".into())),
                CustomProperty::new("type", PropValue::Int(10)),
            ])),
        ]));
        let meta = get_asset_meta(vec![CustomProperty::new("properties", PropValue::Group(vec![inner]))]).unwrap();
        assert_eq!(meta.properties[0].prop_type, CustomPropertyType::Group);
    }
    #[test]
    fn test_array_properties() {
        let p = CustomProperty::new("agents", PropValue::Array(
            ["007","47","327"].iter().map(|s| PropValue::String(s.to_string())).collect()));
        assert_eq!(p.itemtype, Some(CustomPropertyType::String));
        let bb = CustomProperty::new("boundingbox", PropValue::Array(
            [-3.0,-4.0,-0.1,1.0,2.0,3.0].iter().map(|f| PropValue::Float(*f)).collect()));
        assert_eq!(bb.itemtype, Some(CustomPropertyType::Float));
    }
    #[test]
    fn test_serialize_to_json() {
        let meta = get_asset_meta(vec![CustomProperty::new("count", PropValue::Int(47))]).unwrap();
        let json = metadata_to_json(&meta);
        assert!(json.contains("\"count\"") && json.contains("47"));
    }
    #[test]
    fn test_url_function() {
        let base = "http://localhost:8080/_v1/asset-index.json";
        assert_eq!(hashing_url(base, ""), base);
        assert_eq!(hashing_url(base, "this is a weird häsh"),
                   format!("{base}?hash=this%20is%20a%20weird%20h%C3%A4sh"));
        assert_eq!(hashing_url(base, "sha1:2cafc9d388fb8c2d0b6ca9780d6b75963587916d"),
                   format!("{base}?hash=2cafc9d388fb8c2d0b6ca9780d6b75963587916d"));
        assert_eq!(hashing_url(&format!("{base}?auth=none"), "sha1:abc"),
                   format!("{base}?auth=none&hash=abc"));
    }
    fn check(paths: &[&str], expect: &[(&str, BlenderVersion, BlenderVersion)], case_sensitive: bool) {
        let actual = filenames_group_by_version_metadata(
            &paths.iter().map(|s| s.to_string()).collect::<Vec<_>>(), case_sensitive);
        let expected: Vec<FileVersionInfo> = expect.iter().map(|(p, min, until)| FileVersionInfo{
            path: p.to_string(), blender_version_min: *min, blender_version_until: *until }).collect();
        assert_eq!(actual, expected);
    }
    #[test]
    fn test_filenames_group_by_version_metadata() {
        check(&["/path/to/library/subdir/filéname.blend",
                "/path/to/library/subdir/filéname@B6_0.blend",
                "/path/to/library/subdir/filéname@b5_3.blend"],
              &[("/path/to/library/subdir/filéname.blend", None, Some((5,3))),
                ("/path/to/library/subdir/filéname@b5_3.blend", Some((5,3)), Some((6,0))),
                ("/path/to/library/subdir/filéname@B6_0.blend", Some((6,0)), None)], true);
        check(&["/path/to/malformed.blend", "/path/to/malformed@b553.blend"],
              &[("/path/to/malformed.blend", None, None),
                ("/path/to/malformed@b553.blend", None, None)], true);
        check(&["/path/to/alone.blend"], &[("/path/to/alone.blend", None, None)], true);
        check(&["/path/to/@b5_5.blend"], &[("/path/to/@b5_5.blend", None, None)], true);
        check(&["/path/to/double@b4_5.blend", "/path/to/double@b5_3@b6_0.blend"],
              &[("/path/to/double@b4_5.blend", Some((4,5)), None),
                ("/path/to/double@b5_3@b6_0.blend", Some((6,0)), None)], true);
        check(&["/path/to/only_marked@b5_4.blend", "/path/to/only_marked@b6_0.blend"],
              &[("/path/to/only_marked@b5_4.blend", Some((5,4)), Some((6,0))),
                ("/path/to/only_marked@b6_0.blend", Some((6,0)), None)], true);
    }
    #[test]
    fn test_filenames_group_by_version_metadata_duplicate() {
        check(&["/path/to/asset.blend", "/path/to/asset@b5_3.blend",
                "/path/to/asset@B5_3.blend", "/path/to/asset@b6_0.blend"],
              &[("/path/to/asset.blend", None, Some((5,3))),
                ("/path/to/asset@B5_3.blend", Some((5,3)), Some((6,0))),
                ("/path/to/asset@b5_3.blend", Some((5,3)), Some((6,0))),
                ("/path/to/asset@b6_0.blend", Some((6,0)), None)], true);
    }
    #[test]
    fn test_filenames_group_by_version_metadata__posix() {
        check(&["/path/to/case/sensitive.blend", "/path/to/CASE/sensitive@b5_3.blend",
                "/path/to/case/SENSITIVE@B6_0.blend"],
              &[("/path/to/case/sensitive.blend", None, None),
                ("/path/to/CASE/sensitive@b5_3.blend", Some((5,3)), None),
                ("/path/to/case/SENSITIVE@B6_0.blend", Some((6,0)), None)], true);
    }
    #[test]
    fn test_filenames_group_by_version_metadata__windows() {
        check(&[r"C:\path\to\case\insensitive.blend", r"C:\path\to\CASE\insensitive@b5_3.blend",
                r"C:\path\to\case\INSENSITIVE@B6_0.blend"],
              &[(r"C:\path\to\case\insensitive.blend", None, Some((5,3))),
                (r"C:\path\to\CASE\insensitive@b5_3.blend", Some((5,3)), Some((6,0))),
                (r"C:\path\to\case\INSENSITIVE@B6_0.blend", Some((6,0)), None)], false);
    }
    #[test]
    fn test_asset_versions_min_until() {
        let info = FileVersionInfo{ path:"x@b5_3.blend".into(),
            blender_version_min: Some((5,3)), blender_version_until: Some((6,0)) };
        assert_eq!(asset_versions_min_until(&info, (5,3)),
                   AssetBlenderVersions{ min:"5.3".into(), until:Some("6.0".into()) });
        assert_eq!(asset_versions_min_until(&info, (5,4)).min, "5.4");
        assert_eq!(asset_versions_min_until(&info, (6,2)),
                   AssetBlenderVersions{ min:"6.2".into(), until:Some("6.0".into()) });
        let plain = FileVersionInfo{ path:"x.blend".into(), blender_version_min: None, blender_version_until: None };
        assert_eq!(asset_versions_min_until(&plain, (5,3)),
                   AssetBlenderVersions{ min:"5.3".into(), until:None });
    }
}
