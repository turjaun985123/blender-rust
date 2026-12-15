//! `bpy.app.ffmpeg` struct sequence.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app_ffmpeg.cc";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing) (PyStructSequence); FFmpeg library version queries";

pub const STRUCT_NAME: &str = "bpy.app.ffmpeg";
pub const STRUCT_DOC: &str =
    "This module contains information about FFmpeg blender is linked against";
pub const LIBRARIES: &[&str] = &["avcodec", "avdevice", "avformat", "avutil", "swscale"];
pub const USER_CREATABLE: bool = false;
/// Field names: `supported`, then `<lib>_version` / `<lib>_version_string`
/// per library, in `LIBRARIES` order.
pub fn field_names() -> Vec<String> {
    let mut names = vec!["supported".to_string()];
    for lib in LIBRARIES {
        names.push(format!("{lib}_version"));
        names.push(format!("{lib}_version_string"));
    }
    names
}
#[derive(Debug, Clone, PartialEq)]
pub enum LibVersion { Tuple(i32, i32, i32), Unknown }
#[derive(Debug, Clone, PartialEq)]
pub struct AppFfmpegInfo {
    pub supported: bool,
    /// (version, version_string) per library; both are the string
    /// "Unknown" when FFmpeg support is not compiled in.
    pub libraries: Vec<(LibVersion, String)>,
}
/// FFmpeg packs versions as `major<<16 | minor<<8 | patch`.
pub fn unpack_version(packed: i32) -> (i32, i32, i32) {
    (packed >> 16, (packed >> 8) % 256, packed % 256)
}
pub fn make_ffmpeg_info(packed_versions: Option<[i32; 5]>) -> AppFfmpegInfo {
    match packed_versions {
        Some(versions) => AppFfmpegInfo {
            supported: true,
            libraries: versions.iter().map(|v| {
                let (a, b, c) = unpack_version(*v);
                (LibVersion::Tuple(a, b, c), format!("{a:2}, {b:2}, {c:2}"))
            }).collect(),
        },
        None => AppFfmpegInfo {
            supported: false,
            libraries: LIBRARIES.iter()
                .map(|_| (LibVersion::Unknown, "Unknown".to_string())).collect(),
        },
    }
}
pub fn bpy_app_ffmpeg_struct(packed_versions: Option<[i32; 5]>) -> AppFfmpegInfo {
    make_ffmpeg_info(packed_versions)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn versions() {
        assert_eq!(unpack_version((60 << 16) | (3 << 8) | 100), (60, 3, 100));
        let info = make_ffmpeg_info(None);
        assert!(!info.supported);
        assert_eq!(info.libraries.len(), 5);
        assert_eq!(field_names().len(), 11);
        assert_eq!(field_names()[1], "avcodec_version");
    }
}
