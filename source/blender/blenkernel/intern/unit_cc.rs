// Rust port of upstream `source/blender/blenkernel/intern/unit.cc`.
// Unit systems (metric/imperial/natural), value formatting with adaptive
// or preferred units and split pairs ("5' 2\""), scene scale application,
// and replacing unit names in user-typed expressions with scale factors
// so an expression evaluator can resolve them ("5'2\"" -> arithmetic).
//
// Strings are owned `String`s instead of fixed buffers; the replacement
// algorithm (separator markers, negative distribution, temperature bias
// parenthesisation) follows upstream.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/unit.cc";
pub const ORIGINAL_LINES: u32 = 2741;
pub const STATUS: &str = "written";

/// Unit types (`B_UNIT_*` in BKE_unit.hh).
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

/// Systems (`eUnit_System` in DNA_scene_types.h).
pub const USER_UNIT_NONE: i32 = 0;
pub const USER_UNIT_METRIC: i32 = 1;
pub const USER_UNIT_IMPERIAL: i32 = 2;
pub const USER_UNIT_OPT_SPLIT: i32 = 1;
pub const USER_UNIT_ROT_DEGREES: i32 = 0;
pub const USER_UNIT_ROT_RADIANS: i32 = 2;
/// Preferred-unit value meaning "choose adaptively per value".
pub const USER_UNIT_ADAPTIVE: i32 = 0xFF;

const EPS: f64 = 0.001;
const SEP_CHR: char = '#';

/// Unit definition flags.
pub const SUPPRESS: i32 = 1;
pub const TENTH: i32 = 2;
pub const CASE_SENSITIVE: i32 = 4;
pub const NO_SPACE: i32 = 8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitDef {
    pub name: Option<&'static str>,
    pub name_plural: Option<&'static str>,
    pub name_short: Option<&'static str>,
    /// Keyboard-friendly ASCII alternative for `name_short`.
    pub name_alt: Option<&'static str>,
    pub name_display: Option<&'static str>,
    pub identifier: Option<&'static str>,
    /// Multiply a value in this unit by `scalar` to get base units
    /// (after adding `bias`, for temperatures).
    pub scalar: f64,
    pub bias: f64,
    pub flag: i32,
}

const fn u(
    name: Option<&'static str>,
    name_plural: Option<&'static str>,
    name_short: Option<&'static str>,
    name_alt: Option<&'static str>,
    name_display: Option<&'static str>,
    identifier: Option<&'static str>,
    scalar: f64,
    bias: f64,
    flag: i32,
) -> UnitDef {
    UnitDef {
        name,
        name_plural,
        name_short,
        name_alt,
        name_display,
        identifier,
        scalar,
        bias,
        flag,
    }
}

const M_PI: f64 = std::f64::consts::PI;

#[derive(Debug, Clone, Copy)]
pub struct UnitCollection {
    pub units: &'static [UnitDef],
    pub base_unit: usize,
}

impl UnitCollection {
    pub fn len(&self) -> usize {
        self.units.len()
    }
    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }
    pub fn default_unit(&self) -> &'static UnitDef {
        &self.units[self.base_unit]
    }
}

pub static BUDUMMYDEF: &[UnitDef] = &[
    u(Some(""), None, Some(""), None, None, None, 1.0, 0.0, 0),
];
pub static BUDUMMYCOLLECTION: UnitCollection = UnitCollection { units: BUDUMMYDEF, base_unit: 0 };

pub static BUMETRICLENDEF: &[UnitDef] = &[
    u(Some("kilometer"), Some("kilometers"), Some("km"), None, Some("Kilometers"), Some("KILOMETERS"), 1000.0, 0.0, 0),
    u(Some("hectometer"), Some("hectometers"), Some("hm"), None, Some("100 Meters"), Some("HECTOMETERS"), 100.0, 0.0, SUPPRESS),
    u(Some("dekameter"), Some("dekameters"), Some("dam"), None, Some("10 Meters"), Some("DEKAMETERS"), 10.0, 0.0, SUPPRESS),
    u(Some("meter"), Some("meters"), Some("m"), None, Some("Meters"), Some("METERS"), 1.0, 0.0, 0),
    u(Some("decimeter"), Some("decimeters"), Some("dm"), None, Some("10 Centimeters"), Some("DECIMETERS"), 0.1, 0.0, SUPPRESS),
    u(Some("centimeter"), Some("centimeters"), Some("cm"), None, Some("Centimeters"), Some("CENTIMETERS"), 0.01, 0.0, 0),
    u(Some("millimeter"), Some("millimeters"), Some("mm"), None, Some("Millimeters"), Some("MILLIMETERS"), 0.001, 0.0, 0 | TENTH),
    u(Some("micrometer"), Some("micrometers"), Some("µm"), Some("um"), Some("Micrometers"), Some("MICROMETERS"), 0.000001, 0.0, 0),
];
pub static BUMETRICLENCOLLECTION: UnitCollection = UnitCollection { units: BUMETRICLENDEF, base_unit: 3 };

pub static BUIMPERIALLENDEF: &[UnitDef] = &[
    u(Some("mile"), Some("miles"), Some("mi"), None, Some("Miles"), Some("MILES"), 1609.344, 0.0, 0),
    u(Some("furlong"), Some("furlongs"), Some("fur"), None, Some("Furlongs"), Some("FURLONGS"), 201.168, 0.0, SUPPRESS),
    u(Some("chain"), Some("chains"), Some("ch"), None, Some("Chains"), Some("CHAINS"), 20.1168, 0.0, SUPPRESS),
    u(Some("yard"), Some("yards"), Some("yd"), None, Some("Yards"), Some("YARDS"), 0.9144, 0.0, SUPPRESS),
    u(Some("foot"), Some("feet"), Some("'"), Some("ft"), Some("Feet"), Some("FEET"), 0.3048, 0.0, 0 | NO_SPACE),
    u(Some("inch"), Some("inches"), Some("\""), Some("in"), Some("Inches"), Some("INCHES"), 0.0254, 0.0, 0 | NO_SPACE),
    u(Some("thou"), Some("thou"), Some("thou"), Some("mil"), Some("Thou"), Some("THOU"), 0.0000254, 0.0, 0),
];
pub static BUIMPERIALLENCOLLECTION: UnitCollection = UnitCollection { units: BUIMPERIALLENDEF, base_unit: 4 };

pub static BUWAVELENGTHLENDEF: &[UnitDef] = &[
    u(Some("millimeter"), Some("millimeters"), Some("mm"), None, Some("Millimeters"), None, 1e6, 0.0, 0),
    u(Some("micrometer"), Some("micrometers"), Some("µm"), Some("um"), Some("Micrometers"), None, 1e3, 0.0, 0),
    u(Some("nanometer"), Some("nanometers"), Some("nm"), None, Some("Nanometers"), None, 1.0, 0.0, 0),
    u(Some("picometer"), Some("picometers"), Some("pm"), None, Some("Picometers"), None, 1e-3, 0.0, 0),
];
pub static BUWAVELENGTHLENCOLLECTION: UnitCollection = UnitCollection { units: BUWAVELENGTHLENDEF, base_unit: 2 };

pub static BUWAVELENGTHUMLENDEF: &[UnitDef] = &[
    u(Some("micrometer"), Some("micrometers"), Some("µm"), Some("um"), Some("Micrometers"), None, 1.0, 0.0, TENTH),
    u(Some("nanometer"), Some("nanometers"), Some("nm"), None, Some("Nanometers"), None, 1e-3, 0.0, 0),
    u(Some("picometer"), Some("picometers"), Some("pm"), None, Some("Picometers"), None, 1e-6, 0.0, 0),
];
pub static BUWAVELENGTHLENUMCOLLECTION: UnitCollection = UnitCollection { units: BUWAVELENGTHUMLENDEF, base_unit: 0 };

pub static BUMETRICAREADEF: &[UnitDef] = &[
    u(Some("square kilometer"), Some("square kilometers"), Some("km²"), Some("km2"), Some("Square Kilometers"), None, 1000.0 * 1000.0, 0.0, 0),
    u(Some("square hectometer"), Some("square hectometers"), Some("hm²"), Some("hm2"), Some("Square Hectometers"), None, 100.0 * 100.0, 0.0, SUPPRESS),
    u(Some("square dekameter"), Some("square dekameters"), Some("dam²"), Some("dam2"), Some("Square Dekameters"), None, 10.0 * 10.0, 0.0, SUPPRESS),
    u(Some("square meter"), Some("square meters"), Some("m²"), Some("m2"), Some("Square Meters"), None, 1.0 * 1.0, 0.0, 0),
    u(Some("square decimeter"), Some("square decimeters"), Some("dm²"), Some("dm2"), Some("Square Decimeters"), None, 0.1 * 0.1, 0.0, SUPPRESS),
    u(Some("square centimeter"), Some("square centimeters"), Some("cm²"), Some("cm2"), Some("Square Centimeters"), None, 0.01 * 0.01, 0.0, 0),
    u(Some("square millimeter"), Some("square millimeters"), Some("mm²"), Some("mm2"), Some("Square Millimeters"), None, 0.001 * 0.001, 0.0, 0 | TENTH),
    u(Some("square micrometer"), Some("square micrometers"), Some("µm²"), Some("um2"), Some("Square Micrometers"), None, 0.000001 * 0.000001, 0.0, 0),
];
pub static BUMETRICAREACOLLECTION: UnitCollection = UnitCollection { units: BUMETRICAREADEF, base_unit: 3 };

pub static BUIMPERIALAREADEF: &[UnitDef] = &[
    u(Some("square mile"), Some("square miles"), Some("sq mi"), None, Some("Square Miles"), None, 1609.344 * 1609.344, 0.0, 0),
    u(Some("square furlong"), Some("square furlongs"), Some("sq fur"), None, Some("Square Furlongs"), None, 201.168 * 201.168, 0.0, SUPPRESS),
    u(Some("square chain"), Some("square chains"), Some("sq ch"), None, Some("Square Chains"), None, 20.1168 * 20.1168, 0.0, SUPPRESS),
    u(Some("square yard"), Some("square yards"), Some("sq yd"), None, Some("Square Yards"), None, 0.9144 * 0.9144, 0.0, 0),
    u(Some("square foot"), Some("square feet"), Some("sq ft"), None, Some("Square Feet"), None, 0.3048 * 0.3048, 0.0, 0),
    u(Some("square inch"), Some("square inches"), Some("sq in"), None, Some("Square Inches"), None, 0.0254 * 0.0254, 0.0, 0),
    u(Some("square thou"), Some("square thou"), Some("sq mil"), None, Some("Square Thou"), None, 0.0000254 * 0.0000254, 0.0, 0),
];
pub static BUIMPERIALAREACOLLECTION: UnitCollection = UnitCollection { units: BUIMPERIALAREADEF, base_unit: 4 };

pub static BUMETRICVOLDEF: &[UnitDef] = &[
    u(Some("cubic kilometer"), Some("cubic kilometers"), Some("km³"), Some("km3"), Some("Cubic Kilometers"), None, 1000.0 * 1000.0 * 1000.0, 0.0, 0),
    u(Some("cubic hectometer"), Some("cubic hectometers"), Some("hm³"), Some("hm3"), Some("Cubic Hectometers"), None, 100.0 * 100.0 * 100.0, 0.0, SUPPRESS),
    u(Some("cubic dekameter"), Some("cubic dekameters"), Some("dam³"), Some("dam3"), Some("Cubic Dekameters"), None, 10.0 * 10.0 * 10.0, 0.0, SUPPRESS),
    u(Some("cubic meter"), Some("cubic meters"), Some("m³"), Some("m3"), Some("Cubic Meters"), None, 1.0 * 1.0 * 1.0, 0.0, 0),
    u(Some("cubic decimeter"), Some("cubic decimeters"), Some("dm³"), Some("dm3"), Some("Cubic Decimeters"), None, 0.1 * 0.1 * 0.1, 0.0, SUPPRESS),
    u(Some("cubic centimeter"), Some("cubic centimeters"), Some("cm³"), Some("cm3"), Some("Cubic Centimeters"), None, 0.01 * 0.01 * 0.01, 0.0, 0),
    u(Some("cubic millimeter"), Some("cubic millimeters"), Some("mm³"), Some("mm3"), Some("Cubic Millimeters"), None, 0.001 * 0.001 * 0.001, 0.0, 0 | TENTH),
    u(Some("cubic micrometer"), Some("cubic micrometers"), Some("µm³"), Some("um3"), Some("Cubic Micrometers"), None, 0.000001 * 0.000001 * 0.000001, 0.0, 0),
];
pub static BUMETRICVOLCOLLECTION: UnitCollection = UnitCollection { units: BUMETRICVOLDEF, base_unit: 3 };

pub static BUIMPERIALVOLDEF: &[UnitDef] = &[
    u(Some("cubic mile"), Some("cubic miles"), Some("cu mi"), None, Some("Cubic Miles"), None, 1609.344 * 1609.344 * 1609.344, 0.0, 0),
    u(Some("cubic furlong"), Some("cubic furlongs"), Some("cu fur"), None, Some("Cubic Furlongs"), None, 201.168 * 201.168 * 201.168, 0.0, SUPPRESS),
    u(Some("cubic chain"), Some("cubic chains"), Some("cu ch"), None, Some("Cubic Chains"), None, 20.1168 * 20.1168 * 20.1168, 0.0, SUPPRESS),
    u(Some("cubic yard"), Some("cubic yards"), Some("cu yd"), None, Some("Cubic Yards"), None, 0.9144 * 0.9144 * 0.9144, 0.0, 0),
    u(Some("cubic foot"), Some("cubic feet"), Some("cu ft"), None, Some("Cubic Feet"), None, 0.3048 * 0.3048 * 0.3048, 0.0, 0),
    u(Some("cubic inch"), Some("cubic inches"), Some("cu in"), None, Some("Cubic Inches"), None, 0.0254 * 0.0254 * 0.0254, 0.0, 0),
    u(Some("cubic thou"), Some("cubic thou"), Some("cu mil"), None, Some("Cubic Thou"), None, 0.0000254 * 0.0000254 * 0.0000254, 0.0, 0),
];
pub static BUIMPERIALVOLCOLLECTION: UnitCollection = UnitCollection { units: BUIMPERIALVOLDEF, base_unit: 4 };

pub static BUMETRICMASSDEF: &[UnitDef] = &[
    u(Some("tonne"), Some("tonnes"), Some("t"), Some("ton"), Some("Tonnes"), Some("TONNES"), 1000.0, 0.0, 0),
    u(Some("quintal"), Some("quintals"), Some("ql"), Some("q"), Some("100 Kilograms"), Some("QUINTALS"), 100.0, 0.0, SUPPRESS),
    u(Some("kilogram"), Some("kilograms"), Some("kg"), None, Some("Kilograms"), Some("KILOGRAMS"), 1.0, 0.0, 0),
    u(Some("hectogram"), Some("hectograms"), Some("hg"), None, Some("Hectograms"), Some("HECTOGRAMS"), 0.1, 0.0, SUPPRESS),
    u(Some("dekagram"), Some("dekagrams"), Some("dag"), None, Some("10 Grams"), Some("DEKAGRAMS"), 0.01, 0.0, SUPPRESS),
    u(Some("gram"), Some("grams"), Some("g"), None, Some("Grams"), Some("GRAMS"), 0.001, 0.0, 0),
    u(Some("milligram"), Some("milligrams"), Some("mg"), None, Some("Milligrams"), Some("MILLIGRAMS"), 0.000001, 0.0, 0),
];
pub static BUMETRICMASSCOLLECTION: UnitCollection = UnitCollection { units: BUMETRICMASSDEF, base_unit: 2 };

pub static BUIMPERIALMASSDEF: &[UnitDef] = &[
    u(Some("ton"), Some("tons"), Some("tn"), None, Some("Tons"), Some("TONNES"), 907.18474, 0.0, 0),
    u(Some("centum weight"), Some("centum weights"), Some("cwt"), None, Some("Centum weights"), Some("CENTUM_WEIGHTS"), 45.359237, 0.0, 0),
    u(Some("stone"), Some("stones"), Some("st"), None, Some("Stones"), Some("STONES"), 6.35029318, 0.0, 0),
    u(Some("pound"), Some("pounds"), Some("lb"), None, Some("Pounds"), Some("POUNDS"), 0.45359237, 0.0, 0),
    u(Some("ounce"), Some("ounces"), Some("oz"), None, Some("Ounces"), Some("OUNCES"), 0.028349523125, 0.0, 0),
];
pub static BUIMPERIALMASSCOLLECTION: UnitCollection = UnitCollection { units: BUIMPERIALMASSDEF, base_unit: 3 };

pub static BUMETRICVELDEF: &[UnitDef] = &[
    u(Some("meter per second"), Some("meters per second"), Some("m/s"), None, Some("Meters per second"), None, 1.0, 0.0, 0),
    u(Some("kilometer per hour"), Some("kilometers per hour"), Some("km/h"), Some("kph"), Some("Kilometers per hour"), None, 1000.0 / 3600.0, 0.0, SUPPRESS),
];
pub static BUMETRICVELCOLLECTION: UnitCollection = UnitCollection { units: BUMETRICVELDEF, base_unit: 0 };

pub static BUIMPERIALVELDEF: &[UnitDef] = &[
    u(Some("foot per second"), Some("feet per second"), Some("ft/s"), Some("fps"), Some("Feet per second"), None, 0.3048, 0.0, 0),
    u(Some("mile per hour"), Some("miles per hour"), Some("mph"), None, Some("Miles per hour"), None, 1609.344 / 3600.0, 0.0, SUPPRESS),
];
pub static BUIMPERIALVELCOLLECTION: UnitCollection = UnitCollection { units: BUIMPERIALVELDEF, base_unit: 0 };

pub static BUMETRICACLDEF: &[UnitDef] = &[
    u(Some("meter per second squared"), Some("meters per second squared"), Some("m/s²"), Some("m/s2"), Some("Meters per second squared"), None, 1.0, 0.0, 0),
];
pub static BUMETRICACLCOLLECTION: UnitCollection = UnitCollection { units: BUMETRICACLDEF, base_unit: 0 };

pub static BUIMPERIALACLDEF: &[UnitDef] = &[
    u(Some("foot per second squared"), Some("feet per second squared"), Some("ft/s²"), Some("ft/s2"), Some("Feet per second squared"), None, 0.3048, 0.0, 0),
];
pub static BUIMPERIALACLCOLLECTION: UnitCollection = UnitCollection { units: BUIMPERIALACLDEF, base_unit: 0 };

pub static BUNATURALTIMEDEF: &[UnitDef] = &[
    u(Some("day"), Some("days"), Some("d"), None, Some("Days"), Some("DAYS"), 86400.0, 0.0, 0),
    u(Some("hour"), Some("hours"), Some("h"), Some("hr"), Some("Hours"), Some("HOURS"), 3600.0, 0.0, 0),
    u(Some("minute"), Some("minutes"), Some("min"), Some("m"), Some("Minutes"), Some("MINUTES"), 60.0, 0.0, 0),
    u(Some("second"), Some("seconds"), Some("s"), Some("sec"), Some("Seconds"), Some("SECONDS"), 1.0, 0.0, 0),
    u(Some("millisecond"), Some("milliseconds"), Some("ms"), None, Some("Milliseconds"), Some("MILLISECONDS"), 0.001, 0.0, 0),
    u(Some("microsecond"), Some("microseconds"), Some("µs"), Some("us"), Some("Microseconds"), Some("MICROSECONDS"), 0.000001, 0.0, 0),
];
pub static BUNATURALTIMECOLLECTION: UnitCollection = UnitCollection { units: BUNATURALTIMEDEF, base_unit: 3 };

pub static BUNATURALROTDEF: &[UnitDef] = &[
    u(Some("degree"), Some("degrees"), Some("°"), Some("d"), Some("Degrees"), Some("DEGREES"), M_PI / 180.0, 0.0, 0 | NO_SPACE),
    u(Some("arcminute"), Some("arcminutes"), Some("'"), Some("amin"), Some("Arcminutes"), Some("ARCMINUTES"), (M_PI / 180.0) / 60.0, 0.0, SUPPRESS | NO_SPACE),
    u(Some("arcsecond"), Some("arcseconds"), Some("\""), Some("asec"), Some("Arcseconds"), Some("ARCSECONDS"), (M_PI / 180.0) / 3600.0, 0.0, SUPPRESS | NO_SPACE),
    u(Some("radian"), Some("radians"), Some("rad"), Some("r"), Some("Radians"), Some("RADIANS"), 1.0, 0.0, 0),
];
pub static BUNATURALROTCOLLECTION: UnitCollection = UnitCollection { units: BUNATURALROTDEF, base_unit: 0 };

pub static BUCAMERALENDEF: &[UnitDef] = &[
    u(Some("meter"), Some("meters"), Some("m"), None, Some("Meters"), None, 1000.0, 0.0, 0),
    u(Some("decimeter"), Some("decimeters"), Some("dm"), None, Some("10 Centimeters"), None, 100.0, 0.0, SUPPRESS),
    u(Some("centimeter"), Some("centimeters"), Some("cm"), None, Some("Centimeters"), None, 10.0, 0.0, SUPPRESS),
    u(Some("millimeter"), Some("millimeters"), Some("mm"), None, Some("Millimeters"), None, 1.0, 0.0, 0),
    u(Some("micrometer"), Some("micrometers"), Some("µm"), Some("um"), Some("Micrometers"), None, 0.001, 0.0, SUPPRESS),
];
pub static BUCAMERALENCOLLECTION: UnitCollection = UnitCollection { units: BUCAMERALENDEF, base_unit: 3 };

pub static BUPOWERDEF: &[UnitDef] = &[
    u(Some("gigawatt"), Some("gigawatts"), Some("GW"), None, Some("Gigawatts"), None, 1e9, 0.0, 0),
    u(Some("megawatt"), Some("megawatts"), Some("MW"), None, Some("Megawatts"), None, 1e6, 0.0, CASE_SENSITIVE),
    u(Some("kilowatt"), Some("kilowatts"), Some("kW"), None, Some("Kilowatts"), None, 1e3, 0.0, SUPPRESS),
    u(Some("watt"), Some("watts"), Some("W"), None, Some("Watts"), None, 1.0, 0.0, 0),
    u(Some("milliwatt"), Some("milliwatts"), Some("mW"), None, Some("Milliwatts"), None, 1e-3, 0.0, CASE_SENSITIVE),
    u(Some("microwatt"), Some("microwatts"), Some("µW"), Some("uW"), Some("Microwatts"), None, 1e-6, 0.0, 0),
    u(Some("nanowatt"), Some("nanowatts"), Some("nW"), None, Some("Nanowatts"), None, 1e-9, 0.0, 0),
];
pub static BUPOWERCOLLECTION: UnitCollection = UnitCollection { units: BUPOWERDEF, base_unit: 3 };

pub static BUMETRICTEMPDEF: &[UnitDef] = &[
    u(Some("kelvin"), Some("kelvin"), Some("K"), None, Some("Kelvin"), Some("KELVIN"), 1.0, 0.0, 0),
    u(Some("celsius"), Some("celsius"), Some("°C"), Some("C"), Some("Celsius"), Some("CELSIUS"), 1.0, 273.15, 0),
];
pub static BUMETRICTEMPCOLLECTION: UnitCollection = UnitCollection { units: BUMETRICTEMPDEF, base_unit: 0 };

pub static BUIMPERIALTEMPDEF: &[UnitDef] = &[
    u(Some("kelvin"), Some("kelvin"), Some("K"), None, Some("Kelvin"), Some("KELVIN"), 1.0, 0.0, 0),
    u(Some("fahrenheit"), Some("fahrenheit"), Some("°F"), Some("F"), Some("Fahrenheit"), Some("FAHRENHEIT"), 0.555555555555, 459.67, 0),
];
pub static BUIMPERIALTEMPCOLLECTION: UnitCollection = UnitCollection { units: BUIMPERIALTEMPDEF, base_unit: 1 };

pub static BUCOLORTEMPDEF: &[UnitDef] = &[
    u(Some("kelvin"), Some("kelvin"), Some("K"), None, Some("Kelvin"), Some("KELVIN"), 1.0, 0.0, 0),
];
pub static BUCOLORTEMPCOLLECTION: UnitCollection = UnitCollection { units: BUCOLORTEMPDEF, base_unit: 0 };

pub static BUFREQUENCYDEF: &[UnitDef] = &[
    u(Some("hertz"), Some("hertz"), Some("Hz"), None, Some("Hertz"), Some("HERTZ"), 1.0, 0.0, 0),
    u(Some("kilohertz"), Some("kilohertz"), Some("kHz"), None, Some("Kilohertz"), Some("KILOHERTZ"), 1e3, 0.0, 0),
];
pub static BUFREQUENCYCOLLECTION: UnitCollection = UnitCollection { units: BUFREQUENCYDEF, base_unit: 0 };

pub static BUDECIBELDEF: &[UnitDef] = &[
    u(Some("decibel"), Some("decibels"), Some("dB"), None, Some("Decibels"), Some("DECIBELS"), 1.0, 0.0, 0),
];
pub static BUAUDIOLEVELCOLLECTION: UnitCollection = UnitCollection { units: BUDECIBELDEF, base_unit: 0 };

/// Systems table: [natural, metric, imperial] x unit type.
static UNIT_SYSTEMS: [[Option<&'static UnitCollection>; B_UNIT_TYPE_TOT as usize]; 3] = [
    // Natural: only scene-independent types.
    [
        None, None, None, None, None,
        Some(&BUNATURALROTCOLLECTION),
        Some(&BUNATURALTIMECOLLECTION),
        Some(&BUNATURALTIMECOLLECTION),
        None, None,
        Some(&BUCAMERALENCOLLECTION),
        None, None,
        Some(&BUWAVELENGTHLENCOLLECTION),
        Some(&BUCOLORTEMPCOLLECTION),
        Some(&BUFREQUENCYCOLLECTION),
        Some(&BUWAVELENGTHLENUMCOLLECTION),
        Some(&BUAUDIOLEVELCOLLECTION),
    ],
    // Metric.
    [
        None,
        Some(&BUMETRICLENCOLLECTION),
        Some(&BUMETRICAREACOLLECTION),
        Some(&BUMETRICVOLCOLLECTION),
        Some(&BUMETRICMASSCOLLECTION),
        Some(&BUNATURALROTCOLLECTION),
        Some(&BUNATURALTIMECOLLECTION),
        Some(&BUNATURALTIMECOLLECTION),
        Some(&BUMETRICVELCOLLECTION),
        Some(&BUMETRICACLCOLLECTION),
        Some(&BUCAMERALENCOLLECTION),
        Some(&BUPOWERCOLLECTION),
        Some(&BUMETRICTEMPCOLLECTION),
        Some(&BUWAVELENGTHLENCOLLECTION),
        Some(&BUCOLORTEMPCOLLECTION),
        Some(&BUFREQUENCYCOLLECTION),
        Some(&BUWAVELENGTHLENUMCOLLECTION),
        Some(&BUAUDIOLEVELCOLLECTION),
    ],
    // Imperial.
    [
        None,
        Some(&BUIMPERIALLENCOLLECTION),
        Some(&BUIMPERIALAREACOLLECTION),
        Some(&BUIMPERIALVOLCOLLECTION),
        Some(&BUIMPERIALMASSCOLLECTION),
        Some(&BUNATURALROTCOLLECTION),
        Some(&BUNATURALTIMECOLLECTION),
        Some(&BUNATURALTIMECOLLECTION),
        Some(&BUIMPERIALVELCOLLECTION),
        Some(&BUIMPERIALACLCOLLECTION),
        Some(&BUCAMERALENCOLLECTION),
        Some(&BUPOWERCOLLECTION),
        Some(&BUIMPERIALTEMPCOLLECTION),
        Some(&BUWAVELENGTHLENCOLLECTION),
        Some(&BUCOLORTEMPCOLLECTION),
        Some(&BUFREQUENCYCOLLECTION),
        Some(&BUWAVELENGTHLENUMCOLLECTION),
        Some(&BUAUDIOLEVELCOLLECTION),
    ],
];

const UNIT_SYSTEM_TOT: i32 = 3;

pub fn unit_get_system(system: i32, unit_type: i32) -> Option<&'static UnitCollection> {
    if !(0..UNIT_SYSTEM_TOT).contains(&system) || !(0..B_UNIT_TYPE_TOT).contains(&unit_type) {
        return None;
    }
    UNIT_SYSTEMS[system as usize][unit_type as usize]
}

fn is_valid_unit_collection(usys: Option<&UnitCollection>) -> bool {
    match usys {
        Some(usys) => usys.units.first().map_or(false, |unit| unit.name.is_some()),
        None => false,
    }
}

/// First unit (from `start`) whose scalar the value reaches; suppressed
/// units are skipped when `suppress` is set. Falls back to the base unit.
pub fn unit_best_fit(
    value: f64,
    usys: &'static UnitCollection,
    start: Option<usize>,
    suppress: bool,
) -> (usize, &'static UnitDef) {
    let value_abs = value.abs();
    for (i, unit) in usys.units.iter().enumerate().skip(start.unwrap_or(0)) {
        if suppress && unit.flag & SUPPRESS != 0 {
            continue;
        }
        // TENTH units may display values down to a tenth (0.1mm, not 100um);
        // EPS guards against float error at the boundary (1cm -> 10mm).
        let threshold = if unit.flag & TENTH != 0 {
            unit.scalar * (0.1 - EPS)
        } else {
            unit.scalar * (1.0 - EPS)
        };
        if value_abs >= threshold {
            return (i, unit);
        }
    }
    (usys.base_unit, usys.default_unit())
}

/// Split a value into a whole larger unit plus a remainder in a smaller
/// unit, for "2ft, 3in" style display.
pub fn unit_dual_convert(
    value: f64,
    usys: &'static UnitCollection,
    main_unit: Option<usize>,
) -> ((usize, &'static UnitDef), (usize, &'static UnitDef), f64, f64) {
    let (index_a, unit_a) = match main_unit {
        Some(i) => (i, &usys.units[i]),
        None => unit_best_fit(value, usys, None, true),
    };
    let value_a = (value / unit_a.scalar).trunc() * unit_a.scalar;
    let value_b = value - value_a;
    let (index_b, unit_b) = unit_best_fit(value_b, usys, Some(index_a), true);
    ((index_a, unit_a), (index_b, unit_b), value_a, value_b)
}

/// Digits before the decimal point (at least 1).
fn integer_digits(value: f64) -> i32 {
    let v = value.abs();
    if v < 1.0 {
        1
    } else {
        v.log10().floor() as i32 + 1
    }
}

/// Format one value in one unit. `prec` decimal places, adjusted for
/// significant digits when `variable_width`; trailing zeros are stripped
/// (or replaced by `pad` when it is a space).
pub fn unit_as_string(
    value: f64,
    prec_in: i32,
    variable_width: bool,
    usys: &'static UnitCollection,
    unit: Option<&'static UnitDef>,
    pad: Option<char>,
    do_unit_suffix: bool,
) -> String {
    let unit = match unit {
        Some(unit) => unit,
        None => {
            if value == 0.0 {
                usys.default_unit()
            } else {
                unit_best_fit(value, usys, None, true).1
            }
        }
    };
    let value_conv = value / unit.scalar - unit.bias;
    let mut prec = prec_in;
    if variable_width {
        prec -= integer_digits(value_conv);
    }
    let prec = prec.clamp(0, 6) as usize;
    let mut text = format!("{:.*}", prec, value_conv);

    if prec > 0 && variable_width {
        // Strip trailing zeros, then a bare decimal point.
        let pad_char = pad.unwrap_or('\0');
        let mut chars: Vec<char> = text.chars().collect();
        let mut i = chars.len() as i32 - 1;
        while i > 0 && chars[i as usize] == '0' {
            chars[i as usize] = pad_char;
            i -= 1;
        }
        if i > 0 && chars[i as usize] == '.' {
            chars[i as usize] = pad_char;
        }
        text = chars.into_iter().filter(|c| *c != '\0').collect();
    }

    if do_unit_suffix {
        if unit.flag & NO_SPACE == 0 {
            text.push(' ');
        }
        text.push_str(unit.name_short.unwrap_or(""));
    }
    text
}

fn unit_should_be_split(unit_type: i32) -> bool {
    matches!(
        unit_type,
        B_UNIT_LENGTH
            | B_UNIT_MASS
            | B_UNIT_TIME
            | B_UNIT_CAMERA
            | B_UNIT_WAVELENGTH
            | B_UNIT_WAVELENGTH_UM
    )
}

/// Scene unit settings (DNA `UnitSettings`).
#[derive(Debug, Clone, Copy)]
pub struct UnitSettings {
    pub scale_length: f32,
    pub system: i32,
    pub system_rotation: i32,
    pub flag: i32,
    pub length_unit: i32,
    pub mass_unit: i32,
    pub time_unit: i32,
    pub temperature_unit: i32,
}

impl Default for UnitSettings {
    fn default() -> Self {
        UnitSettings {
            scale_length: 1.0,
            system: USER_UNIT_METRIC,
            system_rotation: USER_UNIT_ROT_DEGREES,
            flag: 0,
            length_unit: USER_UNIT_ADAPTIVE,
            mass_unit: USER_UNIT_ADAPTIVE,
            time_unit: USER_UNIT_ADAPTIVE,
            temperature_unit: USER_UNIT_ADAPTIVE,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PreferredUnits {
    pub system: i32,
    pub rotation: i32,
    pub length: i32,
    pub mass: i32,
    pub time: i32,
    pub temperature: i32,
}

pub fn preferred_units_from_unit_settings(settings: &UnitSettings) -> PreferredUnits {
    PreferredUnits {
        system: settings.system,
        rotation: settings.system_rotation,
        length: settings.length_unit,
        mass: settings.mass_unit,
        time: settings.time_unit,
        temperature: settings.temperature_unit,
    }
}

/// Split-pair formatting; `None` when the remainder unit is not smaller.
pub fn unit_as_string_split_pair(
    value: f64,
    prec: i32,
    variable_width: bool,
    usys: &'static UnitCollection,
    main_unit: Option<usize>,
) -> Option<String> {
    let ((index_a, unit_a), (index_b, unit_b), value_a, value_b) =
        unit_dual_convert(value, usys, main_unit);
    if index_b <= index_a {
        return None;
    }
    let mut text = unit_as_string(value_a, prec, true, usys, Some(unit_a), None, true);
    let mut prec_b = prec;
    if variable_width {
        prec_b -= integer_digits(value_a / unit_b.scalar) - integer_digits(value_b / unit_b.scalar);
        prec_b = prec_b.max(0);
    }
    text.push(' ');
    text.push_str(&unit_as_string(
        value_b,
        prec_b,
        variable_width,
        usys,
        Some(unit_b),
        None,
        true,
    ));
    Some(text)
}

fn is_unit_adaptive(unit_type: i32, units: &PreferredUnits) -> bool {
    match unit_type {
        B_UNIT_LENGTH | B_UNIT_AREA | B_UNIT_VOLUME => units.length == USER_UNIT_ADAPTIVE,
        B_UNIT_MASS => units.mass == USER_UNIT_ADAPTIVE,
        B_UNIT_TIME => units.time == USER_UNIT_ADAPTIVE,
        B_UNIT_TEMPERATURE => units.temperature == USER_UNIT_ADAPTIVE,
        _ => false,
    }
}

fn get_preferred_display_unit_index_if_used(unit_type: i32, units: &PreferredUnits) -> Option<usize> {
    let usys = unit_get_system(units.system, unit_type)?;
    if !is_valid_unit_collection(Some(usys)) || is_unit_adaptive(unit_type, units) {
        return None;
    }
    let max_offset = usys.len() as i32 - 1;
    let index = match unit_type {
        B_UNIT_LENGTH | B_UNIT_AREA | B_UNIT_VOLUME => units.length.min(max_offset),
        B_UNIT_MASS => units.mass.min(max_offset),
        B_UNIT_TIME => units.time.min(max_offset),
        B_UNIT_ROTATION => {
            if units.rotation == USER_UNIT_ROT_DEGREES {
                0
            } else if units.rotation == USER_UNIT_ROT_RADIANS {
                3
            } else {
                return None;
            }
        }
        B_UNIT_TEMPERATURE => units.temperature.min(max_offset),
        _ => return None,
    };
    if index < 0 {
        None
    } else {
        Some(index as usize)
    }
}

fn get_preferred_display_unit_if_used(
    unit_type: i32,
    units: &PreferredUnits,
) -> Option<(usize, &'static UnitDef)> {
    let usys = unit_get_system(units.system, unit_type)?;
    let index = get_preferred_display_unit_index_if_used(unit_type, units)?;
    Some((index, &usys.units[index]))
}

fn unit_as_string_main(
    value: f64,
    prec_in: i32,
    unit_type: i32,
    split: bool,
    pad: bool,
    do_unit_suffix: bool,
    units: &PreferredUnits,
) -> String {
    let (usys, main_unit) = match unit_get_system(units.system, unit_type) {
        Some(usys) if is_valid_unit_collection(Some(usys)) => {
            (usys, get_preferred_display_unit_if_used(unit_type, units))
        }
        _ => (&BUDUMMYCOLLECTION, None),
    };
    let (prec, variable_width) = if prec_in < 0 {
        (-prec_in, false)
    } else {
        (prec_in, true)
    };
    if split && unit_should_be_split(unit_type) {
        if let Some(text) = unit_as_string_split_pair(
            value,
            prec,
            variable_width,
            usys,
            main_unit.map(|(i, _)| i),
        ) {
            return text;
        }
    }
    unit_as_string(
        value,
        prec,
        variable_width,
        usys,
        main_unit.map(|(_, unit)| unit),
        if pad { Some(' ') } else { None },
        do_unit_suffix,
    )
}

/// Human-readable value with adaptive unit choice.
pub fn bke_unit_value_as_string_adaptive(
    value: f64,
    prec: i32,
    system: i32,
    unit_type: i32,
    split: bool,
    pad: bool,
    do_unit_suffix: bool,
) -> String {
    let units = PreferredUnits {
        system,
        rotation: 0,
        length: USER_UNIT_ADAPTIVE,
        mass: USER_UNIT_ADAPTIVE,
        time: USER_UNIT_ADAPTIVE,
        temperature: USER_UNIT_ADAPTIVE,
    };
    unit_as_string_main(value, prec, unit_type, split, pad, do_unit_suffix, &units)
}

/// Value formatted per scene settings. Negative `prec` means fixed width.
pub fn bke_unit_value_as_string(
    value: f64,
    prec: i32,
    unit_type: i32,
    settings: &UnitSettings,
    pad: bool,
    do_unit_suffix: bool,
) -> String {
    let split = settings.flag & USER_UNIT_OPT_SPLIT != 0;
    let units = preferred_units_from_unit_settings(settings);
    unit_as_string_main(value, prec, unit_type, split, pad, do_unit_suffix, &units)
}

pub fn bke_unit_value_as_string_scaled(
    value: f64,
    prec: i32,
    unit_type: i32,
    settings: &UnitSettings,
    pad: bool,
    do_unit_suffix: bool,
) -> String {
    bke_unit_value_as_string(
        bke_unit_value_scale(settings, unit_type, value),
        prec,
        unit_type,
        settings,
        pad,
        do_unit_suffix,
    )
}

/// Apply the scene's spatial scale to length-derived quantities.
pub fn bke_unit_value_scale(settings: &UnitSettings, unit_type: i32, value: f64) -> f64 {
    if settings.system == USER_UNIT_NONE {
        return value;
    }
    let scale = settings.scale_length as f64;
    match unit_type {
        B_UNIT_LENGTH | B_UNIT_VELOCITY | B_UNIT_ACCELERATION => value * scale,
        B_UNIT_AREA | B_UNIT_POWER => value * scale.powi(2),
        B_UNIT_VOLUME | B_UNIT_MASS => value * scale.powi(3),
        // Camera focal length and wavelengths ignore scene scale.
        _ => value,
    }
}

fn isalpha_or_utf8(ch: char) -> bool {
    (ch as u32) >= 128 || ch.is_ascii_alphabetic()
}

/// Find `substr` as a standalone unit token: not preceded or followed by a
/// letter (UTF-8 bytes count as letters, so "µm" never matches plain "m").
/// Returns the byte offset.
pub fn unit_find_str(text: &str, substr: Option<&str>, case_sensitive: bool) -> Option<usize> {
    let substr = substr.filter(|s| !s.is_empty())?;
    let haystack: Vec<char> = text.chars().collect();
    let needle: Vec<char> = substr.chars().collect();
    let eq = |a: char, b: char| {
        if case_sensitive {
            a == b
        } else {
            a.eq_ignore_ascii_case(&b)
        }
    };
    let mut start = 0usize;
    while start + needle.len() <= haystack.len() {
        let mut found = None;
        for i in start..=(haystack.len() - needle.len()) {
            if needle.iter().enumerate().all(|(j, n)| eq(haystack[i + j], *n)) {
                found = Some(i);
                break;
            }
        }
        let i = found?;
        let prev_ok = i == 0 || !isalpha_or_utf8(haystack[i - 1]);
        let next = i + needle.len();
        let next_ok = next >= haystack.len() || !isalpha_or_utf8(haystack[next]);
        if prev_ok && next_ok {
            return Some(haystack[..i].iter().map(|c| c.len_utf8()).sum());
        }
        // Skip past this word and keep searching.
        let mut j = i + 1;
        while j < haystack.len() && isalpha_or_utf8(haystack[j]) {
            j += 1;
        }
        start = j;
    }
    None
}

fn ch_is_op(op: char) -> bool {
    matches!(
        op,
        '+' | '-' | '*' | '/' | '|' | '&' | '~' | '<' | '>' | '^' | '!' | '=' | '%'
    )
}

fn ch_is_op_unary(op: char) -> bool {
    matches!(op, '+' | '-' | '~')
}

/// Offset just after the next '-' that is not scientific notation.
fn find_next_negative(chars: &[char], from: usize) -> Option<usize> {
    let mut i = from;
    while i < chars.len() {
        if chars[i] == '-' {
            if i > 0 && (chars[i - 1] == 'e' || chars[i - 1] == 'E') {
                i += 1;
                continue;
            }
            let mut after = i + 1;
            if after < chars.len() && chars[after] == ' ' {
                after += 1;
            }
            return Some(after);
        }
        i += 1;
    }
    None
}

/// Offset of the next operator at/after `from` (end of string if none).
/// '/' in velocity units and signs in scientific notation are not operators.
fn find_next_op(chars: &[char], from: usize) -> usize {
    let mut i = from;
    while i < chars.len() {
        if ch_is_op(chars[i]) {
            if i > 0 {
                if chars[i] == '/'
                    && matches!(chars[i - 1], 't' | 'T' | 'm' | 'M')
                    && i + 1 < chars.len()
                    && matches!(chars[i + 1], 's' | 'S')
                {
                    i += 1;
                    continue;
                }
                if chars[i - 1] == 'e' || chars[i - 1] == 'E' {
                    i += 1;
                    continue;
                }
                if chars[i - 1] == ' ' {
                    return i - 1;
                }
            }
            return i;
        }
        i += 1;
    }
    chars.len()
}

fn skip_unary_op(chars: &[char], mut i: usize) -> usize {
    while i < chars.len() && (chars[i] == ' ' || ch_is_op_unary(chars[i])) {
        i += 1;
    }
    i
}

/// Parenthesise value blocks after '-' so "-1m50cm" negates the whole
/// block instead of only the first term. Returns whether it changed.
pub fn unit_distribute_negatives(text: &mut String) -> bool {
    let mut chars: Vec<char> = text.chars().collect();
    let mut changed = false;
    let mut from = 0usize;
    while let Some(after_minus) = find_next_negative(&chars, from) {
        changed = true;
        chars.insert(after_minus, '(');
        let close = find_next_op(&chars, skip_unary_op(&chars, after_minus + 1));
        chars.insert(close, ')');
        from = close + 1;
    }
    if changed {
        *text = chars.into_iter().collect();
    }
    changed
}

fn find_previous_non_value_char(chars: &[char], start: usize) -> usize {
    let mut i = start;
    while i > 0 {
        let prev = chars[i - 1];
        if ch_is_op(prev) || prev == '(' || prev == ' ' || prev == ')' {
            return i;
        }
        i -= 1;
    }
    0
}

fn find_end_of_value_chars(chars: &[char], start: usize) -> usize {
    let mut i = start;
    while i < chars.len() && (chars[i].is_ascii_digit() || matches!(chars[i], 'e' | 'E' | '.')) {
        i += 1;
    }
    i
}

fn format_g(value: f64) -> String {
    // %.9g equivalent: 9 significant digits, trimmed.
    if value == 0.0 {
        return "0".to_string();
    }
    let text = format!("{:.8e}", value);
    let (mantissa, exponent) = text.split_once('e').unwrap();
    let exponent: i32 = exponent.parse().unwrap_or(0);
    if (-4..9).contains(&exponent) {
        let decimals = (8 - exponent).max(0) as usize;
        let fixed = format!("{:.*}", decimals, value);
        fixed
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    } else {
        let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
        format!("{}e{}{:02}", mantissa, if exponent < 0 { "-" } else { "+" }, exponent.abs())
    }
}

/// Replace one occurrence of a unit name with `*scalar#` (the '#' marker is
/// resolved to '+' or ' ' at the end). Temperature bias becomes
/// `(value+bias)*scalar`. Returns the offset after the replacement.
fn unit_scale_str(
    text: &mut String,
    scale_pref: f64,
    unit: &UnitDef,
    replace_str: Option<&str>,
    case_sensitive: bool,
    from_byte: usize,
) -> Option<usize> {
    let found_rel = unit_find_str(&text[from_byte..], replace_str, case_sensitive)?;
    let mut found = from_byte + found_rel;
    let replace_len = replace_str.unwrap().len();

    if unit.bias != 0.0 {
        let chars: Vec<char> = text.chars().collect();
        let found_char = text[..found].chars().count();
        let prev_op = find_previous_non_value_char(&chars, found_char);
        let prev_byte: usize = chars[..prev_op].iter().map(|c| c.len_utf8()).sum();
        text.insert(prev_byte, '(');
        found += 1;
        let chars: Vec<char> = text.chars().collect();
        let value_end = find_end_of_value_chars(&chars, prev_op + 2)
            .min(text[..found].chars().count());
        let value_end_byte: usize = chars[..value_end].iter().map(|c| c.len_utf8()).sum();
        let bias_text = format!("+{})", format_g(unit.bias));
        text.insert_str(value_end_byte, &bias_text);
        found += bias_text.len();
    }

    let replacement = format!("*{}{}", format_g(unit.scalar / scale_pref), SEP_CHR);
    text.replace_range(found..found + replace_len, &replacement);
    Some(found + replacement.len())
}

/// Replace all name forms of one unit; returns whether anything changed.
fn unit_replace(text: &mut String, scale_pref: f64, unit: &UnitDef) -> bool {
    let case_sensitive = unit.flag & CASE_SENSITIVE != 0;
    let mut changed = false;
    let forms = [
        (unit.name_short, case_sensitive),
        (unit.name_plural, false),
        (unit.name_alt, case_sensitive),
        (unit.name, false),
    ];
    for (form, sensitive) in forms {
        let mut from = 0usize;
        while let Some(next) = unit_scale_str(text, scale_pref, unit, form, sensitive, from) {
            changed = true;
            from = next;
            if from >= text.len() {
                break;
            }
        }
    }
    changed
}

fn unit_find(text: &str, unit: &UnitDef) -> bool {
    let case_sensitive = unit.flag & CASE_SENSITIVE != 0;
    unit_find_str(text, unit.name_short, case_sensitive).is_some()
        || unit_find_str(text, unit.name_plural, false).is_some()
        || unit_find_str(text, unit.name_alt, case_sensitive).is_some()
        || unit_find_str(text, unit.name, false).is_some()
}

fn unit_find_in_collection(
    usys: &'static UnitCollection,
    text: &str,
) -> Option<&'static UnitDef> {
    usys.units.iter().find(|unit| unit_find(text, unit))
}

/// Default unit inferred from the current or previous string, so
/// "2 + 2mm" means 4mm rather than 2.002m.
fn unit_detect_from_str(
    usys: &'static UnitCollection,
    text: &str,
    text_prev: Option<&str>,
) -> &'static UnitDef {
    if let Some(unit) = unit_find_in_collection(usys, text) {
        return unit;
    }
    if let Some(prev) = text_prev {
        if let Some(unit) = unit_find_in_collection(usys, prev) {
            return unit;
        }
    }
    usys.default_unit()
}

pub fn bke_unit_string_contains_unit(text: &str, unit_type: i32) -> bool {
    for system in 0..UNIT_SYSTEM_TOT {
        if let Some(usys) = unit_get_system(system, unit_type) {
            if is_valid_unit_collection(Some(usys)) && unit_find_in_collection(usys, text).is_some()
            {
                return true;
            }
        }
    }
    false
}

/// Convert a bare value using the preferred (or base) unit.
pub fn bke_unit_apply_preferred_unit(settings: &UnitSettings, unit_type: i32, value: f64) -> f64 {
    let units = preferred_units_from_unit_settings(settings);
    match get_preferred_display_unit_if_used(unit_type, &units) {
        Some((_, unit)) => value * unit.scalar + unit.bias,
        None => value * bke_unit_base_scalar(units.system, unit_type),
    }
}

/// Replace unit names in an expression with arithmetic. Returns the new
/// string and whether a change was made.
pub fn bke_unit_replace_string(
    text_in: &str,
    text_prev: Option<&str>,
    scale_pref: f64,
    system: i32,
    unit_type: i32,
) -> (String, bool) {
    let usys = match unit_get_system(system, unit_type) {
        Some(usys) if is_valid_unit_collection(Some(usys)) => usys,
        _ => return (text_in.to_string(), false),
    };
    let mut text = text_in.to_string();
    let mut changed = unit_distribute_negatives(&mut text);

    let default_unit = unit_detect_from_str(usys, &text, text_prev);
    let scale_pref_base = scale_pref * default_unit.scalar;
    // Apply the default unit to the whole expression.
    text = format!("({})*{}", text, format_g(default_unit.scalar));

    for unit in usys.units {
        if unit_replace(&mut text, scale_pref_base, unit) {
            changed = true;
        }
    }
    // Other systems too, so imperial input works in a metric scene.
    for system_iter in 0..UNIT_SYSTEM_TOT {
        if system_iter == system {
            continue;
        }
        if let Some(usys_iter) = unit_get_system(system_iter, unit_type) {
            for unit in usys_iter.units {
                if unit_replace(&mut text, scale_pref_base, unit) {
                    changed = true;
                }
            }
        }
    }

    // Resolve '#' markers: '+' when another value follows without an
    // operator, otherwise a space.
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, ch) in chars.iter().enumerate() {
        if *ch == SEP_CHR {
            let mut op_found = false;
            for next in &chars[i + 1..] {
                if *next == ' ' || *next == '\t' {
                    continue;
                }
                op_found = ch_is_op(*next) || *next == ',' || *next == ')';
                break;
            }
            out.push(if op_found { ' ' } else { '+' });
        } else {
            out.push(*ch);
        }
    }
    (out, changed)
}

/// Keyboard-friendly form: replace non-ASCII short names with their alt
/// ("10µm" -> "10um").
pub fn bke_unit_name_to_alt(orig: &str, system: i32, unit_type: i32) -> String {
    let mut result = orig.to_string();
    if let Some(usys) = unit_get_system(system, unit_type) {
        for unit in usys.units {
            if let (Some(alt), Some(short)) = (unit.name_alt, unit.name_short) {
                let case_sensitive = unit.flag & CASE_SENSITIVE != 0;
                if let Some(offset) = unit_find_str(&result, Some(short), case_sensitive) {
                    result.replace_range(offset..offset + short.len(), alt);
                }
            }
        }
    }
    result
}

pub fn bke_unit_closest_scalar(value: f64, system: i32, unit_type: i32) -> f64 {
    match unit_get_system(system, unit_type) {
        Some(usys) => unit_best_fit(value, usys, None, true).1.scalar,
        None => -1.0,
    }
}

pub fn bke_unit_base_scalar(system: i32, unit_type: i32) -> f64 {
    match unit_get_system(system, unit_type) {
        Some(usys) => usys.default_unit().scalar,
        None => 1.0,
    }
}

pub fn bke_unit_is_valid(system: i32, unit_type: i32) -> bool {
    !(system < 0 || system > UNIT_SYSTEM_TOT || unit_type < 0 || unit_type > B_UNIT_TYPE_TOT)
}

pub fn bke_unit_system_has_type(system: i32, unit_type: i32) -> bool {
    unit_get_system(system, unit_type).is_some()
}

pub fn bke_unit_system_get(system: i32, unit_type: i32) -> Option<&'static UnitCollection> {
    unit_get_system(system, unit_type)
}

pub fn bke_unit_base_get(usys: &UnitCollection) -> usize {
    usys.base_unit
}

pub fn bke_unit_base_of_type_get(system: i32, unit_type: i32) -> Option<usize> {
    unit_get_system(system, unit_type).map(|usys| usys.base_unit)
}

pub fn bke_preffered_unit_of_type_or_base_get(settings: &UnitSettings, unit_type: i32) -> Option<usize> {
    let units = preferred_units_from_unit_settings(settings);
    match get_preferred_display_unit_index_if_used(unit_type, &units) {
        Some(index) => Some(index),
        None => bke_unit_base_of_type_get(units.system, unit_type),
    }
}

pub fn bke_unit_name_get(usys: &UnitCollection, index: usize) -> Option<&'static str> {
    usys.units.get(index).and_then(|unit| unit.name)
}
pub fn bke_unit_display_name_get(usys: &UnitCollection, index: usize) -> Option<&'static str> {
    usys.units.get(index).and_then(|unit| unit.name_display)
}
pub fn bke_unit_display_name_short_get(
    usys: &UnitCollection,
    index: usize,
) -> Option<&'static str> {
    usys.units.get(index).and_then(|unit| unit.name_short)
}
pub fn bke_unit_identifier_get(usys: &UnitCollection, index: usize) -> Option<&'static str> {
    usys.units.get(index).and_then(|unit| unit.identifier)
}
pub fn bke_unit_scalar_get(usys: &UnitCollection, index: usize) -> Option<f64> {
    usys.units.get(index).map(|unit| unit.scalar)
}
pub fn bke_unit_is_suppressed(usys: &UnitCollection, index: usize) -> bool {
    usys.units
        .get(index)
        .map_or(false, |unit| unit.flag & SUPPRESS != 0)
}
pub fn bke_unit_is_adaptive(settings: &UnitSettings, unit_type: i32) -> bool {
    is_unit_adaptive(unit_type, &preferred_units_from_unit_settings(settings))
}

/// Linear coefficients raw = (value + bias) * scalar for the preferred
/// unit; adaptive preference uses the base unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitConversion {
    pub scalar: f64,
    pub bias: f64,
}

impl Default for UnitConversion {
    fn default() -> Self {
        UnitConversion {
            scalar: 1.0,
            bias: 0.0,
        }
    }
}

pub fn bke_unit_preferred_conversion_get(
    settings: &UnitSettings,
    unit_type: i32,
) -> UnitConversion {
    let units = preferred_units_from_unit_settings(settings);
    let usys = match unit_get_system(units.system, unit_type) {
        Some(usys) if is_valid_unit_collection(Some(usys)) => usys,
        _ => return UnitConversion::default(),
    };
    let unit = match get_preferred_display_unit_if_used(unit_type, &units) {
        Some((_, unit)) => unit,
        None => usys.default_unit(),
    };
    UnitConversion {
        scalar: unit.scalar,
        bias: unit.bias,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metric() -> UnitSettings {
        UnitSettings::default()
    }

    #[test]
    fn adaptive_length_formatting() {
        assert_eq!(
            bke_unit_value_as_string_adaptive(1.5, 3, USER_UNIT_METRIC, B_UNIT_LENGTH, false, false, true),
            "1.5 m"
        );
        assert_eq!(
            bke_unit_value_as_string_adaptive(0.01, 3, USER_UNIT_METRIC, B_UNIT_LENGTH, false, false, true),
            "1 cm"
        );
        assert_eq!(
            bke_unit_value_as_string_adaptive(1500.0, 3, USER_UNIT_METRIC, B_UNIT_LENGTH, false, false, true),
            "1.5 km"
        );
        assert_eq!(
            bke_unit_value_as_string_adaptive(0.0, 3, USER_UNIT_METRIC, B_UNIT_LENGTH, false, false, true),
            "0 m"
        );
    }

    #[test]
    fn imperial_split_pair() {
        // 5'2" in metres, split display.
        let value = 5.0 * 0.3048 + 2.0 * 0.0254;
        let text = bke_unit_value_as_string_adaptive(
            value,
            3,
            USER_UNIT_IMPERIAL,
            B_UNIT_LENGTH,
            true,
            false,
            true,
        );
        assert_eq!(text, "5' 2\"");
    }

    #[test]
    fn preferred_unit_and_scale() {
        let mut settings = metric();
        settings.length_unit = 5; // centimetres in metric length table
        assert_eq!(
            bke_unit_value_as_string(1.5, 3, B_UNIT_LENGTH, &settings, false, true),
            "150 cm"
        );
        settings.scale_length = 0.01;
        // scale_length is f32 upstream; 0.01f32 scaled by 100 differs
        // from 1.0 by ~2.2e-8, so 1e-9 is unattainable.
        assert!((bke_unit_value_scale(&settings, B_UNIT_LENGTH, 100.0) - 1.0).abs() < 1e-6);
        assert!((bke_unit_value_scale(&settings, B_UNIT_AREA, 10000.0) - 1.0).abs() < 1e-6);
        settings.system = USER_UNIT_NONE;
        assert_eq!(bke_unit_value_scale(&settings, B_UNIT_LENGTH, 100.0), 100.0);
    }

    #[test]
    fn temperature_bias_formatting() {
        // 273.15 K is 0 °C; metric temperature base is kelvin, preferred
        // index 1 is celsius.
        let mut settings = metric();
        settings.temperature_unit = 1;
        assert_eq!(
            bke_unit_value_as_string(273.15, 3, B_UNIT_TEMPERATURE, &settings, false, true),
            "0 °C"
        );
    }

    #[test]
    fn replace_string_arithmetic() {
        let (text, changed) =
            bke_unit_replace_string("10.1km", None, 1.0, USER_UNIT_METRIC, B_UNIT_LENGTH);
        assert!(changed);
        assert_eq!(text, "(10.1*1 )*1000");
        let (text, _) = bke_unit_replace_string("5'2\"", None, 1.0, USER_UNIT_IMPERIAL, B_UNIT_LENGTH);
        // Upstream SEP_CHR '#' is replaced in place by '+' (next is a
        // value) or ' ' (next is an operator/')'), adding no space.
        assert_eq!(text, "(5*1+2*0.0833333333 )*0.3048");
        let (text, _) = bke_unit_replace_string("-1m50cm", None, 1.0, USER_UNIT_METRIC, B_UNIT_LENGTH);
        assert_eq!(text, "(-(1*1+50*0.01 ))*1");
    }

    #[test]
    fn contains_and_alt_names() {
        assert!(bke_unit_string_contains_unit("2mm", B_UNIT_LENGTH));
        assert!(!bke_unit_string_contains_unit("2xyz", B_UNIT_LENGTH));
        assert_eq!(
            bke_unit_name_to_alt("10µm", USER_UNIT_METRIC, B_UNIT_LENGTH),
            "10um"
        );
        // "µm" must not be matched as plain "m" first.
        assert_eq!(unit_find_str("10µm", Some("m"), false), None);
    }

    #[test]
    fn scalars_and_validity() {
        assert_eq!(bke_unit_base_scalar(USER_UNIT_METRIC, B_UNIT_LENGTH), 1.0);
        assert_eq!(bke_unit_closest_scalar(0.005, USER_UNIT_METRIC, B_UNIT_LENGTH), 0.001);
        assert!(bke_unit_is_valid(USER_UNIT_METRIC, B_UNIT_LENGTH));
        assert!(bke_unit_system_has_type(USER_UNIT_METRIC, B_UNIT_LENGTH));
        assert!(!bke_unit_system_has_type(USER_UNIT_NONE, B_UNIT_LENGTH));
        assert!(bke_unit_system_has_type(USER_UNIT_NONE, B_UNIT_ROTATION));
    }
}
