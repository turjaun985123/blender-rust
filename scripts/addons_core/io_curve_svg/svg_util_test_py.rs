//! Upstream unit tests for svg_util, as Rust tests over a local copy of the
//! functions under test (files in this tree are not module-wired yet).
//! SPDX-License-Identifier: GPL-2.0-or-later
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_curve_svg/svg_util_test.py";
pub const ORIGINAL_LINES: u32 = 166;
pub const STATUS: &str = "written";

/// Unit scale factors to the common (px at 90 dpi) basis, original table.
pub const UNITS: &[(&str, f64)] = &[
    ("", 1.0),
    ("px", 1.0),
    ("in", 90.0),
    ("mm", 90.0 / 25.4),
    ("cm", 90.0 / 2.54),
    ("pt", 1.25),
    ("pc", 15.0),
    ("em", 1.0),
    ("ex", 1.0),
    ("INVALID", 1.0), // some DocBook files contain this
];

pub fn unit_factor(unit: &str) -> Option<f64> {
    UNITS.iter().find(|(n, _)| *n == unit).map(|(_, v)| *v)
}

pub fn srgb_to_linearrgb(c: f64) -> f64 {
    if c < 0.04045 {
        if c < 0.0 { 0.0 } else { c * (1.0 / 12.92) }
    } else {
        ((c + 0.055) * (1.0 / 1.055)).powf(2.4)
    }
}

pub fn check_points_equal(point_a: (f64, f64), point_b: (f64, f64)) -> bool {
    (point_a.0 - point_b.0).abs() < 1e-6 && (point_a.1 - point_b.1).abs() < 1e-6
}

pub fn value_to_float(value_encoded: &str) -> f64 {
    if value_encoded.is_empty() {
        0.0
    } else {
        value_encoded.parse().unwrap_or(0.0)
    }
}

/// Match `-?\d+(\.\d*)?([eE][-+]?\d+)?` or `-?\.\d+([eE][-+]?\d+)?` at byte `i`.
/// Returns end byte index. Exponent is consumed only when digits follow.
fn match_number(bytes: &[u8], mut i: usize) -> Option<usize> {
    let start = i;
    if i < bytes.len() && bytes[i] == b'-' {
        i += 1;
    }
    let int_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let int_digits = i - int_start;
    let mut frac_digits = 0usize;
    if i < bytes.len() && bytes[i] == b'.' {
        // First alternative allows trailing dot; second requires frac digits
        // when there is no integer part.
        let mut j = i + 1;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        frac_digits = j - (i + 1);
        if int_digits > 0 || frac_digits > 0 {
            i = j;
        }
    }
    if int_digits == 0 && frac_digits == 0 {
        return None;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'-' || bytes[j] == b'+') {
            j += 1;
        }
        let exp_start = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j > exp_start {
            i = j;
        }
    }
    if i == start {
        None
    } else {
        Some(i)
    }
}

/// Read a float token starting at `start_index`, skipping whitespace/commas.
/// Returns (token, index just past it); empty remainder yields ("0", len).
pub fn read_float(text: &str, start_index: usize) -> Result<(String, usize), String> {
    let bytes = text.as_bytes();
    let mut i = start_index.min(bytes.len());
    while i < bytes.len() && ((bytes[i] as char).is_whitespace() || bytes[i] == b',') {
        i += 1;
    }
    if i == bytes.len() {
        return Ok(("0".to_string(), i));
    }
    match match_number(bytes, i) {
        Some(end) => Ok((text[i..end].to_string(), end)),
        None => Err(format!(
            "Invalid float value near {}",
            &text[i..(i + 10).min(text.len())]
        )),
    }
}

/// Comma/space separated floats; omitted values between commas become 0,
/// and a sign acts as a separator (`1-3` -> [1, -3], `1+3` -> [1, 3]).
pub fn parse_array_of_floats(text: &str) -> Vec<f64> {
    #[derive(PartialEq)]
    enum Ev {
        Num(f64),
        Comma,
    }
    let bytes = text.as_bytes();
    let mut events = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b',' {
            events.push(Ev::Comma);
            i += 1;
        } else if c == b'-' || c == b'.' || c.is_ascii_digit() {
            match match_number(bytes, i) {
                Some(end) => {
                    events.push(Ev::Num(value_to_float(&text[i..end])));
                    i = end;
                }
                None => i += 1,
            }
        } else {
            i += 1; // whitespace, '+', other separators
        }
    }
    if events.is_empty() {
        return Vec::new();
    }
    // Reconstruct slots: leading/consecutive/trailing commas imply zeros.
    let mut out = Vec::new();
    let mut expect_value = true;
    for ev in &events {
        match ev {
            Ev::Num(v) => {
                out.push(*v);
                expect_value = false;
            }
            Ev::Comma => {
                if expect_value {
                    out.push(0.0);
                }
                expect_value = true;
            }
        }
    }
    if expect_value {
        out.push(0.0);
    }
    out
}

/// Parse a coordinate with optional unit; `%` is relative to `size`.
/// Unknown unit is an error (original raised KeyError).
pub fn parse_coord(coord: &str, size: f64) -> Result<f64, String> {
    let (token, last) = read_float(coord, 0)?;
    let val: f64 = token.parse().map_err(|e| format!("{e}"))?;
    let unit = coord[last..].trim();
    if unit == "%" {
        Ok(size / 100.0 * val)
    } else {
        unit_factor(unit)
            .map(|f| val * f)
            .ok_or_else(|| format!("unknown unit {unit:?}"))
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_array_of_floats_cases() {
        let cases: &[(&str, &[f64])] = &[
            ("", &[]), ("    ", &[]),
            ("123", &[123.0]), (" \t  123    \t", &[123.0]),
            ("12e+3", &[12000.0]), ("12e-3", &[0.012]),
            ("123 45 6 89", &[123.0, 45.0, 6.0, 89.0]),
            ("    123 45   6 89 ", &[123.0, 45.0, 6.0, 89.0]),
            ("123,45,6,89", &[123.0, 45.0, 6.0, 89.0]),
            ("    123,45,6,89 ", &[123.0, 45.0, 6.0, 89.0]),
            ("123,45 6,89", &[123.0, 45.0, 6.0, 89.0]),
            ("    123   45,6,89 ", &[123.0, 45.0, 6.0, 89.0]),
            ("1,,3", &[1.0, 0.0, 3.0]), (",,3", &[0.0, 0.0, 3.0]),
            ("1-3", &[1.0, -3.0]), ("1+3", &[1.0, 3.0]),
            (",,,", &[0.0, 0.0, 0.0, 0.0]),
            ("3.5", &[3.5]), ("2.75,8.5", &[2.75, 8.5]),
            (".92", &[0.92]), (".92e+1", &[9.2]),
            ("-.92", &[-0.92]), ("-.92e+1", &[-9.2]),
        ];
        for (input, expected) in cases {
            assert_eq!(&parse_array_of_floats(input), expected, "input {input:?}");
        }
    }

    #[test]
    fn read_float_cases() {
        let cases: &[(&str, usize, &str, usize)] = &[
            ("", 0, "0", 0), ("    ", 0, "0", 4),
            ("1.2", 0, "1.2", 3), ("1.2e+3", 0, "1.2e+3", 6),
            ("1.2e3", 0, "1.2e3", 5), ("1.2  3.4  5.6", 3, "3.4", 8),
            ("1.2  ,,3.4  5.6", 3, "3.4", 10),
            ("1.", 0, "1.", 2), ("2. 3", 0, "2.", 2),
            (".92", 0, ".92", 3), ("-.92", 0, "-.92", 4),
            (".92e+3", 0, ".92e+3", 6), ("-.92e+3", 0, "-.92e+3", 7),
        ];
        for (input, start, token, end) in cases {
            assert_eq!(read_float(input, *start).unwrap(), (token.to_string(), *end));
        }
        assert!(read_float("1.2eV", 3).is_err());
        assert!(read_float(".", 0).is_err());
        assert!(read_float(".e+1", 0).is_err());
    }

    #[test]
    fn parse_coord_cases() {
        assert_eq!(parse_coord("", 200.0).unwrap(), 0.0);
        assert_eq!(parse_coord("    ", 200.0).unwrap(), 0.0);
        assert_eq!(parse_coord("1.2", 200.0).unwrap(), 1.2);
        assert!((parse_coord("1.2cm", 200.0).unwrap() - 42.51968503937008).abs() < 1e-12);
        assert!((parse_coord("1.2ex", 200.0).unwrap() - 1.2).abs() < 1e-12);
        assert_eq!(parse_coord("1.2%", 200.0).unwrap(), 2.4);
    }
}
