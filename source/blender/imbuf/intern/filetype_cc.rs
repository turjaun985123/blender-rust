//! Registry of supported image file types (load/save capabilities,
//! extensions, default save colorspace role), in upstream probe order.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/filetype.cc";
pub const ORIGINAL_LINES: u32 = 406;
pub const STATUS: &str = "written-partial: handler function pointers represented by capability/has_* flags; feature-gated types (cineon/openjpeg/webp) always listed with feature name";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ImbFileType{None,Jpg,Png,Bmp,Tga,Iris,Dpx,Cineon,Tif,RadHdr,OpenExr,Jp2,Dds,Psd,Webp,Avif}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Capability(pub u8);
impl Capability{
    pub const ZERO:Self=Self(0); pub const FILE:Self=Self(1); pub const MEMORY:Self=Self(2);
    pub const FILE_MEMORY:Self=Self(3);
    pub fn contains(self,o:Self)->bool{self.0&o.0==o.0} }
pub const IM_FTYPE_FLOAT:u32=1;
pub const COLOR_ROLE_DEFAULT_BYTE:i32=0;
pub const COLOR_ROLE_DEFAULT_FLOAT:i32=1;
#[derive(Clone,Copy,Debug)]
pub struct ImFileType{
    pub has_init:bool,pub has_exit:bool,pub has_is_a:bool,pub has_load:bool,
    pub has_load_filepath:bool,pub has_load_filepath_thumbnail:bool,
    pub has_save:bool,pub has_save_buffer:bool,
    pub flag:u32,pub capability_read:Capability,pub capability_write:Capability,
    pub filetype:ImbFileType,pub filetype_id:Option<&'static str>,
    pub file_extensions:Option<&'static [&'static str]>,
    pub default_save_role:i32,
    /// Build feature gating this entry upstream, if any.
    pub feature:Option<&'static str>,
}
const fn ft(has_init:bool,has_exit:bool,has_is_a:bool,has_load:bool,thumb:bool,
    save:bool,save_buf:bool,flag:u32,cr:Capability,cw:Capability,
    filetype:ImbFileType,id:Option<&'static str>,
    ext:Option<&'static [&'static str]>,role:i32,feature:Option<&'static str>)->ImFileType{
    ImFileType{has_init,has_exit,has_is_a,has_load,has_load_filepath:false,
        has_load_filepath_thumbnail:thumb,has_save:save,has_save_buffer:save_buf,
        flag,capability_read:cr,capability_write:cw,filetype,filetype_id:id,
        file_extensions:ext,default_save_role:role,feature} }
use Capability as C; use ImbFileType as T;
pub const FILE_TYPES:&[ImFileType]=&[
    ft(false,false,true,true,true,true,false,0,C::FILE_MEMORY,C::FILE,T::Jpg,Some("JPEG"),Some(&[".jpg",".jpeg"]),COLOR_ROLE_DEFAULT_BYTE,None),
    ft(false,false,true,true,false,true,true,0,C::FILE_MEMORY,C::FILE_MEMORY,T::Png,Some("PNG"),Some(&[".png"]),COLOR_ROLE_DEFAULT_BYTE,None),
    ft(false,false,true,true,false,true,true,0,C::FILE_MEMORY,C::FILE_MEMORY,T::Bmp,Some("BMP"),Some(&[".bmp",".dib"]),COLOR_ROLE_DEFAULT_BYTE,None),
    ft(false,false,true,true,false,true,true,0,C::FILE_MEMORY,C::FILE_MEMORY,T::Tga,Some("TGA"),Some(&[".tga",".tpic"]),COLOR_ROLE_DEFAULT_BYTE,None),
    ft(false,false,true,true,false,true,true,0,C::FILE_MEMORY,C::FILE_MEMORY,T::Iris,Some("IRIS"),Some(&[".sgi",".rgb",".rgba",".bw"]),COLOR_ROLE_DEFAULT_BYTE,None),
    ft(false,false,true,true,false,true,true,IM_FTYPE_FLOAT,C::FILE_MEMORY,C::FILE_MEMORY,T::Dpx,Some("DPX"),Some(&[".dpx"]),COLOR_ROLE_DEFAULT_FLOAT,Some("WITH_IMAGE_CINEON")),
    ft(false,false,true,true,false,true,false,IM_FTYPE_FLOAT,C::FILE_MEMORY,C::FILE,T::Cineon,Some("CINEON"),Some(&[".cin"]),COLOR_ROLE_DEFAULT_FLOAT,Some("WITH_IMAGE_CINEON")),
    ft(false,false,true,true,false,true,true,0,C::FILE_MEMORY,C::FILE_MEMORY,T::Tif,Some("TIFF"),Some(&[".tif",".tiff",".tx"]),COLOR_ROLE_DEFAULT_BYTE,None),
    ft(false,false,true,true,false,true,true,IM_FTYPE_FLOAT,C::FILE_MEMORY,C::FILE_MEMORY,T::RadHdr,Some("HDR"),Some(&[".hdr"]),COLOR_ROLE_DEFAULT_FLOAT,None),
    ft(true,true,true,true,true,true,true,IM_FTYPE_FLOAT,C::FILE_MEMORY,C::FILE_MEMORY,T::OpenExr,Some("OPEN_EXR"),Some(&[".exr"]),COLOR_ROLE_DEFAULT_FLOAT,None),
    ft(false,false,true,true,false,true,false,IM_FTYPE_FLOAT,C::FILE_MEMORY,C::FILE,T::Jp2,Some("JPEG2000"),Some(&[".jp2",".j2c"]),COLOR_ROLE_DEFAULT_BYTE,Some("WITH_IMAGE_OPENJPEG")),
    ft(true,false,true,true,false,false,false,0,C::FILE_MEMORY,C::ZERO,T::Dds,Some("DDS"),Some(&[".dds"]),COLOR_ROLE_DEFAULT_BYTE,None),
    ft(false,false,true,true,false,false,false,IM_FTYPE_FLOAT,C::FILE_MEMORY,C::ZERO,T::Psd,Some("PSD"),Some(&[".psd",".pdd",".psb"]),COLOR_ROLE_DEFAULT_FLOAT,None),
    ft(false,false,true,true,true,true,true,0,C::FILE_MEMORY,C::FILE_MEMORY,T::Webp,Some("WEBP"),Some(&[".webp"]),COLOR_ROLE_DEFAULT_BYTE,Some("WITH_IMAGE_WEBP")),
    ft(false,false,true,true,false,true,true,IM_FTYPE_FLOAT,C::FILE_MEMORY,C::FILE_MEMORY,T::Avif,Some("AVIF"),Some(&[".avif"]),COLOR_ROLE_DEFAULT_BYTE,None),
    // SVG: thumbnail only, no id/extensions, no read/write capability.
    ft(false,false,false,false,true,false,false,0,C::ZERO,C::ZERO,T::None,None,None,COLOR_ROLE_DEFAULT_BYTE,None),
    // Terminator.
    ft(false,false,false,false,false,false,false,0,C::ZERO,C::ZERO,T::None,None,None,0,None),
];
/// Entries excluding the terminator (upstream iterates to FILE_TYPES_LAST).
pub fn file_types()->&'static [ImFileType]{&FILE_TYPES[..FILE_TYPES.len()-1]}
pub fn file_type_from_ftype(ftype:ImbFileType)->Option<&'static ImFileType>{
    // Note: upstream would match the SVG entry for IMB_FTYPE_NONE.
    file_types().iter().find(|t|t.filetype==ftype) }
pub fn file_type_from_ibuf(ftype:ImbFileType)->Option<&'static ImFileType>{
    file_type_from_ftype(ftype) }
pub fn ftype_is_supported(ftype:ImbFileType)->bool{file_type_from_ftype(ftype).is_some()}
pub fn ftype_to_id(ftype:ImbFileType)->Option<&'static str>{
    file_type_from_ftype(ftype).and_then(|t|t.filetype_id) }
pub fn ftype_from_id(id:&str)->ImbFileType{
    file_types().iter().find(|t|t.filetype_id==Some(id))
        .map_or(ImbFileType::None,|t|t.filetype) }
pub fn ftype_file_extensions(ftype:ImbFileType)->Option<&'static [&'static str]>{
    file_type_from_ftype(ftype).and_then(|t|t.file_extensions) }
pub fn ftype_capability_read(ftype:ImbFileType)->Capability{
    file_type_from_ftype(ftype).map_or(Capability::ZERO,|t|t.capability_read) }
pub fn ftype_capability_write(ftype:ImbFileType)->Capability{
    file_type_from_ftype(ftype).map_or(Capability::ZERO,|t|t.capability_write) }
/// Init order: OIIO first, then each type's init (OpenEXR, DDS).
pub trait FileTypeHooks{ fn oiio_init(&mut self); fn init(&mut self,t:&ImFileType);
    fn exit(&mut self,t:&ImFileType); }
pub fn filetypes_init(hooks:&mut dyn FileTypeHooks){
    hooks.oiio_init();
    for t in file_types(){if t.has_init{hooks.init(t);}} }
pub fn filetypes_exit(hooks:&mut dyn FileTypeHooks){
    for t in file_types(){if t.has_exit{hooks.exit(t);}} }
#[cfg(test)] mod tests { use super::*;
    #[test] fn registry(){
        assert_eq!(ftype_to_id(ImbFileType::OpenExr),Some("OPEN_EXR"));
        assert_eq!(ftype_from_id("JPEG2000"),ImbFileType::Jp2);
        assert_eq!(ftype_from_id("nope"),ImbFileType::None);
        assert_eq!(ftype_file_extensions(ImbFileType::Iris),
            Some(&[".sgi",".rgb",".rgba",".bw"][..]));
        assert_eq!(ftype_capability_write(ImbFileType::Dds),Capability::ZERO);
        assert!(ftype_is_supported(ImbFileType::Avif)); } }
