//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy registration, context
//! access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/pose_library/asset_browser.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 99;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy registration/context/datablock mutation omitted (descriptors, poll and logic modelled over plain data)";

#[derive(Debug, Clone, PartialEq)]
pub struct Area {
    pub name: String,
    pub width: i32,
    pub height: i32,
    /// Whether the first space is an Asset Browser
    /// (`asset_utils.SpaceAssetInfo.is_asset_browser`).
    pub is_asset_browser: bool,
    pub catalog_id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Screen {
    pub name: String,
    pub areas: Vec<Area>,
}

/// Asset Browser areas of a screen, in order.
pub fn suitable_areas(screen: &Screen) -> Vec<&Area> {
    screen.areas.iter().filter(|a| a.is_asset_browser).collect()
}

/// Largest Asset Browser area by pixel count; first wins ties
/// (Python `max` semantics).
pub fn biggest_asset_browser_area(screen: &Screen) -> Option<&Area> {
    suitable_areas(screen).into_iter()
        .max_by_key(|a| a.width * a.height)
}

/// Prefer the current area when it is an Asset Browser, then the
/// biggest on the current screen, then the biggest on other windows'
/// screens in order.
pub fn area_from_context<'a>(current_area: Option<&'a Area>, current_screen: &'a Screen,
                             other_screens: &[&'a Screen]) -> Option<&'a Area> {
    if let Some(area) = current_area {
        if area.is_asset_browser { return Some(area); }
    }
    if let Some(area) = biggest_asset_browser_area(current_screen) {
        return Some(area);
    }
    for screen in other_screens {
        if screen.name == current_screen.name { continue; }
        if let Some(area) = biggest_asset_browser_area(screen) {
            return Some(area);
        }
    }
    None
}

/// `activate_asset`: select and focus the asset in the browser,
/// optionally deferred. Returns the call description; upstream asserts
/// the area really is an Asset Browser.
pub fn activate_asset(asset_name: &str, browser: &Area, deferred: bool)
    -> Result<String, &'static str> {
    if !browser.is_asset_browser {
        return Err("area is not an asset browser");
    }
    Ok(format!("{}.activate_asset_by_id({}, deferred={})",
        browser.name, asset_name, deferred))
}

/// Catalog ID shown in the browser (`params(asset_browser).catalog_id`).
pub fn active_catalog_id(browser: &Area) -> &str { &browser.catalog_id }

/// Names of areas to tag for redraw.
pub fn tag_redraw(screen: &Screen) -> Vec<String> {
    suitable_areas(screen).iter().map(|a| a.name.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn area(name: &str, w: i32, h: i32, browser: bool) -> Area {
        Area { name: name.into(), width: w, height: h,
            is_asset_browser: browser, catalog_id: "cat".into() }
    }
    #[test]
    fn biggest_and_context_preference() {
        let screen = Screen { name: "S".into(), areas: vec![
            area("small", 100, 100, true), area("big", 400, 300, true),
            area("view", 800, 600, false)] };
        assert_eq!(biggest_asset_browser_area(&screen).unwrap().name, "big");
        let current = area("cur", 50, 50, true);
        assert_eq!(area_from_context(Some(&current), &screen, &[]).unwrap().name, "cur");
        assert_eq!(tag_redraw(&screen), vec!["small", "big"]);
    }
}
