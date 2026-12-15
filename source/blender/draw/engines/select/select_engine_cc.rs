//! Rust equivalent of upstream `source/blender/draw/engines/select/select_engine.cc` (write-only conversion, commit 7d892b4e).
//! Edit-mode select engine: depth/face/edge/vert id passes into UINT32 framebuffer.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/select/select_engine.cc";
pub const ORIGINAL_LINES: u32 = 587;
pub const STATUS: &str = "written-partial";
pub const OMISSIONS: &str = "GPU framebuffer/texture/pass submission as plans; mesh batch extraction (BMesh/editmesh geometry) not mirrored";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassKind { DepthOnly, SelectFace, SelectEdge, SelectVert }
#[derive(Clone, Debug, PartialEq)]
pub struct SubPass { pub name: &'static str, pub shader: &'static str,
                     pub first_vertex_convention: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct PassPlan { pub kind: PassKind, pub name: &'static str, pub subs: Vec<SubPass> }
pub const SHADER_SELECT_ID_FLAT: &str = "select_id_flat";
pub const SHADER_SELECT_ID_UNIFORM: &str = "select_id_uniform";
#[derive(Clone, Copy, Debug, Default)]
pub struct SyncSettings {
    pub use_clipping: bool,
    pub cull_back: bool,
    pub retopology_occlusion: bool,
}
/// Pass/sub-pass table built in begin_sync (clipped shader variants chosen
/// by clipping state at shader creation in init).
pub fn pass_table() -> Vec<PassPlan> {
    vec![
        PassPlan { kind: PassKind::DepthOnly, name: "depth_only_ps", subs: vec![
            SubPass { name: "depth_only", shader: SHADER_SELECT_ID_UNIFORM, first_vertex_convention: false },
            SubPass { name: "depth_occlude", shader: SHADER_SELECT_ID_UNIFORM, first_vertex_convention: false } ] },
        PassPlan { kind: PassKind::SelectFace, name: "select_id_face_ps", subs: vec![
            SubPass { name: "select_face_flat", shader: SHADER_SELECT_ID_FLAT, first_vertex_convention: false },
            SubPass { name: "select_face_uniform", shader: SHADER_SELECT_ID_UNIFORM, first_vertex_convention: false } ] },
        PassPlan { kind: PassKind::SelectEdge, name: "select_id_edge_ps", subs: vec![
            SubPass { name: "select_edge", shader: SHADER_SELECT_ID_FLAT, first_vertex_convention: true } ] },
        PassPlan { kind: PassKind::SelectVert, name: "select_id_vert_ps", subs: vec![
            SubPass { name: "select_vert", shader: SHADER_SELECT_ID_FLAT, first_vertex_convention: false } ] },
    ]
}
/// Framebuffer: UINT32 color texture matching depth size, depth attached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramebufferPlan { pub width: u32, pub height: u32, pub recreate_texture: bool }
pub fn framebuffer_plan(depth_size: [u32;2], existing: Option<[u32;2]>) -> FramebufferPlan {
    FramebufferPlan { width: depth_size[0], height: depth_size[1],
                      recreate_texture: existing != Some(depth_size) }
}
/// Face-dot drawing depends on select mode and draw type (wire/facedot).
pub fn check_ob_drawface_dot(select_mode_faces: bool, draw_type_wire: bool) -> bool {
    select_mode_faces && !draw_type_wire
}
/// Element id offsets: verts, then edges, then faces (flat ids).
pub fn element_offsets(verts: u32, edges: u32) -> (u32, u32, u32) {
    (0, verts, verts + edges)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn engine() {
        let t = pass_table();
        assert_eq!(t.len(), 4);
        assert!(t[2].subs[0].first_vertex_convention);
        assert_eq!(framebuffer_plan([800,600], Some([800,600])).recreate_texture, false);
        assert_eq!(framebuffer_plan([800,600], None).recreate_texture, true);
        assert_eq!(element_offsets(8,12), (0,8,20));
        assert!(check_ob_drawface_dot(true,false));
    }
}
