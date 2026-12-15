//! Conversion of `source/blender/render/intern/render_result.cc`:
//! creation, pass/view management, tile merging, duplication and the
//! combined-rect conversions of render results. EXR file IO and GPU
//! texture caches are represented by their in-memory equivalents
//! (channel-map import, cache-clear flag).

use std::collections::BTreeMap;

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/render_result.cc";
pub const ORIGINAL_LINES: u32 = 1299;
pub const STATUS: &str =
    "written-partial: EXR file IO and GPU texture caches are in-memory stand-ins";

pub const PASS_VECTOR_MAX: f32 = 10000.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }

impl Rcti {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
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

#[derive(Clone, Debug, Default)]
pub struct RenderLayer {
    pub name: String,
    pub passes: Vec<RenderPass>,
}

#[derive(Clone, Debug, Default)]
pub struct RenderView {
    pub name: String,
    pub combined: Vec<f32>,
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

/// What the pipeline hands to result creation.
#[derive(Clone, Debug)]
pub struct RenderInfo {
    pub rectx: i32,
    pub recty: i32,
    pub layer_names: Vec<String>,
    pub view_names: Vec<String>,
    /// (pass name, channels) enabled for every layer.
    pub passes: Vec<(String, i32)>,
}

pub fn passtype_from_name(name: &str) -> i32 {
    match name {
        "Combined" => 0,
        "Depth" | "Z" => 1,
        "Normal" => 2,
        "Vector" => 3,
        "UV" => 4,
        "DiffCol" => 5,
        "GlossCol" => 6,
        "Emit" => 7,
        "AO" => 8,
        n if n.starts_with("Crypto") => 9,
        _ => -1,
    }
}

/// Colour passes get the scene-linear colorspace tag, data passes none.
fn assign_render_pass_colorspace(pass: &mut RenderPass) {
    pass.is_color = matches!(pass.pass_type, 0 | 5 | 6 | 7) || pass.channels >= 3;
    pass.colorspace = if pass.is_color {
        "Linear Rec.709".into()
    } else {
        "Non-Color".into()
    };
}

fn render_layer_allocate_pass(rr: &RenderResult, pass: &mut RenderPass) {
    let len = (rr.rectx.max(0) as usize) * (rr.recty.max(0) as usize)
        * (pass.channels.max(1) as usize);
    if pass.rect.len() != len {
        pass.rect = vec![0.0; len];
    }
}

/// Add (or return existing) pass on a layer.
pub fn render_layer_add_pass<'a>(
    rr: &RenderResult, layer: &'a mut RenderLayer,
    channels: i32, name: &str, view: &str, chan_id: &str, allocate: bool,
) -> &'a mut RenderPass {
    if let Some(pos) = layer.passes.iter()
        .position(|p| p.name == name && p.view == view) {
        return &mut layer.passes[pos];
    }
    let mut pass = RenderPass {
        name: name.into(), view: view.into(), chan_id: chan_id.into(),
        channels, pass_type: passtype_from_name(name),
        rect: Vec::new(), colorspace: String::new(), is_color: false,
    };
    assign_render_pass_colorspace(&mut pass);
    if allocate {
        render_layer_allocate_pass(rr, &mut pass);
    }
    layer.passes.push(pass);
    layer.passes.last_mut().unwrap()
}

pub fn render_result_add_view(rr: &mut RenderResult, name: &str) {
    if rr.views.iter().any(|v| v.name == name) { return; }
    rr.views.push(RenderView {
        name: name.into(),
        combined: vec![0.0; (rr.rectx.max(0) * rr.recty.max(0) * 4) as usize],
    });
}

/// `render_result_new`: build layers/passes/views for a (tile) rect.
/// `layername`/`viewname` restrict creation for single-layer/tile work.
pub fn render_result_new(
    info: &RenderInfo, partrct: Option<Rcti>,
    layername: Option<&str>, viewname: Option<&str>,
) -> RenderResult {
    let tilerect = partrct.unwrap_or(Rcti {
        xmin: 0, xmax: info.rectx, ymin: 0, ymax: info.recty });
    let mut rr = RenderResult {
        rectx: tilerect.width(), recty: tilerect.height(), tilerect,
        reference_count: 1, ..Default::default()
    };
    let views: Vec<String> = match viewname {
        Some(v) => vec![v.to_string()],
        None if info.view_names.is_empty() => vec![String::new()],
        None => info.view_names.clone(),
    };
    for view in &views {
        render_result_add_view(&mut rr, view);
    }
    for layer_name in &info.layer_names {
        if let Some(only) = layername {
            if layer_name != only { continue; }
        }
        let mut layer = RenderLayer { name: layer_name.clone(), passes: Vec::new() };
        for (pass_name, channels) in &info.passes {
            for view in &views {
                render_layer_add_pass(&rr, &mut layer, *channels,
                                      pass_name, view, "", true);
            }
        }
        rr.layers.push(layer);
    }
    rr
}

pub fn render_result_passes_allocated_ensure(rr: &mut RenderResult) {
    let (rx, ry) = (rr.rectx, rr.recty);
    for layer in rr.layers.iter_mut() {
        for pass in layer.passes.iter_mut() {
            let len = (rx.max(0) as usize) * (ry.max(0) as usize)
                * (pass.channels.max(1) as usize);
            if pass.rect.len() != len {
                pass.rect.resize(len, 0.0);
            }
        }
    }
    for view in rr.views.iter_mut() {
        let len = (rx.max(0) * ry.max(0) * 4) as usize;
        if view.combined.len() != len {
            view.combined.resize(len, 0.0);
        }
    }
}

/// Clone the pass structure of `src` layers into `rr` for one view
/// (external engines registering passes after result creation).
pub fn render_result_clone_passes(rr: &mut RenderResult, src: &RenderResult, view: &str) {
    for src_layer in &src.layers {
        let pos = match rr.layers.iter().position(|l| l.name == src_layer.name) {
            Some(p) => p,
            None => {
                rr.layers.push(RenderLayer { name: src_layer.name.clone(), passes: vec![] });
                rr.layers.len() - 1
            }
        };
        let snapshot: Vec<(String, i32, String)> = src_layer.passes.iter()
            .map(|p| (p.name.clone(), p.channels, p.chan_id.clone())).collect();
        let rr_ref = RenderResult { rectx: rr.rectx, recty: rr.recty, ..Default::default() };
        for (name, channels, chan_id) in snapshot {
            render_layer_add_pass(&rr_ref, &mut rr.layers[pos],
                                  channels, &name, view, &chan_id, true);
        }
    }
}

/// `RE_create_render_pass`: ensure a pass exists on the named layer.
pub fn re_create_render_pass(
    rr: &mut RenderResult, layer_name: &str, view: &str,
    name: &str, channels: i32, chan_id: &str,
) -> bool {
    let pos = match rr.layers.iter().position(|l| l.name == layer_name) {
        Some(p) => p,
        None => return false,
    };
    let rr_ref = RenderResult { rectx: rr.rectx, recty: rr.recty, ..Default::default() };
    render_layer_add_pass(&rr_ref, &mut rr.layers[pos], channels, name, view, chan_id, true);
    true
}

pub fn re_pass_set_buffer_data(pass: &mut RenderPass, data: Vec<f32>) {
    pass.rect = data;
}

pub fn re_render_result_full_channel_name(
    layer: &str, view: &str, pass: &str, channel: usize,
) -> String {
    let chan = ["R", "G", "B", "A"].get(channel).copied().unwrap_or("X");
    let mut parts = Vec::new();
    if !layer.is_empty() { parts.push(layer); }
    if !view.is_empty() { parts.push(view); }
    if !pass.is_empty() { parts.push(pass); }
    let mut name = parts.join(".");
    if !name.is_empty() { name.push('.'); }
    name.push_str(chan);
    name
}

/// Canonical pass ordering for display/EXR: Combined first, then by
/// type, then name. Returns ordering key per pass.
fn order_render_passes(pass: &RenderPass) -> (i32, i32, String) {
    let rank = if pass.name == "Combined" { -1 } else { pass.pass_type };
    (rank, pass.channels, pass.name.clone())
}

pub fn sort_layer_passes(layer: &mut RenderLayer) {
    layer.passes.sort_by_key(order_render_passes);
}

/// Build a result from an EXR-like channel map (`Layer.Pass.R` -> plane).
pub fn render_result_new_from_exr(
    channels: &BTreeMap<String, Vec<f32>>, rectx: i32, recty: i32,
    predivide: bool,
) -> RenderResult {
    let mut rr = RenderResult {
        rectx, recty,
        tilerect: Rcti { xmin: 0, xmax: rectx, ymin: 0, ymax: recty },
        reference_count: 1, ..Default::default()
    };
    render_result_add_view(&mut rr, "");
    // Group channel planes by (layer, pass).
    let mut grouped: BTreeMap<(String, String), BTreeMap<String, Vec<f32>>> =
        BTreeMap::new();
    for (full, plane) in channels {
        let parts: Vec<&str> = full.rsplitn(2, '.').collect();
        let (chan, rest) = if parts.len() == 2 { (parts[0], parts[1]) } else { ("R", full.as_str()) };
        let (layer, pass) = match rest.rsplit_once('.') {
            Some((l, p)) => (l.to_string(), p.to_string()),
            None => ("ViewLayer".to_string(), rest.to_string()),
        };
        grouped.entry((layer, pass)).or_default()
            .insert(chan.to_string(), plane.clone());
    }
    for ((layer_name, pass_name), planes) in grouped {
        let pos = match rr.layers.iter().position(|l| l.name == layer_name) {
            Some(p) => p,
            None => {
                rr.layers.push(RenderLayer { name: layer_name, passes: vec![] });
                rr.layers.len() - 1
            }
        };
        let chan_count = planes.len().clamp(1, 4) as i32;
        let rr_ref = RenderResult { rectx, recty, ..Default::default() };
        let pass = render_layer_add_pass(&rr_ref, &mut rr.layers[pos],
                                         chan_count, &pass_name, "", "", true);
        let order = ["R", "G", "B", "A"];
        let pixels = (rectx.max(0) * recty.max(0)) as usize;
        for (ci, chan) in order.iter().enumerate() {
            if ci >= chan_count as usize { break; }
            if let Some(plane) = planes.get(*chan) {
                for px in 0..pixels.min(plane.len()) {
                    pass.rect[px * chan_count as usize + ci] = plane[px];
                }
            }
        }
        if predivide && chan_count == 4 {
            for px in 0..pixels {
                let a = pass.rect[px * 4 + 3];
                if a > 0.0 && a < 1.0 {
                    for c in 0..3 {
                        pass.rect[px * 4 + c] /= a;
                    }
                }
            }
        }
    }
    rr
}

/// Merge one tile result into the full result at its tilerect offset.
fn do_merge_tile(rr: &mut RenderResult, part: &RenderResult) {
    let ox = part.tilerect.xmin;
    let oy = part.tilerect.ymin;
    for part_layer in &part.layers {
        let Some(layer) = rr.layers.iter_mut().find(|l| l.name == part_layer.name)
        else { continue };
        for part_pass in &part_layer.passes {
            let Some(pass) = layer.passes.iter_mut()
                .find(|p| p.name == part_pass.name && p.view == part_pass.view)
            else { continue };
            let ch = pass.channels.max(1) as usize;
            for y in 0..part.recty {
                let dy = oy + y;
                if dy < 0 || dy >= rr.recty { continue; }
                for x in 0..part.rectx {
                    let dx = ox + x;
                    if dx < 0 || dx >= rr.rectx { continue; }
                    let src = ((y * part.rectx + x) as usize) * ch;
                    let dst = ((dy * rr.rectx + dx) as usize) * ch;
                    if src + ch <= part_pass.rect.len() && dst + ch <= pass.rect.len() {
                        pass.rect[dst..dst + ch]
                            .copy_from_slice(&part_pass.rect[src..src + ch]);
                    }
                }
            }
        }
    }
    // Views' combined rects merge the same way.
    for part_view in &part.views {
        let Some(view) = rr.views.iter_mut().find(|v| v.name == part_view.name)
        else { continue };
        for y in 0..part.recty {
            let dy = oy + y;
            if dy < 0 || dy >= rr.recty { continue; }
            for x in 0..part.rectx {
                let dx = ox + x;
                if dx < 0 || dx >= rr.rectx { continue; }
                let src = ((y * part.rectx + x) as usize) * 4;
                let dst = ((dy * rr.rectx + dx) as usize) * 4;
                if src + 4 <= part_view.combined.len() && dst + 4 <= view.combined.len() {
                    view.combined[dst..dst + 4]
                        .copy_from_slice(&part_view.combined[src..src + 4]);
                }
            }
        }
    }
}

/// `render_result_merge`: layers are assumed in sync, as upstream.
pub fn render_result_merge(rr: &mut RenderResult, part: &RenderResult) {
    do_merge_tile(rr, part);
}

/// Single-layer begin/end: park the full result, render one layer into a
/// fresh result, then merge back. Modelled as a small state holder.
#[derive(Default)]
pub struct SingleLayerState {
    pub pushed: Option<RenderResult>,
}

pub fn render_result_single_layer_begin(
    state: &mut SingleLayerState, current: &mut Option<RenderResult>,
) {
    state.pushed = current.take();
}

pub fn render_result_single_layer_end(
    state: &mut SingleLayerState, current: &mut Option<RenderResult>,
) {
    if let Some(mut full) = state.pushed.take() {
        if let Some(single) = current.take() {
            // The single-layer result covers the full rect; merge its
            // layer back into the parked full result.
            let mut part = single;
            part.tilerect = Rcti { xmin: 0, xmax: part.rectx, ymin: 0, ymax: part.recty };
            render_result_merge(&mut full, &part);
        }
        *current = Some(full);
    }
}

pub fn render_result_views_shallowcopy(dst: &mut RenderResult, src: &RenderResult) {
    dst.views = src.views.clone();
}

pub fn render_result_views_shallowdelete(rr: &mut RenderResult) {
    rr.views.clear();
}

pub fn render_result_free_gpu_texture_caches(rr: &mut RenderResult) {
    rr.has_gpu_texture_caches = false;
}

/// Decrement the reference count; returns true when it reaches zero
/// (the caller then drops the result, `render_result_free`).
pub fn render_result_free(rr: &mut RenderResult) -> bool {
    rr.reference_count -= 1;
    if rr.reference_count <= 0 {
        rr.layers.clear();
        rr.views.clear();
        true
    } else {
        false
    }
}

/// Combined rect -> 8-bit RGBA with exposure/gamma, `rect_to_ibuf` core.
pub fn render_result_rect_get_pixels(
    rr: &RenderResult, view_id: i32, exposure: f32, gamma: f32,
) -> Vec<u8> {
    let pixels = (rr.rectx.max(0) * rr.recty.max(0)) as usize;
    let mut out = vec![0u8; pixels * 4];
    let view = if view_id < 0 { rr.views.first() }
               else { rr.views.get(view_id as usize) };
    let Some(view) = view else { return out };
    let gain = 2.0f32.powf(exposure);
    let inv_gamma = if gamma > 0.0 { 1.0 / gamma } else { 1.0 };
    for px in 0..pixels {
        for c in 0..3 {
            let v = view.combined.get(px * 4 + c).copied().unwrap_or(0.0);
            let mapped = (v.max(0.0) * gain).powf(inv_gamma).clamp(0.0, 1.0);
            out[px * 4 + c] = (mapped * 255.0 + 0.5) as u8;
        }
        let a = view.combined.get(px * 4 + 3).copied().unwrap_or(1.0);
        out[px * 4 + 3] = (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    }
    out
}

pub fn render_result_rect_fill_zero(rr: &mut RenderResult, view_id: i32) {
    let view = if view_id < 0 { rr.views.first_mut() }
               else { rr.views.get_mut(view_id as usize) };
    if let Some(view) = view {
        for v in view.combined.iter_mut() { *v = 0.0; }
    }
}

/// Fill views' combined rects from the first layer's Combined pass.
pub fn render_result_rect_from_combined(rr: &mut RenderResult) {
    let Some(layer) = rr.layers.first() else { return };
    for view in rr.views.iter_mut() {
        if let Some(pass) = layer.passes.iter()
            .find(|p| p.name == "Combined" && (p.view == view.name || p.view.is_empty())) {
            let n = view.combined.len().min(pass.rect.len());
            view.combined[..n].copy_from_slice(&pass.rect[..n]);
        }
    }
}

pub fn re_has_combined_layer(rr: &RenderResult) -> bool {
    rr.layers.iter().any(|l| l.passes.iter().any(|p| p.name == "Combined"))
}

pub fn re_has_float_pixels(rr: &RenderResult) -> bool {
    rr.layers.iter().any(|l| l.passes.iter().any(|p| !p.rect.is_empty()))
}

pub fn re_render_result_is_stereo(rr: &RenderResult) -> bool {
    rr.views.len() > 1
}

pub fn re_duplicate_render_result(rr: &RenderResult) -> RenderResult {
    let mut dup = rr.clone();
    dup.reference_count = 1;
    dup.has_gpu_texture_caches = false;
    dup
}

pub fn re_render_pass_is_color(pass: &RenderPass) -> bool { pass.is_color }

/// EXR cache path for a scene, `render_result_exr_file_cache_path`.
pub fn render_result_exr_file_cache_path(scene: &str, root: &str) -> String {
    let safe: String = scene.chars()
        .map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect();
    format!("{root}/{safe}_render.exr")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info() -> RenderInfo {
        RenderInfo {
            rectx: 8, recty: 8,
            layer_names: vec!["ViewLayer".into()],
            view_names: vec![],
            passes: vec![("Combined".into(), 4), ("Depth".into(), 1)],
        }
    }

    #[test]
    fn create_and_merge_tile() {
        let mut full = render_result_new(&info(), None, None, None);
        assert_eq!(full.layers[0].passes.len(), 2);
        let tile_rect = Rcti { xmin: 4, xmax: 8, ymin: 0, ymax: 4 };
        let mut tile = render_result_new(&info(), Some(tile_rect), None, None);
        for v in tile.layers[0].passes[0].rect.iter_mut() { *v = 0.5; }
        render_result_merge(&mut full, &tile);
        let pass = &full.layers[0].passes[0];
        // Pixel (5,1) inside tile, (1,1) outside.
        assert_eq!(pass.rect[((1 * 8 + 5) * 4) as usize], 0.5);
        assert_eq!(pass.rect[((1 * 8 + 1) * 4) as usize], 0.0);
        assert!(re_has_combined_layer(&full) && re_has_float_pixels(&full));
    }

    #[test]
    fn exr_channel_import() {
        let mut channels = BTreeMap::new();
        channels.insert("ViewLayer.Combined.R".to_string(), vec![1.0; 4]);
        channels.insert("ViewLayer.Combined.G".to_string(), vec![0.5; 4]);
        channels.insert("ViewLayer.Combined.B".to_string(), vec![0.0; 4]);
        channels.insert("ViewLayer.Combined.A".to_string(), vec![0.5; 4]);
        let rr = render_result_new_from_exr(&channels, 2, 2, true);
        let pass = &rr.layers[0].passes[0];
        assert_eq!(pass.channels, 4);
        assert_eq!(pass.rect[0], 2.0); // predivided by alpha 0.5
        assert_eq!(pass.rect[1], 1.0);
    }

    #[test]
    fn pixels_and_duplicate() {
        let mut rr = render_result_new(&info(), None, None, None);
        for (i, v) in rr.views[0].combined.iter_mut().enumerate() {
            *v = if i % 4 == 3 { 1.0 } else { 0.25 };
        }
        let bytes = render_result_rect_get_pixels(&rr, 0, 0.0, 1.0);
        assert_eq!(bytes[0], 64);
        assert_eq!(bytes[3], 255);
        let dup = re_duplicate_render_result(&rr);
        assert_eq!(dup.reference_count, 1);
        let mut counted = rr.clone();
        counted.reference_count = 2;
        assert!(!render_result_free(&mut counted));
        assert!(render_result_free(&mut counted));
    }

    #[test]
    fn pass_ordering_and_names() {
        let mut rr = render_result_new(&info(), None, None, None);
        rr.layers[0].passes.reverse();
        sort_layer_passes(&mut rr.layers[0]);
        assert_eq!(rr.layers[0].passes[0].name, "Combined");
        assert_eq!(re_render_result_full_channel_name("ViewLayer", "", "Depth", 0),
                   "ViewLayer.Depth.R");
        assert_eq!(render_result_exr_file_cache_path("My Scene", "/tmp"),
                   "/tmp/My_Scene_render.exr");
    }
}
