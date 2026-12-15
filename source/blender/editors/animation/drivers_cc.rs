//! Rust port of `source/blender/editors/animation/drivers.cc`.
//! Driver FCurve creation/removal, copy/paste buffers, mapping
//! types and button operators over stand-ins. RNA/button context
//! and depsgraph tagging are recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/drivers.cc";
pub const ORIGINAL_LINES: u32 = 1224;
pub const STATUS: &str = "written-partial: RNA property/button context resolution, AnimData ownership in DNA, depsgraph relation rebuild and driver popover UI (recorded as actions)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverType {
    Python,
    Average,
    Sum,
    Min,
    Max,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverVarType {
    SingleProp,
    TransformChan,
    RotationDiff,
    LocDiff,
    ContextProp,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriverTarget {
    pub id_name: Option<String>,
    pub bone_name: Option<String>,
    pub rna_path: String,
    pub transform_channel: Option<String>,
    pub transform_space: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct DriverVar {
    pub name: String,
    pub var_type: DriverVarType,
    pub targets: Vec<DriverTarget>,
}
impl DriverVar {
    pub fn new(name: impl Into<String>, var_type: DriverVarType) -> Self {
        let n = match var_type {
            DriverVarType::RotationDiff | DriverVarType::LocDiff => 2,
            _ => 1,
        };
        Self { name: name.into(), var_type, targets: vec![DriverTarget::default(); n] }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Driver {
    pub driver_type: DriverType,
    pub expression: String,
    pub variables: Vec<DriverVar>,
    pub use_self: bool,
    pub is_valid: bool,
}
impl Default for Driver {
    fn default() -> Self {
        Self {
            driver_type: DriverType::Python,
            expression: String::new(),
            variables: Vec::new(),
            use_self: false,
            is_valid: true,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DriverFCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub driver: Option<Driver>,
    pub visible: bool,
    pub selected: bool,
    /// (frame, value) keys; drivers normally have the 0,0 -> 1,1 pair.
    pub keys: Vec<(f32, f32)>,
}
/// `alloc_driver_fcurve`: 1-1 mapping keys at (0,0) and (1,1).
pub fn alloc_driver_fcurve(rna_path: &str, array_index: i32) -> DriverFCurve {
    DriverFCurve {
        rna_path: rna_path.to_string(),
        array_index,
        driver: Some(Driver::default()),
        visible: true,
        selected: true,
        keys: vec![(0.0, 0.0), (1.0, 1.0)],
    }
}
/// `verify_driver_fcurve`: find existing driver curve for path/index,
/// creating AnimData-side entry when `create` and absent. A plain
/// animation FCurve (no driver) blocks creation.
pub fn verify_driver_fcurve<'a>(
    curves: &'a mut Vec<DriverFCurve>,
    rna_path: &str,
    array_index: i32,
    create: bool,
) -> Option<&'a mut DriverFCurve> {
    if let Some(pos) =
        curves.iter().position(|c| c.rna_path == rna_path && c.array_index == array_index)
    {
        return if curves[pos].driver.is_some() { Some(&mut curves[pos]) } else { None };
    }
    if !create {
        return None;
    }
    curves.push(alloc_driver_fcurve(rna_path, array_index));
    curves.last_mut()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappingType {
    SingleMany,  // 1-N
    Direct,      // 1-1
    MatchIndices, // N-N
    NoneAll,
    NoneSingle,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MappingItem {
    pub value: MappingType,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}
pub const MAPPING_TYPES: &[MappingItem] = &[
    MappingItem { value: MappingType::SingleMany, identifier: "SINGLE_MANY", name: "All from Target", description: "Drive all components of this property using the target picked" },
    MappingItem { value: MappingType::Direct, identifier: "DIRECT", name: "Single from Target", description: "Drive this component of this property using the target picked" },
    MappingItem { value: MappingType::MatchIndices, identifier: "MATCH", name: "Match Indices", description: "Create drivers for each pair of corresponding elements" },
    MappingItem { value: MappingType::NoneAll, identifier: "NONE_ALL", name: "Manually Create Later", description: "Create drivers for all properties without assigning any targets yet" },
    MappingItem { value: MappingType::NoneSingle, identifier: "NONE_SINGLE", name: "Manually Create Later (Single)", description: "Create driver for this property only and without assigning any targets yet" },
];
/// `driver_mapping_type_itemf`: non-array properties only get the
/// single-component entries; no context yields NONE_SINGLE only.
pub fn mapping_type_items(has_context: bool, is_array: bool) -> Vec<MappingItem> {
    if !has_context {
        return MAPPING_TYPES.iter().copied().filter(|i| i.value == MappingType::NoneSingle).collect();
    }
    MAPPING_TYPES
        .iter()
        .copied()
        .filter(|i| is_array || matches!(i.value, MappingType::Direct | MappingType::NoneSingle))
        .collect()
}

/// Expression chosen when a target is picked, by unit conversion
/// between source and destination properties.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitKind {
    None,
    Angle,
    Length,
}
pub fn expression_for_units(src: UnitKind, dst: UnitKind) -> &'static str {
    match (src, dst) {
        (UnitKind::None, UnitKind::Angle) => "radians(var)",
        (UnitKind::Angle, UnitKind::None) => "degrees(var)",
        _ => "var",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DriverAction {
    TagDepsgraph(String),
    RedrawUi,
    Report(String),
    OpenDriversPopover,
}

/// Add driver with a transform-channel/single-prop target.
/// Returns number of driver curves created/updated.
pub fn add_driver_with_target(
    curves: &mut Vec<DriverFCurve>,
    dst_path: &str,
    dst_index: i32,
    target: DriverTarget,
    var_type: DriverVarType,
    expression: &str,
) -> usize {
    let Some(fcu) = verify_driver_fcurve(curves, dst_path, dst_index, true) else {
        return 0;
    };
    let driver = fcu.driver.get_or_insert_with(Driver::default);
    driver.driver_type = DriverType::Python;
    driver.expression = expression.to_string();
    let mut var = DriverVar::new("var", var_type);
    if let Some(slot) = var.targets.first_mut() {
        *slot = target;
    }
    driver.variables.retain(|v| v.name != "var");
    driver.variables.push(var);
    1
}

/// `ANIM_add_driver_with_target` mapping dispatch.
pub fn add_driver_mapped(
    curves: &mut Vec<DriverFCurve>,
    dst_path: &str,
    dst_index: i32,
    dst_len: usize,
    mapping: MappingType,
    target: DriverTarget,
    var_type: DriverVarType,
    expression: &str,
) -> usize {
    match mapping {
        MappingType::NoneSingle => add_driver(curves, dst_path, dst_index, true, 0.0),
        MappingType::NoneAll => (0..dst_len.max(1))
            .map(|i| add_driver(curves, dst_path, i as i32, true, 0.0))
            .sum(),
        MappingType::Direct => {
            add_driver_with_target(curves, dst_path, dst_index, target, var_type, expression)
        }
        MappingType::SingleMany => (0..dst_len.max(1))
            .map(|i| {
                add_driver_with_target(curves, dst_path, i as i32, target.clone(), var_type, expression)
            })
            .sum(),
        MappingType::MatchIndices => (0..dst_len.max(1))
            .map(|i| {
                let mut t = target.clone();
                // Corresponding element: rewrite trailing [n] in path.
                t.rna_path = rewrite_trailing_index(&t.rna_path, i);
                add_driver_with_target(curves, dst_path, i as i32, t, var_type, expression)
            })
            .sum(),
    }
}
pub fn rewrite_trailing_index(path: &str, index: usize) -> String {
    if let Some(open) = path.rfind('[') {
        if path.ends_with(']') {
            return format!("{}[{}]", &path[..open], index);
        }
    }
    path.to_string()
}

/// `ANIM_add_driver` without target: expression seeded from the
/// current property value so it does not jump, optionally with the
/// default `var` variable for easy setup.
pub fn add_driver(
    curves: &mut Vec<DriverFCurve>,
    dst_path: &str,
    dst_index: i32,
    with_default_dvar: bool,
    current_value: f32,
) -> usize {
    let Some(fcu) = verify_driver_fcurve(curves, dst_path, dst_index, true) else {
        return 0;
    };
    let driver = fcu.driver.get_or_insert_with(Driver::default);
    driver.driver_type = DriverType::Python;
    if with_default_dvar {
        if !driver.variables.iter().any(|v| v.name == "var") {
            driver.variables.push(DriverVar::new("var", DriverVarType::SingleProp));
        }
        driver.expression = format!("var + {current_value}");
    } else {
        driver.expression = format!("{current_value}");
    }
    1
}

/// `ANIM_remove_driver`: removes driver curves for path (one index,
/// or all when index < 0). Returns count removed.
pub fn remove_driver(curves: &mut Vec<DriverFCurve>, path: &str, index: i32) -> usize {
    let before = curves.len();
    curves.retain(|c| {
        !(c.rna_path == path && c.driver.is_some() && (index < 0 || c.array_index == index))
    });
    before - curves.len()
}

/// Copy/paste buffers (driver and driver-variables).
#[derive(Clone, Debug, Default)]
pub struct DriverCopyBuffer {
    pub driver: Option<Driver>,
    pub variables: Option<Vec<DriverVar>>,
}
impl DriverCopyBuffer {
    pub fn copy_driver(&mut self, fcu: &DriverFCurve) -> bool {
        match &fcu.driver {
            Some(d) => {
                self.driver = Some(d.clone());
                true
            }
            None => false,
        }
    }
    pub fn can_paste_driver(&self) -> bool {
        self.driver.is_some()
    }
    pub fn paste_driver(&self, curves: &mut Vec<DriverFCurve>, path: &str, index: i32) -> bool {
        let Some(driver) = &self.driver else { return false };
        let Some(fcu) = verify_driver_fcurve(curves, path, index, true) else {
            return false;
        };
        fcu.driver = Some(driver.clone());
        true
    }
    pub fn copy_vars(&mut self, driver: &Driver) {
        self.variables = Some(driver.variables.clone());
    }
    pub fn can_paste_vars(&self) -> bool {
        self.variables.is_some()
    }
    /// Pasting variables replaces same-named vars, appends new ones.
    pub fn paste_vars(&self, driver: &mut Driver) -> usize {
        let Some(vars) = &self.variables else { return 0 };
        let mut n = 0;
        for var in vars {
            match driver.variables.iter_mut().find(|v| v.name == var.name) {
                Some(existing) => *existing = var.clone(),
                None => driver.variables.push(var.clone()),
            }
            n += 1;
        }
        n
    }
    pub fn free(&mut self) {
        self.driver = None;
        self.variables = None;
    }
}

/// `ANIM_copy_as_driver`: create driver on dst driven by src property.
pub fn copy_as_driver(
    curves: &mut Vec<DriverFCurve>,
    dst_path: &str,
    dst_index: i32,
    src_id: &str,
    src_path: &str,
    src_index: i32,
) -> usize {
    let target = DriverTarget {
        id_name: Some(src_id.to_string()),
        rna_path: if src_index >= 0 {
            format!("{src_path}[{src_index}]")
        } else {
            src_path.to_string()
        },
        ..Default::default()
    };
    add_driver_with_target(curves, dst_path, dst_index, target, DriverVarType::SingleProp, "var")
}

/// Button-operator poll: active property button, driver-editable,
/// and no plain animation FCurve blocking it.
#[derive(Clone, Copy, Debug, Default)]
pub struct ButtonContext {
    pub has_property: bool,
    pub driver_editable: bool,
    pub has_plain_fcurve: bool,
    pub has_driver: bool,
    pub is_array: bool,
    pub index: i32,
}
pub fn add_driver_button_poll(ctx: &ButtonContext) -> bool {
    ctx.has_property && ctx.driver_editable && (!ctx.has_plain_fcurve || ctx.has_driver)
}
pub fn edit_driver_button_poll(ctx: &ButtonContext) -> bool {
    ctx.has_property && ctx.has_driver
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "ANIM_OT_driver_button_add_menu", name: "Add Driver Menu", description: "Add driver(s) for the property(s) represented by the highlighted button", flags: &["UNDO", "INTERNAL"] },
    OperatorDef { idname: "ANIM_OT_driver_button_add", name: "Add Driver", description: "Add driver for the property under the cursor", flags: &["UNDO", "INTERNAL"] },
    OperatorDef { idname: "ANIM_OT_driver_button_remove", name: "Remove Driver", description: "Remove the driver(s) for the connected property(s) represented by the highlighted button", flags: &["UNDO", "INTERNAL"] },
    OperatorDef { idname: "ANIM_OT_driver_button_edit", name: "Edit Driver", description: "Edit the drivers for the connected property represented by the highlighted button", flags: &["UNDO", "INTERNAL"] },
    OperatorDef { idname: "ANIM_OT_copy_driver_button", name: "Copy Driver", description: "Copy the driver for the highlighted button", flags: &["UNDO", "INTERNAL"] },
    OperatorDef { idname: "ANIM_OT_paste_driver_button", name: "Paste Driver", description: "Paste the driver in the internal clipboard to the highlighted button", flags: &["UNDO", "INTERNAL"] },
];
pub const DRIVERS_POPOVER_PANEL: &str = "GRAPH_PT_drivers_popover";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_mapped_and_remove() {
        let mut curves = Vec::new();
        let target = DriverTarget { id_name: Some("Cube".into()), rna_path: "location[0]".into(), ..Default::default() };
        let n = add_driver_mapped(&mut curves, "scale", 0, 3, MappingType::MatchIndices, target, DriverVarType::SingleProp, "var");
        assert_eq!(n, 3);
        assert_eq!(curves[2].driver.as_ref().unwrap().variables[0].targets[0].rna_path, "location[2]");
        assert_eq!(remove_driver(&mut curves, "scale", -1), 3);
    }
    #[test]
    fn plain_fcurve_blocks() {
        let mut curves = vec![DriverFCurve {
            rna_path: "location".into(),
            array_index: 0,
            driver: None,
            visible: true,
            selected: false,
            keys: vec![],
        }];
        assert_eq!(add_driver(&mut curves, "location", 0, true, 1.0), 0);
    }
    #[test]
    fn copy_paste_and_items() {
        let mut curves = Vec::new();
        add_driver(&mut curves, "location", 0, true, 2.5);
        assert_eq!(curves[0].driver.as_ref().unwrap().expression, "var + 2.5");
        let mut buf = DriverCopyBuffer::default();
        assert!(buf.copy_driver(&curves[0]) && buf.can_paste_driver());
        assert!(buf.paste_driver(&mut curves, "rotation_euler", 1));
        assert_eq!(mapping_type_items(true, false).len(), 2);
        assert_eq!(mapping_type_items(true, true).len(), 5);
        assert_eq!(expression_for_units(UnitKind::Angle, UnitKind::None), "degrees(var)");
    }
}
