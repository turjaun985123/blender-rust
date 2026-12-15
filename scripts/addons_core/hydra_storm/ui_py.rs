//! Hydra Storm properties UI: every panel definition and layout row as
//! data, the conditional light/beam-shape layout logic, and the
//! compatible-panel discovery filter.
//! SPDX-License-Identifier: Apache-2.0
pub const ORIGINAL_PATH: &str = "scripts/addons_core/hydra_storm/ui.py";
pub const ORIGINAL_LINES: u32 = 299;
pub const STATUS: &str = "written-partial: bpy Panel subclassing, layout drawing and COMPAT_ENGINES mutation are caller responsibilities";

pub const ENGINE_IDNAME: &str = "HYDRA_STORM";
pub const BASE_SPACE_TYPE: &str = "PROPERTIES";
pub const BASE_REGION_TYPE: &str = "WINDOW";
pub const BASE_CONTEXT: &str = "render";

#[derive(Clone, Copy, Debug)]
pub struct PanelDef {
    pub idname: &'static str, pub label: &'static str,
    pub parent_id: &'static str, pub context: &'static str,
    pub options: &'static [&'static str], pub doc: &'static str,
}
const fn panel(idname: &'static str, label: &'static str, parent_id: &'static str,
               context: &'static str, options: &'static [&'static str]) -> PanelDef {
    PanelDef { idname, label, parent_id, context, options, doc: "" }
}
/// All panels in registration order (note passes panels register last).
pub const PANELS: &[PanelDef] = &[
    panel("STORM_HYDRA_RENDER_PT_quality", "Quality", "", "render", &[]),
    panel("STORM_HYDRA_RENDER_PT_quality_viewport", "Viewport", "STORM_HYDRA_RENDER_PT_quality", "render", &[]),
    panel("STORM_HYDRA_RENDER_PT_quality_render", "Render", "STORM_HYDRA_RENDER_PT_quality", "render", &[]),
    panel("STORM_HYDRA_RENDER_PT_volumes", "Volumes", "", "render", &["DEFAULT_CLOSED"]),
    panel("STORM_HYDRA_RENDER_PT_volumes_viewport", "Viewport", "STORM_HYDRA_RENDER_PT_volumes", "render", &[]),
    panel("STORM_HYDRA_RENDER_PT_volumes_render", "Render", "STORM_HYDRA_RENDER_PT_volumes", "render", &[]),
    panel("STORM_HYDRA_RENDER_PT_film", "Film", "", "render", &["DEFAULT_CLOSED"]),
    PanelDef { idname: "STORM_HYDRA_LIGHT_PT_light", label: "Light", parent_id: "",
               context: "data", options: &[], doc: "Physical light sources" },
    panel("STORM_HYDRA_LIGHT_PT_beam_shape", "Beam Shape", "STORM_HYDRA_LIGHT_PT_light", "data", &[]),
    panel("STORM_HYDRA_RENDER_PT_passes", "Passes", "", "view_layer", &[]),
    panel("STORM_HYDRA_RENDER_PT_passes_data", "Data", "STORM_HYDRA_RENDER_PT_passes", "view_layer", &[]),
];
pub const REGISTER_CLASSES: &[&str] = &[
    "STORM_HYDRA_RENDER_PT_quality", "STORM_HYDRA_RENDER_PT_quality_viewport",
    "STORM_HYDRA_RENDER_PT_quality_render", "STORM_HYDRA_RENDER_PT_volumes",
    "STORM_HYDRA_RENDER_PT_volumes_viewport", "STORM_HYDRA_RENDER_PT_volumes_render",
    "STORM_HYDRA_RENDER_PT_film", "STORM_HYDRA_LIGHT_PT_light",
    "STORM_HYDRA_LIGHT_PT_beam_shape", "STORM_HYDRA_RENDER_PT_passes",
    "STORM_HYDRA_RENDER_PT_passes_data",
];

/// Base `Panel.poll`: only for the Storm engine.
pub fn panel_poll(engine: &str) -> bool { engine == ENGINE_IDNAME }
/// Light panel poll: base poll plus an active light.
pub fn light_panel_poll(engine: &str, has_light: bool) -> bool { panel_poll(engine) && has_light }
/// Beam-shape poll: notably does *not* check the engine, only that the
/// light type is SPOT or AREA (returns the light object / None).
pub fn beam_shape_poll(light_type: &str) -> bool { matches!(light_type, "SPOT" | "AREA") }

/// One `layout.prop(...)` row: data owner, property, optional text
/// override and layout flags that matter (expand/slider/active/heading).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropRow {
    pub owner: &'static str, pub property: &'static str,
    pub text: Option<&'static str>, pub expand: bool, pub slider: bool,
    pub active: bool, pub heading: Option<&'static str>,
}
fn row(owner: &'static str, property: &'static str) -> PropRow {
    PropRow { owner, property, text: None, expand: false, slider: false, active: true, heading: None }
}
fn row_text(owner: &'static str, property: &'static str, text: &'static str) -> PropRow {
    PropRow { text: Some(text), ..row(owner, property) }
}

/// Layout flags shared by nearly every draw: property split on,
/// decorate off.
pub const USE_PROPERTY_SPLIT: bool = true;
pub const USE_PROPERTY_DECORATE: bool = false;

/// Rows for a panel whose body is a fixed property list. `settings_owner`
/// distinguishes viewport vs final groups; empty for header-only panels
/// (quality/volumes/passes parents draw nothing).
pub fn panel_rows(idname: &str) -> Vec<PropRow> {
    match idname {
        "STORM_HYDRA_RENDER_PT_quality_viewport" => quality_rows("hydra_storm.viewport"),
        "STORM_HYDRA_RENDER_PT_quality_render" => quality_rows("hydra_storm.final"),
        "STORM_HYDRA_RENDER_PT_volumes_viewport" => volume_rows("hydra_storm.viewport"),
        "STORM_HYDRA_RENDER_PT_volumes_render" => volume_rows("hydra_storm.final"),
        "STORM_HYDRA_RENDER_PT_film" => vec![row_text("scene.render", "film_transparent", "Transparent Background")],
        "STORM_HYDRA_RENDER_PT_passes_data" => vec![
            PropRow { heading: Some("Include"), ..row("view_layer", "use_pass_combined") },
            PropRow { heading: Some("Include"), ..row("view_layer", "use_pass_z") },
        ],
        _ => Vec::new(),
    }
}
fn quality_rows(owner: &'static str) -> Vec<PropRow> {
    vec![row(owner, "max_lights"), row(owner, "use_tiny_prim_culling")]
}
fn volume_rows(owner: &'static str) -> Vec<PropRow> {
    // Aligned column; note the original's "Lightning" label spelling.
    vec![
        row_text(owner, "volume_raymarching_step_size", "Step Size"),
        row_text(owner, "volume_raymarching_step_size_lighting", "Step Size Lightning"),
        row(owner, "volume_max_texture_memory_per_field"),
    ]
}

/// Stand-in light state driving the conditional light panel.
#[derive(Clone, Copy, Debug)]
pub struct LightState {
    pub light_type: &'static str, // POINT / SUN / SPOT / AREA
    pub use_temperature: bool,
    pub shape: &'static str,      // SQUARE / DISK / RECTANGLE / ELLIPSE / ...
}

/// `STORM_HYDRA_LIGHT_PT_light.draw` rows in order, including the
/// temperature sub-row whose active flag follows `use_temperature`, the
/// Tint-vs-Color label switch, separator position (encoded as a
/// `separator` pseudo-row) and the per-type tail rows.
pub fn light_rows(light: &LightState) -> Vec<PropRow> {
    let mut rows = vec![
        PropRow { expand: true, ..row("light", "type") },
        PropRow { heading: Some("Temperature"), ..row_text("light", "use_temperature", "") },
        PropRow { active: light.use_temperature, heading: Some("Temperature"),
                  ..row_text("light", "temperature", "") },
        row_text("light", "color", if light.use_temperature { "Tint" } else { "Color" }),
        row("light", "energy"),
        row("light", "exposure"),
        row("light", "normalize"),
        row("layout", "separator"),
    ];
    match light.light_type {
        "POINT" => rows.push(row_text("light", "shadow_soft_size", "Radius")),
        "SUN" => rows.push(row("light", "angle")),
        "AREA" => {
            rows.push(row_text("light", "shape", "Shape"));
            match light.shape {
                "SQUARE" | "DISK" => rows.push(row("light", "size")),
                "RECTANGLE" | "ELLIPSE" => {
                    rows.push(row_text("light", "size", "Size X"));
                    rows.push(row_text("light", "size_y", "Y"));
                }
                _ => rows.push(row("light", "size")),
            }
        }
        _ => {}
    }
    rows
}

/// `STORM_HYDRA_LIGHT_PT_beam_shape.draw` rows per light type.
pub fn beam_shape_rows(light_type: &str) -> Vec<PropRow> {
    match light_type {
        "SPOT" => vec![
            row_text("light", "spot_size", "Angle"),
            PropRow { slider: true, ..row_text("light", "spot_blend", "Blend") },
            row("light", "show_cone"),
        ],
        "AREA" => vec![row_text("light", "spread", "Spread")],
        _ => Vec::new(),
    }
}

/// Panels excluded even though they support BLENDER_RENDER (Cycles model).
pub const EXCLUDE_PANELS: &[&str] = &[
    "RENDER_PT_stamp", "DATA_PT_light", "DATA_PT_spot", "NODE_DATA_PT_light",
    "DATA_PT_falloff_curve", "RENDER_PT_post_processing", "RENDER_PT_simplify",
    "SCENE_PT_audio", "RENDER_PT_freestyle",
];
/// Eevee panels explicitly included for Storm.
pub const INCLUDE_EEVEE_PANELS: &[&str] = &[
    "MATERIAL_PT_preview", "EEVEE_MATERIAL_PT_context_material",
    "EEVEE_MATERIAL_PT_surface", "EEVEE_MATERIAL_PT_volume",
    "EEVEE_MATERIAL_PT_settings", "EEVEE_WORLD_PT_surface",
];

/// `get_panels` filter over (panel name, COMPAT_ENGINES or None) pairs:
/// BLENDER_RENDER panels pass unless excluded; BLENDER_EEVEE panels pass
/// only when allow-listed; panels without COMPAT_ENGINES never pass.
pub fn get_panels<'a>(panels: &[(&'a str, Option<&[&str]>)]) -> Vec<&'a str> {
    panels.iter().filter_map(|(name, compat)| {
        let compat = (*compat)?;
        let passes = (compat.contains(&"BLENDER_RENDER") && !EXCLUDE_PANELS.contains(name))
            || (compat.contains(&"BLENDER_EEVEE") && INCLUDE_EEVEE_PANELS.contains(name));
        if passes { Some(*name) } else { None }
    }).collect()
}

/// Register adds the engine id to each discovered panel's compat set;
/// unregister removes it where present. Modelled on name->engines pairs.
pub fn register_compat(panels: &mut [(String, Vec<String>)]) {
    for (_, engines) in panels.iter_mut() {
        if !engines.iter().any(|e| e == ENGINE_IDNAME) { engines.push(ENGINE_IDNAME.to_string()); }
    }
}
pub fn unregister_compat(panels: &mut [(String, Vec<String>)]) {
    for (_, engines) in panels.iter_mut() { engines.retain(|e| e != ENGINE_IDNAME); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panel_table_and_rows() {
        assert_eq!(PANELS.len(), 11);
        assert_eq!(REGISTER_CLASSES.len(), 11);
        assert!(panel_rows("STORM_HYDRA_RENDER_PT_quality").is_empty());
        assert_eq!(panel_rows("STORM_HYDRA_RENDER_PT_volumes_render")[1].text, Some("Step Size Lightning"));
        assert_eq!(panel_rows("STORM_HYDRA_RENDER_PT_passes_data").len(), 2);
    }
    #[test]
    fn light_layout_conditionals() {
        let sun = LightState { light_type: "SUN", use_temperature: true, shape: "" };
        let rows = light_rows(&sun);
        assert_eq!(rows[3].text, Some("Tint"));
        assert!(rows[2].active);
        assert_eq!(rows.last().unwrap().property, "angle");
        let area = LightState { light_type: "AREA", use_temperature: false, shape: "ELLIPSE" };
        let rows = light_rows(&area);
        assert_eq!(rows[3].text, Some("Color"));
        assert_eq!(rows.last().unwrap().property, "size_y");
        assert_eq!(beam_shape_rows("SPOT").len(), 3);
        assert!(beam_shape_poll("AREA") && !beam_shape_poll("SUN"));
    }
    #[test]
    fn get_panels_filter() {
        let panels: Vec<(&str, Option<&[&str]>)> = vec![
            ("RENDER_PT_stamp", Some(&["BLENDER_RENDER"])),
            ("RENDER_PT_format", Some(&["BLENDER_RENDER"])),
            ("EEVEE_WORLD_PT_surface", Some(&["BLENDER_EEVEE"])),
            ("EEVEE_OTHER", Some(&["BLENDER_EEVEE"])),
            ("NO_COMPAT", None),
        ];
        assert_eq!(get_panels(&panels), vec!["RENDER_PT_format", "EEVEE_WORLD_PT_surface"]);
    }
}
