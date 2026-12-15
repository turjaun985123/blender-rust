//! Image saving dispatch: pick the file type registered for the
//! buffer, make sure a byte buffer exists for byte formats, then call
//! the format's save / save-to-buffer callback (provider trait here).

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/writeimage.cc";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str =
    "written-partial: format encoder callbacks behind provider trait";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ImbFileType {
    None = 0, Png = 1, Tga = 2, Jpg = 3, Bmp = 4, OpenExr = 5,
    Iris = 6, Psd = 7, Jp2 = 8, RadHdr = 9, Tif = 10, Cineon = 11,
    Dpx = 12, Dds = 13, Webp = 14, Avif = 15,
}

pub mod imbuf_flags {
    pub const ZERO: u32 = 0;
    pub const BYTE_DATA: u32 = 1 << 0;
    pub const TEST: u32 = 1 << 1;
    pub const FLOAT_DATA: u32 = 1 << 5;
    pub const METADATA: u32 = 1 << 8;
}

pub mod capability {
    pub const ZERO: u8 = 0;
    pub const FILE: u8 = 1 << 0;
    pub const MEMORY: u8 = 1 << 1;
}

/// IM_FTYPE_FLOAT: the format stores float pixels natively.
pub const IM_FTYPE_FLOAT: u32 = 1 << 0;

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub ftype: ImbFileType,
    pub flags: u32,
    pub byte_data: Option<Vec<u8>>,
    pub byte_colorspace: Option<String>,
    pub float_data: Option<Vec<f32>>,
}
impl Default for ImbFileType {
    fn default() -> Self { ImbFileType::None }
}

#[derive(Clone, Copy, Debug)]
pub struct ImFileType {
    pub filetype: ImbFileType,
    pub flag: u32,
    pub capability_write: u8,
}

pub trait ImageWriter {
    fn file_type_from_ibuf(&self, ibuf: &ImBuf) -> Option<ImFileType>;
    fn save(&self, ibuf: &ImBuf, filepath: &str, flags: u32) -> bool;
    fn save_buffer(&self, ibuf: &ImBuf, flags: u32) -> Vec<u8>;
    fn default_byte_colorspace(&self) -> String {
        "sRGB".to_string()
    }
}

fn ensure_byte_buffer<W: ImageWriter>(writer: &W, ibuf: &mut ImBuf,
                                      file_type: &ImFileType) {
    // Byte format but only float pixels: build the byte buffer as a
    // fallback (colour-managed writing normally did this already).
    if file_type.flag & IM_FTYPE_FLOAT == 0
        && ibuf.byte_data.is_none() && ibuf.float_data.is_some() {
        ibuf.byte_colorspace = Some(writer.default_byte_colorspace());
        let floats = ibuf.float_data.as_ref().unwrap();
        let ch = ibuf.channels.max(1) as usize;
        let mut bytes = Vec::with_capacity(ibuf.x as usize * ibuf.y as usize * 4);
        for px in floats.chunks_exact(ch) {
            for c in 0..4 {
                let v = if c < ch { px[c] } else if c == 3 { 1.0 } else { 0.0 };
                bytes.push((v.clamp(0.0, 1.0) * 255.0).round() as u8);
            }
        }
        ibuf.byte_data = Some(bytes);
    }
}

pub fn imb_save_image<W: ImageWriter>(writer: &W, ibuf: &mut ImBuf,
                                      filepath: &str, flags: u32) -> bool {
    ibuf.flags = flags;
    let Some(file_type) = writer.file_type_from_ibuf(ibuf) else {
        return false;
    };
    assert!(file_type.capability_write & capability::FILE != capability::ZERO);
    ensure_byte_buffer(writer, ibuf, &file_type);
    writer.save(ibuf, filepath, flags)
}

pub fn imb_save_image_to_buffer<W: ImageWriter>(writer: &W, ibuf: &mut ImBuf,
                                                flags: u32) -> Vec<u8> {
    ibuf.flags = flags;
    let Some(file_type) = writer.file_type_from_ibuf(ibuf) else {
        return Vec::new();
    };
    assert!(file_type.capability_write & capability::MEMORY != capability::ZERO);
    ensure_byte_buffer(writer, ibuf, &file_type);
    writer.save_buffer(ibuf, flags)
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake;
    impl ImageWriter for Fake {
        fn file_type_from_ibuf(&self, ibuf: &ImBuf) -> Option<ImFileType> {
            if ibuf.ftype == ImbFileType::None { return None; }
            Some(ImFileType { filetype: ibuf.ftype, flag: 0,
                              capability_write: capability::FILE | capability::MEMORY })
        }
        fn save(&self, ibuf: &ImBuf, _p: &str, _f: u32) -> bool {
            ibuf.byte_data.is_some()
        }
        fn save_buffer(&self, ibuf: &ImBuf, _f: u32) -> Vec<u8> {
            ibuf.byte_data.clone().unwrap_or_default()
        }
    }
    #[test]
    fn byte_buffer_synthesized() {
        let mut img = ImBuf { x: 1, y: 1, channels: 4, ftype: ImbFileType::Png,
                              flags: 0, byte_data: None, byte_colorspace: None,
                              float_data: Some(vec![1.0, 0.0, 0.0, 1.0]) };
        assert!(imb_save_image(&Fake, &mut img, "/tmp/x.png", imbuf_flags::BYTE_DATA));
        assert_eq!(img.byte_data.as_deref(), Some(&[255, 0, 0, 255][..]));
        let mut none = ImBuf::default();
        assert!(!imb_save_image(&Fake, &mut none, "/tmp/x", 0));
        assert!(imb_save_image_to_buffer(&Fake, &mut none, 0).is_empty());
    }
}
