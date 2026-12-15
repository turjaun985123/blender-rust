//! Rust equivalent of upstream `intern/cycles/session/tile.cpp`.
//! Tile scheduling with overscan, EXR channel naming, buffer-parameter
//! attribute round-trip, and tile write/read-back.
pub const ORIGINAL_PATH: &str = "intern/cycles/session/tile.cpp";
pub const ORIGINAL_LINES: u32 = 664;
pub const STATUS: &str = "written-partial: OpenImageIO tiled EXR replaced by in-memory full buffer; node socket attributes serialized as strings";

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }
impl Int2 { pub fn new(x: i32, y: i32) -> Self { Self { x, y } } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile {
    pub x: i32, pub y: i32, pub width: i32, pub height: i32,
    pub window_x: i32, pub window_y: i32,
    pub window_width: i32, pub window_height: i32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BufferPass {
    pub name: String, pub num_components: i32, pub offset: i32,
    pub pass_type: i32, pub mode: i32, pub include_albedo: bool, pub lightgroup: String,
}
impl Default for BufferPass {
    fn default() -> Self { Self { name: String::new(), num_components: 0, offset: -1,
        pass_type: 0, mode: 0, include_albedo: false, lightgroup: String::new() } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BufferParams {
    pub width: i32, pub height: i32,
    pub window_x: i32, pub window_y: i32, pub window_width: i32, pub window_height: i32,
    pub full_x: i32, pub full_y: i32, pub full_width: i32, pub full_height: i32,
    pub offset: i32, pub stride: i32, pub pass_stride: i32,
    pub passes: Vec<BufferPass>, pub layer: String, pub view: String,
    pub samples: i32, pub exposure: f32,
    pub use_approximate_shadow_catcher: bool, pub use_transparent_background: bool,
}
impl Default for BufferParams {
    fn default() -> Self { Self { width:0,height:0,window_x:0,window_y:0,window_width:0,
        window_height:0,full_x:0,full_y:0,full_width:0,full_height:0,offset:-1,stride:-1,
        pass_stride:-1,passes:Vec::new(),layer:String::new(),view:String::new(),samples:0,
        exposure:1.0,use_approximate_shadow_catcher:false,
        use_transparent_background:false } }
}
impl BufferParams {
    pub fn update_passes(&mut self) {
        self.update_offset_stride();
        self.pass_stride = 0;
        for pass in &self.passes {
            if pass.offset != -1 { self.pass_stride += pass.num_components; }
        }
    }
    pub fn update_offset_stride(&mut self) {
        self.offset = -(self.full_x + self.full_y * self.width);
        self.stride = self.width;
    }
}
#[derive(Clone, Debug, Default)]
pub struct RenderBuffers { pub params: BufferParams, pub buffer: Vec<f32> }
impl RenderBuffers {
    pub fn reset(&mut self, params: BufferParams) {
        self.buffer = vec![0.0;
            (params.width * params.pass_stride * params.height).max(0) as usize];
        self.params = params;
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageSpec {
    pub width: i32, pub height: i32, pub channel_names: Vec<String>,
    pub attributes: BTreeMap<String, String>,
    pub tile_width: i32, pub tile_height: i32,
}
pub const ATTR_PASSES_COUNT: &str = "cycles.passes.count";
pub const ATTR_BUFFER_SOCKET_PREFIX: &str = "cycles.buffer.";
pub const ATTR_DENOISE_SOCKET_PREFIX: &str = "cycles.denoise.";
pub fn exr_channel_names_for_passes(params: &BufferParams) -> Vec<String> {
    let suffixes = ["R", "G", "B", "A"];
    let mut names = Vec::new();
    let mut pass_index = 0;
    for pass in &params.passes {
        if pass.offset == -1 { continue; }
        let prefix = format!("{:08}{}.", pass_index, pass.name);
        for i in 0..pass.num_components.max(0) as usize {
            names.push(format!("{}{}", prefix, suffixes[i.min(3)]));
        }
        pass_index += 1;
    }
    names
}
pub fn buffer_params_to_attributes(spec: &mut ImageSpec, params: &BufferParams) {
    let p = ATTR_BUFFER_SOCKET_PREFIX;
    let mut put = |spec: &mut ImageSpec, name: &str, value: String| {
        spec.attributes.insert(format!("{}{}", p, name), value);
    };
    put(spec, "width", params.width.to_string());
    put(spec, "height", params.height.to_string());
    put(spec, "window_x", params.window_x.to_string());
    put(spec, "window_y", params.window_y.to_string());
    put(spec, "window_width", params.window_width.to_string());
    put(spec, "window_height", params.window_height.to_string());
    put(spec, "full_x", params.full_x.to_string());
    put(spec, "full_y", params.full_y.to_string());
    put(spec, "full_width", params.full_width.to_string());
    put(spec, "full_height", params.full_height.to_string());
    put(spec, "layer", params.layer.clone());
    put(spec, "view", params.view.clone());
    put(spec, "samples", params.samples.to_string());
    put(spec, "exposure", params.exposure.to_string());
    put(spec, "use_approximate_shadow_catcher",
        params.use_approximate_shadow_catcher.to_string());
    put(spec, "use_transparent_background", params.use_transparent_background.to_string());
    spec.attributes.insert(ATTR_PASSES_COUNT.into(), params.passes.len().to_string());
    for (i, pass) in params.passes.iter().enumerate() {
        let prefix = format!("cycles.passes.{}.", i);
        for (name, value) in [
            ("type", pass.pass_type.to_string()), ("mode", pass.mode.to_string()),
            ("name", pass.name.clone()),
            ("include_albedo", pass.include_albedo.to_string()),
            ("lightgroup", pass.lightgroup.clone()),
            ("offset", pass.offset.to_string()),
            ("num_components", pass.num_components.to_string()),
        ] {
            spec.attributes.insert(format!("{}{}", prefix, name), value);
        }
    }
}
pub fn buffer_params_from_attributes(spec: &ImageSpec) -> Option<BufferParams> {
    let get = |name: &str| spec.attributes.get(&format!("{}{}", ATTR_BUFFER_SOCKET_PREFIX, name));
    let get_i = |name: &str| get(name).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
    let num_passes: usize = spec.attributes.get(ATTR_PASSES_COUNT)?.parse().ok()?;
    if num_passes == 0 { return None; }
    let mut params = BufferParams {
        width: get_i("width"), height: get_i("height"),
        window_x: get_i("window_x"), window_y: get_i("window_y"),
        window_width: get_i("window_width"), window_height: get_i("window_height"),
        full_x: get_i("full_x"), full_y: get_i("full_y"),
        full_width: get_i("full_width"), full_height: get_i("full_height"),
        layer: get("layer").cloned().unwrap_or_default(),
        view: get("view").cloned().unwrap_or_default(),
        samples: get_i("samples"),
        exposure: get("exposure").and_then(|s| s.parse().ok()).unwrap_or(1.0),
        use_approximate_shadow_catcher:
            get("use_approximate_shadow_catcher").map(|s| s == "true").unwrap_or(false),
        use_transparent_background:
            get("use_transparent_background").map(|s| s == "true").unwrap_or(false),
        ..Default::default()
    };
    for i in 0..num_passes {
        let prefix = format!("cycles.passes.{}.", i);
        let g = |name: &str| spec.attributes.get(&format!("{}{}", prefix, name));
        params.passes.push(BufferPass {
            pass_type: g("type").and_then(|s| s.parse().ok()).unwrap_or(0),
            mode: g("mode").and_then(|s| s.parse().ok()).unwrap_or(0),
            name: g("name").cloned().unwrap_or_default(),
            include_albedo: g("include_albedo").map(|s| s == "true").unwrap_or(false),
            lightgroup: g("lightgroup").cloned().unwrap_or_default(),
            offset: g("offset").and_then(|s| s.parse().ok()).unwrap_or(-1),
            num_components: g("num_components").and_then(|s| s.parse().ok()).unwrap_or(0),
        });
    }
    params.update_passes();
    Some(params)
}
pub fn configure_image_spec_from_buffer(params: &BufferParams, tile_size: Int2) -> ImageSpec {
    let mut spec = ImageSpec { width: params.width, height: params.height,
        channel_names: exr_channel_names_for_passes(params), ..Default::default() };
    buffer_params_to_attributes(&mut spec, params);
    if tile_size.x != 0 || tile_size.y != 0 {
        spec.tile_width = TileManager::IMAGE_TILE_SIZE.min(tile_size.x);
        spec.tile_height = TileManager::IMAGE_TILE_SIZE.min(tile_size.y);
    }
    spec
}
static INSTANCE_INDEX: AtomicU64 = AtomicU64::new(0);
#[derive(Debug)]
pub struct TileManager {
    pub temp_dir: String,
    pub tile_file_unique_part: String,
    pub tile_size: Int2,
    pub overscan: i32,
    pub buffer_params: BufferParams,
    pub num_tiles_x: i32, pub num_tiles_y: i32, pub num_tiles: i32,
    pub next_tile_index: i32, pub current_tile: Tile,
    pub tile_file_index: i32, pub filename: String,
    pub image_spec: ImageSpec,
    pub num_tiles_written: i32,
    /// In-memory full-frame storage (tiled EXR stand-in).
    pub full_buffer: Vec<f32>, pub tile_out_open: bool,
    pub full_buffer_written: Vec<String>,
}
impl Default for TileManager {
    fn default() -> Self { Self::new() }
}
impl TileManager {
    pub const IMAGE_TILE_SIZE: i32 = 128;
    pub const MAX_TILE_SIZE: i32 = 8192;
    pub fn new() -> Self {
        let id = INSTANCE_INDEX.fetch_add(1, Ordering::Relaxed);
        Self { temp_dir: String::new(),
            tile_file_unique_part: format!("{}-{}",
                std::process::id(), id),
            tile_size: Int2::default(), overscan: 0,
            buffer_params: BufferParams::default(),
            num_tiles_x: 0, num_tiles_y: 0, num_tiles: 0,
            next_tile_index: 0, current_tile: Tile::default(),
            tile_file_index: 0, filename: String::new(),
            image_spec: ImageSpec::default(), num_tiles_written: 0,
            full_buffer: Vec::new(), tile_out_open: false,
            full_buffer_written: Vec::new() }
    }
    pub fn get_num_tiles(&self) -> i32 { self.num_tiles }
    pub fn has_multiple_tiles(&self) -> bool { self.num_tiles > 1 }
    pub fn get_tile_overscan(&self) -> i32 { self.overscan }
    pub fn has_written_tiles(&self) -> bool { self.num_tiles_written != 0 }
    pub fn compute_render_tile_size(&self, suggested: i32) -> i32 {
        let computed = if suggested <= Self::IMAGE_TILE_SIZE { suggested }
            else { align_up(suggested, Self::IMAGE_TILE_SIZE) };
        computed.min(Self::MAX_TILE_SIZE)
    }
    pub fn reset_scheduling(&mut self, params: &BufferParams, tile_size: Int2) {
        self.close_tile_output();
        self.tile_size = tile_size;
        self.num_tiles_x = if tile_size.x != 0 { divide_up(params.width, tile_size.x) } else { 0 };
        self.num_tiles_y = if tile_size.y != 0 { divide_up(params.height, tile_size.y) } else { 0 };
        self.num_tiles = self.num_tiles_x * self.num_tiles_y;
        self.next_tile_index = 0;
        self.current_tile = Tile::default();
    }
    pub fn update(&mut self, params: &BufferParams, adaptive_sampling: bool, baking: bool) {
        assert!(params.pass_stride != -1);
        self.buffer_params = params.clone();
        if self.has_multiple_tiles() {
            self.image_spec = configure_image_spec_from_buffer(params, self.tile_size);
            self.overscan = if adaptive_sampling && !baking { 4 } else { 0 };
        } else {
            self.image_spec = ImageSpec::default();
            self.overscan = 0;
        }
    }
    pub fn set_temp_dir(&mut self, dir: &str) { self.temp_dir = dir.into(); }
    pub fn done(&self) -> bool { self.next_tile_index == self.num_tiles }
    pub fn next(&mut self) -> bool {
        if self.done() { return false; }
        self.current_tile = self.get_tile_for_index(self.next_tile_index);
        self.next_tile_index += 1;
        true
    }
    pub fn get_tile_for_index(&self, index: i32) -> Tile {
        let tile_y = index / self.num_tiles_x;
        let tile_x = index - tile_y * self.num_tiles_x;
        let window_x = tile_x * self.tile_size.x;
        let window_y = tile_y * self.tile_size.y;
        let mut tile = Tile::default();
        tile.x = 0.max(window_x - self.overscan);
        tile.y = 0.max(window_y - self.overscan);
        tile.window_x = window_x - tile.x;
        tile.window_y = window_y - tile.y;
        tile.window_width = self.tile_size.x.min(self.buffer_params.width - window_x);
        tile.window_height = self.tile_size.y.min(self.buffer_params.height - window_y);
        tile.width = (self.buffer_params.width - tile.x)
            .min(tile.window_x + tile.window_width + self.overscan);
        tile.height = (self.buffer_params.height - tile.y)
            .min(tile.window_y + tile.window_height + self.overscan);
        tile
    }
    pub fn get_current_tile(&self) -> Tile { self.current_tile }
    pub fn get_size(&self) -> Int2 {
        Int2::new(self.buffer_params.width, self.buffer_params.height)
    }
    pub fn open_tile_output(&mut self) -> bool {
        self.filename = format!("{}/cycles-tile-buffer-{}-{}.exr",
            self.temp_dir, self.tile_file_unique_part, self.tile_file_index);
        let channels = self.image_spec.channel_names.len();
        self.full_buffer = vec![0.0;
            (self.buffer_params.width * self.buffer_params.height).max(0) as usize * channels];
        self.tile_out_open = true;
        self.num_tiles_written = 0;
        true
    }
    pub fn close_tile_output(&mut self) -> bool {
        self.tile_out_open = false;
        true
    }
    pub fn write_tile(&mut self, tile_buffers: &RenderBuffers) -> bool {
        if !self.tile_out_open && !self.open_tile_output() { return false; }
        assert_eq!(tile_buffers.params.pass_stride, self.buffer_params.pass_stride);
        let tp = &tile_buffers.params;
        let tile_x = tp.full_x - self.buffer_params.full_x + tp.window_x;
        let tile_y = tp.full_y - self.buffer_params.full_y + tp.window_y;
        let stride = tp.pass_stride as usize;
        let full_stride = self.buffer_params.width.max(0) as usize * stride;
        for row in 0..tp.window_height.max(0) as usize {
            let src = ((tp.window_y as usize + row) * tp.width.max(0) as usize
                + tp.window_x as usize) * stride;
            let dst = (tile_y as usize + row) * full_stride + tile_x as usize * stride;
            let len = tp.window_width.max(0) as usize * stride;
            self.full_buffer[dst..dst + len]
                .copy_from_slice(&tile_buffers.buffer[src..src + len]);
        }
        self.num_tiles_written += 1;
        true
    }
    pub fn finish_write_tiles(&mut self) {
        if !self.tile_out_open { return; }
        // Missing tiles remain zero, as upstream writes dummy tiles.
        self.close_tile_output();
        self.full_buffer_written.push(self.filename.clone());
        self.tile_file_index += 1;
        self.filename.clear();
    }
    pub fn read_full_buffer(&self) -> Option<RenderBuffers> {
        let params = buffer_params_from_attributes(&self.image_spec)?;
        let mut buffers = RenderBuffers::default();
        buffers.reset(params);
        buffers.buffer.copy_from_slice(&self.full_buffer[..buffers.buffer.len()]);
        Some(buffers)
    }
}
pub fn align_up(value: i32, alignment: i32) -> i32 {
    ((value + alignment - 1) / alignment) * alignment
}
pub fn divide_up(a: i32, b: i32) -> i32 { (a + b - 1) / b }

#[cfg(test)]
mod tests { use super::*;
    fn params() -> BufferParams {
        let mut p = BufferParams { width: 300, height: 200,
            full_width: 300, full_height: 200, ..Default::default() };
        p.passes.push(BufferPass { name: "Combined".into(), num_components: 4,
            offset: 0, ..Default::default() });
        p.update_passes();
        p
    }
    #[test] fn scheduling_and_overscan() {
        let p = params();
        let mut m = TileManager::new();
        m.reset_scheduling(&p, Int2::new(128, 128));
        m.update(&p, true, false);
        assert_eq!(m.get_num_tiles(), 6);
        assert_eq!(m.get_tile_overscan(), 4);
        assert!(m.next());
        let t = m.get_current_tile();
        assert_eq!((t.x, t.y, t.window_width), (0, 0, 128));
        let t2 = m.get_tile_for_index(1);
        assert_eq!(t2.x, 124); // overscan
        assert_eq!(t2.window_x, 4);
    }
    #[test] fn channel_names_and_attribute_roundtrip() {
        let p = params();
        assert_eq!(exr_channel_names_for_passes(&p),
            vec!["00000000Combined.R", "00000000Combined.G",
                 "00000000Combined.B", "00000000Combined.A"]);
        let spec = configure_image_spec_from_buffer(&p, Int2::new(128, 128));
        let back = buffer_params_from_attributes(&spec).unwrap();
        assert_eq!(back.width, 300);
        assert_eq!(back.passes[0].name, "Combined");
        assert_eq!(back.pass_stride, 4);
    }
    #[test] fn write_and_read_tiles() {
        let p = params();
        let mut m = TileManager::new();
        m.set_temp_dir("/tmp");
        m.reset_scheduling(&p, Int2::new(128, 128));
        m.update(&p, false, false);
        while m.next() {
            let tile = m.get_current_tile();
            let mut tp = p.clone();
            tp.width = tile.width; tp.height = tile.height;
            tp.window_x = tile.window_x; tp.window_y = tile.window_y;
            tp.window_width = tile.window_width; tp.window_height = tile.window_height;
            tp.full_x = tile.x; tp.full_y = tile.y;
            tp.update_passes();
            let mut buffers = RenderBuffers::default();
            buffers.reset(tp);
            buffers.buffer.fill(1.0);
            assert!(m.write_tile(&buffers));
        }
        m.finish_write_tiles();
        assert_eq!(m.full_buffer_written.len(), 1);
        let full = m.read_full_buffer().unwrap();
        assert!(full.buffer.iter().all(|&v| v == 1.0));
    }
}
