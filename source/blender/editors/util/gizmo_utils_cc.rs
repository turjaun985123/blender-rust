//! Rust equivalent of upstream `source/blender/editors/util/gizmo_utils.cc`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/util/gizmo_utils.cc";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct GizmoGroupType {
    pub idname: String,
    pub users: usize,
    pub unlink_delayed: bool,
    pub unlink_delayed_from_space: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Context {
    /// idname of the last operator in the window manager, if any.
    pub last_operator_idname: Option<String>,
    /// gizmo-group idname of the active tool, if any.
    pub active_tool_gizmo_group: Option<String>,
    pub has_area: bool,
}

/// Keep the gizmo group only while the last operator matches `idname`;
/// otherwise schedule the group type for delayed unlinking.
pub fn ed_gizmo_poll_or_unlink_delayed_from_operator(
    ctx: &Context, gzgt: &mut GizmoGroupType, idname: &str) -> bool {
    match &ctx.last_operator_idname {
        Some(op) if op == idname => true,
        _ => { gzgt.unlink_delayed = true; false }
    }
}
/// Keep the group only while the active tool names it; otherwise unlink it
/// from the space, and unlink the type itself when it has no users left.
pub fn ed_gizmo_poll_or_unlink_delayed_from_tool_ex(
    ctx: &Context, gzgt: &mut GizmoGroupType, gzgt_idname: &str) -> bool {
    match &ctx.active_tool_gizmo_group {
        Some(g) if g == gzgt_idname => true,
        _ => {
            if ctx.has_area { gzgt.unlink_delayed_from_space = true; }
            if gzgt.users == 0 { gzgt.unlink_delayed = true; }
            false
        }
    }
}
pub fn ed_gizmo_poll_or_unlink_delayed_from_tool(ctx: &Context, gzgt: &mut GizmoGroupType) -> bool {
    let idname = gzgt.idname.clone();
    ed_gizmo_poll_or_unlink_delayed_from_tool_ex(ctx, gzgt, &idname)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn gz(users: usize) -> GizmoGroupType {
        GizmoGroupType { idname: "VIEW3D_GGT_x".into(), users, ..Default::default() }
    }
    #[test] fn operator_match() {
        let ctx = Context { last_operator_idname: Some("MESH_OT_x".into()), ..Default::default() };
        let mut g = gz(1);
        assert!(ed_gizmo_poll_or_unlink_delayed_from_operator(&ctx, &mut g, "MESH_OT_x"));
        assert!(!g.unlink_delayed);
        assert!(!ed_gizmo_poll_or_unlink_delayed_from_operator(&ctx, &mut g, "MESH_OT_y"));
        assert!(g.unlink_delayed);
        let empty = Context::default();
        assert!(!ed_gizmo_poll_or_unlink_delayed_from_operator(&empty, &mut g, "MESH_OT_x"));
    }
    #[test] fn tool_match_and_unlink() {
        let ctx = Context { active_tool_gizmo_group: Some("VIEW3D_GGT_x".into()),
                            has_area: true, ..Default::default() };
        let mut g = gz(0);
        assert!(ed_gizmo_poll_or_unlink_delayed_from_tool(&ctx, &mut g));
        let other = Context { has_area: true, ..Default::default() };
        assert!(!ed_gizmo_poll_or_unlink_delayed_from_tool(&other, &mut g));
        assert!(g.unlink_delayed_from_space && g.unlink_delayed);
        let mut used = gz(2);
        assert!(!ed_gizmo_poll_or_unlink_delayed_from_tool(&other, &mut used));
        assert!(used.unlink_delayed_from_space && !used.unlink_delayed);
    }
}
