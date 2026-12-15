//! Build description for the imbuf movie library, modelled as data:
//! sources, include directories, linked libraries and the conditional
//! swscale / test additions.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_imbuf_movie";
pub const LIBRARY_ALIAS: &str = "bf::imbuf::movie";

pub const INC_PUBLIC: &[&str] = &["."];
pub const INC_SYS: &[&str] = &[];

pub const SRC: &[&str] = &[
    "MOV_enums.hh",
    "MOV_read.hh",
    "MOV_util.hh",
    "MOV_write.hh",
    "intern/ffmpeg_compat.h",
    "intern/movie_proxy_indexer.cc",
    "intern/movie_proxy_indexer.hh",
    "intern/movie_read.cc",
    "intern/movie_read.hh",
    "intern/movie_util.cc",
    "intern/movie_util.hh",
    "intern/movie_write.cc",
    "intern/movie_write.hh",
    "intern/movie_write_audio.cc",
];

/// Added only when FFmpeg support is compiled in.
pub const SRC_WITH_FFMPEG: &[&str] = &[
    "intern/ffmpeg_swscale.cc",
    "intern/ffmpeg_swscale.hh",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkVisibility { Private, Public }

pub const LIB: &[(LinkVisibility, &str)] = &[
    (LinkVisibility::Private, "bf::blenkernel"),
    (LinkVisibility::Private, "bf::blenlib"),
    (LinkVisibility::Public, "bf::imbuf"),
    (LinkVisibility::Private, "bf::intern::guardedalloc"),
    (LinkVisibility::Private, "bf::intern::clog"),
    (LinkVisibility::Private, "bf::dependencies::optional::ffmpeg"),
    (LinkVisibility::Private, "bf::dependencies::optional::audaspace"),
];

pub const TEST_SRC: &[&str] = &[
    "tests/ffmpeg_codecs.cc",
    "tests/ffmpeg_cpu_flags.cc",
];
pub const TEST_INC: &[&str] = &["intern"];
pub const TEST_LIB: &[(LinkVisibility, &str)] = &[
    (LinkVisibility::Private, "bf::dependencies::optional::ffmpeg"),
    (LinkVisibility::Private, "bf::dependencies::zlib"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibrarySpec {
    pub name: &'static str,
    pub alias: &'static str,
    pub sources: Vec<&'static str>,
    pub includes_public: Vec<&'static str>,
    pub includes_system: Vec<&'static str>,
    pub libraries: Vec<(LinkVisibility, &'static str)>,
    pub test_sources: Vec<&'static str>,
}

/// Resolve the conditional parts for a build configuration.
pub fn library_spec(with_codec_ffmpeg: bool, with_gtests: bool) -> LibrarySpec {
    let mut sources: Vec<&'static str> = SRC.to_vec();
    if with_codec_ffmpeg {
        sources.extend_from_slice(SRC_WITH_FFMPEG);
    }
    let test_sources = if with_gtests && with_codec_ffmpeg {
        TEST_SRC.to_vec()
    } else {
        Vec::new()
    };
    LibrarySpec {
        name: LIBRARY_NAME,
        alias: LIBRARY_ALIAS,
        sources,
        includes_public: INC_PUBLIC.to_vec(),
        includes_system: INC_SYS.to_vec(),
        libraries: LIB.to_vec(),
        test_sources,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conditional_sources() {
        let plain = library_spec(false, true);
        assert_eq!(plain.sources.len(), SRC.len());
        assert!(plain.test_sources.is_empty());
        let full = library_spec(true, true);
        assert_eq!(full.sources.len(), SRC.len() + SRC_WITH_FFMPEG.len());
        assert_eq!(full.test_sources.len(), TEST_SRC.len());
        assert!(full.libraries.iter()
            .any(|(v, n)| *v == LinkVisibility::Public && *n == "bf::imbuf"));
    }
}
