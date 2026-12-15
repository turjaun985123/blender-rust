//! Rust port of the sculpt batch declarations.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_sculpt.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

/// Stand-in draw batch handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch {
    pub id: u64,
    pub has_elements: bool,
}

/// One PBVH node's batch plus its material bucket and debug slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SculptBatch {
    pub batch: Batch,
    pub material_slot: i32,
    pub debug_index: i32,
}

impl SculptBatch {
    /// Debug tint cycling through the nine-color palette by node order.
    pub fn debug_color(&self) -> [f32; 3] {
        const COLORS: [[f32; 3]; 9] = [
            [1.0, 0.2, 0.2],
            [0.2, 1.0, 0.2],
            [0.2, 0.2, 1.0],
            [1.0, 1.0, 0.2],
            [0.2, 1.0, 1.0],
            [1.0, 0.2, 1.0],
            [1.0, 0.7, 0.2],
            [0.2, 1.0, 0.7],
            [0.7, 0.2, 1.0],
        ];
        COLORS[(self.debug_index % 9) as usize]
    }
}

/// Feature flags selecting which extra attributes sculpt batches carry.
pub type SculptBatchFeature = u32;
pub const SCULPT_BATCH_DEFAULT: SculptBatchFeature = 0;
pub const SCULPT_BATCH_WIREFRAME: SculptBatchFeature = 1 << 0;
pub const SCULPT_BATCH_MASK: SculptBatchFeature = 1 << 1;
pub const SCULPT_BATCH_FACE_SET: SculptBatchFeature = 1 << 2;
pub const SCULPT_BATCH_VERTEX_COLOR: SculptBatchFeature = 1 << 3;
pub const SCULPT_BATCH_UV: SculptBatchFeature = 1 << 4;

pub fn has_feature(features: SculptBatchFeature, feature: SculptBatchFeature) -> bool {
    features & feature != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feature_bits_and_palette_cycle() {
        assert_eq!(SCULPT_BATCH_WIREFRAME, 1);
        assert_eq!(SCULPT_BATCH_UV, 16);
        assert!(has_feature(SCULPT_BATCH_MASK | SCULPT_BATCH_UV, SCULPT_BATCH_UV));
        let batch = SculptBatch {
            batch: Batch { id: 1, has_elements: true },
            material_slot: 0,
            debug_index: 9,
        };
        assert_eq!(batch.debug_color(), [1.0, 0.2, 0.2]);
    }
}
