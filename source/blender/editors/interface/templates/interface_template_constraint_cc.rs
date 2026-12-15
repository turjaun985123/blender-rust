//! Constraint template: header row, extra ops menu, instanced panel
//! list management (match/rebuild/update), reorder and expand flags.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_constraint.cc";
pub const ORIGINAL_LINES: u32 = 352;
pub const STATUS: &str = "written-partial: panel instantiation in regions, operator invocation";

pub const CONSTRAINT_TYPE_PANEL_PREFIX: &str = "OBJECT_PT_";
pub const CONSTRAINT_BONE_TYPE_PANEL_PREFIX: &str = "BONE_PT_";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintType {
    Null,
    Kinematic,
    Other,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Constraint {
    pub name: String,
    pub struct_name: String,
    pub kind: ConstraintType,
    pub disabled: bool,
    pub ui_expand_flag: i16,
    /// IK temporary constraints are hidden from the panel list.
    pub ik_temp: bool,
    pub icon: String,
}
impl Constraint {
    pub fn new(name: &str, struct_name: &str) -> Self {
        Self {
            name: name.into(),
            struct_name: struct_name.into(),
            kind: ConstraintType::Other,
            disabled: false,
            ui_expand_flag: 0,
            ik_temp: false,
            icon: String::new(),
        }
    }
    fn shown_in_panels(&self) -> bool {
        match self.kind {
            ConstraintType::Null => false,
            ConstraintType::Kinematic => !self.ik_temp,
            ConstraintType::Other => true,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum HeaderItem {
    TypeIcon { icon: String, red_alert: bool },
    NameProp,
    EnabledProp,
    DeleteOp,
    Separator,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ConstraintHeader {
    pub items: Vec<HeaderItem>,
    pub context_key: String,
    pub locked: bool,
}

/// `draw_constraint_header` + `template_constraint_header` gating.
pub fn template_constraint_header(
    is_constraint: bool,
    owner_is_object: bool,
    owner_editable: bool,
    con: &Constraint,
) -> Option<ConstraintHeader> {
    if !is_constraint || !owner_is_object {
        return None;
    }
    Some(ConstraintHeader {
        items: vec![
            HeaderItem::TypeIcon {
                icon: con.icon.clone(),
                red_alert: con.disabled,
            },
            HeaderItem::NameProp,
            HeaderItem::EnabledProp,
            HeaderItem::DeleteOp,
            HeaderItem::Separator,
        ],
        context_key: "constraint".into(),
        locked: !owner_editable,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExtraOp {
    pub idname: String,
    pub label: String,
    pub icon: String,
    pub index_prop: Option<i32>,
    pub active: bool,
}

/// `constraint_ops_extra_draw`: apply/copy/copy-to-selected, then
/// move-to-first/last (inactive at the ends).
pub fn constraint_ops_extra(
    index: usize,
    count: usize,
) -> Vec<Option<ExtraOp>> {
    let op = |idname: &str, label: &str, icon: &str, index_prop: Option<i32>, active: bool| {
        Some(ExtraOp {
            idname: idname.into(),
            label: label.into(),
            icon: icon.into(),
            index_prop,
            active,
        })
    };
    vec![
        op("CONSTRAINT_OT_apply", "Apply", "CHECKMARK", None, true),
        op("CONSTRAINT_OT_copy", "Duplicate", "DUPLICATE", None, true),
        op(
            "CONSTRAINT_OT_copy_to_selected",
            "Copy to Selected",
            "DUPLICATE",
            None,
            true,
        ),
        None, // separator
        op(
            "CONSTRAINT_OT_move_to_index",
            "Move to First",
            "TRIA_UP_BAR",
            Some(0),
            index > 0,
        ),
        op(
            "CONSTRAINT_OT_move_to_index",
            "Move to Last",
            "TRIA_DOWN_BAR",
            Some(count.saturating_sub(1) as i32),
            index + 1 < count,
        ),
    ]
}

/// `constraint_panel_is_bone`: panel idname starts with "BONE".
pub fn constraint_panel_is_bone(panel_idname: &str) -> bool {
    panel_idname.starts_with("BONE")
}

pub fn object_constraint_panel_id(con: &Constraint) -> String {
    format!("{CONSTRAINT_TYPE_PANEL_PREFIX}{}", con.struct_name)
}
pub fn bone_constraint_panel_id(con: &Constraint) -> String {
    format!("{CONSTRAINT_BONE_TYPE_PANEL_PREFIX}{}", con.struct_name)
}
pub fn constraint_panel_id(con: &Constraint, use_bone: bool) -> String {
    if use_bone {
        bone_constraint_panel_id(con)
    } else {
        object_constraint_panel_id(con)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InstancedPanel {
    pub idname: String,
    /// Index of the constraint this panel is bound to.
    pub constraint_index: usize,
    pub is_instanced: bool,
}

/// Operator call produced by a panel drag-reorder.
#[derive(Clone, Debug, PartialEq)]
pub struct ReorderCall {
    pub idname: String,
    pub constraint_name: String,
    pub index: i32,
    /// 1 = bone owner, 0 = object owner.
    pub owner: i32,
}

/// `constraint_reorder`.
pub fn constraint_reorder(panel_idname: &str, con: &Constraint, new_index: i32) -> ReorderCall {
    ReorderCall {
        idname: "CONSTRAINT_OT_move_to_index".into(),
        constraint_name: con.name.clone(),
        index: new_index,
        owner: if constraint_panel_is_bone(panel_idname) {
            1
        } else {
            0
        },
    }
}

pub fn get_constraint_expand_flag(con: &Constraint) -> i16 {
    con.ui_expand_flag
}
pub fn set_constraint_expand_flag(con: &mut Constraint, expand_flag: i16) {
    con.ui_expand_flag = expand_flag;
}

/// Do existing instanced panels already match the constraint list?
pub fn panel_list_matches_data(
    panels: &[InstancedPanel],
    constraints: &[Constraint],
    use_bone: bool,
) -> bool {
    let shown: Vec<&Constraint> = constraints.iter().filter(|c| c.shown_in_panels()).collect();
    let instanced: Vec<&InstancedPanel> = panels.iter().filter(|p| p.is_instanced).collect();
    if shown.len() != instanced.len() {
        return false;
    }
    shown.iter().zip(instanced.iter()).all(|(con, panel)| {
        panel.idname == constraint_panel_id(con, use_bone)
    })
}

/// `template_constraints`: rebuild the instanced panel list when it
/// doesn't match, otherwise just rebind constraint indices.
/// Returns true if panels were rebuilt.
pub fn template_constraints(
    panels: &mut Vec<InstancedPanel>,
    constraints: &[Constraint],
    use_bone: bool,
) -> bool {
    let shown_indices: Vec<usize> = constraints
        .iter()
        .enumerate()
        .filter(|(_, c)| c.shown_in_panels())
        .map(|(i, _)| i)
        .collect();
    if !panel_list_matches_data(panels, constraints, use_bone) {
        panels.retain(|p| !p.is_instanced);
        for &i in &shown_indices {
            panels.push(InstancedPanel {
                idname: constraint_panel_id(&constraints[i], use_bone),
                constraint_index: i,
                is_instanced: true,
            });
        }
        true
    } else {
        // Update custom-data pointers in order.
        let mut shown = shown_indices.iter();
        for panel in panels.iter_mut() {
            if panel.is_instanced {
                if let Some(&i) = shown.next() {
                    panel.constraint_index = i;
                }
            }
        }
        false
    }
}

/// Apply a reorder to the constraint list itself (move_to_index).
pub fn move_constraint_to_index(
    constraints: &mut Vec<Constraint>,
    name: &str,
    new_index: usize,
) -> bool {
    let Some(from) = constraints.iter().position(|c| c.name == name) else {
        return false;
    };
    let con = constraints.remove(from);
    let to = new_index.min(constraints.len());
    constraints.insert(to, con);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn constraints() -> Vec<Constraint> {
        let mut ik = Constraint::new("IK", "KinematicConstraint");
        ik.kind = ConstraintType::Kinematic;
        ik.ik_temp = true;
        let mut null = Constraint::new("Null", "NullConstraint");
        null.kind = ConstraintType::Null;
        vec![
            Constraint::new("CopyLoc", "CopyLocationConstraint"),
            ik,
            null,
            Constraint::new("Track", "TrackToConstraint"),
        ]
    }
    #[test]
    fn panel_ids_and_bone_check() {
        let con = Constraint::new("x", "CopyLocationConstraint");
        assert_eq!(object_constraint_panel_id(&con), "OBJECT_PT_CopyLocationConstraint");
        assert_eq!(bone_constraint_panel_id(&con), "BONE_PT_CopyLocationConstraint");
        assert!(constraint_panel_is_bone("BONE_PT_CopyLocationConstraint"));
        assert!(!constraint_panel_is_bone("OBJECT_PT_CopyLocationConstraint"));
    }
    #[test]
    fn panels_skip_null_and_temp_ik() {
        let cons = constraints();
        let mut panels = Vec::new();
        assert!(template_constraints(&mut panels, &cons, false));
        assert_eq!(panels.len(), 2);
        assert_eq!(panels[0].constraint_index, 0);
        assert_eq!(panels[1].constraint_index, 3);
        // Second call matches: no rebuild.
        assert!(!template_constraints(&mut panels, &cons, false));
    }
    #[test]
    fn reorder_call_owner() {
        let con = Constraint::new("CopyLoc", "CopyLocationConstraint");
        let call = constraint_reorder("BONE_PT_CopyLocationConstraint", &con, 2);
        assert_eq!(call.owner, 1);
        assert_eq!(call.index, 2);
        let mut cons = constraints();
        assert!(move_constraint_to_index(&mut cons, "Track", 0));
        assert_eq!(cons[0].name, "Track");
    }
    #[test]
    fn extra_ops_end_states() {
        let ops = constraint_ops_extra(0, 3);
        let first = ops[4].as_ref().unwrap();
        let last = ops[5].as_ref().unwrap();
        assert!(!first.active);
        assert!(last.active);
        assert_eq!(last.index_prop, Some(2));
    }
    #[test]
    fn header_gating_and_alert() {
        let mut con = Constraint::new("x", "CopyLocationConstraint");
        con.disabled = true;
        let header = template_constraint_header(true, true, false, &con).unwrap();
        assert!(header.locked);
        assert!(matches!(
            header.items[0],
            HeaderItem::TypeIcon { red_alert: true, .. }
        ));
        assert!(template_constraint_header(false, true, true, &con).is_none());
    }
}
