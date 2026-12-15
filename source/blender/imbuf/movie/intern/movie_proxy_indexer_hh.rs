//! Internal declaration: open (or reuse) the proxy reader for a
//! requested preview size.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/movie_proxy_indexer.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ProxySize {
    None = 0,
    P25 = 1,
    P50 = 2,
    P75 = 4,
    P100 = 8,
}
pub const IMB_PROXY_MAX_SLOT: usize = 4;

#[derive(Clone, Debug, Default)]
pub struct MovieReader {
    pub filepath: String,
    pub proxy_dir: String,
    pub suffix: String,
    pub streamindex: i32,
    pub proxies_tried: i32,
    pub proxy_anim: [Option<Box<MovieReader>>; IMB_PROXY_MAX_SLOT],
}

/// Slot index for a proxy size, or None for IMB_PROXY_NONE.
pub fn proxy_size_to_array_index(size: ProxySize) -> Option<usize> {
    match size {
        ProxySize::P25 => Some(0),
        ProxySize::P50 => Some(1),
        ProxySize::P75 => Some(2),
        ProxySize::P100 => Some(3),
        ProxySize::None => None,
    }
}

pub trait ProxyOpener {
    /// Open the proxy file for `preview_size`; the returned reader is
    /// cached in the matching slot of `anim`.
    fn movie_open_proxy<'a>(&self, anim: &'a mut MovieReader,
                            preview_size: ProxySize)
                            -> Option<&'a mut MovieReader>;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slot_indices() {
        assert_eq!(proxy_size_to_array_index(ProxySize::P100), Some(3));
        assert_eq!(proxy_size_to_array_index(ProxySize::None), None);
    }
}
