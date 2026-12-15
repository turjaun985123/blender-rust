// RNA definitions and accessors for boid rules, states and settings.
// Self-contained port: local stand-in types replace the real RNA runtime.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_boid.cc";
pub const ORIGINAL_LINES: usize = 711;
pub const STATUS: &str = "written-partial: depsgraph tagging, window notifiers and particle-system recalc flags are returned as update kinds instead of applied; object pointers are names";

/// One RNA struct definition registered by this file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructDef { pub name: &'static str, pub base: &'static str }
/// One RNA property (or function/parameter) definition. Range, soft-range and
/// default keep the source expression text so constants such as FLT_MAX stay exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropDef {
    pub struct_name: &'static str, pub kind: &'static str,
    pub identifier: &'static str, pub label: &'static str,
    pub description: &'static str, pub sdna: &'static str,
    pub range: &'static str, pub soft_range: &'static str,
    pub default_value: &'static str, pub update: &'static str,
    pub items: &'static str, pub struct_type: &'static str,
    pub funcs: &'static str, pub editable: bool,
}
/// One enum item; `icon` keeps the symbolic icon name ("" when none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32, pub identifier: &'static str, pub icon: &'static str,
    pub name: &'static str, pub description: &'static str,
}
pub fn property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES.iter().find(|p| p.struct_name == struct_name && p.identifier == identifier)
}
pub fn properties_of<'a>(struct_name: &'a str) -> impl Iterator<Item = &'static PropDef> + 'a {
    PROPERTIES.iter().filter(move |p| p.struct_name == struct_name)
}
pub fn enum_by_identifier<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}
pub fn enum_by_value<'a>(items: &'a [EnumItem], value: i32) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.value == value)
}
/// Escape a name the way RNA path building does for quoted keys.
pub fn escape_path_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '\\' || c == '"' { out.push('\\'); }
        out.push(c);
    }
    out
}

pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "BoidRuleGoal", base: "BoidRule" },
    StructDef { name: "BoidRuleAvoid", base: "BoidRule" },
    StructDef { name: "BoidRuleAvoidCollision", base: "BoidRule" },
    StructDef { name: "BoidRuleFollowLeader", base: "BoidRule" },
    StructDef { name: "BoidRuleAverageSpeed", base: "BoidRule" },
    StructDef { name: "BoidRuleFight", base: "BoidRule" },
    StructDef { name: "BoidRule", base: "" },
    StructDef { name: "BoidState", base: "" },
    StructDef { name: "BoidSettings", base: "" },
];
pub const PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "BoidRuleGoal", kind: "pointer", identifier: "object", label: "Object", description: "Goal object", sdna: "ob", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset_deps", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleGoal", kind: "bool", identifier: "use_predict", label: "Predict", description: "Predict target movement", sdna: "options", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleAvoid", kind: "pointer", identifier: "object", label: "Object", description: "Object to avoid", sdna: "ob", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset_deps", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleAvoid", kind: "bool", identifier: "use_predict", label: "Predict", description: "Predict target movement", sdna: "options", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleAvoid", kind: "float", identifier: "fear_factor", label: "Fear Factor", description: "Avoid object if danger from it is above this threshold", sdna: "", range: "0.0f, 100.0f", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleAvoidCollision", kind: "bool", identifier: "use_avoid", label: "Boids", description: "Avoid collision with other boids", sdna: "options", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleAvoidCollision", kind: "bool", identifier: "use_avoid_collision", label: "Deflectors", description: "Avoid collision with deflector objects", sdna: "options", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleAvoidCollision", kind: "float", identifier: "look_ahead", label: "Look Ahead", description: "Time to look ahead in seconds", sdna: "", range: "0.0f, 100.0f", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleFollowLeader", kind: "pointer", identifier: "object", label: "Object", description: "Follow this object instead of a boid", sdna: "ob", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset_deps", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleFollowLeader", kind: "float", identifier: "distance", label: "Distance", description: "Distance behind leader to follow", sdna: "", range: "0.0f, 100.0f", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleFollowLeader", kind: "int", identifier: "queue_count", label: "Queue Size", description: "How many boids in a line", sdna: "queue_size", range: "0.0f, 100.0f", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleFollowLeader", kind: "bool", identifier: "use_line", label: "Line", description: "Follow leader in a line", sdna: "options", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleAverageSpeed", kind: "float", identifier: "wander", label: "Wander", description: "How fast velocity's direction is randomized", sdna: "", range: "0.0f, 1.0f", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleAverageSpeed", kind: "float", identifier: "level", label: "Level", description: "How much velocity's z-component is kept constant", sdna: "", range: "0.0f, 1.0f", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleAverageSpeed", kind: "float", identifier: "speed", label: "Speed", description: "Percentage of maximum speed", sdna: "", range: "0.0f, 1.0f", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleFight", kind: "float", identifier: "distance", label: "Fight Distance", description: "Attack boids at max this distance", sdna: "", range: "0.0f, 100.0f", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRuleFight", kind: "float", identifier: "flee_distance", label: "Flee Distance", description: "Flee to this distance", sdna: "", range: "0.0f, 100.0f", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRule", kind: "string", identifier: "name", label: "Name", description: "Boid rule name", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRule", kind: "enum", identifier: "type", label: "Type", description: "", sdna: "type", range: "", soft_range: "", default_value: "", update: "", items: "rna_enum_boidrule_type_items", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "BoidRule", kind: "bool", identifier: "use_in_air", label: "In Air", description: "Use rule when boid is flying", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidRule", kind: "bool", identifier: "use_on_land", label: "On Land", description: "Use rule when boid is on land", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidState", kind: "string", identifier: "name", label: "Name", description: "Boid state name", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidState", kind: "enum", identifier: "ruleset_type", label: "Rule Evaluation", description: "How the rules in the list are evaluated", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "boidruleset_type_items", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidState", kind: "collection", identifier: "rules", label: "Boid Rules", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoidRule", funcs: "", editable: true },
    PropDef { struct_name: "BoidState", kind: "pointer", identifier: "active_boid_rule", label: "Active Boid Rule", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoidRule", funcs: "rna_BoidState_active_boid_rule_get", editable: true },
    PropDef { struct_name: "BoidState", kind: "int", identifier: "active_boid_rule_index", label: "Active Boid Rule Index", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_BoidState_active_boid_rule_index_get,rna_BoidState_active_boid_rule_index_set,rna_BoidState_active_boid_rule_index_range", editable: true },
    PropDef { struct_name: "BoidState", kind: "float", identifier: "rule_fuzzy", label: "Rule Fuzziness", description: "", sdna: "rule_fuzziness", range: "0.0, 1.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidState", kind: "float", identifier: "volume", label: "Volume", description: "", sdna: "", range: "0.0, 100.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidState", kind: "float", identifier: "falloff", label: "Falloff", description: "", sdna: "", range: "0.0, 10.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "land_smooth", label: "Landing Smoothness", description: "How smoothly the boids land", sdna: "landing_smoothness", range: "0.0, 10.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "bank", label: "Banking", description: "Amount of rotation around velocity vector on turns", sdna: "banking", range: "0.0, 2.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "pitch", label: "Pitch", description: "Amount of rotation around side vector", sdna: "pitch", range: "0.0, 2.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "height", label: "Height", description: "Boid height relative to particle size", sdna: "", range: "0.0, 2.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "collection", identifier: "states", label: "Boid States", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoidState", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "pointer", identifier: "active_boid_state", label: "Active Boid Rule", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoidRule", funcs: "rna_BoidSettings_active_boid_state_get", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "int", identifier: "active_boid_state_index", label: "Active Boid State Index", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_BoidSettings_active_boid_state_index_get,rna_BoidSettings_active_boid_state_index_set,rna_BoidSettings_active_boid_state_index_range", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "health", label: "Health", description: "Initial boid health when born", sdna: "", range: "0.0, 100.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "strength", label: "Strength", description: "Maximum caused damage on attack per second", sdna: "", range: "0.0, 100.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "aggression", label: "Aggression", description: "Boid will fight this times stronger enemy", sdna: "", range: "0.0, 100.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "accuracy", label: "Accuracy", description: "Accuracy of attack", sdna: "", range: "0.0, 1.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "range", label: "Range", description: "Maximum distance from which a boid can attack", sdna: "", range: "0.0, 100.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "air_speed_min", label: "Min Air Speed", description: "Minimum speed in air (relative to maximum speed)", sdna: "air_min_speed", range: "0.0, 1.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "air_speed_max", label: "Max Air Speed", description: "Maximum speed in air", sdna: "air_max_speed", range: "0.0, 100.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "air_acc_max", label: "Max Air Acceleration", description: "Maximum acceleration in air (relative to maximum speed)", sdna: "air_max_acc", range: "0.0, 1.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "air_ave_max", label: "Max Air Angular Velocity", description: "Maximum angular velocity in air (relative to 180 degrees)", sdna: "air_max_ave", range: "0.0, 1.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "air_personal_space", label: "Air Personal Space", description: "Radius of boids personal space in air (% of particle size)", sdna: "", range: "0.0, 10.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "land_jump_speed", label: "Jump Speed", description: "Maximum speed for jumping", sdna: "", range: "0.0, 100.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "land_speed_max", label: "Max Land Speed", description: "Maximum speed on land", sdna: "land_max_speed", range: "0.0, 100.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "land_acc_max", label: "Max Land Acceleration", description: "Maximum acceleration on land (relative to maximum speed)", sdna: "land_max_acc", range: "0.0, 1.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "land_ave_max", label: "Max Land Angular Velocity", description: "Maximum angular velocity on land (relative to 180 degrees)", sdna: "land_max_ave", range: "0.0, 1.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "land_personal_space", label: "Land Personal Space", description: "Radius of boids personal space on land (% of particle size)", sdna: "", range: "0.0, 10.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "float", identifier: "land_stick_force", label: "Land Stick Force", description: "How strong a force must be to start effecting a boid on land", sdna: "", range: "0.0, 1000.0", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "bool", identifier: "use_flight", label: "Allow Flight", description: "Allow boids to move in air", sdna: "options", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "bool", identifier: "use_land", label: "Allow Land", description: "Allow boids to move on land", sdna: "options", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoidSettings", kind: "bool", identifier: "use_climb", label: "Allow Climbing", description: "Allow boids to climb goal objects", sdna: "options", range: "", soft_range: "", default_value: "", update: "rna_Boids_reset", items: "", struct_type: "", funcs: "", editable: true },
];

pub const BOIDRULE_CURRENT: i32 = 1 << 0;
pub const BOIDRULE_IN_AIR: i32 = 1 << 2;
pub const BOIDRULE_ON_LAND: i32 = 1 << 3;
pub const BOIDSTATE_CURRENT: i32 = 1;
pub const BRULE_GOAL_AVOID_PREDICT: i32 = 1 << 0;
pub const BRULE_ACOLL_WITH_BOIDS: i32 = 1 << 0;
pub const BRULE_ACOLL_WITH_DEFLECTORS: i32 = 1 << 1;
pub const BRULE_LEADER_IN_LINE: i32 = 1 << 0;
pub const BOID_ALLOW_FLIGHT: i32 = 1 << 0;
pub const BOID_ALLOW_LAND: i32 = 1 << 1;
pub const BOID_ALLOW_CLIMB: i32 = 1 << 2;
pub const RNA_ENUM_BOIDRULE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, identifier: "GOAL", icon: "", name: "Goal", description: "Go to assigned object or loudest assigned signal source" },
    EnumItem { value: 2, identifier: "AVOID", icon: "", name: "Avoid", description: "Get away from assigned object or loudest assigned signal source" },
    EnumItem { value: 3, identifier: "AVOID_COLLISION", icon: "", name: "Avoid Collision", description: "Maneuver to avoid collisions with other boids and deflector objects in near future" },
    EnumItem { value: 4, identifier: "SEPARATE", icon: "", name: "Separate", description: "Keep from going through other boids" },
    EnumItem { value: 5, identifier: "FLOCK", icon: "", name: "Flock", description: "Move to center of neighbors and match their velocity" },
    EnumItem { value: 6, identifier: "FOLLOW_LEADER", icon: "", name: "Follow Leader", description: "Follow a boid or assigned object" },
    EnumItem { value: 7, identifier: "AVERAGE_SPEED", icon: "", name: "Average Speed", description: "Maintain speed, flight level or wander" },
    EnumItem { value: 8, identifier: "FIGHT", icon: "", name: "Fight", description: "Go to closest enemy and attack when in range" },
];
pub const BOIDRULESET_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "FUZZY", icon: "", name: "Fuzzy", description: "Rules are gone through top to bottom (only the first rule which effect is above fuzziness threshold is evaluated)" },
    EnumItem { value: 1, identifier: "RANDOM", icon: "", name: "Random", description: "A random rule is selected for each boid" },
    EnumItem { value: 2, identifier: "AVERAGE", icon: "", name: "Average", description: "All rules are averaged" },
];
/// What an update callback must do in the real runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoidUpdate { Reset, ResetDeps }
pub fn rna_boids_reset() -> BoidUpdate { BoidUpdate::Reset }
pub fn rna_boids_reset_deps() -> BoidUpdate { BoidUpdate::ResetDeps }
pub fn rna_boid_rule_refine(rule_type: i32) -> &'static str {
    match rule_type {
        1 => "BoidRuleGoal", 2 => "BoidRuleAvoid", 3 => "BoidRuleAvoidCollision",
        6 => "BoidRuleFollowLeader", 7 => "BoidRuleAverageSpeed", 8 => "BoidRuleFight",
        _ => "BoidRule",
    }
}
pub fn rna_boid_rule_path(name: &str) -> String {
    format!("rules[\"{}\"]", escape_path_name(name))
}
pub fn rna_boid_settings_path(owner_is_particle_settings: bool, is_owner_boids: bool) -> Option<&'static str> {
    if owner_is_particle_settings && is_owner_boids { Some("boids") } else { None }
}
fn set_flag(flags: &mut i32, bit: i32, v: bool) {
    if v { *flags |= bit; } else { *flags &= !bit; }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoidRule {
    pub name: String, pub rule_type: i32, pub flag: i32,
    pub object: Option<String>, pub options: i32,
    pub fear_factor: f32, pub look_ahead: f32, pub distance: f32,
    pub queue_size: i32, pub wander: f32, pub level: f32, pub speed: f32,
    pub flee_distance: f32,
}
impl BoidRule {
    pub fn use_in_air(&self) -> bool { self.flag & BOIDRULE_IN_AIR != 0 }
    pub fn set_use_in_air(&mut self, v: bool) { set_flag(&mut self.flag, BOIDRULE_IN_AIR, v); }
    pub fn use_on_land(&self) -> bool { self.flag & BOIDRULE_ON_LAND != 0 }
    pub fn set_use_on_land(&mut self, v: bool) { set_flag(&mut self.flag, BOIDRULE_ON_LAND, v); }
    pub fn use_predict(&self) -> bool { self.options & BRULE_GOAL_AVOID_PREDICT != 0 }
    pub fn set_use_predict(&mut self, v: bool) { set_flag(&mut self.options, BRULE_GOAL_AVOID_PREDICT, v); }
    pub fn use_avoid(&self) -> bool { self.options & BRULE_ACOLL_WITH_BOIDS != 0 }
    pub fn set_use_avoid(&mut self, v: bool) { set_flag(&mut self.options, BRULE_ACOLL_WITH_BOIDS, v); }
    pub fn use_avoid_collision(&self) -> bool { self.options & BRULE_ACOLL_WITH_DEFLECTORS != 0 }
    pub fn set_use_avoid_collision(&mut self, v: bool) { set_flag(&mut self.options, BRULE_ACOLL_WITH_DEFLECTORS, v); }
    pub fn use_line(&self) -> bool { self.options & BRULE_LEADER_IN_LINE != 0 }
    pub fn set_use_line(&mut self, v: bool) { set_flag(&mut self.options, BRULE_LEADER_IN_LINE, v); }
    pub fn set_float_clamped(&mut self, identifier: &str, value: f32) -> bool {
        let slot = match identifier {
            "fear_factor" => &mut self.fear_factor, "look_ahead" => &mut self.look_ahead,
            "distance" => &mut self.distance, "wander" => &mut self.wander,
            "level" => &mut self.level, "speed" => &mut self.speed,
            "flee_distance" => &mut self.flee_distance, _ => return false,
        };
        let max = if matches!(identifier, "wander" | "level" | "speed") { 1.0 } else { 100.0 };
        *slot = value.clamp(0.0, max);
        true
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoidState {
    pub name: String, pub ruleset_type: i32, pub flag: i32,
    pub rules: Vec<BoidRule>, pub rule_fuzziness: f32, pub volume: f32, pub falloff: f32,
}
impl BoidState {
    pub fn active_boid_rule(&self) -> Option<&BoidRule> {
        self.rules.iter().find(|r| r.flag & BOIDRULE_CURRENT != 0)
    }
    pub fn active_boid_rule_index(&self) -> i32 {
        self.rules.iter().position(|r| r.flag & BOIDRULE_CURRENT != 0).map(|i| i as i32).unwrap_or(0)
    }
    pub fn active_boid_rule_index_range(&self) -> (i32, i32) {
        (0, (self.rules.len() as i32 - 1).max(0))
    }
    pub fn set_active_boid_rule_index(&mut self, value: i32) {
        for (i, r) in self.rules.iter_mut().enumerate() {
            set_flag(&mut r.flag, BOIDRULE_CURRENT, i as i32 == value);
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoidSettings {
    pub landing_smoothness: f32, pub banking: f32, pub pitch: f32, pub height: f32,
    pub states: Vec<BoidState>,
    pub health: f32, pub strength: f32, pub aggression: f32, pub accuracy: f32, pub range: f32,
    pub air_min_speed: f32, pub air_max_speed: f32, pub air_max_acc: f32, pub air_max_ave: f32,
    pub air_personal_space: f32, pub land_jump_speed: f32, pub land_max_speed: f32,
    pub land_max_acc: f32, pub land_max_ave: f32, pub land_personal_space: f32,
    pub land_stick_force: f32, pub options: i32,
}
impl BoidSettings {
    pub fn active_boid_state(&self) -> Option<&BoidState> {
        self.states.iter().find(|s| s.flag & BOIDSTATE_CURRENT != 0)
    }
    pub fn active_boid_state_index(&self) -> i32 {
        self.states.iter().position(|s| s.flag & BOIDSTATE_CURRENT != 0).map(|i| i as i32).unwrap_or(0)
    }
    pub fn active_boid_state_index_range(&self) -> (i32, i32) {
        (0, (self.states.len() as i32 - 1).max(0))
    }
    pub fn set_active_boid_state_index(&mut self, value: i32) {
        for (i, s) in self.states.iter_mut().enumerate() {
            set_flag(&mut s.flag, BOIDSTATE_CURRENT, i as i32 == value);
        }
    }
    pub fn use_flight(&self) -> bool { self.options & BOID_ALLOW_FLIGHT != 0 }
    pub fn set_use_flight(&mut self, v: bool) { set_flag(&mut self.options, BOID_ALLOW_FLIGHT, v); }
    pub fn use_land(&self) -> bool { self.options & BOID_ALLOW_LAND != 0 }
    pub fn set_use_land(&mut self, v: bool) { set_flag(&mut self.options, BOID_ALLOW_LAND, v); }
    pub fn use_climb(&self) -> bool { self.options & BOID_ALLOW_CLIMB != 0 }
    pub fn set_use_climb(&mut self, v: bool) { set_flag(&mut self.options, BOID_ALLOW_CLIMB, v); }
    pub fn float_range(identifier: &str) -> Option<(f32, f32)> {
        Some(match identifier {
            "land_smooth" | "air_personal_space" | "land_personal_space" => (0.0, 10.0),
            "bank" | "pitch" | "height" => (0.0, 2.0),
            "accuracy" | "air_speed_min" | "air_acc_max" | "air_ave_max" | "land_acc_max"
            | "land_ave_max" => (0.0, 1.0),
            "land_stick_force" => (0.0, 1000.0),
            "health" | "strength" | "aggression" | "range" | "air_speed_max"
            | "land_jump_speed" | "land_speed_max" => (0.0, 100.0),
            _ => return None,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refine_and_enums() {
        assert_eq!(rna_boid_rule_refine(1), "BoidRuleGoal");
        assert_eq!(rna_boid_rule_refine(4), "BoidRule");
        assert_eq!(enum_by_identifier(RNA_ENUM_BOIDRULE_TYPE_ITEMS, "FIGHT").unwrap().value, 8);
    }
    #[test]
    fn active_rule_and_state() {
        let mut st = BoidState::default();
        st.rules = vec![BoidRule::default(), BoidRule::default()];
        st.set_active_boid_rule_index(1);
        assert_eq!(st.active_boid_rule_index(), 1);
        assert_eq!(st.active_boid_rule_index_range(), (0, 1));
        let mut bs = BoidSettings::default();
        bs.states = vec![BoidState::default()];
        bs.set_active_boid_state_index(0);
        assert!(bs.active_boid_state().is_some());
        bs.set_use_flight(true);
        assert!(bs.use_flight() && !bs.use_land());
    }
    #[test]
    fn property_table() {
        let p = property("BoidSettings", "land_stick_force").unwrap();
        assert_eq!(p.range, "0.0, 1000.0");
        assert_eq!(p.update, "rna_Boids_reset");
        assert_eq!(rna_boid_rule_path("a\"b"), "rules[\"a\\\"b\"]");
    }
}

