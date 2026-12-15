//! Rust equivalent of upstream `source/blender/editors/util/ed_util_imbuf.cc`.
//! Pixel sampling over stand-in image buffers; draw/modal plumbing modeled.

pub const ORIGINAL_PATH: &str = "source/blender/editors/util/ed_util_imbuf.cc";
pub const ORIGINAL_LINES: u32 = 570;
pub const STATUS: &str = "written-partial: GPU draw callback, color-management transforms and sequencer/image editor context replaced by stand-in buffers";

#[derive(Clone, Debug)]
pub struct ImBuf {
    pub width: usize, pub height: usize, pub channels: usize,
    pub rect_byte: Option<Vec<[u8; 4]>>,
    pub rect_float: Option<Vec<[f32; 4]>>,
    pub z: Option<Vec<i32>>, pub z_float: Option<Vec<f32>>,
}
impl ImBuf {
    pub fn byte_image(width: usize, height: usize, pixels: Vec<[u8; 4]>) -> Self {
        Self { width, height, channels: 4, rect_byte: Some(pixels),
               rect_float: None, z: None, z_float: None }
    }
    pub fn float_image(width: usize, height: usize, pixels: Vec<[f32; 4]>) -> Self {
        Self { width, height, channels: 4, rect_byte: None,
               rect_float: Some(pixels), z: None, z_float: None }
    }
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height { None }
        else { Some(y as usize * self.width + x as usize) }
    }
}
#[derive(Clone, Debug, Default)]
pub struct ImageSampleInfo {
    pub x: i32, pub y: i32, pub channels: usize,
    pub width: usize, pub height: usize, pub sample_size: usize,
    pub col: [u8; 4], pub colf: [f32; 4], pub linearcol: [f32; 4],
    pub z: i32, pub zf: f32, pub draw: bool, pub color_manage: bool,
}
pub fn image_sample_pixel_color_ubyte(ibuf: &ImBuf, coord: [i32; 2]) -> [u8; 4] {
    match (ibuf.index(coord[0], coord[1]), &ibuf.rect_byte) {
        (Some(i), Some(r)) => r[i],
        _ => [0, 0, 0, 0],
    }
}
pub fn image_sample_pixel_color_float(ibuf: &ImBuf, coord: [i32; 2]) -> [f32; 4] {
    match (ibuf.index(coord[0], coord[1]), &ibuf.rect_float) {
        (Some(i), Some(r)) => r[i],
        _ => match ibuf.index(coord[0], coord[1]) {
            Some(_) => { let c = image_sample_pixel_color_ubyte(ibuf, coord);
                         [c[0] as f32 / 255.0, c[1] as f32 / 255.0,
                          c[2] as f32 / 255.0, c[3] as f32 / 255.0] }
            None => [0.0; 4],
        },
    }
}
#[derive(Clone, Copy, Debug)]
pub struct RectI { pub xmin: i32, pub ymin: i32, pub xmax: i32, pub ymax: i32 }
/// Average color over a rect (clamped to the image), as upstream rect sampling.
pub fn image_sample_rect_color_ubyte(ibuf: &ImBuf, rect: RectI) -> [u8; 4] {
    let f = image_sample_rect_color_float(ibuf, rect);
    if ibuf.rect_float.is_some() {
        return [ (f[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                 (f[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                 (f[2].clamp(0.0, 1.0) * 255.0).round() as u8,
                 (f[3].clamp(0.0, 1.0) * 255.0).round() as u8 ];
    }
    [f[0].round() as u8, f[1].round() as u8, f[2].round() as u8, f[3].round() as u8]
}
pub fn image_sample_rect_color_float(ibuf: &ImBuf, rect: RectI) -> [f32; 4] {
    let mut sum = [0.0f64; 4]; let mut count = 0usize;
    for y in rect.ymin..rect.ymax {
        for x in rect.xmin..rect.xmax {
            if ibuf.index(x, y).is_none() { continue; }
            let c = if ibuf.rect_float.is_some() {
                image_sample_pixel_color_float(ibuf, [x, y])
            } else {
                let b = image_sample_pixel_color_ubyte(ibuf, [x, y]);
                [b[0] as f32, b[1] as f32, b[2] as f32, b[3] as f32]
            };
            for a in 0..4 { sum[a] += c[a] as f64; }
            count += 1;
        }
    }
    if count == 0 { return [0.0; 4]; }
    [ (sum[0] / count as f64) as f32, (sum[1] / count as f64) as f32,
      (sum[2] / count as f64) as f32, (sum[3] / count as f64) as f32 ]
}
/// Fill sample info for a cursor position; sample_size > 1 averages a square.
pub fn ed_imbuf_sample_apply(info: &mut ImageSampleInfo, ibuf: &ImBuf, coord: [i32; 2]) {
    info.x = coord[0]; info.y = coord[1];
    info.width = ibuf.width; info.height = ibuf.height; info.channels = ibuf.channels;
    let half = (info.sample_size.max(1) / 2) as i32;
    let rect = RectI { xmin: coord[0] - half, ymin: coord[1] - half,
                       xmax: coord[0] + half + 1, ymax: coord[1] + half + 1 };
    if info.sample_size > 1 {
        info.col = image_sample_rect_color_ubyte(ibuf, rect);
        info.colf = image_sample_rect_color_float(ibuf, rect);
        if ibuf.rect_float.is_none() { for a in 0..4 { info.colf[a] /= 255.0; } }
    } else {
        info.col = image_sample_pixel_color_ubyte(ibuf, coord);
        info.colf = image_sample_pixel_color_float(ibuf, coord);
    }
    info.linearcol = info.colf;
    if let (Some(i), Some(z)) = (ibuf.index(coord[0], coord[1]), &ibuf.z) { info.z = z[i]; }
    if let (Some(i), Some(z)) = (ibuf.index(coord[0], coord[1]), &ibuf.z_float) { info.zf = z[i]; }
    info.draw = true;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleSource { Image, Sequencer, Clip, Other }
pub fn ed_imbuf_sample_poll(source: SampleSource, has_image: bool) -> bool {
    has_image && source != SampleSource::Other
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { RunningModal, Finished, Cancelled }
#[derive(Clone, Debug, Default)]
pub struct SampleOperator { pub info: Option<ImageSampleInfo>, pub draw_handle: bool }
pub fn ed_imbuf_sample_invoke(op: &mut SampleOperator, ibuf: &ImBuf, coord: [i32; 2])
    -> OperatorStatus {
    let mut info = ImageSampleInfo { sample_size: 1, color_manage: true, ..Default::default() };
    ed_imbuf_sample_apply(&mut info, ibuf, coord);
    op.info = Some(info); op.draw_handle = true;
    OperatorStatus::RunningModal
}
pub fn ed_imbuf_sample_modal(op: &mut SampleOperator, ibuf: &ImBuf, coord: [i32; 2],
                             confirm: bool, cancel: bool) -> OperatorStatus {
    if cancel { ed_imbuf_sample_cancel(op); return OperatorStatus::Cancelled; }
    if let Some(info) = &mut op.info { ed_imbuf_sample_apply(info, ibuf, coord); }
    if confirm { ed_imbuf_sample_exit(op); OperatorStatus::Finished }
    else { OperatorStatus::RunningModal }
}
pub fn ed_imbuf_sample_exit(op: &mut SampleOperator) { op.draw_handle = false; }
pub fn ed_imbuf_sample_cancel(op: &mut SampleOperator) {
    op.info = None; op.draw_handle = false;
}
/// Text lines the draw callback would show (position, byte and float color).
pub fn ed_imbuf_sample_draw(info: &ImageSampleInfo) -> Vec<String> {
    if !info.draw { return Vec::new(); }
    vec![format!("X:{} Y:{}", info.x, info.y),
         format!("R:{} G:{} B:{} A:{}", info.col[0], info.col[1], info.col[2], info.col[3]),
         format!("R:{:.3} G:{:.3} B:{:.3} A:{:.3}",
                 info.colf[0], info.colf[1], info.colf[2], info.colf[3])]
}
#[cfg(test)]
mod tests {
    use super::*;
    fn img() -> ImBuf {
        ImBuf::byte_image(2, 2, vec![[255, 0, 0, 255], [0, 255, 0, 255],
                                     [0, 0, 255, 255], [255, 255, 255, 255]])
    }
    #[test] fn pixel_and_rect() {
        assert_eq!(image_sample_pixel_color_ubyte(&img(), [1, 0]), [0, 255, 0, 255]);
        assert_eq!(image_sample_pixel_color_ubyte(&img(), [9, 9]), [0, 0, 0, 0]);
        let avg = image_sample_rect_color_ubyte(&img(),
            RectI { xmin: 0, ymin: 0, xmax: 2, ymax: 2 });
        assert_eq!(avg, [128, 128, 128, 255]);
    }
    #[test] fn modal_flow() {
        let mut op = SampleOperator::default();
        assert_eq!(ed_imbuf_sample_invoke(&mut op, &img(), [0, 0]),
                   OperatorStatus::RunningModal);
        assert_eq!(op.info.as_ref().unwrap().col, [255, 0, 0, 255]);
        assert_eq!(ed_imbuf_sample_modal(&mut op, &img(), [1, 1], true, false),
                   OperatorStatus::Finished);
        assert!(!op.draw_handle);
        assert!(ed_imbuf_sample_poll(SampleSource::Image, true));
        assert!(!ed_imbuf_sample_poll(SampleSource::Other, true));
    }
}
