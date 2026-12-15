//! Rust port of the C-facing view overlay drawing entry points.
//!
//! Upstream wraps each call in GPU debug groups / state changes and
//! forwards to the editor. Here each entry point appends a record of
//! what it would draw, preserving call order and the one piece of
//! state upstream restores (depth writes after 2D gizmos).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_view_c.cc";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BContext {
    pub id: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ARegion {
    pub win_x: i32,
    pub win_y: i32,
    pub gizmo_map_id: u64,
}

/// Gizmo draw steps. Depth-culled ("in scene") gizmos are not yet
/// supported upstream, so the 3D step is used for all 3D gizmos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GizmoDrawStep {
    Draw3d,
    Draw2d,
}

/// Recorded overlay operations, in submission order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OverlayOp {
    DebugGroupBegin(&'static str),
    DebugGroupEnd,
    RegionInfo { context_id: u64 },
    GizmoMapDraw { context_id: u64, gizmo_map_id: u64, step: GizmoDrawStep },
    DepthMask(bool),
}

/// Sink collecting overlay operations instead of issuing GPU calls.
#[derive(Clone, Debug, Default)]
pub struct OverlayRecorder {
    pub ops: Vec<OverlayOp>,
    pub depth_mask: bool,
}

impl OverlayRecorder {
    pub fn new() -> Self {
        Self { ops: Vec::new(), depth_mask: true }
    }
}

/// Draw region info text, bracketed by a debug group.
pub fn drw_draw_region_info(recorder: &mut OverlayRecorder, context: &BContext, _region: &ARegion) {
    recorder.ops.push(OverlayOp::DebugGroupBegin("RegionInfo"));
    recorder.ops.push(OverlayOp::RegionInfo { context_id: context.id });
    recorder.ops.push(OverlayOp::DebugGroupEnd);
}

/// Draw 3D gizmos. They must run after the view matrix is set up.
pub fn drw_draw_gizmo_3d(recorder: &mut OverlayRecorder, context: &BContext, region: &ARegion) {
    recorder.ops.push(OverlayOp::GizmoMapDraw {
        context_id: context.id,
        gizmo_map_id: region.gizmo_map_id,
        step: GizmoDrawStep::Draw3d,
    });
}

/// Draw 2D gizmos, then re-enable depth writes.
pub fn drw_draw_gizmo_2d(recorder: &mut OverlayRecorder, context: &BContext, region: &ARegion) {
    recorder.ops.push(OverlayOp::GizmoMapDraw {
        context_id: context.id,
        gizmo_map_id: region.gizmo_map_id,
        step: GizmoDrawStep::Draw2d,
    });
    recorder.depth_mask = true;
    recorder.ops.push(OverlayOp::DepthMask(true));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_info_is_bracketed() {
        let mut recorder = OverlayRecorder::new();
        drw_draw_region_info(&mut recorder, &BContext { id: 1 }, &ARegion::default());
        assert_eq!(
            recorder.ops,
            vec![
                OverlayOp::DebugGroupBegin("RegionInfo"),
                OverlayOp::RegionInfo { context_id: 1 },
                OverlayOp::DebugGroupEnd,
            ]
        );
    }

    #[test]
    fn gizmo_steps_and_depth_restore() {
        let mut recorder = OverlayRecorder::new();
        recorder.depth_mask = false;
        let region = ARegion { gizmo_map_id: 9, ..Default::default() };
        drw_draw_gizmo_3d(&mut recorder, &BContext { id: 2 }, &region);
        drw_draw_gizmo_2d(&mut recorder, &BContext { id: 2 }, &region);
        assert!(recorder.depth_mask);
        assert_eq!(
            recorder.ops[0],
            OverlayOp::GizmoMapDraw { context_id: 2, gizmo_map_id: 9, step: GizmoDrawStep::Draw3d }
        );
        assert_eq!(recorder.ops[2], OverlayOp::DepthMask(true));
    }
}
