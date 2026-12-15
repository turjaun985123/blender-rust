//! FFmpeg container-type and preset enumerations used by movie
//! output settings. Values are stored in files, so they are fixed.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/MOV_enums.hh";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FfmpegContainer {
    Mpeg1 = 0,
    Mpeg2 = 1,
    Mpeg4 = 2,
    Avi = 3,
    Mov = 4,
    Dv = 5,
    H264 = 6,
    Xvid = 7,
    Flv = 8,
    Mkv = 9,
    Ogg = 10,
    Invalid = 11,
    Webm = 12,
    Av1 = 13,
}

pub const FFMPEG_MPEG1: i32 = 0;
pub const FFMPEG_MPEG2: i32 = 1;
pub const FFMPEG_MPEG4: i32 = 2;
pub const FFMPEG_AVI: i32 = 3;
pub const FFMPEG_MOV: i32 = 4;
pub const FFMPEG_DV: i32 = 5;
pub const FFMPEG_H264: i32 = 6;
pub const FFMPEG_XVID: i32 = 7;
pub const FFMPEG_FLV: i32 = 8;
pub const FFMPEG_MKV: i32 = 9;
pub const FFMPEG_OGG: i32 = 10;
pub const FFMPEG_INVALID: i32 = 11;
pub const FFMPEG_WEBM: i32 = 12;
pub const FFMPEG_AV1: i32 = 13;

impl FfmpegContainer {
    pub fn from_i32(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::Mpeg1, 1 => Self::Mpeg2, 2 => Self::Mpeg4,
            3 => Self::Avi, 4 => Self::Mov, 5 => Self::Dv,
            6 => Self::H264, 7 => Self::Xvid, 8 => Self::Flv,
            9 => Self::Mkv, 10 => Self::Ogg, 11 => Self::Invalid,
            12 => Self::Webm, 13 => Self::Av1,
            _ => return None,
        })
    }
    /// Typical file extension for the container.
    pub fn extension(&self) -> Option<&'static str> {
        Some(match self {
            Self::Mpeg1 | Self::Mpeg2 | Self::Mpeg4 => ".mpg",
            Self::Avi | Self::Xvid => ".avi",
            Self::Mov | Self::H264 => ".mov",
            Self::Dv => ".dv",
            Self::Flv => ".flv",
            Self::Mkv | Self::Av1 => ".mkv",
            Self::Ogg => ".ogv",
            Self::Webm => ".webm",
            Self::Invalid => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FfmpegPreset {
    None = 0,
    H264 = 1,
    Theora = 2,
    Xvid = 3,
    Av1 = 4,
}

pub const FFMPEG_PRESET_NONE: i32 = 0;
pub const FFMPEG_PRESET_H264: i32 = 1;
pub const FFMPEG_PRESET_THEORA: i32 = 2;
pub const FFMPEG_PRESET_XVID: i32 = 3;
pub const FFMPEG_PRESET_AV1: i32 = 4;

impl FfmpegPreset {
    pub fn from_i32(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::None, 1 => Self::H264, 2 => Self::Theora,
            3 => Self::Xvid, 4 => Self::Av1,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn values_roundtrip() {
        assert_eq!(FfmpegContainer::Mkv as i32, FFMPEG_MKV);
        assert_eq!(FfmpegContainer::from_i32(12), Some(FfmpegContainer::Webm));
        assert_eq!(FfmpegContainer::from_i32(99), None);
        assert_eq!(FfmpegPreset::from_i32(FFMPEG_PRESET_AV1),
                   Some(FfmpegPreset::Av1));
        assert_eq!(FfmpegContainer::Invalid.extension(), None);
    }
}
