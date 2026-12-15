// Rust port of the RNA definitions and accessors in the original file.
// Property and enum tables below carry the identifiers, labels, ranges,
// defaults, SDNA bindings and callback names declared upstream; the
// hand-written section implements the accessor behaviour over local
// stand-in data types (the real RNA runtime, depsgraph and Python
// layers are named in STATUS where they are not reproduced).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_palette.cc";
pub const ORIGINAL_LINES: u32 = 208;
pub const STATUS: &str = "written-partial: Palette/PaletteColors/PaletteColor structs, collection new/remove/clear, active-color get/set, color path and legacy sRGB sync ported; omissions: ID editability/override checks modelled as flags (no real Main/library), notifier emission, RNA runtime registration and Python binding";

/// One entry of an RNA enum property item table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    /// Upstream constant expression the value was resolved from.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    /// Icon constant name as written upstream ("0" when none).
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// Metadata for one RNA property (or one RNA function parameter).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, float_array, string, enum,
    /// enum_flag, pointer, collection, bool_array, ...
    pub kind: &'static str,
    /// Subtype constant or array size argument, when given.
    pub subtype: Option<&'static str>,
    pub label: Option<&'static str>,
    pub description: Option<&'static str>,
    /// SDNA member the property is bound to, when bound directly.
    pub sdna: Option<&'static str>,
    /// Flag constant for bit-bound boolean/enum properties.
    pub sdna_flag: Option<&'static str>,
    pub range: Option<(f64, f64)>,
    pub range_raw: Option<&'static str>,
    pub soft_range: Option<(f64, f64)>,
    pub step: Option<f64>,
    pub precision: Option<i32>,
    /// Default value exactly as written upstream.
    pub default_value: Option<&'static str>,
    /// Update callback / notifier expression, when registered.
    pub update: Option<&'static str>,
    /// Getter/setter/item-function callback list as written upstream.
    pub funcs: Option<&'static str>,
    /// Enum item table name for enum properties.
    pub items: Option<&'static str>,
    /// Target struct type for pointer/collection properties.
    pub struct_type: Option<&'static str>,
    pub lib_overridable: Option<bool>,
    /// Every remaining builder call, in order, as `method(args)`.
    pub extra: &'static [&'static str],
}

/// One RNA function declared on a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: Option<&'static str>,
    pub extra: &'static [&'static str],
    pub params: &'static [PropDef],
}

/// One RNA struct definition with its properties and functions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub sdna: Option<&'static str>,
    pub label: Option<&'static str>,
    pub description: Option<&'static str>,
    pub icon: Option<&'static str>,
    pub extra: &'static [&'static str],
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

impl StructDef {
    pub fn property(&self, identifier: &str) -> Option<&'static PropDef> {
        self.properties.iter().find(|p| p.identifier == identifier)
    }
    pub fn function(&self, identifier: &str) -> Option<&'static FuncDef> {
        self.functions.iter().find(|f| f.identifier == identifier)
    }
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

pub fn enum_by_identifier<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

pub fn enum_by_value(items: &[EnumItem], value: i32) -> Option<&EnumItem> {
    items.iter().find(|i| i.value == value)
}

/// Clamp a numeric value to a property's declared hard range, mirroring
/// what the RNA runtime does on assignment.
pub fn clamp_to_range(prop: &PropDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Whether a flag-style enum value only uses bits present in the table.
pub fn enum_flag_value_valid(items: &[EnumItem], value: i32) -> bool {
    let known: i32 = items.iter().fold(0, |acc, i| acc | i.value);
    value & !known == 0
}


/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "PaletteColor", parent: None, sdna: None, label: Some("Palette Color"), description: None, icon: None,
        extra: &["animate_sdna(false)", "path_func(\"rna_PaletteColor_path\")", "label(\"Palette Color\")"],
        properties: &[
            PropDef { identifier: "color", kind: "float_array", subtype: Some("3"), label: Some("Color"), description: None, sdna: Some("color"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0, 1.0"), soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_SCENE | ND_TOOLSETTINGS, \"rna_PaletteColor_color_update\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_COLOR)", "range(0.0, 1.0)", "sdna(\"color\")", "library_editable()", "label(\"Color\")", "update(NC_SCENE | ND_TOOLSETTINGS, \"rna_PaletteColor_color_update\")"] },
            PropDef { identifier: "strength", kind: "float", subtype: None, label: Some("Value"), description: None, sdna: Some("value"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0, 1.0"), soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_SCENE | ND_TOOLSETTINGS"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0, 1.0)", "sdna(\"value\")", "label(\"Value\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
            PropDef { identifier: "weight", kind: "float", subtype: None, label: Some("Weight"), description: None, sdna: Some("value"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0, 1.0"), soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_SCENE | ND_TOOLSETTINGS"), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0, 1.0)", "sdna(\"value\")", "label(\"Weight\")", "update(NC_SCENE | ND_TOOLSETTINGS)"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "Palette", parent: Some("ID"), sdna: None, label: Some("Palette"), description: None, icon: Some("ICON_COLOR"),
        extra: &["label(\"Palette\")", "icon(ICON_COLOR)"],
        properties: &[
            PropDef { identifier: "colors", kind: "collection", subtype: None, label: None, description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("PaletteColor"), lib_overridable: None, extra: &["struct_type(\"PaletteColor\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "PaletteColors", parent: None, sdna: Some("Palette"), label: Some("Palette Splines"), description: Some("Collection of palette colors"), icon: None,
        extra: &["cprop.srna(\"PaletteColors\")", "sdna(\"Palette\")", "label(\"Palette Splines\")", "description(\"Collection of palette colors\")"],
        properties: &[
            PropDef { identifier: "active", kind: "pointer", subtype: None, label: Some("Active Palette Color"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Palette_active_color_get\", \"rna_Palette_active_color_set\""), items: None, struct_type: Some("PaletteColor"), lib_overridable: None, extra: &["struct_type(\"PaletteColor\")", "funcs(\"rna_Palette_active_color_get\", \"rna_Palette_active_color_set\")", "editable()", "label(\"Active Palette Color\")"] },
        ],
        functions: &[
            FuncDef { identifier: "new", callback: "rna_Palette_color_new", description: Some("Add a new color to the palette"),
                extra: &["description(\"Add a new color to the palette\")"],
                params: &[
                    PropDef { identifier: "color", kind: "pointer", subtype: None, label: Some(""), description: Some("The newly created color"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("PaletteColor"), lib_overridable: None, extra: &["struct_type(\"PaletteColor\")", "label(\"\")", "description(\"The newly created color\")", "function_return()"] },
                ] },
            FuncDef { identifier: "remove", callback: "rna_Palette_color_remove", description: Some("Remove a color from the palette"),
                extra: &["description(\"Remove a color from the palette\")", "use_reports()"],
                params: &[
                    PropDef { identifier: "color", kind: "pointer", subtype: None, label: Some(""), description: Some("The color to remove"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("PaletteColor"), lib_overridable: None, extra: &["struct_type(\"PaletteColor\")", "label(\"\")", "description(\"The color to remove\")", "never_null()", "required()", "rna_pointer_ref()"] },
                ] },
            FuncDef { identifier: "clear", callback: "rna_Palette_color_clear", description: Some("Remove all colors from the palette"),
                extra: &["description(\"Remove all colors from the palette\")"],
                params: &[
                ] },
        ],
    },
];


// ---------------------------------------------------------------------------
// Hand-written accessor logic over local stand-ins for Palette/PaletteColor.
// ---------------------------------------------------------------------------

/// Convert one linear-sRGB channel to sRGB, as the legacy palette sync does
/// for the deprecated `rgb` field.
pub fn linear_to_srgb_channel(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.max(0.0).powf(1.0 / 2.4) - 0.055
    }
}

/// One palette color. `color` is linear; `rgb` is the legacy sRGB copy kept
/// in sync on every color update. `value` backs both the `strength` and
/// `weight` RNA properties (they share the same SDNA member upstream).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaletteColor {
    pub color: [f32; 3],
    pub value: f32,
    pub rgb: [f32; 3],
}

impl Default for PaletteColor {
    fn default() -> Self {
        Self {
            color: [0.0; 3],
            value: 0.0,
            rgb: [0.0; 3],
        }
    }
}

impl PaletteColor {
    pub fn new(color: [f32; 3], value: f32) -> Self {
        let mut c = Self {
            color,
            value,
            rgb: [0.0; 3],
        };
        c.sync_legacy();
        c
    }

    /// `rna_PaletteColor_color_update`: refresh the legacy sRGB copy.
    pub fn sync_legacy(&mut self) {
        for i in 0..3 {
            self.rgb[i] = linear_to_srgb_channel(self.color[i]);
        }
    }

    /// Set the `color` property (clamped to its declared 0..=1 range) and
    /// run the update callback.
    pub fn set_color(&mut self, color: [f32; 3]) {
        for i in 0..3 {
            self.color[i] = color[i].clamp(0.0, 1.0);
        }
        self.sync_legacy();
    }

    /// `strength` and `weight` are two names for the same stored value.
    pub fn strength(&self) -> f32 {
        self.value
    }
    pub fn set_strength(&mut self, v: f32) {
        self.value = v.clamp(0.0, 1.0);
    }
    pub fn weight(&self) -> f32 {
        self.value
    }
    pub fn set_weight(&mut self, v: f32) {
        self.value = v.clamp(0.0, 1.0);
    }

    /// RNA path of this color inside its palette: `colors[<index>]`, or
    /// `None` when the color is not in the palette.
    pub fn path_in(&self, palette: &Palette) -> Option<String> {
        palette
            .colors
            .iter()
            .position(|c| std::ptr::eq(c, self))
            .map(|i| format!("colors[{i}]"))
    }
}

/// Local model of the Palette ID data-block.
#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    pub name: String,
    pub colors: Vec<PaletteColor>,
    /// Index of the active color; -1 means unset.
    pub active_color: i32,
    /// Whether the ID is editable (not linked) and not a library override;
    /// the collection functions refuse to run otherwise.
    pub editable: bool,
    pub is_override_library: bool,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            name: String::new(),
            colors: Vec::new(),
            active_color: -1,
            editable: true,
            is_override_library: false,
        }
    }
}

impl Palette {
    fn mutation_allowed(&self) -> bool {
        self.editable && !self.is_override_library
    }

    /// `colors.new()`: append a default color, returning its index, or
    /// `None` when the palette may not be edited.
    pub fn color_new(&mut self) -> Option<usize> {
        if !self.mutation_allowed() {
            return None;
        }
        self.colors.push(PaletteColor::default());
        Some(self.colors.len() - 1)
    }

    /// `colors.remove(color)`: remove by index. Errors mirror the upstream
    /// report when the color is not part of this palette.
    pub fn color_remove(&mut self, index: usize) -> Result<PaletteColor, String> {
        if !self.mutation_allowed() {
            return Err("palette is not editable".to_string());
        }
        if index >= self.colors.len() {
            return Err(format!(
                "Palette '{}' does not contain color given",
                self.name
            ));
        }
        let removed = self.colors.remove(index);
        if self.active_color as usize == index {
            self.active_color = -1;
        } else if self.active_color > index as i32 {
            self.active_color -= 1;
        }
        Ok(removed)
    }

    /// `colors.clear()`.
    pub fn color_clear(&mut self) {
        if !self.mutation_allowed() {
            return;
        }
        self.colors.clear();
        self.active_color = -1;
    }

    /// `colors.active` getter: the color at `active_color`, if in range.
    pub fn active_color_get(&self) -> Option<&PaletteColor> {
        if self.active_color < 0 {
            return None;
        }
        self.colors.get(self.active_color as usize)
    }

    /// `colors.active` setter by index; `None` unsets (stores -1), an
    /// out-of-range index stores -1 just like a failed list lookup upstream.
    pub fn active_color_set(&mut self, index: Option<usize>) {
        self.active_color = match index {
            None => -1,
            Some(i) if i < self.colors.len() => i as i32,
            Some(_) => -1,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structs_present() {
        assert!(find_struct("Palette").is_some());
        assert!(find_struct("PaletteColors").is_some());
        let pc = find_struct("PaletteColor").unwrap();
        assert_eq!(pc.property("strength").unwrap().sdna, Some("value"));
        assert_eq!(pc.property("weight").unwrap().sdna, Some("value"));
        assert_eq!(pc.property("color").unwrap().range, Some((0.0, 1.0)));
    }

    #[test]
    fn new_remove_clear_and_active() {
        let mut p = Palette {
            name: "Pal".into(),
            ..Default::default()
        };
        assert_eq!(p.color_new(), Some(0));
        assert_eq!(p.color_new(), Some(1));
        assert_eq!(p.color_new(), Some(2));
        p.active_color_set(Some(2));
        assert!(p.active_color_get().is_some());
        p.color_remove(0).unwrap();
        assert_eq!(p.active_color, 1);
        assert!(p.color_remove(9).is_err());
        p.active_color_set(None);
        assert_eq!(p.active_color, -1);
        assert!(p.active_color_get().is_none());
        p.color_clear();
        assert!(p.colors.is_empty());
    }

    #[test]
    fn non_editable_palette_refuses_mutation() {
        let mut p = Palette {
            editable: false,
            ..Default::default()
        };
        assert_eq!(p.color_new(), None);
        let mut q = Palette {
            is_override_library: true,
            ..Default::default()
        };
        assert_eq!(q.color_new(), None);
        q.colors.push(PaletteColor::default());
        q.color_clear();
        assert_eq!(q.colors.len(), 1);
    }

    #[test]
    fn color_update_syncs_legacy_srgb() {
        let mut c = PaletteColor::default();
        c.set_color([1.0, 0.0, 0.5]);
        assert!((c.rgb[0] - 1.0).abs() < 1e-6);
        assert_eq!(c.rgb[1], 0.0);
        assert!(c.rgb[2] > 0.5 && c.rgb[2] < 0.75);
        c.set_strength(2.0);
        assert_eq!(c.weight(), 1.0);
    }
}
