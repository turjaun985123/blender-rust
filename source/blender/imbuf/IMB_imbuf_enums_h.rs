// Rust equivalent of upstream `source/blender/imbuf/IMB_imbuf_enums.h` (Blender 7d892b4e), written from
// scratch; no upstream code copied. Self-contained: cross-module types are
// duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/IMB_imbuf_enums.h";
pub const ORIGINAL_LINES: u32 = 120;
pub const STATUS: &str = "written";

// Image-buffer flags and file-type enumerations (verified values).

pub const IM_MAX_SPACE: usize = 64;

/// Bit flags for image creation / IO and buffer state.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ImBufFlags(pub u32);
impl ImBufFlags {
    pub const ZERO: Self = Self(0);
    pub const BYTE_DATA: Self = Self(1 << 0);
    pub const TEST: Self = Self(1 << 1);
    pub const FLOAT_DATA: Self = Self(1 << 5);
    pub const MULTI_LAYER: Self = Self(1 << 7);
    pub const METADATA: Self = Self(1 << 8);
    pub const DEINTERLACE: Self = Self(1 << 9);
    pub const UNINITIALIZED_PIXELS: Self = Self(1 << 10);
    pub const ALPHA_PREMUL: Self = Self(1 << 12);
    pub const ALPHA_DETECT: Self = Self(1 << 13);
    pub const ALPHA_CHANNEL_PACKED: Self = Self(1 << 14);
    pub const ALPHA_IGNORE: Self = Self(1 << 15);
    pub const THUMBNAIL: Self = Self(1 << 16);
    pub const HAS_DISPLAY_WINDOW: Self = Self(1 << 17);
    pub const NO_COLORSPACE_CONVERT: Self = Self(1 << 18);
    pub const POOL_PIXELS: Self = Self(1 << 19);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn insert(&mut self, other: Self) { self.0 |= other.0; }
    pub fn remove(&mut self, other: Self) { self.0 &= !other.0; }
    pub fn is_empty(self) -> bool { self.0 == 0 }
}
impl std::ops::BitOr for ImBufFlags { type Output = Self; fn bitor(self, r: Self) -> Self { Self(self.0 | r.0) } }
impl std::ops::BitAnd for ImBufFlags { type Output = Self; fn bitand(self, r: Self) -> Self { Self(self.0 & r.0) } }
impl std::ops::Not for ImBufFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Main image file types (`ImBuf.ftype`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[repr(i8)]
pub enum ImbFileType {
    #[default] None = 0, Png = 1, Tga = 2, Jpg = 3, Bmp = 4, OpenExr = 5,
    Iris = 6, Psd = 7, Jp2 = 8, RadHdr = 9, Tif = 10, Cineon = 11,
    Dpx = 12, Dds = 13, Webp = 14, Avif = 15,
}
pub const IMB_FTYPE_LAST: ImbFileType = ImbFileType::Avif;
impl ImbFileType {
    pub fn from_i8(v: i8) -> Option<Self> {
        use ImbFileType::*;
        Some(match v { 0=>None,1=>Png,2=>Tga,3=>Jpg,4=>Bmp,5=>OpenExr,6=>Iris,
            7=>Psd,8=>Jp2,9=>RadHdr,10=>Tif,11=>Cineon,12=>Dpx,13=>Dds,
            14=>Webp,15=>Avif,_=>return Option::None })
    }
    pub fn id(self) -> &'static str {
        use ImbFileType::*;
        match self { None=>"NONE",Png=>"PNG",Tga=>"TARGA",Jpg=>"JPEG",Bmp=>"BMP",
            OpenExr=>"OPEN_EXR",Iris=>"IRIS",Psd=>"PSD",Jp2=>"JPEG2000",
            RadHdr=>"HDR",Tif=>"TIFF",Cineon=>"CINEON",Dpx=>"DPX",Dds=>"DDS",
            Webp=>"WEBP",Avif=>"AVIF" }
    }
    pub fn from_id(id: &str) -> Self {
        use ImbFileType::*;
        match id { "PNG"=>Png,"TARGA"|"TGA"=>Tga,"JPEG"|"JPG"=>Jpg,"BMP"=>Bmp,
            "OPEN_EXR"|"EXR"=>OpenExr,"IRIS"=>Iris,"PSD"=>Psd,
            "JPEG2000"|"JP2"=>Jp2,"HDR"=>RadHdr,"TIFF"|"TIF"=>Tif,
            "CINEON"=>Cineon,"DPX"=>Dpx,"DDS"=>Dds,"WEBP"=>Webp,
            "AVIF"=>Avif,_=>None }
    }
}

/// Read/write capabilities of a file type.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ImFileTypeCapability(pub u8);
impl ImFileTypeCapability {
    pub const ZERO: Self = Self(0);
    pub const FILE: Self = Self(1 << 0);
    pub const MEMORY: Self = Self(1 << 1);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
impl std::ops::BitOr for ImFileTypeCapability { type Output=Self; fn bitor(self,r:Self)->Self{Self(self.0|r.0)} }

/// Movie-clip proxy sizes (kept in sync with MovieClipProxy.build_size_flag).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ImbProxySize(pub i32);
impl ImbProxySize {
    pub const NONE: Self = Self(0);
    pub const P25: Self = Self(1);
    pub const P50: Self = Self(2);
    pub const P75: Self = Self(4);
    pub const P100: Self = Self(8);
    pub const MAX_SLOT: i32 = 4;
    pub fn percent(self) -> u32 { match self.0 { 1=>25,2=>50,4=>75,8=>100,_=>0 } }
    pub fn slot(self) -> Option<usize> { match self.0 { 1=>Some(0),2=>Some(1),4=>Some(2),8=>Some(3),_=>None } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn values() {
        assert_eq!(ImBufFlags::FLOAT_DATA.0, 32);
        assert_eq!(ImBufFlags::POOL_PIXELS.0, 1 << 19);
        assert_eq!(ImbFileType::Avif as i8, 15);
        assert_eq!(ImbFileType::from_id("OPEN_EXR"), ImbFileType::OpenExr);
        assert_eq!(ImbProxySize::P75.percent(), 75);
        assert!((ImBufFlags::BYTE_DATA | ImBufFlags::TEST).contains(ImBufFlags::TEST));
    }
}
