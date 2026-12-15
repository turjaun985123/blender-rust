//! Sample-color operator: pick from texture paint, mesh attribute or
//! viewport, average over a radius, apply to brush (or palette).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/paint_sample_color.cc";
pub const ORIGINAL_LINES: u32 = 610;
pub const STATUS: &str = "written-partial: depsgraph raycast, image/attribute sampling, color management, header drawing";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub register: bool, pub depends_on_cursor: bool }
pub const OPERATOR: OperatorDef = OperatorDef {
    idname: "PAINT_OT_sample_color", name: "Sample Color",
    description: "Use the mouse to sample a color in the image",
    register: true, depends_on_cursor: true,
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaintMode { #[default] Invalid, Sculpt, Vertex, Weight, Texture, GreasePencil }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SampleSource { #[default] Viewport, TexturePaint, MeshAttribute }

/// Barycentric UV interpolation for a picked face.
pub fn imapaint_pick_uv(uvs: [[f32; 2]; 3], barycentric: [f32; 3]) -> [f32; 2] {
    [uvs[0][0]*barycentric[0] + uvs[1][0]*barycentric[1] + uvs[2][0]*barycentric[2],
     uvs[0][1]*barycentric[0] + uvs[1][1]*barycentric[1] + uvs[2][1]*barycentric[2]]
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FaceHit { pub face_index: usize, pub barycentric: [f32; 3], pub distance: f32 }
pub fn imapaint_pick_face(hits: &[FaceHit]) -> Option<FaceHit> {
    hits.iter().copied().filter(|h| h.distance >= 0.0)
        .min_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap_or(std::cmp::Ordering::Equal))
}
pub fn sample_texture_paint_color(pixels: &[[f32; 3]], width: usize, height: usize,
                                  uv: [f32; 2]) -> Option<[f32; 3]> {
    if width == 0 || height == 0 || pixels.len() < width * height { return None; }
    let x = ((uv[0].rem_euclid(1.0)) * width as f32) as usize;
    let y = ((uv[1].rem_euclid(1.0)) * height as f32) as usize;
    pixels.get(y.min(height - 1) * width + x.min(width - 1)).copied()
}
pub fn sample_mesh_attribute_color(colors: &[[f32; 3]], indices: [usize; 3],
                                   barycentric: [f32; 3]) -> Option<[f32; 3]> {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let c = colors.get(indices[i])?;
        for ch in 0..3 { out[ch] += c[ch] * barycentric[i]; }
    }
    Some(out)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrushColorState {
    pub primary: [f32; 3], pub secondary: [f32; 3], pub palette: Vec<[f32; 3]>,
    pub active_palette_index: i32, pub add_to_palette: bool,
}
pub fn apply_sampled_color(state: &mut BrushColorState, color: [f32; 3], secondary: bool) {
    if secondary { state.secondary = color; } else { state.primary = color; }
    if state.add_to_palette {
        state.palette.push(color);
        state.active_palette_index = state.palette.len() as i32 - 1;
    }
}
pub fn paint_sample_color(source: SampleSource, viewport: Option<[f32; 3]>,
                          texture: Option<[f32; 3]>, attribute: Option<[f32; 3]>) -> Option<[f32; 3]> {
    match source {
        SampleSource::TexturePaint => texture.or(viewport),
        SampleSource::MeshAttribute => attribute.or(viewport),
        SampleSource::Viewport => viewport,
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SampleColorData {
    pub mode: PaintMode, pub radius: i32, pub samples: Vec<[f32; 3]>,
    pub header: String, pub merged: bool,
}
pub fn sample_color_update_header(data: &mut SampleColorData, color: [f32; 3]) {
    data.header = format!("Sample Color: R {:.3} G {:.3} B {:.3}", color[0], color[1], color[2]);
}
pub fn sample_average_color(data: &mut SampleColorData, sampled: [f32; 3]) -> [f32; 3] {
    data.samples.push(sampled);
    let n = data.samples.len() as f32;
    let mut sum = [0.0f32; 3];
    for s in &data.samples { for ch in 0..3 { sum[ch] += s[ch]; } }
    [sum[0] / n, sum[1] / n, sum[2] / n]
}
pub fn sample_color_poll(has_brush: bool, mode: PaintMode) -> bool {
    has_brush && mode != PaintMode::Invalid
}
pub fn sample_color_exec(state: &mut BrushColorState, sampled: Option<[f32; 3]>,
                         secondary: bool) -> OpStatus {
    match sampled {
        Some(c) => { apply_sampled_color(state, c, secondary); OpStatus::Finished }
        None => OpStatus::Cancelled,
    }
}
pub fn sample_color_invoke(data: &mut SampleColorData, mode: PaintMode, radius: i32) -> OpStatus {
    data.mode = mode; data.radius = radius.max(0); data.samples.clear();
    OpStatus::RunningModal
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleEvent { MouseMove, Confirm, Cancel }
pub fn sample_color_modal(data: &mut SampleColorData, state: &mut BrushColorState,
                          event: SampleEvent, sampled: Option<[f32; 3]>,
                          secondary: bool) -> OpStatus {
    match event {
        SampleEvent::MouseMove => {
            if let Some(c) = sampled {
                let avg = if data.merged { sample_average_color(data, c) } else { c };
                sample_color_update_header(data, avg);
                apply_sampled_color(state, avg, secondary);
            }
            OpStatus::RunningModal
        }
        SampleEvent::Confirm => OpStatus::Finished,
        SampleEvent::Cancel => OpStatus::Cancelled,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn uv_and_attribute() {
        assert_eq!(imapaint_pick_uv([[0.0,0.0],[1.0,0.0],[0.0,1.0]], [0.0, 0.5, 0.5]), [0.5, 0.5]);
        let c = sample_mesh_attribute_color(&[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]],
            [0,1,2], [0.5,0.5,0.0]).unwrap();
        assert_eq!(c, [0.5, 0.5, 0.0]);
    }
    #[test] fn texture_wrap_and_average() {
        let px = vec![[1.0,0.0,0.0],[0.0,1.0,0.0]];
        assert_eq!(sample_texture_paint_color(&px, 2, 1, [1.25, 0.0]), Some([1.0,0.0,0.0]));
        let mut d = SampleColorData::default();
        sample_average_color(&mut d, [1.0, 0.0, 0.0]);
        assert_eq!(sample_average_color(&mut d, [0.0, 1.0, 0.0]), [0.5, 0.5, 0.0]);
    }
    #[test] fn exec_and_poll() {
        let mut s = BrushColorState::default();
        assert_eq!(sample_color_exec(&mut s, None, false), OpStatus::Cancelled);
        assert_eq!(sample_color_exec(&mut s, Some([0.1,0.2,0.3]), true), OpStatus::Finished);
        assert_eq!(s.secondary, [0.1,0.2,0.3]);
        assert!(sample_color_poll(true, PaintMode::Texture));
    }
}
