//! Rust equivalent of upstream `source/blender/imbuf/intern/IMB_filetype.hh` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/IMB_filetype.hh";
pub const ORIGINAL_LINES: u32 = 379;
pub const STATUS: &str = "written-partial: format codecs behind ImFileType handler fn pointers supplied by caller; registry, extensions, capabilities and magic sniffers implemented";

//! Generic file-type registry: per-format handlers, capabilities,
//! extensions, and magic-number sniffing.

pub const IM_FTYPE_FLOAT: i32 = 1;
pub const IM_MAX_SPACE: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i8)]
pub enum ImbFileType {
    #[default] None = 0, Png = 1, Tga = 2, Jpg = 3, Bmp = 4, OpenExr = 5,
    Iris = 6, Psd = 7, Jp2 = 8, RadHdr = 9, Tif = 10, Cineon = 11,
    Dpx = 12, Dds = 13, Webp = 14, Avif = 15,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ImFileTypeCapability(pub u8);
impl ImFileTypeCapability {
    pub const ZERO: Self = Self(0);
    pub const FILE: Self = Self(1 << 0);
    pub const MEMORY: Self = Self(1 << 1);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
impl std::ops::BitOr for ImFileTypeCapability { type Output=Self; fn bitor(self,r:Self)->Self{Self(self.0|r.0)} }

/// Color-space information provided by the file.
#[derive(Clone, Debug, Default)]
pub struct ImFileColorSpace {
    pub metadata_colorspace: String,
    pub is_hdr_float: bool,
}

/// Handler signatures (image payload is opaque bytes/floats at this layer;
/// concrete codecs live in their own modules).
pub type IsAFn = fn(&[u8]) -> bool;
pub type LoadFn = fn(&[u8], u32, &mut ImFileColorSpace) -> Option<LoadedImage>;
pub type SaveFn = fn(&LoadedImage, u32) -> Option<Vec<u8>>;

#[derive(Clone, Debug, Default)]
pub struct LoadedImage {
    pub width: i32, pub height: i32, pub channels: i32,
    pub byte_data: Option<Vec<u8>>,
    pub float_data: Option<Vec<f32>>,
}

#[derive(Clone, Copy)]
pub struct ImFileType {
    pub init: Option<fn()>,
    pub exit: Option<fn()>,
    pub is_a: Option<IsAFn>,
    pub load: Option<LoadFn>,
    pub save_buffer: Option<SaveFn>,
    pub flag: i32,
    pub capability_read: ImFileTypeCapability,
    pub capability_write: ImFileTypeCapability,
    pub filetype: ImbFileType,
    pub filetype_id: &'static str,
    pub file_extensions: &'static [&'static str],
    /// Default save color role index.
    pub default_save_role: i32,
}

// ---- Magic sniffers --------------------------------------------------------
pub fn imb_is_a_png(mem: &[u8]) -> bool {
    mem.len() >= 8 && mem[..8] == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
}
pub fn imb_is_a_jpeg(mem: &[u8]) -> bool {
    mem.len() >= 3 && mem[0] == 0xFF && mem[1] == 0xD8 && mem[2] == 0xFF
}
pub fn imb_is_a_bmp(mem: &[u8]) -> bool { mem.len() >= 2 && &mem[..2] == b"BM" }
pub fn imb_is_a_tga(mem: &[u8]) -> bool {
    // No magic: validate header fields (image type + dimensions).
    if mem.len() < 18 { return false; }
    let image_type = mem[2];
    let width = u16::from_le_bytes([mem[12], mem[13]]);
    let height = u16::from_le_bytes([mem[14], mem[15]]);
    let depth = mem[16];
    matches!(image_type, 1 | 2 | 3 | 9 | 10 | 11)
        && width > 0 && height > 0 && matches!(depth, 8 | 16 | 24 | 32)
}
pub fn imb_is_a_iris(mem: &[u8]) -> bool {
    mem.len() >= 2 && mem[0] == 0x01 && mem[1] == 0xDA
}
pub fn imb_is_a_jp2(mem: &[u8]) -> bool {
    (mem.len() >= 12 && mem[..12] ==
        [0,0,0,0x0C, b'j',b'P',b' ',b' ', 0x0D,0x0A,0x87,0x0A])
        || (mem.len() >= 4 && mem[..4] == [0xFF, 0x4F, 0xFF, 0x51])
}
pub fn imb_is_a_cineon(mem: &[u8]) -> bool {
    mem.len() >= 4 && (mem[..4] == [0x80, 0x2A, 0x5F, 0xD7]
                       || mem[..4] == [0xD7, 0x5F, 0x2A, 0x80])
}
pub fn imb_is_a_dpx(mem: &[u8]) -> bool {
    mem.len() >= 4 && (&mem[..4] == b"SDPX" || &mem[..4] == b"XPDS")
}
pub fn imb_is_a_hdr(mem: &[u8]) -> bool {
    mem.starts_with(b"#?RADIANCE") || mem.starts_with(b"#?RGBE")
}
pub fn imb_is_a_tiff(mem: &[u8]) -> bool {
    mem.len() >= 4 && (mem[..4] == [b'I', b'I', 42, 0] || mem[..4] == [b'M', b'M', 0, 42])
}
pub fn imb_is_a_webp(mem: &[u8]) -> bool {
    mem.len() >= 12 && &mem[..4] == b"RIFF" && &mem[8..12] == b"WEBP"
}
pub fn imb_is_a_dds(mem: &[u8]) -> bool { mem.len() >= 4 && &mem[..4] == b"DDS " }
pub fn imb_is_a_psd(mem: &[u8]) -> bool { mem.len() >= 4 && &mem[..4] == b"8BPS" }
pub fn imb_is_a_avif(mem: &[u8]) -> bool {
    mem.len() >= 12 && &mem[4..8] == b"ftyp"
        && matches!(&mem[8..12], b"avif" | b"avis" | b"avio" | b"mif1")
}
pub fn imb_is_a_openexr(mem: &[u8]) -> bool {
    mem.len() >= 4 && mem[..4] == [0x76, 0x2F, 0x31, 0x01]
}
pub fn imb_is_a_svg(mem: &[u8]) -> bool {
    let text = String::from_utf8_lossy(&mem[..mem.len().min(4096)]);
    text.contains("<svg")
}

const FM: ImFileTypeCapability = ImFileTypeCapability(0b11); // FILE|MEMORY
const F: ImFileTypeCapability = ImFileTypeCapability(0b01);
const Z: ImFileTypeCapability = ImFileTypeCapability(0);

pub const IMB_FILE_TYPES: &[ImFileType] = &[
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_png), load: None,
        save_buffer: None, flag: 0, capability_read: FM, capability_write: FM,
        filetype: ImbFileType::Png, filetype_id: "PNG",
        file_extensions: &[".png"], default_save_role: 6 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_tga), load: None,
        save_buffer: None, flag: 0, capability_read: FM, capability_write: FM,
        filetype: ImbFileType::Tga, filetype_id: "TARGA",
        file_extensions: &[".tga"], default_save_role: 6 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_jpeg), load: None,
        save_buffer: None, flag: 0, capability_read: FM, capability_write: F,
        filetype: ImbFileType::Jpg, filetype_id: "JPEG",
        file_extensions: &[".jpg", ".jpeg"], default_save_role: 6 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_bmp), load: None,
        save_buffer: None, flag: 0, capability_read: FM, capability_write: F,
        filetype: ImbFileType::Bmp, filetype_id: "BMP",
        file_extensions: &[".bmp"], default_save_role: 6 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_openexr), load: None,
        save_buffer: None, flag: IM_FTYPE_FLOAT, capability_read: FM,
        capability_write: F, filetype: ImbFileType::OpenExr,
        filetype_id: "OPEN_EXR", file_extensions: &[".exr"], default_save_role: 1 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_iris), load: None,
        save_buffer: None, flag: 0, capability_read: FM, capability_write: FM,
        filetype: ImbFileType::Iris, filetype_id: "IRIS",
        file_extensions: &[".rgb", ".sgi", ".bw"], default_save_role: 6 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_psd), load: None,
        save_buffer: None, flag: 0, capability_read: FM, capability_write: Z,
        filetype: ImbFileType::Psd, filetype_id: "PSD",
        file_extensions: &[".psd"], default_save_role: 6 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_jp2), load: None,
        save_buffer: None, flag: 0, capability_read: FM, capability_write: F,
        filetype: ImbFileType::Jp2, filetype_id: "JPEG2000",
        file_extensions: &[".jp2", ".j2k"], default_save_role: 6 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_hdr), load: None,
        save_buffer: None, flag: IM_FTYPE_FLOAT, capability_read: FM,
        capability_write: F, filetype: ImbFileType::RadHdr,
        filetype_id: "HDR", file_extensions: &[".hdr"], default_save_role: 1 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_tiff), load: None,
        save_buffer: None, flag: 0, capability_read: FM, capability_write: F,
        filetype: ImbFileType::Tif, filetype_id: "TIFF",
        file_extensions: &[".tif", ".tiff"], default_save_role: 6 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_cineon), load: None,
        save_buffer: None, flag: IM_FTYPE_FLOAT, capability_read: FM,
        capability_write: F, filetype: ImbFileType::Cineon,
        filetype_id: "CINEON", file_extensions: &[".cin"], default_save_role: 1 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_dpx), load: None,
        save_buffer: None, flag: IM_FTYPE_FLOAT, capability_read: FM,
        capability_write: F, filetype: ImbFileType::Dpx,
        filetype_id: "DPX", file_extensions: &[".dpx"], default_save_role: 1 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_dds), load: None,
        save_buffer: None, flag: 0, capability_read: FM, capability_write: Z,
        filetype: ImbFileType::Dds, filetype_id: "DDS",
        file_extensions: &[".dds"], default_save_role: 6 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_webp), load: None,
        save_buffer: None, flag: 0, capability_read: FM, capability_write: F,
        filetype: ImbFileType::Webp, filetype_id: "WEBP",
        file_extensions: &[".webp"], default_save_role: 6 },
    ImFileType { init: None, exit: None, is_a: Some(imb_is_a_avif), load: None,
        save_buffer: None, flag: 0, capability_read: FM, capability_write: F,
        filetype: ImbFileType::Avif, filetype_id: "AVIF",
        file_extensions: &[".avif"], default_save_role: 6 },
];

pub fn imb_file_type_from_ftype(ftype: ImbFileType) -> Option<&'static ImFileType> {
    IMB_FILE_TYPES.iter().find(|t| t.filetype == ftype)
}
pub fn imb_file_type_from_id(id: &str) -> Option<&'static ImFileType> {
    IMB_FILE_TYPES.iter().find(|t| t.filetype_id == id)
}
pub fn imb_file_type_from_extension(path: &str) -> Option<&'static ImFileType> {
    let lower = path.to_ascii_lowercase();
    IMB_FILE_TYPES.iter().find(|t| {
        t.file_extensions.iter().any(|ext| lower.ends_with(ext))
    })
}
/// Sniff memory contents; TGA (no magic) is tried last.
pub fn imb_test_image_type_from_memory(mem: &[u8]) -> ImbFileType {
    for t in IMB_FILE_TYPES.iter().filter(|t| t.filetype != ImbFileType::Tga) {
        if let Some(is_a) = t.is_a {
            if is_a(mem) { return t.filetype; }
        }
    }
    if imb_is_a_tga(mem) { return ImbFileType::Tga; }
    ImbFileType::None
}
pub fn imb_filetypes_init() {
    for t in IMB_FILE_TYPES { if let Some(init) = t.init { init(); } }
}
pub fn imb_filetypes_exit() {
    for t in IMB_FILE_TYPES { if let Some(exit) = t.exit { exit(); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sniffing_and_registry() {
        assert_eq!(imb_test_image_type_from_memory(
            &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]), ImbFileType::Png);
        assert_eq!(imb_test_image_type_from_memory(b"SDPX...."), ImbFileType::Dpx);
        assert_eq!(imb_test_image_type_from_memory(&[0x76, 0x2F, 0x31, 0x01]),
                   ImbFileType::OpenExr);
        assert_eq!(imb_file_type_from_extension("a/b/Photo.JPG").unwrap().filetype,
                   ImbFileType::Jpg);
        assert!(imb_file_type_from_ftype(ImbFileType::OpenExr).unwrap().flag
                & IM_FTYPE_FLOAT != 0);
        assert_eq!(IMB_FILE_TYPES.len(), 15);
    }
}
