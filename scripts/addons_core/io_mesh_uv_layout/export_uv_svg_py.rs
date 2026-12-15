//! Export UV layout as SVG. `<desc>` text (blend name + Blender version,
//! from bpy originally) is supplied by the caller.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::io::Write;
use std::path::Path;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_mesh_uv_layout/export_uv_svg.py";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written";
pub type Uv = (f64, f64);
pub type Color = (f64, f64, f64);
pub type FaceData = Vec<(Vec<Uv>, Color)>;

fn fmt_g(v: f64, sig: usize) -> String {
    if v == 0.0 { return "0".into(); }
    let exp = v.abs().log10().floor() as i32;
    if exp < -4 || exp >= sig as i32 {
        let s = format!("{:.*e}", sig - 1, v);
        let (m, e) = s.split_once('e').unwrap();
        format!("{}e{:+03}", m.trim_end_matches('0').trim_end_matches('.'), e.parse::<i32>().unwrap())
    } else {
        let d = (sig as i32 - 1 - exp).max(0) as usize;
        format!("{:.*}", d, v).trim_end_matches('0').trim_end_matches('.').to_string()
    }
}
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
pub fn header(width: u32, height: u32, desc: &str) -> Vec<String> {
    vec![
        "<?xml version=\"1.0\" standalone=\"no\"?>\n".into(),
        "<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \n".into(),
        "  \"http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd\">\n".into(),
        format!("<svg width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"\n"),
        "     xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\">\n".into(),
        format!("<desc>{}</desc>\n", xml_escape(desc)),
    ]
}
pub fn get_color_string(color: Color) -> String {
    format!("rgb({}, {}, {})", (color.0 * 255.0).round() as i64,
            (color.1 * 255.0).round() as i64, (color.2 * 255.0).round() as i64)
}
pub fn draw_polygons(tile: (i32, i32), face_data: &FaceData, width: u32, height: u32, opacity: f64) -> Vec<String> {
    let mut out = Vec::new();
    for (uvs, color) in face_data {
        out.push("<polygon stroke=\"black\" stroke-width=\"1\"".into());
        out.push(format!(" fill=\"{}\" fill-opacity=\"{}\"", get_color_string(*color), fmt_g(opacity, 2)));
        out.push(" points=\"".into());
        for uv in uvs {
            let x = uv.0 - tile.0 as f64;
            let y = 1.0 - uv.1 + tile.1 as f64;
            out.push(format!("{:.3},{:.3} ", x * width as f64, y * height as f64));
        }
        out.push("\" />\n".into());
    }
    out
}
pub fn footer() -> Vec<String> { vec!["\n".into(), "</svg>\n".into()] }
pub fn get_file_parts(tile: (i32, i32), face_data: &FaceData, _colors: &[Color],
                      width: u32, height: u32, opacity: f64, desc: &str) -> Vec<String> {
    let mut p = header(width, height, desc);
    p.extend(draw_polygons(tile, face_data, width, height, opacity));
    p.extend(footer());
    p
}
pub fn export(filepath: &Path, tile: (i32, i32), face_data: &FaceData, colors: &[Color],
              width: u32, height: u32, opacity: f64, desc: &str) -> std::io::Result<()> {
    let mut f = std::fs::File::create(filepath)?;
    for t in get_file_parts(tile, face_data, colors, width, height, opacity, desc) {
        f.write_all(t.as_bytes())?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn svg_text() {
        let faces = vec![(vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)], (1.0, 0.0, 0.5))];
        let s = get_file_parts((0, 0), &faces, &[], 100, 50, 0.25, "a<b.blend, (Blender 5.0)").concat();
        assert!(s.contains("rgb(255, 0, 128)"));
        assert!(s.contains("fill-opacity=\"0.25\""));
        assert!(s.contains("0.000,50.000"));
        assert!(s.contains("a&lt;b.blend"));
        assert!(s.ends_with("</svg>\n"));
    }
}
