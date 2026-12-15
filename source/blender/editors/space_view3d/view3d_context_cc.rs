//! Rust equivalent of Blender's 3D-view context callback and queries.
//! `bContext`, view-layer sync and RNA pointers become stand-in types so
//! the decision logic (visibility/mode gating, region fallback,
//! rotation-lock rejection) is complete and testable standalone.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_context.cc";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written";

pub const SPACE_VIEW3D: i32 = 1;
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT: i32 = 1 << 1;
pub const OB_MODE_OBJECT: i32 = 0;
pub const RV3D_LOCK_ROTATION: u8 = 1 << 0;
pub const VIEW3D_CONTEXT_DIR: [&str; 2] = ["active_object", "selected_ids"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextResult { Ok, MemberNotFound }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextValue {
    Dir(&'static [&'static str]),
    Id(Option<u64>),
    IdList(Vec<u64>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveBase { pub object_id: u64, pub base_flag: i32, pub object_mode: i32 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionView3d { pub viewlock: u8, pub persp: i8 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region { pub regiontype: i32, pub rv3d: Option<RegionView3d> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Area {
    pub spacetype: i32,
    pub regions: Vec<Region>,
    pub active_win_region: Option<usize>,
    pub has_view3d: bool,
}

#[derive(Clone, Debug, Default)]
pub struct View3dContext {
    pub active_base: Option<ActiveBase>,
    pub selected_object_ids: Vec<u64>,
    pub area: Option<Area>,
    pub context_region: Option<Region>,
    pub context_rv3d: Option<RegionView3d>,
}

/// Hidden objects are suppressed in object mode, but an object in any
/// other mode stays exposed (its mode drives tool/cursor/gizmos).
pub fn active_object_exposed(base: &ActiveBase) -> bool {
    (base.base_flag & BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT) != 0
        || base.object_mode != OB_MODE_OBJECT
}

pub fn view3d_context(ctx: &View3dContext, member: Option<&str>)
    -> (ContextResult, Option<ContextValue>)
{
    let Some(member) = member else {
        return (ContextResult::Ok, Some(ContextValue::Dir(&VIEW3D_CONTEXT_DIR)));
    };
    match member {
        "active_object" => {
            let id = ctx.active_base.filter(active_object_exposed).map(|b| b.object_id);
            (ContextResult::Ok, Some(ContextValue::Id(id)))
        }
        "selected_ids" => (ContextResult::Ok,
            Some(ContextValue::IdList(ctx.selected_object_ids.clone()))),
        _ => (ContextResult::MemberNotFound, None),
    }
}

pub fn ed_view3d_context_rv3d(ctx: &View3dContext) -> Option<RegionView3d> {
    if let Some(rv3d) = ctx.context_rv3d { return Some(rv3d); }
    let area = ctx.area.as_ref()?;
    if area.spacetype != SPACE_VIEW3D { return None; }
    area.active_win_region
        .and_then(|i| area.regions.get(i))
        .and_then(|r| r.rv3d)
}

/// First unlocked window region, preferring perspective/camera (persp
/// 1/2 in DNA) over orthographic (0). Shared with space_view3d logic.
pub fn area_user_region_index(regions: &[Region]) -> Option<usize> {
    let mut first_unlocked = None;
    for (i, region) in regions.iter().enumerate() {
        if region.regiontype != RGN_TYPE_WINDOW { continue; }
        let Some(rv3d) = region.rv3d else { continue };
        if rv3d.viewlock & RV3D_LOCK_ROTATION != 0 { continue; }
        if first_unlocked.is_none() { first_unlocked = Some(i); }
        if rv3d.persp == 1 || rv3d.persp == 2 { return Some(i); }
    }
    first_unlocked
}

pub fn ed_view3d_context_user_region(ctx: &View3dContext) -> Option<Region> {
    let area = ctx.area.as_ref()?;
    if area.spacetype != SPACE_VIEW3D || !area.has_view3d { return None; }
    let region = ctx.context_region?;
    if region.regiontype == RGN_TYPE_WINDOW {
        if let Some(rv3d) = region.rv3d {
            if rv3d.viewlock & RV3D_LOCK_ROTATION == 0 { return Some(region); }
        }
    }
    area_user_region_index(&area.regions).map(|i| area.regions[i])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn base(flag: i32, mode: i32) -> ActiveBase {
        ActiveBase { object_id: 7, base_flag: flag, object_mode: mode }
    }
    #[test]
    fn dir_and_members() {
        let mut ctx = View3dContext::default();
        assert_eq!(view3d_context(&ctx, None).1,
                   Some(ContextValue::Dir(&["active_object", "selected_ids"])));
        ctx.selected_object_ids = vec![3, 4];
        assert_eq!(view3d_context(&ctx, Some("selected_ids")).1,
                   Some(ContextValue::IdList(vec![3, 4])));
        assert_eq!(view3d_context(&ctx, Some("nope")).0, ContextResult::MemberNotFound);
    }
    #[test]
    fn hidden_gating() {
        let mut ctx = View3dContext::default();
        ctx.active_base = Some(base(0, OB_MODE_OBJECT));
        assert_eq!(view3d_context(&ctx, Some("active_object")).1,
                   Some(ContextValue::Id(None)));
        ctx.active_base = Some(base(0, 1));
        assert_eq!(view3d_context(&ctx, Some("active_object")).1,
                   Some(ContextValue::Id(Some(7))));
        ctx.active_base = Some(base(BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT, 0));
        assert_eq!(view3d_context(&ctx, Some("active_object")).1,
                   Some(ContextValue::Id(Some(7))));
    }
    #[test]
    fn user_region_preference() {
        let r = |lock: u8, persp: i8| Region { regiontype: 0,
            rv3d: Some(RegionView3d { viewlock: lock, persp }) };
        assert_eq!(area_user_region_index(&[r(1, 1), r(0, 0), r(0, 2)]), Some(2));
        assert_eq!(area_user_region_index(&[r(1, 1), r(0, 0)]), Some(1));
        assert_eq!(area_user_region_index(&[r(1, 1)]), None);
    }
    #[test]
    fn rv3d_fallback() {
        let mut ctx = View3dContext::default();
        ctx.area = Some(Area { spacetype: 2, has_view3d: false, active_win_region: Some(0),
            regions: vec![Region { regiontype: 0,
                rv3d: Some(RegionView3d { viewlock: 0, persp: 1 }) }] });
        assert_eq!(ed_view3d_context_rv3d(&ctx), None);
        ctx.area.as_mut().unwrap().spacetype = SPACE_VIEW3D;
        assert!(ed_view3d_context_rv3d(&ctx).is_some());
    }
}
