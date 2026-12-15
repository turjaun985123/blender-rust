//! Freedesktop thumbnail cache: URI escaping, MD5 thumb names, cache
//! directories, creation/management with fail thumbs and staleness
//! checks, plus per-path locking. Image/movie/font loading and PNG
//! saving sit behind a provider trait.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/thumbs.cc";
pub const ORIGINAL_LINES: u32 = 842;
pub const STATUS: &str =
    "written-partial: image/movie/font thumbnail loaders and PNG save behind provider trait";

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ThumbSize { Normal = 0, Large = 1, Fail = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ThumbSource { Image = 0, Movie = 1, Blend = 2, Font = 3, ObjectIo = 4, Direct = 5 }

pub const THUMB_SIZE_MAX: usize = 100 * 1024 * 1024;
pub const PREVIEW_RENDER_DEFAULT_HEIGHT: i32 = 128;
pub const PREVIEW_RENDER_LARGE_HEIGHT: i32 = 256;
pub const THUMB_DEFAULT_HASH: &str = "00000000000000000000000000000000";

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub byte_data: Option<Vec<u8>>,
    pub float_data: Option<Vec<f32>>,
    pub metadata: Vec<(String, String)>,
}
impl ImBuf {
    pub fn metadata_get(&self, key: &str) -> Option<&str> {
        self.metadata.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
    pub fn metadata_set(&mut self, key: &str, value: &str) {
        if let Some(slot) = self.metadata.iter_mut().find(|(k, _)| k == key) {
            slot.1 = value.to_string();
        } else {
            self.metadata.push((key.to_string(), value.to_string()));
        }
    }
}

#[derive(Debug, Default)]
pub struct ThumbCancellationToken { cancelled: AtomicBool }
impl ThumbCancellationToken {
    pub fn cancel(&self) { self.cancelled.store(true, Ordering::Release); }
    pub fn reset(&self) { self.cancelled.store(false, Ordering::Release); }
    pub fn is_cancelled(&self) -> bool { self.cancelled.load(Ordering::Acquire) }
}
fn thumb_cancel_requested(token: Option<&ThumbCancellationToken>) -> bool {
    token.map(|t| t.is_cancelled()).unwrap_or(false)
}

// ---- MD5 (for thumbnail file names) -------------------------------------

pub fn md5_hexdigest(data: &[u8]) -> String {
    const S: [u32; 64] = [
        7,12,17,22, 7,12,17,22, 7,12,17,22, 7,12,17,22,
        5,9,14,20, 5,9,14,20, 5,9,14,20, 5,9,14,20,
        4,11,16,23, 4,11,16,23, 4,11,16,23, 4,11,16,23,
        6,10,15,21, 6,10,15,21, 6,10,15,21, 6,10,15,21,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bit_len.to_le_bytes());
    let (mut a0, mut b0, mut c0, mut d0) =
        (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for chunk in msg.chunks_exact(64) {
        let mut m = [0u32; 16];
        for i in 0..16 {
            m[i] = u32::from_le_bytes([chunk[i * 4], chunk[i * 4 + 1],
                                       chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let k = (((i + 1) as f64).sin().abs() * 4294967296.0) as u32;
            let tmp = d;
            d = c;
            c = b;
            b = b.wrapping_add(
                a.wrapping_add(f).wrapping_add(k).wrapping_add(m[g])
                    .rotate_left(S[i]));
            a = tmp;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = String::with_capacity(32);
    for word in [a0, b0, c0, d0] {
        for byte in word.to_le_bytes() { out.push_str(&format!("{byte:02x}")); }
    }
    out
}

// ---- URI escaping --------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsafeCharacterSet(pub u32);
pub const UNSAFE_ALL: UnsafeCharacterSet = UnsafeCharacterSet(0x1);
pub const UNSAFE_ALLOW_PLUS: UnsafeCharacterSet = UnsafeCharacterSet(0x2);
pub const UNSAFE_PATH: UnsafeCharacterSet = UnsafeCharacterSet(0x8);
pub const UNSAFE_HOST: UnsafeCharacterSet = UnsafeCharacterSet(0x10);
pub const UNSAFE_SLASHES: UnsafeCharacterSet = UnsafeCharacterSet(0x20);

/// Acceptability flags for ASCII 32..127, as in the glib-derived table.
const ACCEPTABLE: [u8; 96] = [
    0x00,0x3F,0x20,0x20,0x28,0x00,0x2C,0x3F,0x3F,0x3F,0x3F,0x2A,0x28,0x3F,0x3F,0x1C,
    0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x38,0x20,0x20,0x2C,0x20,0x20,
    0x38,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x20,0x20,0x20,0x20,0x3F,
    0x20,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x20,0x20,0x20,0x3F,0x20,
    0x20,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,
    0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x3F,0x20,0x20,0x20,0x3F,0x20,
];

pub fn escape_uri_string(input: &str, mask: UnsafeCharacterSet) -> String {
    let mut out = String::new();
    for &byte in input.as_bytes() {
        let acceptable = (32..128).contains(&byte)
            && (ACCEPTABLE[(byte - 32) as usize] as u32 & mask.0) != 0;
        if acceptable {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02x}"));
        }
    }
    out
}

pub fn uri_from_filepath(path: &str) -> Option<String> {
    // POSIX form; Windows drive/UNC handling is platform code upstream.
    if !path.starts_with('/') { return None; }
    Some(escape_uri_string(&format!("file://{path}"), UNSAFE_PATH))
}

// ---- cache directories / paths -------------------------------------------

pub fn get_thumb_dir(size: ThumbSize) -> Option<String> {
    let (home_cache, home) = (std::env::var("XDG_CACHE_HOME").ok(),
                              std::env::var("HOME").ok());
    let mut dir = match (&home_cache, &home) {
        (Some(cache), _) => cache.clone(),
        (None, Some(home)) => format!("{home}/.cache"),
        _ => return None,
    };
    dir.push_str(match size {
        ThumbSize::Normal => "/thumbnails/normal/",
        ThumbSize::Large => "/thumbnails/large/",
        ThumbSize::Fail => "/thumbnails/fail/blender/",
    });
    Some(dir)
}

pub fn thumbname_from_uri(uri: &str) -> String {
    format!("{}.png", md5_hexdigest(uri.as_bytes()))
}
pub fn thumbpath_from_uri(uri: &str, size: ThumbSize) -> Option<String> {
    Some(format!("{}{}", get_thumb_dir(size)?, thumbname_from_uri(uri)))
}
pub fn imb_thumb_makedirs() {
    for size in [ThumbSize::Normal, ThumbSize::Large, ThumbSize::Fail] {
        if let Some(dir) = get_thumb_dir(size) {
            let _ = std::fs::create_dir_all(dir);
        }
    }
}

fn thumbhash_from_path<F: Fn() -> Option<String>>(source: ThumbSource,
                                                  font_hash: F) -> Option<String> {
    match source {
        ThumbSource::Font => font_hash(),
        _ => None,
    }
}

/// Split a library path "/a/b.blend/Group/Id" into file, group, id.
pub fn split_lib_path(path: &str) -> (String, Option<String>, Option<String>) {
    if let Some(pos) = path.find(".blend/") {
        let file = &path[..pos + 6];
        let rest = &path[pos + 7..];
        let mut parts = rest.splitn(2, '/');
        if let (Some(group), Some(id)) = (parts.next(), parts.next()) {
            if !group.is_empty() && !id.is_empty() {
                return (file.to_string(), Some(group.to_string()),
                        Some(id.to_string()));
            }
        }
    }
    (path.to_string(), None, None)
}

fn skip_thumbnails_for_filepath(filepath: &str) -> bool {
    if !filepath.ends_with(".blend") { return false; }
    let temp = std::env::temp_dir();
    filepath.starts_with(temp.to_string_lossy().as_ref())
}

// ---- provider ------------------------------------------------------------

pub trait ThumbProvider {
    fn load_image_thumb(&self, path: &str, tsize: i32) -> Option<ImBuf>;
    fn load_blend_thumb(&self, path: &str, group: Option<&str>,
                        id: Option<&str>) -> Option<ImBuf>;
    fn load_font_thumb(&self, path: &str, x: i32, y: i32) -> Option<ImBuf>;
    fn load_movie_preview(&self, path: &str) -> Option<ImBuf>;
    fn load_cached(&self, thumb_path: &str) -> Option<ImBuf>;
    fn save_png(&self, img: &ImBuf, path: &str) -> bool;
    fn file_mtime(&self, path: &str) -> Option<i64>;
    fn exists(&self, path: &str) -> bool;
    fn delete(&self, path: &str);
    fn rename_overwrite(&self, from: &str, to: &str) -> bool;
    fn font_hash(&self) -> Option<String> { None }
    fn is_offline(&self, _path: &str) -> bool { false }
}

fn scale_down_box(img: &mut ImBuf, tsize: i32) {
    if img.x <= tsize && img.y <= tsize { return; }
    let scale = (tsize as f32 / img.x as f32).min(tsize as f32 / img.y as f32);
    let ex = ((img.x as f32 * scale) as i32).max(1);
    let ey = ((img.y as f32 * scale) as i32).max(1);
    // Convert float to byte first, as upstream does to save time.
    if img.byte_data.is_none() {
        if let Some(floats) = &img.float_data {
            img.byte_data = Some(floats.iter()
                .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8).collect());
        }
    }
    img.float_data = None;
    if let Some(src) = img.byte_data.take() {
        let (sw, sh) = (img.x as usize, img.y as usize);
        let mut dst = vec![0u8; (ex * ey * 4) as usize];
        for y in 0..ey as usize {
            let y0 = y * sh / ey as usize;
            let y1 = ((y + 1) * sh / ey as usize).max(y0 + 1).min(sh);
            for x in 0..ex as usize {
                let x0 = x * sw / ex as usize;
                let x1 = ((x + 1) * sw / ex as usize).max(x0 + 1).min(sw);
                let mut acc = [0u32; 4];
                let mut count = 0u32;
                for sy in y0..y1 {
                    for sx in x0..x1 {
                        let i = (sy * sw + sx) * 4;
                        for c in 0..4 { acc[c] += src[i + c] as u32; }
                        count += 1;
                    }
                }
                let d = (y * ex as usize + x) * 4;
                for c in 0..4 { dst[d + c] = (acc[c] / count.max(1)) as u8; }
            }
        }
        img.byte_data = Some(dst);
    }
    img.x = ex;
    img.y = ey;
}

#[allow(clippy::too_many_arguments)]
fn thumb_create_ex<P: ThumbProvider>(
    provider: &P, file_path: &str, uri: &str, thumb: &str,
    hash: Option<&str>, blen_group: Option<&str>, blen_id: Option<&str>,
    size: ThumbSize, source: ThumbSource, mut img: Option<ImBuf>,
    cancel_token: Option<&ThumbCancellationToken>) -> Option<ImBuf> {
    if thumb_cancel_requested(cancel_token) { return None; }
    imb_thumb_makedirs();
    let tsize = match size {
        ThumbSize::Normal => PREVIEW_RENDER_DEFAULT_HEIGHT,
        ThumbSize::Large => PREVIEW_RENDER_LARGE_HEIGHT,
        ThumbSize::Fail => 1,
    };
    let tdir = get_thumb_dir(size)?;
    let tpath = format!("{tdir}{thumb}");
    let temp = format!("{tdir}blender_{}_{thumb}.png", std::process::id());
    if file_path.starts_with(&tdir) { return None; }
    let mut mtime = "0".to_string();
    if size == ThumbSize::Fail {
        img = Some(ImBuf { x: 1, y: 1, channels: 4,
                           byte_data: Some(vec![0, 0, 0, 0]),
                           float_data: None, metadata: vec![] });
    } else {
        if img.is_none() {
            img = match source {
                ThumbSource::Image => provider.load_image_thumb(file_path, tsize),
                ThumbSource::Blend =>
                    provider.load_blend_thumb(file_path, blen_group, blen_id),
                ThumbSource::Font =>
                    provider.load_font_thumb(file_path, tsize, tsize),
                ThumbSource::ObjectIo => {
                    if file_path.ends_with(".svg") {
                        provider.load_image_thumb(file_path, tsize)
                    } else { None }
                }
                ThumbSource::Movie => provider.load_movie_preview(file_path),
                ThumbSource::Direct => None,
            };
        }
        let mut image = img?;
        if let Some(mt) = provider.file_mtime(file_path) {
            mtime = mt.to_string();
        }
        if thumb_cancel_requested(cancel_token) { return None; }
        scale_down_box(&mut image, tsize);
        img = Some(image);
    }
    if thumb_cancel_requested(cancel_token) { return None; }
    let mut image = img?;
    image.metadata_set("Software", "Blender");
    image.metadata_set("Thumb::URI", uri);
    image.metadata_set("Description", &format!("Thumbnail for {uri}"));
    image.metadata_set("Thumb::MTime", &mtime);
    if let Some(hash) = hash {
        image.metadata_set("X-Blender::Hash", hash);
    }
    if image.byte_data.is_none() {
        if let Some(floats) = &image.float_data {
            image.byte_data = Some(floats.iter()
                .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8).collect());
        }
    }
    image.float_data = None;
    if provider.save_png(&image, &temp) {
        provider.rename_overwrite(&temp, &tpath);
    }
    Some(image)
}

#[allow(clippy::too_many_arguments)]
fn thumb_create_or_fail<P: ThumbProvider>(
    provider: &P, file_path: &str, uri: &str, thumb: &str,
    hash: Option<&str>, blen_group: Option<&str>, blen_id: Option<&str>,
    size: ThumbSize, source: ThumbSource,
    cancel_token: Option<&ThumbCancellationToken>) -> Option<ImBuf> {
    let img = thumb_create_ex(provider, file_path, uri, thumb, hash,
                              blen_group, blen_id, size, source, None, cancel_token);
    if img.is_none() && !thumb_cancel_requested(cancel_token) {
        // Record the failure so we do not retry until the file changes.
        let _ = thumb_create_ex(provider, file_path, uri, thumb, hash,
                                blen_group, blen_id, ThumbSize::Fail, source,
                                None, None);
    }
    img
}

pub fn imb_thumb_create<P: ThumbProvider>(provider: &P, filepath: &str,
                                          size: ThumbSize, source: ThumbSource,
                                          img: Option<ImBuf>) -> Option<ImBuf> {
    if source == ThumbSource::Direct { return None; }
    if skip_thumbnails_for_filepath(filepath) { return None; }
    let uri = uri_from_filepath(filepath)?;
    let thumb = thumbname_from_uri(&uri);
    thumb_create_ex(provider, filepath, &uri, &thumb, None, None, None,
                    size, source, img, None)
}

pub fn imb_thumb_read<P: ThumbProvider>(provider: &P, file_or_lib_path: &str,
                                        size: ThumbSize) -> Option<ImBuf> {
    let uri = uri_from_filepath(file_or_lib_path)?;
    let thumb = thumbpath_from_uri(&uri, size)?;
    provider.load_cached(&thumb)
}

pub fn imb_thumb_delete<P: ThumbProvider>(provider: &P, file_or_lib_path: &str,
                                          size: ThumbSize) {
    let Some(uri) = uri_from_filepath(file_or_lib_path) else { return };
    let Some(thumb) = thumbpath_from_uri(&uri, size) else { return };
    if file_or_lib_path == thumb { return; }
    if provider.exists(&thumb) { provider.delete(&thumb); }
}

pub fn imb_thumb_manage<P: ThumbProvider>(
    provider: &P, file_or_lib_path: &str, size: ThumbSize, source: ThumbSource,
    cancel_token: Option<&ThumbCancellationToken>) -> Option<ImBuf> {
    if thumb_cancel_requested(cancel_token) { return None; }
    if source == ThumbSource::Direct {
        let mut thumb = provider.load_cached(file_or_lib_path)?;
        if thumb.byte_data.is_none() {
            if let Some(floats) = &thumb.float_data {
                thumb.byte_data = Some(floats.iter()
                    .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8).collect());
            }
        }
        thumb.float_data = None;
        return Some(thumb);
    }
    if skip_thumbnails_for_filepath(file_or_lib_path) { return None; }
    let (file_path, blen_group, blen_id) = if source == ThumbSource::Blend {
        split_lib_path(file_or_lib_path)
    } else {
        (file_or_lib_path.to_string(), None, None)
    };
    let uri = uri_from_filepath(file_or_lib_path)?;
    if provider.is_offline(&file_path) {
        let thumb = thumbpath_from_uri(&uri, size)?;
        return provider.load_cached(&thumb);
    }
    // Existing fail thumb: do not recreate unless the source is newer.
    if let Some(fail_path) = thumbpath_from_uri(&uri, ThumbSize::Fail) {
        if provider.exists(&fail_path) {
            let fail_mtime = provider.file_mtime(&fail_path).unwrap_or(0);
            let src_mtime = provider.file_mtime(&file_path).unwrap_or(0);
            if fail_mtime >= src_mtime { return None; }
            provider.delete(&fail_path);
        }
    }
    let thumb_name = thumbname_from_uri(&uri);
    let thumb_path = thumbpath_from_uri(&uri, size)?;
    if file_or_lib_path == thumb_path {
        return provider.load_cached(&thumb_path);
    }
    if let Some(existing) = provider.load_cached(&thumb_path) {
        let hash = thumbhash_from_path(source, || provider.font_hash());
        let mut regenerate = false;
        match existing.metadata_get("Thumb::MTime") {
            Some(mtime) => {
                let stored: i64 = mtime.parse().unwrap_or(-1);
                regenerate = provider.file_mtime(&file_path).unwrap_or(0) != stored;
            }
            None => regenerate = true,
        }
        if let Some(hash) = &hash {
            if existing.metadata_get("X-Blender::Hash") != Some(hash.as_str()) {
                regenerate = true;
            }
        }
        if !regenerate { return Some(existing); }
        imb_thumb_delete(provider, file_or_lib_path, ThumbSize::Normal);
        imb_thumb_delete(provider, file_or_lib_path, ThumbSize::Large);
        imb_thumb_delete(provider, file_or_lib_path, ThumbSize::Fail);
        return thumb_create_or_fail(provider, &file_path, &uri, &thumb_name,
                                    hash.as_deref(), blen_group.as_deref(),
                                    blen_id.as_deref(), size, source, cancel_token);
    }
    let hash = thumbhash_from_path(source, || provider.font_hash());
    thumb_create_or_fail(provider, &file_path, &uri, &thumb_name,
                         hash.as_deref(), blen_group.as_deref(),
                         blen_id.as_deref(), size, source, cancel_token)
}

// ---- per-path locks --------------------------------------------------------

struct ThumbLocks {
    locked_paths: HashSet<String>,
    lock_counter: i32,
}
fn thumb_locks() -> &'static (Mutex<ThumbLocks>, Condvar) {
    static LOCKS: OnceLock<(Mutex<ThumbLocks>, Condvar)> = OnceLock::new();
    LOCKS.get_or_init(|| (Mutex::new(ThumbLocks {
        locked_paths: HashSet::new(), lock_counter: 0,
    }), Condvar::new()))
}

pub fn imb_thumb_locks_acquire() {
    let (mutex, _) = thumb_locks();
    let mut locks = mutex.lock().unwrap();
    locks.lock_counter += 1;
    assert!(locks.lock_counter > 0);
}
pub fn imb_thumb_locks_release() {
    let (mutex, _) = thumb_locks();
    let mut locks = mutex.lock().unwrap();
    assert!(locks.lock_counter > 0);
    locks.lock_counter -= 1;
    if locks.lock_counter == 0 { locks.locked_paths.clear(); }
}
pub fn imb_thumb_path_lock(path: &str) {
    let (mutex, cond) = thumb_locks();
    let mut locks = mutex.lock().unwrap();
    assert!(locks.lock_counter > 0);
    while !locks.locked_paths.insert(path.to_string()) {
        locks = cond.wait(locks).unwrap();
    }
}
pub fn imb_thumb_path_unlock(path: &str) {
    let (mutex, cond) = thumb_locks();
    let mut locks = mutex.lock().unwrap();
    assert!(locks.lock_counter > 0);
    assert!(locks.locked_paths.remove(path));
    cond.notify_all();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn md5_known_vectors() {
        assert_eq!(md5_hexdigest(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(md5_hexdigest(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
    }
    #[test]
    fn uri_escaping() {
        assert_eq!(uri_from_filepath("/tmp/a b.png").unwrap(),
                   "file:///tmp/a%20b.png");
        assert!(uri_from_filepath("relative.png").is_none());
    }
    #[test]
    fn lib_path_split() {
        let (f, g, id) = split_lib_path("/x/y.blend/Material/Mat.001");
        assert_eq!(f, "/x/y.blend");
        assert_eq!(g.as_deref(), Some("Material"));
        assert_eq!(id.as_deref(), Some("Mat.001"));
    }
}
