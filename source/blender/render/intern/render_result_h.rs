//! Conversion of `source/blender/render/intern/render_result.h`: the
//! render-result data model (result -> layers -> passes, plus views),
//! pass-type constants and the operations declared over them. Buffer
//! storage is real `Vec<f32>`; EXR handles stay opaque.

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/render_result.h";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str =
    "written-partial: EXR read handle and color-management settings are stand-ins";

pub const PASS_VECTOR_MAX: f32 = 10000.0;

// Pass types (SCE_PASS_* values kept symbolic).
pub const PASS_COMBINED: i32 = 0;
pub const PASS_Z: i32 = 1;
pub const PASS_NORMAL: i32 = 2;
pub const PASS_VECTOR: i32 = 3;
pub const PASS_UV: i32 = 4;
pub const PASS_DIFFUSE_COLOR: i32 = 5;
pub const PASS_GLOSSY_COLOR: i32 = 6;
pub const PASS_EMIT: i32 = 7;
pub const PASS_AO: i32 = 8;
pub const PASS_CRYPTO: i32 = 9;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }

impl Rcti {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
    pub fn area(&self) -> i64 { self.width() as i64 * self.height() as i64 }
}

#[derive(Clone, Debug)]
pub struct RenderPass {
    pub name: String,
    pub view: String,
    pub chan_id: String,
    pub channels: i32,
    pub pass_type: i32,
    pub rect: Vec<f32>,
    pub colorspace: String,
    pub is_color: bool,
}

impl RenderPass {
    pub fn new(name: &str, view: &str, channels: i32) -> Self {
        Self {
            name: name.into(), view: view.into(), chan_id: String::new(),
            channels, pass_type: passtype_from_name(name),
            rect: Vec::new(), colorspace: String::new(),
            is_color: channels >= 3,
        }
    }
    pub fn allocate(&mut self, rectx: i32, recty: i32) {
        let len = (rectx.max(0) as usize) * (recty.max(0) as usize)
            * (self.channels.max(1) as usize);
        self.rect = vec![0.0; len];
    }
    pub fn is_allocated(&self) -> bool { !self.rect.is_empty() }
}

#[derive(Clone, Debug, Default)]
pub struct RenderLayer {
    pub name: String,
    pub passes: Vec<RenderPass>,
}

impl RenderLayer {
    pub fn pass(&self, name: &str, view: &str) -> Option<&RenderPass> {
        self.passes.iter().find(|p| p.name == name && (view.is_empty() || p.view == view))
    }
    pub fn pass_mut(&mut self, name: &str, view: &str) -> Option<&mut RenderPass> {
        self.passes.iter_mut().find(|p| p.name == name && (view.is_empty() || p.view == view))
    }
}

#[derive(Clone, Debug, Default)]
pub struct RenderView {
    pub name: String,
    pub combined: Vec<f32>, // RGBA float display rect
}

#[derive(Clone, Debug, Default)]
pub struct RenderResult {
    pub rectx: i32,
    pub recty: i32,
    pub tilerect: Rcti,
    pub layers: Vec<RenderLayer>,
    pub views: Vec<RenderView>,
    pub reference_count: i32,
    pub has_gpu_texture_caches: bool,
    pub stamp_data: Vec<(String, String)>,
}

impl RenderResult {
    pub fn new(rectx: i32, recty: i32) -> Self {
        Self { rectx, recty, tilerect: Rcti { xmin: 0, xmax: rectx, ymin: 0, ymax: recty },
               ..Default::default() }
    }
    pub fn layer(&self, name: &str) -> Option<&RenderLayer> {
        self.layers.iter().find(|l| l.name == name)
    }
    pub fn is_stereo(&self) -> bool { self.views.len() > 1 }
    pub fn view_by_id(&self, view_id: i32) -> Option<&RenderView> {
        if view_id < 0 { self.views.first() }
        else { self.views.get(view_id as usize) }
    }
    pub fn view_by_name(&self, name: &str) -> Option<&RenderView> {
        self.views.iter().find(|v| v.name == name)
    }
    pub fn has_combined_layer(&self) -> bool {
        self.layers.iter().any(|l| l.pass("Combined", "").is_some())
    }
    pub fn has_float_pixels(&self) -> bool {
        self.layers.iter().any(|l| l.passes.iter().any(|p| p.is_allocated()))
    }
}

/// Map a pass name to its type, as `passtype_from_name` does for EXR
/// channel naming (unknown passes are generic data).
pub fn passtype_from_name(name: &str) -> i32 {
    match name {
        "Combined" => PASS_COMBINED,
        "Depth" | "Z" => PASS_Z,
        "Normal" => PASS_NORMAL,
        "Vector" => PASS_VECTOR,
        "UV" => PASS_UV,
        "DiffCol" => PASS_DIFFUSE_COLOR,
        "GlossCol" => PASS_GLOSSY_COLOR,
        "Emit" => PASS_EMIT,
        "AO" => PASS_AO,
        n if n.starts_with("Crypto") => PASS_CRYPTO,
        _ => -1,
    }
}

/// Channels a pass type carries by default.
pub fn pass_channels(pass_type: i32) -> i32 {
    match pass_type {
        PASS_COMBINED => 4,
        PASS_Z | PASS_AO => 1,
        PASS_UV => 3,
        PASS_VECTOR => 4,
        _ => 3,
    }
}

/// `RE_render_result_full_channel_name`: `Layer.View.Pass.channel` form,
/// omitting empty parts; single channel suffixes are X/Y/Z/W style.
pub fn full_channel_name(layer: &str, view: &str, pass: &str, channel: usize) -> String {
    let chan = ["R", "G", "B", "A"].get(channel).copied().unwrap_or("X");
    let mut parts: Vec<&str> = Vec::new();
    if !layer.is_empty() { parts.push(layer); }
    if !view.is_empty() { parts.push(view); }
    if !pass.is_empty() { parts.push(pass); }
    let mut name = parts.join(".");
    if !name.is_empty() { name.push('.'); }
    name.push_str(chan);
    name
}

/// Clamp vector-pass values to the representable range.
pub fn clamp_vector_pass(rect: &mut [f32]) {
    for v in rect.iter_mut() {
        *v = v.clamp(-PASS_VECTOR_MAX, PASS_VECTOR_MAX);
    }
}

/// Which view layers to render: single-layer mode keeps only the named
/// one, otherwise every layer flagged for rendering. Mirrors the
/// FOREACH_VIEW_LAYER_TO_RENDER macro's filtering.
pub fn view_layers_to_render(
    layers: &[(String, bool)], single_layer: Option<&str>, background: bool,
) -> Vec<String> {
    layers.iter().filter(|(name, render_flag)| {
        if !background {
            if let Some(single) = single_layer {
                return name == single;
            }
        }
        *render_flag
    }).map(|(name, _)| name.clone()).collect()
}

#[derive(Clone, Debug, Default)]
pub struct ColorManagedViewSettings {
    pub view_transform: String,
    pub look: String,
    pub exposure: f32,
    pub gamma: f32,
}

#[derive(Clone, Debug, Default)]
pub struct ColorManagedDisplaySettings {
    pub display_device: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pass_types_and_channels() {
        assert_eq!(passtype_from_name("Combined"), PASS_COMBINED);
        assert_eq!(passtype_from_name("CryptoObject00"), PASS_CRYPTO);
        assert_eq!(passtype_from_name("Whatever"), -1);
        assert_eq!(pass_channels(PASS_Z), 1);
        assert_eq!(pass_channels(PASS_COMBINED), 4);
    }

    #[test]
    fn channel_names() {
        assert_eq!(full_channel_name("ViewLayer", "", "Combined", 0),
                   "ViewLayer.Combined.R");
        assert_eq!(full_channel_name("ViewLayer", "left", "Depth", 0),
                   "ViewLayer.left.Depth.R");
        assert_eq!(full_channel_name("", "", "", 3), "A");
    }

    #[test]
    fn result_queries() {
        let mut rr = RenderResult::new(4, 4);
        let mut layer = RenderLayer { name: "ViewLayer".into(), passes: vec![] };
        let mut pass = RenderPass::new("Combined", "", 4);
        pass.allocate(4, 4);
        assert_eq!(pass.rect.len(), 64);
        layer.passes.push(pass);
        rr.layers.push(layer);
        rr.views.push(RenderView { name: "left".into(), combined: vec![] });
        rr.views.push(RenderView { name: "right".into(), combined: vec![] });
        assert!(rr.has_combined_layer() && rr.has_float_pixels() && rr.is_stereo());
        assert_eq!(rr.view_by_name("right").unwrap().name, "right");
        let mut vec_pass = [20000.0, -20000.0, 5.0];
        clamp_vector_pass(&mut vec_pass);
        assert_eq!(vec_pass, [10000.0, -10000.0, 5.0]);
    }

    #[test]
    fn layer_filtering() {
        let layers = vec![("A".to_string(), true), ("B".to_string(), false)];
        assert_eq!(view_layers_to_render(&layers, None, false), vec!["A"]);
        assert_eq!(view_layers_to_render(&layers, Some("B"), false), vec!["B"]);
        // Background renders ignore single-layer mode.
        assert_eq!(view_layers_to_render(&layers, Some("B"), true), vec!["A"]);
    }
}
