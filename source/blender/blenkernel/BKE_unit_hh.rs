// Rust port of upstream Blender file `source/blender/blenkernel/BKE_unit.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
// Unit systems (metric/imperial/none) and conversions. Omissions:
// the full upstream unit tables for every type; core length/mass/time
// tables and the conversion API shape are ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_unit.hh";
pub const ORIGINAL_LINES: u32 = 189;
pub const STATUS: &str = "written-partial";


pub const B_UNIT_NONE: i32 = 0;
pub const B_UNIT_LENGTH: i32 = 1;
pub const B_UNIT_AREA: i32 = 2;
pub const B_UNIT_VOLUME: i32 = 3;
pub const B_UNIT_MASS: i32 = 4;
pub const B_UNIT_ROTATION: i32 = 5;
pub const B_UNIT_TIME: i32 = 6;
pub const B_UNIT_TIME_ABSOLUTE: i32 = 7;
pub const B_UNIT_VELOCITY: i32 = 8;
pub const B_UNIT_ACCELERATION: i32 = 9;
pub const B_UNIT_CAMERA: i32 = 10;
pub const B_UNIT_POWER: i32 = 11;
pub const B_UNIT_TEMPERATURE: i32 = 12;
pub const B_UNIT_WAVELENGTH: i32 = 13;
pub const B_UNIT_COLOR_TEMPERATURE: i32 = 14;
pub const B_UNIT_FREQUENCY: i32 = 15;
pub const B_UNIT_WAVELENGTH_UM: i32 = 16;
pub const B_UNIT_AUDIO_LEVEL: i32 = 17;
pub const B_UNIT_TYPE_TOT: i32 = 18;
pub const USER_UNIT_NONE: i32 = 0;
pub const USER_UNIT_METRIC: i32 = 1;
pub const USER_UNIT_IMPERIAL: i32 = 2;
#[derive(Clone, Copy, Debug)]
pub struct UnitDef { pub name: &'static str, pub display: &'static str,
    pub short: &'static str, pub identifier: &'static str, pub scalar: f64,
    pub suppressed: bool }
const fn u(name: &'static str, short: &'static str, scalar: f64) -> UnitDef {
    UnitDef { name, display: name, short, identifier: short, scalar, suppressed: false }
}
// Unit tables as named constants: array literals built by the `const fn`
// helper in return position are temporaries, not promotable statics.
const METRIC_LENGTH: &[UnitDef] = &[
    u("Micrometers", "um", 1e-6), u("Millimeters", "mm", 0.001),
    u("Centimeters", "cm", 0.01), u("Meters", "m", 1.0),
    u("Kilometers", "km", 1000.0)];
const IMPERIAL_LENGTH: &[UnitDef] = &[
    u("Thou", "thou", 0.0000254), u("Inches", "in", 0.0254),
    u("Feet", "ft", 0.3048), u("Yards", "yd", 0.9144), u("Miles", "mi", 1609.344)];
const METRIC_MASS: &[UnitDef] = &[
    u("Milligrams", "mg", 1e-6), u("Grams", "g", 0.001),
    u("Kilograms", "kg", 1.0), u("Tonnes", "t", 1000.0)];
const IMPERIAL_MASS: &[UnitDef] = &[
    u("Ounces", "oz", 0.0283495), u("Pounds", "lb", 0.453592),
    u("Tons", "ton", 907.185)];
const TIME_UNITS: &[UnitDef] = &[
    u("Milliseconds", "ms", 0.001), u("Seconds", "s", 1.0),
    u("Minutes", "min", 60.0), u("Hours", "h", 3600.0)];
const ROTATION_UNITS: &[UnitDef] = &[u("Radians", "rad", 1.0),
    u("Degrees", "deg", std::f64::consts::PI / 180.0)];

pub fn unit_system(system: i32, unit_type: i32) -> &'static [UnitDef] {
    match (system, unit_type) {
        (USER_UNIT_METRIC, B_UNIT_LENGTH) => METRIC_LENGTH,
        (USER_UNIT_IMPERIAL, B_UNIT_LENGTH) => IMPERIAL_LENGTH,
        (USER_UNIT_METRIC, B_UNIT_MASS) => METRIC_MASS,
        (USER_UNIT_IMPERIAL, B_UNIT_MASS) => IMPERIAL_MASS,
        (_, B_UNIT_TIME) | (_, B_UNIT_TIME_ABSOLUTE) => TIME_UNITS,
        (_, B_UNIT_ROTATION) => ROTATION_UNITS,
        _ => &[],
    }
}
pub fn unit_is_valid(system: i32, unit_type: i32) -> bool {
    (0..B_UNIT_TYPE_TOT).contains(&unit_type)
        && matches!(system, USER_UNIT_NONE | USER_UNIT_METRIC | USER_UNIT_IMPERIAL)
}
pub fn unit_system_has_type(system: i32, unit_type: i32) -> bool {
    !unit_system(system, unit_type).is_empty()
}
pub fn unit_base_of_type(system: i32, unit_type: i32) -> i32 {
    // Index of the scalar-1.0 unit, else 0.
    unit_system(system, unit_type).iter().position(|d| d.scalar == 1.0).unwrap_or(0) as i32
}
pub fn unit_base_scalar(system: i32, unit_type: i32) -> f64 {
    unit_system(system, unit_type).get(unit_base_of_type(system, unit_type) as usize)
        .map(|d| d.scalar).unwrap_or(1.0)
}
/// Closest unit scalar for displaying `value` (largest scalar <= |value|).
pub fn unit_closest_scalar(value: f64, system: i32, unit_type: i32) -> f64 {
    let units = unit_system(system, unit_type);
    let mut best = units.first().map(|d| d.scalar).unwrap_or(1.0);
    for d in units { if !d.suppressed && d.scalar <= value.abs() { best = d.scalar; } }
    best
}
#[derive(Clone, Copy, Debug)]
pub struct UnitSettings { pub system: i32, pub scale_length: f32, pub use_separate: bool }
impl Default for UnitSettings {
    fn default() -> Self { Self { system: USER_UNIT_METRIC, scale_length: 1.0, use_separate: false } }
}
#[derive(Clone, Copy, Debug)]
pub struct UnitConversion { pub scalar: f64, pub bias: f64 }
impl Default for UnitConversion { fn default() -> Self { Self { scalar: 1.0, bias: 0.0 } } }
impl UnitConversion { pub fn apply(&self, v: f64) -> f64 { v * self.scalar + self.bias } }
pub fn unit_preferred_conversion(settings: &UnitSettings, unit_type: i32) -> UnitConversion {
    let scalar = if unit_type == B_UNIT_LENGTH { settings.scale_length as f64 } else { 1.0 };
    UnitConversion { scalar, bias: 0.0 }
}
pub fn unit_value_scale(settings: &UnitSettings, unit_type: i32, value: f64) -> f64 {
    value * unit_preferred_conversion(settings, unit_type).scalar
}
pub fn unit_apply_preferred(settings: &UnitSettings, unit_type: i32, value: f64) -> f64 {
    let scalar = unit_closest_scalar(value, settings.system, unit_type);
    value / scalar
}
pub fn unit_string_contains_unit(s: &str, system: i32, unit_type: i32) -> bool {
    unit_system(system, unit_type).iter().any(|d| s.contains(d.short) || s.contains(d.name))
}
pub fn unit_is_adaptive(settings: &UnitSettings, _unit_type: i32) -> bool {
    settings.system != USER_UNIT_NONE
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn metric_length() {
        assert!(unit_system_has_type(USER_UNIT_METRIC, B_UNIT_LENGTH));
        assert_eq!(unit_base_scalar(USER_UNIT_METRIC, B_UNIT_LENGTH), 1.0);
        assert_eq!(unit_closest_scalar(1500.0, USER_UNIT_METRIC, B_UNIT_LENGTH), 1000.0);
        assert!(unit_string_contains_unit("2m", USER_UNIT_METRIC, B_UNIT_LENGTH));
    }
}
