//! Color-management templates: colorspace selector and view-settings
//! layout decisions (curves / white-balance conditional sections).
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_color_management.cc";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written-partial: RNA property resolution, curve-mapping widget";

pub const COLORMANAGE_VIEW_USE_CURVES: i32 = 1 << 0;
pub const COLORMANAGE_VIEW_USE_WHITE_BALANCE: i32 = 1 << 1;

#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem {
    Prop {
        name: String,
        label: Option<String>,
    },
    PropWithMenu {
        name: String,
        label: String,
        menu: String,
    },
    Column,
    CurveMapping {
        prop: String,
        labels: String,
        levels: bool,
    },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub items: Vec<LayoutItem>,
    pub diagnostics: Vec<String>,
}

/// Stand-in RNA pointer: struct name + which properties exist.
#[derive(Clone, Debug)]
pub struct PointerRna {
    pub struct_name: String,
    pub properties: Vec<String>,
    pub view_flag: i32,
}
impl PointerRna {
    pub fn find_property(&self, name: &str) -> bool {
        self.properties.iter().any(|p| p == name)
    }
}

fn property_not_found(layout: &mut Layout, func: &str, ptr: &PointerRna, propname: &str) {
    layout.diagnostics.push(format!(
        "{func}: property not found: {}.{propname}",
        ptr.struct_name
    ));
}

/// `template_colorspace_settings`.
pub fn template_colorspace_settings(layout: &mut Layout, ptr: &PointerRna, propname: &str) -> bool {
    if !ptr.find_property(propname) {
        property_not_found(layout, "template_colorspace_settings", ptr, propname);
        return false;
    }
    layout.items.push(LayoutItem::PropWithMenu {
        name: "name".into(),
        label: "Color Space".into(),
        menu: "UI_MT_color_space_select".into(),
    });
    true
}

/// `template_colormanaged_view_settings`.
pub fn template_colormanaged_view_settings(
    layout: &mut Layout,
    ptr: &PointerRna,
    propname: &str,
) -> bool {
    if !ptr.find_property(propname) {
        property_not_found(layout, "template_colormanaged_view_settings", ptr, propname);
        return false;
    }
    let prop = |layout: &mut Layout, name: &str, label: Option<&str>| {
        layout.items.push(LayoutItem::Prop {
            name: name.into(),
            label: label.map(|s| s.to_string()),
        });
    };
    layout.items.push(LayoutItem::Column);
    prop(layout, "view_transform", Some("View"));
    prop(layout, "look", Some("Look"));
    layout.items.push(LayoutItem::Column);
    prop(layout, "exposure", None);
    prop(layout, "gamma", None);
    layout.items.push(LayoutItem::Column);
    prop(layout, "use_curve_mapping", None);
    if ptr.view_flag & COLORMANAGE_VIEW_USE_CURVES != 0 {
        layout.items.push(LayoutItem::CurveMapping {
            prop: "curve_mapping".into(),
            labels: "CRGB".into(),
            levels: true,
        });
    }
    layout.items.push(LayoutItem::Column);
    prop(layout, "use_white_balance", None);
    if ptr.view_flag & COLORMANAGE_VIEW_USE_WHITE_BALANCE != 0 {
        prop(layout, "white_balance_temperature", None);
        prop(layout, "white_balance_tint", None);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ptr(flag: i32) -> PointerRna {
        PointerRna {
            struct_name: "ColorManagedViewSettings".into(),
            properties: vec!["view_settings".into(), "colorspace_settings".into()],
            view_flag: flag,
        }
    }
    #[test]
    fn colorspace_menu() {
        let mut layout = Layout::default();
        assert!(template_colorspace_settings(&mut layout, &ptr(0), "colorspace_settings"));
        assert!(matches!(
            &layout.items[0],
            LayoutItem::PropWithMenu { menu, .. } if menu == "UI_MT_color_space_select"
        ));
        let mut layout = Layout::default();
        assert!(!template_colorspace_settings(&mut layout, &ptr(0), "missing"));
        assert_eq!(layout.diagnostics.len(), 1);
    }
    #[test]
    fn conditional_sections() {
        let mut layout = Layout::default();
        template_colormanaged_view_settings(&mut layout, &ptr(0), "view_settings");
        assert!(!layout
            .items
            .iter()
            .any(|i| matches!(i, LayoutItem::CurveMapping { .. })));
        let mut layout = Layout::default();
        template_colormanaged_view_settings(
            &mut layout,
            &ptr(COLORMANAGE_VIEW_USE_CURVES | COLORMANAGE_VIEW_USE_WHITE_BALANCE),
            "view_settings",
        );
        assert!(layout
            .items
            .iter()
            .any(|i| matches!(i, LayoutItem::CurveMapping { .. })));
        assert!(layout.items.iter().any(|i| matches!(
            i,
            LayoutItem::Prop { name, .. } if name == "white_balance_temperature"
        )));
    }
}
