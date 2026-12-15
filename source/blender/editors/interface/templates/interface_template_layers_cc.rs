//! Interface template: `interface_template_layers.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_layers.cc";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written";

//! Legacy layers toggle-grid template: grouping math, icons, click handling.
pub const COLS_PER_GROUP: usize = 5;
pub const ROWS: usize = 2;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerIcon { None, Active, Used }
impl LayerIcon { pub fn name(self) -> &'static str { match self {
    Self::None => "NONE", Self::Active => "LAYER_ACTIVE", Self::Used => "LAYER_USED" } } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerButton { pub layer: usize, pub group: usize, pub row: usize, pub col: usize,
    pub icon: LayerIcon, pub width_units: f32, pub height_units: f32 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayersLayout { pub layers: usize, pub cols: usize, pub groups: usize, pub buttons: Vec<LayerButton> }
/// Grouping: two rows; cols = ceil(layers/2); split into 5-wide groups only
/// when a half-row would hold at least 5 (cols/2 >= 5), else one group.
pub fn group_count(layers: usize) -> (usize, usize) {
    let cols = layers / 2 + layers % 2;
    let groups = if cols / 2 < COLS_PER_GROUP { 1 } else { cols / COLS_PER_GROUP };
    (cols, groups.max(1))
}
/// Build buttons in upstream order: group, then row, then column, with
/// layer = groups*5*row + 5*group + col. `used` shorter than layers is ignored.
pub fn template_layers(layers: usize, used: Option<&[bool]>, active_layer_mask: u64) -> LayersLayout {
    let (cols, groups) = group_count(layers);
    let used = used.filter(|u| u.len() >= layers);
    let mut buttons = Vec::new();
    for group in 0..groups {
        for row in 0..ROWS {
            let mut layer = groups * COLS_PER_GROUP * row + COLS_PER_GROUP * group;
            for col in 0..COLS_PER_GROUP {
                if layer >= layers { break; }
                let icon = if layer < 64 && active_layer_mask & (1u64 << layer) != 0 { LayerIcon::Active }
                    else if used.map(|u| u[layer]).unwrap_or(false) { LayerIcon::Used }
                    else { LayerIcon::None };
                buttons.push(LayerButton { layer, group, row, col, icon,
                    width_units: 0.5, height_units: 0.5 });
                layer += 1;
            }
        }
    }
    LayersLayout { layers, cols, groups, buttons }
}
/// handle_layer_buttons: plain click selects exactly one layer; shift-click
/// leaves the array to the toggle button itself (multi-select).
pub fn handle_layer_click(values: &mut [bool], clicked: usize, shift: bool) -> bool {
    if clicked >= values.len() { return false; }
    if !shift {
        for v in values.iter_mut() { *v = false; }
        values[clicked] = true;
    }
    true
}
/// Missing property -> warning, no layout (RNA_warning path).
pub fn template_layers_checked(prop_found: bool, used_prop_found: bool, layers: usize,
                               used: Option<&[bool]>, active: u64) -> Result<LayersLayout, String> {
    if !prop_found { return Err("layers property not found".into()); }
    if used.is_some() && !used_prop_found { return Err("used layers property not found".into()); }
    Ok(template_layers(layers, used, active))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn twenty_layers_two_groups() {
        let l = template_layers(20, None, 1 << 3);
        assert_eq!((l.cols, l.groups), (10, 2));
        assert_eq!(l.buttons.len(), 20);
        assert_eq!(l.buttons.iter().find(|b| b.layer == 3).unwrap().icon, LayerIcon::Active);
        // Row 1 of group 0 starts at layer 10.
        assert!(l.buttons.iter().any(|b| b.group == 0 && b.row == 1 && b.layer == 10));
    }
    #[test] fn small_counts_single_group() {
        assert_eq!(group_count(4), (2, 1));
        assert_eq!(template_layers(4, Some(&[true, false, false, false]), 0).buttons[0].icon, LayerIcon::Used);
    }
    #[test] fn click_semantics() {
        let mut v = vec![true, true, false];
        handle_layer_click(&mut v, 2, false); assert_eq!(v, vec![false, false, true]);
        handle_layer_click(&mut v, 0, true); assert_eq!(v, vec![false, false, true]);
        assert!(!handle_layer_click(&mut v, 9, false));
    }
}
