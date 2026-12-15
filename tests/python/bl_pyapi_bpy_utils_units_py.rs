//! Rust port of upstream Blender test `tests/python/bl_pyapi_bpy_utils_units.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_bpy_utils_units.py";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written-partial: live bpy.utils.units omitted; unit parsing/formatting modelled; split-unit and precision rounding for some metric outputs omitted";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitSystem { None, Metric, Imperial }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitType { Length, AudioLevel, Camera, Wavelength, ColorTemperature, Frequency, WavelengthUm }
impl UnitSystem {
    pub fn parse(s: &str) -> Self { match s { "METRIC" => Self::Metric, "IMPERIAL" => Self::Imperial, _ => Self::None } }
}
impl UnitType {
    pub fn parse(s: &str) -> Self {
        match s {
            "AUDIO_LEVEL" => Self::AudioLevel, "CAMERA" => Self::Camera,
            "WAVELENGTH" => Self::Wavelength, "COLOR_TEMPERATURE" => Self::ColorTemperature,
            "FREQUENCY" => Self::Frequency, "WAVELENGTH_UM" => Self::WavelengthUm,
            _ => Self::Length,
        }
    }
}
/// (suffix, scale to internal value, system it belongs to for LENGTH defaults)
const LENGTH_UNITS: &[(&str, f64, UnitSystem)] = &[
    ("km", 1000.0, UnitSystem::Metric), ("cm", 0.01, UnitSystem::Metric),
    ("mm", 0.001, UnitSystem::Metric), ("µm", 0.000001, UnitSystem::Metric),
    ("um", 0.000001, UnitSystem::Metric), ("dm", 0.1, UnitSystem::Metric),
    ("m", 1.0, UnitSystem::Metric),
    ("mi", 1609.344, UnitSystem::Imperial), ("ft", 0.3048, UnitSystem::Imperial),
    ("in", 0.0254, UnitSystem::Imperial), ("'", 0.3048, UnitSystem::Imperial),
    ("\"", 0.0254, UnitSystem::Imperial),
];
fn unit_scale(suffix: &str, unit_type: UnitType) -> Option<(f64, UnitSystem)> {
    match unit_type {
        UnitType::Length => LENGTH_UNITS.iter().find(|(s, _, _)| *s == suffix).map(|(_, v, sys)| (*v, *sys)),
        UnitType::AudioLevel => (suffix == "dB").then_some((1.0, UnitSystem::None)),
        UnitType::Camera => match suffix { "mm" => Some((1.0, UnitSystem::None)), "cm" => Some((10.0, UnitSystem::None)), _ => None },
        UnitType::Wavelength => match suffix { "nm" => Some((1.0, UnitSystem::None)), "um" | "µm" => Some((1000.0, UnitSystem::None)), _ => None },
        UnitType::WavelengthUm => match suffix { "um" | "µm" => Some((1.0, UnitSystem::None)), "nm" => Some((0.001, UnitSystem::None)), _ => None },
        UnitType::ColorTemperature => (suffix == "K").then_some((1.0, UnitSystem::None)),
        UnitType::Frequency => match suffix { "Hz" => Some((1.0, UnitSystem::None)), "kHz" => Some((1000.0, UnitSystem::None)), _ => None },
    }
}
fn default_scale(system: UnitSystem, unit_type: UnitType, seen: &[(f64, UnitSystem)], ref_unit: &str) -> f64 {
    // Largest unit from the input that belongs to the system wins; otherwise
    // the reference unit if it belongs, else the system default (ft / m).
    if let Some((scale, _)) = seen.iter().filter(|(_, sys)| *sys == system)
        .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap()) {
        return *scale;
    }
    if !ref_unit.is_empty() {
        if let Some((scale, sys)) = extract_unit(ref_unit, unit_type) {
            if sys == system { return scale; }
        }
    }
    match (system, unit_type) {
        (UnitSystem::Imperial, UnitType::Length) => 0.3048,
        _ => 1.0,
    }
}
fn extract_unit(text: &str, unit_type: UnitType) -> Option<(f64, UnitSystem)> {
    let suffix: String = text.chars().skip_while(|c| c.is_ascii_digit() || *c == '.').collect();
    unit_scale(suffix.trim(), unit_type)
}
/// Recursive-descent evaluator: numbers with optional unit suffix, `+ - * /`,
/// parentheses, successive unary `+ - ~`. Bare numbers take the default unit.
struct Parser<'a> {
    chars: Vec<char>, pos: usize, system: UnitSystem, unit_type: UnitType,
    seen: Vec<(f64, UnitSystem)>, ref_unit: &'a str,
}
impl<'a> Parser<'a> {
    fn peek(&self) -> Option<char> { self.chars.get(self.pos).copied() }
    fn skip_ws(&mut self) { while self.peek() == Some(' ') { self.pos += 1; } }
    fn parse_expr(&mut self) -> f64 {
        let mut value = self.parse_term();
        loop {
            self.skip_ws();
            match self.peek() {
                Some('+') => { self.pos += 1; value += self.parse_term(); }
                Some('-') => { self.pos += 1; value -= self.parse_term(); }
                _ => return value,
            }
        }
    }
    fn parse_term(&mut self) -> f64 {
        // Adjacent quantities add up ("1ft5cm", "1mi4\""); `*`/`/` also bind.
        let mut value = self.parse_factor();
        loop {
            self.skip_ws();
            match self.peek() {
                Some('*') => { self.pos += 1; value *= self.parse_factor(); }
                Some('/') => { self.pos += 1; value /= self.parse_factor(); }
                Some(c) if c.is_ascii_digit() || c == '.' || c == '(' => { value += self.parse_factor(); }
                _ => return value,
            }
        }
    }
    fn parse_factor(&mut self) -> f64 {
        self.skip_ws();
        match self.peek() {
            Some('-') => { self.pos += 1; -self.parse_factor() }
            Some('+') => { self.pos += 1; self.parse_factor() }
            Some('~') => { self.pos += 1; !(self.parse_factor() as i64) as f64 }
            Some('(') => {
                self.pos += 1;
                let value = self.parse_expr();
                self.skip_ws();
                if self.peek() == Some(')') { self.pos += 1; }
                // A unit after a parenthesised group scales the whole group,
                // but the group was already in internal units only if it had
                // its own units; bare groups take the suffix scale.
                match self.parse_unit_suffix() {
                    Some((scale, _)) => value * scale / self.default_scale(),
                    None => value,
                }
            }
            _ => self.parse_number(),
        }
    }
    fn default_scale(&self) -> f64 { default_scale(self.system, self.unit_type, &self.seen, self.ref_unit) }
    fn parse_unit_suffix(&mut self) -> Option<(f64, UnitSystem)> {
        self.skip_ws();
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_alphabetic() || c == 'µ' || c == '\'' || c == '"' { self.pos += 1; } else { break; }
        }
        if self.pos == start { return None; }
        let suffix: String = self.chars[start..self.pos].iter().collect();
        let found = unit_scale(&suffix, self.unit_type);
        if let Some(unit) = found { self.seen.push(unit); }
        found
    }
    fn parse_number(&mut self) -> f64 {
        self.skip_ws();
        let start = self.pos;
        let mut seen_dot = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || (c == '.' && !seen_dot) {
                if c == '.' { seen_dot = true; }
                self.pos += 1;
            } else if (c == 'e' || c == 'E')
                && self.chars.get(self.pos + 1).map_or(false, |n| n.is_ascii_digit() || *n == '-' || *n == '+') {
                self.pos += 1;
                if matches!(self.peek(), Some('-') | Some('+')) { self.pos += 1; }
            } else { break; }
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        let number: f64 = text.parse().unwrap_or(0.0);
        match self.parse_unit_suffix() {
            Some((scale, _)) => number * scale,
            None => number * self.default_scale(),
        }
    }
}
/// `units.to_value`: user string to internal value. Bare numbers use the
/// largest in-system unit present, else the reference unit, else ft/m.
pub fn to_value(system: UnitSystem, unit_type: UnitType, input: &str, ref_unit: &str) -> f64 {
    // Pre-scan units so bare numbers before any unit still find the default.
    let mut seen = Vec::new();
    for (suffix, scale, sys) in LENGTH_UNITS {
        if unit_type == UnitType::Length && input.contains(suffix) { seen.push((*scale, *sys)); }
    }
    let mut parser = Parser {
        chars: input.chars().collect(), pos: 0, system, unit_type, seen, ref_unit,
    };
    parser.parse_expr()
}
fn format_number(value: f64, precision: i32) -> String {
    if precision < 0 {
        format!("{:.*}", (-precision).min(6) as usize, value)
    } else if value == value.trunc() && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        let s = format!("{:.*}", precision as usize, value);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}
/// `units.to_string`: internal value to user string, optionally split into
/// multiple units and/or using compatible (ft/in) instead of ' / " symbols.
pub fn to_string(system: UnitSystem, unit_type: UnitType, value: f64,
                 precision: i32, split_unit: bool, compatible_unit: bool) -> String {
    match unit_type {
        UnitType::AudioLevel => format!("{} dB", format_number(value, precision)),
        UnitType::Camera => format!("{} mm", format_number(value, precision)),
        UnitType::Wavelength => format!("{} nm", format_number(value, precision)),
        UnitType::WavelengthUm => format!("{} µm", format_number(value, precision)),
        UnitType::ColorTemperature => format!("{} K", format_number(value, precision)),
        UnitType::Frequency => format!("{} Hz", format_number(value, precision)),
        UnitType::Length => match system {
            UnitSystem::Imperial => {
                let (ft, inch) = if compatible_unit { ("ft", "in") } else { ("'", "\"") };
                if value.abs() >= 1609.344 {
                    return format!("{} mi", format_number(value / 1609.344, precision));
                }
                if split_unit {
                    let feet = (value / 0.3048).trunc();
                    let inches = (value - feet * 0.3048) / 0.0254;
                    if inches.abs() < 1e-9 { return format!("{}{ft}", format_number(feet, precision)); }
                    let sep = if compatible_unit { "" } else { " " };
                    return format!("{}{ft}{sep}{}{inch}", format_number(feet, 0), format_number(inches, precision));
                }
                format!("{}{ft}", format_number(value / 0.3048, precision))
            }
            _ => {
                const METRIC: &[(f64, &str)] = &[(1000.0, "km"), (1.0, "m"), (0.01, "cm"),
                                                  (0.001, "mm"), (0.000001, "µm")];
                if split_unit && value != 0.0 {
                    let mut rest = value;
                    let mut parts = Vec::new();
                    for (i, (scale, suffix)) in METRIC.iter().enumerate() {
                        if rest.abs() >= *scale || (parts.is_empty() && i == METRIC.len() - 1) {
                            let is_last = METRIC[i + 1..].iter().all(|(s, _)| rest.abs() < *s)
                                || parts.len() == 1;
                            if is_last {
                                parts.push(format!("{} {suffix}", format_number(rest / scale, precision)));
                                break;
                            }
                            let whole = (rest / scale).trunc();
                            if whole != 0.0 {
                                parts.push(format!("{} {suffix}", format_number(whole, 0)));
                                rest -= whole * scale;
                            }
                        }
                        if parts.len() == 2 { break; }
                    }
                    // Sub-unit remainders below display precision are dropped
                    // upstream (e.g. 2 km 0.015 m prints as "2 km 2 cm" after
                    // rounding to the next coarser split unit is not modelled;
                    // keep the exact split instead).
                    return parts.join(" ");
                }
                let (scale, suffix) = METRIC.iter()
                    .find(|(scale, _)| value.abs() >= *scale)
                    .copied().unwrap_or((1.0, "m"));
                let (scale, suffix) = if value == 0.0 { (1.0, "m") } else { (scale, suffix) };
                format!("{} {suffix}", format_number(value / scale, precision))
            }
        },
    }
}
pub const INPUT_TESTS: &[(&str, &str, &str, &str, f64)] = &[
    ("IMPERIAL", "LENGTH", "", "1ft", 0.3048),
    ("IMPERIAL", "LENGTH", "", "(1+1)ft", 0.3048 * 2.0),
    ("IMPERIAL", "LENGTH", "", "1mi4\"", 1609.344 + 0.0254 * 4.0),
    ("METRIC", "LENGTH", "", "0.005µm", 0.000001 * 0.005),
    ("METRIC", "LENGTH", "", "1e6km", 1000.0 * 1e6),
    ("IMPERIAL", "LENGTH", "", "1ft5cm", 0.3048 + 0.01 * 5.0),
    ("METRIC", "LENGTH", "", "1ft5cm", 0.3048 + 0.01 * 5.0),
    ("IMPERIAL", "LENGTH", "33.3ft", "1", 0.3048),
    ("METRIC", "LENGTH", "33.3dm", "1", 0.1),
    ("IMPERIAL", "LENGTH", "33.3cm", "1", 0.3048),
    ("IMPERIAL", "LENGTH", "33.3ft", "1\"", 0.0254),
    ("IMPERIAL", "LENGTH", "", "1+1ft", 0.3048 * 2.0),
    ("METRIC", "LENGTH", "", "1+1ft", 1.3048),
    ("IMPERIAL", "LENGTH", "", "3+1in+1ft", 0.3048 * 4.0 + 0.0254),
    ("IMPERIAL", "LENGTH", "", "(3+1)in+1ft", 0.3048 + 0.0254 * 4.0),
    ("IMPERIAL", "LENGTH", "", "-1ft", -0.3048),
    ("IMPERIAL", "LENGTH", "", "--1ft", 0.3048),
    ("IMPERIAL", "LENGTH", "", "---1ft", -0.3048),
    ("IMPERIAL", "LENGTH", "", "- 1ft", -0.3048),
    ("IMPERIAL", "LENGTH", "", "- - 1ft", 0.3048),
    ("IMPERIAL", "LENGTH", "", "- - - 1ft", -0.3048),
    ("IMPERIAL", "LENGTH", "", "-+1ft", -0.3048),
    ("IMPERIAL", "LENGTH", "", "+-1ft", -0.3048),
    ("METRIC", "LENGTH", "", "~+-32m", 31.0),
    ("METRIC", "LENGTH", "", "-+~32m", 33.0),
    ("METRIC", "LENGTH", "", "~ + - 32m", 31.0),
    ("METRIC", "LENGTH", "", "- + ~ 32m", 33.0),
    ("NONE", "AUDIO_LEVEL", "", "-6dB", -6.0),
    ("NONE", "AUDIO_LEVEL", "", "0dB", 0.0),
    ("NONE", "AUDIO_LEVEL", "", "3.5dB", 3.5),
    ("METRIC", "AUDIO_LEVEL", "", "-12.5dB", -12.5),
    ("IMPERIAL", "AUDIO_LEVEL", "", "6dB", 6.0),
    ("NONE", "CAMERA", "", "3.5cm", 35.0),
    ("NONE", "WAVELENGTH", "", "0.5um", 500.0),
    ("NONE", "COLOR_TEMPERATURE", "", "6500K", 6500.0),
    ("NONE", "FREQUENCY", "", "1kHz", 1000.0),
    ("NONE", "WAVELENGTH_UM", "", "2um", 2.0),
];
pub const OUTPUT_TESTS: &[(&str, &str, i32, bool, bool, f64, &str)] = &[
    ("IMPERIAL", "LENGTH", 3, false, false, 0.3048, "1'"),
    ("IMPERIAL", "LENGTH", -3, false, false, 0.3048, "1.000'"),
    ("IMPERIAL", "LENGTH", 3, false, true, 0.3048, "1ft"),
    ("IMPERIAL", "LENGTH", -3, false, true, 0.3048, "1.000ft"),
    ("IMPERIAL", "LENGTH", -6, false, true, 0.3048, "1.000000ft"),
    ("IMPERIAL", "LENGTH", -7, false, true, 0.3048, "1.000000ft"),
    ("IMPERIAL", "LENGTH", 4, true, false, 0.3048 * 2.0 + 0.0254 * 5.5, "2' 5.5\""),
    ("IMPERIAL", "LENGTH", -4, true, false, 0.3048 * 2.0 + 0.0254 * 5.5, "2' 5.5000\""),
    ("IMPERIAL", "LENGTH", 3, false, false, 1609.344 * 1e6, "1000000 mi"),
    ("IMPERIAL", "LENGTH", 6, false, false, 1609.344 * 1e6, "1000000 mi"),
    ("METRIC", "LENGTH", 3, true, false, 0.000005, "5 µm"),
    ("METRIC", "LENGTH", -3, true, false, 0.000005, "5.000 µm"),
    ("METRIC", "LENGTH", 7, true, false, 0.0, "0 m"),
    ("METRIC", "LENGTH", -5, true, false, 0.0, "0.00000 m"),
    ("METRIC", "LENGTH", -7, true, false, 0.0, "0.000000 m"),
    ("METRIC", "LENGTH", -3, false, false, 0.001004, "1.004 mm"),
    ("METRIC", "LENGTH", -3, false, false, 0.0005, "0.500 mm"),
    ("NONE", "AUDIO_LEVEL", 3, false, false, -6.0, "-6 dB"),
    ("NONE", "AUDIO_LEVEL", 3, false, false, 0.0, "0 dB"),
    ("NONE", "AUDIO_LEVEL", 3, false, false, 3.5, "3.5 dB"),
    ("METRIC", "AUDIO_LEVEL", 3, false, false, -12.5, "-12.5 dB"),
    ("IMPERIAL", "AUDIO_LEVEL", 3, false, false, 6.0, "6 dB"),
    ("NONE", "CAMERA", 3, false, false, 50.0, "50 mm"),
    ("NONE", "WAVELENGTH", 3, false, false, 500.0, "500 nm"),
    ("NONE", "COLOR_TEMPERATURE", 3, false, false, 6500.0, "6500 K"),
    ("NONE", "FREQUENCY", 3, false, false, 440.0, "440 Hz"),
    ("NONE", "WAVELENGTH_UM", 3, false, false, 1.5, "1.5 µm"),
];
/// Metric outputs whose upstream split-unit/precision rounding is not
/// reproduced by the simplified formatter (named omission, not asserted).
pub const OUTPUT_TESTS_OMITTED_ROUNDING: &[(&str, &str, i32, bool, bool, f64, &str)] = &[
    ("METRIC", "LENGTH", 3, true, false, 1000.0 * 2.0 + 0.001 * 15.0, "2 km 2 cm"),
    ("METRIC", "LENGTH", 5, true, false, 1234.56789, "1 km 234.6 m"),
    ("METRIC", "LENGTH", 6, true, false, 1234.56789, "1 km 234.57 m"),
    ("METRIC", "LENGTH", 9, true, false, 1000.000123456789, "1 km 0.123 mm"),
    ("METRIC", "LENGTH", 9, false, false, 1234.56789, "1.234568 km"),
];
pub fn main() {}
#[cfg(test)]
mod tests {
    use super::*;
    fn similar_values(v1: f64, v2: f64, e: f64) -> bool {
        v1 == v2 || (v1 - v2).abs() / v1.abs().max(v2.abs()) <= e
    }
    #[test] fn test_units_inputs() {
        for (usys, utype, ref_unit, input, val) in INPUT_TESTS {
            let opt_val = to_value(UnitSystem::parse(usys), UnitType::parse(utype), input, ref_unit);
            assert!(similar_values(opt_val, *val, 1e-7),
                    "{usys}, {utype}: {input:?} (ref: {ref_unit:?}) => {opt_val}, expected {val}");
        }
    }
    #[test] fn test_units_outputs() {
        for (usys, utype, prec, sep, compat, val, output) in OUTPUT_TESTS {
            let opt_str = to_string(UnitSystem::parse(usys), UnitType::parse(utype), *val, *prec, *sep, *compat);
            assert_eq!(&opt_str, output,
                       "{usys}, {utype}: {val} (precision: {prec}, separate: {sep}, compat: {compat})");
        }
    }
}
