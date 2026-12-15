//! Rust port of upstream Blender file `source/blender/blendthumb/src/blendthumb_win32.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/blendthumb/src/blendthumb_win32.cc";
pub const ORIGINAL_LINES: u32 = 226;
pub const STATUS: &str = "written-partial: COM IInitializeWithStream/IThumbnailProvider, IStream, CreateBitmap and WIC scaler recorded as actions";


pub const S_OK: i32 = 0;
pub const S_FALSE: i32 = 1;
pub const E_FAIL: i32 = -2147467259;        // 0x80004005
pub const E_UNEXPECTED: i32 = -2147418113;  // 0x8000FFFF
pub const E_OUTOFMEMORY: i32 = -2147024882; // 0x8007000E
pub const WTSAT_ARGB: u32 = 2;
pub const SEEK_SET: i32 = 0;
pub const SEEK_CUR: i32 = 1;
pub const SEEK_END: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interface { InitializeWithStream, ThumbnailProvider, Unknown }

/// CBlendThumb COM object state (refcount starts at 1, stream set once).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlendThumb { pub ref_count: i32, pub has_stream: bool, pub destroyed: bool }
impl Default for BlendThumb { fn default() -> Self { Self::new() } }
impl BlendThumb {
    pub fn new() -> Self { Self { ref_count: 1, has_stream: false, destroyed: false } }
    pub fn query_interface(&self, iid: Interface) -> i32 {
        match iid { Interface::Unknown => -2147467262 /* E_NOINTERFACE */, _ => S_OK }
    }
    pub fn add_ref(&mut self) -> i32 { self.ref_count += 1; self.ref_count }
    pub fn release(&mut self) -> i32 {
        self.ref_count -= 1;
        if self.ref_count == 0 { self.destroyed = true; /* releases stream */ }
        self.ref_count
    }
    /// Initialize: once only; host then QueryInterfaces the stream into _pStream.
    pub fn initialize(&mut self) -> i32 {
        if self.has_stream { return E_UNEXPECTED; }
        self.has_stream = true; S_OK
    }
}

/// CBlendThumb_CreateInstance: allocate (nothrow), QueryInterface, Release the creator ref.
pub fn create_instance(alloc_ok: bool, iid: Interface) -> (i32, Option<BlendThumb>) {
    if !alloc_ok { return (E_OUTOFMEMORY, None); }
    let mut obj = BlendThumb::new();
    let hr = obj.query_interface(iid);
    if hr == S_OK { obj.add_ref(); } // QI AddRefs; creator Release balances the initial ref
    obj.release();
    (hr, Some(obj))
}

/// IStream -> FileReader adapter bookkeeping.
#[derive(Debug, Clone, Copy, Default)]
pub struct StreamReader { pub offset: u64 }
impl StreamReader {
    pub fn on_read(&mut self, read_size: u32) -> i64 { self.offset += read_size as u64; read_size as i64 }
    pub fn stream_origin(whence: i32) -> u32 { // STREAM_SEEK_SET/CUR/END = 0/1/2
        match whence { SEEK_CUR => 1, SEEK_END => 2, _ => 0 }
    }
    pub fn on_seek(&mut self, new_pos: u64) -> u64 { self.offset = new_pos; self.offset }
}

/// RGBA -> BGRA in place for Windows bitmaps.
pub fn rgba_to_bgra(data: &mut [u8]) {
    for px in data.chunks_exact_mut(4) { px.swap(0, 2); }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    SeekStreamToStart,
    ExtractThumb,                       // blendthumb_create_thumb_from_file
    CreateBitmap { width: i32, height: i32, planes: u32, bits: u32 },
    CoCreateWicImagingFactory,
    WicCreateBitmapFromHbitmap,         // WICBitmapUseAlpha
    CreateDibSection { width: i32, height: i32 }, // top-down: biHeight = -height
    WicCreateBitmapScaler,
    WicScalerInitialize { width: i32, height: i32 }, // Fant interpolation
    WicCopyPixels { stride: i32, len: i32 },
    DeleteObject { resized: bool },
    ReleaseWicObjects,
}

/// Scale-up decision: only when both dimensions are below the requested size cx.
pub fn scaled_size(width: i32, height: i32, cx: u32) -> Option<(i32, i32)> {
    if (width as u32) < cx && (height as u32) < cx {
        let scale = 1.0f32 / (width.max(height) as f32 / cx as f32);
        Some(((width as f32 * scale) as i32, (height as f32 * scale) as i32))
    } else { None }
}

/// GetThumbnail plan after extraction; `bitmap_ok`/`resize_ok` are host results.
pub fn get_thumbnail_plan(width: i32, height: i32, cx: u32, extract_ok: bool,
                          bitmap_ok: bool, resize_ok: bool) -> (i32, Vec<Action>, Option<u32>) {
    let mut acts = vec![Action::SeekStreamToStart, Action::ExtractThumb];
    if !extract_ok { return (S_FALSE, acts, None); }
    acts.push(Action::CreateBitmap { width, height, planes: 1, bits: 32 });
    if !bitmap_ok { return (E_FAIL, acts, None); }
    let alpha = Some(WTSAT_ARGB);
    match scaled_size(width, height, cx) {
        None => (S_OK, acts, alpha),
        Some((nw, nh)) => {
            acts.extend([Action::CoCreateWicImagingFactory, Action::WicCreateBitmapFromHbitmap,
                Action::CreateDibSection { width: nw, height: nh }, Action::WicCreateBitmapScaler,
                Action::WicScalerInitialize { width: nw, height: nh },
                Action::WicCopyPixels { stride: nw * 4, len: nw * nh * 4 },
                Action::DeleteObject { resized: !resize_ok }, Action::ReleaseWicObjects]);
            (if resize_ok { S_OK } else { E_FAIL }, acts, alpha)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn refcount_and_init_once() {
        let mut o = BlendThumb::new();
        assert_eq!(o.initialize(), S_OK);
        assert_eq!(o.initialize(), E_UNEXPECTED);
        assert_eq!(o.add_ref(), 2); assert_eq!(o.release(), 1); assert_eq!(o.release(), 0);
        assert!(o.destroyed);
    }
    #[test] fn bgra_and_scale() {
        let mut d = vec![1, 2, 3, 4]; rgba_to_bgra(&mut d); assert_eq!(d, vec![3, 2, 1, 4]);
        assert_eq!(scaled_size(128, 64, 256), Some((256, 128)));
        assert_eq!(scaled_size(256, 64, 256), None);
        assert_eq!(get_thumbnail_plan(10, 10, 256, false, true, true).0, S_FALSE);
    }
}
