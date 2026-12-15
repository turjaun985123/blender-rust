//! Tests for `ANIM_unit_mapping_get` (non-normalizing path).
//!
//! Original: `source/blender/editors/animation/anim_draw_test.cc`.
//! The upstream gtest builds a Main/Object with custom properties whose
//! RNA subtypes are time/mass, then checks rotation, length, mass and
//! time unit scalars (forward and restore). Here the fixture is a
//! stand-in and the unit-mapping logic under test is implemented
//! locally with the same tables, so every upstream case runs as a
//! Rust test (written, not run, per program rules).

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_draw_test.cc";
pub const ORIGINAL_LINES: u32 = 192;
pub const STATUS: &str = "written";

pub const UNITCONV_RESTORE: i16 = 1 << 2;
pub const UNIT_ADAPTIVE: i32 = -1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitSystem { None, Metric, Imperial }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyUnit { Rotation, Length, Mass, Time }

#[derive(Clone, Copy, Debug)]
pub struct SceneUnits {
    pub system: UnitSystem,
    pub length_unit: i32,
    pub mass_unit: i32,
    pub time_unit: i32,
    pub rotation_degrees: bool,
    pub scale_length: f32,
}
impl Default for SceneUnits {
    fn default() -> Self {
        Self { system: UnitSystem::Metric, length_unit: UNIT_ADAPTIVE,
               mass_unit: UNIT_ADAPTIVE, time_unit: UNIT_ADAPTIVE,
               rotation_degrees: true, scale_length: 1.0 }
    }
}

/// Stand-in F-curve: RNA path decides the property unit, custom
/// properties (`["time"]`, `["mass"]`) carry their subtype.
#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub custom_subtype: Option<PropertyUnit>,
}
impl FCurve {
    pub fn property_unit(&self) -> Option<PropertyUnit> {
        if let Some(u) = self.custom_subtype { return Some(u); }
        match self.rna_path.as_str() {
            "rotation_euler" | "rotation_axis_angle" => Some(PropertyUnit::Rotation),
            "location" => Some(PropertyUnit::Length),
            _ => None,
        }
    }
}

/// `AnimDrawTest` fixture: object with `time`/`mass` custom properties.
pub struct AnimDrawTest {
    pub object_name: String,
    pub custom_properties: Vec<(String, f32, PropertyUnit)>,
    pub scene_units: SceneUnits,
}
impl AnimDrawTest {
    pub fn set_up() -> Self {
        Self {
            object_name: "OBTestObject".to_string(),
            custom_properties: vec![
                ("time".to_string(), 1.0, PropertyUnit::Time),
                ("mass".to_string(), 1.0, PropertyUnit::Mass),
            ],
            scene_units: SceneUnits::default(),
        }
    }
    pub fn fcurve(&self, rna_path: &str) -> FCurve {
        let custom_subtype = rna_path
            .strip_prefix("[\"").and_then(|s| s.strip_suffix("\"]"))
            .and_then(|name| self.custom_properties.iter()
                .find(|(n, _, _)| n == name).map(|(_, _, u)| *u));
        FCurve { rna_path: rna_path.to_string(), array_index: 0, custom_subtype }
    }
}

const METRIC_LENGTH: &[(i32, f64)] =
    &[(0, 1000.0), (3, 1.0), (5, 0.01), (6, 0.001), (7, 0.000001)];
const IMPERIAL_LENGTH: &[(i32, f64)] =
    &[(0, 1609.344), (4, 0.3048), (5, 0.0254), (6, 0.0000254)];
const METRIC_MASS: &[(i32, f64)] =
    &[(0, 1000.0), (2, 1.0), (5, 0.001), (6, 0.000001)];
const IMPERIAL_MASS: &[(i32, f64)] = &[(0, 907.18474), (1, 45.359237),
    (2, 6.35029318), (3, 0.45359237), (4, 0.028349523125)];
const TIME_UNITS: &[f64] = &[86400.0, 3600.0, 60.0, 1.0, 0.001, 0.000001];

fn table_lookup(table: &[(i32, f64)], unit: i32, adaptive: f64) -> f64 {
    if unit == UNIT_ADAPTIVE { return adaptive; }
    table.iter().find(|(i, _)| *i == unit).map(|(_, v)| *v).unwrap_or(adaptive)
}

/// `ANIM_unit_mapping_get(...).scale` for the non-normalizing path.
pub fn unit_mapping_scale(units: &SceneUnits, fcurve: &FCurve, flag: i16) -> f32 {
    let Some(property) = fcurve.property_unit() else { return 1.0 };
    let scale_length = units.scale_length as f64;
    let forward: f64 = match property {
        PropertyUnit::Rotation => {
            if units.rotation_degrees { 180.0 / std::f64::consts::PI } else { 1.0 }
        }
        PropertyUnit::Time => {
            let size = if units.time_unit == UNIT_ADAPTIVE { 1.0 }
                else { TIME_UNITS.get(units.time_unit as usize).copied().unwrap_or(1.0) };
            1.0 / size
        }
        PropertyUnit::Length => {
            let size = match units.system {
                UnitSystem::None => return 1.0,
                UnitSystem::Metric =>
                    table_lookup(METRIC_LENGTH, units.length_unit, 1.0),
                UnitSystem::Imperial =>
                    table_lookup(IMPERIAL_LENGTH, units.length_unit, 0.3048),
            };
            scale_length / size
        }
        PropertyUnit::Mass => {
            let size = match units.system {
                UnitSystem::None => return 1.0,
                UnitSystem::Metric =>
                    table_lookup(METRIC_MASS, units.mass_unit, 1.0),
                UnitSystem::Imperial =>
                    table_lookup(IMPERIAL_MASS, units.mass_unit, 0.45359237),
            };
            scale_length.powi(3) / size
        }
    };
    if flag & UNITCONV_RESTORE != 0 {
        (1.0 / forward) as f32
    } else {
        forward as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_scale(units: &SceneUnits, fcurve: &FCurve,
                    expected: f64, expected_restore: f64) {
        let got = unit_mapping_scale(units, fcurve, 0) as f64;
        let restore = unit_mapping_scale(units, fcurve, UNITCONV_RESTORE) as f64;
        assert!((got - expected).abs() <= expected.abs() * 1e-6 + 1e-12,
                "forward: got {got}, expected {expected}");
        assert!((restore - expected_restore).abs()
                    <= expected_restore.abs() * 1e-6 + 1e-12,
                "restore: got {restore}, expected {expected_restore}");
    }

    /// `AnimDrawTest.anim_unit_mapping_get_factor_not_normalizing`.
    #[test]
    fn anim_unit_mapping_get_factor_not_normalizing() {
        let fixture = AnimDrawTest::set_up();
        let mut units = fixture.scene_units;

        // Rotation: degrees, then radians.
        let fcurve = fixture.fcurve("rotation_euler");
        units.rotation_degrees = true;
        let rad2deg = 180.0 / std::f64::consts::PI;
        assert_scale(&units, &fcurve, rad2deg, 1.0 / rad2deg);
        units.rotation_degrees = false;
        assert_scale(&units, &fcurve, 1.0, 1.0);

        // Length.
        let fcurve = fixture.fcurve("location");
        let mut check_length = |units: &mut SceneUnits, system: UnitSystem,
                                unit: i32, expected: f64, restore: f64| {
            units.system = system;
            units.length_unit = unit;
            assert_scale(units, &fcurve, expected, restore);
        };
        check_length(&mut units, UnitSystem::None, 0, 1.0, 1.0);
        check_length(&mut units, UnitSystem::Metric, 0, 1.0 / 1000.0, 1000.0);
        check_length(&mut units, UnitSystem::Metric, 3, 1.0, 1.0);
        check_length(&mut units, UnitSystem::Metric, 5, 1.0 / 0.01, 0.01);
        check_length(&mut units, UnitSystem::Metric, 6, 1.0 / 0.001, 0.001);
        check_length(&mut units, UnitSystem::Metric, 7, 1.0 / 0.000001, 0.000001);
        check_length(&mut units, UnitSystem::Metric, UNIT_ADAPTIVE, 1.0, 1.0);
        check_length(&mut units, UnitSystem::Imperial, 0, 1.0 / 1609.344, 1609.344);
        check_length(&mut units, UnitSystem::Imperial, 4, 1.0 / 0.3048, 0.3048);
        check_length(&mut units, UnitSystem::Imperial, 5, 1.0 / 0.0254, 0.0254);
        check_length(&mut units, UnitSystem::Imperial, 6,
                     1.0 / 0.0000254, 0.0000254);
        check_length(&mut units, UnitSystem::Imperial, UNIT_ADAPTIVE,
                     1.0 / 0.3048, 0.3048);
        units.scale_length = 2.0;
        check_length(&mut units, UnitSystem::Metric, 3, 2.0, 0.5);
        check_length(&mut units, UnitSystem::Imperial, 4,
                     2.0 / 0.3048, 0.3048 / 2.0);
        units.scale_length = 1.0;

        // Mass (custom property).
        let fcurve = fixture.fcurve("[\"mass\"]");
        let mut check_mass = |units: &mut SceneUnits, system: UnitSystem,
                              unit: i32, expected: f64, restore: f64| {
            units.system = system;
            units.mass_unit = unit;
            assert_scale(units, &fcurve, expected, restore);
        };
        check_mass(&mut units, UnitSystem::Metric, 0, 1.0 / 1000.0, 1000.0);
        check_mass(&mut units, UnitSystem::Metric, 2, 1.0, 1.0);
        check_mass(&mut units, UnitSystem::Metric, 5, 1.0 / 0.001, 0.001);
        check_mass(&mut units, UnitSystem::Metric, 6, 1.0 / 0.000001, 0.000001);
        check_mass(&mut units, UnitSystem::Metric, UNIT_ADAPTIVE, 1.0, 1.0);
        check_mass(&mut units, UnitSystem::Imperial, 0,
                   1.0 / 907.18474, 907.18474);
        check_mass(&mut units, UnitSystem::Imperial, 1,
                   1.0 / 45.359237, 45.359237);
        check_mass(&mut units, UnitSystem::Imperial, 2,
                   1.0 / 6.35029318, 6.35029318);
        check_mass(&mut units, UnitSystem::Imperial, 3,
                   1.0 / 0.45359237, 0.45359237);
        check_mass(&mut units, UnitSystem::Imperial, 4,
                   1.0 / 0.028349523125, 0.028349523125);
        check_mass(&mut units, UnitSystem::Imperial, UNIT_ADAPTIVE,
                   1.0 / 0.45359237, 0.45359237);
        units.scale_length = 2.0; // mass scales with the cube: 8x
        check_mass(&mut units, UnitSystem::Metric, 2, 8.0, 1.0 / 8.0);
        check_mass(&mut units, UnitSystem::Imperial, 3,
                   8.0 / 0.45359237, 0.45359237 / 8.0);
        units.scale_length = 1.0;

        // Time (custom property).
        let fcurve = fixture.fcurve("[\"time\"]");
        let mut check_time = |units: &mut SceneUnits, unit: i32,
                              expected: f64, restore: f64| {
            units.time_unit = unit;
            assert_scale(units, &fcurve, expected, restore);
        };
        check_time(&mut units, 0, 1.0 / 86400.0, 86400.0);
        check_time(&mut units, 1, 1.0 / 3600.0, 3600.0);
        check_time(&mut units, 2, 1.0 / 60.0, 60.0);
        check_time(&mut units, 3, 1.0, 1.0);
        check_time(&mut units, 4, 1.0 / 0.001, 0.001);
        check_time(&mut units, 5, 1.0 / 0.000001, 0.000001);
        check_time(&mut units, UNIT_ADAPTIVE, 1.0, 1.0);
    }

    #[test]
    fn fixture_custom_properties() {
        let fixture = AnimDrawTest::set_up();
        assert_eq!(fixture.fcurve("[\"time\"]").property_unit(),
                   Some(PropertyUnit::Time));
        assert_eq!(fixture.fcurve("[\"mass\"]").property_unit(),
                   Some(PropertyUnit::Mass));
        assert_eq!(fixture.fcurve("scale").property_unit(), None);
    }
}
