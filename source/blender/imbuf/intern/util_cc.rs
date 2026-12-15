//! Image-type detection from file headers, plus the known image /
//! movie / audio extension lists. Header sniffing implements the
//! magic-byte checks of the individual format loaders.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/util.cc";
pub const ORIGINAL_LINES: u32 = 190;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ImbFileType {
    None = 0, Png = 1, Tga = 2, Jpg = 3, Bmp = 4, OpenExr = 5,
    Iris = 6, Psd = 7, Jp2 = 8, RadHdr = 9, Tif = 10, Cineon = 11,
    Dpx = 12, Dds = 13, Webp = 14, Avif = 15,
}

pub const IMB_EXT_IMAGE: &[&str] = &[
    ".png", ".tga", ".bmp", ".jpg", ".jpeg", ".sgi", ".rgb", ".rgba",
    ".tif", ".tiff", ".tx", ".avif", ".jp2", ".j2c", ".hdr", ".dds",
    ".dpx", ".cin", ".exr", ".psd", ".pdd", ".psb", ".webp",
];
pub const IMB_EXT_MOVIE: &[&str] = &[
    ".avi", ".flc", ".mov", ".movie", ".mp4", ".m4v", ".m2v", ".m2t",
    ".m2ts", ".mts", ".ts", ".mv", ".avs", ".wmv", ".ogv", ".ogg",
    ".r3d", ".dv", ".mpeg", ".mpg", ".mpg2", ".vob", ".mkv", ".flv",
    ".divx", ".xvid", ".mxf", ".webm", ".gif",
];
pub const IMB_EXT_AUDIO: &[&str] = &[
    ".wav", ".ogg", ".oga", ".mp3", ".mp2", ".ac3", ".aac", ".flac",
    ".wma", ".eac3", ".aif", ".aiff", ".m4a", ".mka", ".opus",
];

pub const HEADER_SIZE: usize = 2048;

fn starts_with(buf: &[u8], magic: &[u8]) -> bool {
    buf.len() >= magic.len() && &buf[..magic.len()] == magic
}

fn is_png(buf: &[u8]) -> bool {
    starts_with(buf, &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a])
}
fn is_jpg(buf: &[u8]) -> bool { starts_with(buf, &[0xff, 0xd8, 0xff]) }
fn is_bmp(buf: &[u8]) -> bool { starts_with(buf, b"BM") && buf.len() >= 26 }
fn is_exr(buf: &[u8]) -> bool { starts_with(buf, &[0x76, 0x2f, 0x31, 0x01]) }
fn is_iris(buf: &[u8]) -> bool {
    // SGI magic 474 decimal, big-endian; storage byte 0 or 1.
    buf.len() >= 3 && buf[0] == 0x01 && buf[1] == 0xda && buf[2] <= 1
}
fn is_psd(buf: &[u8]) -> bool { starts_with(buf, b"8BPS") }
fn is_jp2(buf: &[u8]) -> bool {
    starts_with(buf, &[0x00, 0x00, 0x00, 0x0c, b'j', b'P', b' ', b' ',
                       0x0d, 0x0a, 0x87, 0x0a])
        || starts_with(buf, &[0xff, 0x4f, 0xff, 0x51])
}
fn is_hdr(buf: &[u8]) -> bool {
    starts_with(buf, b"#?RADIANCE") || starts_with(buf, b"#?RGBE")
}
fn is_tif(buf: &[u8]) -> bool {
    starts_with(buf, &[b'I', b'I', 42, 0]) || starts_with(buf, &[b'M', b'M', 0, 42])
        || starts_with(buf, &[b'I', b'I', 43, 0]) // BigTIFF
        || starts_with(buf, &[b'M', b'M', 0, 43])
}
fn is_cineon(buf: &[u8]) -> bool {
    // Magic 0x802A5FD7 (either endian) at offset 0.
    starts_with(buf, &[0x80, 0x2a, 0x5f, 0xd7])
        || starts_with(buf, &[0xd7, 0x5f, 0x2a, 0x80])
}
fn is_dpx(buf: &[u8]) -> bool {
    starts_with(buf, b"SDPX") || starts_with(buf, b"XPDS")
}
fn is_dds(buf: &[u8]) -> bool { starts_with(buf, b"DDS ") }
fn is_webp(buf: &[u8]) -> bool {
    buf.len() >= 12 && &buf[0..4] == b"RIFF" && &buf[8..12] == b"WEBP"
}
fn is_avif(buf: &[u8]) -> bool {
    // ISO-BMFF ftyp box with avif/avis brand.
    buf.len() >= 12 && &buf[4..8] == b"ftyp"
        && (&buf[8..12] == b"avif" || &buf[8..12] == b"avis"
            || &buf[8..12] == b"mif1" || &buf[8..12] == b"mif2")
}
fn is_tga(buf: &[u8]) -> bool {
    // TGA has no magic; validate the header fields like the loader:
    // colour-map type 0/1, image type in the known set, sane depth.
    if buf.len() < 18 { return false; }
    let color_map_type = buf[1];
    let image_type = buf[2];
    let depth = buf[16];
    color_map_type <= 1
        && matches!(image_type, 1 | 2 | 3 | 9 | 10 | 11)
        && matches!(depth, 8 | 16 | 24 | 32)
        && (buf[12] as u16 | ((buf[13] as u16) << 8)) > 0
        && (buf[14] as u16 | ((buf[15] as u16) << 8)) > 0
}

/// Ordered sniffers; TGA is last because its check is heuristic.
const SNIFFERS: &[(ImbFileType, fn(&[u8]) -> bool)] = &[
    (ImbFileType::Png, is_png),
    (ImbFileType::Jpg, is_jpg),
    (ImbFileType::Bmp, is_bmp),
    (ImbFileType::OpenExr, is_exr),
    (ImbFileType::Iris, is_iris),
    (ImbFileType::Psd, is_psd),
    (ImbFileType::Jp2, is_jp2),
    (ImbFileType::RadHdr, is_hdr),
    (ImbFileType::Tif, is_tif),
    (ImbFileType::Cineon, is_cineon),
    (ImbFileType::Dpx, is_dpx),
    (ImbFileType::Dds, is_dds),
    (ImbFileType::Webp, is_webp),
    (ImbFileType::Avif, is_avif),
    (ImbFileType::Tga, is_tga),
];

pub fn imb_test_image_type_from_memory(buf: &[u8]) -> ImbFileType {
    for (filetype, is_a) in SNIFFERS {
        if is_a(buf) { return *filetype; }
    }
    ImbFileType::None
}

fn read_header(filepath: &str) -> Option<Vec<u8>> {
    use std::io::Read;
    let metadata = std::fs::metadata(filepath).ok()?;
    if !metadata.is_file() { return None; }
    let mut file = std::fs::File::open(filepath).ok()?;
    let mut buf = vec![0u8; HEADER_SIZE];
    let read = file.read(&mut buf).ok()?;
    if read == 0 { return None; }
    buf.truncate(read);
    Some(buf)
}

pub fn imb_test_image_type(filepath: &str) -> ImbFileType {
    match read_header(filepath) {
        Some(buf) => imb_test_image_type_from_memory(&buf),
        None => ImbFileType::None,
    }
}

pub fn imb_test_image_type_matches(filepath: &str, filetype: ImbFileType) -> bool {
    let Some(buf) = read_header(filepath) else { return false };
    for (ft, is_a) in SNIFFERS {
        if *ft == filetype { return is_a(&buf); }
    }
    false
}

pub fn imb_test_image(filepath: &str) -> bool {
    imb_test_image_type(filepath) != ImbFileType::None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sniffing() {
        assert_eq!(imb_test_image_type_from_memory(
            &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]), ImbFileType::Png);
        assert_eq!(imb_test_image_type_from_memory(b"RIFF\0\0\0\0WEBP"),
                   ImbFileType::Webp);
        assert_eq!(imb_test_image_type_from_memory(b"hello world, plain text"),
                   ImbFileType::None);
    }
    #[test]
    fn extensions() {
        assert!(IMB_EXT_IMAGE.contains(&".png"));
        assert!(IMB_EXT_MOVIE.contains(&".mp4"));
        assert!(IMB_EXT_AUDIO.contains(&".flac"));
    }
}
