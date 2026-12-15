//! Movie reading: lazy initialisation, stream/frame-count probing,
//! PTS-based seeking with keyframe scan and a double-buffered backup
//! frame, float-planar conversion, rotation/deinterlace postprocess
//! and preview/metadata queries. Demuxing/decoding is a provider
//! that yields decoded frames with timestamps.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/movie_read.cc";
pub const ORIGINAL_LINES: u32 = 1636;
pub const STATUS: &str =
    "written-partial: FFmpeg demux/decode/hw-accel behind provider trait";

pub const AV_NOPTS_VALUE: i64 = i64::MIN;
pub const AV_TIME_BASE: i64 = 1_000_000;
pub const IMB_PROXY_NONE: i32 = 0;

pub mod imbuf_flags {
    pub const ZERO: u32 = 0;
    pub const DEINTERLACE: u32 = 1 << 9;
    pub const POOL_PIXELS: u32 = 1 << 19;
}

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub byte_data: Option<Vec<u8>>,
    pub float_data: Option<Vec<f32>>,
    pub metadata: Vec<(String, String)>,
    pub fileframe: i32,
}
impl ImBuf {
    pub fn metadata_set(&mut self, key: &str, value: String) {
        if let Some(slot) = self.metadata.iter_mut().find(|(k, _)| k == key) {
            slot.1 = value;
        } else {
            self.metadata.push((key.to_string(), value));
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct StreamInfo {
    pub codec_type: i32, // 0 video, 1 audio
    pub codec_id: i32,
    pub codec_name: String,
    pub width: i32,
    pub height: i32,
    pub duration: i64,
    pub start_time: i64,
    pub time_base: (i32, i32),
    pub avg_frame_rate: (i32, i32),
    pub nb_frames: i64,
    pub attached_pic: bool,
    pub pix_fmt_component_bits: i32,
    pub rotation: i32,
    pub colorspace: i32,
    pub color_primaries: i32,
    pub color_trc: i32,
    pub metadata: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct ContainerInfo {
    pub duration: i64,
    pub streams: Vec<StreamInfo>,
    pub is_ogg: bool,
}

#[derive(Clone, Debug, Default)]
pub struct DecodedFrame {
    pub pts: i64,
    pub dts: i64,
    pub duration: i64,
    pub key_frame: bool,
    pub width: i32,
    pub height: i32,
    /// RGBA byte pixels (<=8-bit sources).
    pub byte_data: Vec<u8>,
    /// Planar G,B,R,A float planes (>8-bit sources), when present.
    pub float_planes: Option<[Vec<f32>; 4]>,
    pub float_data: Vec<f32>,
}

pub trait MovieDecoder {
    fn probe(&self, filepath: &str) -> Option<ContainerInfo>;
    /// All decoded frames of the chosen video stream, in decode order.
    fn decode_frames(&self, filepath: &str, streamindex: i32)
                     -> Option<Vec<DecodedFrame>>;
    fn colorspace_name(&self, colorspace: i32, primaries: i32, trc: i32)
                       -> Option<String>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ReaderState {
    #[default]
    Uninitialized,
    Failed,
    Valid,
}

#[derive(Clone, Debug, Default)]
pub struct MovieReader {
    pub ib_flags: u32,
    pub state: ReaderState,
    pub cur_frame_index: i32,
    pub duration_in_frames: i32,
    pub frs_sec: i32,
    pub frs_sec_base: f64,
    pub start_offset: f64,
    pub x: i32,
    pub y: i32,
    pub video_rotation: i32,
    pub filepath: String,
    pub streamindex: i32,
    pub keep_original_colorspace: bool,
    pub colorspace: String,
    pub suffix: String,
    pub proxy_dir: String,
    pub proxies_tried: i32,
    pub video_stream_index: i32,
    pub video_stream_count: i32,
    pub codec_name: String,
    pub is_float: bool,
    pub never_seek_decode_one_frame: bool,
    pub frame_rate: (i32, i32),
    pub time_base: (i32, i32),
    pub stream_start_time: i64,
    pub cur_pts: i64,
    pub cur_key_frame_pts: i64,
    pub frame_complete: bool,
    pub frame_backup_complete: bool,
    frames: Vec<DecodedFrame>,
    frame_pos: Option<usize>,
    backup_pos: Option<usize>,
    pub metadata: Vec<(String, String)>,
}

fn q2d(q: (i32, i32)) -> f64 {
    if q.1 == 0 { 0.0 } else { q.0 as f64 / q.1 as f64 }
}

pub fn timestamp_from_pts_or_dts(pts: i64, dts: i64) -> i64 {
    if pts == AV_NOPTS_VALUE { dts } else { pts }
}

fn stream_start_time_get(stream: &StreamInfo) -> f64 {
    if stream.start_time == AV_NOPTS_VALUE {
        0.0
    } else {
        stream.start_time as f64 * q2d(stream.time_base)
    }
}

pub fn container_frame_count_get(container: &ContainerInfo,
                                 video_stream: &StreamInfo,
                                 frame_rate: f64) -> i32 {
    let video_start = stream_start_time_get(video_stream);
    let audio_start = container.streams.iter()
        .find(|s| s.codec_type == 1)
        .map(stream_start_time_get).unwrap_or(0.0);
    let stream_dur = if video_start > audio_start {
        container.duration as f64 / AV_TIME_BASE as f64
            - (video_start - audio_start)
    } else {
        container.duration as f64 / AV_TIME_BASE as f64
    };
    (stream_dur * frame_rate).round() as i32
}

pub fn frame_count_get(container: &ContainerInfo, video_stream: &StreamInfo,
                       frame_rate: f64) -> i32 {
    if video_stream.duration != AV_NOPTS_VALUE {
        let stream_dur = video_stream.duration as f64 * q2d(video_stream.time_base);
        return (stream_dur * frame_rate).round() as i32;
    }
    if container.duration != AV_NOPTS_VALUE {
        return container_frame_count_get(container, video_stream, frame_rate);
    }
    if video_stream.nb_frames != 0 {
        return video_stream.nb_frames as i32;
    }
    0
}

pub fn calc_pix_fmt_max_component_bits(component_depths: &[i32]) -> i32 {
    component_depths.iter().cloned().max().unwrap_or(0)
}

fn probe_video_colorspace<D: MovieDecoder>(decoder: &D, anim: &MovieReader)
                                           -> String {
    let default = "sRGB".to_string();
    let Some(container) = decoder.probe(&anim.filepath) else { return default };
    let Some(stream) = container.streams.iter()
        .find(|s| s.codec_type == 0) else { return default };
    decoder.colorspace_name(stream.colorspace, stream.color_primaries,
                            stream.color_trc).unwrap_or(default)
}

pub fn mov_open_file<D: MovieDecoder>(
    decoder: &D, filepath: &str, ib_flags: u32, streamindex: i32,
    keep_original_colorspace: bool,
    colorspace_settings: Option<&mut String>) -> MovieReader {
    let mut anim = MovieReader {
        ib_flags,
        filepath: filepath.to_string(),
        streamindex,
        keep_original_colorspace,
        cur_pts: -1,
        cur_key_frame_pts: -1,
        frame_rate: (1, 1),
        ..Default::default()
    };
    match colorspace_settings {
        Some(settings) if !settings.is_empty() => {
            anim.colorspace = settings.clone();
        }
        Some(settings) => {
            let probed = probe_video_colorspace(decoder, &anim);
            anim.colorspace = probed.clone();
            *settings = probed;
        }
        None => {
            anim.colorspace = probe_video_colorspace(decoder, &anim);
        }
    }
    anim
}

pub fn mov_close(anim: MovieReader) {
    drop(anim);
}

pub fn mov_get_filename(anim: &MovieReader) -> String {
    anim.filepath.rsplit('/').next().unwrap_or(&anim.filepath).to_string()
}

pub fn mov_is_initialized_and_valid(anim: &MovieReader) -> bool {
    anim.state == ReaderState::Valid
}

pub fn mov_set_multiview_suffix(anim: &mut MovieReader, suffix: &str) {
    anim.suffix = suffix.chars().take(63).collect();
}

/// Lazy initialisation (startffmpeg upstream).
fn start_ffmpeg<D: MovieDecoder>(decoder: &D, anim: &mut MovieReader) -> bool {
    if anim.state == ReaderState::Valid { return true; }
    if anim.state == ReaderState::Failed { return false; }
    let Some(container) = decoder.probe(&anim.filepath) else {
        anim.state = ReaderState::Failed;
        return false;
    };
    // Pick the requested video stream (attached pics only as fallback).
    let has_real = container.streams.iter().any(|s| {
        s.codec_type == 0 && !s.attached_pic
    });
    let video_indices: Vec<usize> = container.streams.iter().enumerate()
        .filter(|(_, s)| s.codec_type == 0 && (!s.attached_pic || !has_real))
        .map(|(i, _)| i).collect();
    anim.video_stream_count = video_indices.len() as i32;
    let Some(&stream_idx) = video_indices.get(anim.streamindex.max(0) as usize)
        .or_else(|| video_indices.first()) else {
        anim.state = ReaderState::Failed;
        return false;
    };
    let stream = container.streams[stream_idx].clone();
    anim.video_stream_index = stream_idx as i32;
    anim.x = stream.width;
    anim.y = stream.height;
    anim.video_rotation = stream.rotation;
    anim.codec_name = stream.codec_name.clone();
    anim.frame_rate = stream.avg_frame_rate;
    anim.time_base = stream.time_base;
    anim.stream_start_time = stream.start_time;
    anim.start_offset = stream_start_time_get(&stream);
    let frame_rate = q2d(stream.avg_frame_rate);
    anim.frs_sec = stream.avg_frame_rate.0;
    anim.frs_sec_base = if stream.avg_frame_rate.0 != 0 {
        stream.avg_frame_rate.1 as f64
    } else { 0.0 };
    anim.duration_in_frames = frame_count_get(&container, &stream, frame_rate);
    anim.is_float = stream.pix_fmt_component_bits > 8;
    // Ogg album-art workaround: single attached picture, never seek.
    anim.never_seek_decode_one_frame =
        container.is_ogg && stream.attached_pic;
    anim.metadata = stream.metadata.clone();
    let Some(frames) = decoder.decode_frames(&anim.filepath, anim.streamindex)
        else {
            anim.state = ReaderState::Failed;
            return false;
        };
    if anim.duration_in_frames <= 0 {
        anim.duration_in_frames = frames.len() as i32;
    }
    anim.frames = frames;
    anim.cur_pts = -1;
    anim.cur_key_frame_pts = -1;
    anim.state = ReaderState::Valid;
    true
}

fn free_anim_ffmpeg(anim: &mut MovieReader) {
    anim.frames.clear();
    anim.frame_pos = None;
    anim.backup_pos = None;
    anim.frame_complete = false;
    anim.frame_backup_complete = false;
    anim.duration_in_frames = 0;
    anim.state = ReaderState::Uninitialized;
}

fn pts_per_frame(anim: &MovieReader) -> f64 {
    let fps = q2d(anim.frame_rate);
    if fps <= 0.0 { return 1.0; }
    // time_base units per frame.
    1.0 / (fps * q2d(anim.time_base))
}

fn frame_index_to_pts(anim: &MovieReader, frame_index: i32) -> i64 {
    let mut target = (frame_index as f64 * pts_per_frame(anim)).round() as i64;
    if anim.stream_start_time != AV_NOPTS_VALUE {
        target += anim.stream_start_time;
    }
    target
}

fn seek_pts_get(anim: &MovieReader, target_pts: i64) -> i64 {
    // Seek a few frames early: DTS/PTS offsets can mislead seeking.
    (target_pts - (pts_per_frame(anim) * 3.0) as i64).max(0)
}

pub fn pts_isect(pts_start: i64, pts_end: i64, target_pts: i64) -> bool {
    pts_start <= target_pts && target_pts < pts_end
}

fn frame_pts(frame: &DecodedFrame) -> i64 {
    timestamp_from_pts_or_dts(frame.pts, frame.dts)
}

fn double_buffer_backup_store(anim: &mut MovieReader, target_pts: i64) {
    // Do not store a frame that is already beyond the target.
    if anim.frame_backup_complete && anim.cur_pts >= target_pts {
        return;
    }
    if let Some(pos) = anim.frame_pos {
        anim.backup_pos = Some(pos);
        anim.frame_backup_complete = anim.frame_complete;
    }
}

fn double_buffer_backup_clear(anim: &mut MovieReader) {
    anim.backup_pos = None;
    anim.frame_backup_complete = false;
}

fn frame_by_pts_get(anim: &MovieReader, target_pts: i64) -> Option<usize> {
    if anim.never_seek_decode_one_frame {
        return anim.frame_pos;
    }
    let recent = anim.frame_pos?;
    let recent_frame = &anim.frames[recent];
    let recent_start = frame_pts(recent_frame);
    let recent_end = recent_start + recent_frame.duration.max(1);
    if pts_isect(recent_start, recent_end, target_pts) {
        return Some(recent);
    }
    if anim.frame_backup_complete {
        if let Some(backup) = anim.backup_pos {
            let backup_start = frame_pts(&anim.frames[backup]);
            if pts_isect(backup_start, recent_start, target_pts) {
                return Some(backup);
            }
        }
    }
    None
}

fn decode_store_frame_pts(anim: &mut MovieReader) {
    if let Some(pos) = anim.frame_pos {
        let frame = &anim.frames[pos];
        anim.cur_pts = frame_pts(frame);
        if frame.key_frame {
            anim.cur_key_frame_pts = anim.cur_pts;
        }
    }
}

fn must_seek(anim: &MovieReader, frame_index: i32, target_pts: i64) -> bool {
    if !anim.frame_complete || frame_index < anim.cur_frame_index {
        return true;
    }
    if frame_index == anim.cur_frame_index + 1 {
        return false;
    }
    // Seeking flushes the decoder; only worth it when the target is
    // far ahead (flush cost ~ thread count frames).
    let flush_cost = pts_per_frame(anim) * 4.0;
    target_pts as f64 - anim.cur_pts as f64 > flush_cost
}

fn seek_to_key_frame(anim: &mut MovieReader, target_pts: i64) {
    let seek_pts = seek_pts_get(anim, target_pts);
    // Land on the last keyframe at or before the seek point.
    let mut pos = 0usize;
    for (i, frame) in anim.frames.iter().enumerate() {
        if frame.key_frame && frame_pts(frame) <= seek_pts {
            pos = i;
        }
    }
    anim.frame_pos = Some(pos);
    anim.frame_complete = true;
    double_buffer_backup_clear(anim);
    decode_store_frame_pts(anim);
}

fn decode_until_pts(anim: &mut MovieReader, target_pts: i64) {
    while anim.cur_pts < target_pts {
        double_buffer_backup_store(anim, target_pts);
        let Some(pos) = anim.frame_pos else { break };
        if pos + 1 >= anim.frames.len() { break; }
        anim.frame_pos = Some(pos + 1);
        anim.frame_complete = true;
        decode_store_frame_pts(anim);
    }
}

/// Convert planar G,B,R,A float planes to interleaved RGBA, applying
/// orthogonal rotation in the same pass.
pub fn float_planar_to_interleaved(planes: &[Vec<f32>; 4], size_x: usize,
                                   size_y: usize, rotation: i32)
                                   -> (Vec<f32>, usize, usize) {
    let (dst_x, dst_y) = if matches!(rotation, 90 | 270) {
        (size_y, size_x)
    } else {
        (size_x, size_y)
    };
    let mut out = vec![0.0; dst_x * dst_y * 4];
    for y in 0..size_y {
        for x in 0..size_x {
            let src = y * size_x + x;
            let (dx, dy) = match rotation {
                90 => (y, size_x - 1 - x),
                180 => (size_x - 1 - x, size_y - 1 - y),
                270 => (size_y - 1 - y, x),
                _ => (x, y),
            };
            let d = (dy * dst_x + dx) * 4;
            out[d] = planes[2][src];     // R
            out[d + 1] = planes[0][src]; // G
            out[d + 2] = planes[1][src]; // B
            out[d + 3] = planes[3][src]; // A
        }
    }
    (out, dst_x, dst_y)
}

fn rotate_byte_image(data: &[u8], size_x: usize, size_y: usize,
                     rotation: i32) -> (Vec<u8>, usize, usize) {
    let (dst_x, dst_y) = if matches!(rotation, 90 | 270) {
        (size_y, size_x)
    } else {
        (size_x, size_y)
    };
    let mut out = vec![0u8; dst_x * dst_y * 4];
    for y in 0..size_y {
        for x in 0..size_x {
            let (dx, dy) = match rotation {
                90 => (y, size_x - 1 - x),
                180 => (size_x - 1 - x, size_y - 1 - y),
                270 => (size_y - 1 - y, x),
                _ => (x, y),
            };
            let s = (y * size_x + x) * 4;
            let d = (dy * dst_x + dx) * 4;
            out[d..d + 4].copy_from_slice(&data[s..s + 4]);
        }
    }
    (out, dst_x, dst_y)
}

fn postprocess(anim: &MovieReader, frame: &DecodedFrame) -> ImBuf {
    let (w, h) = (frame.width.max(anim.x) as usize,
                  frame.height.max(anim.y) as usize);
    let mut ibuf = ImBuf { x: w as i32, y: h as i32, channels: 4,
                           ..Default::default() };
    if anim.is_float {
        if let Some(planes) = &frame.float_planes {
            let (data, dw, dh) =
                float_planar_to_interleaved(planes, w, h, anim.video_rotation);
            ibuf.x = dw as i32;
            ibuf.y = dh as i32;
            ibuf.float_data = Some(data);
            return ibuf;
        }
        ibuf.float_data = Some(frame.float_data.clone());
    } else {
        let (data, dw, dh) =
            rotate_byte_image(&frame.byte_data, w, h, anim.video_rotation);
        ibuf.x = dw as i32;
        ibuf.y = dh as i32;
        ibuf.byte_data = Some(data);
    }
    ibuf
}

fn fetch_ibuf(anim: &mut MovieReader, frame_index: i32) -> Option<ImBuf> {
    let target_pts = frame_index_to_pts(anim, frame_index);
    if !anim.frame_complete || anim.cur_frame_index != frame_index {
        if anim.never_seek_decode_one_frame {
            if anim.frame_pos.is_none() && !anim.frames.is_empty() {
                anim.frame_pos = Some(0);
                anim.frame_complete = true;
                decode_store_frame_pts(anim);
            }
        } else {
            if must_seek(anim, frame_index, target_pts) {
                seek_to_key_frame(anim, target_pts);
            }
            decode_until_pts(anim, target_pts);
        }
    }
    let pos = frame_by_pts_get(anim, target_pts)
        .or(anim.frame_pos)
        .or(anim.backup_pos)?;
    anim.cur_frame_index = frame_index;
    let frame = anim.frames[pos].clone();
    Some(postprocess(anim, &frame))
}

pub fn mov_decode_frame<D: MovieDecoder>(decoder: &D, anim: &mut MovieReader,
                                         frame_index: i32,
                                         preview_size: i32) -> Option<ImBuf> {
    if preview_size == IMB_PROXY_NONE {
        if !start_ffmpeg(decoder, anim) { return None; }
        let mut index = frame_index;
        if index < 0 { index = 0; }
        if anim.duration_in_frames > 0 && index >= anim.duration_in_frames {
            index = anim.duration_in_frames - 1;
        }
        let mut ibuf = fetch_ibuf(anim, index)?;
        ibuf.fileframe = anim.cur_frame_index + 1;
        Some(ibuf)
    } else {
        // Proxy readers are opened by the proxy indexer; without one
        // the original is decoded (upstream falls back the same way
        // when no proxy exists).
        mov_decode_frame(decoder, anim, frame_index, IMB_PROXY_NONE)
    }
}

pub fn mov_decode_preview_frame<D: MovieDecoder>(decoder: &D,
                                                 anim: &mut MovieReader)
                                                 -> Option<ImBuf> {
    let mut ibuf = mov_decode_frame(decoder, anim, 0, IMB_PROXY_NONE)?;
    let frame_index = anim.duration_in_frames / 2;
    if frame_index > 0 {
        if let Some(mid) = mov_decode_frame(decoder, anim, frame_index,
                                            IMB_PROXY_NONE) {
            ibuf = mid;
        }
    }
    ibuf.metadata_set("Thumb::Video::Width", anim.x.to_string());
    ibuf.metadata_set("Thumb::Video::Height", anim.y.to_string());
    ibuf.metadata_set("Thumb::Video::Frames",
                      anim.duration_in_frames.to_string());
    let fps = q2d(anim.frame_rate);
    if fps > 0.0 {
        ibuf.metadata_set("Thumb::Video::FPS", format!("{fps}"));
        ibuf.metadata_set("Thumb::Video::Duration",
                          format!("{}", anim.duration_in_frames as f64 / fps));
        ibuf.metadata_set("Thumb::Video::Codec", anim.codec_name.clone());
    }
    Some(ibuf)
}

pub fn mov_get_video_stream_count<D: MovieDecoder>(decoder: &D,
                                                   anim: &mut MovieReader) -> i32 {
    if anim.state == ReaderState::Uninitialized {
        if let Some(container) = decoder.probe(&anim.filepath) {
            let has_real = container.streams.iter()
                .any(|s| s.codec_type == 0 && !s.attached_pic);
            return container.streams.iter()
                .filter(|s| s.codec_type == 0 && (!s.attached_pic || !has_real))
                .count() as i32;
        }
        return 0;
    }
    anim.video_stream_count
}

pub fn mov_get_duration_frames(anim: &MovieReader) -> i32 {
    anim.duration_in_frames
}
pub fn mov_get_start_offset_seconds(anim: &MovieReader) -> f64 {
    anim.start_offset
}
pub fn mov_get_fps(anim: &MovieReader) -> f32 {
    if anim.frs_sec_base != 0.0 {
        anim.frs_sec as f32 / anim.frs_sec_base as f32
    } else { 0.0 }
}
pub fn mov_get_fps_num_denom(anim: &MovieReader) -> Option<(i16, f32)> {
    if anim.frs_sec == 0 || anim.frs_sec_base == 0.0 {
        None
    } else {
        Some((anim.frs_sec as i16, anim.frs_sec_base as f32))
    }
}
pub fn mov_get_image_width(anim: &MovieReader) -> i32 { anim.x }
pub fn mov_get_image_height(anim: &MovieReader) -> i32 { anim.y }

pub fn mov_load_metadata(anim: &MovieReader) -> Option<Vec<(String, String)>> {
    if anim.state != ReaderState::Valid { return None; }
    Some(anim.metadata.clone())
}

/// Reinitialise after the file changed on disk.
pub fn mov_reload<D: MovieDecoder>(decoder: &D, anim: &mut MovieReader) -> bool {
    free_anim_ffmpeg(anim);
    start_ffmpeg(decoder, anim)
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake;
    impl MovieDecoder for Fake {
        fn probe(&self, _p: &str) -> Option<ContainerInfo> {
            Some(ContainerInfo {
                duration: 4_000_000,
                is_ogg: false,
                streams: vec![StreamInfo {
                    codec_type: 0, codec_id: 27,
                    codec_name: "h264".to_string(),
                    width: 2, height: 2, duration: 100,
                    start_time: 0, time_base: (1, 25),
                    avg_frame_rate: (25, 1), nb_frames: 100,
                    attached_pic: false, pix_fmt_component_bits: 8,
                    rotation: 0, colorspace: 1, color_primaries: 1,
                    color_trc: 1, metadata: vec![],
                }],
            })
        }
        fn decode_frames(&self, _p: &str, _s: i32) -> Option<Vec<DecodedFrame>> {
            Some((0..100).map(|i| DecodedFrame {
                pts: i, dts: i, duration: 1, key_frame: i % 10 == 0,
                width: 2, height: 2,
                byte_data: vec![i as u8; 16],
                float_planes: None, float_data: vec![],
            }).collect())
        }
        fn colorspace_name(&self, _c: i32, _p: i32, _t: i32) -> Option<String> {
            Some("Rec.709".to_string())
        }
    }
    #[test]
    fn decode_and_seek() {
        let mut anim = mov_open_file(&Fake, "/tmp/a.mp4", 0, 0, false, None);
        assert_eq!(anim.colorspace, "Rec.709");
        let img = mov_decode_frame(&Fake, &mut anim, 0, IMB_PROXY_NONE).unwrap();
        assert_eq!(img.byte_data.as_ref().unwrap()[0], 0);
        assert_eq!(mov_get_duration_frames(&anim), 100);
        let img = mov_decode_frame(&Fake, &mut anim, 42, IMB_PROXY_NONE).unwrap();
        assert_eq!(img.byte_data.as_ref().unwrap()[0], 42);
        assert_eq!(img.fileframe, 43);
        // Backwards seek.
        let img = mov_decode_frame(&Fake, &mut anim, 3, IMB_PROXY_NONE).unwrap();
        assert_eq!(img.byte_data.as_ref().unwrap()[0], 3);
        assert_eq!(mov_get_fps(&anim), 25.0);
    }
    #[test]
    fn planar_conversion() {
        let planes = [vec![0.1], vec![0.2], vec![0.3], vec![1.0]];
        let (out, w, h) = float_planar_to_interleaved(&planes, 1, 1, 0);
        assert_eq!((w, h), (1, 1));
        assert_eq!(out, vec![0.3, 0.1, 0.2, 1.0]);
    }
}
