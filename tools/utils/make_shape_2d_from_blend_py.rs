//! Rust conversion of upstream Blender tool `tools/utils/make_shape_2d_from_blend.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils/make_shape_2d_from_blend.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 150;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy/bmesh curve-to-loops extraction recorded as an action, not executed";

pub const USE_C_STYLE: bool = true;
pub const USE_PY_STYLE: bool = true;
pub const WRAP_LIMIT: usize = 79;
pub const TAB_WIDTH: usize = 4;
pub const SUBDIR: &str = "output";

pub fn float_to_ubyte(f: f64) -> u8 {
    (f * 255.0).round().clamp(0.0, 255.0) as u8
}

/// One polygon loop: byte points plus material index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loop { pub points: Vec<(u8, u8)>, pub material_index: i64 }

/// Face points in loop order, reversed when the face normal points
/// down, quantised to bytes — the pure tail of `curve_to_loops`.
pub fn face_to_loop(coords_xy: &[(f64, f64)], normal_z: f64, material_index: i64) -> Loop {
    let mut points: Vec<(u8, u8)> = coords_xy.iter()
        .map(|(x, y)| (float_to_ubyte(*x), float_to_ubyte(*y))).collect();
    if normal_z <= 0.0 { points.reverse(); }
    Loop { points, material_index }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    MakeDirs(String),
    /// bmesh beautify-fill / face-join extraction for this object.
    ExtractLoops { object: String },
    WriteFile { path: String, contents: String },
}

pub fn write_c(name: &str, data_all: &[Loop]) -> String {
    let mut out = format!("/* {name} */\nconst uchar {name}[] = {{");
    let mut line_len = WRAP_LIMIT;
    let mut line_is_first = true;
    for lp in data_all {
        if lp.points.is_empty() { continue; }
        for p in lp.points.iter().chain(std::iter::once(lp.points.last().unwrap())) {
            line_len += 12;
            if line_len >= WRAP_LIMIT {
                out.push_str("\n\t");
                line_len = TAB_WIDTH;
                line_is_first = true;
            }
            if !line_is_first { out.push(' '); }
            out.push_str(&format!("0x{:02x}, 0x{:02x},", p.0, p.1));
            line_is_first = false;
        }
    }
    out.push_str("\n};\n");
    out
}

pub fn write_py(name: &str, data_all: &[Loop]) -> String {
    let mut out = format!("# {name}\ndata = (");
    let mut line_len = WRAP_LIMIT;
    for lp in data_all {
        if lp.points.is_empty() { continue; }
        for (idx, p) in lp.points.iter().chain(std::iter::once(lp.points.last().unwrap())).enumerate() {
            line_len += 8;
            if line_len >= WRAP_LIMIT {
                if idx != 0 { out.push('\''); }
                out.push_str("\n    b'");
                line_len = 6;
            }
            out.push_str(&format!("\\x{:02x}\\x{:02x}", p.0, p.1));
        }
    }
    out.push_str("'\n)\n");
    out
}

/// Objects the original processes: MESH/CURVE named `shape_*`.
pub fn plan(objects: &[(String, String)], loops: &[(String, Vec<Loop>)]) -> Vec<Action> {
    let mut actions = vec![Action::MakeDirs(SUBDIR.to_string())];
    for (name, kind) in objects {
        if kind != "MESH" && kind != "CURVE" { continue; }
        if !name.starts_with("shape_") { continue; }
        actions.push(Action::ExtractLoops { object: name.clone() });
        if let Some((_, data)) = loops.iter().find(|(n, _)| n == name) {
            if USE_C_STYLE {
                actions.push(Action::WriteFile {
                    path: format!("{SUBDIR}/{name}.c"), contents: write_c(name, data) });
            }
            if USE_PY_STYLE {
                actions.push(Action::WriteFile {
                    path: format!("{SUBDIR}/{name}.py"), contents: write_py(name, data) });
            }
        }
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn quantise_and_write() {
        assert_eq!(float_to_ubyte(0.5), 128);
        assert_eq!(float_to_ubyte(2.0), 255);
        let lp = face_to_loop(&[(0.0, 0.0), (1.0, 1.0)], -1.0, 0);
        assert_eq!(lp.points, vec![(255, 255), (0, 0)]);
        assert!(write_c("shape_a", &[lp.clone()]).contains("const uchar shape_a[]"));
        assert!(write_py("shape_a", &[lp]).contains("\\xff\\xff"));
    }
}
