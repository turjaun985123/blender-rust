//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_display.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_display.cc";
pub const ORIGINAL_LINES: u32 = 314;
pub const STATUS: &str = "written-partial: OCIO display/view enumeration replaced by input records";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gamut { #[default] Unknown, Rec709, P3D65, Rec2020 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransferFunction {
    #[default] Unknown, Srgb, ExtendedSrgb, Gamma18, Gamma22, Gamma24, Gamma26, Pq, Hlg }
pub fn interop_id_drop_namespace(id: &str) -> &str {
    match id.find(':') { Some(p) => &id[p + 1..], None => id }
}
pub fn gamut_from_interop(interop_id: &str) -> Gamut {
    let id = interop_id_drop_namespace(interop_id);
    if id.ends_with("_rec709_display") || id.ends_with("_rec709_scene") {
        Gamut::Rec709
    } else if id.ends_with("_p3d65_display") || id.ends_with("_p3d65_scene") {
        Gamut::P3D65
    } else if id.ends_with("_rec2020_display") || id.ends_with("_rec2020_scene") {
        Gamut::Rec2020
    } else { Gamut::Unknown }
}
pub fn transfer_from_interop(interop_id: &str) -> TransferFunction {
    let id = interop_id_drop_namespace(interop_id);
    if id.starts_with("srgb_") { TransferFunction::Srgb }
    else if id.starts_with("srgbe_") { TransferFunction::ExtendedSrgb }
    else if id.starts_with("pq_") { TransferFunction::Pq }
    else if id.starts_with("hlg_") { TransferFunction::Hlg }
    else if id.starts_with("g18_") { TransferFunction::Gamma18 }
    else if id.starts_with("g22_") { TransferFunction::Gamma22 }
    else if id.starts_with("g24_") { TransferFunction::Gamma24 }
    else if id.starts_with("g26_") { TransferFunction::Gamma26 }
    else { TransferFunction::Unknown }
}
#[derive(Clone, Debug, Default)]
pub struct ViewInput {
    pub name: String,
    pub view_transform_description: Option<String>,
    pub display_colorspace_name: Option<String>,
    pub display_colorspace_description: String,
    pub encoding: String,
    pub is_data: bool,
    pub display_referred: bool,
    pub interop_id: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BuiltView {
    pub index: i32, pub name: String, pub description: String,
    pub hdr: bool, pub data: bool, pub support_emulation: bool,
    pub gamut: Gamut, pub transfer_function: TransferFunction,
    pub display_colorspace: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BuiltDisplay {
    pub index: i32, pub name: String, pub ui_name: String,
    pub description: String, pub views: Vec<BuiltView>, pub hdr: bool,
    pub untonemapped_index: Option<usize>,
}
/// Expand `<USE_DISPLAY_NAME>` display-colorspace references.
pub fn resolve_display_colorspace_name(display: &str, name: Option<&str>) -> Option<String> {
    match name {
        None => None,
        Some("<USE_DISPLAY_NAME>") => Some(display.to_string()),
        Some(n) => Some(n.to_string()),
    }
}
pub fn build_display(index: i32, name: &str, inputs: &[ViewInput],
                     has_interchange_display: bool,
                     default_view_transform: Option<&str>)
    -> Result<BuiltDisplay, String>
{
    // Fallback display colorspace: first display-referred one.
    let fallback = inputs.iter()
        .find(|v| v.display_colorspace_name.is_some() && v.display_referred);
    let mut description = String::new();
    let mut hdr = false;
    let mut views = Vec::new();
    for (i, input) in inputs.iter().enumerate() {
        let effective = if input.display_colorspace_name.is_some() {
            Some(input)
        } else { fallback };
        if description.is_empty() {
            if let Some(e) = effective {
                if e.display_referred {
                    description = e.display_colorspace_description.clone();
                }
            }
        }
        let view_hdr = effective
            .map(|e| e.encoding == "hdr-video" || e.encoding == "edr-video")
            .unwrap_or(false);
        hdr |= view_hdr;
        let view_data = effective.map(|e| e.is_data).unwrap_or(false);
        let support_emulation = has_interchange_display
            && effective.map(|e| e.display_referred).unwrap_or(false);
        let interop = effective.map(|e| e.interop_id.as_str()).unwrap_or("");
        views.push(BuiltView {
            index: i as i32,
            name: input.name.clone(),
            description: input.view_transform_description.clone().unwrap_or_default(),
            hdr: view_hdr, data: view_data, support_emulation,
            gamut: gamut_from_interop(interop),
            transfer_function: transfer_from_interop(interop),
            display_colorspace: effective
                .and_then(|e| e.display_colorspace_name.clone()),
        });
    }
    let untonemapped_index = views.iter()
        .position(|v| v.name == "Un-tone-mapped" || v.name == "Standard")
        .or_else(|| default_view_transform
            .and_then(|d| views.iter().position(|v| v.name == d)));
    let ui_name = name.strip_suffix(" - Display").unwrap_or("").to_string();
    Ok(BuiltDisplay { index, name: name.into(), ui_name, description,
                      views, hdr, untonemapped_index })
}
/// Parameters for the scene-linear CPU processor of a display.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneLinearParams {
    pub from_colorspace: String, pub view: String, pub display: String,
    pub inverse: bool, pub use_display_emulation: bool,
}
pub fn scene_linear_params(display: &BuiltDisplay, use_emulation: bool, inverse: bool)
    -> Option<SceneLinearParams>
{
    let view = display.untonemapped_index
        .and_then(|i| display.views.get(i))
        .or_else(|| display.views.first())?;
    Some(SceneLinearParams {
        from_colorspace: "scene_linear".into(),
        view: view.name.clone(), display: display.name.clone(),
        inverse, use_display_emulation: use_emulation,
    })
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn classify() {
        assert_eq!(gamut_from_interop("blender:g24_rec2020_display"), Gamut::Rec2020);
        assert_eq!(transfer_from_interop("srgbe_p3d65_display"),
                   TransferFunction::ExtendedSrgb);
        // srgb_ prefix must not swallow srgbe_ (checked in order upstream
        // via distinct prefixes; "srgbe_" does not start with "srgb_").
        assert_eq!(transfer_from_interop("srgb_rec709_display"), TransferFunction::Srgb);
    }
    #[test] fn build() {
        let inputs = vec![ViewInput {
            name: "Standard".into(),
            display_colorspace_name: Some("sRGB".into()),
            encoding: "sdr-video".into(), display_referred: true,
            interop_id: "srgb_rec709_display".into(), ..Default::default() }];
        let d = build_display(0, "sRGB - Display", &inputs, true, None).unwrap();
        assert_eq!(d.ui_name, "sRGB");
        assert_eq!(d.untonemapped_index, Some(0));
        assert!(!d.hdr);
        let p = scene_linear_params(&d, false, true).unwrap();
        assert!(p.inverse);
    }
}
