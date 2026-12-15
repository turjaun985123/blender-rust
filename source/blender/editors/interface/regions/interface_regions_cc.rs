//! General interface region code: temporary (popup) region add/remove
//! over stand-in screen/context types.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/regions/interface_regions.cc";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionType {
    Window,
    Header,
    Temporary,
    Other(i32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionAlign {
    None,
    Float,
    Other(i32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ARegion {
    pub id: usize,
    pub regiontype: RegionType,
    pub alignment: RegionAlign,
    /// Set when ED_region_exit ran for this region.
    pub exited: bool,
}

#[derive(Clone, Debug, Default)]
pub struct BScreen {
    pub regionbase: Vec<ARegion>,
    next_id: usize,
}

#[derive(Clone, Debug, Default)]
pub struct BContext {
    pub has_window: bool,
    /// Region ids currently referenced by the context.
    pub wm_region: Option<usize>,
    pub wm_region_popup: Option<usize>,
    /// Log of draw-clear requests (wm_draw_region_clear stand-in).
    pub draw_cleared: Vec<usize>,
}

/// `region_temp_add`: new region appended to the screen, typed
/// temporary and float-aligned. Returns the new region id.
pub fn region_temp_add(screen: &mut BScreen) -> usize {
    screen.next_id += 1;
    let id = screen.next_id;
    screen.regionbase.push(ARegion {
        id,
        regiontype: RegionType::Temporary,
        alignment: RegionAlign::Float,
        exited: false,
    });
    id
}

/// `region_temp_remove`: clear draw cache, exit, free and unlink the
/// region; clear context pointers that referenced it.
/// Returns false if the region is not a temporary region of the screen
/// (upstream asserts).
pub fn region_temp_remove(ctx: &mut BContext, screen: &mut BScreen, region_id: usize) -> bool {
    let Some(index) = screen.regionbase.iter().position(|r| r.id == region_id) else {
        return false;
    };
    if screen.regionbase[index].regiontype != RegionType::Temporary {
        return false;
    }
    if ctx.has_window {
        ctx.draw_cleared.push(region_id);
    }
    screen.regionbase[index].exited = true; // ED_region_exit
    screen.regionbase.remove(index); // free + unlink
    if ctx.wm_region == Some(region_id) {
        ctx.wm_region = None;
    }
    if ctx.wm_region_popup == Some(region_id) {
        ctx.wm_region_popup = None;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_and_remove_temp_region() {
        let mut screen = BScreen::default();
        let id = region_temp_add(&mut screen);
        assert_eq!(screen.regionbase.len(), 1);
        assert_eq!(screen.regionbase[0].regiontype, RegionType::Temporary);
        assert_eq!(screen.regionbase[0].alignment, RegionAlign::Float);
        let mut ctx = BContext {
            has_window: true,
            wm_region: Some(id),
            wm_region_popup: Some(id),
            ..Default::default()
        };
        assert!(region_temp_remove(&mut ctx, &mut screen, id));
        assert!(screen.regionbase.is_empty());
        assert_eq!(ctx.wm_region, None);
        assert_eq!(ctx.wm_region_popup, None);
        assert_eq!(ctx.draw_cleared, vec![id]);
        assert!(!region_temp_remove(&mut ctx, &mut screen, id));
    }
    #[test]
    fn non_temp_region_refused() {
        let mut screen = BScreen::default();
        screen.regionbase.push(ARegion {
            id: 9,
            regiontype: RegionType::Window,
            alignment: RegionAlign::None,
            exited: false,
        });
        let mut ctx = BContext::default();
        assert!(!region_temp_remove(&mut ctx, &mut screen, 9));
        assert_eq!(screen.regionbase.len(), 1);
    }
}
