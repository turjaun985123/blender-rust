//! Standalone animation player (stand-in port).
//! GHOST window/events, GPU/OCIO drawing, movie decoding and Audaspace are
//! modelled as state, inputs and plans; argument parsing, frame cache,
//! playback stepping, scrubbing and the key/mouse handling logic are real.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_playanim.cc";
pub const ORIGINAL_LINES: u32 = 2381;
pub const STATUS: &str = "written-partial: GHOST window/event loop, GPU/OCIO drawing, movie/image decoding and Audaspace playback modelled as state/inputs/plans";
pub const PLAY_FRAME_CACHE_MAX: usize = 30;
pub const MINFRAME: i32 = 0;
pub const MAXFRAME: i32 = 1048574;
pub const MESSAGE_PREFIX: &str = "Animation Player";
pub const PLAYANIM_WINDOW_TITLE: &str = "Blender Animation Player";
pub const GHOST_CSD_DPI_FRACTIONAL_BASE: i32 = 96;

pub const WS_QUAL_LSHIFT: u32 = 1 << 0;
pub const WS_QUAL_RSHIFT: u32 = 1 << 1;
pub const WS_QUAL_SHIFT: u32 = WS_QUAL_LSHIFT | WS_QUAL_RSHIFT;
pub const WS_QUAL_LALT: u32 = 1 << 2;
pub const WS_QUAL_RALT: u32 = 1 << 3;
pub const WS_QUAL_ALT: u32 = WS_QUAL_LALT | WS_QUAL_RALT;
pub const WS_QUAL_LCTRL: u32 = 1 << 4;
pub const WS_QUAL_RCTRL: u32 = 1 << 5;
pub const WS_QUAL_LCMD: u32 = 1 << 6;
pub const WS_QUAL_RCMD: u32 = 1 << 7;
pub const WS_QUAL_CTRL: u32 = WS_QUAL_LCTRL | WS_QUAL_RCTRL | WS_QUAL_LCMD | WS_QUAL_RCMD;
pub const WS_QUAL_LMOUSE: u32 = 1 << 16;
pub const WS_QUAL_MMOUSE: u32 = 1 << 17;
pub const WS_QUAL_RMOUSE: u32 = 1 << 18;
pub const WS_QUAL_MOUSE: u32 = WS_QUAL_LMOUSE | WS_QUAL_MMOUSE | WS_QUAL_RMOUSE;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GhostData {
    pub has_system: bool, pub has_window: bool, pub has_gpu_context: bool,
    pub qual: u32,
    pub window_size: [i32; 2], pub native_pixel_size: f32, pub dpi_hint: i32,
    pub window_state: i32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayArgs { pub args: Vec<String> }
#[derive(Clone, Debug, PartialEq)]
pub struct PlayDisplayContext {
    pub view_settings: String, pub display_device: String,
    pub ui_scale: f32, pub size: [i32; 2],
    pub use_window_csd: bool, pub ui_window_csd_alpha: f32,
}
impl Default for PlayDisplayContext {
    fn default() -> Self {
        Self { view_settings: String::new(), display_device: String::new(),
            ui_scale: 1.0, size: [0, 0], use_window_csd: false, ui_window_csd_alpha: 0.0 }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImBufRec {
    pub x: i32, pub y: i32, pub channels: i32,
    pub has_float_data: bool, pub has_byte_data: bool,
    pub can_contain_alpha: bool, pub filepath: String, pub fileframe: i32,
    pub size_in_memory: usize,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayAnimPict {
    pub mem: Option<Vec<u8>>, pub size: usize,
    pub filepath: String, pub error_message: Option<String>,
    pub ibuf: Option<ImBufRec>, pub anim_id: Option<u64>, pub frame: i32,
    pub in_frame_cache: bool, pub size_in_memory: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PlayState {
    pub display_ctx: PlayDisplayContext,
    pub zoom: f32, pub direction: i16, pub next_frame: i16,
    pub once: bool, pub pingpong: bool, pub no_frame_skip: bool,
    pub show_frame_indicator: bool, pub single_step: bool,
    pub wait: bool, pub stopped: bool, pub go: bool, pub loading: bool,
    pub draw_flip: [bool; 2], pub frame_step: i32,
    pub picsbase: Vec<PlayAnimPict>, pub picture: Option<usize>,
    pub ibuf_size: [i32; 2], pub font_id: i32, pub font_size: i32,
    pub args_next: Vec<String>,
    pub need_frame_update: bool, pub frame_cursor_x: i32,
    pub ghost_data: GhostData,
}
impl Default for PlayState {
    fn default() -> Self {
        Self { display_ctx: PlayDisplayContext::default(), zoom: 1.0, direction: 1,
            next_frame: 1, once: false, pingpong: false, no_frame_skip: false,
            show_frame_indicator: false, single_step: false, wait: false,
            stopped: false, go: true, loading: false, draw_flip: [false, false],
            frame_step: 1, picsbase: vec![], picture: None, ibuf_size: [0, 0],
            font_id: -1, font_size: -1, args_next: vec![],
            need_frame_update: false, frame_cursor_x: 0, ghost_data: GhostData::default() }
    }
}
/// Playback globals (swap time is seconds per frame-step).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayGlobals {
    pub from_disk: bool, pub swap_time: f64, pub total_time: f64, pub fps_movie: f64,
}
impl Default for PlayGlobals {
    fn default() -> Self {
        Self { from_disk: false, swap_time: 0.04, total_time: 0.0, fps_movie: 0.0 }
    }
}
/// Read a file into memory (or only measure it). Errors mirror upstream text.
pub fn buffer_from_filepath(
    read_result: Result<Vec<u8>, String>, want_memory: bool,
) -> Result<(Option<Vec<u8>>, usize), String> {
    match read_result {
        Err(e) => Err(format!("failure '{e}' to open file")),
        Ok(bytes) => {
            let size = bytes.len();
            Ok((want_memory.then_some(bytes), size))
        }
    }
}
pub fn print_ps(ps: &PlayState) -> String {
    format!("ps:\n    direction={},\n    once={},\n    pingpong={},\n    no_frame_skip={},\n    single_step={},\n    wait={},\n    stopped={},\n    go={}\n",
        ps.direction, ps.once as i32, ps.pingpong as i32, ps.no_frame_skip as i32,
        ps.single_step as i32, ps.wait as i32, ps.stopped as i32, ps.go as i32)
}
pub fn playanim_window_size_get(client_bounds: [i32; 2], native_pixel_size: f32) -> [i32; 2] {
    [(client_bounds[0] as f32 * native_pixel_size) as i32,
     (client_bounds[1] as f32 * native_pixel_size) as i32]
}
/// Point-in-window test; with CSD the point must be in the body element
/// (below the scaled 25px titlebar).
pub fn playanim_window_contains_point(
    window_size: [i32; 2], use_window_csd: bool, dpi_hint: i32, cx: i32, cy: i32,
) -> bool {
    if !(cx >= 0 && cx < window_size[0] && cy >= 0 && cy <= window_size[1]) { return false; }
    if use_window_csd {
        let title = 25 * dpi_hint / GHOST_CSD_DPI_FRACTIONAL_BASE;
        // Body bounds: x in [0, w], y in [title, h] (top-left origin).
        if !(cx <= window_size[0] && cy >= title && cy <= window_size[1]) { return false; }
    }
    true
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsdParams {
    pub cursor_drag_threshold: i32, pub cursor_double_click_ms: i32,
    pub resize_margin_size: i32, pub corner_radius: i32,
}
pub fn playanim_window_csd_params_update(resize_margin_size: i32) -> CsdParams {
    CsdParams { cursor_drag_threshold: 6, cursor_double_click_ms: 350,
        resize_margin_size, corner_radius: 0 }
}
pub fn playanim_gpu_matrix() -> [f32; 6] { [0.0, 1.0, 0.0, 1.0, -1.0, 1.0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModifierStates {
    pub lshift: bool, pub rshift: bool, pub lctrl: bool, pub rctrl: bool,
    pub lcmd: bool, pub rcmd: bool, pub lalt: bool, pub ralt: bool,
}
pub fn playanim_event_qual_update(ghost_data: &mut GhostData, mods: &ModifierStates, is_apple: bool) {
    let mut set = |flag: u32, val: bool| {
        if val { ghost_data.qual |= flag; } else { ghost_data.qual &= !flag; }
    };
    set(WS_QUAL_LSHIFT, mods.lshift); set(WS_QUAL_RSHIFT, mods.rshift);
    set(WS_QUAL_LCTRL, mods.lctrl); set(WS_QUAL_RCTRL, mods.rctrl);
    if is_apple { set(WS_QUAL_LCMD, mods.lcmd); set(WS_QUAL_RCMD, mods.rcmd); }
    set(WS_QUAL_LALT, mods.lalt); set(WS_QUAL_RALT, mods.ralt);
}
// ---- Frame cache (most-recent at head) ----
#[derive(Clone, Debug, Default)]
pub struct FrameCache {
    pub order: Vec<usize>, // picture indices, head first
    pub pics_size_in_memory: usize,
    pub memory_limit: usize,
}
impl FrameCache {
    pub fn frame_cache_add(&mut self, pics: &mut [PlayAnimPict], pic: usize) {
        pics[pic].in_frame_cache = true;
        self.order.insert(0, pic);
        if self.memory_limit != 0 {
            debug_assert_eq!(pics[pic].size_in_memory, 0);
            pics[pic].size_in_memory =
                pics[pic].ibuf.as_ref().map(|i| i.size_in_memory).unwrap_or(0);
            self.pics_size_in_memory += pics[pic].size_in_memory;
        }
    }
    pub fn frame_cache_remove(&mut self, pics: &mut [PlayAnimPict], pic: usize) {
        pics[pic].ibuf = None;
        if self.memory_limit != 0 {
            self.pics_size_in_memory -= pics[pic].size_in_memory;
            pics[pic].size_in_memory = 0;
        }
        pics[pic].in_frame_cache = false;
        self.order.retain(|&i| i != pic);
    }
    pub fn frame_cache_touch(&mut self, pic: usize) {
        self.order.retain(|&i| i != pic);
        self.order.insert(0, pic);
    }
    pub fn frame_cache_limit_exceeded(&self) -> bool {
        if self.memory_limit != 0 {
            self.pics_size_in_memory > self.memory_limit
        } else { self.order.len() > PLAY_FRAME_CACHE_MAX }
    }
    /// Evict from the tail until within limits, keeping `keep`.
    pub fn frame_cache_limit_apply(&mut self, pics: &mut [PlayAnimPict], keep: Option<usize>) {
        while self.frame_cache_limit_exceeded() {
            let Some(&tail) = self.order.iter().rev()
                .find(|&&i| Some(i) != keep && pics[i].ibuf.is_some()) else { break };
            self.frame_cache_remove(pics, tail);
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureSource { Cached, Movie, Memory, Filepath }
pub fn ibuf_from_picture_source(pic: &PlayAnimPict) -> PictureSource {
    if pic.ibuf.is_some() { PictureSource::Cached }
    else if pic.anim_id.is_some() { PictureSource::Movie }
    else if pic.mem.is_some() { PictureSource::Memory }
    else { PictureSource::Filepath }
}
pub fn playanim_step(current: Option<usize>, len: usize, step: i32) -> Option<usize> {
    let mut idx = current? as i64;
    idx += step as i64;
    if idx < 0 || idx >= len as i64 { None } else { Some(idx as usize) }
}
/// Accumulate elapsed time; true while total is negative (wait to present).
pub fn pupdate_time(globals: &mut PlayGlobals, now: f64, time_last: &mut f64) -> bool {
    globals.total_time += now - *time_last;
    *time_last = now;
    globals.total_time < 0.0
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat { Invalid, SFloat16, SFloat16x3, SFloat16x4, UNorm8x4 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataFormat { Float, UByte }
pub fn setup_draw_ocio_transform(
    ibuf: Option<&ImBufRec>, ocio_setup_ok: bool,
) -> Option<(TextureFormat, DataFormat)> {
    let ibuf = ibuf?;
    if !ibuf.has_float_data && !ibuf.has_byte_data { return None; }
    if !ocio_setup_ok { return None; }
    if ibuf.has_float_data {
        let fmt = match ibuf.channels {
            4 => TextureFormat::SFloat16x4,
            3 => TextureFormat::SFloat16x3,
            1 => TextureFormat::SFloat16,
            _ => TextureFormat::Invalid,
        };
        Some((fmt, DataFormat::Float))
    } else {
        Some((TextureFormat::UNorm8x4, DataFormat::UByte))
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawBufferPlan {
    pub texture_format: TextureFormat, pub data_format: DataFormat,
    /// (texcoord, position) quad, flips applied to texcoords.
    pub vertices: [([f32; 2], [f32; 2]); 4],
}
pub fn draw_display_buffer(
    ibuf: Option<&ImBufRec>, ocio_setup_ok: bool,
    canvas: [f32; 4], draw_flip: [bool; 2],
) -> Option<DrawBufferPlan> {
    let (texture_format, data_format) = setup_draw_ocio_transform(ibuf, ocio_setup_ok)?;
    let mut preview = [0.0f32, 1.0, 0.0, 1.0]; // xmin xmax ymin ymax
    if draw_flip[0] { preview.swap(0, 1); }
    if draw_flip[1] { preview.swap(2, 3); }
    Some(DrawBufferPlan { texture_format, data_format, vertices: [
        ([preview[0], preview[2]], [canvas[0], canvas[2]]),
        ([preview[0], preview[3]], [canvas[0], canvas[3]]),
        ([preview[1], preview[3]], [canvas[1], canvas[3]]),
        ([preview[1], preview[2]], [canvas[1], canvas[2]]),
    ] })
}
#[derive(Clone, Debug, PartialEq)]
pub struct ToScreenPlan {
    pub clear_color: [f32; 4],
    pub canvas: Option<[f32; 4]>,
    pub checkerboard: bool,
    pub status_label: Option<String>,
    pub frame_indicator_x: Option<f32>,
    pub draw_csd_titlebar: bool,
}
pub struct ToScreenInputs<'a> {
    pub display_size: [i32; 2], pub picture: Option<&'a PlayAnimPict>,
    pub ibuf: Option<&'a ImBufRec>, pub show_status: bool, pub font_id: i32,
    pub frame_step: i32, pub draw_zoom: f32, pub frame_indicator_factor: f32,
    pub swap_time: f64, pub use_window_csd: bool, pub csd_alpha: f32,
    pub window_state: i32,
}
pub fn playanim_toscreen_ex(inp: &ToScreenInputs) -> ToScreenPlan {
    let mut canvas = None;
    let mut checkerboard = false;
    if let Some(ibuf) = inp.ibuf {
        let span_x = (inp.draw_zoom * ibuf.x as f32) / inp.display_size[0] as f32;
        let span_y = (inp.draw_zoom * ibuf.y as f32) / inp.display_size[1] as f32;
        let offs_x = (0.5 * (1.0 - span_x)).clamp(0.0, 1.0);
        let offs_y = (0.5 * (1.0 - span_y)).clamp(0.0, 1.0);
        checkerboard = ibuf.can_contain_alpha;
        canvas = Some([offs_x, offs_x + span_x, offs_y, offs_y + span_y]);
    }
    let status_label = if inp.show_status && inp.font_id != -1 {
        inp.picture.map(|pic| {
            if inp.ibuf.is_some() {
                format!("{} | {:.2} frames/s", pic.filepath,
                    inp.frame_step as f64 / inp.swap_time)
            } else {
                format!("{} | {}", pic.filepath,
                    pic.error_message.as_deref().unwrap_or("<unknown error>"))
            }
        })
    } else { None };
    ToScreenPlan {
        clear_color: [0.1, 0.1, 0.1, 0.0],
        canvas, checkerboard, status_label,
        frame_indicator_x: (inp.frame_indicator_factor != -1.0)
            .then_some(2.0 * inp.frame_indicator_factor - 1.0),
        draw_csd_titlebar: inp.use_window_csd && inp.csd_alpha > 0.0
            && matches!(inp.window_state, 0 | 1),
    }
}
pub fn playanim_toscreen_on_load(
    display_size: [i32; 2], picture: Option<&PlayAnimPict>, ibuf: Option<&ImBufRec>,
) -> ToScreenPlan {
    playanim_toscreen_ex(&ToScreenInputs {
        display_size, picture, ibuf, show_status: false, font_id: -1,
        frame_step: -1, draw_zoom: 1.0, frame_indicator_factor: -1.0,
        swap_time: 0.04, use_window_csd: false, csd_alpha: 0.0, window_state: 0 })
}
pub fn playanim_toscreen(ps: &PlayState, globals: &PlayGlobals) -> ToScreenPlan {
    let picture = ps.picture.and_then(|i| ps.picsbase.get(i));
    let ibuf = picture.and_then(|p| p.ibuf.as_ref());
    let mut indicator = -1.0f32;
    if ps.show_frame_indicator {
        if let (Some(first), Some(last), Some(pic)) =
            (ps.picsbase.first(), ps.picsbase.last(), picture)
        {
            let range = last.frame - first.frame;
            if range > 0 { indicator = pic.frame as f32 / range as f32; }
        }
    }
    let show_status = ps.ghost_data.qual & (WS_QUAL_SHIFT | WS_QUAL_LMOUSE) != 0
        || ibuf.is_none();
    playanim_toscreen_ex(&ToScreenInputs {
        display_size: ps.display_ctx.size, picture, ibuf, show_status,
        font_id: ps.font_id, frame_step: ps.frame_step, draw_zoom: ps.zoom,
        frame_indicator_factor: indicator, swap_time: globals.swap_time,
        use_window_csd: ps.display_ctx.use_window_csd,
        csd_alpha: ps.display_ctx.ui_window_csd_alpha,
        window_state: ps.ghost_data.window_state })
}
// ---- Picture list building ----
pub fn build_pict_list_from_anim(
    pics: &mut Vec<PlayAnimPict>, filepath_first: &str, frame_offset: i32,
    anim_id: Option<u64>, duration_frames: i32,
) -> bool {
    let Some(anim_id) = anim_id else { return false };
    for pic in 0..duration_frames {
        pics.push(PlayAnimPict {
            anim_id: Some(anim_id), frame: pic + frame_offset,
            filepath: format!("{filepath_first} : {:4}", pic + 1),
            ..Default::default() });
    }
    pics.last().map(|p| p.anim_id == Some(anim_id)).unwrap_or(false)
}
/// Decode `head####tail` style sequence names: returns (head, tail, digits, number).
pub fn path_sequence_decode(filepath: &str) -> (String, String, usize, i32) {
    let bytes: Vec<char> = filepath.chars().collect();
    let mut end = bytes.len();
    // Tail is the extension-ish suffix after the last digit run.
    while end > 0 && !bytes[end - 1].is_ascii_digit() { end -= 1; }
    let mut start = end;
    while start > 0 && bytes[start - 1].is_ascii_digit() { start -= 1; }
    if start == end {
        return (filepath.to_string(), String::new(), 0, 0);
    }
    let head: String = bytes[..start].iter().collect();
    let tail: String = bytes[end..].iter().collect();
    let number: String = bytes[start..end].iter().collect();
    (head, tail, end - start, number.parse().unwrap_or(0))
}
pub fn path_sequence_encode(head: &str, tail: &str, digits: usize, number: i32) -> String {
    if digits == 0 { return format!("{head}{tail}"); }
    format!("{head}{number:0digits$}{tail}")
}
pub struct SequenceLoadResult {
    pub filepath: String, pub is_image: bool,
    pub buffer: Result<(Option<Vec<u8>>, usize), String>,
}
/// Build picture records for an image sequence until a non-image or the
/// frame count is reached; file probing/reading is supplied per path.
pub fn build_pict_list_from_image_sequence<F: FnMut(&str) -> SequenceLoadResult>(
    pics: &mut Vec<PlayAnimPict>, filepath_first: &str, frame_offset: i32,
    totframes: i32, frame_step: i32, from_disk: bool, mut load: F,
) {
    let (head, tail, digits, mut frame_nr) = path_sequence_decode(filepath_first);
    let mut filepath = filepath_first.to_string();
    for pic in 0..totframes {
        let result = load(&filepath);
        if !result.is_image { break; }
        let (mem, size, error) = match result.buffer {
            Ok((mem, size)) => (if from_disk { None } else { mem }, size, None),
            Err(e) => (None, 0, Some(e)),
        };
        pics.push(PlayAnimPict { mem, size, filepath: filepath.clone(),
            error_message: error, frame: pic + frame_offset, ..Default::default() });
        frame_nr += frame_step;
        filepath = path_sequence_encode(&head, &tail, digits, frame_nr);
    }
}
pub fn build_pict_list_frame_offset(pics: &[PlayAnimPict]) -> i32 {
    pics.last().map(|p| p.frame + 1).unwrap_or(0)
}
pub fn update_sound_fps(globals: &PlayGlobals) -> Option<f64> {
    if globals.fps_movie != 0.0 {
        Some(1.0 / (globals.swap_time * globals.fps_movie))
    } else { None }
}
pub fn playanim_change_frame_tag(ps: &mut PlayState, cx: i32) {
    ps.need_frame_update = true;
    ps.frame_cursor_x = cx;
}
/// Scrub: map cursor x to a frame index (with the rounding correction).
pub fn playanim_change_frame(ps: &mut PlayState, window_width: i32) -> Option<usize> {
    if !ps.need_frame_update || ps.picsbase.is_empty() || window_width == 0 { return None; }
    let i_last = ps.picsbase.last().unwrap().frame;
    let correct_rounding = (window_width / (i_last + 1)) / 2;
    let i = ((i_last * (ps.frame_cursor_x + correct_rounding)) / window_width)
        .clamp(0, i_last);
    ps.picture = Some(i as usize);
    ps.single_step = true;
    ps.wait = false;
    ps.next_frame = 0;
    ps.need_frame_update = false;
    ps.picture
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AudioAction { Resume { seek_seconds: f64 }, Stop, None }
pub fn playanim_audio_resume(ps: &PlayState, globals: &PlayGlobals, has_source: bool)
    -> AudioAction
{
    if has_source && globals.fps_movie != 0.0 {
        AudioAction::Resume {
            seek_seconds: ps.picture.unwrap_or(0) as f64 / globals.fps_movie }
    } else { AudioAction::None }
}
pub fn playanim_audio_stop(has_playback: bool) -> AudioAction {
    if has_playback { AudioAction::Stop } else { AudioAction::None }
}
// ---- Event handling ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayKey {
    A, I, P, F, Digit(u8), Left, Down, Right, Up, Slash, Zero, Space,
    Enter, Period, Plus, Minus, Esc, Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayEvent {
    Key { key: PlayKey, down: bool },
    Button { button: u8, down: bool, inside_window: bool, cx: i32 }, // 0 L, 1 M, 2 R
    CursorMove { cx: i32, cy: i32, is_latest: bool },
    WindowActivate, WindowDeactivate, WindowSizeOrMove,
    QuitRequest, WindowClose, DpiHintChanged,
    DragDropFiles,
}
/// Handle one event; returns recorded actions (audio/window/drop requests).
pub fn ghost_event_proc(
    ps: &mut PlayState, globals: &mut PlayGlobals, event: &PlayEvent,
    dropped_files: &[String],
) -> Vec<String> {
    let mut actions = vec![];
    if ps.loading {
        if let PlayEvent::Key { key: PlayKey::Esc, .. } = event { ps.loading = false; }
        return actions;
    }
    if ps.wait && !ps.stopped { ps.stopped = true; }
    if ps.wait { globals.total_time = 0.0; }
    match *event {
        PlayEvent::Key { key, down } => {
            let val = down;
            let shift = ps.ghost_data.qual & WS_QUAL_SHIFT != 0;
            let ctrl = ps.ghost_data.qual & WS_QUAL_CTRL != 0;
            match key {
                PlayKey::A if val => ps.no_frame_skip = !ps.no_frame_skip,
                PlayKey::I if val => ps.show_frame_indicator = !ps.show_frame_indicator,
                PlayKey::P if val => ps.pingpong = !ps.pingpong,
                PlayKey::F if val => {
                    let axis = if shift { 1 } else { 0 };
                    ps.draw_flip[axis] = !ps.draw_flip[axis];
                }
                PlayKey::Digit(d) if val || d == 4 => {
                    let fps = match d {
                        1 => 60.0, 2 => 50.0, 3 => 30.0,
                        4 => if shift { 24.0 } else { 25.0 },
                        5 => 20.0, 6 => 15.0, 7 => 12.0, 8 => 10.0, 9 => 6.0,
                        _ => 0.0,
                    };
                    if fps > 0.0 {
                        globals.swap_time = ps.frame_step as f64 / fps;
                        actions.push("update_sound_fps".into());
                    }
                }
                PlayKey::Left if val => {
                    ps.single_step = true; ps.wait = false;
                    actions.push("audio_stop".into());
                    if shift { ps.picture = Some(0); ps.next_frame = 0; }
                    else { ps.next_frame = -1; }
                }
                PlayKey::Down if val => {
                    ps.wait = false; actions.push("audio_stop".into());
                    if shift { ps.next_frame = -1; ps.direction = -1; }
                    else { ps.next_frame = -10; ps.single_step = true; }
                }
                PlayKey::Right if val => {
                    ps.single_step = true; ps.wait = false;
                    actions.push("audio_stop".into());
                    if shift {
                        ps.picture = ps.picsbase.len().checked_sub(1);
                        ps.next_frame = 0;
                    } else { ps.next_frame = 1; }
                }
                PlayKey::Up if val => {
                    ps.wait = false;
                    if shift {
                        ps.next_frame = 1; ps.direction = 1;
                        if !ps.single_step { actions.push("audio_resume".into()); }
                    } else {
                        ps.next_frame = 10; ps.single_step = true;
                        actions.push("audio_stop".into());
                    }
                }
                PlayKey::Slash if val => {
                    if shift {
                        if let Some(pic) = ps.picture.and_then(|i| ps.picsbase.get(i)) {
                            if pic.ibuf.is_some() {
                                actions.push(format!("print_name_speed:{}", pic.filepath));
                            }
                        }
                    } else {
                        globals.swap_time = ps.frame_step as f64 / 5.0;
                        actions.push("update_sound_fps".into());
                    }
                }
                PlayKey::Zero if val => {
                    if ps.once { ps.once = false; ps.wait = false; }
                    else { ps.picture = None; ps.once = true; ps.wait = false; }
                }
                PlayKey::Space if val => {
                    if ps.wait || ps.single_step {
                        ps.wait = false; ps.single_step = false;
                        actions.push("audio_resume".into());
                    } else {
                        ps.single_step = true; ps.wait = true;
                        actions.push("audio_stop".into());
                    }
                }
                PlayKey::Enter if val => {
                    ps.wait = false; ps.single_step = false;
                    actions.push("audio_resume".into());
                }
                PlayKey::Period if val => {
                    if ps.single_step { ps.wait = false; }
                    else {
                        ps.single_step = true; ps.wait = !ps.wait;
                        actions.push("audio_stop".into());
                    }
                }
                PlayKey::Plus if val => {
                    if ctrl { actions.push("window_zoom:+0.1".into()); }
                    else if globals.swap_time > ps.frame_step as f64 / 60.0 {
                        globals.swap_time /= 1.1;
                        actions.push("update_sound_fps".into());
                    }
                }
                PlayKey::Minus if val => {
                    if ctrl { actions.push("window_zoom:-0.1".into()); }
                    else if globals.swap_time < ps.frame_step as f64 / 5.0 {
                        globals.swap_time *= 1.1;
                        actions.push("update_sound_fps".into());
                    }
                }
                PlayKey::Esc => ps.go = false,
                _ => {}
            }
        }
        PlayEvent::Button { button, down, inside_window, cx } => {
            let flag = [WS_QUAL_LMOUSE, WS_QUAL_MMOUSE, WS_QUAL_RMOUSE]
                .get(button as usize).copied().unwrap_or(0);
            if down {
                if inside_window {
                    ps.ghost_data.qual |= flag;
                    if button == 0 { playanim_change_frame_tag(ps, cx); }
                }
            } else {
                ps.ghost_data.qual &= !flag;
            }
        }
        PlayEvent::CursorMove { cx, cy, is_latest } => {
            if ps.display_ctx.use_window_csd {
                let h = ps.ghost_data.window_size[1];
                let (upper, lower) = (h / 6, h / 3);
                ps.display_ctx.ui_window_csd_alpha = if cy > lower || upper == lower {
                    0.0
                } else if cy < upper { 1.0 }
                else { (lower - cy) as f32 / (lower - upper) as f32 };
            }
            if ps.ghost_data.qual & WS_QUAL_LMOUSE != 0 && is_latest {
                let scaled = (cx as f32 * ps.ghost_data.native_pixel_size) as i32;
                playanim_change_frame_tag(ps, scaled);
            }
        }
        PlayEvent::WindowActivate | PlayEvent::WindowDeactivate => {
            ps.display_ctx.ui_window_csd_alpha = 0.0;
            ps.ghost_data.qual &= !WS_QUAL_MOUSE;
        }
        PlayEvent::WindowSizeOrMove => {
            ps.display_ctx.size = ps.ghost_data.window_size;
            if ps.ibuf_size[0] != 0 && ps.ibuf_size[1] != 0 {
                let zoomx = ps.display_ctx.size[0] as f32 / ps.ibuf_size[0] as f32;
                let zoomy = ps.display_ctx.size[1] as f32 / ps.ibuf_size[1] as f32;
                ps.zoom = zoomx.min(zoomy);
            }
            globals.total_time = 0.0;
            actions.push("redraw".into());
        }
        PlayEvent::QuitRequest | PlayEvent::WindowClose => ps.go = false,
        PlayEvent::DpiHintChanged => actions.push("font_scale_from_dpi".into()),
        PlayEvent::DragDropFiles => {
            if !dropped_files.is_empty() {
                ps.args_next = dropped_files.to_vec();
                ps.go = false;
                actions.push(format!("dropped {} file(s)", dropped_files.len()));
            }
        }
    }
    actions
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowOpenPlan { pub pos: [i32; 2], pub size: [i32; 2] }
/// Clamp/halve the requested window to fit the main display.
pub fn playanim_window_open(
    mut pos: [i32; 2], mut size: [i32; 2], screen_size: [u32; 2],
    can_position: bool,
) -> WindowOpenPlan {
    let valid = screen_size[0] > 0 && screen_size[1] > 0;
    let screen = if valid { screen_size } else { [1024, 1024] };
    if valid {
        if can_position { pos[1] = screen[1] as i32 - pos[1] - size[1]; }
    } else { pos = [0, 0]; }
    while size[0] >= screen[0] as i32 || size[1] >= screen[1] as i32 {
        size[0] /= 2; size[1] /= 2;
    }
    size[0] = size[0].max(1); size[1] = size[1].max(1);
    WindowOpenPlan { pos, size }
}
pub fn playanim_window_zoom(ps: &mut PlayState, zoom_offset: f32) -> [i32; 2] {
    if ps.zoom + zoom_offset > 0.0 { ps.zoom += zoom_offset; }
    let nps = if ps.ghost_data.native_pixel_size == 0.0 {
        1.0 } else { ps.ghost_data.native_pixel_size };
    [(ps.zoom * ps.ibuf_size[0] as f32 / nps) as i32,
     (ps.zoom * ps.ibuf_size[1] as f32 / nps) as i32]
}
pub fn playanim_window_font_scale_from_dpi(ps: &mut PlayState) -> bool {
    let scale = ps.ghost_data.dpi_hint as f32 * ps.ghost_data.native_pixel_size / 96.0;
    let font_size = (11.0 * scale + 0.5) as i32;
    let changed = ps.font_size != font_size;
    if changed { ps.font_size = font_size; }
    if ps.display_ctx.ui_scale != scale { ps.display_ctx.ui_scale = scale; }
    changed
}
// ---- Command line / main loop plan ----
#[derive(Clone, Debug, PartialEq)]
pub struct PlayCli {
    pub from_disk: bool, pub window_pos: [i32; 2],
    pub swap_time: Option<f64>, pub frame_start: i32, pub frame_end: i32,
    pub frame_step: i32, pub cache_memory_limit: usize,
    pub filepaths: Vec<String>, pub messages: Vec<String>,
}
pub fn parse_playanim_args(args: &[String], initial_swap_time: f64) -> PlayCli {
    let mut cli = PlayCli { from_disk: false, window_pos: [0, 0], swap_time: None,
        frame_start: -1, frame_end: -1, frame_step: 1, cache_memory_limit: 0,
        filepaths: vec![], messages: vec![] };
    let mut swap_time = initial_swap_time;
    let mut i = 0;
    while i < args.len() && args[i].starts_with('-') && args[i].len() > 1 {
        let opt = args[i].chars().nth(1).unwrap();
        match opt {
            'm' => cli.from_disk = true,
            'p' => {
                if args.len() - i > 2 {
                    cli.window_pos = [args[i + 1].parse().unwrap_or(0),
                                      args[i + 2].parse().unwrap_or(0)];
                    i += 2;
                } else { cli.messages.push("too few arguments for -p (need 2): skipping".into()); }
            }
            'f' => {
                if args.len() - i > 2 {
                    let mut fps: f64 = args[i + 1].parse().unwrap_or(0.0);
                    let fps_base: f64 = args[i + 2].parse().unwrap_or(0.0);
                    if fps == 0.0 { fps = 1.0; cli.messages.push("invalid fps, forcing 1".into()); }
                    swap_time = fps_base / fps;
                    cli.swap_time = Some(swap_time);
                    i += 2;
                } else { cli.messages.push("too few arguments for -f (need 2): skipping".into()); }
            }
            's' if i + 1 < args.len() => {
                cli.frame_start = args[i + 1].parse::<i32>().unwrap_or(0)
                    .clamp(MINFRAME, MAXFRAME);
                i += 1;
            }
            'e' if i + 1 < args.len() => {
                cli.frame_end = args[i + 1].parse::<i32>().unwrap_or(0)
                    .clamp(MINFRAME, MAXFRAME);
                i += 1;
            }
            'j' if i + 1 < args.len() => {
                cli.frame_step = args[i + 1].parse::<i32>().unwrap_or(1).clamp(1, MAXFRAME);
                swap_time *= cli.frame_step as f64;
                cli.swap_time = Some(swap_time);
                i += 1;
            }
            'c' if i + 1 < args.len() => {
                let mb = args[i + 1].parse::<i32>().unwrap_or(0).max(0);
                cli.cache_memory_limit = mb as usize * 1024 * 1024;
                i += 1;
            }
            _ => cli.messages.push(format!("unknown option '{opt}': skipping")),
        }
        i += 1;
    }
    cli.filepaths = args[i..].to_vec();
    cli
}
/// Frame range defaults: one file expands a sequence, many files don't.
pub fn resolve_frame_range(frame_start: i32, frame_end: i32, argc_files: usize)
    -> (i32, i32)
{
    if frame_start == -1 || frame_end == -1 {
        (1, if argc_files == 1 { MAXFRAME } else { 1 })
    } else { (frame_start, frame_end) }
}
/// One playback advance step including frame skipping and once/pingpong
/// end handling. Returns the next picture index, if playback continues.
pub fn advance_picture(
    ps: &mut PlayState, globals: &mut PlayGlobals,
) -> Option<usize> {
    if ps.wait { return ps.picture; }
    ps.wait = ps.single_step;
    if !ps.wait && ps.stopped { ps.stopped = false; }
    let mut picture = ps.picture;
    if picture.is_some() && ps.next_frame != 0 {
        loop {
            picture = playanim_step(picture, ps.picsbase.len(), ps.next_frame as i32);
            if ps.once {
                if let Some(idx) = picture {
                    if idx + 1 == ps.picsbase.len() || idx == 0 { ps.wait = true; }
                }
            }
            if ps.wait || globals.total_time < globals.swap_time || ps.no_frame_skip {
                break;
            }
            globals.total_time -= globals.swap_time;
        }
    }
    ps.picture = picture;
    picture
}
/// Outer loop restart decision for drag & drop re-runs.
pub fn wm_main_playanim_next_args(args_next: Vec<String>) -> Option<Vec<String>> {
    if args_next.is_empty() { None } else { Some(args_next) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn qual_and_contains() {
        let mut g = GhostData::default();
        playanim_event_qual_update(&mut g, &ModifierStates {
            lshift: true, lctrl: true, ..Default::default() }, false);
        assert!(g.qual & WS_QUAL_SHIFT != 0 && g.qual & WS_QUAL_CTRL != 0);
        assert!(playanim_window_contains_point([800, 600], false, 96, 10, 10));
        assert!(!playanim_window_contains_point([800, 600], true, 96, 10, 10));
        assert!(playanim_window_contains_point([800, 600], true, 96, 10, 30));
    }
    #[test] fn cache_evicts_tail() {
        let mut pics: Vec<PlayAnimPict> = (0..35).map(|i| PlayAnimPict {
            frame: i, ibuf: Some(ImBufRec::default()), ..Default::default() }).collect();
        let mut cache = FrameCache::default();
        for i in 0..35 { cache.frame_cache_add(&mut pics, i); }
        cache.frame_cache_limit_apply(&mut pics, Some(34));
        assert_eq!(cache.order.len(), PLAY_FRAME_CACHE_MAX);
        assert!(pics[34].ibuf.is_some() && pics[0].ibuf.is_none());
    }
    #[test] fn sequence_names() {
        let (h, t, d, n) = path_sequence_decode("/tmp/frame_0042.png");
        assert_eq!((h.as_str(), t.as_str(), d, n), ("/tmp/frame_", ".png", 4, 42));
        assert_eq!(path_sequence_encode(&h, &t, d, 43), "/tmp/frame_0043.png");
        let mut pics = vec![];
        build_pict_list_from_image_sequence(&mut pics, "/tmp/f_0001.png", 0, 10, 1, false,
            |path| SequenceLoadResult { filepath: path.into(),
                is_image: !path.ends_with("0004.png"),
                buffer: Ok((Some(vec![1]), 1)) });
        assert_eq!(pics.len(), 3);
    }
    #[test] fn cli_and_keys() {
        let args: Vec<String> = ["-m", "-f", "24", "1", "-s", "5", "a.png"]
            .iter().map(|s| s.to_string()).collect();
        let cli = parse_playanim_args(&args, 0.04);
        assert!(cli.from_disk && cli.frame_start == 5);
        assert_eq!(cli.filepaths, vec!["a.png".to_string()]);
        assert!((cli.swap_time.unwrap() - 1.0 / 24.0).abs() < 1e-9);
        let mut ps = PlayState::default();
        ps.picsbase = (0..10).map(|i| PlayAnimPict { frame: i, ..Default::default() }).collect();
        ps.picture = Some(0);
        let mut g = PlayGlobals::default();
        ghost_event_proc(&mut ps, &mut g, &PlayEvent::Key { key: PlayKey::Space, down: true }, &[]);
        assert!(ps.wait && ps.single_step);
        ghost_event_proc(&mut ps, &mut g, &PlayEvent::Key { key: PlayKey::Esc, down: true }, &[]);
        assert!(!ps.go);
    }
    #[test] fn scrub_mapping() {
        let mut ps = PlayState::default();
        ps.picsbase = (0..100).map(|i| PlayAnimPict { frame: i, ..Default::default() }).collect();
        playanim_change_frame_tag(&mut ps, 500);
        assert_eq!(playanim_change_frame(&mut ps, 1000), Some(49));
    }
}
