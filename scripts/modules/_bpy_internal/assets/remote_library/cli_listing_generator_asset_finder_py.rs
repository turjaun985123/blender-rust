//! Find assets in blend files for the listing generator: version-marker
//! filename grouping, asset metadata/custom-property conversion,
//! thumbnail paths, safe filenames, version interval computation.
//! bpy library loading and thumbnail saving are stand-ins.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/cli_listing_generator_asset_finder.py";
pub const ORIGINAL_LINES: u32 = 447;
pub const STATUS: &str = "written-partial: bpy blendfile loading/preview thumbnail saving";
/// BlenderVersion: () = none, (major, minor) otherwise.
pub type BlenderVersion = Vec<i64>;
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileVersionInfo {
    pub blender_version_min: BlenderVersion,
    pub blender_version_until: BlenderVersion,
    pub path: String,
}
pub const FILENAME_RE: &str = r"(.*?)@b(0|[1-9][0-9]*)_(0|[1-9][0-9]*)";
pub const RE_SAFE_FILENAME_NONWORD: &str = r"[^\w\s_-]";
pub const RE_SAFE_FILENAME_DASHSPACE: &str = r"[-\s]+";
pub const ZERO_CATALOG_ID: &str = "00000000-0000-0000-0000-000000000000";
fn path_stem(path: &str) -> &str {
    let base = path.rsplit('/').next().unwrap_or(path);
    base.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(base)
}
fn path_dir(path: &str) -> &str {
    path.rsplit_once('/').map(|(d, _)| d).unwrap_or("")
}
/// _extract_version: 'file@b5_4' -> ('file', (5,4)); invalid -> (stem, ()).
pub fn extract_version(file_stem: &str) -> (String, BlenderVersion) {
    let lower = file_stem.to_lowercase();
    let Some(at) = lower.rfind("@b") else {
        return (file_stem.to_string(), Vec::new());
    };
    let marker = &file_stem[at + 2..];
    let Some((major, minor)) = marker.split_once('_') else {
        return (file_stem.to_string(), Vec::new());
    };
    let valid_num = |s: &str| {
        !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
            && (s == "0" || !s.starts_with('0'))
    };
    if !valid_num(major) || !valid_num(minor) {
        return (file_stem.to_string(), Vec::new());
    }
    let name = &file_stem[..at];
    if name.is_empty() {
        return (file_stem.to_string(), Vec::new());
    }
    (name.to_string(), vec![major.parse().unwrap(), minor.parse().unwrap()])
}
/// filenames_group_by_version_metadata: cluster by base name, sort by
/// version, until = next distinct min version. Returns (infos, warnings).
pub fn filenames_group_by_version_metadata(paths: &[String])
    -> (Vec<FileVersionInfo>, Vec<String>) {
    let mut clusters: Vec<(String, Vec<FileVersionInfo>)> = Vec::new();
    for path in paths {
        let (base_name, version) = extract_version(path_stem(path));
        let dir = path_dir(path);
        let base_path = if dir.is_empty() { base_name }
            else { format!("{dir}/{base_name}") };
        let info = FileVersionInfo {
            blender_version_min: version,
            blender_version_until: Vec::new(),
            path: path.clone(),
        };
        if let Some((_, cluster)) = clusters.iter_mut().find(|(k, _)| *k == base_path) {
            cluster.push(info);
        } else {
            clusters.push((base_path, vec![info]));
        }
    }
    let mut warnings = Vec::new();
    let mut version_infos = Vec::new();
    for (_, mut cluster) in clusters {
        cluster.sort();
        for index in 0..cluster.len().saturating_sub(1) {
            for next in index + 1..cluster.len() {
                if cluster[index].blender_version_min
                    == cluster[next].blender_version_min {
                    warnings.push(format!(
                        "Blend files {} and {} have the same version marker",
                        cluster[index].path, cluster[next].path));
                    continue;
                }
                cluster[index].blender_version_until =
                    cluster[next].blender_version_min.clone();
                break;
            }
        }
        version_infos.extend(cluster);
    }
    (version_infos, warnings)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetMeta {
    pub catalog_id: Option<String>,
    pub tags: Option<Vec<String>>,
    pub author: Option<String>,
    pub description: Option<String>,
    pub license: Option<String>,
    pub copyright: Option<String>,
    pub preferred_import_method: Option<String>,
    pub properties: Option<Vec<CustomProperty>>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum CustomValue {
    Bool(bool), Int(i64), Str(String), Float(f64),
    Group(Vec<CustomProperty>), Array(Vec<CustomValue>),
}
#[derive(Clone, Debug, PartialEq)]
pub struct CustomProperty {
    pub name: String,
    pub prop_type: &'static str,
    pub value: CustomValue,
    pub itemtype: Option<&'static str>,
}
#[derive(Clone, Debug, Default)]
pub struct AssetDataInfo {
    pub catalog_id: String,
    pub tags: Vec<String>,
    pub author: String,
    pub description: String,
    pub license: String,
    pub copyright: String,
    pub use_preferred_import_method: bool,
    pub preferred_import_method: String,
    pub custom_properties: Vec<(String, CustomValue)>,
}
pub fn get_asset_meta(asset_data: &AssetDataInfo) -> Option<AssetMeta> {
    let mut meta = AssetMeta::default();
    if !asset_data.catalog_id.is_empty() && asset_data.catalog_id != ZERO_CATALOG_ID {
        meta.catalog_id = Some(asset_data.catalog_id.clone());
    }
    if !asset_data.tags.is_empty() {
        meta.tags = Some(asset_data.tags.clone());
    }
    if !asset_data.author.is_empty() { meta.author = Some(asset_data.author.clone()); }
    if !asset_data.description.is_empty() {
        meta.description = Some(asset_data.description.clone());
    }
    if !asset_data.license.is_empty() { meta.license = Some(asset_data.license.clone()); }
    if !asset_data.copyright.is_empty() {
        meta.copyright = Some(asset_data.copyright.clone());
    }
    if asset_data.use_preferred_import_method {
        meta.preferred_import_method = Some(asset_data.preferred_import_method.clone());
    }
    let custom = get_custom_properties(&asset_data.custom_properties);
    if !custom.is_empty() {
        meta.properties = Some(custom);
    }
    if meta == AssetMeta::default() { None } else { Some(meta) }
}
fn value_type(value: &CustomValue) -> Option<&'static str> {
    Some(match value {
        CustomValue::Bool(_) => "IDP_BOOL",
        CustomValue::Int(_) => "IDP_INT",
        CustomValue::Str(_) => "IDP_STRING",
        CustomValue::Float(_) => "IDP_FLOAT",
        CustomValue::Group(_) => "IDP_GROUP",
        CustomValue::Array(_) => return None,
    })
}
pub fn get_custom_properties(
    container: &[(String, CustomValue)],
) -> Vec<CustomProperty> {
    let mut out = Vec::new();
    for (name, value) in container {
        let (is_array, item_value) = match value {
            CustomValue::Array(items) if !items.is_empty() => (true, &items[0]),
            other => (false, other),
        };
        let Some(vtype) = value_type(item_value) else { continue };
        if is_array {
            if vtype == "IDP_GROUP" {
                continue; // array of groups: error upstream, skipped
            }
            out.push(CustomProperty {
                name: name.clone(),
                prop_type: "IDP_ARRAY",
                value: value.clone(),
                itemtype: Some(vtype),
            });
        } else if vtype == "IDP_GROUP" {
            if let CustomValue::Group(group) = value {
                let nested: Vec<(String, CustomValue)> = group.iter()
                    .map(|p| (p.name.clone(), p.value.clone())).collect();
                out.push(CustomProperty {
                    name: name.clone(),
                    prop_type: "IDP_GROUP",
                    value: CustomValue::Group(get_custom_properties(&nested)),
                    itemtype: None,
                });
            }
        } else {
            out.push(CustomProperty {
                name: name.clone(),
                prop_type: vtype,
                value: value.clone(),
                itemtype: None,
            });
        }
    }
    out
}
#[derive(Clone, Debug, Default)]
pub struct DatablockInfo {
    pub name: String,
    pub id_type: String,
    pub has_asset_data: bool,
    pub asset_data: AssetDataInfo,
    pub preview_size: Option<(i64, i64)>,
}
pub fn name_to_filename(value: &str) -> String {
    // NFKD -> ascii-ignore approximated by dropping non-ascii, lower,
    // strip non-word, collapse [-space]+ to '-', strip '-_'.
    let lowered: String = value.chars()
        .filter(|c| c.is_ascii())
        .collect::<String>()
        .to_lowercase();
    let kept: String = lowered.chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || *c == '_' || *c == '-')
        .collect();
    let mut out = String::new();
    let mut prev_dash = false;
    for c in kept.chars() {
        if c == '-' || c.is_whitespace() {
            if !prev_dash { out.push('-'); }
            prev_dash = true;
        } else {
            out.push(c);
            prev_dash = false;
        }
    }
    out.trim_matches(|c| c == '-' || c == '_').to_string()
}
pub fn thumbnail_path(datablock: &DatablockInfo, thumbnail_dir: &str) -> Option<String> {
    datablock.preview_size?;
    let safe = name_to_filename(&datablock.name);
    let mut title = datablock.id_type.to_lowercase();
    if let Some(first) = title.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    Some(format!("{thumbnail_dir}/{title}/{safe}.webp"))
}
/// _save_thumbnail plan: (width, height, quality) or None for empty preview.
pub fn save_thumbnail_plan(datablock: &DatablockInfo) -> Option<(i64, i64, u32)> {
    let (width, height) = datablock.preview_size?;
    if width > 0 && height > 0 { Some((width, height, 80)) } else { None }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileInfo {
    pub path: String,
    pub url: Option<String>,
    pub hash: String,
    pub size_in_bytes: i64,
    pub blender_version: String,
}
pub fn quote_path(path: &str) -> String {
    let mut out = String::new();
    for c in path.chars() {
        if c.is_ascii_alphanumeric() || "/_.-~".contains(c) {
            out.push(c);
        } else {
            let mut buf = [0u8; 4];
            for b in c.encode_utf8(&mut buf).bytes() {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}
pub fn blendfile_info(filepath: &str, asset_library_root: &str,
                      size_in_bytes: i64, hash: &str) -> FileInfo {
    let relative = filepath.strip_prefix(&format!("{asset_library_root}/"))
        .unwrap_or(filepath).to_string();
    let quoted = quote_path(&relative);
    FileInfo {
        url: if quoted == relative { None } else { Some(quoted) },
        path: relative,
        hash: hash.to_string(),
        size_in_bytes,
        blender_version: String::new(),
    }
}
pub fn version_to_string(version: &[i64]) -> String {
    version.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(".")
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetVersions {
    pub min: String,
    pub until: Option<String>,
}
pub fn asset_versions_min_until(
    info: &FileVersionInfo, file_written_version: &[i64],
) -> (AssetVersions, Vec<String>) {
    let mut warnings = Vec::new();
    if !info.blender_version_min.is_empty()
        && file_written_version > info.blender_version_min.as_slice() {
        warnings.push(format!(
            "blend file {} was written with newer version of Blender ({}) than its marker suggests ({})",
            info.path, version_to_string(file_written_version),
            version_to_string(&info.blender_version_min)));
    }
    let version_min = info.blender_version_min.clone()
        .max(file_written_version.to_vec());
    assert!(!version_min.is_empty());
    let mut versions = AssetVersions {
        min: version_to_string(&version_min), until: None };
    if !info.blender_version_until.is_empty() {
        versions.until = Some(version_to_string(&info.blender_version_until));
        if info.blender_version_until <= version_min {
            warnings.push(format!(
                "Assets from {} will not be visible, because their 'until' version {} is before or at the 'min' version {}",
                info.path, version_to_string(&info.blender_version_until),
                version_to_string(&version_min)));
        }
    }
    (versions, warnings)
}
#[derive(Clone, Debug, PartialEq)]
pub struct FoundAsset {
    pub name: String,
    pub id_type: String,
    pub files: Vec<String>,
    pub thumbnail: Option<(String, String)>, // (quoted rel url, hash)
    pub bl_versions: AssetVersions,
    pub meta: Option<AssetMeta>,
}
/// _find_assets over stand-in datablocks; thumbnail existence/hash and
/// saving are callbacks. Returns assets; `save_thumbnail` invoked when
/// thumbnails should be rewritten.
pub fn find_assets(
    asset_library_root: &str, blendfile_relpath: &str,
    bl_versions: &AssetVersions, datablocks: &[DatablockInfo],
    thumbnail_dir: &str, should_write_thumbnails: bool,
    thumbnail_exists: &dyn Fn(&str) -> bool,
    hash_file: &dyn Fn(&str) -> String,
    save_thumbnail: &mut dyn FnMut(&DatablockInfo, &str),
) -> Vec<FoundAsset> {
    let mut assets = Vec::new();
    for datablock in datablocks {
        if !datablock.has_asset_data { continue; }
        let thumb_path = thumbnail_path(datablock, thumbnail_dir);
        if let Some(path) = &thumb_path {
            if should_write_thumbnails {
                save_thumbnail(datablock, path);
            }
        }
        let thumbnail = match &thumb_path {
            Some(path) if thumbnail_exists(path) => {
                let rel = path.strip_prefix(&format!("{asset_library_root}/"))
                    .unwrap_or(path);
                Some((quote_path(rel), hash_file(path)))
            }
            _ => None,
        };
        assets.push(FoundAsset {
            name: datablock.name.clone(),
            id_type: datablock.id_type.clone(),
            files: vec![blendfile_relpath.to_string()],
            thumbnail,
            bl_versions: bl_versions.clone(),
            meta: get_asset_meta(&datablock.asset_data),
        });
    }
    assets
}
/// list_assets thumbnail freshness decision.
pub fn should_write_thumbnails(blend_mtime: f64, thumb_mtime: Option<f64>) -> bool {
    match thumb_mtime {
        Some(t) => (blend_mtime - t).abs() > 0.001,
        None => true,
    }
}
pub fn thumbnail_dir_for(blendfile: &str) -> String {
    let dir = path_dir(blendfile);
    let stem = path_stem(blendfile);
    if dir.is_empty() { format!("{stem}_thumbnails") }
    else { format!("{dir}/{stem}_thumbnails") }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn version_grouping() {
        let paths = vec!["lib/asset.blend".to_string(),
            "lib/asset@b5_0.blend".to_string(),
            "lib/asset@b6_0.blend".to_string(),
            "lib/other@b04_2.blend".to_string()];
        let (infos, warnings) = filenames_group_by_version_metadata(&paths);
        assert!(warnings.is_empty());
        let plain = infos.iter().find(|i| i.path == "lib/asset.blend").unwrap();
        assert_eq!(plain.blender_version_until, vec![5, 0]);
        let v5 = infos.iter().find(|i| i.path.contains("@b5")).unwrap();
        assert_eq!(v5.blender_version_min, vec![5, 0]);
        assert_eq!(v5.blender_version_until, vec![6, 0]);
        // Leading zero marker is invalid: no version.
        let other = infos.iter().find(|i| i.path.contains("other")).unwrap();
        assert!(other.blender_version_min.is_empty());
        assert_eq!(name_to_filename("My Cool Asset!"), "my-cool-asset");
        assert_eq!(version_to_string(&[6, 40]), "6.40");
    } }
