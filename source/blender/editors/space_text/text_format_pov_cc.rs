//! POV-Ray scene syntax highlighting: keyword tables and per-line formatting with C-style comment and string continuation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/text_format_pov.cc";
pub const ORIGINAL_LINES: u32 = 961;
pub const STATUS: &str = "written";

// Format type codes (one byte per flattened column).
pub const FMT_TYPE_WHITESPACE: u8 = b'_';
pub const FMT_TYPE_COMMENT: u8 = b'#';
pub const FMT_TYPE_SYMBOL: u8 = b'!';
pub const FMT_TYPE_NUMERAL: u8 = b'n';
pub const FMT_TYPE_STRING: u8 = b'l';
pub const FMT_TYPE_DIRECTIVE: u8 = b'd';
pub const FMT_TYPE_SPECIAL: u8 = b'v';
pub const FMT_TYPE_RESERVED: u8 = b'r';
pub const FMT_TYPE_KEYWORD: u8 = b'b';
pub const FMT_TYPE_DEFAULT: u8 = b'q';
// Continuation flags carried to the next line.
pub const FMT_CONT_NOP: u8 = 0;
pub const FMT_CONT_QUOTESINGLE: u8 = 1 << 0;
pub const FMT_CONT_QUOTEDOUBLE: u8 = 1 << 1;
pub const FMT_CONT_TRIPLE: u8 = 1 << 2;
pub const FMT_CONT_COMMENT_C: u8 = 1 << 3;
pub const FMT_CONT_ALL: u8 =
    FMT_CONT_QUOTESINGLE | FMT_CONT_QUOTEDOUBLE | FMT_CONT_TRIPLE | FMT_CONT_COMMENT_C;

pub fn text_check_identifier(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}
pub fn text_check_digit(c: char) -> bool { c.is_ascii_digit() }
pub fn text_check_whitespace(c: char) -> bool { matches!(c, ' ' | '\t' | '\r' | '\n') }
pub fn text_check_delim(c: char) -> bool {
    matches!(c, '(' | ')' | ':' | '"' | '\'' | ' ' | '~' | '!' | '%' | '^' | '&' | '*'
        | '-' | '+' | '=' | '[' | ']' | '{' | '}' | ';' | '/' | '<' | '>' | '|' | '.'
        | '#' | '\t' | ',' | '@')
}

/// Length of the sorted-table literal that prefixes `text`, if any.
/// Mirrors the upper-bound lookup: only the greatest literal not
/// exceeding `text` can be a prefix of it.
pub fn text_format_string_literal_find(table: &[&str], text: &str) -> usize {
    let idx = table.partition_point(|lit| *lit <= text);
    if idx == 0 { return 0; }
    let lit = table[idx - 1];
    if text.starts_with(lit) { lit.len() } else { 0 }
}

pub fn literals_are_sorted(table: &[&str]) -> bool {
    table.windows(2).all(|w| w[0] <= w[1])
}

/// A table hit counts only when the following character cannot extend
/// the identifier (so `definite` does not match `def`).
pub fn find_literal(table: &[&str], text: &str) -> Option<usize> {
    let n = text_format_string_literal_find(table, text);
    if n == 0 { return None; }
    match text[n..].chars().next() {
        Some(c) if text_check_identifier(c) => None,
        _ => Some(n),
    }
}

/// Expand tabs to the next tab stop; other characters occupy one column.
pub fn flatten_string(line: &str, tabnumber: usize) -> Vec<char> {
    let tab = if tabnumber == 0 { 4 } else { tabnumber };
    let mut out = Vec::new();
    for c in line.chars() {
        if c == '\t' {
            let n = tab - (out.len() % tab);
            out.extend(std::iter::repeat_n(' ', n));
        } else {
            out.push(c);
        }
    }
    out
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextLine {
    pub line: String,
    /// Format bytes plus the continuation flag that follows them.
    pub format: Option<(Vec<u8>, u8)>,
}
impl TextLine {
    pub fn new(line: &str) -> Self { Self { line: line.to_string(), format: None } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextFormatType {
    pub extensions: &'static [&'static str],
    pub comment_line: &'static str,
}
pub const KEYWORDS: &[&str] = &[
    "append", "break", "case", "debug", "declare", "default",
    "deprecated", "else", "elseif", "end", "error", "fclose",
    "fopen", "for", "if", "ifdef", "ifndef", "include",
    "local", "macro", "patch", "persistent", "range", "read",
    "render", "statistics", "switch", "undef", "version", "warning",
    "while", "write",
];
pub const RESERVED: &[&str] = &[
    "SRGB", "abs", "acos", "acosh", "albedo", "altitude",
    "angle", "asc", "asin", "asinh", "atan", "atan2",
    "atand", "atanh", "bitwise_and", "bitwise_or", "bitwise_xor", "blink",
    "blue", "ceil", "child", "chr", "clipped_by", "collect",
    "concat", "conserve_energy", "cos", "cosh", "crand", "datetime",
    "defined", "degrees", "dimension_size", "dimensions", "direction", "div",
    "evaluate", "exp", "file_exists", "file_time", "filter", "floor",
    "form", "function", "gamma", "gray", "green", "gts_load",
    "gts_save", "hsl", "hsv", "inside", "int", "inverse",
    "jitter", "ln", "load_file", "location", "log", "look_at",
    "matrix", "max", "max_extent", "max_intersections", "max_trace", "metallic",
    "min", "min_extent", "mod", "phong_size", "pov", "pow",
    "precompute", "prod", "pwr", "quaternion", "radians", "rand",
    "reciprocal", "red", "rgb", "rgbf", "rgbft", "rgbt",
    "right", "rotate", "roughness", "sRGB", "save_file", "scale",
    "seed", "select", "shadowless", "sin", "sinh", "sky",
    "sqr", "sqrt", "srgb", "srgbf", "srgbft", "srgbt",
    "str", "strcmp", "strlen", "strlwr", "strupr", "sturm",
    "substr", "sum", "tan", "tanh", "target", "tessel",
    "tesselate", "trace", "transform", "translate", "transmit", "turb_depth",
    "up", "val", "vaxis_rotate", "vcross", "vdot", "vlength",
    "vnormalize", "vrotate", "vstr", "vturbulence", "warp", "with",
    "xyl", "xyv",
];
pub const BUILTINS: &[&str] = &[
    "aa_threshold", "absorption", "agate", "akima_spline", "all", "all_intersections",
    "alpha", "ambient", "aoi", "arc_angle", "area_illumination", "array",
    "average", "b_spline", "background", "basic_x_spline", "bend", "bezier_spline",
    "bicubic_patch", "binary", "black_hole", "blob", "box", "boxed",
    "bozo", "brick", "brilliance", "bump_map", "bumps", "camera",
    "cells", "checker", "clock", "clock_delta", "clock_on", "color",
    "color_space", "colour", "colour_space", "component", "composite", "cone",
    "conic_sweep", "coords", "crackle", "cube", "cubic", "cubic",
    "cubic_spline", "cubic_spline", "cutaway_textures", "cylinder", "cylindrical", "density_file",
    "dents", "difference", "diffuse", "disc", "displace", "dist_exp",
    "emission", "extended_x_spline", "exterior", "facets", "falloff_angle", "file_gamma",
    "final_clock", "final_frame", "flatness", "flip", "fog", "frame_number",
    "galley", "general_x_spline", "global_settings", "gradient", "granite", "height_field",
    "hexagon", "hierarchy", "hypercomplex", "image_height", "image_map", "image_pattern",
    "image_width", "initial_clock", "initial_frame", "input_file_name", "interior", "intermerge",
    "internal", "intersection", "interunion", "irid", "iridescence", "isosurface",
    "julia", "julia_fractal", "keep", "lathe", "lemon", "leopard",
    "light_group", "light_source", "linear_spline", "linear_sweep", "lommel_seeliger", "look_at",
    "magnet", "major_radius", "mandel", "marble", "masonry", "material",
    "max_distance", "max_extent", "max_iteration", "media", "merge", "mesh",
    "mesh2", "metric", "minnaert", "move", "natural_spline", "now",
    "object", "offset", "onion", "oren_nayar", "orientation", "ovus",
    "parametric", "pattern", "pavement", "phong", "photons", "pigment_pattern",
    "planar", "plane", "planet", "poly", "polygon", "polynomial",
    "pot", "precision", "prism", "proportion", "proximity", "quadratic_spline",
    "quadric", "quartic", "quilted", "radial", "radiosity", "rainbow",
    "reflection", "reflection_exponent", "refraction", "repeat", "ripples", "roll",
    "scattering", "screw", "size", "sky_sphere", "slice", "slope",
    "smooth", "smooth_triangle", "solid", "sor", "sor_spline", "specular",
    "sphere", "sphere_sweep", "spherical", "spiral1", "spiral2", "spline",
    "spotted", "square", "subsurface", "superellipsoid", "t", "tcb_spline",
    "text", "texture", "tile2", "tiles", "tiling", "tolerance",
    "toroidal", "torus", "triangle", "triangular", "type", "u",
    "union", "v", "voronoi", "water_level", "waves", "width",
    "wood", "wrinkles", "x", "y", "z",
];
pub const SPECIAL_VARS: &[&str] = &[
    "aa_level", "accuracy", "accuracy", "adaptive", "adc_bailout", "agate_turb",
    "aitoff_hammer", "albinos", "always_sample", "ambient_light", "amount", "aperture",
    "area_light", "assumed_gamma", "autostop", "balthasart", "behrmann", "blur_samples",
    "bounded_by", "brick_size", "brightness", "bump_size", "camera_direction", "camera_location",
    "camera_right", "camera_type", "camera_up", "caustics", "charset", "circular",
    "color_map", "colour_map", "confidence", "contained_by", "control0", "control1",
    "count", "cubic", "cubic_wave", "density", "density_map", "dispersion",
    "dispersion_samples", "distance", "double_illuminate", "eccentricity", "eckert_iv", "eckert_vi",
    "edwards", "error_bound", "expand_thresholds", "exponent", "extinction", "face_indices",
    "fade_color", "fade_colour", "fade_distance", "fade_power", "fade_power", "falloff",
    "finish", "fisheye", "fixed", "focal_point", "fog_alt", "fog_offset",
    "fog_type", "frequency", "fresnel", "gall", "gather", "global_lights",
    "gray_threshold", "hf_gray_16", "hobo_dyer", "hollow", "icosa", "importance",
    "inbound", "inner", "inside_point", "inside_vector", "interior_texture", "interpolate",
    "intervals", "ior", "irid_wavelength", "lambda", "lambert_azimuthal", "lambert_cylindrical",
    "looks_like", "low_error_factor", "map_type", "material_map", "max_gradient", "max_sample",
    "max_trace_level", "maximal", "maximum_reuse", "media_attenuation", "media_interaction", "mercator",
    "mesh_camera", "method", "miller_cylindrical", "minimal", "minimum_reuse", "mm_per_unit",
    "modulation", "mollweide", "mortar", "nearest_count", "no_bump_scale", "no_cache",
    "no_image", "no_radiosity", "no_reflection", "no_shadow", "noise_generator", "normal",
    "normal_indices", "normal_map", "normal_vectors", "number_of_waves", "octa", "octaves",
    "offset", "omega", "omni_directional_stereo", "omnimax", "once", "open",
    "orient", "origin", "original", "orthographic", "outbound", "outside",
    "panoramic", "parallaxe", "parallel", "pass_through", "perspective", "peters",
    "phase", "pigment", "pigment_map", "plate_carree", "point_at", "polarity",
    "poly_wave", "precision", "pretrace_end", "pretrace_start", "projected_through", "quick_color",
    "quick_colour", "radius", "ramp_wave", "ratio", "recursion_limit", "samples",
    "scallop_wave", "sine_wave", "slope_map", "smyth_craster", "spacing", "split_union",
    "spotlight", "stereo", "strength", "tetra", "texture_list", "texture_map",
    "thickness", "threshold", "tightness", "translucency", "triangle_wave", "turbulence",
    "u_steps", "ultra_wide_angle", "use_alpha", "use_color", "use_colour", "use_index",
    "uv_indices", "uv_mapping", "uv_vectors", "v_steps", "van_der_grinten", "variance",
    "vertex_vectors",
];
pub const BOOL_LITERALS: &[&str] = &[
    "ascii", "bt2020", "bt709", "df3", "exr", "false",
    "gif", "hdr", "iff", "jpeg", "no", "off",
    "on", "pgm", "pi", "png", "ppm", "sint16be",
    "sint16le", "sint32be", "sint32le", "sint8", "sys", "tau",
    "tga", "tiff", "true", "ttf", "uint16be", "uint16le",
    "uint8", "unofficial", "utf8", "yes",
];

pub fn txtfmt_pov_find_keyword(s: &str) -> Option<usize> { find_literal(KEYWORDS, s) }
pub fn txtfmt_pov_find_reserved_keywords(s: &str) -> Option<usize> { find_literal(RESERVED, s) }
pub fn txtfmt_pov_find_reserved_builtins(s: &str) -> Option<usize> { find_literal(BUILTINS, s) }
pub fn txtfmt_pov_find_specialvar(s: &str) -> Option<usize> { find_literal(SPECIAL_VARS, s) }
pub fn txtfmt_pov_find_bool(s: &str) -> Option<usize> { find_literal(BOOL_LITERALS, s) }
pub fn txtfmt_pov_format_identifier(s: &str) -> u8 {
    if txtfmt_pov_find_specialvar(s).is_some() { FMT_TYPE_SPECIAL }
    else if txtfmt_pov_find_keyword(s).is_some() { FMT_TYPE_KEYWORD }
    else if txtfmt_pov_find_reserved_keywords(s).is_some() { FMT_TYPE_RESERVED }
    else if txtfmt_pov_find_reserved_builtins(s).is_some() { FMT_TYPE_DIRECTIVE }
    else { FMT_TYPE_DEFAULT }
}
fn identifier_at(s: &str) -> (u8, usize) {
    if let Some(n) = txtfmt_pov_find_specialvar(s) { (FMT_TYPE_SPECIAL, n) }
    else if let Some(n) = txtfmt_pov_find_keyword(s) { (FMT_TYPE_KEYWORD, n) }
    else if let Some(n) = txtfmt_pov_find_reserved_keywords(s) { (FMT_TYPE_RESERVED, n) }
    else if let Some(n) = txtfmt_pov_find_reserved_builtins(s) { (FMT_TYPE_DIRECTIVE, n) }
    else { (FMT_TYPE_DEFAULT, 1) }
}

fn rest(chars: &[char], i: usize) -> String { chars[i..].iter().collect() }

pub fn txtfmt_pov_format_line(line: &str, prev_cont: u8, tabnumber: usize) -> (Vec<u8>, u8) {
    let chars = flatten_string(line, tabnumber);
    let mut fmt = vec![0u8; chars.len()];
    let mut cont = prev_cont & FMT_CONT_ALL;
    let mut prev: u8 = b' ';
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied().unwrap_or('\0');
        if c == '\\' {
            fmt[i] = prev;
            if i + 1 < chars.len() { fmt[i + 1] = prev; i += 2; } else { i += 1; }
            continue;
        }
        if cont != 0 {
            if cont & FMT_CONT_COMMENT_C != 0 {
                if (c, next) == ('*', '/') {
                    fmt[i] = FMT_TYPE_COMMENT;
                    fmt[i + 1] = FMT_TYPE_COMMENT;
                    i += 1;
                    cont = FMT_CONT_NOP;
                } else {
                    fmt[i] = FMT_TYPE_COMMENT;
                }
            } else {
                let find = if cont & FMT_CONT_QUOTEDOUBLE != 0 { '"' } else { '\'' };
                if c == find { cont = FMT_CONT_NOP; }
                fmt[i] = FMT_TYPE_STRING;
            }
        } else if c == '/' && next == '*' {
            cont = FMT_CONT_COMMENT_C;
            fmt[i] = FMT_TYPE_COMMENT;
            fmt[i + 1] = FMT_TYPE_COMMENT;
            i += 1;
        } else if c == '/' && next == '/' {
            for f in fmt.iter_mut().skip(i) { *f = FMT_TYPE_COMMENT; }
            break;
        } else if c == '"' || c == '\'' {
            cont = if c == '"' { FMT_CONT_QUOTEDOUBLE } else { FMT_CONT_QUOTESINGLE };
            fmt[i] = FMT_TYPE_STRING;
        } else if c == ' ' {
            fmt[i] = FMT_TYPE_WHITESPACE;
        } else if (prev != FMT_TYPE_DEFAULT && text_check_digit(c))
            || (c == '.' && text_check_digit(next))
        {
            fmt[i] = FMT_TYPE_NUMERAL;
        } else if prev != FMT_TYPE_DEFAULT {
            if let Some(n) = find_literal(BOOL_LITERALS, &rest(&chars, i)) {
                for f in fmt.iter_mut().skip(i).take(n) { *f = FMT_TYPE_NUMERAL; }
                i += n - 1;
            } else if true && text_check_delim(c) {
                fmt[i] = FMT_TYPE_SYMBOL;
            } else {
                let (kind, n) = identifier_at(&rest(&chars, i));
                for f in fmt.iter_mut().skip(i).take(n) { *f = kind; }
                i += n - 1;
            }
        } else if true && text_check_delim(c) {
            fmt[i] = FMT_TYPE_SYMBOL;
        } else {
            fmt[i] = FMT_TYPE_DEFAULT;
        }
        prev = fmt[i];
        i += 1;
    }
    (fmt, cont)
}

pub fn format_lines(lines: &mut [TextLine], index: usize, do_next: bool, tabnumber: usize) {
    if index >= lines.len() { return; }
    let prev_cont = if index == 0 { 0 } else {
        lines[index - 1].format.as_ref().map(|f| f.1).unwrap_or(0)
    };
    let cont_orig = lines[index].format.as_ref().map(|f| f.1).unwrap_or(0xFF);
    let (fmt, cont) = txtfmt_pov_format_line(&lines[index].line.clone(), prev_cont, tabnumber);
    lines[index].format = Some((fmt, cont));
    if cont != cont_orig && do_next {
        format_lines(lines, index + 1, do_next, tabnumber);
    }
}

pub fn ed_text_format_register_pov() -> TextFormatType {
    debug_assert!(literals_are_sorted(KEYWORDS));
    debug_assert!(literals_are_sorted(RESERVED));
    debug_assert!(literals_are_sorted(BUILTINS));
    debug_assert!(literals_are_sorted(SPECIAL_VARS));
    debug_assert!(literals_are_sorted(BOOL_LITERALS));
    TextFormatType { extensions: &["pov", "inc", "mcr", "mac"], comment_line: "//" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers() {
        assert_eq!(txtfmt_pov_format_identifier("declare x"), FMT_TYPE_KEYWORD);
        assert_eq!(txtfmt_pov_format_identifier("sphere {"), FMT_TYPE_DIRECTIVE);
        assert_eq!(txtfmt_pov_format_identifier("pigment {"), FMT_TYPE_SPECIAL);
        assert_eq!(txtfmt_pov_format_identifier("sin(x)"), FMT_TYPE_RESERVED);
        assert_eq!(txtfmt_pov_format_identifier("declared"), FMT_TYPE_DEFAULT);
    }
    #[test]
    fn lines() {
        let (fmt, cont) = txtfmt_pov_format_line("/* a", 0, 4);
        assert_eq!(cont, FMT_CONT_COMMENT_C);
        assert!(fmt.iter().all(|&f| f == FMT_TYPE_COMMENT));
        let (_, cont) = txtfmt_pov_format_line("b */ x = 1.5 // c", cont, 4);
        assert_eq!(cont, 0);
        let (fmt, _) = txtfmt_pov_format_line("#declare on = true", 0, 4);
        assert_eq!(fmt[0], FMT_TYPE_SYMBOL);
        assert_eq!(&fmt[1..8], b"bbbbbbb");
        assert_eq!(ed_text_format_register_pov().comment_line, "//");
    }
}
