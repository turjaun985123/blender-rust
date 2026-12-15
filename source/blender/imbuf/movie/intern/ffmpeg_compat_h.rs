//! FFmpeg version-compatibility helpers, modelled over plain records:
//! timestamp fallback, buffer alignment, display-matrix rotation and
//! supported-config queries.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/ffmpeg_compat.h";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str =
    "written-partial: FFmpeg config queries modelled over codec record fields";

pub const AV_NOPTS_VALUE: i64 = i64::MIN;

/// Minimum supported FFmpeg is 7.1 (libavformat 61.7.100).
pub const MIN_LIBAVFORMAT_VERSION: (u32, u32, u32) = (61, 7, 100);

pub fn av_version_int(major: u32, minor: u32, micro: u32) -> u32 {
    (major << 16) | (minor << 8) | micro
}
pub fn ffmpeg_version_supported(libavformat: (u32, u32, u32)) -> bool {
    av_version_int(libavformat.0, libavformat.1, libavformat.2)
        >= av_version_int(MIN_LIBAVFORMAT_VERSION.0,
                          MIN_LIBAVFORMAT_VERSION.1,
                          MIN_LIBAVFORMAT_VERSION.2)
}

/// Some videos have no PTS; fall back to DTS (frames are then in
/// presentation order, so DTS acts as PTS).
pub fn timestamp_from_pts_or_dts(pts: i64, dts: i64) -> i64 {
    if pts == AV_NOPTS_VALUE { dts } else { pts }
}

#[derive(Clone, Debug, Default)]
pub struct AvFrame {
    pub pts: i64,
    pub pkt_dts: i64,
    pub duration: i64,
    pub width: i32,
    pub height: i32,
    pub format: i32,
    pub key_frame: bool,
}
pub fn av_get_pts_from_frame(frame: &AvFrame) -> i64 {
    timestamp_from_pts_or_dts(frame.pts, frame.pkt_dts)
}

/// At least 64 bytes (AVX-512), or the platform's required alignment.
pub fn ffmpeg_get_buffer_alignment(cpu_max_align: usize) -> usize {
    cpu_max_align.max(64)
}

#[derive(Clone, Debug, Default)]
pub struct AvStream {
    /// Display matrix side data (9 x i32 fixed point), if present.
    pub display_matrix: Option<[i32; 9]>,
    pub codec_id: i32,
    pub width: i32,
    pub height: i32,
}

pub fn ffmpeg_copy_display_matrix(src: &AvStream, dst: &mut AvStream) {
    if let Some(matrix) = src.display_matrix {
        dst.display_matrix = Some(matrix);
    }
}

/// Rotation in degrees from a display matrix, converted from
/// FFmpeg's [-180, 180] convention to [0, 360) with flipped sign.
/// The matrix is 16.16 fixed point for the 2x2 part.
pub fn display_rotation_degrees(matrix: &[i32; 9]) -> f64 {
    let a = matrix[0] as f64 / 65536.0;
    let b = matrix[1] as f64 / 65536.0;
    // av_display_rotation_get: atan2(b, a) in degrees, negated there.
    -(b.atan2(a) * 180.0 / std::f64::consts::PI)
}

pub fn ffmpeg_get_video_rotation(stream: &AvStream) -> i32 {
    match &stream.display_matrix {
        Some(matrix) => {
            let mut theta = -display_rotation_degrees(matrix);
            if theta < 0.0 { theta += 360.0; }
            theta as i32
        }
        None => 0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct AvCodec {
    pub name: String,
    pub id: i32,
    pub pix_fmts: Vec<i32>,
    pub sample_fmts: Vec<i32>,
    pub sample_rates: Vec<i32>,
    pub capabilities: u32,
}

/// Supported-config queries; None when the codec does not publish a
/// list (meaning "any" to callers).
pub fn ffmpeg_get_pix_fmts<'a>(_context: Option<&AvCodecContext>,
                               codec: &'a AvCodec) -> Option<&'a [i32]> {
    if codec.pix_fmts.is_empty() { None } else { Some(&codec.pix_fmts) }
}
pub fn ffmpeg_get_sample_fmts<'a>(_context: Option<&AvCodecContext>,
                                  codec: &'a AvCodec) -> Option<&'a [i32]> {
    if codec.sample_fmts.is_empty() { None } else { Some(&codec.sample_fmts) }
}
pub fn ffmpeg_get_sample_rates<'a>(_context: Option<&AvCodecContext>,
                                   codec: &'a AvCodec) -> Option<&'a [i32]> {
    if codec.sample_rates.is_empty() { None } else { Some(&codec.sample_rates) }
}

#[derive(Clone, Debug, Default)]
pub struct AvCodecContext {
    pub codec_id: i32,
    pub width: i32,
    pub height: i32,
    pub pix_fmt: i32,
    pub sample_fmt: i32,
    pub sample_rate: i32,
    pub channels: i32,
    pub time_base: (i32, i32),
    pub framerate: (i32, i32),
    pub gop_size: i32,
    pub bit_rate: i64,
    pub colorspace: i32,
    pub color_primaries: i32,
    pub color_trc: i32,
    pub color_range: i32,
    pub profile: i32,
    pub thread_count: i32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timestamps_and_alignment() {
        assert_eq!(timestamp_from_pts_or_dts(AV_NOPTS_VALUE, 42), 42);
        assert_eq!(timestamp_from_pts_or_dts(7, 42), 7);
        assert_eq!(ffmpeg_get_buffer_alignment(16), 64);
        assert_eq!(ffmpeg_get_buffer_alignment(128), 128);
        assert!(ffmpeg_version_supported((61, 7, 100)));
        assert!(!ffmpeg_version_supported((60, 16, 100)));
    }
    #[test]
    fn rotation_identity() {
        let stream = AvStream {
            display_matrix: Some([65536, 0, 0, 0, 65536, 0, 0, 0, 1 << 30]),
            ..Default::default()
        };
        assert_eq!(ffmpeg_get_video_rotation(&stream), 0);
        assert_eq!(ffmpeg_get_video_rotation(&AvStream::default()), 0);
    }
}
