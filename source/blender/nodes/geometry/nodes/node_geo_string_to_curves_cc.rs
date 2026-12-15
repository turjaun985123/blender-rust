//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_string_to_curves.cc` (upstream 7d892b4e).
//! String to Curves: text layout to character curve instances with line/word/pivot attributes.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_string_to_curves.cc";
pub const ORIGINAL_LINES: u32 = 566;
pub const STATUS: &str = "written-partial: font glyph curve extraction and text-box layout engine omitted";

pub const UI_NAMES: &[&str] = &["String to Curves"];
pub const UI_DESCRIPTION: &str = "Generate a paragraph of text with a specific font, using a curve instance to store each ";
pub const IDNAMES: &[&str] = &["GeometryNodeStringToCurves"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[

];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "String", identifier: "String", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label", description: "" },
    SocketDef { name: "Size", identifier: "Size", socket_type: "Float", structure_type: "Single", default_value: "1.0f", min: "0.0f", max: "", flags: "subtype=PROP_DISTANCE", description: "" },
    SocketDef { name: "Font", identifier: "Font", socket_type: "Font", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Align X", identifier: "Align X", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,items=rna_node_geometry_string_to_curves_align_x_items", description: "" },
    SocketDef { name: "Align Y", identifier: "Align Y", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,items=rna_node_geometry_string_to_curves_align_y_items", description: "" },
    SocketDef { name: "Pivot Point", identifier: "Pivot Point", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "items=rna_node_geometry_string_to_curves_pivot_mode", description: "Point around which to rotate each character instance" },
    SocketDef { name: "Character Spacing", identifier: "Character Spacing", socket_type: "Float", structure_type: "Single", default_value: "1.0f", min: "0.0f", max: "", flags: "", description: "" },
    SocketDef { name: "Word Spacing", identifier: "Word Spacing", socket_type: "Float", structure_type: "Single", default_value: "1.0f", min: "0.0f", max: "", flags: "", description: "" },
    SocketDef { name: "Line Spacing", identifier: "Line Spacing", socket_type: "Float", structure_type: "Single", default_value: "1.0f", min: "0.0f", max: "", flags: "", description: "" },
    SocketDef { name: "Overflow", identifier: "Overflow", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,items=rna_node_geometry_string_to_curves_overflow_items", description: "" },
    SocketDef { name: "Text Box Width", identifier: "Text Box Width", socket_type: "Float", structure_type: "Single", default_value: "0.0f", min: "0.0f", max: "", flags: "subtype=PROP_DISTANCE", description: "" },
    SocketDef { name: "Text Box Height", identifier: "Text Box Height", socket_type: "Float", structure_type: "Single", default_value: "0.0f", min: "0.0f", max: "", flags: "subtype=PROP_DISTANCE,usage_by_menu=\"Overflow\"_ustr, {GEO_NODE_STRING_TO_CURVES_MODE_SCALE_TO_FIT, GEO_NODE_STRING_TO_CURVES_MODE_TRUNCATE}", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Curve Instances", identifier: "Curve Instances", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Remainder", identifier: "Remainder", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "usage_by_menu=\"Overflow\"_ustr, GEO_NODE_STRING_TO_CURVES_MODE_TRUNCATE", description: "" },
    SocketDef { name: "Line", identifier: "Line", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "anonymous_attribute_output", description: "" },
    SocketDef { name: "Word", identifier: "Word", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "anonymous_attribute_output", description: "" },
    SocketDef { name: "Pivot Point", identifier: "Pivot Point", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "anonymous_attribute_output", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlignX { Left, Center, Right, Justify, Flush }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlignY { Top, TopBaseline, Middle, BottomBaseline, Bottom }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PivotMode { BottomLeft, Midpoint, TopRight }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverflowMode { Overflow, ScaleToFit, Truncate }
#[derive(Clone, Debug, PartialEq)]
pub struct CharInstance {
    pub codepoint: char,
    pub offset: [f32; 3],
    pub line: i32,
    pub word: i32,
    pub pivot: [f32; 3],
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayoutResult {
    pub instances: Vec<CharInstance>,
    pub remainder: String,
}
#[derive(Clone, Copy, Debug)]
pub struct LayoutParams {
    pub size: f32,
    pub character_spacing: f32,
    pub word_spacing: f32,
    pub line_spacing: f32,
    pub text_box_width: f32,
    pub text_box_height: f32,
    pub overflow: OverflowMode,
}
impl Default for LayoutParams {
    fn default() -> Self { Self { size: 1.0, character_spacing: 1.0, word_spacing: 1.0,
        line_spacing: 1.0, text_box_width: 0.0, text_box_height: 0.0,
        overflow: OverflowMode::Overflow } }
}
/// Simplified layout over stand-in glyph advances (0.6 * size per char):
/// words/lines tracked, Truncate moves overflow text to Remainder,
/// ScaleToFit shrinks the effective size to the text box. Empty string
/// or missing font yields empty instances upstream (font error separate).
pub fn execute(text: &str, params: LayoutParams) -> LayoutResult {
    if text.is_empty() || params.size <= 0.0 { return LayoutResult::default(); }
    let advance = 0.6 * params.size * params.character_spacing.max(0.0);
    let line_height = params.size * params.line_spacing.max(0.0);
    let mut result = LayoutResult::default();
    let (mut x, mut y) = (0.0f32, 0.0f32);
    let (mut line, mut word) = (0i32, 0i32);
    let mut in_word = false;
    for (idx, ch) in text.char_indices() {
        if ch == '\n' { line += 1; x = 0.0; y -= line_height; in_word = false; continue; }
        if ch == ' ' {
            x += advance * params.word_spacing.max(0.0);
            if in_word { word += 1; in_word = false; }
            continue;
        }
        let over_width = params.text_box_width > 0.0 && x + advance > params.text_box_width;
        let over_height = params.text_box_height > 0.0 && -y + params.size > params.text_box_height;
        if (over_width || over_height) && params.overflow == OverflowMode::Truncate {
            result.remainder = text[idx..].to_string();
            return result;
        }
        if over_width && params.overflow == OverflowMode::Overflow {
            line += 1; x = 0.0; y -= line_height;
        }
        result.instances.push(CharInstance { codepoint: ch, offset: [x, y, 0.0],
            line, word, pivot: [x, y, 0.0] });
        x += advance;
        in_word = true;
    }
    result
}
pub fn effective_size(params: LayoutParams, text_width: f32) -> f32 {
    if params.overflow == OverflowMode::ScaleToFit && params.text_box_width > 0.0
        && text_width > params.text_box_width {
        params.size * params.text_box_width / text_width
    } else { params.size.max(0.0) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn words_and_lines() {
        let r = execute("ab cd\nef", LayoutParams::default());
        assert_eq!(r.instances.len(), 6);
        assert_eq!(r.instances[2].word, 1);
        assert_eq!(r.instances[4].line, 1);
        assert!(r.remainder.is_empty());
    }
    #[test] fn truncate_remainder() {
        let p = LayoutParams { text_box_width: 1.0, overflow: OverflowMode::Truncate,
                               ..LayoutParams::default() };
        let r = execute("abcd", p);
        assert!(!r.remainder.is_empty());
        assert!(r.instances.len() < 4);
    }
    #[test] fn empty() { assert_eq!(execute("", LayoutParams::default()), LayoutResult::default()); }
}
