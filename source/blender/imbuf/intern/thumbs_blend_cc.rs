//! Loading thumbnails embedded in .blend files: either the preview of
//! one data-block (group + id) or the whole-file thumbnail. The blend
//! file reader itself is modelled as a provider trait.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/thumbs_blend.cc";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str =
    "written-partial: blend-file parsing/preview extraction behind provider trait";

pub const ICON_SIZE_PREVIEW: i32 = 256;

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub byte_data: Option<Vec<u8>>,
}

/// Preview image as stored in a blend file (RGBA bytes).
#[derive(Clone, Debug)]
pub struct PreviewImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Stand-in for the blend handle + preview lookup upstream.
pub trait BlendThumbnailSource {
    /// Open the file; None if it cannot be read as a blend file.
    fn open(&self, path: &str) -> bool;
    fn preview_for_id(&self, path: &str, id_code: i32, id_name: &str)
                      -> Option<PreviewImage>;
    fn file_thumbnail(&self, path: &str) -> Option<PreviewImage>;
}

/// Map a data-block group name to its two-letter id code, as upstream
/// does through the id-type table. Unknown groups yield 0.
pub fn idcode_from_name(group: &str) -> i32 {
    let code: &[u8] = match group {
        "Object" => b"OB", "Mesh" => b"ME", "Material" => b"MA",
        "Texture" => b"TE", "Image" => b"IM", "Scene" => b"SC",
        "World" => b"WO", "Camera" => b"CA", "Light" => b"LA",
        "Action" => b"AC", "NodeTree" => b"NT", "Brush" => b"BR",
        "Collection" => b"GR", "Armature" => b"AR", "Curve" => b"CU",
        "Font" => b"VF", "Text" => b"TX", "Sound" => b"SO",
        "MovieClip" => b"MC", "Mask" => b"MS", "GreasePencil" => b"GD",
        _ => return 0,
    };
    (code[0] as i32) | ((code[1] as i32) << 8)
}

/// Convert a stored preview to an ImBuf, scaling down to fit
/// `max_size` on the long edge (nearest neighbour).
pub fn preview_to_imbuf(preview: &PreviewImage, max_size: i32) -> Option<ImBuf> {
    if preview.width == 0 || preview.height == 0 { return None; }
    if preview.pixels.len() < (preview.width * preview.height * 4) as usize {
        return None;
    }
    let long = preview.width.max(preview.height) as i32;
    let (w, h) = if long > max_size && max_size > 0 {
        let scale = max_size as f32 / long as f32;
        (((preview.width as f32 * scale).round() as i32).max(1),
         ((preview.height as f32 * scale).round() as i32).max(1))
    } else {
        (preview.width as i32, preview.height as i32)
    };
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let sy = (y as u32 * preview.height / h as u32).min(preview.height - 1);
        for x in 0..w {
            let sx = (x as u32 * preview.width / w as u32).min(preview.width - 1);
            let s = ((sy * preview.width + sx) * 4) as usize;
            let d = ((y * w + x) * 4) as usize;
            data[d..d + 4].copy_from_slice(&preview.pixels[s..s + 4]);
        }
    }
    Some(ImBuf { x: w, y: h, channels: 4, byte_data: Some(data) })
}

fn load_from_blend_id<S: BlendThumbnailSource>(source: &S, blen_path: &str,
                                               blen_group: &str,
                                               blen_id: &str) -> Option<ImBuf> {
    if !source.open(blen_path) { return None; }
    let id_code = idcode_from_name(blen_group);
    let preview = source.preview_for_id(blen_path, id_code, blen_id)?;
    preview_to_imbuf(&preview, ICON_SIZE_PREVIEW)
}

fn load_from_blendfile<S: BlendThumbnailSource>(source: &S,
                                                blen_path: &str) -> Option<ImBuf> {
    let thumb = source.file_thumbnail(blen_path)?;
    preview_to_imbuf(&thumb, ICON_SIZE_PREVIEW)
}

pub fn imb_thumb_load_blend<S: BlendThumbnailSource>(
    source: &S, blen_path: &str, blen_group: Option<&str>,
    blen_id: Option<&str>) -> Option<ImBuf> {
    match (blen_group, blen_id) {
        (Some(group), Some(id)) => load_from_blend_id(source, blen_path, group, id),
        _ => load_from_blendfile(source, blen_path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake;
    impl BlendThumbnailSource for Fake {
        fn open(&self, _p: &str) -> bool { true }
        fn preview_for_id(&self, _p: &str, code: i32, _id: &str) -> Option<PreviewImage> {
            if code == 0 { return None; }
            Some(PreviewImage { width: 2, height: 2, pixels: vec![255; 16] })
        }
        fn file_thumbnail(&self, _p: &str) -> Option<PreviewImage> {
            Some(PreviewImage { width: 1, height: 1, pixels: vec![0, 0, 0, 255] })
        }
    }
    #[test]
    fn dispatch() {
        assert_eq!(idcode_from_name("Material"), b'M' as i32 | ((b'A' as i32) << 8));
        let img = imb_thumb_load_blend(&Fake, "a.blend", Some("Material"), Some("Mat"))
            .unwrap();
        assert_eq!((img.x, img.y), (2, 2));
        let img = imb_thumb_load_blend(&Fake, "a.blend", None, None).unwrap();
        assert_eq!((img.x, img.y), (1, 1));
    }
}
