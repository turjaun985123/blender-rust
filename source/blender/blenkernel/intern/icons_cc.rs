//! The dynamic icon registry: maps icon ids to their backing data
//! (ID preview, image buffer, preview image, vector geometry,
//! studio light, GP layer colour), allocates ids, and owns the
//! geometry/image payloads it is handed.
//!
//! Self-contained: external objects are opaque handles plus the
//! small amount of state this file itself reads/writes (their stored
//! icon id, preview buffers). A registry value is the core; a
//! process-wide instance behind a mutex mirrors the original globals.

use std::collections::HashMap;
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/icons.cc";
pub const ORIGINAL_LINES: usize = 673;
pub const STATUS: &str = "written-partial: preview rendering/finished checks, studio-light icon-id clearing and editor drawinfo ownership are external (modelled as handles/callback); background-mode and main-thread asserts are explicit flags instead of globals";

/// `obj_type` values from BKE_icons.hh.
pub mod icon_data {
    pub const ID: i8 = 0;
    pub const IMBUF: i8 = 1;
    pub const PREVIEW: i8 = 2;
    pub const GEOM: i8 = 3;
    pub const STUDIOLIGHT: i8 = 4;
    pub const GPLAYER: i8 = 5;
}
/// Only unmanaged icons may be removed through the generic delete.
pub const ICON_FLAG_MANAGED: i8 = 1 << 0;
/// `eIconSizes` (DNA_ID_enums.h).
pub const ICON_SIZE_ICON: usize = 0;
pub const ICON_SIZE_PREVIEW: usize = 1;
pub const NUM_ICON_SIZES: usize = 2;
/// Preview flag set when an ID icon changes.
pub const PRV_CHANGED: i32 = 1;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IconGeom {
    pub icon_id: i32,
    pub coords_len: usize,
    pub coords_range: [i32; 2],
    pub coords: Vec<[u8; 2]>,
    pub colors: Vec<[u8; 4]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImageBuffer {
    pub width: i32,
    pub height: i32,
    pub channels: i32,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct PreviewImage {
    pub icon_id: i32,
    pub width: [i32; NUM_ICON_SIZES],
    pub height: [i32; NUM_ICON_SIZES],
    pub rect: [Option<Vec<u8>>; NUM_ICON_SIZES],
    pub flag: [i32; NUM_ICON_SIZES],
    pub changed_timestamp: [i32; NUM_ICON_SIZES],
    /// Whether rendering finished per size (external upstream).
    pub finished: [bool; NUM_ICON_SIZES],
}

#[derive(Clone, Debug)]
pub enum IconObject {
    Id { handle: u64, preview: Option<Box<PreviewImage>> },
    ImBuf(Box<ImageBuffer>),
    Preview(Box<PreviewImage>),
    Geom(Box<IconGeom>),
    StudioLight { handle: u64 },
    GpLayer { handle: u64 },
}
impl IconObject {
    pub fn obj_type(&self) -> i8 {
        match self {
            IconObject::Id { .. } => icon_data::ID,
            IconObject::ImBuf(_) => icon_data::IMBUF,
            IconObject::Preview(_) => icon_data::PREVIEW,
            IconObject::Geom(_) => icon_data::GEOM,
            IconObject::StudioLight { .. } => icon_data::STUDIOLIGHT,
            IconObject::GpLayer { .. } => icon_data::GPLAYER,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Icon {
    pub object: IconObject,
    pub flag: i8,
    /// ID type for ID icons, 0 otherwise.
    pub id_type: i16,
    /// Editor-owned draw info, released through the registry's
    /// callback when the icon is freed.
    pub drawinfo: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconBufferRef {
    pub width: i32,
    pub height: i32,
    pub channels: i32,
    pub buffer: Vec<u8>,
}

/// What freeing an icon must tell the outside world: which stored
/// icon-id field to zero (the registry cannot reach into ID /
/// preview / layer / studio-light structs it does not own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconFreeNotice {
    ClearIdIconId(u64),
    ClearPreviewIconId,
    ClearGpLayerIconId(u64),
    ClearGeomIconId,
    UnsetStudioLightIconId { handle: u64, icon_id: i32 },
    FreedImBuf,
}

pub struct IconRegistry {
    icons: HashMap<i32, Icon>,
    next_id: i32,
    first_id: i32,
    deferred_delete: Vec<i32>,
    /// Background mode: icon creation is suppressed entirely.
    pub background: bool,
    pub drawinfo_free: Option<Box<dyn FnMut(u64) + Send>>,
    pub free_notices: Vec<IconFreeNotice>,
}

impl Default for IconRegistry {
    fn default() -> Self {
        Self::new(1)
    }
}

impl IconRegistry {
    pub fn new(first_dynamic_id: i32) -> Self {
        Self {
            icons: HashMap::new(),
            next_id: first_dynamic_id,
            first_id: first_dynamic_id,
            deferred_delete: Vec::new(),
            background: false,
            drawinfo_free: None,
            free_notices: Vec::new(),
        }
    }
    /// `BKE_icons_init`: (re)set the dynamic id range.
    pub fn init(&mut self, first_dynamic_id: i32) {
        self.next_id = first_dynamic_id;
        self.first_id = first_dynamic_id;
        self.deferred_delete.clear();
    }
    pub fn len(&self) -> usize {
        self.icons.len()
    }
    pub fn is_empty(&self) -> bool {
        self.icons.is_empty()
    }

    /// Next free id. Normally just counts up; after wrapping past
    /// `i32::MAX` it scans for the smallest unused id in range, and
    /// returns 0 when the whole range is taken.
    fn next_free_id(&mut self) -> i32 {
        if self.next_id >= self.first_id {
            let id = self.next_id;
            self.next_id = self.next_id.wrapping_add(1);
            return id;
        }
        let mut candidate = self.first_id;
        while self.icons.contains_key(&candidate) && candidate >= self.first_id {
            candidate = candidate.wrapping_add(1);
            if candidate == self.first_id {
                break;
            }
        }
        if candidate >= self.first_id && !self.icons.contains_key(&candidate) {
            candidate
        } else {
            0
        }
    }

    fn create(&mut self, icon_id: i32, object: IconObject, managed: bool) -> i32 {
        self.icons.insert(
            icon_id,
            Icon {
                object,
                flag: if managed { ICON_FLAG_MANAGED } else { 0 },
                id_type: 0,
                drawinfo: None,
            },
        );
        icon_id
    }

    fn free_icon(&mut self, icon_id: i32, icon: Icon, clear_owner: bool) {
        if clear_owner {
            let notice = match &icon.object {
                IconObject::Id { handle, .. } => Some(IconFreeNotice::ClearIdIconId(*handle)),
                IconObject::ImBuf(_) => Some(IconFreeNotice::FreedImBuf),
                IconObject::Preview(_) => Some(IconFreeNotice::ClearPreviewIconId),
                IconObject::GpLayer { handle } => {
                    Some(IconFreeNotice::ClearGpLayerIconId(*handle))
                }
                IconObject::Geom(_) => Some(IconFreeNotice::ClearGeomIconId),
                IconObject::StudioLight { handle } => Some(
                    IconFreeNotice::UnsetStudioLightIconId { handle: *handle, icon_id },
                ),
            };
            if let Some(notice) = notice {
                self.free_notices.push(notice);
            }
        }
        if let (Some(drawinfo), Some(free)) = (icon.drawinfo, self.drawinfo_free.as_mut()) {
            free(drawinfo);
        }
        // Owned payloads (geom, image, preview) drop with `icon`.
    }

    /// Free everything, including queued deferred deletions.
    pub fn free_all(&mut self) {
        let icons: Vec<(i32, Icon)> = self.icons.drain().collect();
        for (id, icon) in icons {
            self.free_icon(id, icon, false);
        }
        self.deferred_delete.clear();
    }

    /// Process icons queued for deferred deletion (queued when an ID
    /// icon is deleted off the main thread).
    pub fn deferred_free(&mut self) {
        let queue = std::mem::take(&mut self.deferred_delete);
        for icon_id in queue {
            if let Some(icon) = self.icons.remove(&icon_id) {
                self.free_icon(icon_id, icon, false);
            }
        }
    }

    /// Tag an ID icon's previews as changed. No-op for id 0,
    /// background mode, unknown ids, and non-ID icons.
    pub fn icon_changed(&mut self, icon_id: i32) {
        if icon_id == 0 || self.background {
            return;
        }
        if let Some(icon) = self.icons.get_mut(&icon_id) {
            if let IconObject::Id { preview: Some(preview), .. } = &mut icon.object {
                for size in 0..NUM_ICON_SIZES {
                    preview.flag[size] |= PRV_CHANGED;
                    preview.changed_timestamp[size] += 1;
                }
            }
        }
    }

    /// Ensure an icon for an ID. `stored_icon_id` is the ID's own
    /// field, kept in sync (also into its preview when present).
    pub fn icon_id_ensure(
        &mut self,
        handle: u64,
        id_type: i16,
        stored_icon_id: &mut i32,
        preview: Option<Box<PreviewImage>>,
    ) -> i32 {
        if self.background {
            return 0;
        }
        if *stored_icon_id != 0 {
            return *stored_icon_id;
        }
        let icon_id = self.next_free_id();
        if icon_id == 0 {
            return 0;
        }
        *stored_icon_id = icon_id;
        let mut preview = preview;
        if let Some(p) = preview.as_mut() {
            debug_assert!(p.icon_id == 0 || p.icon_id == icon_id);
            p.icon_id = icon_id;
        }
        self.create(icon_id, IconObject::Id { handle, preview }, true);
        if let Some(icon) = self.icons.get_mut(&icon_id) {
            icon.id_type = id_type;
        }
        icon_id
    }

    pub fn icon_gplayer_color_ensure(&mut self, handle: u64, stored_icon_id: &mut i32) -> i32 {
        if self.background {
            return 0;
        }
        if *stored_icon_id != 0 {
            return *stored_icon_id;
        }
        let icon_id = self.next_free_id();
        if icon_id == 0 {
            return 0;
        }
        *stored_icon_id = icon_id;
        self.create(icon_id, IconObject::GpLayer { handle }, true)
    }

    /// Ensure an icon for a preview, optionally tied to an ID whose
    /// stored id and the preview's are synchronised either way.
    pub fn icon_preview_ensure(
        &mut self,
        id: Option<(u64, i16, &mut i32)>,
        preview: &mut PreviewImage,
    ) -> i32 {
        if self.background {
            return 0;
        }
        if preview.icon_id != 0 {
            return preview.icon_id;
        }
        if let Some((_, _, stored)) = &id {
            if **stored != 0 {
                preview.icon_id = **stored;
                return preview.icon_id;
            }
        }
        let icon_id = self.next_free_id();
        if icon_id == 0 {
            return 0;
        }
        preview.icon_id = icon_id;
        match id {
            Some((handle, id_type, stored)) => {
                *stored = icon_id;
                // The preview itself stays with the ID upstream; the
                // registry keeps a snapshot for buffer queries.
                let snapshot = Box::new(preview.clone());
                self.create(
                    icon_id,
                    IconObject::Id { handle, preview: Some(snapshot) },
                    true,
                );
                if let Some(icon) = self.icons.get_mut(&icon_id) {
                    icon.id_type = id_type;
                }
            }
            None => {
                let snapshot = Box::new(preview.clone());
                self.create(icon_id, IconObject::Preview(snapshot), true);
            }
        }
        icon_id
    }

    /// Create an icon owning an image buffer.
    pub fn icon_imbuf_create(&mut self, image: ImageBuffer) -> i32 {
        let icon_id = self.next_free_id();
        self.create(icon_id, IconObject::ImBuf(Box::new(image)), true)
    }

    pub fn icon_imbuf_get_buffer(&self, icon_id: i32) -> Option<&ImageBuffer> {
        match self.icons.get(&icon_id).map(|i| &i.object) {
            Some(IconObject::ImBuf(image)) => Some(image),
            _ => None,
        }
    }
    pub fn icon_is_imbuf(&self, icon_id: i32) -> bool {
        matches!(
            self.icons.get(&icon_id).map(|i| &i.object),
            Some(IconObject::ImBuf(_))
        )
    }

    fn buffer_from_preview(preview: &PreviewImage, size: usize) -> Option<IconBufferRef> {
        let rect = preview.rect.get(size)?.as_ref()?;
        Some(IconBufferRef {
            width: preview.width[size],
            height: preview.height[size],
            channels: 4,
            buffer: rect.clone(),
        })
    }

    /// Drawable buffer for imbuf / ID-preview / preview icons.
    pub fn icon_get_buffer(&self, icon_id: i32, size: usize) -> Option<IconBufferRef> {
        let icon = self.icons.get(&icon_id)?;
        match &icon.object {
            IconObject::ImBuf(image) => {
                if image.data.is_empty() {
                    return None;
                }
                Some(IconBufferRef {
                    width: image.width,
                    height: image.height,
                    channels: image.channels,
                    buffer: image.data.clone(),
                })
            }
            IconObject::Id { preview, .. } => {
                preview.as_ref().and_then(|p| Self::buffer_from_preview(p, size))
            }
            IconObject::Preview(preview) => {
                if !preview.finished.get(size).copied().unwrap_or(false) {
                    return None;
                }
                Self::buffer_from_preview(preview, size)
            }
            _ => None,
        }
    }

    pub fn icon_get(&self, icon_id: i32) -> Option<&Icon> {
        self.icons.get(&icon_id)
    }
    /// Insert an icon under a chosen id (internal/static icons).
    /// Returns false when the id is already taken.
    pub fn icon_set(&mut self, icon_id: i32, icon: Icon) -> bool {
        if self.icons.contains_key(&icon_id) {
            return false;
        }
        self.icons.insert(icon_id, icon);
        true
    }

    /// Delete an ID's icon. Off-main-thread deletion is deferred.
    pub fn icon_id_delete(&mut self, stored_icon_id: &mut i32, is_main_thread: bool) {
        let icon_id = *stored_icon_id;
        if icon_id == 0 {
            return;
        }
        *stored_icon_id = 0;
        if !is_main_thread {
            self.deferred_delete.push(icon_id);
            return;
        }
        self.deferred_free();
        if let Some(icon) = self.icons.remove(&icon_id) {
            self.free_icon(icon_id, icon, false);
        }
    }

    pub fn icon_delete(&mut self, icon_id: i32) -> bool {
        if icon_id == 0 {
            return false;
        }
        match self.icons.remove(&icon_id) {
            Some(icon) => {
                self.free_icon(icon_id, icon, true);
                true
            }
            None => false,
        }
    }

    /// Generic delete: managed icons refuse and stay registered.
    pub fn icon_delete_unmanaged(&mut self, icon_id: i32) -> bool {
        if icon_id == 0 {
            return false;
        }
        match self.icons.remove(&icon_id) {
            Some(icon) if icon.flag & ICON_FLAG_MANAGED != 0 => {
                self.icons.insert(icon_id, icon);
                false
            }
            Some(icon) => {
                self.free_icon(icon_id, icon, true);
                true
            }
            None => false,
        }
    }

    /// Ensure an icon for vector geometry (unmanaged: the geometry
    /// owner deletes it through the generic path). The registry
    /// takes ownership of the geometry payload.
    pub fn icon_geom_ensure(&mut self, mut geom: Box<IconGeom>) -> i32 {
        if geom.icon_id != 0 {
            return geom.icon_id;
        }
        geom.icon_id = self.next_free_id();
        let icon_id = geom.icon_id;
        self.create(icon_id, IconObject::Geom(geom), false)
    }

    pub fn icon_ensure_studio_light(&mut self, handle: u64, id_type: i16) -> i32 {
        let icon_id = self.next_free_id();
        self.create(icon_id, IconObject::StudioLight { handle }, false);
        if let Some(icon) = self.icons.get_mut(&icon_id) {
            icon.id_type = id_type;
        }
        icon_id
    }
}

/// Parse the `.dat` vector-icon format: 4-byte `VCO\0` header, two
/// range bytes, two ignored bytes, then per triangle 3 coordinate
/// pairs followed (after all coords) by 3 RGBA colours — coords and
/// colours are stored as two blocks, each one third of the payload.
pub fn icon_geom_from_memory(data: &[u8]) -> Option<IconGeom> {
    if data.len() <= 8 {
        return None;
    }
    let data_len = data.len() - 8;
    let div = 3 * 2 * 3;
    let coords_len = data_len / div;
    if coords_len * div != data_len {
        return None;
    }
    if &data[..4] != b"VCO\0" {
        return None;
    }
    let coords_range = [data[4] as i32, data[5] as i32];
    // data[6], data[7]: ignored x/y.
    let payload = &data[8..];
    let coords_bytes = &payload[..data_len / 3];
    let colors_bytes = &payload[data_len / 3..];
    let coords: Vec<[u8; 2]> =
        coords_bytes.chunks_exact(2).map(|c| [c[0], c[1]]).collect();
    let colors: Vec<[u8; 4]> =
        colors_bytes.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
    debug_assert_eq!(coords.len(), coords_len * 3);
    debug_assert_eq!(colors.len(), coords_len * 3);
    Some(IconGeom { icon_id: 0, coords_len, coords_range, coords, colors })
}

pub fn icon_geom_from_file(filename: &str) -> Option<IconGeom> {
    let data = std::fs::read(filename).ok()?;
    icon_geom_from_memory(&data)
}

/// Process-wide registry mirroring the original globals.
static GLOBAL_ICONS: Mutex<Option<IconRegistry>> = Mutex::new(None);

pub fn with_global_icons<R>(f: impl FnOnce(&mut IconRegistry) -> R) -> R {
    let mut guard = GLOBAL_ICONS.lock().unwrap_or_else(|e| e.into_inner());
    f(guard.get_or_insert_with(|| IconRegistry::new(1)))
}
pub fn icons_init(first_dynamic_id: i32) {
    with_global_icons(|r| r.init(first_dynamic_id));
}
pub fn icons_free() {
    with_global_icons(|r| r.free_all());
}
pub fn icons_deferred_free() {
    with_global_icons(|r| r.deferred_free());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geom_bytes() -> Vec<u8> {
        // One triangle: header + 6 coord bytes + 12 colour bytes.
        let mut data = b"VCO\0".to_vec();
        data.extend_from_slice(&[0, 255, 0, 0]);
        data.extend_from_slice(&[0, 0, 255, 0, 0, 255]);
        data.extend_from_slice(&[255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255]);
        data
    }

    #[test]
    fn geom_parse_and_rejects() {
        let geom = icon_geom_from_memory(&geom_bytes()).unwrap();
        assert_eq!(geom.coords_len, 1);
        assert_eq!(geom.coords_range, [0, 255]);
        assert_eq!(geom.coords[1], [255, 0]);
        assert_eq!(geom.colors[2], [0, 0, 255, 255]);
        assert!(icon_geom_from_memory(&[0; 8]).is_none());
        let mut bad = geom_bytes();
        bad[0] = b'X';
        assert!(icon_geom_from_memory(&bad).is_none());
        let mut short = geom_bytes();
        short.pop();
        assert!(icon_geom_from_memory(&short).is_none());
    }

    #[test]
    fn id_ensure_syncs_and_background_suppresses() {
        let mut reg = IconRegistry::new(4096);
        let mut stored = 0;
        let id = reg.icon_id_ensure(42, 7, &mut stored, None);
        assert_eq!(id, 4096);
        assert_eq!(stored, 4096);
        assert_eq!(reg.icon_id_ensure(42, 7, &mut stored, None), 4096);
        assert_eq!(reg.len(), 1);
        reg.background = true;
        let mut stored2 = 0;
        assert_eq!(reg.icon_id_ensure(43, 7, &mut stored2, None), 0);
    }

    #[test]
    fn managed_delete_refused_unmanaged_ok() {
        let mut reg = IconRegistry::new(10);
        let image = ImageBuffer { width: 1, height: 1, channels: 4, data: vec![1, 2, 3, 4] };
        let managed = reg.icon_imbuf_create(image);
        assert!(reg.icon_is_imbuf(managed));
        assert!(!reg.icon_delete_unmanaged(managed));
        assert!(reg.icon_get(managed).is_some());
        let geom_id = reg.icon_geom_ensure(Box::new(icon_geom_from_memory(&geom_bytes()).unwrap()));
        assert!(reg.icon_delete_unmanaged(geom_id));
        assert!(reg.icon_delete(managed));
        assert!(!reg.icon_delete(managed));
        assert!(!reg.icon_delete(0));
    }

    #[test]
    fn deferred_delete_and_changed() {
        let mut reg = IconRegistry::new(10);
        let mut preview = Box::new(PreviewImage::default());
        preview.rect[0] = Some(vec![9; 4]);
        preview.width[0] = 1;
        preview.height[0] = 1;
        let mut stored = 0;
        let id = reg.icon_id_ensure(1, 3, &mut stored, Some(preview));
        reg.icon_changed(id);
        let buf = reg.icon_get_buffer(id, ICON_SIZE_ICON).unwrap();
        assert_eq!(buf.buffer, vec![9; 4]);
        assert_eq!(buf.channels, 4);
        // Off-main-thread delete only queues.
        reg.icon_id_delete(&mut stored, false);
        assert_eq!(stored, 0);
        assert!(reg.icon_get(id).is_some());
        reg.deferred_free();
        assert!(reg.icon_get(id).is_none());
    }

    #[test]
    fn preview_ensure_paths() {
        let mut reg = IconRegistry::new(10);
        let mut preview = PreviewImage::default();
        let id = reg.icon_preview_ensure(None, &mut preview);
        assert_eq!(preview.icon_id, id);
        // Unfinished preview yields no buffer.
        assert!(reg.icon_get_buffer(id, ICON_SIZE_ICON).is_none());
        // Existing preview id short-circuits.
        assert_eq!(reg.icon_preview_ensure(None, &mut preview), id);
        // ID with a stored icon id donates it to the preview.
        let mut preview2 = PreviewImage::default();
        let mut stored = 77;
        let donated = reg.icon_preview_ensure(Some((5, 2, &mut stored)), &mut preview2);
        assert_eq!(donated, 77);
        assert_eq!(preview2.icon_id, 77);
    }

    #[test]
    fn id_allocation_wraps_to_free_slot() {
        let mut reg = IconRegistry::new(i32::MAX);
        let a = reg.icon_imbuf_create(ImageBuffer::default());
        assert_eq!(a, i32::MAX);
        // Next allocation wraps; scan finds i32::MAX taken, then the
        // following candidate is out of range, so it fails with 0...
        // unless a slot in [first, MAX] is free. Free `a` first.
        assert!(reg.icon_delete(a));
        let b = reg.icon_imbuf_create(ImageBuffer::default());
        assert_eq!(b, i32::MAX);
    }
}
