//! Export UV layout as EPS. Blender version string (bpy originally) is
//! supplied by the caller.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::io::Write;
use std::path::Path;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_mesh_uv_layout/export_uv_eps.py";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str = "written";
pub type Uv = (f64, f64);
pub type Color = (f64, f64, f64);
pub type FaceData = Vec<(Vec<Uv>, Color)>;

fn fmt_g3(v: f64) -> String {
    if v == 0.0 { return "0".into(); }
    let exp = v.abs().log10().floor() as i32;
    if exp < -4 || exp >= 3 {
        let s = format!("{:.2e}", v);
        let (m, e) = s.split_once('e').unwrap();
        format!("{}e{:+03}", m.trim_end_matches('0').trim_end_matches('.'), e.parse::<i32>().unwrap())
    } else {
        let d = (2 - exp).max(0) as usize;
        format!("{:.*}", d, v).trim_end_matches('0').trim_end_matches('.').to_string()
    }
}
pub fn header(width: u32, height: u32, version_string: &str) -> Vec<String> {
    vec![
        "%!PS-Adobe-3.0 EPSF-3.0\n".into(),
        format!("%%Creator: Blender {version_string}\n"),
        "%%Pages: 1\n".into(), "%%Orientation: Portrait\n".into(),
        format!("%%BoundingBox: 0 0 {width} {height}\n"),
        format!("%%HiResBoundingBox: 0.0 0.0 {:.4} {:.4}\n", width as f64, height as f64),
        "%%EndComments\n".into(), "%%Page: 1 1\n".into(),
        "0 0 translate\n".into(), "1.0 1.0 scale\n".into(),
        "0 0 0 setrgbcolor\n".into(), "[] 0 setdash\n".into(),
        "1 setlinewidth\n".into(), "1 setlinejoin\n".into(), "1 setlinecap\n".into(),
    ]
}
pub fn prepare_colors(colors: &[Color]) -> (Vec<String>, Vec<(Color, String)>) {
    let (mut out, mut map) = (Vec::new(), Vec::new());
    for (i, color) in colors.iter().enumerate() {
        let name = format!("COLOR_{i}");
        out.push(format!("/{name} {{"));
        map.push((*color, name));
        out.push("gsave\n".into());
        out.push(format!("{} {} {} setrgbcolor\n", fmt_g3(color.0), fmt_g3(color.1), fmt_g3(color.2)));
        out.push("fill\n".into()); out.push("grestore\n".into());
        out.push("0 setgray\n".into()); out.push("} def\n".into());
    }
    (out, map)
}
pub fn draw_polygon_path(tile: (i32, i32), uvs: &[Uv], width: u32, height: u32) -> Vec<String> {
    let mut out = vec!["newpath\n".into()];
    for (j, uv) in uvs.iter().enumerate() {
        let x = (uv.0 - tile.0 as f64) * width as f64;
        let y = (uv.1 - tile.1 as f64) * height as f64;
        out.push(format!("{x:.5} {y:.5} {}\n", if j == 0 { "moveto" } else { "lineto" }));
    }
    out
}
pub fn draw_colored_polygons(tile: (i32, i32), face_data: &FaceData,
                             name_by_color: &[(Color, String)], width: u32, height: u32) -> Vec<String> {
    let mut out = Vec::new();
    for (uvs, color) in face_data {
        out.extend(draw_polygon_path(tile, uvs, width, height));
        out.push("closepath\n".into());
        let name = name_by_color.iter().find(|(c, _)| c == color)
            .map(|(_, n)| n.as_str()).unwrap_or("COLOR_0");
        out.push(format!("{name}\n"));
    }
    out
}
pub fn draw_lines(tile: (i32, i32), face_data: &FaceData, width: u32, height: u32) -> Vec<String> {
    let mut out = Vec::new();
    for (uvs, _) in face_data {
        out.extend(draw_polygon_path(tile, uvs, width, height));
        out.push("closepath\n".into());
        out.push("stroke\n".into());
    }
    out
}
pub fn footer() -> Vec<String> { vec!["showpage\n".into(), "%%EOF\n".into()] }
pub fn get_file_parts(tile: (i32, i32), face_data: &FaceData, colors: &[Color],
                      width: u32, height: u32, opacity: f64, version_string: &str) -> Vec<String> {
    let mut p = header(width, height, version_string);
    if opacity > 0.0 {
        let (cp, map) = prepare_colors(colors);
        p.extend(cp);
        p.extend(draw_colored_polygons(tile, face_data, &map, width, height));
    }
    p.extend(draw_lines(tile, face_data, width, height));
    p.extend(footer());
    p
}
pub fn export(filepath: &Path, tile: (i32, i32), face_data: &FaceData, colors: &[Color],
              width: u32, height: u32, opacity: f64, version_string: &str) -> std::io::Result<()> {
    let mut f = std::fs::File::create(filepath)?;
    for t in get_file_parts(tile, face_data, colors, width, height, opacity, version_string) {
        f.write_all(t.as_bytes())?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eps_text() {
        let faces = vec![(vec![(0.0, 0.0), (0.5, 1.0)], (0.8, 0.8, 0.8))];
        let s = get_file_parts((0, 0), &faces, &[(0.8, 0.8, 0.8)], 100, 100, 0.25, "5.0").concat();
        assert!(s.starts_with("%!PS-Adobe-3.0"));
        assert!(s.contains("/COLOR_0 {gsave\n0.8 0.8 0.8 setrgbcolor"));
        assert!(s.contains("50.00000 100.00000 lineto"));
        assert!(s.ends_with("showpage\n%%EOF\n"));
        let s0 = get_file_parts((0, 0), &faces, &[(0.8, 0.8, 0.8)], 100, 100, 0.0, "5.0").concat();
        assert!(!s0.contains("COLOR_0"));
    }
}
