//! Image paint undo: 64x64 tiles shared between undo states, paint-tile
//! cache used while stroking, and undo steps that store only changed
//! tiles (full copy only for the first state of an image).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_image/image_undo.cc";
pub const ORIGINAL_LINES: u32 = 1220;
pub const STATUS: &str =
    "written-partial: ImBuf/Image identity, changeset ids and global undo-stack registration are stand-in types; byte/float pixels stored as f32 RGBA";

use std::collections::HashMap;
use std::rc::Rc;

pub const TILE_BITS: u32 = 6;
pub const TILE_SIZE: i32 = 1 << TILE_BITS; // 64

pub fn tile_number(size: i32) -> u32 {
    ((size + TILE_SIZE - 1) >> TILE_BITS).max(0) as u32
}

/// Tile position and clipped size within an image.
pub fn calc_tile_rect(image_dims: (i32, i32), x_tile: i32, y_tile: i32) -> ((i32, i32), (i32, i32)) {
    let pos = (x_tile * TILE_SIZE, y_tile * TILE_SIZE);
    let size = (
        image_dims.0.min(pos.0 + TILE_SIZE) - pos.0,
        image_dims.1.min(pos.1 + TILE_SIZE) - pos.1,
    );
    (pos, size)
}
/// Tile region as (xmin, xmax, ymin, ymax).
pub fn calc_tile_region(image_dims: (i32, i32), x_tile: i32, y_tile: i32) -> [i32; 4] {
    let (pos, size) = calc_tile_rect(image_dims, x_tile, y_tile);
    [pos.0, pos.0 + size.0, pos.1, pos.1 + size.1]
}
pub fn index_from_xy(tile_x: u32, tile_y: u32, tiles_dims: [u32; 2]) -> usize {
    debug_assert!(tile_x < tiles_dims[0] && tile_y < tiles_dims[1]);
    (tile_y * tiles_dims[0] + tile_x) as usize
}

/// Stand-in image buffer: RGBA f32 pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: usize,
    pub pixels: Vec<f32>,
    pub filepath: String,
    pub fileframe: i32,
    pub changeset_id: i64,
    pub use_float: bool,
}
impl ImBuf {
    pub fn new(x: i32, y: i32) -> Self {
        Self {
            x,
            y,
            channels: 4,
            pixels: vec![0.0; (x.max(0) * y.max(0)) as usize * 4],
            filepath: String::new(),
            fileframe: 0,
            changeset_id: -1,
            use_float: true,
        }
    }
    fn offset(&self, px: i32, py: i32) -> usize {
        (py as usize * self.x as usize + px as usize) * self.channels
    }
    pub fn pixel(&self, px: i32, py: i32) -> [f32; 4] {
        let o = self.offset(px, py);
        [self.pixels[o], self.pixels[o + 1], self.pixels[o + 2], self.pixels[o + 3]]
    }
    pub fn set_pixel(&mut self, px: i32, py: i32, v: [f32; 4]) {
        let o = self.offset(px, py);
        self.pixels[o..o + 4].copy_from_slice(&v);
    }
}

fn copy_rect(
    dst: &mut [f32],
    dst_dims: (i32, i32),
    src: &[f32],
    src_dims: (i32, i32),
    channels: usize,
    src_pos: (i32, i32),
    dst_pos: (i32, i32),
    size: (i32, i32),
) {
    for row in 0..size.1 {
        let s = ((src_pos.1 + row) as usize * src_dims.0 as usize + src_pos.0 as usize) * channels;
        let d = ((dst_pos.1 + row) as usize * dst_dims.0 as usize + dst_pos.0 as usize) * channels;
        let len = size.0 as usize * channels;
        dst[d..d + len].copy_from_slice(&src[s..s + len]);
    }
    let _ = dst_dims.1;
    let _ = src_dims.1;
}

/// Paint tile: pre-stroke copy of one tile plus its paint mask.
#[derive(Debug, Clone)]
pub struct PaintTile {
    pub image_name: String,
    pub iuser_tile: i32,
    pub tile_ibuf: Option<ImBuf>,
    pub mask: Option<Vec<u16>>,
    pub valid: bool,
    pub use_float: bool,
    pub x_tile: i32,
    pub y_tile: i32,
    pub changeset_id: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PaintTileKey {
    pub x_tile: i32,
    pub y_tile: i32,
    pub image_name: String,
    pub ibuf_id: u64,
    pub iuser_tile: i32,
}

#[derive(Debug, Default)]
pub struct PaintTileMap {
    pub map: HashMap<PaintTileKey, PaintTile>,
}
impl PaintTileMap {
    pub fn invalidate_all(&mut self) {
        for tile in self.map.values_mut() {
            tile.valid = false;
        }
    }
    /// Find (optionally validating against the changeset) a paint tile.
    pub fn find(
        &self,
        key: &PaintTileKey,
        validate: bool,
        current_changeset: i64,
    ) -> Option<&PaintTile> {
        let tile = self.map.get(key)?;
        if validate && (!tile.valid || tile.changeset_id != current_changeset) {
            return None;
        }
        Some(tile)
    }
    /// Push the current tile state before painting modifies it.
    pub fn push(&mut self, key: PaintTileKey, ibuf: &ImBuf) {
        let mut tile_buf = ImBuf::new(TILE_SIZE, TILE_SIZE);
        let (pos, size) = calc_tile_rect((ibuf.x, ibuf.y), key.x_tile, key.y_tile);
        copy_rect(
            &mut tile_buf.pixels,
            (TILE_SIZE, TILE_SIZE),
            &ibuf.pixels,
            (ibuf.x, ibuf.y),
            ibuf.channels,
            pos,
            (0, 0),
            size,
        );
        self.map.insert(
            key.clone(),
            PaintTile {
                image_name: key.image_name.clone(),
                iuser_tile: key.iuser_tile,
                tile_ibuf: Some(tile_buf),
                mask: Some(vec![0; (TILE_SIZE * TILE_SIZE) as usize]),
                valid: true,
                use_float: ibuf.use_float,
                x_tile: key.x_tile,
                y_tile: key.y_tile,
                changeset_id: ibuf.changeset_id,
            },
        );
    }
    /// Restore runtime map entries from stored tiles (after undo/redo).
    pub fn restore_runtime(&mut self, image_name: &str) {
        for tile in self.map.values_mut() {
            if tile.image_name == image_name {
                tile.valid = false;
            }
        }
    }
}

/// One shared undo tile (reference counted by `Rc`).
#[derive(Debug, Clone, PartialEq)]
pub struct UndoImageTile {
    pub pixels: Vec<f32>, // TILE_SIZE x TILE_SIZE RGBA
    pub use_float: bool,
}
impl UndoImageTile {
    pub fn alloc(use_float: bool) -> Self {
        Self { pixels: vec![0.0; (TILE_SIZE * TILE_SIZE) as usize * 4], use_float }
    }
    pub fn init_from_imbuf(&mut self, x_tile: i32, y_tile: i32, ibuf: &ImBuf) {
        let (pos, size) = calc_tile_rect((ibuf.x, ibuf.y), x_tile, y_tile);
        copy_rect(
            &mut self.pixels,
            (TILE_SIZE, TILE_SIZE),
            &ibuf.pixels,
            (ibuf.x, ibuf.y),
            ibuf.channels,
            pos,
            (0, 0),
            size,
        );
    }
    pub fn restore(&self, x_tile: i32, y_tile: i32, ibuf: &mut ImBuf) {
        let (pos, size) = calc_tile_rect((ibuf.x, ibuf.y), x_tile, y_tile);
        // Borrow split: copy through a temporary of the clipped region.
        let src = self.pixels.clone();
        copy_rect(
            &mut ibuf.pixels,
            (ibuf.x, ibuf.y),
            &src,
            (TILE_SIZE, TILE_SIZE),
            ibuf.channels,
            (0, 0),
            pos,
            size,
        );
    }
}

/// One stored state of an image buffer.
#[derive(Debug, Clone)]
pub struct UndoImageBuf {
    pub filepath: String,
    pub fileframe: i32,
    pub changeset_id: i64,
    pub tiles: Vec<Option<Rc<UndoImageTile>>>,
    pub tiles_dims: [u32; 2],
    pub image_dims: [u32; 2],
    pub source: i16,
    pub use_float: bool,
}
impl UndoImageBuf {
    pub fn no_tiles(source: i16, ibuf: &ImBuf) -> Self {
        let tiles_dims = [tile_number(ibuf.x), tile_number(ibuf.y)];
        Self {
            filepath: ibuf.filepath.clone(),
            fileframe: ibuf.fileframe,
            changeset_id: ibuf.changeset_id,
            tiles: vec![None; (tiles_dims[0] * tiles_dims[1]) as usize],
            tiles_dims,
            image_dims: [ibuf.x as u32, ibuf.y as u32],
            source,
            use_float: ibuf.use_float,
        }
    }
    pub fn fill_all_tiles(&mut self, ibuf: &ImBuf) {
        for ty in 0..self.tiles_dims[1] {
            for tx in 0..self.tiles_dims[0] {
                let mut tile = UndoImageTile::alloc(ibuf.use_float);
                tile.init_from_imbuf(tx as i32, ty as i32, ibuf);
                let idx = index_from_xy(tx, ty, self.tiles_dims);
                self.tiles[idx] = Some(Rc::new(tile));
            }
        }
    }
    pub fn from_image_all_tiles(source: i16, ibuf: &ImBuf) -> Self {
        let mut ubuf = Self::no_tiles(source, ibuf);
        ubuf.fill_all_tiles(ibuf);
        ubuf
    }
    /// Number of tiles actually stored (shared tiles count per buffer).
    pub fn stored_tiles(&self) -> usize {
        self.tiles.iter().filter(|t| t.is_some()).count()
    }
}

/// All stored states for one image (by name), oldest first.
#[derive(Debug, Clone, Default)]
pub struct UndoImageHandle {
    pub image_name: String,
    pub bufs: Vec<UndoImageBuf>,
}
impl UndoImageHandle {
    pub fn lookup_ubuf(&self, changeset_id: i64) -> Option<&UndoImageBuf> {
        self.bufs.iter().find(|b| b.changeset_id == changeset_id)
    }
    pub fn add_ubuf(&mut self, ubuf: UndoImageBuf) {
        self.bufs.push(ubuf);
    }
    /// Ensure a stored state exists for this changeset, creating a full
    /// copy when the image is first seen.
    pub fn ensure_ubuf(&mut self, source: i16, ibuf: &ImBuf) -> &UndoImageBuf {
        if self.lookup_ubuf(ibuf.changeset_id).is_none() {
            self.bufs.push(UndoImageBuf::from_image_all_tiles(source, ibuf));
        }
        self.bufs.last().unwrap()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreMode {
    /// Only tiles that differ from the post state.
    Changed,
    /// All tiles.
    All,
    /// Changed tiles, but a full-update changeset forces everything.
    FullUpdateChanged,
}

/// Restore a stored buffer into `ibuf`; returns tiles restored.
/// `post` is the state after the step, used to skip shared tiles.
pub fn restore_ubuf(
    ubuf: &UndoImageBuf,
    post: Option<&UndoImageBuf>,
    ibuf: &mut ImBuf,
    mode: RestoreMode,
) -> usize {
    let reallocated = ibuf.x as u32 != ubuf.image_dims[0] || ibuf.y as u32 != ubuf.image_dims[1];
    if reallocated {
        *ibuf = ImBuf::new(ubuf.image_dims[0] as i32, ubuf.image_dims[1] as i32);
    }
    let full_changed = mode == RestoreMode::FullUpdateChanged
        && post.map(|p| p.changeset_id != ubuf.changeset_id).unwrap_or(true);
    let restore_all = reallocated || mode == RestoreMode::All || full_changed;
    let mut restored = 0;
    for ty in 0..ubuf.tiles_dims[1] {
        for tx in 0..ubuf.tiles_dims[0] {
            let idx = index_from_xy(tx, ty, ubuf.tiles_dims);
            let Some(tile) = &ubuf.tiles[idx] else { continue };
            if !restore_all {
                if let Some(post) = post {
                    if let Some(post_tile) = post.tiles.get(idx).and_then(|t| t.as_ref()) {
                        if Rc::ptr_eq(tile, post_tile) {
                            continue; // shared tile: unchanged
                        }
                    }
                }
            }
            tile.restore(tx as i32, ty as i32, ibuf);
            restored += 1;
        }
    }
    ibuf.filepath = ubuf.filepath.clone();
    ibuf.fileframe = ubuf.fileframe;
    ibuf.changeset_id = ubuf.changeset_id;
    restored
}

/// One undo step: handles with their pre/post buffer indices.
#[derive(Debug, Clone, Default)]
pub struct ImageUndoStep {
    pub name: String,
    pub handles: Vec<UndoImageHandle>,
}
impl ImageUndoStep {
    pub fn lookup_by_name(&mut self, image_name: &str) -> &mut UndoImageHandle {
        if let Some(pos) = self.handles.iter().position(|h| h.image_name == image_name) {
            &mut self.handles[pos]
        } else {
            self.handles.push(UndoImageHandle {
                image_name: image_name.to_string(),
                bufs: Vec::new(),
            });
            self.handles.last_mut().unwrap()
        }
    }
    /// Encode: snapshot the current state of an image into this step.
    /// Tiles identical to the previous stored state are shared.
    pub fn encode_image(&mut self, image_name: &str, source: i16, ibuf: &ImBuf) {
        let handle = self.lookup_by_name(image_name);
        let mut ubuf = UndoImageBuf::no_tiles(source, ibuf);
        let prev = handle.bufs.last().cloned();
        for ty in 0..ubuf.tiles_dims[1] {
            for tx in 0..ubuf.tiles_dims[0] {
                let idx = index_from_xy(tx, ty, ubuf.tiles_dims);
                let mut tile = UndoImageTile::alloc(ibuf.use_float);
                tile.init_from_imbuf(tx as i32, ty as i32, ibuf);
                let shared = prev.as_ref().and_then(|p| {
                    p.tiles.get(idx).and_then(|t| t.as_ref()).filter(|old| ***old == tile)
                });
                ubuf.tiles[idx] = Some(match shared {
                    Some(old) => Rc::clone(old),
                    None => Rc::new(tile),
                });
            }
        }
        handle.add_ubuf(ubuf);
    }
    /// Decode undo: restore the first stored state of each handle.
    pub fn decode_undo(&self, images: &mut HashMap<String, ImBuf>) -> usize {
        self.decode(images, true)
    }
    /// Decode redo: restore the last stored state of each handle.
    pub fn decode_redo(&self, images: &mut HashMap<String, ImBuf>) -> usize {
        self.decode(images, false)
    }
    fn decode(&self, images: &mut HashMap<String, ImBuf>, undo: bool) -> usize {
        let mut total = 0;
        for handle in &self.handles {
            let (Some(target), Some(post)) = (
                if undo { handle.bufs.first() } else { handle.bufs.last() },
                if undo { handle.bufs.last() } else { handle.bufs.first() },
            ) else {
                continue;
            };
            if let Some(ibuf) = images.get_mut(&handle.image_name) {
                total += restore_ubuf(target, Some(post), ibuf, RestoreMode::Changed);
            }
        }
        total
    }
    /// IDs referenced by the step.
    pub fn foreach_id(&self) -> Vec<String> {
        self.handles.iter().map(|h| h.image_name.clone()).collect()
    }
}

/// Undo system type registration summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UndoTypeDef {
    pub name: &'static str,
    pub poll: &'static str,
    pub step_encode: &'static str,
    pub step_decode: &'static str,
    pub step_free: &'static str,
    pub foreach_id: &'static str,
}
pub fn undosys_type() -> UndoTypeDef {
    UndoTypeDef {
        name: "Image",
        poll: "image_undosys_poll",
        step_encode: "image_undosys_step_encode",
        step_decode: "image_undosys_step_decode",
        step_free: "image_undosys_step_free",
        foreach_id: "image_undosys_foreach_ID_ref",
    }
}

/// Push session: begin captures pre-state, end captures post-state.
#[derive(Debug, Default)]
pub struct UndoPushSession {
    pub current: Option<ImageUndoStep>,
}
impl UndoPushSession {
    pub fn push_begin(&mut self, name: &str) {
        self.current = Some(ImageUndoStep { name: name.to_string(), handles: Vec::new() });
    }
    pub fn push_begin_with_image(
        &mut self,
        name: &str,
        image_name: &str,
        source: i16,
        ibuf: &ImBuf,
    ) {
        self.push_begin(name);
        self.push(image_name, source, ibuf);
    }
    /// Begin capturing every UDIM tile buffer of an image.
    pub fn push_begin_with_image_all_udims(
        &mut self,
        name: &str,
        tiles: &[(&str, i16, &ImBuf)],
    ) {
        self.push_begin(name);
        for (image_name, source, ibuf) in tiles {
            self.push(image_name, *source, ibuf);
        }
    }
    pub fn push(&mut self, image_name: &str, source: i16, ibuf: &ImBuf) {
        if let Some(step) = &mut self.current {
            step.encode_image(image_name, source, ibuf);
        }
    }
    /// End: snapshot post-state for every captured image, return the step.
    pub fn push_end(
        &mut self,
        images: &HashMap<String, (i16, ImBuf)>,
    ) -> Option<ImageUndoStep> {
        let mut step = self.current.take()?;
        let names = step.foreach_id();
        for name in names {
            if let Some((source, ibuf)) = images.get(&name) {
                step.encode_image(&name, *source, ibuf);
            }
        }
        Some(step)
    }
}

/// Restore entry point used by the global undo system.
pub fn undo_restore(step: &ImageUndoStep, images: &mut HashMap<String, ImBuf>) -> usize {
    step.decode_undo(images)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_geometry() {
        assert_eq!(TILE_SIZE, 64);
        assert_eq!(tile_number(64), 1);
        assert_eq!(tile_number(65), 2);
        assert_eq!(calc_tile_rect((100, 50), 1, 0), ((64, 0), (36, 50)));
        assert_eq!(calc_tile_region((100, 50), 1, 0), [64, 100, 0, 50]);
        assert_eq!(index_from_xy(1, 2, [4, 3]), 9);
    }

    #[test]
    fn undo_redo_roundtrip_shares_tiles() {
        let mut ibuf = ImBuf::new(128, 64);
        ibuf.set_pixel(0, 0, [1.0, 0.0, 0.0, 1.0]);
        let mut session = UndoPushSession::default();
        session.push_begin_with_image("Paint", "im", 1, &ibuf);
        ibuf.set_pixel(0, 0, [0.0, 1.0, 0.0, 1.0]); // tile 0 changes
        let mut images = HashMap::new();
        images.insert("im".to_string(), (1i16, ibuf.clone()));
        let step = session.push_end(&images).unwrap();
        // Unchanged tile 1 is shared between pre and post states.
        let handle = &step.handles[0];
        assert!(Rc::ptr_eq(
            handle.bufs[0].tiles[1].as_ref().unwrap(),
            handle.bufs[1].tiles[1].as_ref().unwrap()
        ));
        let mut live = HashMap::from([("im".to_string(), ibuf)]);
        let restored = step.decode_undo(&mut live);
        assert_eq!(restored, 1);
        assert_eq!(live["im"].pixel(0, 0), [1.0, 0.0, 0.0, 1.0]);
        step.decode_redo(&mut live);
        assert_eq!(live["im"].pixel(0, 0), [0.0, 1.0, 0.0, 1.0]);
    }

    #[test]
    fn paint_tile_map() {
        let mut ibuf = ImBuf::new(64, 64);
        ibuf.changeset_id = 7;
        ibuf.set_pixel(3, 3, [0.5, 0.5, 0.5, 1.0]);
        let key = PaintTileKey {
            x_tile: 0,
            y_tile: 0,
            image_name: "im".into(),
            ibuf_id: 1,
            iuser_tile: 1001,
        };
        let mut map = PaintTileMap::default();
        map.push(key.clone(), &ibuf);
        assert!(map.find(&key, true, 7).is_some());
        assert!(map.find(&key, true, 8).is_none());
        map.invalidate_all();
        assert!(map.find(&key, true, 7).is_none());
        assert_eq!(undosys_type().name, "Image");
    }
}
