//! OpenEXR entry-point declarations.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/openexr/openexr_api.h";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written-partial: declarations as provider trait; implementation in openexr_api_cpp";
pub const FILE_EXTENSIONS: &[&str] = &[".exr"];
#[derive(Clone,Debug,Default)]
pub struct ImFileColorSpace{pub is_hdr_float:bool,
    pub metadata_colorspace:String}
pub trait OpenExrApi{
    type ImBuf;
    fn init(&mut self);
    fn exit(&mut self);
    fn is_a_openexr(&self,mem:&[u8])->bool;
    fn save_openexr(&mut self,ibuf:&Self::ImBuf,path:&str)->bool;
    fn save_buffer_openexr(&mut self,ibuf:&Self::ImBuf)->Vec<u8>;
    fn load_openexr(&mut self,mem:&[u8],
        cs:&mut ImFileColorSpace)->Option<Self::ImBuf>;
    fn load_filepath_thumbnail_openexr(&mut self,path:&str,
        max_thumb_size:usize,cs:&mut ImFileColorSpace)
        ->Option<(Self::ImBuf,usize,usize)>;
}
#[cfg(test)] mod tests{
    #[test] fn ext(){assert_eq!(super::FILE_EXTENSIONS,&[".exr"]);} }
