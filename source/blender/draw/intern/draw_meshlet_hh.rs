//! Rust port of the draw-layer batch wrapper declaration.
//!
//! A draw batch either wraps a GPU batch (owned or borrowed) or names a
//! procedural primitive whose GPU batch is resolved from the active
//! context on each access.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_meshlet.hh";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written";

/// Primitive kinds, in upstream `GPUPrimType` order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum GpuPrimType {
    #[default]
    Points = 0,
    Lines = 1,
    Tris = 2,
    LineStrip = 3,
    LineLoop = 4,
    TriStrip = 5,
    TriFan = 6,
    LinesAdj = 7,
    TrisAdj = 8,
    LineStripAdj = 9,
    /// Sentinel for "not procedural".
    None = 10,
}

/// Stand-in for a GPU batch handle. `id` distinguishes instances and
/// `discarded`/`cleared` record the upstream discard/clear calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuBatch {
    pub id: u64,
    pub discarded: bool,
    pub cleared: bool,
    pub has_elements: bool,
}

impl GpuBatch {
    pub fn new(id: u64) -> Self {
        Self { id, discarded: false, cleared: false, has_elements: true }
    }
}

/// The draw-layer batch. Exactly one of `gpu_batch` / `batch_prim`
/// describes the geometry, mirroring the upstream invariant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    gpu_batch: Option<GpuBatch>,
    owns_batch: bool,
    batch_prim: GpuPrimType,
}

impl Batch {
    /// Wrap `batch`, taking ownership.
    pub fn owning(batch: GpuBatch) -> Self {
        Self { gpu_batch: Some(batch), owns_batch: true, batch_prim: GpuPrimType::None }
    }

    /// Wrap `batch`, taking ownership only when asked.
    pub fn wrapping(batch: GpuBatch, owns_batch: bool) -> Self {
        Self { gpu_batch: Some(batch), owns_batch, batch_prim: GpuPrimType::None }
    }

    /// Procedural batch; `prim` must not be the `None` sentinel.
    pub fn procedural(prim: GpuPrimType) -> Self {
        debug_assert_ne!(prim, GpuPrimType::None);
        Self { gpu_batch: None, owns_batch: false, batch_prim: prim }
    }

    pub fn is_procedural(&self) -> bool {
        self.batch_prim != GpuPrimType::None
    }
    pub fn owns_batch(&self) -> bool {
        self.owns_batch
    }
    pub fn prim_type(&self) -> GpuPrimType {
        self.batch_prim
    }
    /// The stored batch, without procedural resolution.
    pub fn stored_batch(&self) -> Option<GpuBatch> {
        self.gpu_batch
    }

    /// Discard the wrapped batch when owned, then drop the reference.
    /// Returns the discarded batch, if any, so callers can observe it.
    pub fn discard(&mut self) -> Option<GpuBatch> {
        let batch = self.gpu_batch.take();
        match batch {
            Some(mut b) if self.owns_batch => {
                b.discarded = true;
                Some(b)
            }
            _ => None,
        }
    }

    /// Clear (but keep) an owned batch. Upstream asserts ownership here.
    pub fn clear(batch: Option<&mut Batch>) {
        if let Some(batch) = batch {
            debug_assert!(batch.owns_batch);
            if let Some(gpu) = &mut batch.gpu_batch {
                gpu.cleared = true;
                gpu.has_elements = false;
            }
        }
    }
}

pub type BatchPtr = Box<Batch>;

pub fn make_batch(batch: GpuBatch) -> BatchPtr {
    Box::new(Batch::owning(batch))
}

pub fn make_batch_borrowed(batch: GpuBatch) -> BatchPtr {
    Box::new(Batch::wrapping(batch, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ownership_controls_discard() {
        let mut owned = Batch::owning(GpuBatch::new(1));
        assert!(owned.discard().unwrap().discarded);
        let mut borrowed = make_batch_borrowed(GpuBatch::new(2));
        assert!(borrowed.discard().is_none());
    }

    #[test]
    fn procedural_has_no_stored_batch() {
        let batch = Batch::procedural(GpuPrimType::Tris);
        assert!(batch.is_procedural());
        assert_eq!(batch.stored_batch(), None);
        assert_eq!(GpuPrimType::None as i8, 10);
    }

    #[test]
    fn clear_keeps_batch_but_empties_it() {
        let mut batch = make_batch(GpuBatch::new(3));
        Batch::clear(Some(&mut batch));
        let gpu = batch.stored_batch().unwrap();
        assert!(gpu.cleared && !gpu.has_elements);
        Batch::clear(None);
    }
}
