//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_annotations_geom.h` (commit 7d892b4e).
//! Annotation (grease-pencil legacy) stroke geometry recalculation.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_annotations_geom.h";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written-partial: stroke reduced to points with computed segment lengths/bounds; full bGPDstroke triangulation data is DNA-side";

/// One annotation stroke point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BGpdStrokePoint { pub co: [f32; 3], pub pressure: f32, pub strength: f32 }

/// Annotation stroke with derived geometry.
#[derive(Clone, Debug, Default)]
pub struct BGpdStroke {
    pub points: Vec<BGpdStrokePoint>,
    /// Derived: length of each segment between consecutive points.
    pub segment_lengths: Vec<f32>,
    /// Derived: total stroke length.
    pub total_length: f32,
    /// Derived: axis-aligned bounds (min, max); `None` when empty.
    pub bounds: Option<([f32; 3], [f32; 3])>,
}

/// Annotation data-block (only identity matters for the update call).
#[derive(Clone, Debug, Default)]
pub struct BGpData { pub name: String }

/// Recalc all internal geometry data for the stroke.
pub fn bke_annotation_stroke_geometry_update(_gpd: &BGpData, gps: &mut BGpdStroke) {
    gps.segment_lengths.clear();
    gps.total_length = 0.0;
    for w in gps.points.windows(2) {
        let d = [w[1].co[0] - w[0].co[0], w[1].co[1] - w[0].co[1], w[1].co[2] - w[0].co[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        gps.segment_lengths.push(len);
        gps.total_length += len;
    }
    gps.bounds = gps.points.first().map(|first| {
        let (mut lo, mut hi) = (first.co, first.co);
        for p in &gps.points[1..] {
            for i in 0..3 { lo[i] = lo[i].min(p.co[i]); hi[i] = hi[i].max(p.co[i]); }
        }
        (lo, hi)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry_update() {
        let gpd = BGpData::default();
        let mut gps = BGpdStroke { points: vec![
            BGpdStrokePoint { co: [0.0, 0.0, 0.0], ..Default::default() },
            BGpdStrokePoint { co: [3.0, 4.0, 0.0], ..Default::default() },
        ], ..Default::default() };
        bke_annotation_stroke_geometry_update(&gpd, &mut gps);
        assert!((gps.total_length - 5.0).abs() < 1e-6);
        assert_eq!(gps.bounds, Some(([0.0, 0.0, 0.0], [3.0, 4.0, 0.0])));
    }
}
