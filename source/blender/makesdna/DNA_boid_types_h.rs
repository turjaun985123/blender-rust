// Rust port of `source/blender/makesdna/DNA_boid_types.h` (Blender makesdna DNA definitions).
//
// Data definitions only: struct field order, names, types, padding fields,
// default values and enum/flag values follow the original so layouts stay
// .blend-compatible on 64-bit. Pointers become owning `Option<Box<T>>`
// handles (raw pointers for `void *` / `char *`); flag enums with bitwise
// operators become transparent wrapper structs so combinations are valid
// values. Neighbour types used by value are duplicated locally; pointer-only
// neighbours are opaque handles. C++ defaulted copy/constructors from
// DNA_DEFINE_CXX_METHODS are covered by `Default`/`Clone` derives/impls.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_boid_types.h";
pub const ORIGINAL_LINES: usize = 173;
pub const STATUS: &str = "written";


pub const BRULE_LEADER_IN_LINE: i32 = 1;
pub const BOIDSTATE_CURRENT: i32 = 1;

/// Doubly-linked list head (first/last), as stored in .blend files.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: *mut T,
}
impl<T> Default for ListBaseT<T> {
    fn default() -> Self { Self { first: None, last: core::ptr::null_mut() } }
}
impl<T: Clone> Clone for ListBaseT<T> {
    fn clone(&self) -> Self { Self { first: self.first.clone(), last: self.last } }
}
impl<T> ListBaseT<T> {
    pub fn is_empty(&self) -> bool { self.first.is_none() }
}

/// Opaque handle types: only ever referenced through pointers in
/// this file, so no layout is duplicated for them here.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Object { pub _opaque: [u8; 0] }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBoidRuleType {
    eBoidRuleType_None = 0,
    eBoidRuleType_Goal = 1,
    eBoidRuleType_Avoid = 2,
    eBoidRuleType_AvoidCollision = 3,
    eBoidRuleType_Separate = 4,
    eBoidRuleType_Flock = 5,
    eBoidRuleType_FollowLeader = 6,
    eBoidRuleType_AverageSpeed = 7,
    eBoidRuleType_Fight = 8,
}
impl Default for eBoidRuleType { fn default() -> Self { Self::eBoidRuleType_None } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBoidRule_Flag(pub i32);
impl eBoidRule_Flag {
    pub const BOIDRULE_CURRENT: Self = Self(1);
    pub const BOIDRULE_IN_AIR: Self = Self(4);
    pub const BOIDRULE_ON_LAND: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBoidRule_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBoidRule_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBoidRule_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBoidRule_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBoidRule_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBoidRule_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBoidRuleGoalAvoid_Option(pub i32);
impl eBoidRuleGoalAvoid_Option {
    pub const BRULE_GOAL_AVOID_PREDICT: Self = Self(1);
    pub const BRULE_GOAL_AVOID_ARRIVE: Self = Self(2);
    pub const BRULE_GOAL_AVOID_SIGNAL: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBoidRuleGoalAvoid_Option { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBoidRuleGoalAvoid_Option { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBoidRuleGoalAvoid_Option { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBoidRuleGoalAvoid_Option { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBoidRuleGoalAvoid_Option { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBoidRuleGoalAvoid_Option { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBoidRuleAvoidCollision_Option(pub i32);
impl eBoidRuleAvoidCollision_Option {
    pub const BRULE_ACOLL_WITH_BOIDS: Self = Self(1);
    pub const BRULE_ACOLL_WITH_DEFLECTORS: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBoidRuleAvoidCollision_Option { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBoidRuleAvoidCollision_Option { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBoidRuleAvoidCollision_Option { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBoidRuleAvoidCollision_Option { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBoidRuleAvoidCollision_Option { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBoidRuleAvoidCollision_Option { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eBoidMode {
    eBoidMode_InAir = 0,
    eBoidMode_OnLand = 1,
    eBoidMode_Climbing = 2,
    eBoidMode_Falling = 3,
    eBoidMode_Liftoff = 4,
}
impl Default for eBoidMode { fn default() -> Self { Self::eBoidMode_InAir } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eBoidRulesetType {
    eBoidRulesetType_Fuzzy = 0,
    eBoidRulesetType_Random = 1,
    eBoidRulesetType_Average = 2,
}
impl Default for eBoidRulesetType { fn default() -> Self { Self::eBoidRulesetType_Fuzzy } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBoid_Option(pub i32);
impl eBoid_Option {
    pub const BOID_ALLOW_FLIGHT: Self = Self(1);
    pub const BOID_ALLOW_LAND: Self = Self(2);
    pub const BOID_ALLOW_CLIMB: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBoid_Option { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBoid_Option { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBoid_Option { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBoid_Option { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBoid_Option { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBoid_Option { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoidRule {
    pub next: Option<Box<BoidRule>>,
    pub prev: Option<Box<BoidRule>>,
    pub r#type: eBoidRuleType,
    pub flag: eBoidRule_Flag,
    pub name: [u8; 32],
}
impl Default for BoidRule {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            r#type: eBoidRuleType::eBoidRuleType_None,
            flag: eBoidRule_Flag(0),
            name: Default::default(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoidRuleGoalAvoid {
    pub rule: BoidRule,
    pub ob: Option<Box<Object>>,
    pub options: eBoidRuleGoalAvoid_Option,
    pub fear_factor: f32,
    pub signal_id: i32,
    pub channels: i32,
}
impl Default for BoidRuleGoalAvoid {
    fn default() -> Self {
        Self {
            rule: Default::default(),
            ob: None,
            options: eBoidRuleGoalAvoid_Option(0),
            fear_factor: 0.0,
            signal_id: 0,
            channels: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoidRuleAvoidCollision {
    pub rule: BoidRule,
    pub options: eBoidRuleAvoidCollision_Option,
    pub look_ahead: f32,
}
impl Default for BoidRuleAvoidCollision {
    fn default() -> Self {
        Self {
            rule: Default::default(),
            options: eBoidRuleAvoidCollision_Option(0),
            look_ahead: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoidRuleFollowLeader {
    pub rule: BoidRule,
    pub ob: Option<Box<Object>>,
    pub loc: [f32; 3],
    pub oloc: [f32; 3],
    pub cfra: f32,
    pub distance: f32,
    pub options: eBoidRuleGoalAvoid_Option,
    pub queue_size: i32,
}
impl Default for BoidRuleFollowLeader {
    fn default() -> Self {
        Self {
            rule: Default::default(),
            ob: None,
            loc: core::array::from_fn(|_| 0.0),
            oloc: core::array::from_fn(|_| 0.0),
            cfra: 0.0,
            distance: 0.0,
            options: eBoidRuleGoalAvoid_Option(0),
            queue_size: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoidRuleAverageSpeed {
    pub rule: BoidRule,
    pub wander: f32,
    pub level: f32,
    pub speed: f32,
    pub _pad0: [u8; 4],
}
impl Default for BoidRuleAverageSpeed {
    fn default() -> Self {
        Self {
            rule: Default::default(),
            wander: 0.0,
            level: 0.0,
            speed: 0.0,
            _pad0: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoidRuleFight {
    pub rule: BoidRule,
    pub distance: f32,
    pub flee_distance: f32,
}
impl Default for BoidRuleFight {
    fn default() -> Self {
        Self {
            rule: Default::default(),
            distance: 0.0,
            flee_distance: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoidData {
    pub health: f32,
    pub acc: [f32; 3],
    pub state_id: i16,
    pub mode: eBoidMode,
}
impl Default for BoidData {
    fn default() -> Self {
        Self {
            health: 0.0,
            acc: core::array::from_fn(|_| 0.0),
            state_id: 0,
            mode: eBoidMode::eBoidMode_InAir,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct BoidState {
    pub next: Option<Box<BoidState>>,
    pub prev: Option<Box<BoidState>>,
    pub rules: ListBaseT<BoidRule>,
    pub conditions: ListBaseT<core::ffi::c_void>,
    pub actions: ListBaseT<core::ffi::c_void>,
    pub name: [u8; 32],
    pub id: i32,
    pub flag: i32,
    pub ruleset_type: eBoidRulesetType,
    pub rule_fuzziness: f32,
    pub signal_id: i32,
    pub channels: i32,
    pub volume: f32,
    pub falloff: f32,
}
impl Default for BoidState {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            rules: ListBaseT::default(),
            conditions: ListBaseT::default(),
            actions: ListBaseT::default(),
            name: Default::default(),
            id: 0,
            flag: 0,
            ruleset_type: eBoidRulesetType::eBoidRulesetType_Fuzzy,
            rule_fuzziness: 0.0,
            signal_id: 0,
            channels: 0,
            volume: 0.0,
            falloff: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct BoidSettings {
    pub options: eBoid_Option,
    pub last_state_id: i32,
    pub landing_smoothness: f32,
    pub height: f32,
    pub banking: f32,
    pub pitch: f32,
    pub health: f32,
    pub aggression: f32,
    pub strength: f32,
    pub accuracy: f32,
    pub range: f32,
    pub air_min_speed: f32,
    pub air_max_speed: f32,
    pub air_max_acc: f32,
    pub air_max_ave: f32,
    pub air_personal_space: f32,
    pub land_jump_speed: f32,
    pub land_max_speed: f32,
    pub land_max_acc: f32,
    pub land_max_ave: f32,
    pub land_personal_space: f32,
    pub land_stick_force: f32,
    pub states: ListBaseT<BoidState>,
}
impl Default for BoidSettings {
    fn default() -> Self {
        Self {
            options: eBoid_Option(0),
            last_state_id: 0,
            landing_smoothness: 0.0,
            height: 0.0,
            banking: 0.0,
            pitch: 0.0,
            health: 0.0,
            aggression: 0.0,
            strength: 0.0,
            accuracy: 0.0,
            range: 0.0,
            air_min_speed: 0.0,
            air_max_speed: 0.0,
            air_max_acc: 0.0,
            air_max_ave: 0.0,
            air_personal_space: 0.0,
            land_jump_speed: 0.0,
            land_max_speed: 0.0,
            land_max_acc: 0.0,
            land_max_ave: 0.0,
            land_personal_space: 0.0,
            land_stick_force: 0.0,
            states: ListBaseT::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_eboidruletype_values() {
        assert_eq!(eBoidRuleType::eBoidRuleType_None as i64, 0);
        assert_eq!(eBoidRuleType::eBoidRuleType_Goal as i64, 1);
        assert_eq!(eBoidRuleType::eBoidRuleType_Avoid as i64, 2);
    }
    #[test] fn enum_eboidrule_flag_values() {
        assert_eq!(eBoidRule_Flag::BOIDRULE_CURRENT.bits(), 1);
        assert_eq!(eBoidRule_Flag::BOIDRULE_IN_AIR.bits(), 4);
        assert_eq!(eBoidRule_Flag::BOIDRULE_ON_LAND.bits(), 8);
    }
    #[test] fn enum_eboidrulegoalavoid_option_values() {
        assert_eq!(eBoidRuleGoalAvoid_Option::BRULE_GOAL_AVOID_PREDICT.bits(), 1);
        assert_eq!(eBoidRuleGoalAvoid_Option::BRULE_GOAL_AVOID_ARRIVE.bits(), 2);
        assert_eq!(eBoidRuleGoalAvoid_Option::BRULE_GOAL_AVOID_SIGNAL.bits(), 4);
    }
    #[test] fn enum_eboidruleavoidcollision_option_values() {
        assert_eq!(eBoidRuleAvoidCollision_Option::BRULE_ACOLL_WITH_BOIDS.bits(), 1);
        assert_eq!(eBoidRuleAvoidCollision_Option::BRULE_ACOLL_WITH_DEFLECTORS.bits(), 2);
    }
    #[test] fn enum_eboidmode_values() {
        assert_eq!(eBoidMode::eBoidMode_InAir as i64, 0);
        assert_eq!(eBoidMode::eBoidMode_OnLand as i64, 1);
        assert_eq!(eBoidMode::eBoidMode_Climbing as i64, 2);
    }
    #[test] fn enum_eboidrulesettype_values() {
        assert_eq!(eBoidRulesetType::eBoidRulesetType_Fuzzy as i64, 0);
        assert_eq!(eBoidRulesetType::eBoidRulesetType_Random as i64, 1);
        assert_eq!(eBoidRulesetType::eBoidRulesetType_Average as i64, 2);
    }
    #[test] fn enum_eboid_option_values() {
        assert_eq!(eBoid_Option::BOID_ALLOW_FLIGHT.bits(), 1);
        assert_eq!(eBoid_Option::BOID_ALLOW_LAND.bits(), 2);
        assert_eq!(eBoid_Option::BOID_ALLOW_CLIMB.bits(), 4);
    }
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<BoidRule>(), 56, "BoidRule");
        assert_eq!(core::mem::size_of::<BoidRuleGoalAvoid>(), 80, "BoidRuleGoalAvoid");
        assert_eq!(core::mem::size_of::<BoidRuleAvoidCollision>(), 64, "BoidRuleAvoidCollision");
        assert_eq!(core::mem::size_of::<BoidRuleFollowLeader>(), 104, "BoidRuleFollowLeader");
        assert_eq!(core::mem::size_of::<BoidRuleAverageSpeed>(), 72, "BoidRuleAverageSpeed");
        assert_eq!(core::mem::size_of::<BoidRuleFight>(), 64, "BoidRuleFight");
        assert_eq!(core::mem::size_of::<BoidData>(), 20, "BoidData");
        assert_eq!(core::mem::size_of::<BoidState>(), 128, "BoidState");
        assert_eq!(core::mem::size_of::<BoidSettings>(), 104, "BoidSettings");
    }
    #[test] fn struct_defaults() {
        assert_eq!(BoidRuleGoalAvoid::default().signal_id, 0);
        assert_eq!(BoidRuleFollowLeader::default().queue_size, 0);
        assert_eq!(BoidData::default().state_id, 0);
        assert_eq!(BoidState::default().id, 0);
        assert_eq!(BoidSettings::default().last_state_id, 0);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for BoidState {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), rules: self.rules.clone(), conditions: ListBaseT { first: None, last: self.conditions.last }, actions: ListBaseT { first: None, last: self.actions.last }, name: self.name.clone(), id: self.id.clone(), flag: self.flag.clone(), ruleset_type: self.ruleset_type.clone(), rule_fuzziness: self.rule_fuzziness.clone(), signal_id: self.signal_id.clone(), channels: self.channels.clone(), volume: self.volume.clone(), falloff: self.falloff.clone() }
    }
}
impl PartialEq for BoidState {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.rules == other.rules && (self.conditions.last == other.conditions.last && match (&self.conditions.first, &other.conditions.first) { (None, None) => true, (Some(a), Some(b)) => (&**a as *const core::ffi::c_void) == (&**b as *const core::ffi::c_void), _ => false }) && (self.actions.last == other.actions.last && match (&self.actions.first, &other.actions.first) { (None, None) => true, (Some(a), Some(b)) => (&**a as *const core::ffi::c_void) == (&**b as *const core::ffi::c_void), _ => false }) && self.name == other.name && self.id == other.id && self.flag == other.flag && self.ruleset_type == other.ruleset_type && self.rule_fuzziness == other.rule_fuzziness && self.signal_id == other.signal_id && self.channels == other.channels && self.volume == other.volume && self.falloff == other.falloff
    }
}
