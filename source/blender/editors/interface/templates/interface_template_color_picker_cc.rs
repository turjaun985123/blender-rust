//! Color-picker templates: picker widget selection by user pref,
//! palette grid + sort menu, crypto eyedropper button.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_color_picker.cc";
pub const ORIGINAL_LINES: u32 = 367;
pub const STATUS: &str = "written-partial: RNA property binding, HSV widget drawing";

pub const WIDGET_UNIT: i32 = 20;
pub const WHEEL_SIZE: i32 = 5 * WIDGET_UNIT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorPickerType {
    SquareSv,
    SquareHs,
    SquareHv,
    CircleHsv,
    CircleHsl,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradientType {
    Sv,
    Hs,
    Hv,
    // Alt (slider) variants: upstream GRAD_* + 3 / GRAD_V_ALT / GRAD_L_ALT.
    SvAlt,
    HsAlt,
    HvAlt,
    VAlt,
    LAlt,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerWidget {
    HsvCube,
    HsvCircle,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PickerButton {
    pub widget: PickerWidget,
    pub gradient: Option<GradientType>,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub softmin: f32,
    pub softmax: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorPickerState {
    pub use_color_lock: bool,
    pub use_color_cubic: bool,
    pub use_luminosity_lock: bool,
    pub luminosity_lock_value: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorPickerLayout {
    pub main: Option<PickerButton>,
    pub slider: Option<PickerButton>,
    pub separator_before_slider: bool,
    pub state: ColorPickerState,
    pub warnings: Vec<String>,
}

fn cube(gradient: GradientType, x: i32, y: i32, w: i32, h: i32, range: (f32, f32)) -> PickerButton {
    PickerButton {
        widget: PickerWidget::HsvCube,
        gradient: Some(gradient),
        x,
        y,
        w,
        h,
        softmin: range.0,
        softmax: range.1,
    }
}

/// `template_color_picker`.
#[allow(clippy::too_many_arguments)]
pub fn template_color_picker(
    picker_type: ColorPickerType,
    prop_exists: bool,
    struct_name: &str,
    propname: &str,
    ui_range: (f32, f32),
    color: [f32; 4],
    value_slider: bool,
    lock: bool,
    lock_luminosity: bool,
    cubic: bool,
    scale: f32,
) -> ColorPickerLayout {
    let mut layout = ColorPickerLayout::default();
    if !prop_exists {
        layout
            .warnings
            .push(format!("property not found: {struct_name}.{propname}"));
        return layout;
    }
    layout.main = Some(match picker_type {
        ColorPickerType::SquareSv => cube(GradientType::Sv, 0, 0, WHEEL_SIZE, WHEEL_SIZE, (0.0, 0.0)),
        ColorPickerType::SquareHs => cube(GradientType::Hs, 0, 0, WHEEL_SIZE, WHEEL_SIZE, (0.0, 0.0)),
        ColorPickerType::SquareHv => cube(GradientType::Hv, 0, 0, WHEEL_SIZE, WHEEL_SIZE, (0.0, 0.0)),
        ColorPickerType::CircleHsv | ColorPickerType::CircleHsl => PickerButton {
            widget: PickerWidget::HsvCircle,
            gradient: None,
            x: 0,
            y: 0,
            w: WHEEL_SIZE,
            h: WHEEL_SIZE,
            softmin: 0.0,
            softmax: 0.0,
        },
    });
    layout.state.use_color_lock = lock;
    layout.state.use_color_cubic = cubic;
    layout.state.use_luminosity_lock = lock_luminosity;
    if lock_luminosity {
        layout.state.luminosity_lock_value =
            (color[0] * color[0] + color[1] * color[1] + color[2] * color[2]).sqrt();
    }
    if value_slider {
        layout.separator_before_slider = true;
        let thin = (14.0 * scale) as i32;
        let flat = (18.0 * scale) as i32;
        layout.slider = Some(match picker_type {
            ColorPickerType::CircleHsl => {
                cube(GradientType::LAlt, WHEEL_SIZE + 6, 0, thin, WHEEL_SIZE, ui_range)
            }
            ColorPickerType::SquareSv => cube(GradientType::SvAlt, 0, 4, WHEEL_SIZE, flat, ui_range),
            ColorPickerType::SquareHs => cube(GradientType::HsAlt, 0, 4, WHEEL_SIZE, flat, ui_range),
            ColorPickerType::SquareHv => cube(GradientType::HvAlt, 0, 4, WHEEL_SIZE, flat, ui_range),
            ColorPickerType::CircleHsv => {
                cube(GradientType::VAlt, WHEEL_SIZE + 6, 0, thin, WHEEL_SIZE, ui_range)
            }
        });
    }
    layout
}

/// `template_palette_menu`: sort operator rows (type enum values).
pub fn template_palette_menu() -> Vec<(&'static str, &'static str, i32)> {
    vec![
        ("PALETTE_OT_sort", "Hue", 1),
        ("PALETTE_OT_sort", "Saturation", 2),
        ("PALETTE_OT_sort", "Value", 3),
        ("PALETTE_OT_sort", "Luminance", 4),
    ]
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaletteItem {
    Op {
        idname: String,
        icon: String,
        type_prop: Option<i32>,
    },
    Menu {
        icon: String,
    },
    Color {
        index: usize,
        row: usize,
        col: usize,
    },
    NewRow,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaletteLayout {
    pub items: Vec<PaletteItem>,
    pub warnings: Vec<String>,
}

/// `template_palette`.
pub fn template_palette(
    layout_width: i32,
    prop_exists: bool,
    struct_name: &str,
    propname: &str,
    is_palette: bool,
    color_count: usize,
) -> PaletteLayout {
    let mut layout = PaletteLayout::default();
    let cols_per_row = (layout_width / WIDGET_UNIT).max(1) as usize;
    if !prop_exists {
        layout
            .warnings
            .push(format!("property not found: {struct_name}.{propname}"));
        return layout;
    }
    if !is_palette {
        return layout;
    }
    let op = |idname: &str, icon: &str, type_prop: Option<i32>| PaletteItem::Op {
        idname: idname.into(),
        icon: icon.into(),
        type_prop,
    };
    layout.items.push(op("PALETTE_OT_color_add", "ADD", None));
    layout.items.push(op("PALETTE_OT_color_delete", "REMOVE", None));
    if color_count > 0 {
        layout
            .items
            .push(op("PALETTE_OT_color_move", "TRIA_UP", Some(-1)));
        layout
            .items
            .push(op("PALETTE_OT_color_move", "TRIA_DOWN", Some(1)));
        layout.items.push(PaletteItem::Menu {
            icon: "SORTSIZE".into(),
        });
    }
    layout.items.push(PaletteItem::NewRow);
    let mut row_cols = 0usize;
    let mut row = 0usize;
    for index in 0..color_count {
        if row_cols >= cols_per_row {
            layout.items.push(PaletteItem::NewRow);
            row_cols = 0;
            row += 1;
        }
        layout.items.push(PaletteItem::Color {
            index,
            row,
            col: row_cols,
        });
        row_cols += 1;
    }
    layout
}

#[derive(Clone, Debug, PartialEq)]
pub struct CryptoPickerButton {
    pub idname: String,
    pub icon: i32,
    pub tip: String,
    pub rna_index: i32,
}

/// `template_crypto_picker`.
pub fn template_crypto_picker(
    prop_exists: bool,
    struct_name: &str,
    propname: &str,
    icon: i32,
    prop_description: &str,
) -> Result<CryptoPickerButton, String> {
    if !prop_exists {
        return Err(format!("property not found: {struct_name}.{propname}"));
    }
    Ok(CryptoPickerButton {
        idname: "UI_OT_eyedropper_color".into(),
        icon,
        tip: prop_description.into(),
        rna_index: -1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn square_picker_with_slider() {
        let layout = template_color_picker(
            ColorPickerType::SquareSv,
            true,
            "Brush",
            "color",
            (0.0, 1.0),
            [0.3, 0.4, 0.0, 1.0],
            true,
            false,
            true,
            false,
            1.0,
        );
        assert_eq!(layout.main.unwrap().gradient, Some(GradientType::Sv));
        assert_eq!(layout.slider.unwrap().gradient, Some(GradientType::SvAlt));
        assert!((layout.state.luminosity_lock_value - 0.5).abs() < 1e-6);
    }
    #[test]
    fn circle_hsl_slider_is_lightness() {
        let layout = template_color_picker(
            ColorPickerType::CircleHsl,
            true,
            "Brush",
            "color",
            (0.0, 1.0),
            [0.0; 4],
            true,
            true,
            false,
            true,
            2.0,
        );
        assert_eq!(layout.main.unwrap().widget, PickerWidget::HsvCircle);
        let slider = layout.slider.unwrap();
        assert_eq!(slider.gradient, Some(GradientType::LAlt));
        assert_eq!(slider.w, 28);
        assert!(layout.state.use_color_lock && layout.state.use_color_cubic);
    }
    #[test]
    fn missing_prop_warns() {
        let layout = template_color_picker(
            ColorPickerType::CircleHsv,
            false,
            "Brush",
            "nope",
            (0.0, 1.0),
            [0.0; 4],
            false,
            false,
            false,
            false,
            1.0,
        );
        assert!(layout.main.is_none());
        assert_eq!(layout.warnings.len(), 1);
    }
    #[test]
    fn palette_grid_wraps() {
        let layout = template_palette(60, true, "Brush", "palette", true, 7);
        let colors: Vec<&PaletteItem> = layout
            .items
            .iter()
            .filter(|i| matches!(i, PaletteItem::Color { .. }))
            .collect();
        assert_eq!(colors.len(), 7);
        // 3 cols per row: index 3 starts row 1.
        assert!(matches!(colors[3], PaletteItem::Color { row: 1, col: 0, .. }));
        // Move/menu only when colors exist.
        let empty = template_palette(60, true, "Brush", "palette", true, 0);
        assert!(!empty
            .items
            .iter()
            .any(|i| matches!(i, PaletteItem::Menu { .. })));
    }
    #[test]
    fn palette_sort_menu_values() {
        let menu = template_palette_menu();
        assert_eq!(menu.len(), 4);
        assert_eq!(menu[0].2, 1);
        assert_eq!(menu[3].1, "Luminance");
    }
}
