//! Component menu template: block-menu args (propname truncated to
//! 64 bytes) and menu/block geometry over stand-in types.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_component_menu.cc";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: RNA binding, block drawing";

pub const UI_UNIT_X: i32 = 20;
pub const UI_UNIT_Y: i32 = 20;
pub const PROPNAME_MAX: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub struct ComponentMenuArgs {
    /// Stand-in PointerRNA identity.
    pub ptr_id: usize,
    pub propname: String,
}
impl ComponentMenuArgs {
    pub fn new(ptr_id: usize, propname: &str) -> Self {
        // STRNCPY_UTF8 into char[64]: truncate on a char boundary,
        // leaving room for the terminator.
        let mut name = String::new();
        for c in propname.chars() {
            if name.len() + c.len_utf8() >= PROPNAME_MAX {
                break;
            }
            name.push(c);
        }
        Self {
            ptr_id,
            propname: name,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComponentMenuBlock {
    pub keep_open: bool,
    pub direction_down: bool,
    pub bounds_padding: f32,
    pub layout_width: i32,
    pub layout_height: i32,
    /// Expanded prop row shown in the menu.
    pub prop_name: String,
    pub prop_expand: bool,
    pub prop_label: String,
}

/// `component_menu` block construction.
pub fn component_menu(args: &ComponentMenuArgs, widget_unit: f32) -> ComponentMenuBlock {
    ComponentMenuBlock {
        // Block-menu needs 0 events, otherwise the menu closes.
        keep_open: true,
        direction_down: true,
        bounds_padding: 0.3 * widget_unit,
        layout_width: UI_UNIT_X * 6,
        layout_height: UI_UNIT_Y,
        prop_name: args.propname.clone(),
        prop_expand: true, // ITEM_R_EXPAND
        prop_label: String::new(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComponentMenuButton {
    pub args: ComponentMenuArgs,
    pub name: String,
    pub w: i32,
    pub h: i32,
    /// RNA binding set directly on the button (uiDefBlockButN doesn't).
    pub rna_ptr_id: usize,
    pub rna_prop: Option<String>,
    pub rna_index: i32,
    pub aligned: bool,
}

/// `template_component_menu`.
pub fn template_component_menu(
    ptr_id: usize,
    propname: &str,
    name: &str,
    prop_exists: bool,
) -> ComponentMenuButton {
    ComponentMenuButton {
        args: ComponentMenuArgs::new(ptr_id, propname),
        name: name.to_string(),
        w: UI_UNIT_X * 6,
        h: UI_UNIT_Y,
        rna_ptr_id: ptr_id,
        rna_prop: if prop_exists {
            Some(propname.to_string())
        } else {
            None
        },
        rna_index: 0,
        aligned: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn propname_truncated_to_buffer() {
        let long = "x".repeat(100);
        let args = ComponentMenuArgs::new(1, &long);
        assert_eq!(args.propname.len(), PROPNAME_MAX - 1);
        // Multi-byte chars are not split.
        let args = ComponentMenuArgs::new(1, &"é".repeat(40));
        assert!(args.propname.len() < PROPNAME_MAX);
        assert_eq!(args.propname.chars().count(), 31);
    }
    #[test]
    fn menu_block_geometry() {
        let args = ComponentMenuArgs::new(7, "location");
        let block = component_menu(&args, 20.0);
        assert!(block.keep_open && block.direction_down);
        assert_eq!(block.layout_width, 120);
        assert!((block.bounds_padding - 6.0).abs() < 1e-6);
        assert!(block.prop_expand);
    }
    #[test]
    fn button_rna_binding() {
        let but = template_component_menu(3, "rotation_euler", "Rotation", true);
        assert_eq!(but.rna_prop.as_deref(), Some("rotation_euler"));
        assert_eq!(but.rna_index, 0);
        let but = template_component_menu(3, "missing", "X", false);
        assert!(but.rna_prop.is_none());
    }
}
