//! SVG importer: XML tree, styles/materials, transforms, path parser and
//! geometry creation into curve/spline data.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::collections::{HashMap, HashSet};
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_curve_svg/import_svg.py";
pub const ORIGINAL_LINES: u32 = 1914;
pub const STATUS: &str = "written-partial: bpy curve/material/collection creation and xml.dom.minidom replaced by plain curve data and a small XML parser; scene unit scale_length is a caller parameter";

// ---------- svg_util equivalents (local; files not module-wired) ----------
pub const UNITS: &[(&str, f64)] = &[
    ("", 1.0), ("px", 1.0), ("in", 90.0), ("mm", 90.0 / 25.4),
    ("cm", 90.0 / 2.54), ("pt", 1.25), ("pc", 15.0), ("em", 1.0),
    ("ex", 1.0), ("INVALID", 1.0),
];
pub fn srgb_to_linearrgb(c: f64) -> f64 {
    if c < 0.04045 {
        if c < 0.0 { 0.0 } else { c * (1.0 / 12.92) }
    } else {
        ((c + 0.055) * (1.0 / 1.055)).powf(2.4)
    }
}
pub fn check_points_equal(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}
fn match_number(bytes: &[u8], mut i: usize) -> Option<usize> {
    if i < bytes.len() && bytes[i] == b'-' { i += 1; }
    let int_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }
    let int_digits = i - int_start;
    let mut frac_digits = 0;
    if i < bytes.len() && bytes[i] == b'.' {
        let mut j = i + 1;
        while j < bytes.len() && bytes[j].is_ascii_digit() { j += 1; }
        frac_digits = j - i - 1;
        if int_digits > 0 || frac_digits > 0 { i = j; }
    }
    if int_digits == 0 && frac_digits == 0 { return None; }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'-' || bytes[j] == b'+') { j += 1; }
        let s = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() { j += 1; }
        if j > s { i = j; }
    }
    Some(i)
}
pub fn read_float(text: &str, start: usize) -> Result<(String, usize), String> {
    let bytes = text.as_bytes();
    let mut i = start.min(bytes.len());
    while i < bytes.len() && ((bytes[i] as char).is_whitespace() || bytes[i] == b',') { i += 1; }
    if i == bytes.len() { return Ok(("0".into(), i)); }
    match match_number(bytes, i) {
        Some(end) => Ok((text[i..end].to_string(), end)),
        None => Err(format!("Invalid float value near {}", &text[i..(i + 10).min(text.len())])),
    }
}
pub fn parse_array_of_floats(text: &str) -> Vec<f64> {
    #[derive(PartialEq)]
    enum Ev { Num(f64), Comma }
    let bytes = text.as_bytes();
    let (mut events, mut i) = (Vec::new(), 0);
    while i < bytes.len() {
        let c = bytes[i];
        if c == b',' {
            events.push(Ev::Comma);
            i += 1;
        } else if c == b'-' || c == b'.' || c.is_ascii_digit() {
            match match_number(bytes, i) {
                Some(end) => { events.push(Ev::Num(text[i..end].parse().unwrap_or(0.0))); i = end; }
                None => i += 1,
            }
        } else { i += 1; }
    }
    if events.is_empty() { return Vec::new(); }
    let (mut out, mut expect) = (Vec::new(), true);
    for ev in &events {
        match ev {
            Ev::Num(v) => { out.push(*v); expect = false; }
            Ev::Comma => { if expect { out.push(0.0); } expect = true; }
        }
    }
    if expect { out.push(0.0); }
    out
}
pub fn svg_parse_coord(coord: &str, size: f64) -> Result<f64, String> {
    let (token, last) = read_float(coord, 0)?;
    let val: f64 = token.parse().map_err(|e| format!("{e}"))?;
    let unit = coord[last..].trim();
    if unit == "%" {
        Ok(size / 100.0 * val)
    } else {
        UNITS.iter().find(|(n, _)| *n == unit).map(|(_, f)| val * f)
            .ok_or_else(|| format!("unknown unit {unit:?}"))
    }
}
pub fn svg_flip_handle(x: f64, y: f64, x1: f64, y1: f64) -> (f64, f64) {
    (x + (x - x1), y + (y - y1))
}

// ---------- affine 2D matrix ----------
/// Rows [a c e; b d f]: x' = a*x + c*y + e, y' = b*x + d*y + f.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat(pub [[f64; 3]; 2]);
impl Mat {
    pub fn identity() -> Self { Mat([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]) }
    pub fn translation(x: f64, y: f64) -> Self { Mat([[1.0, 0.0, x], [0.0, 1.0, y]]) }
    pub fn scale(x: f64, y: f64) -> Self { Mat([[x, 0.0, 0.0], [0.0, y, 0.0]]) }
    pub fn rotation(ang: f64) -> Self {
        let (c, s) = (ang.cos(), ang.sin());
        Mat([[c, -s, 0.0], [s, c, 0.0]])
    }
    pub fn mul(self, o: Mat) -> Mat {
        let (a, b) = (self.0, o.0);
        Mat([
            [a[0][0] * b[0][0] + a[0][1] * b[1][0],
             a[0][0] * b[0][1] + a[0][1] * b[1][1],
             a[0][0] * b[0][2] + a[0][1] * b[1][2] + a[0][2]],
            [a[1][0] * b[0][0] + a[1][1] * b[1][0],
             a[1][0] * b[0][1] + a[1][1] * b[1][1],
             a[1][0] * b[0][2] + a[1][1] * b[1][2] + a[1][2]],
        ])
    }
    pub fn apply(self, p: (f64, f64)) -> (f64, f64) {
        (self.0[0][0] * p.0 + self.0[0][1] * p.1 + self.0[0][2],
         self.0[1][0] * p.0 + self.0[1][1] * p.1 + self.0[1][2])
    }
    pub fn inverted(self) -> Mat {
        let [[a, c, e], [b, d, f]] = self.0;
        let det = a * d - b * c;
        Mat([[d / det, -c / det, (c * f - d * e) / det],
             [-b / det, a / det, (b * e - a * f) / det]])
    }
}

// ---------- transforms ----------
fn params_f64(params: &[&str]) -> Result<Vec<f64>, String> {
    params.iter().map(|p| p.parse::<f64>().map_err(|e| format!("{e}"))).collect()
}
pub fn svg_transform_translate(p: &[&str]) -> Result<Mat, String> {
    let v = params_f64(p)?;
    Ok(Mat::translation(v[0], if v.len() > 1 { v[1] } else { 0.0 }))
}
pub fn svg_transform_matrix(p: &[&str]) -> Result<Mat, String> {
    let v = params_f64(p)?;
    Ok(Mat([[v[0], v[2], v[4]], [v[1], v[3], v[5]]]))
}
pub fn svg_transform_scale(p: &[&str]) -> Result<Mat, String> {
    let v = params_f64(p)?;
    Ok(Mat::scale(v[0], if v.len() > 1 { v[1] } else { v[0] }))
}
pub fn svg_transform_skew_y(p: &[&str]) -> Result<Mat, String> {
    let ang = params_f64(p)?[0] * std::f64::consts::PI / 180.0;
    Ok(Mat([[1.0, 0.0, 0.0], [ang.tan(), 1.0, 0.0]]))
}
pub fn svg_transform_skew_x(p: &[&str]) -> Result<Mat, String> {
    let ang = params_f64(p)?[0] * std::f64::consts::PI / 180.0;
    Ok(Mat([[1.0, ang.tan(), 0.0], [0.0, 1.0, 0.0]]))
}
pub fn svg_transform_rotate(p: &[&str]) -> Result<Mat, String> {
    let v = params_f64(p)?;
    let ang = v[0] * std::f64::consts::PI / 180.0;
    let (cx, cy) = if v.len() >= 3 { (v[1], v[2]) } else { (0.0, 0.0) };
    let tm = Mat::translation(cx, cy);
    Ok(tm.mul(Mat::rotation(ang)).mul(tm.inverted()))
}
pub const SVG_TRANSFORMS: &[&str] = &["translate", "scale", "skewX", "skewY", "matrix", "rotate"];
pub fn svg_parse_transform(transform: &str) -> Result<Mat, String> {
    let mut m = Mat::identity();
    let bytes = transform.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i] as char).is_whitespace() { i += 1; }
        if i >= bytes.len() { break; }
        let start = i;
        while i < bytes.len() && bytes[i].is_ascii_alphabetic() { i += 1; }
        if start == i {
            return Err(format!("bad transform near {:?}", &transform[i..]));
        }
        let func = &transform[start..i];
        while i < bytes.len() && (bytes[i] as char).is_whitespace() { i += 1; }
        if i >= bytes.len() || bytes[i] != b'(' {
            return Err(format!("expected '(' after {func}"));
        }
        let close = transform[i..].find(')').map(|o| i + o)
            .ok_or_else(|| "unclosed transform".to_string())?;
        let params: Vec<&str> = transform[i + 1..close]
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty()).collect();
        let proc_mat = match func {
            "translate" => svg_transform_translate(&params)?,
            "scale" => svg_transform_scale(&params)?,
            "skewX" => svg_transform_skew_x(&params)?,
            "skewY" => svg_transform_skew_y(&params)?,
            "matrix" => svg_transform_matrix(&params)?,
            "rotate" => svg_transform_rotate(&params)?,
            _ => return Err(format!("Unknown transform function: {func}")),
        };
        m = m.mul(proc_mat);
        i = close + 1;
    }
    Ok(m)
}

// ---------- minimal XML ----------
#[derive(Clone, Debug, Default)]
pub struct XmlNode {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<XmlNode>,
}
impl XmlNode {
    pub fn get_attribute(&self, name: &str) -> &str {
        self.attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str()).unwrap_or("")
    }
}
fn xml_unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"")
        .replace("&apos;", "'").replace("&amp;", "&")
}
pub fn parse_xml(text: &str) -> Result<XmlNode, String> {
    let bytes = text.as_bytes();
    let mut pos = 0usize;
    let mut stack: Vec<XmlNode> = vec![XmlNode { tag: "#document".into(), ..Default::default() }];
    while pos < bytes.len() {
        let lt = match text[pos..].find('<') {
            Some(o) => pos + o,
            None => break,
        };
        if text[lt..].starts_with("<!--") {
            pos = text[lt..].find("-->").map(|o| lt + o + 3).ok_or("unclosed comment")?;
            continue;
        }
        if text[lt..].starts_with("<?") {
            pos = text[lt..].find("?>").map(|o| lt + o + 2).ok_or("unclosed PI")?;
            continue;
        }
        if text[lt..].starts_with("<!") {
            // DOCTYPE etc: skip to '>' honoring [ ] internal subset.
            let mut depth = 0i32;
            let mut i = lt;
            while i < bytes.len() {
                match bytes[i] {
                    b'[' => depth += 1,
                    b']' => depth -= 1,
                    b'>' if depth <= 0 => break,
                    _ => {}
                }
                i += 1;
            }
            pos = i + 1;
            continue;
        }
        // Find closing '>' outside quotes.
        let mut i = lt + 1;
        let mut quote = 0u8;
        while i < bytes.len() {
            let c = bytes[i];
            if quote != 0 {
                if c == quote { quote = 0; }
            } else if c == b'"' || c == b'\'' {
                quote = c;
            } else if c == b'>' {
                break;
            }
            i += 1;
        }
        if i >= bytes.len() {
            return Err("unclosed tag".into());
        }
        let inside = &text[lt + 1..i];
        pos = i + 1;
        if let Some(name) = inside.strip_prefix('/') {
            let name = name.trim();
            if stack.len() <= 1 {
                return Err(format!("unexpected closing tag {name}"));
            }
            let node = stack.pop().unwrap();
            if node.tag != name {
                return Err(format!("mismatched closing tag {name} for {}", node.tag));
            }
            stack.last_mut().unwrap().children.push(node);
            continue;
        }
        let self_closing = inside.trim_end().ends_with('/');
        let inside = if self_closing { inside.trim_end().trim_end_matches('/') } else { inside };
        let mut parts = inside.splitn(2, |c: char| c.is_whitespace());
        let tag = parts.next().unwrap_or("").to_string();
        let rest = parts.next().unwrap_or("");
        let mut attrs = Vec::new();
        let rb = rest.as_bytes();
        let mut j = 0;
        while j < rb.len() {
            while j < rb.len() && (rb[j] as char).is_whitespace() { j += 1; }
            if j >= rb.len() { break; }
            let start = j;
            while j < rb.len() && rb[j] != b'=' && !(rb[j] as char).is_whitespace() { j += 1; }
            let name = &rest[start..j];
            while j < rb.len() && (rb[j] as char).is_whitespace() { j += 1; }
            let mut value = String::new();
            if j < rb.len() && rb[j] == b'=' {
                j += 1;
                while j < rb.len() && (rb[j] as char).is_whitespace() { j += 1; }
                if j < rb.len() && (rb[j] == b'"' || rb[j] == b'\'') {
                    let q = rb[j];
                    j += 1;
                    let vs = j;
                    while j < rb.len() && rb[j] != q { j += 1; }
                    value = xml_unescape(&rest[vs..j]);
                    j += 1;
                }
            }
            if !name.is_empty() {
                attrs.push((name.to_string(), value));
            }
        }
        let node = XmlNode { tag, attrs, children: Vec::new() };
        if self_closing {
            stack.last_mut().unwrap().children.push(node);
        } else {
            stack.push(node);
        }
    }
    if stack.len() != 1 {
        return Err("unclosed elements".into());
    }
    Ok(stack.pop().unwrap())
}

// ---------- materials / styles ----------
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub name: String,
    /// BSDF diffuse color (alpha 0 as set upstream) and diffuse_color (alpha 1).
    pub bsdf_color: [f64; 4],
    pub diffuse_color: [f64; 4],
}
#[derive(Clone, Debug, Default)]
pub struct Styles {
    pub use_fill: Option<bool>,
    pub fill: Option<Material>,
}
pub fn svg_empty_styles() -> Styles { Styles::default() }

/// Named colors needed by material lookup are resolved through the full
/// table in svg_colors; a compact lookup is injected by the caller via
/// `named_color` so this file stays self-contained. The default loader
/// uses `builtin_named_color` below (common subset is NOT used: unknown
/// names return None exactly like a missing table entry).
pub fn svg_get_material(
    color_in: &str,
    materials: &mut HashMap<String, Material>,
    do_colormanage: bool,
    named_color: &dyn Fn(&str) -> Option<(u8, u8, u8)>,
) -> Option<Material> {
    let mut color = color_in.to_string();
    let diff: (f64, f64, f64);
    if let Some(hex) = color.strip_prefix('#') {
        let mut hex = hex.to_string();
        if hex.len() == 3 {
            hex = hex.chars().flat_map(|c| [c, c]).collect();
        }
        if hex.len() < 6 {
            return None;
        }
        diff = (
            u8::from_str_radix(&hex[0..2], 16).ok()? as f64,
            u8::from_str_radix(&hex[2..4], 16).ok()? as f64,
            u8::from_str_radix(&hex[4..6], 16).ok()? as f64,
        );
        color = hex;
    } else if let Some((r, g, b)) = named_color(&color) {
        diff = (r as f64, g as f64, b as f64);
    } else if let Some(rgb) = parse_rgb_func(&color) {
        diff = rgb;
    } else {
        return None;
    }
    let mut diffuse = [diff.0 / 255.0, diff.1 / 255.0, diff.2 / 255.0];
    if do_colormanage {
        for c in &mut diffuse {
            *c = srgb_to_linearrgb(*c);
        }
    }
    if let Some(mat) = materials.get(&color) {
        return Some(mat.clone());
    }
    let mat = Material {
        name: "SVGMat".into(),
        bsdf_color: [diffuse[0], diffuse[1], diffuse[2], 0.0],
        diffuse_color: [diffuse[0], diffuse[1], diffuse[2], 1.0],
    };
    materials.insert(color, mat.clone());
    Some(mat)
}
fn parse_rgb_func(color: &str) -> Option<(f64, f64, f64)> {
    let s = color.trim();
    let inner = s.strip_prefix("rgb")?.trim_start().strip_prefix('(')?.strip_suffix(')')?;
    let parts: Vec<&str> = inner.split(',').collect();
    if parts.len() != 3 {
        return None;
    }
    // Original regex: \d+ , \d+ ,(\d+) with spaces only where shown;
    // accept trimmed digits for all three.
    let mut vals = [0.0; 3];
    for (i, p) in parts.iter().enumerate() {
        let p = p.trim();
        if p.is_empty() || !p.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        vals[i] = p.parse().ok()?;
    }
    Some((vals[0], vals[1], vals[2]))
}

/// Full named-color table (147 entries, same data as svg_colors).
pub fn builtin_named_color(name: &str) -> Option<(u8, u8, u8)> {
    match name {
        "aliceblue" => Some((240, 248, 255)),
        "antiquewhite" => Some((250, 235, 215)),
        "aqua" => Some((0, 255, 255)),
        "aquamarine" => Some((127, 255, 212)),
        "azure" => Some((240, 255, 255)),
        "beige" => Some((245, 245, 220)),
        "bisque" => Some((255, 228, 196)),
        "black" => Some((0, 0, 0)),
        "blanchedalmond" => Some((255, 235, 205)),
        "blue" => Some((0, 0, 255)),
        "blueviolet" => Some((138, 43, 226)),
        "brown" => Some((165, 42, 42)),
        "burlywood" => Some((222, 184, 135)),
        "cadetblue" => Some((95, 158, 160)),
        "chartreuse" => Some((127, 255, 0)),
        "chocolate" => Some((210, 105, 30)),
        "coral" => Some((255, 127, 80)),
        "cornflowerblue" => Some((100, 149, 237)),
        "cornsilk" => Some((255, 248, 220)),
        "crimson" => Some((220, 20, 60)),
        "cyan" => Some((0, 255, 255)),
        "darkblue" => Some((0, 0, 139)),
        "darkcyan" => Some((0, 139, 139)),
        "darkgoldenrod" => Some((184, 134, 11)),
        "darkgray" => Some((169, 169, 169)),
        "darkgreen" => Some((0, 100, 0)),
        "darkgrey" => Some((169, 169, 169)),
        "darkkhaki" => Some((189, 183, 107)),
        "darkmagenta" => Some((139, 0, 139)),
        "darkolivegreen" => Some((85, 107, 47)),
        "darkorange" => Some((255, 140, 0)),
        "darkorchid" => Some((153, 50, 204)),
        "darkred" => Some((139, 0, 0)),
        "darksalmon" => Some((233, 150, 122)),
        "darkseagreen" => Some((143, 188, 143)),
        "darkslateblue" => Some((72, 61, 139)),
        "darkslategray" => Some((47, 79, 79)),
        "darkslategrey" => Some((47, 79, 79)),
        "darkturquoise" => Some((0, 206, 209)),
        "darkviolet" => Some((148, 0, 211)),
        "deeppink" => Some((255, 20, 147)),
        "deepskyblue" => Some((0, 191, 255)),
        "dimgray" => Some((105, 105, 105)),
        "dimgrey" => Some((105, 105, 105)),
        "dodgerblue" => Some((30, 144, 255)),
        "firebrick" => Some((178, 34, 34)),
        "floralwhite" => Some((255, 250, 240)),
        "forestgreen" => Some((34, 139, 34)),
        "fuchsia" => Some((255, 0, 255)),
        "gainsboro" => Some((220, 220, 220)),
        "ghostwhite" => Some((248, 248, 255)),
        "gold" => Some((255, 215, 0)),
        "goldenrod" => Some((218, 165, 32)),
        "gray" => Some((128, 128, 128)),
        "grey" => Some((128, 128, 128)),
        "green" => Some((0, 128, 0)),
        "greenyellow" => Some((173, 255, 47)),
        "honeydew" => Some((240, 255, 240)),
        "hotpink" => Some((255, 105, 180)),
        "indianred" => Some((205, 92, 92)),
        "indigo" => Some((75, 0, 130)),
        "ivory" => Some((255, 255, 240)),
        "khaki" => Some((240, 230, 140)),
        "lavender" => Some((230, 230, 250)),
        "lavenderblush" => Some((255, 240, 245)),
        "lawngreen" => Some((124, 252, 0)),
        "lemonchiffon" => Some((255, 250, 205)),
        "lightblue" => Some((173, 216, 230)),
        "lightcoral" => Some((240, 128, 128)),
        "lightcyan" => Some((224, 255, 255)),
        "lightgoldenrodyellow" => Some((250, 250, 210)),
        "lightgray" => Some((211, 211, 211)),
        "lightgreen" => Some((144, 238, 144)),
        "lightgrey" => Some((211, 211, 211)),
        "lightpink" => Some((255, 182, 193)),
        "lightsalmon" => Some((255, 160, 122)),
        "lightseagreen" => Some((32, 178, 170)),
        "lightskyblue" => Some((135, 206, 250)),
        "lightslategray" => Some((119, 136, 153)),
        "lightslategrey" => Some((119, 136, 153)),
        "lightsteelblue" => Some((176, 196, 222)),
        "lightyellow" => Some((255, 255, 224)),
        "lime" => Some((0, 255, 0)),
        "limegreen" => Some((50, 205, 50)),
        "linen" => Some((250, 240, 230)),
        "magenta" => Some((255, 0, 255)),
        "maroon" => Some((128, 0, 0)),
        "mediumaquamarine" => Some((102, 205, 170)),
        "mediumblue" => Some((0, 0, 205)),
        "mediumorchid" => Some((186, 85, 211)),
        "mediumpurple" => Some((147, 112, 219)),
        "mediumseagreen" => Some((60, 179, 113)),
        "mediumslateblue" => Some((123, 104, 238)),
        "mediumspringgreen" => Some((0, 250, 154)),
        "mediumturquoise" => Some((72, 209, 204)),
        "mediumvioletred" => Some((199, 21, 133)),
        "midnightblue" => Some((25, 25, 112)),
        "mintcream" => Some((245, 255, 250)),
        "mistyrose" => Some((255, 228, 225)),
        "moccasin" => Some((255, 228, 181)),
        "navajowhite" => Some((255, 222, 173)),
        "navy" => Some((0, 0, 128)),
        "oldlace" => Some((253, 245, 230)),
        "olive" => Some((128, 128, 0)),
        "olivedrab" => Some((107, 142, 35)),
        "orange" => Some((255, 165, 0)),
        "orangered" => Some((255, 69, 0)),
        "orchid" => Some((218, 112, 214)),
        "palegoldenrod" => Some((238, 232, 170)),
        "palegreen" => Some((152, 251, 152)),
        "paleturquoise" => Some((175, 238, 238)),
        "palevioletred" => Some((219, 112, 147)),
        "papayawhip" => Some((255, 239, 213)),
        "peachpuff" => Some((255, 218, 185)),
        "peru" => Some((205, 133, 63)),
        "pink" => Some((255, 192, 203)),
        "plum" => Some((221, 160, 221)),
        "powderblue" => Some((176, 224, 230)),
        "purple" => Some((128, 0, 128)),
        "red" => Some((255, 0, 0)),
        "rosybrown" => Some((188, 143, 143)),
        "royalblue" => Some((65, 105, 225)),
        "saddlebrown" => Some((139, 69, 19)),
        "salmon" => Some((250, 128, 114)),
        "sandybrown" => Some((244, 164, 96)),
        "seagreen" => Some((46, 139, 87)),
        "seashell" => Some((255, 245, 238)),
        "sienna" => Some((160, 82, 45)),
        "silver" => Some((192, 192, 192)),
        "skyblue" => Some((135, 206, 235)),
        "slateblue" => Some((106, 90, 205)),
        "slategray" => Some((112, 128, 144)),
        "slategrey" => Some((112, 128, 144)),
        "snow" => Some((255, 250, 250)),
        "springgreen" => Some((0, 255, 127)),
        "steelblue" => Some((70, 130, 180)),
        "tan" => Some((210, 180, 140)),
        "teal" => Some((0, 128, 128)),
        "thistle" => Some((216, 191, 216)),
        "tomato" => Some((255, 99, 71)),
        "turquoise" => Some((64, 224, 208)),
        "violet" => Some((238, 130, 238)),
        "wheat" => Some((245, 222, 179)),
        "white" => Some((255, 255, 255)),
        "whitesmoke" => Some((245, 245, 245)),
        "yellow" => Some((255, 255, 0)),
        "yellowgreen" => Some((154, 205, 50)),
        _ => None,
    }
}

// ---------- path data ----------
#[derive(Clone, Debug, PartialEq)]
pub enum Token { Cmd(char), Num(String) }
pub struct SvgPathData {
    data: Vec<Token>,
    index: usize,
}
impl SvgPathData {
    pub fn new(d: &str) -> Result<Self, String> {
        let commands = ['m', 'l', 'h', 'v', 'c', 's', 'q', 't', 'a', 'z'];
        let mut tokens = Vec::new();
        let mut current_command = '\0';
        let mut arg_index = 0usize;
        let bytes = d.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let c = bytes[i] as char;
            if c == ' ' || c == ',' || c == '\t' {
                // separator
            } else if commands.contains(&c.to_ascii_lowercase()) {
                tokens.push(Token::Cmd(c));
                current_command = c;
                arg_index = 1;
            } else if c == '-' || c == '.' || c.is_ascii_digit() {
                // Arc flags (args 4 and 5) may be unseparated single digits.
                let (token, last) = if current_command.to_ascii_lowercase() == 'a'
                    && matches!(arg_index % 7, 4 | 5)
                {
                    (c.to_string(), i + 1)
                } else {
                    read_float(d, i)?
                };
                arg_index += 1;
                tokens.push(Token::Num(token));
                i += (last - i).saturating_sub(1);
            }
            i += 1;
        }
        Ok(Self { data: tokens, index: 0 })
    }
    pub fn eof(&self) -> bool { self.index >= self.data.len() }
    pub fn cur(&self) -> Option<&Token> { self.data.get(self.index) }
    pub fn lookup_next(&self) -> Option<&Token> { self.cur() }
    pub fn next(&mut self) -> Option<Token> {
        let t = self.data.get(self.index).cloned();
        if t.is_some() { self.index += 1; }
        t
    }
    pub fn next_coord(&mut self) -> Option<f64> {
        match self.next() {
            Some(Token::Num(s)) => s.parse().ok(),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Vector, Free }
#[derive(Clone, Debug)]
pub struct BezierPoint {
    pub x: f64, pub y: f64,
    pub handle_left: Option<(f64, f64)>, pub handle_left_type: HandleType,
    pub handle_right: Option<(f64, f64)>, pub handle_right_type: HandleType,
}
#[derive(Clone, Debug, Default)]
pub struct Spline {
    pub points: Vec<BezierPoint>,
    pub closed: bool,
}

pub struct SvgPathParser {
    data: SvgPathData,
    point: Option<(f64, f64)>,
    handle: Option<(f64, f64)>,
    splines: Vec<Spline>,
    spline: Option<usize>,
    use_fill: bool,
}
impl SvgPathParser {
    pub fn new(d: &str, use_fill: bool) -> Result<Self, String> {
        Ok(Self { data: SvgPathData::new(d)?, point: None, handle: None,
                  splines: Vec::new(), spline: None, use_fill })
    }
    fn get_coord_pair(&mut self, relative: bool, point: Option<(f64, f64)>) -> (f64, f64) {
        let mut x = self.data.next_coord().unwrap_or(0.0);
        let mut y = self.data.next_coord().unwrap_or(0.0);
        if relative {
            if let Some(p) = point {
                x += p.0;
                y += p.1;
            }
        }
        (x, y)
    }
    fn append_point(&mut self, x: f64, y: f64,
                    mut handle_left: Option<(f64, f64)>, mut handle_left_type: HandleType,
                    handle_right: Option<(f64, f64)>, handle_right_type: HandleType) {
        if self.spline.is_none() {
            self.splines.push(Spline::default());
            self.spline = Some(self.splines.len() - 1);
        }
        let si = self.spline.unwrap();
        if !self.splines[si].points.is_empty() {
            let first = self.splines[si].points[0].clone();
            if check_points_equal((first.x, first.y), (x, y)) {
                if handle_left.is_some() {
                    self.splines[si].points[0].handle_left = handle_left;
                    self.splines[si].points[0].handle_left_type = HandleType::Free;
                }
                if handle_left_type != HandleType::Vector {
                    self.splines[si].points[0].handle_left_type = handle_left_type;
                }
                let next_is_move = matches!(self.data.lookup_next(),
                    Some(Token::Cmd(c)) if c.to_ascii_lowercase() == 'm');
                if self.data.eof() || next_is_move {
                    self.splines[si].closed = true;
                }
                return;
            }
            let last = self.splines[si].points.last_mut().unwrap();
            if last.handle_right_type == HandleType::Vector && handle_left_type == HandleType::Free {
                last.handle_right = Some((last.x, last.y));
                last.handle_right_type = HandleType::Free;
            }
            if last.handle_right_type == HandleType::Free && handle_left_type == HandleType::Vector {
                handle_left = Some((x, y));
                handle_left_type = HandleType::Free;
            }
        }
        self.splines[si].points.push(BezierPoint {
            x, y, handle_left, handle_left_type, handle_right, handle_right_type,
        });
    }
    fn update_handle(&mut self, handle: Option<(f64, f64)>, handle_type: Option<HandleType>) {
        if let Some(si) = self.spline {
            if let Some(point) = self.splines[si].points.last_mut() {
                if let Some(t) = handle_type { point.handle_right_type = t; }
                if handle.is_some() { point.handle_right = handle; }
            }
        }
    }
    fn at_number(&self) -> bool { matches!(self.data.cur(), Some(Token::Num(_))) }

    fn path_move_to(&mut self, code: char) {
        let relative = code.is_lowercase();
        let (x, y) = self.get_coord_pair(relative, self.point);
        self.spline = None;
        self.point = Some((x, y));
        while self.at_number() {
            let (x, y) = self.get_coord_pair(relative, self.point);
            if self.spline.is_none() {
                let p = self.point.unwrap();
                self.append_point(p.0, p.1, None, HandleType::Vector, None, HandleType::Vector);
            }
            self.append_point(x, y, None, HandleType::Vector, None, HandleType::Vector);
            self.point = Some((x, y));
        }
        self.handle = None;
    }
    fn path_line_to(&mut self, code: char) {
        let c = code.to_ascii_lowercase();
        while self.at_number() {
            let p = self.point.unwrap_or((0.0, 0.0));
            let (mut x, mut y);
            if c == 'l' {
                let pair = self.get_coord_pair(code == 'l', self.point);
                x = pair.0; y = pair.1;
            } else if c == 'h' {
                x = self.data.next_coord().unwrap_or(0.0);
                y = p.1;
            } else {
                x = p.0;
                y = self.data.next_coord().unwrap_or(0.0);
            }
            if code == 'h' { x += p.0; }
            if code == 'v' { y += p.1; }
            if self.spline.is_none() {
                self.append_point(p.0, p.1, None, HandleType::Vector, None, HandleType::Vector);
            }
            self.append_point(x, y, None, HandleType::Vector, None, HandleType::Vector);
            self.point = Some((x, y));
        }
        self.handle = None;
    }
    fn path_curve_to_cs(&mut self, code: char) {
        let c = code.to_ascii_lowercase();
        while self.at_number() {
            let p = self.point.unwrap_or((0.0, 0.0));
            let (x1, y1);
            let (x2, y2);
            if c == 'c' {
                let a = self.get_coord_pair(code.is_lowercase(), self.point);
                x1 = a.0; y1 = a.1;
                let b = self.get_coord_pair(code.is_lowercase(), self.point);
                x2 = b.0; y2 = b.1;
            } else {
                let a = match self.handle {
                    Some(h) => svg_flip_handle(p.0, p.1, h.0, h.1),
                    None => p,
                };
                x1 = a.0; y1 = a.1;
                let b = self.get_coord_pair(code.is_lowercase(), self.point);
                x2 = b.0; y2 = b.1;
            }
            let (x, y) = self.get_coord_pair(code.is_lowercase(), self.point);
            if self.spline.is_none() {
                self.append_point(p.0, p.1, Some(p), HandleType::Free,
                                  Some((x1, y1)), HandleType::Free);
            } else {
                self.update_handle(Some((x1, y1)), Some(HandleType::Free));
            }
            self.append_point(x, y, Some((x2, y2)), HandleType::Free,
                              Some((x, y)), HandleType::Free);
            self.point = Some((x, y));
            self.handle = Some((x2, y2));
        }
    }
    fn path_curve_to_qt(&mut self, code: char) {
        let c = code.to_ascii_lowercase();
        while self.at_number() {
            let p = self.point.unwrap_or((0.0, 0.0));
            let (x1, y1) = if c == 'q' {
                self.get_coord_pair(code.is_lowercase(), self.point)
            } else {
                match self.handle {
                    Some(h) => svg_flip_handle(p.0, p.1, h.0, h.1),
                    None => p,
                }
            };
            let (x, y) = self.get_coord_pair(code.is_lowercase(), self.point);
            if !check_points_equal((x, y), p) {
                if self.spline.is_none() {
                    self.append_point(p.0, p.1, Some(p), HandleType::Free,
                                      Some(p), HandleType::Free);
                }
                self.append_point(x, y, Some((x1, y1)), HandleType::Free,
                                  Some((x, y)), HandleType::Free);
            }
            self.point = Some((x, y));
            self.handle = Some((x1, y1));
        }
    }
    fn calc_arc(&mut self, mut rx: f64, mut ry: f64, ang: f64, fa: f64, fs: f64, x: f64, y: f64) {
        use std::f64::consts::PI;
        let (cpx, cpy) = self.point.unwrap_or((0.0, 0.0));
        rx = rx.abs();
        ry = ry.abs();
        // Upstream quirk preserved: the x term (rpx) never contributes.
        let py = ((ang.cos() * (cpy - y) - ang.sin() * (cpx - x)) * 0.5).abs().powf(2.0);
        let mut rpy = 0.0;
        if ry.abs() > 0.0 {
            rpy = py / ry.powf(2.0);
        }
        let pl = rpy;
        if pl > 1.0 {
            let pl = pl.sqrt();
            rx *= pl;
            ry *= pl;
        }
        let (mut carx, mut sarx, mut cary, mut sary) = (0.0, 0.0, 0.0, 0.0);
        if rx.abs() > 0.0 {
            carx = ang.cos() / rx;
            sarx = ang.sin() / rx;
        }
        if ry.abs() > 0.0 {
            cary = ang.cos() / ry;
            sary = ang.sin() / ry;
        }
        let x0 = carx * cpx + sarx * cpy;
        let y0 = -sary * cpx + cary * cpy;
        let x1 = carx * x + sarx * y;
        let y1 = -sary * x + cary * y;
        let d = (x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0);
        let mut sq = if d.abs() > 0.0 { 1.0 / d - 0.25 } else { -0.25 };
        if sq < 0.0 { sq = 0.0; }
        let mut sf = sq.sqrt();
        if fs == fa { sf = -sf; }
        let xc = 0.5 * (x0 + x1) - sf * (y1 - y0);
        let yc = 0.5 * (y0 + y1) + sf * (x1 - x0);
        let ang_0 = (y0 - yc).atan2(x0 - xc);
        let ang_1 = (y1 - yc).atan2(x1 - xc);
        let mut ang_arc = ang_1 - ang_0;
        if ang_arc < 0.0 && fs == 1.0 {
            ang_arc += 2.0 * PI;
        } else if ang_arc > 0.0 && fs == 0.0 {
            ang_arc -= 2.0 * PI;
        }
        let n_segs = (ang_arc * 2.0 / (PI * 0.5 + 0.001)).abs().ceil() as i32;
        if self.spline.is_none() {
            self.append_point(cpx, cpy, Some((cpx, cpy)), HandleType::Free,
                              Some((cpx, cpy)), HandleType::Free);
        }
        for i in 0..n_segs {
            let ang0 = ang_0 + i as f64 * ang_arc / n_segs as f64;
            let ang1 = ang_0 + (i + 1) as f64 * ang_arc / n_segs as f64;
            let ang_demi = 0.25 * (ang1 - ang0);
            let t = 2.66666 * ang_demi.sin() * ang_demi.sin() / (ang_demi * 2.0).sin();
            let x1 = xc + ang0.cos() - t * ang0.sin();
            let y1 = yc + ang0.sin() + t * ang0.cos();
            let x2 = xc + ang1.cos();
            let y2 = yc + ang1.sin();
            let x3 = x2 + t * ang1.sin();
            let y3 = y2 - t * ang1.cos();
            let coord1 = (ang.cos() * rx * x1 - ang.sin() * ry * y1,
                          ang.sin() * rx * x1 + ang.cos() * ry * y1);
            let coord2 = (ang.cos() * rx * x3 - ang.sin() * ry * y3,
                          ang.sin() * rx * x3 + ang.cos() * ry * y3);
            let coord3 = (ang.cos() * rx * x2 - ang.sin() * ry * y2,
                          ang.sin() * rx * x2 + ang.cos() * ry * y2);
            self.update_handle(Some(coord1), Some(HandleType::Free));
            self.append_point(coord3.0, coord3.1, Some(coord2), HandleType::Free,
                              Some(coord3), HandleType::Free);
        }
    }
    fn path_curve_to_a(&mut self, code: char) {
        while self.at_number() {
            let rx = self.data.next_coord().unwrap_or(0.0);
            let ry = self.data.next_coord().unwrap_or(0.0);
            let ang = self.data.next_coord().unwrap_or(0.0) / 180.0 * std::f64::consts::PI;
            let fa = self.data.next_coord().unwrap_or(0.0);
            let fs = self.data.next_coord().unwrap_or(0.0);
            let (x, y) = self.get_coord_pair(code.is_lowercase(), self.point);
            self.calc_arc(rx, ry, ang, fa, fs, x, y);
            self.point = Some((x, y));
            self.handle = None;
        }
    }
    fn path_close(&mut self) {
        if let Some(si) = self.spline {
            self.splines[si].closed = true;
            if let Some(first) = self.splines[si].points.first() {
                self.point = Some((first.x, first.y));
            }
        }
    }
    fn path_close_implicitly(&mut self) {
        if let Some(si) = self.spline {
            self.splines[si].closed = true;
        }
    }
    pub fn parse(&mut self) -> Result<(), String> {
        let mut closed = false;
        while !self.data.eof() {
            let code = match self.data.next() {
                Some(Token::Cmd(c)) => c,
                other => return Err(format!("Unknown path command: {other:?}")),
            };
            closed = code == 'Z' || code == 'z';
            if (code == 'M' || code == 'm') && self.use_fill && !closed {
                self.path_close_implicitly();
            }
            match code {
                'M' | 'm' => self.path_move_to(code),
                'L' | 'l' | 'H' | 'h' | 'V' | 'v' => self.path_line_to(code),
                'C' | 'c' | 'S' | 's' => self.path_curve_to_cs(code),
                'Q' | 'q' | 'T' | 't' => self.path_curve_to_qt(code),
                'A' | 'a' => self.path_curve_to_a(code),
                'Z' | 'z' => self.path_close(),
                _ => return Err(format!("Unknown path command: {code}")),
            }
        }
        if self.use_fill && !closed {
            self.path_close_implicitly();
        }
        Ok(())
    }
    pub fn get_splines(self) -> Vec<Spline> { self.splines }
}

// ---------- geometry tree ----------
#[derive(Clone, Debug)]
pub struct Curve {
    pub name: String,
    pub dimensions: &'static str, // "2D" filled, "3D" otherwise
    pub fill_mode: Option<&'static str>,
    pub materials: Vec<Material>,
    pub splines: Vec<Spline>,
}
impl Curve {
    fn new() -> Self {
        Self { name: "Curve".into(), dimensions: "3D", fill_mode: None,
               materials: Vec::new(), splines: Vec::new() }
    }
}

pub struct Context {
    pub defines: HashMap<String, Geom>,
    pub rects: Vec<(f64, f64)>,
    pub matrix_stack: Vec<Mat>,
    pub matrix: Mat,
    pub materials: HashMap<String, Material>,
    pub styles: Vec<Option<Styles>>,
    pub do_colormanage: bool,
    pub scale_length: f64,
    pub curves: Vec<Curve>,
    creating: HashSet<String>,
}
impl Context {
    fn rect(&self) -> (f64, f64) { *self.rects.last().unwrap_or(&(0.0, 0.0)) }
    fn push_rect(&mut self, rect: (f64, f64)) { self.rects.push(rect); }
    fn pop_rect(&mut self) { self.rects.pop(); }
    fn push_matrix(&mut self, m: Mat) {
        self.matrix_stack.push(self.matrix);
        self.matrix = self.matrix.mul(m);
    }
    fn pop_matrix(&mut self) {
        self.matrix = self.matrix_stack.pop().unwrap_or_else(Mat::identity);
    }
    fn push_style(&mut self, style: Option<Styles>) { self.styles.push(style); }
    fn pop_style(&mut self) { self.styles.pop(); }
    fn style(&self) -> Option<&Styles> { self.styles.last().and_then(|s| s.as_ref()) }
    fn transform_coord(&self, p: (f64, f64)) -> (f64, f64) { self.matrix.apply(p) }
}

pub fn svg_rect_from_node(node: &XmlNode, ctx: &Context) -> Result<(f64, f64), String> {
    let (mut w, mut h) = ctx.rect();
    let view_box = node.get_attribute("viewBox");
    if !view_box.is_empty() {
        let vb: Vec<&str> = view_box.split(|c: char| c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty()).collect();
        w = svg_parse_coord(vb[2], w)?;
        h = svg_parse_coord(vb[3], h)?;
    } else {
        if !node.get_attribute("width").is_empty() {
            w = svg_parse_coord(node.get_attribute("width"), w)?;
        }
        if !node.get_attribute("height").is_empty() {
            h = svg_parse_coord(node.get_attribute("height"), h)?;
        }
    }
    Ok((w, h))
}

pub fn svg_matrix_from_node(node: &XmlNode, ctx: &Context) -> Result<Mat, String> {
    let tag = node.tag.to_ascii_lowercase();
    let tags = ["svg:svg", "svg:use", "svg:symbol"];
    if !tags.contains(&tag.as_str()) && !tags.contains(&format!("svg:{tag}").as_str()) {
        return Ok(Mat::identity());
    }
    let rect = ctx.rect();
    let has_user_coordinate = ctx.rects.len() > 1;
    let attr_or = |name: &str, default: String| {
        let v = node.get_attribute(name);
        if v.is_empty() { default } else { v.to_string() }
    };
    let x = svg_parse_coord(&attr_or("x", "0".into()), rect.0)?;
    let y = svg_parse_coord(&attr_or("y", "0".into()), rect.1)?;
    let mut w = svg_parse_coord(&attr_or("width", rect.0.to_string()), rect.0)?;
    let mut h = svg_parse_coord(&attr_or("height", rect.1.to_string()), rect.1)?;
    let mut m = Mat::translation(x, y);
    if has_user_coordinate && rect.0 != 0.0 && rect.1 != 0.0 {
        m = m.mul(Mat::scale(w / rect.0, 1.0));
        m = m.mul(Mat::scale(1.0, h / rect.1));
    }
    let view_box = node.get_attribute("viewBox");
    if !view_box.is_empty() {
        let vb: Vec<&str> = view_box.split(|c: char| c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty()).collect();
        let vx = svg_parse_coord(vb[0], w)?;
        let vy = svg_parse_coord(vb[1], h)?;
        let vw = svg_parse_coord(vb[2], w)?;
        let vh = svg_parse_coord(vb[3], h)?;
        if vw == 0.0 || vh == 0.0 {
            return Ok(m);
        }
        let scale;
        if has_user_coordinate || (w != 0.0 && h != 0.0) {
            scale = (w / vw).min(h / vh);
        } else {
            scale = 1.0;
            w = vw;
            h = vh;
        }
        let tx = (w - vw * scale) / 2.0;
        let ty = (h - vh * scale) / 2.0;
        m = m.mul(Mat::translation(tx, ty));
        m = m.mul(Mat::translation(-vx, -vy));
        m = m.mul(Mat::scale(scale, 1.0));
        m = m.mul(Mat::scale(1.0, scale));
    }
    Ok(m)
}

pub fn svg_parse_styles(node: &XmlNode, ctx: &mut Context) -> Styles {
    let mut styles = svg_empty_styles();
    let style = node.get_attribute("style");
    if !style.is_empty() {
        for elem in style.split(';') {
            let s: Vec<&str> = elem.split(':').collect();
            if s.len() != 2 {
                continue;
            }
            let name = s[0].trim().to_ascii_lowercase();
            let val = s[1].trim();
            if name == "fill" {
                let val = val.to_ascii_lowercase();
                if val == "none" {
                    styles.use_fill = Some(false);
                } else {
                    styles.use_fill = Some(true);
                    styles.fill = svg_get_material(&val, &mut ctx.materials,
                                                   ctx.do_colormanage, &builtin_named_color);
                }
            }
        }
        if styles.use_fill.is_none() {
            styles.use_fill = Some(true);
            styles.fill = svg_get_material("#000", &mut ctx.materials,
                                           ctx.do_colormanage, &builtin_named_color);
        }
        return styles;
    }
    if styles.use_fill.is_none() {
        let fill = node.get_attribute("fill");
        if !fill.is_empty() {
            let fill = fill.to_ascii_lowercase();
            if fill == "none" {
                styles.use_fill = Some(false);
            } else {
                styles.use_fill = Some(true);
                styles.fill = svg_get_material(&fill, &mut ctx.materials,
                                               ctx.do_colormanage, &builtin_named_color);
            }
        }
    }
    if styles.use_fill.is_none() {
        if let Some(parent) = ctx.style().cloned() {
            styles = parent;
        }
    }
    if styles.use_fill.is_none() {
        styles.use_fill = Some(true);
        styles.fill = svg_get_material("#000", &mut ctx.materials,
                                       ctx.do_colormanage, &builtin_named_color);
    }
    styles
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GeomKind { Svg, Path, Defs, Symbol, Use, Rect, Ellipse, Circle, Line, Polyline, Polygon, G, Container }

#[derive(Clone, Debug)]
pub struct Geom {
    pub kind: GeomKind,
    pub node: XmlNode,
    pub children: Vec<Geom>,
    pub styles: Styles,
    pub splines: Vec<Spline>,          // path
    pub rect: [String; 4],             // rect x/y/w/h (raw, % resolved later)
    pub radius: (String, String),      // rect rx/ry
    pub ellipse: [String; 4],          // cx/cy/rx/ry
    pub line: [String; 4],             // x1/y1/x2/y2
    pub points: Vec<(f64, f64)>,       // poly
    pub closed: bool,                  // polygon
}
impl Geom {
    fn new(kind: GeomKind, node: XmlNode) -> Self {
        Self { kind, node, children: Vec::new(), styles: svg_empty_styles(),
               splines: Vec::new(), rect: Default::default(), radius: Default::default(),
               ellipse: Default::default(), line: Default::default(),
               points: Vec::new(), closed: kind == GeomKind::Polygon }
    }
    fn transform_matrix(&self) -> Result<Option<Mat>, String> {
        let t = self.node.get_attribute("transform");
        if t.is_empty() { Ok(None) } else { Ok(Some(svg_parse_transform(t)?)) }
    }
    pub fn create_geom(&self, ctx: &mut Context, instancing: bool) -> Result<(), String> {
        // Cycle guard for USE references (keyed by node id/tag).
        let key = format!("{}#{}", self.node.tag, self.node.get_attribute("id"));
        if ctx.creating.contains(&key) && self.kind == GeomKind::Use {
            return Ok(());
        }
        ctx.creating.insert(key.clone());
        let matrix = self.transform_matrix()?;
        if let Some(m) = matrix {
            ctx.push_matrix(m);
        }
        let result = self.do_create_geom(ctx, instancing);
        if matrix.is_some() {
            ctx.pop_matrix();
        }
        ctx.creating.remove(&key);
        result
    }
    fn make_curve(&self, ctx: &Context, filled: bool) -> Curve {
        let mut curve = Curve::new();
        let id = self.node.get_attribute("id");
        if !id.is_empty() {
            curve.name = id.to_string();
        }
        if filled {
            curve.dimensions = "2D";
            curve.fill_mode = Some("BOTH");
            if let Some(mat) = &self.styles.fill {
                curve.materials.push(mat.clone());
            }
        }
        let _ = ctx;
        curve
    }
    fn do_create_geom(&self, ctx: &mut Context, instancing: bool) -> Result<(), String> {
        match self.kind {
            GeomKind::Defs => Ok(()), // createGeom is a no-op upstream
            GeomKind::Symbol => {
                if !instancing {
                    return Ok(());
                }
                let m = svg_matrix_from_node(&self.node, ctx)?;
                ctx.push_matrix(m);
                let r = self.create_children(ctx, false);
                ctx.pop_matrix();
                r
            }
            GeomKind::Use => {
                let href = self.node.get_attribute("xlink:href");
                if let Some(geom) = ctx.defines.get(href).cloned() {
                    let rect = svg_rect_from_node(&self.node, ctx)?;
                    ctx.push_rect(rect);
                    let m = svg_matrix_from_node(&self.node, ctx)?;
                    ctx.push_matrix(m);
                    let r = geom.create_geom(ctx, true);
                    ctx.pop_matrix();
                    ctx.pop_rect();
                    r
                } else {
                    Ok(())
                }
            }
            GeomKind::Svg => {
                let rect = svg_rect_from_node(&self.node, ctx)?;
                let mut matrix = svg_matrix_from_node(&self.node, ctx)?;
                let mut viewbox: Vec<f64> = Vec::new();
                let mut unit = String::new();
                if !self.node.get_attribute("height").is_empty() {
                    let raw = self.node.get_attribute("height");
                    let (_, last) = read_float(raw, 0)?;
                    unit = raw[last..].trim().to_string();
                }
                if !self.node.get_attribute("viewBox").is_empty() {
                    viewbox = parse_array_of_floats(self.node.get_attribute("viewBox"));
                }
                if viewbox.len() == 4 && ["cm", "mm", "in", "pt", "pc"].contains(&unit.as_str()) {
                    let unit_factor = UNITS.iter().find(|(n, _)| *n == unit).map(|(_, f)| *f).unwrap_or(1.0);
                    let mut unitscale = unit_factor / 90.0 * 1000.0 / 39.3701;
                    unitscale /= ctx.scale_length;
                    matrix = matrix.mul(Mat::scale(unitscale, 1.0));
                    matrix = matrix.mul(Mat::scale(1.0, unitscale));
                }
                if !self.node.get_attribute("viewBox").is_empty() {
                    let vb = parse_array_of_floats(self.node.get_attribute("viewBox"));
                    if vb.len() == 4 {
                        matrix = matrix.mul(Mat::translation(0.0, -vb[1] - vb[3]));
                    }
                }
                ctx.push_matrix(matrix);
                ctx.push_rect(rect);
                let r = self.create_children(ctx, false);
                ctx.pop_rect();
                ctx.pop_matrix();
                r
            }
            GeomKind::G | GeomKind::Container => self.create_children(ctx, instancing),
            GeomKind::Path => {
                let filled = self.styles.use_fill.unwrap_or(false);
                let mut curve = self.make_curve(ctx, filled);
                for spline in &self.splines {
                    let mut spline = spline.clone();
                    if spline.closed && spline.points.len() >= 2 {
                        let first_lt = spline.points[0].handle_left_type;
                        let last_rt = spline.points.last().unwrap().handle_right_type;
                        if first_lt == HandleType::Free && last_rt == HandleType::Vector {
                            let last = spline.points.last_mut().unwrap();
                            last.handle_right_type = HandleType::Free;
                            last.handle_right = Some((last.x, last.y));
                        }
                        let last_rt = spline.points.last().unwrap().handle_right_type;
                        let first_lt = spline.points[0].handle_left_type;
                        if last_rt == HandleType::Free && first_lt == HandleType::Vector {
                            let first = &mut spline.points[0];
                            first.handle_left_type = HandleType::Free;
                            first.handle_left = Some((first.x, first.y));
                        }
                    }
                    for point in &mut spline.points {
                        let co = ctx.transform_coord((point.x, point.y));
                        point.x = co.0;
                        point.y = co.1;
                        if let Some(h) = point.handle_left {
                            point.handle_left = Some(ctx.transform_coord(h));
                        }
                        if let Some(h) = point.handle_right {
                            point.handle_right = Some(ctx.transform_coord(h));
                        }
                    }
                    curve.splines.push(spline);
                }
                ctx.curves.push(curve);
                Ok(())
            }
            GeomKind::Rect => self.create_rect(ctx),
            GeomKind::Ellipse | GeomKind::Circle => self.create_ellipse(ctx),
            GeomKind::Line => {
                let crect = ctx.rect();
                let x1 = svg_parse_coord(&self.line[0], crect.0)?;
                let y1 = svg_parse_coord(&self.line[1], crect.1)?;
                let x2 = svg_parse_coord(&self.line[2], crect.0)?;
                let y2 = svg_parse_coord(&self.line[3], crect.1)?;
                let mut curve = self.make_curve(ctx, false);
                let mut spline = Spline { closed: true, ..Default::default() };
                for coord in [(x1, y1), (x2, y2)] {
                    let co = ctx.transform_coord(coord);
                    spline.points.push(BezierPoint {
                        x: co.0, y: co.1, handle_left: None, handle_left_type: HandleType::Vector,
                        handle_right: None, handle_right_type: HandleType::Vector,
                    });
                }
                curve.splines.push(spline);
                ctx.curves.push(curve);
                Ok(())
            }
            GeomKind::Polyline | GeomKind::Polygon => {
                let filled = self.closed && self.styles.use_fill.unwrap_or(false);
                let mut curve = self.make_curve(ctx, filled);
                let mut spline = Spline { closed: self.closed, ..Default::default() };
                for point in &self.points {
                    let co = ctx.transform_coord(*point);
                    spline.points.push(BezierPoint {
                        x: co.0, y: co.1, handle_left: None, handle_left_type: HandleType::Vector,
                        handle_right: None, handle_right_type: HandleType::Vector,
                    });
                }
                curve.splines.push(spline);
                ctx.curves.push(curve);
                Ok(())
            }
        }
    }
    fn create_children(&self, ctx: &mut Context, instancing: bool) -> Result<(), String> {
        for child in &self.children {
            child.create_geom(ctx, instancing)?;
        }
        Ok(())
    }
    fn create_rect(&self, ctx: &mut Context) -> Result<(), String> {
        let crect = ctx.rect();
        let mut rect = [0.0; 4];
        for i in 0..4 {
            rect[i] = svg_parse_coord(&self.rect[i], if i % 2 == 0 { crect.0 } else { crect.1 })?;
        }
        let (r0, r1) = (&self.radius.0, &self.radius.1);
        let (mut rx, mut ry) = (0.0, 0.0);
        if !r0.is_empty() && !r1.is_empty() {
            rx = svg_parse_coord(r0, rect[0])?.min(rect[2] / 2.0);
            ry = svg_parse_coord(r1, rect[1])?.min(rect[3] / 2.0);
        } else if !r0.is_empty() {
            rx = svg_parse_coord(r0, rect[0])?.min(rect[2] / 2.0);
            ry = rx.min(rect[3] / 2.0);
            rx = rx.min(ry);
            ry = rx;
        } else if !r1.is_empty() {
            ry = svg_parse_coord(r1, rect[1])?.min(rect[3] / 2.0);
            rx = ry.min(rect[2] / 2.0);
            ry = ry.min(rx);
            rx = ry;
        }
        let filled = self.styles.use_fill.unwrap_or(false);
        let mut curve = self.make_curve(ctx, filled);
        let (x, y, w, h) = (rect[0], rect[1], rect[2], rect[3]);
        let rounded = rx != 0.0 || ry != 0.0;
        // (coord, optional right-handle coord)
        let coords: Vec<((f64, f64), Option<(f64, f64)>)> = if rounded {
            vec![
                ((x + rx, y), None),
                ((x + w - rx, y), Some((x + w, y))),
                ((x + w, y + ry), None),
                ((x + w, y + h - ry), Some((x + w, y + h))),
                ((x + w - rx, y + h), None),
                ((x + rx, y + h), Some((x, y + h))),
                ((x, y + h - ry), None),
                ((x, y + ry), Some((x, y))),
            ]
        } else {
            vec![((x, y), None), ((x + w, y), None), ((x + w, y + h), None), ((x, y + h), None)]
        };
        let mut spline = Spline { closed: true, ..Default::default() };
        for (coord, handle) in coords {
            let co = ctx.transform_coord(coord);
            let mut point = BezierPoint {
                x: co.0, y: co.1, handle_left: None, handle_left_type: HandleType::Vector,
                handle_right: None, handle_right_type: HandleType::Vector,
            };
            if rounded {
                if let Some(h) = handle {
                    point.handle_left_type = HandleType::Vector;
                    point.handle_right_type = HandleType::Free;
                    point.handle_right = Some(ctx.transform_coord(h));
                } else {
                    point.handle_left_type = HandleType::Free;
                    point.handle_right_type = HandleType::Vector;
                    point.handle_left = Some(co);
                }
            }
            spline.points.push(point);
        }
        curve.splines.push(spline);
        ctx.curves.push(curve);
        Ok(())
    }
    fn create_ellipse(&self, ctx: &mut Context) -> Result<(), String> {
        let crect = ctx.rect();
        let cx = svg_parse_coord(&self.ellipse[0], crect.0)?;
        let cy = svg_parse_coord(&self.ellipse[1], crect.1)?;
        let rx = svg_parse_coord(&self.ellipse[2], crect.0)?;
        let ry = svg_parse_coord(&self.ellipse[3], crect.1)?;
        if rx == 0.0 || ry == 0.0 {
            return Ok(());
        }
        let filled = self.styles.use_fill.unwrap_or(false);
        let mut curve = self.make_curve(ctx, filled);
        let k = 0.552;
        let coords = [
            ((cx - rx, cy), (cx - rx, cy + ry * k), (cx - rx, cy - ry * k)),
            ((cx, cy - ry), (cx - rx * k, cy - ry), (cx + rx * k, cy - ry)),
            ((cx + rx, cy), (cx + rx, cy - ry * k), (cx + rx, cy + ry * k)),
            ((cx, cy + ry), (cx + rx * k, cy + ry), (cx - rx * k, cy + ry)),
        ];
        let mut spline = Spline { closed: true, ..Default::default() };
        for (co, hl, hr) in coords {
            let co = ctx.transform_coord(co);
            spline.points.push(BezierPoint {
                x: co.0, y: co.1,
                handle_left: Some(ctx.transform_coord(hl)), handle_left_type: HandleType::Free,
                handle_right: Some(ctx.transform_coord(hr)), handle_right_type: HandleType::Free,
            });
        }
        curve.splines.push(spline);
        ctx.curves.push(curve);
        Ok(())
    }
}

pub const SVG_GEOMETRY_CLASSES: &[(&str, GeomKind)] = &[
    ("svg", GeomKind::Svg), ("path", GeomKind::Path), ("defs", GeomKind::Defs),
    ("symbol", GeomKind::Symbol), ("use", GeomKind::Use), ("rect", GeomKind::Rect),
    ("ellipse", GeomKind::Ellipse), ("circle", GeomKind::Circle),
    ("line", GeomKind::Line), ("polyline", GeomKind::Polyline),
    ("polygon", GeomKind::Polygon), ("g", GeomKind::G),
];

fn register_define(geom: &Geom, ctx: &mut Context) {
    let id = geom.node.get_attribute("id");
    if !id.is_empty() {
        ctx.defines.entry(format!("#{id}")).or_insert_with(|| geom.clone());
    }
    let class = geom.node.get_attribute("class");
    if !class.is_empty() {
        ctx.defines.entry(class.to_string()).or_insert_with(|| geom.clone());
    }
}

pub fn parse_abstract_node(node: &XmlNode, ctx: &mut Context) -> Result<Option<Geom>, String> {
    let mut name = node.tag.to_ascii_lowercase();
    if let Some(stripped) = name.strip_prefix("svg:") {
        name = stripped.to_string();
    }
    let kind = match SVG_GEOMETRY_CLASSES.iter().find(|(n, _)| *n == name) {
        Some((_, k)) => *k,
        None => return Ok(None),
    };
    let mut geom = Geom::new(kind, node.clone());
    match kind {
        GeomKind::Path => {
            geom.styles = svg_parse_styles(node, ctx);
            let mut parser = SvgPathParser::new(
                node.get_attribute("d"), geom.styles.use_fill.unwrap_or(false))?;
            parser.parse()?;
            geom.splines = parser.get_splines();
        }
        GeomKind::Rect => {
            geom.styles = svg_parse_styles(node, ctx);
            for (i, attr) in ["x", "y", "width", "height"].iter().enumerate() {
                let v = node.get_attribute(attr);
                geom.rect[i] = if v.is_empty() { "0".into() } else { v.to_string() };
            }
            geom.radius = (node.get_attribute("rx").to_string(),
                           node.get_attribute("ry").to_string());
        }
        GeomKind::Ellipse => {
            geom.styles = svg_parse_styles(node, ctx);
            for (i, attr) in ["cx", "cy", "rx", "ry"].iter().enumerate() {
                let v = node.get_attribute(attr);
                geom.ellipse[i] = if v.is_empty() { "0".into() } else { v.to_string() };
            }
        }
        GeomKind::Circle => {
            geom.styles = svg_parse_styles(node, ctx);
            let cx = node.get_attribute("cx");
            let cy = node.get_attribute("cy");
            let r = node.get_attribute("r");
            geom.ellipse = [
                if cx.is_empty() { "0".into() } else { cx.into() },
                if cy.is_empty() { "0".into() } else { cy.into() },
                if r.is_empty() { "0".into() } else { r.into() },
                if r.is_empty() { "0".into() } else { r.into() },
            ];
        }
        GeomKind::Line => {
            for (i, attr) in ["x1", "y1", "x2", "y2"].iter().enumerate() {
                let v = node.get_attribute(attr);
                geom.line[i] = if v.is_empty() { "0".into() } else { v.to_string() };
            }
        }
        GeomKind::Polyline | GeomKind::Polygon => {
            geom.styles = svg_parse_styles(node, ctx);
            let flat = parse_array_of_floats(node.get_attribute("points"));
            geom.points = flat.chunks_exact(2).map(|p| (p[0], p[1])).collect();
        }
        GeomKind::Svg | GeomKind::Defs | GeomKind::Symbol | GeomKind::G => {
            geom.styles = svg_parse_styles(node, ctx);
            ctx.push_style(Some(geom.styles.clone()));
            let mut children = Vec::new();
            for child in &node.children {
                if let Some(child_geom) = parse_abstract_node(child, ctx)? {
                    children.push(child_geom);
                }
            }
            ctx.pop_style();
            geom.children = children;
        }
        GeomKind::Use | GeomKind::Container => {}
    }
    register_define(&geom, ctx);
    Ok(Some(geom))
}

/// Loader: root scale 1/90 * 0.3048/12 with Y flipped, as upstream.
pub struct SvgLoader {
    pub context: Context,
    pub root: Geom,
    pub collection_name: String,
}
impl SvgLoader {
    pub fn new(filepath: &str, xml_text: &str, do_colormanage: bool, scale_length: f64)
        -> Result<Self, String>
    {
        let collection_name = std::path::Path::new(filepath)
            .file_name().map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| filepath.to_string());
        let document = parse_xml(xml_text)?;
        let s = 1.0 / 90.0 * 0.3048 / 12.0;
        let matrix = Mat::scale(s, 1.0).mul(Mat::scale(1.0, -s));
        let mut context = Context {
            defines: HashMap::new(),
            rects: vec![(0.0, 0.0)],
            matrix_stack: Vec::new(),
            matrix,
            materials: HashMap::new(),
            styles: vec![None],
            do_colormanage,
            scale_length,
            curves: Vec::new(),
            creating: HashSet::new(),
        };
        // Container parse: styles pushed, children parsed abstractly.
        let mut root = Geom::new(GeomKind::Container, document.clone());
        root.styles = svg_empty_styles();
        context.push_style(Some(root.styles.clone()));
        let mut children = Vec::new();
        for child in &document.children {
            if let Some(g) = parse_abstract_node(child, &mut context)? {
                children.push(g);
            }
        }
        context.pop_style();
        root.children = children;
        Ok(Self { context, root, collection_name })
    }
    pub fn create(&mut self) -> Result<Vec<Curve>, String> {
        self.root.create_geom(&mut self.context, false)?;
        Ok(std::mem::take(&mut self.context.curves))
    }
}

pub fn load_svg(filepath: &str, xml_text: &str, do_colormanage: bool, scale_length: f64)
    -> Result<Vec<Curve>, String>
{
    let mut loader = SvgLoader::new(filepath, xml_text, do_colormanage, scale_length)?;
    loader.create()
}

/// Operator-facing wrapper: parse errors become a warning + CANCELLED.
pub fn load(filepath: &str, xml_text: &str, display_device: &str, scale_length: f64)
    -> (Result<Vec<Curve>, String>, &'static str)
{
    let do_colormanage = display_device != "NONE";
    match load_svg(filepath, xml_text, do_colormanage, scale_length) {
        Ok(curves) => (Ok(curves), "FINISHED"),
        Err(e) => (Err(format!("Unable to parse XML, {e} for file {filepath:?}")), "CANCELLED"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_and_shapes() {
        let xml = r##"<svg xmlns="http://www.w3.org/2000/svg" width="90" height="90" viewBox="0 0 90 90">
            <path id="tri" fill="#ff0000" d="M0,0 L90,0 L90,90 Z"/>
            <rect x="0" y="0" width="45" height="45" fill="none"/>
            <circle cx="45" cy="45" r="10"/>
        </svg>"##;
        let curves = load_svg("test.svg", xml, false, 1.0).unwrap();
        assert_eq!(curves.len(), 3);
        assert_eq!(curves[0].name, "tri");
        assert_eq!(curves[0].dimensions, "2D");
        assert!(curves[0].splines[0].closed);
        assert_eq!(curves[0].splines[0].points.len(), 3);
        assert_eq!(curves[1].dimensions, "3D");
        assert_eq!(curves[2].splines[0].points.len(), 4);
    }
    #[test]
    fn transforms_and_arc() {
        let m = svg_parse_transform("translate(10,5) rotate(90)").unwrap();
        let p = m.apply((1.0, 0.0));
        assert!((p.0 - 10.0).abs() < 1e-9 && (p.1 - 6.0).abs() < 1e-9);
        let mut parser = SvgPathParser::new("M0,0 A10,10 0 0 1 20,0", false).unwrap();
        parser.parse().unwrap();
        assert!(parser.get_splines()[0].points.len() >= 2);
        assert!(svg_parse_transform("bogus(1)").is_err());
    }
    #[test]
    fn use_and_defs() {
        let xml = r##"<svg width="100" height="100"><defs><rect id="r" width="10" height="10"/></defs><use xlink:href="#r"/></svg>"##;
        let curves = load_svg("u.svg", xml, false, 1.0).unwrap();
        assert_eq!(curves.len(), 1);
    }
}
