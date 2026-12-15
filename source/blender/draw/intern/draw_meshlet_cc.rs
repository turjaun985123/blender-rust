//! Rust port of the draw batch constructors and procedural resolution.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_meshlet.cc";
pub const ORIGINAL_LINES: u32 = 52;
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
    None = 10,
}

/// Stand-in GPU batch handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuBatch {
    pub id: u64,
    pub discarded: bool,
}

impl GpuBatch {
    pub fn new(id: u64) -> Self {
        Self { id, discarded: false }
    }
}

// Well-known ids for the per-context procedural singletons. In upstream
// these come from the active GPU context; here they are stable records
// so resolution stays a pure function of the primitive kind.
pub const PROCEDURAL_POINTS_ID: u64 = 0x9001;
pub const PROCEDURAL_LINES_ID: u64 = 0x9002;
pub const PROCEDURAL_TRIANGLES_ID: u64 = 0x9003;
pub const PROCEDURAL_TRIANGLE_STRIPS_ID: u64 = 0x9004;

/// Resolve the procedural batch for a primitive. Only the four kinds
/// upstream supports resolve; anything else is unreachable there and
/// yields `None` here.
pub fn procedural_batch_get(primitive: GpuPrimType) -> Option<GpuBatch> {
    let id = match primitive {
        GpuPrimType::Points => PROCEDURAL_POINTS_ID,
        GpuPrimType::Lines => PROCEDURAL_LINES_ID,
        GpuPrimType::Tris => PROCEDURAL_TRIANGLES_ID,
        GpuPrimType::TriStrip => PROCEDURAL_TRIANGLE_STRIPS_ID,
        _ => return None,
    };
    Some(GpuBatch::new(id))
}

/// Draw-layer batch: stored GPU batch or procedural primitive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    gpu_batch: Option<GpuBatch>,
    owns_batch: bool,
    batch_prim: GpuPrimType,
}

impl Batch {
    pub fn owning(batch: GpuBatch) -> Self {
        Self { gpu_batch: Some(batch), owns_batch: true, batch_prim: GpuPrimType::None }
    }
    pub fn wrapping(batch: GpuBatch, owns_batch: bool) -> Self {
        Self { gpu_batch: Some(batch), owns_batch, batch_prim: GpuPrimType::None }
    }
    pub fn procedural(batch_prim: GpuPrimType) -> Self {
        debug_assert_ne!(batch_prim, GpuPrimType::None);
        Self { gpu_batch: None, owns_batch: false, batch_prim }
    }

    /// Resolve the underlying GPU batch: procedural batches follow the
    /// context singletons, regular ones return the wrapped batch.
    pub fn gpu_batch(&self) -> Option<GpuBatch> {
        if self.batch_prim != GpuPrimType::None {
            return procedural_batch_get(self.batch_prim);
        }
        self.gpu_batch
    }

    pub fn owns_batch(&self) -> bool {
        self.owns_batch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn procedural_resolution_table() {
        assert_eq!(procedural_batch_get(GpuPrimType::Points).unwrap().id, PROCEDURAL_POINTS_ID);
        assert_eq!(procedural_batch_get(GpuPrimType::Lines).unwrap().id, PROCEDURAL_LINES_ID);
        assert_eq!(procedural_batch_get(GpuPrimType::Tris).unwrap().id, PROCEDURAL_TRIANGLES_ID);
        assert_eq!(
            procedural_batch_get(GpuPrimType::TriStrip).unwrap().id,
            PROCEDURAL_TRIANGLE_STRIPS_ID
        );
        assert_eq!(procedural_batch_get(GpuPrimType::TriFan), None);
        assert_eq!(procedural_batch_get(GpuPrimType::None), None);
    }

    #[test]
    fn stored_batch_returned_verbatim() {
        let batch = Batch::wrapping(GpuBatch::new(7), false);
        assert_eq!(batch.gpu_batch(), Some(GpuBatch::new(7)));
        assert!(!batch.owns_batch());
        let proc = Batch::procedural(GpuPrimType::Lines);
        assert_eq!(proc.gpu_batch().unwrap().id, PROCEDURAL_LINES_ID);
    }
}
