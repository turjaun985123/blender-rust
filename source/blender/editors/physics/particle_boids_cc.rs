//! Rust mirror of `source/blender/editors/physics/particle_boids.cc`:
//! boid rule/state list operators over stand-in particle-system types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/particle_boids.cc";
pub const ORIGINAL_LINES: u32 = 361;
pub const STATUS: &str =
    "written-partial: DNA BoidState/BoidRule allocation, RNA enum items and context poll replaced by stand-ins";

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub props: &'static [&'static str],
}
const REG_UNDO: &[&str] = &["OPTYPE_REGISTER", "OPTYPE_UNDO"];
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Add Boid Rule", idname: "BOID_OT_rule_add", description: "Add a boid rule to the current boid state", flags: REG_UNDO, props: &["type"] },
    OperatorDef { name: "Remove Boid Rule", idname: "BOID_OT_rule_del", description: "Delete current boid rule", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Move Up Boid Rule", idname: "BOID_OT_rule_move_up", description: "Move boid rule up in the list", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Move Down Boid Rule", idname: "BOID_OT_rule_move_down", description: "Move boid rule down in the list", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Add Boid State", idname: "BOID_OT_state_add", description: "Add a boid state to the particle system", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Remove Boid State", idname: "BOID_OT_state_del", description: "Delete current boid state", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Move Up Boid State", idname: "BOID_OT_state_move_up", description: "Move boid state up in the list", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Move Down Boid State", idname: "BOID_OT_state_move_down", description: "Move boid state down in the list", flags: REG_UNDO, props: &[] },
];

/// Boid rule kinds (`rna_enum_boidrule_type_items` identifiers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoidRuleType {
    Goal, Avoid, AvoidCollision, Separate, Flock, FollowLeader, AverageSpeed, Fight,
}
impl BoidRuleType {
    pub const ALL: &[(Self, &'static str, &'static str)] = &[
        (Self::Goal, "GOAL", "Goal"),
        (Self::Avoid, "AVOID", "Avoid"),
        (Self::AvoidCollision, "AVOID_COLLISION", "Avoid Collision"),
        (Self::Separate, "SEPARATE", "Separate"),
        (Self::Flock, "FLOCK", "Flock"),
        (Self::FollowLeader, "FOLLOW_LEADER", "Follow Leader"),
        (Self::AverageSpeed, "AVERAGE_SPEED", "Average Speed"),
        (Self::Fight, "FIGHT", "Fight"),
    ];
    pub fn from_identifier(id: &str) -> Option<Self> {
        Self::ALL.iter().find(|(_, i, _)| *i == id).map(|(t, _, _)| *t)
    }
    pub fn label(self) -> &'static str {
        Self::ALL.iter().find(|(t, _, _)| *t == self).map_or("Rule", |(_, _, l)| l)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoidRule {
    pub rule_type: BoidRuleType,
    pub name: String,
    pub flag: u32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BoidState {
    pub name: String,
    pub rules: Vec<BoidRule>,
    /// 0-based active rule (upstream `act_rule` is 1-based, 0 = none).
    pub active_rule: Option<usize>,
}
impl Default for BoidState {
    fn default() -> Self {
        Self { name: "State".into(), rules: Vec::new(), active_rule: None }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoidData {
    pub states: Vec<BoidState>,
    pub active_state: Option<usize>,
}

fn move_item<T>(items: &mut [T], index: usize, delta: isize) -> Option<usize> {
    let target = index.checked_add_signed(delta)?;
    if target >= items.len() {
        return None;
    }
    items.swap(index, target);
    Some(target)
}
fn clamp_active(active: Option<usize>, len: usize) -> Option<usize> {
    match (active, len) {
        (_, 0) => None,
        (Some(i), n) => Some(i.min(n - 1)),
        (None, _) => None,
    }
}

impl BoidData {
    pub fn active_state_mut(&mut self) -> Option<&mut BoidState> {
        self.active_state.and_then(move |i| self.states.get_mut(i))
    }
    pub fn rule_add(&mut self, rule_type: BoidRuleType) -> bool {
        let Some(state) = self.active_state_mut() else { return false };
        state.rules.push(BoidRule { rule_type, name: rule_type.label().to_string(), flag: 0 });
        state.active_rule = Some(state.rules.len() - 1);
        true
    }
    pub fn rule_del(&mut self) -> bool {
        let Some(state) = self.active_state_mut() else { return false };
        let Some(idx) = state.active_rule.filter(|&i| i < state.rules.len()) else { return false };
        state.rules.remove(idx);
        state.active_rule = clamp_active(Some(idx), state.rules.len());
        true
    }
    pub fn rule_move(&mut self, delta: isize) -> bool {
        let Some(state) = self.active_state_mut() else { return false };
        let Some(idx) = state.active_rule else { return false };
        match move_item(&mut state.rules, idx, delta) {
            Some(new) => { state.active_rule = Some(new); true }
            None => false,
        }
    }
    pub fn rule_move_up(&mut self) -> bool { self.rule_move(-1) }
    pub fn rule_move_down(&mut self) -> bool { self.rule_move(1) }

    pub fn state_add(&mut self) -> bool {
        let mut state = BoidState::default();
        if !self.states.is_empty() {
            state.name = format!("State.{:03}", self.states.len());
        }
        self.states.push(state);
        self.active_state = Some(self.states.len() - 1);
        true
    }
    pub fn state_del(&mut self) -> bool {
        let Some(idx) = self.active_state.filter(|&i| i < self.states.len()) else { return false };
        self.states.remove(idx);
        self.active_state = clamp_active(Some(idx), self.states.len());
        true
    }
    pub fn state_move(&mut self, delta: isize) -> bool {
        let Some(idx) = self.active_state else { return false };
        match move_item(&mut self.states, idx, delta) {
            Some(new) => { self.active_state = Some(new); true }
            None => false,
        }
    }
    pub fn state_move_up(&mut self) -> bool { self.state_move(-1) }
    pub fn state_move_down(&mut self) -> bool { self.state_move(1) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rule_lifecycle() {
        let mut b = BoidData::default();
        assert!(!b.rule_add(BoidRuleType::Flock));
        assert!(b.state_add());
        assert!(b.rule_add(BoidRuleType::Goal));
        assert!(b.rule_add(BoidRuleType::Flock));
        assert!(b.rule_move_up());
        assert_eq!(b.states[0].rules[0].rule_type, BoidRuleType::Flock);
        assert!(!b.rule_move_up());
        assert!(b.rule_del());
        assert_eq!(b.states[0].rules.len(), 1);
    }
    #[test]
    fn state_lifecycle() {
        let mut b = BoidData::default();
        b.state_add();
        b.state_add();
        assert_eq!(b.active_state, Some(1));
        assert!(b.state_move_up());
        assert_eq!(b.active_state, Some(0));
        assert!(b.state_del());
        assert_eq!(b.states.len(), 1);
        assert_eq!(BoidRuleType::from_identifier("FOLLOW_LEADER"), Some(BoidRuleType::FollowLeader));
    }
}
