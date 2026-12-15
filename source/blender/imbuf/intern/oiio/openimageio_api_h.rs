//! OpenImageIO init/version interface.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/oiio/openimageio_api.h";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written-partial: declarations only; implementation in openimageio_api_cpp behind provider trait";
pub trait OiioApi{
    fn init(&mut self,threads_override:i32);
    fn version_hex(&self)->i32;
}
#[cfg(test)] mod tests {
    #[test] fn trait_shape(){ fn _assert<T:super::OiioApi>(){} } }
