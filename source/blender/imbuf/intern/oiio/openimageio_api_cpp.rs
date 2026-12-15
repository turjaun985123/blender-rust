//! OpenImageIO global initialization.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/oiio/openimageio_api.cpp";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written-partial: OIIO::attribute/openimageio_version behind OiioGlobalProvider trait";
/// 80 GiB image-size limit: allows 4-gigapixel 5-channel images.
pub const LIMITS_IMAGESIZE_MB:i32=80*1024;
pub trait OiioGlobalProvider{
    fn set_attribute_int(&mut self,name:&str,value:i32);
    fn version_hex(&self)->i32;
}
pub fn oiio_init(provider:&mut dyn OiioGlobalProvider,threads_override:i32){
    if threads_override!=0{
        provider.set_attribute_int("threads",threads_override); }
    provider.set_attribute_int("openexr:core",1);
    provider.set_attribute_int("limits:imagesize_MB",LIMITS_IMAGESIZE_MB);
}
pub fn oiio_get_version_hex(provider:&dyn OiioGlobalProvider)->i32{
    provider.version_hex() }
#[cfg(test)] mod tests { use super::*;
    #[derive(Default)] struct P{attrs:Vec<(String,i32)>}
    impl OiioGlobalProvider for P{
        fn set_attribute_int(&mut self,n:&str,v:i32){self.attrs.push((n.into(),v));}
        fn version_hex(&self)->i32{0x030100} }
    #[test] fn init(){
        let mut p=P::default(); oiio_init(&mut p,0);
        assert_eq!(p.attrs,vec![("openexr:core".into(),1),
            ("limits:imagesize_MB".into(),81920)]);
        let mut p2=P::default(); oiio_init(&mut p2,8);
        assert_eq!(p2.attrs[0],("threads".into(),8));
        assert_eq!(oiio_get_version_hex(&p),0x030100); } }
