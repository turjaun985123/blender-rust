//! Tests for copying drivers to selected objects
//! (`CopyDriversToSelected` gtest fixture upstream).
//!
//! The fixture builds two objects ("Cube" and "Suzanne", both empties)
//! with drivers on `rotation_quaternion` channels and on
//! `rotation_mode`, plus one animated (keyframed) quaternion channel
//! on Cube. Two behaviors are exercised:
//!
//! - `get_property_drivers`: collecting the drivers of a property,
//!   either for the whole array or for one element. Array properties
//!   always yield a full-length vector with holes; asking for a single
//!   element that has no driver (or a scalar with no driver) yields an
//!   empty vector, signalling "nothing found".
//! - `paste_property_drivers`: pasting collected drivers onto another
//!   object. Channels with a source driver are overwritten/created,
//!   channels without one keep their existing driver, and a channel
//!   that already has animation cannot receive a driver.
//!
//! The Blender test harness (Main, RNA, animrig) is replaced by
//! stand-ins carrying the same data; the assertions mirror upstream.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_ops_test.cc";
pub const ORIGINAL_LINES: u32 = 276;
pub const STATUS: &str =
    "written-partial: BlenderGTestBase/Main/RNA/animrig fixture setup replaced by stand-ins";

use std::collections::BTreeMap;

/// Stand-in driver: upstream only the expression is asserted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Driver {
    pub expression: String,
    /// Driver type tag; the fixture uses Python-expression drivers.
    pub driver_type: &'static str,
}

impl Driver {
    pub fn python(expression: &str) -> Self {
        Self {
            expression: expression.to_string(),
            driver_type: "PYTHON",
        }
    }
}

/// Stand-in RNA property description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Property {
    pub identifier: &'static str,
    /// Array length; 0 for a scalar property.
    pub array_length: usize,
}

impl Property {
    pub fn is_array(&self) -> bool {
        self.array_length > 0
    }
}

pub const ROTATION_QUATERNION: Property = Property {
    identifier: "rotation_quaternion",
    array_length: 4,
};
pub const ROTATION_MODE: Property = Property {
    identifier: "rotation_mode",
    array_length: 0,
};

/// Stand-in object with animation data: drivers keyed by
/// (property identifier, channel index), and the set of channels that
/// carry keyframed animation (which blocks driver pasting).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestObject {
    pub name: String,
    pub object_type: &'static str,
    pub drivers: BTreeMap<(String, usize), Driver>,
    pub animated_channels: Vec<(String, usize)>,
}

impl TestObject {
    pub fn new_empty(name: &str) -> Self {
        Self {
            name: name.to_string(),
            object_type: "EMPTY",
            drivers: BTreeMap::new(),
            animated_channels: Vec::new(),
        }
    }

    pub fn add_driver(&mut self, property: &Property, index: usize, expression: &str) {
        self.drivers.insert(
            (property.identifier.to_string(), index),
            Driver::python(expression),
        );
    }

    pub fn driver(&self, property: &Property, index: usize) -> Option<&Driver> {
        self.drivers
            .get(&(property.identifier.to_string(), index))
    }

    pub fn has_animation(&self, property: &Property, index: usize) -> bool {
        self.animated_channels
            .iter()
            .any(|(name, channel)| name == property.identifier && *channel == index)
    }
}

/// `internal::get_property_drivers` over stand-ins.
///
/// - Whole-array request (`copy_entire_array`): one slot per array
///   element, `None` where no driver exists.
/// - Single-element request on an array: still a full-length vector,
///   but only the requested element is filled; if that element has no
///   driver the result is empty (nothing found).
/// - Scalar property: a one-element vector, or empty when undriven.
///
/// Also reports whether the property is an array, as upstream does
/// through its out-parameter. The empty-result cases leave that flag
/// at its default `false` upstream (early return); mirrored here.
pub fn get_property_drivers(
    object: &TestObject,
    property: &Property,
    copy_entire_array: bool,
    index: i32,
) -> (Vec<Option<Driver>>, bool) {
    if property.is_array() {
        let mut drivers: Vec<Option<Driver>> = vec![None; property.array_length];
        if copy_entire_array {
            for channel in 0..property.array_length {
                drivers[channel] = object.driver(property, channel).cloned();
            }
            return (drivers, true);
        }
        if index < 0 || index as usize >= property.array_length {
            return (Vec::new(), false);
        }
        match object.driver(property, index as usize) {
            Some(driver) => {
                drivers[index as usize] = Some(driver.clone());
                (drivers, true)
            }
            None => (Vec::new(), false),
        }
    } else {
        match object.driver(property, 0) {
            Some(driver) => (vec![Some(driver.clone())], false),
            None => (Vec::new(), false),
        }
    }
}

/// `internal::paste_property_drivers` over stand-ins. Returns how many
/// drivers were pasted. Channels whose source slot is empty are left
/// untouched; channels with existing animation refuse the driver.
pub fn paste_property_drivers(
    source_drivers: &[Option<Driver>],
    is_array_prop: bool,
    target: &mut TestObject,
    property: &Property,
) -> usize {
    let mut pasted = 0;
    let channel_count = if is_array_prop {
        property.array_length
    } else {
        1
    };
    for channel in 0..channel_count {
        let Some(Some(driver)) = source_drivers.get(channel) else {
            continue;
        };
        if target.has_animation(property, channel) {
            continue;
        }
        target.drivers.insert(
            (property.identifier.to_string(), channel),
            driver.clone(),
        );
        pasted += 1;
    }
    pasted
}

/// The gtest fixture: Cube and Suzanne with their driver setups.
/// Cube's fourth quaternion channel is keyframed (animated), which is
/// what blocks pasting a driver onto it.
#[derive(Debug, Clone)]
pub struct CopyDriversToSelected {
    pub cube: TestObject,
    pub suzanne: TestObject,
}

impl CopyDriversToSelected {
    pub fn set_up() -> Self {
        let mut cube = TestObject::new_empty("Cube");
        cube.add_driver(&ROTATION_QUATERNION, 0, "0.0");
        cube.add_driver(&ROTATION_QUATERNION, 1, "1.0");
        cube.animated_channels
            .push((ROTATION_QUATERNION.identifier.to_string(), 3));

        let mut suzanne = TestObject::new_empty("Suzanne");
        suzanne.add_driver(&ROTATION_QUATERNION, 0, "0.5");
        suzanne.add_driver(&ROTATION_QUATERNION, 2, "2.5");
        suzanne.add_driver(&ROTATION_QUATERNION, 3, "3.5");
        suzanne.add_driver(&ROTATION_MODE, 0, "4");

        Self { cube, suzanne }
    }
}

impl Default for CopyDriversToSelected {
    fn default() -> Self {
        Self::set_up()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expressions(drivers: &[Option<Driver>]) -> Vec<Option<&str>> {
        drivers
            .iter()
            .map(|driver| driver.as_ref().map(|d| d.expression.as_str()))
            .collect()
    }

    #[test]
    fn get_property_drivers_cube_quaternion() {
        let fixture = CopyDriversToSelected::set_up();

        // All drivers of the array.
        let (drivers, is_array) =
            get_property_drivers(&fixture.cube, &ROTATION_QUATERNION, true, -1);
        assert!(is_array);
        assert_eq!(drivers.len(), 4);
        assert_eq!(
            expressions(&drivers),
            vec![Some("0.0"), Some("1.0"), None, None]
        );

        // First element only: full-length vector, rest empty.
        let (drivers, is_array) =
            get_property_drivers(&fixture.cube, &ROTATION_QUATERNION, false, 0);
        assert!(is_array);
        assert_eq!(drivers.len(), 4);
        assert_eq!(
            expressions(&drivers),
            vec![Some("0.0"), None, None, None]
        );

        // Fourth element has animation but no driver: empty result.
        let (drivers, _) = get_property_drivers(&fixture.cube, &ROTATION_QUATERNION, false, 3);
        assert!(drivers.is_empty());

        // Undriven scalar: empty result.
        let (drivers, _) = get_property_drivers(&fixture.cube, &ROTATION_MODE, false, 0);
        assert!(drivers.is_empty());
    }

    #[test]
    fn get_property_drivers_suzanne() {
        let fixture = CopyDriversToSelected::set_up();

        let (drivers, is_array) =
            get_property_drivers(&fixture.suzanne, &ROTATION_QUATERNION, true, -1);
        assert!(is_array);
        assert_eq!(
            expressions(&drivers),
            vec![Some("0.5"), None, Some("2.5"), Some("3.5")]
        );

        let (drivers, is_array) =
            get_property_drivers(&fixture.suzanne, &ROTATION_QUATERNION, false, 0);
        assert!(is_array);
        assert_eq!(
            expressions(&drivers),
            vec![Some("0.5"), None, None, None]
        );

        // Second element undriven: empty result.
        let (drivers, _) =
            get_property_drivers(&fixture.suzanne, &ROTATION_QUATERNION, false, 1);
        assert!(drivers.is_empty());

        // Driven scalar: one-element vector, not an array.
        let (drivers, is_array) =
            get_property_drivers(&fixture.suzanne, &ROTATION_MODE, false, 0);
        assert!(!is_array);
        assert_eq!(expressions(&drivers), vec![Some("4")]);
    }

    #[test]
    fn paste_property_drivers_quaternion() {
        let mut fixture = CopyDriversToSelected::set_up();
        let (source, is_array) =
            get_property_drivers(&fixture.suzanne, &ROTATION_QUATERNION, true, -1);
        let pasted = paste_property_drivers(
            &source,
            is_array,
            &mut fixture.cube,
            &ROTATION_QUATERNION,
        );
        // Channels 0 and 2 pasted; channel 3 refused (animated).
        assert_eq!(pasted, 2);

        let (drivers, _) =
            get_property_drivers(&fixture.cube, &ROTATION_QUATERNION, true, -1);
        // [0] overwritten, [1] kept (no source), [2] created,
        // [3] still driverless because of its animation.
        assert_eq!(
            expressions(&drivers),
            vec![Some("0.5"), Some("1.0"), Some("2.5"), None]
        );
    }

    #[test]
    fn paste_property_drivers_scalar() {
        let mut fixture = CopyDriversToSelected::set_up();
        let (source, is_array) =
            get_property_drivers(&fixture.suzanne, &ROTATION_MODE, false, 0);
        let pasted =
            paste_property_drivers(&source, is_array, &mut fixture.cube, &ROTATION_MODE);
        assert_eq!(pasted, 1);
        let (drivers, _) = get_property_drivers(&fixture.cube, &ROTATION_MODE, false, 0);
        assert_eq!(expressions(&drivers), vec![Some("4")]);
    }

    #[test]
    fn paste_empty_source_changes_nothing() {
        let mut fixture = CopyDriversToSelected::set_up();
        let before = fixture.cube.clone();
        let pasted = paste_property_drivers(&[], true, &mut fixture.cube, &ROTATION_QUATERNION);
        assert_eq!(pasted, 0);
        assert_eq!(fixture.cube, before);
    }
}
