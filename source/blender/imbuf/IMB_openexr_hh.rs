//! Rust equivalent of upstream `source/blender/imbuf/IMB_openexr.hh` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/IMB_openexr.hh";
pub const ORIGINAL_LINES: u32 = 157;
pub const STATUS: &str = "written-partial: OpenEXR codec behind ExrProvider trait; handle/pass/view bookkeeping and name limits implemented";

//! Multi-layer OpenEXR read/write handles.

pub const EXR_LAY_MAXNAME: usize = 64;
pub const EXR_PASS_MAXNAME: usize = 64;
pub const EXR_VIEW_MAXNAME: usize = 64;
pub const EXR_TOT_MAXNAME: usize = 64;
pub const EXR_PASS_MAXCHAN: usize = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImBufMetadata {
    pub ppm: [f64; 2],
    pub frs_sec: i32,
    pub frs_sec_base: f32,
}

#[derive(Clone, Debug)]
pub struct ExrWritePass {
    pub layer_pass_name: String,
    pub channel_names: String,
    pub view_name: String,
    pub colorspace: String,
    pub xstride: usize,
    pub ystride: usize,
    pub use_half_float: bool,
    pub pixel_count: usize,
}
impl ExrWritePass {
    pub fn channel_count(&self) -> usize {
        self.channel_names.chars().count().min(EXR_PASS_MAXCHAN)
    }
}

#[derive(Clone, Debug, Default)]
pub struct ExrWriteHandle {
    pub write_multipart: bool,
    pub views: Vec<String>,
    pub passes: Vec<ExrWritePass>,
}
impl ExrWriteHandle {
    pub fn begin(write_multipart: bool) -> Self {
        Self { write_multipart, views: Vec::new(), passes: Vec::new() }
    }
    pub fn write_view(&mut self, view_name: &str) {
        let name: String = view_name.chars().take(EXR_VIEW_MAXNAME - 1).collect();
        if !self.views.contains(&name) { self.views.push(name); }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn write_pass(&mut self, layer_pass_name: &str, channel_names: &str,
                      view_name: &str, colorspace: &str, xstride: usize,
                      ystride: usize, rect_len: usize, use_half_float: bool) {
        self.write_view(view_name);
        self.passes.push(ExrWritePass {
            layer_pass_name: layer_pass_name.chars().take(EXR_TOT_MAXNAME - 1).collect(),
            channel_names: channel_names.chars().take(EXR_PASS_MAXCHAN).collect(),
            view_name: view_name.to_owned(), colorspace: colorspace.to_owned(),
            xstride, ystride, use_half_float, pixel_count: rect_len,
        });
    }
    /// Validate and hand off to the codec provider.
    pub fn write_end<P: ExrProvider>(&self, provider: &mut P, filepath: &str,
            width: i32, height: i32, meta: Option<&ImBufMetadata>,
            compress: i32, quality: i32) -> bool {
        if width <= 0 || height <= 0 || self.passes.is_empty() { return false; }
        provider.write(self, filepath, width, height, meta, compress, quality)
    }
}

#[derive(Clone, Debug, Default)]
pub struct ExrPassInfo {
    pub layer: String,
    pub pass: String,
    pub view: String,
    pub chan_id: String,
    pub channels: i32,
    /// Filled by read_passes (pixel data owned by caller side).
    pub has_ibuf: bool,
}
impl ExrPassInfo {
    pub fn full_name(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if !self.view.is_empty() { parts.push(&self.view); }
        if !self.layer.is_empty() { parts.push(&self.layer); }
        if !self.pass.is_empty() { parts.push(&self.pass); }
        parts.join(".")
    }
}

#[derive(Clone, Debug, Default)]
pub struct ExrReadHandle {
    pub filepath: String,
    pub multilayer: bool,
    pub width: i32,
    pub height: i32,
    pub display_size: [i32; 2],
    pub display_offset: [i32; 2],
    pub data_offset: [i32; 2],
    pub metadata: Option<ImBufMetadata>,
    pub passes: Vec<ExrPassInfo>,
    pub views: Vec<String>,
}
impl ExrReadHandle {
    pub fn size(&self) -> [i32; 2] { [self.width, self.height] }
    pub fn get_image_metadata(&self) -> Option<ImBufMetadata> { self.metadata }
    pub fn get_display_window(&self) -> ([i32; 2], [i32; 2], [i32; 2]) {
        (self.display_size, self.display_offset, self.data_offset)
    }
    pub fn get_passes(&self) -> Vec<ExrPassInfo> { self.passes.clone() }
    pub fn get_views(&self) -> Vec<String> { self.views.clone() }
    pub fn has_display_window(&self) -> bool {
        self.display_size != [self.width, self.height]
            || self.data_offset != [0, 0] || self.display_offset != [0, 0]
    }
}

/// OpenEXR codec backend.
pub trait ExrProvider {
    fn open(&mut self, filepath: &str, multilayer: bool) -> Option<ExrReadHandle>;
    fn open_multilayer_from_memory(&mut self, mem: &[u8]) -> Option<ExrReadHandle>;
    fn write(&mut self, handle: &ExrWriteHandle, filepath: &str, width: i32,
             height: i32, meta: Option<&ImBufMetadata>, compress: i32,
             quality: i32) -> bool;
    fn read_passes(&mut self, handle: &ExrReadHandle, entries: &mut [ExrPassInfo],
                   src_colorspace: Option<&str>, predivide: bool);
}

/// Channel-id to channel count for common EXR pass layouts.
pub fn exr_chan_id_channels(chan_id: &str) -> i32 {
    match chan_id {
        "RGBA" => 4, "RGB" => 3, "RA" | "BA" | "GA" | "XY" => 2,
        "R" | "G" | "B" | "A" | "Z" | "Y" | "X" => 1,
        other => other.chars().count().min(EXR_PASS_MAXCHAN) as i32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn handle_bookkeeping() {
        let mut h = ExrWriteHandle::begin(true);
        h.write_pass("Combined", "RGBA", "", "Linear Rec.709", 4, 8, 16, true);
        assert_eq!(h.passes[0].channel_count(), 4);
        assert_eq!(exr_chan_id_channels("Z"), 1);
        let info = ExrPassInfo { layer: "ViewLayer".into(), pass: "Depth".into(),
            view: String::new(), chan_id: "Z".into(), channels: 1, has_ibuf: false };
        assert_eq!(info.full_name(), "ViewLayer.Depth");
    }
}
