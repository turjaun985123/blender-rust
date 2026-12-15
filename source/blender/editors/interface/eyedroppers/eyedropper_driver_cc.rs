//! Driver eyedropper (`UI_OT_eyedropper_driver`): pick a property
//! button under the mouse and create a driver on the destination
//! property targeting it, with mapping-type selection and depsgraph
//! /notifier updates on success.
//!
//! RNA path resolution and driver creation are stand-in inputs +
//! recorded actions; validation and modal flow are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/eyedroppers/eyedropper_driver.cc";
pub const ORIGINAL_LINES: u32 = 221;
pub const STATUS: &str = "written-partial: RNA path resolution and ANIM driver creation recorded/stand-in";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { RunningModal, Finished, Cancelled, PassThrough }

/// `prop_driver_create_mapping_types` values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum DriverMappingType {
    Single = 0,
    Average = 1,
    Sum = 2,
    Min = 3,
    Max = 4,
}
impl DriverMappingType {
    pub fn identifier(self) -> &'static str {
        match self { Self::Single => "SINGLE", Self::Average => "AVERAGE",
                     Self::Sum => "SUM", Self::Min => "MIN", Self::Max => "MAX" }
    }
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 0 => Some(Self::Single), 1 => Some(Self::Average), 2 => Some(Self::Sum),
                  3 => Some(Self::Min), 4 => Some(Self::Max), _ => None }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DriverAction {
    CursorModalSetEyedropper,
    CursorModalRestore,
    AddModalHandler,
    AddDriverWithTarget {
        dst_owner: String, dst_path: String, dst_index: i32,
        target_owner: String, target_path: String, target_index: i32,
        mapping_type: DriverMappingType,
    },
    ContextUpdateAnimFlag,
    DegRelationsTagUpdate,
    DegIdTagUpdate { owner: String, flags: &'static str },
    EventNotifier { notifier: &'static str },
}

/// Property button under the mouse (stand-in query result).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TargetButton {
    pub owner_id: String,
    pub path: Option<String>,
    pub index: i32,
}

#[derive(Clone, Debug)]
pub struct DriverDropper {
    pub owner_id: String,
    pub prop: String,
    pub dst_path: Option<String>,
    pub index: i32,
    pub is_undo: bool,
    pub actions: Vec<DriverAction>,
}

impl DriverDropper {
    /// Init fails without a driver-editable, not-already-driven property.
    pub fn init(owner_id: &str, prop: &str, dst_path: Option<String>, index: i32,
                driver_editable: bool, already_driven: bool, is_undo: bool) -> Option<Self> {
        if prop.is_empty() || !driver_editable || already_driven {
            return None;
        }
        Some(Self { owner_id: owner_id.into(), prop: prop.into(), dst_path,
                    index, is_undo, actions: Vec::new() })
    }
    /// Create driver(s) from the sampled target; returns success.
    pub fn sample(&mut self, target: Option<&TargetButton>,
                  mapping_type: DriverMappingType, driver_creation_succeeds: bool) -> bool {
        let Some(target) = target else { return false };
        let (Some(target_path), Some(dst_path)) = (&target.path, &self.dst_path) else {
            return false;
        };
        if !driver_creation_succeeds { return false; }
        self.actions.push(DriverAction::AddDriverWithTarget {
            dst_owner: self.owner_id.clone(), dst_path: dst_path.clone(),
            dst_index: self.index, target_owner: target.owner_id.clone(),
            target_path: target_path.clone(), target_index: target.index, mapping_type });
        self.actions.push(DriverAction::ContextUpdateAnimFlag);
        self.actions.push(DriverAction::DegRelationsTagUpdate);
        self.actions.push(DriverAction::DegIdTagUpdate {
            owner: self.owner_id.clone(), flags: "ID_RECALC_TRANSFORM | ID_RECALC_GEOMETRY" });
        self.actions.push(DriverAction::EventNotifier { notifier: "NC_ANIMATION | ND_FCURVES_ORDER" });
        true
    }
    pub fn invoke(&mut self) -> OperatorStatus {
        self.actions.push(DriverAction::CursorModalSetEyedropper);
        self.actions.push(DriverAction::AddModalHandler);
        OperatorStatus::RunningModal
    }
    fn exit(&mut self) {
        self.actions.push(DriverAction::CursorModalRestore);
    }
    pub fn cancel(&mut self) { self.exit(); }
    pub fn modal(&mut self, modal_value: Option<i32>, target: Option<&TargetButton>,
                 mapping_type: DriverMappingType) -> OperatorStatus {
        match modal_value {
            Some(1) => { self.cancel(); OperatorStatus::Cancelled }
            Some(2) => {
                self.sample(target, mapping_type, true);
                self.exit();
                // Could support finished & undo-skip (upstream).
                if self.is_undo { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
            }
            _ => OperatorStatus::RunningModal,
        }
    }
    pub fn exec(&mut self, target: Option<&TargetButton>,
                mapping_type: DriverMappingType) -> OperatorStatus {
        if self.sample(target, mapping_type, true) { OperatorStatus::Finished }
        else { OperatorStatus::Cancelled }
    }
}

pub fn driverdropper_poll(has_active_property_button: bool) -> bool {
    has_active_property_button
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub invoke: &'static str, pub modal: &'static str, pub cancel: &'static str,
    pub exec: &'static str, pub poll: &'static str, pub flag: &'static str,
    pub properties: &'static [(&'static str, &'static str)],
}
pub fn operator_type() -> OperatorType {
    OperatorType { name: "Eyedropper Driver", idname: "UI_OT_eyedropper_driver",
        description: "Pick a property to use as a driver target",
        invoke: "driverdropper_invoke", modal: "driverdropper_modal",
        cancel: "driverdropper_cancel", exec: "driverdropper_exec",
        poll: "driverdropper_poll",
        flag: "OPTYPE_UNDO | OPTYPE_BLOCKING | OPTYPE_INTERNAL",
        properties: &[("mapping_type", "enum: prop_driver_create_mapping_types")] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_validation() {
        assert!(DriverDropper::init("Cube", "location", Some("location".into()), 0,
                                    true, true, true).is_none());
        assert!(DriverDropper::init("Cube", "location", Some("location".into()), 0,
                                    false, false, true).is_none());
        assert!(DriverDropper::init("Cube", "location", Some("location".into()), 0,
                                    true, false, true).is_some());
    }
    #[test]
    fn sample_creates_driver_and_updates() {
        let mut d = DriverDropper::init("Cube", "location",
            Some("location".into()), 2, true, false, true).unwrap();
        d.invoke();
        let target = TargetButton { owner_id: "Empty".into(),
            path: Some("location".into()), index: 0 };
        assert_eq!(d.modal(Some(2), Some(&target), DriverMappingType::Single),
                   OperatorStatus::Finished);
        assert!(d.actions.iter().any(|a| matches!(a,
            DriverAction::AddDriverWithTarget { dst_index: 2, .. })));
        assert!(d.actions.iter().any(|a| matches!(a, DriverAction::DegRelationsTagUpdate)));
        // No target / no path: no driver.
        let mut d2 = DriverDropper::init("Cube", "location", None, 0, true, false, false).unwrap();
        assert!(!d2.sample(Some(&target), DriverMappingType::Average, true));
        assert_eq!(DriverMappingType::from_i32(1), Some(DriverMappingType::Average));
    }
}
