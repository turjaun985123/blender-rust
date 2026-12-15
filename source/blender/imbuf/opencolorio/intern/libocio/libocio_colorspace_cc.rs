//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_colorspace.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_colorspace.cc";
pub const ORIGINAL_LINES: u32 = 249;
pub const STATUS: &str = "written-partial: processor creation replaced by noop flag; ICC path resolution is lexical";

use std::collections::HashSet;
pub fn cleanup_description(description: &str) -> String {
    description.trim_matches(|c| c == '\r' || c == '\n')
        .chars().map(|c| if c == '\r' || c == '\n' { ' ' } else { c }).collect()
}
/// Legacy alias to interop-ID mapping (Blender/ACES config convention).
pub fn legacy_interop_id(alias: &str) -> Option<String> {
    let mapped = match alias {
        "srgb_display" => "srgb_rec709_display",
        "displayp3_display" => "srgb_p3d65_display",
        "displayp3_hdr_display" => "srgbe_p3d65_display",
        "p3d65_display" => "g26_p3d65_display",
        "rec1886_rec709_display" => "g24_rec709_display",
        "g24_rec2020_display" => "blender:g24_rec2020_display",
        "rec2100_pq_display" => "pq_rec2020_display",
        "rec2100_hlg_display" => "hlg_rec2020_display",
        "st2084_p3d65_display" => "pq_p3d65_display",
        "lin_rec709_srgb" | "lin_rec709" => "lin_rec709_scene",
        "lin_rec2020" => "lin_rec2020_scene",
        "lin_p3d65" | "lin_displayp3" => "lin_p3d65_scene",
        _ => {
            let prefix = ["lin_","srgb_","g18_","g22_","g24_","g26_","pq_","hlg_"]
                .iter().any(|p| alias.starts_with(p));
            let suffix = alias.ends_with("_scene") || alias.ends_with("_display");
            if prefix && suffix { return Some(alias.to_string()); }
            return None;
        }
    };
    Some(mapped.to_string())
}
#[derive(Clone, Debug, Default)]
pub struct ColorSpaceInit {
    pub name: String, pub description: String, pub family: Option<String>,
    pub interop_id: String, pub aliases: Vec<String>,
    pub data_role_name: Option<String>,
    /// Name of the colorspace that owns the interop ID, if any.
    pub interop_owner_name: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedColorSpace {
    pub name: String, pub description: String, pub family: String,
    pub interop_id: String, pub primary_interop_id: bool,
    pub alternate_interop_id: String,
}
pub fn resolve_color_space(init: &ColorSpaceInit,
                           primary_interop_ids: &mut HashSet<String>)
    -> ResolvedColorSpace
{
    let mut interop_id = init.interop_id.clone();
    let mut legacy = false;
    if interop_id.is_empty() {
        for alias in &init.aliases {
            if let Some(id) = legacy_interop_id(alias) {
                interop_id = id;
                legacy = true;
                break;
            }
        }
    }
    let mut primary = false;
    if !interop_id.is_empty() {
        let is_owner = init.interop_owner_name.as_deref() == Some(init.name.as_str());
        primary = is_owner || (legacy && init.interop_owner_name.is_none());
    }
    if interop_id.is_empty() || interop_id == "data" {
        if init.data_role_name.as_deref() == Some(init.name.as_str()) {
            interop_id = "data".into();
            primary = true;
        }
    }
    if primary && !primary_interop_ids.insert(interop_id.clone()) {
        primary = false;
    }
    let alternate = if primary {
        let other = if let Some(s) = interop_id.strip_suffix("_scene") {
            Some(format!("{s}_display"))
        } else if let Some(s) = interop_id.strip_suffix("_display") {
            Some(format!("{s}_scene"))
        } else { None };
        match other {
            Some(o) if init.aliases.iter().any(|a| a == &o) => o,
            _ => String::new(),
        }
    } else { String::new() };
    ResolvedColorSpace {
        name: init.name.clone(),
        description: cleanup_description(&init.description),
        family: init.family.clone().unwrap_or_default(),
        interop_id, primary_interop_id: primary,
        alternate_interop_id: alternate,
    }
}
/// Resolve an ICC profile name against a config directory.
pub fn icc_profile_path(profile_name: &str, config_dir: &str) -> String {
    if profile_name.is_empty() { return String::new(); }
    if profile_name.starts_with('/') || config_dir.is_empty() {
        profile_name.to_string()
    } else {
        format!("{}/{}", config_dir.trim_end_matches('/'), profile_name)
    }
}
pub fn is_srgb(primary: bool, interop_id: &str) -> bool {
    primary && (interop_id == "srgb_rec709_scene" || interop_id == "srgb_rec709_display")
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn legacy_alias() {
        let mut seen = HashSet::new();
        let init = ColorSpaceInit {
            name: "sRGB".into(), aliases: vec!["srgb_display".into(),
                                               "srgb_rec709_scene".into()],
            ..Default::default() };
        let cs = resolve_color_space(&init, &mut seen);
        assert_eq!(cs.interop_id, "srgb_rec709_display");
        assert!(cs.primary_interop_id);
        assert_eq!(cs.alternate_interop_id, "srgb_rec709_scene");
        // Second claimant loses primary status.
        let cs2 = resolve_color_space(&init, &mut seen);
        assert!(!cs2.primary_interop_id);
    }
    #[test] fn data_role() {
        let mut seen = HashSet::new();
        let init = ColorSpaceInit { name: "Non-Color".into(),
            data_role_name: Some("Non-Color".into()), ..Default::default() };
        let cs = resolve_color_space(&init, &mut seen);
        assert_eq!(cs.interop_id, "data");
        assert!(cs.primary_interop_id);
    }
}
