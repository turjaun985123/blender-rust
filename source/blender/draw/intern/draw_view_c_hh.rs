//! Rust port of the C-facing view drawing declarations.
//!
//! These entry points draw editor overlays (region info, gizmos) on
//! top of the 3D view; the records here carry what they need.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_view_c.hh";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written";

/// Stand-in for the Blender context handle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BContext {
    pub id: u64,
}

/// Gizmo draw steps, in upstream `WM_GIZMOMAP_DRAWSTEP_*` order of use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GizmoDrawStep {
    #[default]
    Draw3d,
    Draw2d,
}

/// Stand-in editor region with its gizmo map identity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ARegion {
    pub win_x: i32,
    pub win_y: i32,
    pub gizmo_map_id: u64,
}

/// One recorded overlay draw, so callers can inspect what happened
/// without a GPU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayDraw {
    RegionInfo { context_id: u64, gizmo_map_id: u64 },
    Gizmo { context_id: u64, gizmo_map_id: u64, step: GizmoDrawStep },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_carry_identity() {
        let region = ARegion { win_x: 800, win_y: 600, gizmo_map_id: 3 };
        let draw = OverlayDraw::Gizmo {
            context_id: 1,
            gizmo_map_id: region.gizmo_map_id,
            step: GizmoDrawStep::Draw2d,
        };
        assert_ne!(draw, OverlayDraw::RegionInfo { context_id: 1, gizmo_map_id: 3 });
    }
}
