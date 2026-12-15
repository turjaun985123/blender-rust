//! UDIM filename tests: token detection/insertion, tile-number parsing
//! and formatting, plus the multilayer layer/pass expectations.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/image_test.cc";
pub const ORIGINAL_LINES: u32 = 370;
pub const STATUS: &str = "written-partial: multilayer EXR asset loading (Main/Image/RenderResult) omitted, expected layer/pass lists kept as data; UDIM token logic implemented and tested with the upstream cases";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UdimTileFormat {
    None,
    Udim,
    Uvtile,
}

fn is_separator(c: u8) -> bool {
    matches!(c, b'.' | b'-' | b'_')
}

/// Find a UDIM number in a filename: exactly 4 digits, value in
/// 1001..=1999-ish tile range, bounded by separators (or a separator and
/// the extension), not at the very start. The last valid candidate wins,
/// matching upstream behaviour on names with several numbers.
fn find_udim_number(name: &str) -> Option<(usize, usize)> {
    let bytes = name.as_bytes();
    let mut found = None;
    let mut i = 0;
    while i + 4 <= bytes.len() {
        if bytes[i..i + 4].iter().all(|b| b.is_ascii_digit()) {
            let before_ok = i > 0 && is_separator(bytes[i - 1]);
            let after = i + 4;
            let after_ok = after == bytes.len() || is_separator(bytes[after]);
            // Reject when part of a longer digit run.
            let run_ok = (i == 0 || !bytes[i - 1].is_ascii_digit())
                && (after == bytes.len() || !bytes[after].is_ascii_digit());
            if before_ok && after_ok && run_ok {
                found = Some((i, after));
            }
            i += 4;
        } else {
            i += 1;
        }
    }
    found
}

/// Find a `u<N>_v<M>` UV-tile pattern (1-2 digit u, 1-3 digit v in the
/// accepted cases), bounded like the UDIM pattern but allowed at start.
fn find_uvtile(name: &str) -> Option<(usize, usize)> {
    let bytes = name.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'u' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_digit() && j - i <= 2 {
                j += 1;
            }
            let u_digits = j - i - 1;
            if (1..=2).contains(&u_digits) && j + 1 < bytes.len() && bytes[j] == b'_' && bytes[j + 1] == b'v' {
                let mut k = j + 2;
                while k < bytes.len() && bytes[k].is_ascii_digit() && k - (j + 2) < 4 {
                    k += 1;
                }
                let v_digits = k - (j + 2);
                if (1..=3).contains(&v_digits) {
                    // u value must be a plausible tile column (1..=99 with
                    // the 2-digit cap above); v likewise bounded by digits.
                    return Some((i, k));
                }
            }
        }
        i += 1;
    }
    None
}

/// Replace a detected UDIM/UVTILE number in the filename with its token.
pub fn ensure_tile_token_filename_only(filename: &str) -> String {
    if filename.contains("<UDIM>") || filename.contains("<UVTILE>") {
        return filename.to_string();
    }
    if let Some((start, end)) = find_udim_number(filename) {
        return format!("{}<UDIM>{}", &filename[..start], &filename[end..]);
    }
    if let Some((start, end)) = find_uvtile(filename) {
        return format!("{}<UVTILE>{}", &filename[..start], &filename[end..]);
    }
    filename.to_string()
}

pub fn get_tile_strformat(filepath: Option<&str>) -> (UdimTileFormat, Option<String>) {
    let Some(filepath) = filepath else {
        return (UdimTileFormat::None, None);
    };
    if let Some(pos) = filepath.find("<UDIM>") {
        let mut pattern = filepath.to_string();
        pattern.replace_range(pos..pos + 6, "%d");
        (UdimTileFormat::Udim, Some(pattern))
    } else if let Some(pos) = filepath.find("<UVTILE>") {
        let mut pattern = filepath.to_string();
        pattern.replace_range(pos..pos + 8, "u%d_v%d");
        (UdimTileFormat::Uvtile, Some(pattern))
    } else {
        (UdimTileFormat::None, None)
    }
}

pub fn get_tile_number_from_filepath(
    filepath: Option<&str>,
    pattern: Option<&str>,
    format: UdimTileFormat,
) -> Option<i32> {
    let (filepath, pattern) = (filepath?, pattern?);
    if format == UdimTileFormat::None {
        return None;
    }
    match format {
        UdimTileFormat::Udim => {
            let (prefix, suffix) = pattern.split_once("%d")?;
            let middle = filepath.strip_prefix(prefix)?.strip_suffix(suffix)?;
            if middle.is_empty() || !middle.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            middle.parse().ok()
        }
        UdimTileFormat::Uvtile => {
            let (prefix, suffix) = pattern.split_once("u%d_v%d")?;
            let middle = filepath.strip_prefix(prefix)?.strip_suffix(suffix)?;
            let rest = middle.strip_prefix('u')?;
            let (u, v) = rest.split_once("_v")?;
            if u.is_empty() || v.is_empty()
                || !u.bytes().all(|b| b.is_ascii_digit())
                || !v.bytes().all(|b| b.is_ascii_digit())
            {
                return None;
            }
            let u: i32 = u.parse().ok()?;
            let v: i32 = v.parse().ok()?;
            Some(1001 + (v - 1) * 10 + (u - 1))
        }
        UdimTileFormat::None => None,
    }
}

pub fn set_filepath_from_tile_number(
    pattern: Option<&str>,
    format: UdimTileFormat,
    tile_number: i32,
) -> Option<String> {
    let pattern = pattern?;
    match format {
        UdimTileFormat::Udim => Some(pattern.replacen("%d", &tile_number.to_string(), 1)),
        UdimTileFormat::Uvtile => {
            let u = (tile_number - 1001) % 10 + 1;
            let v = (tile_number - 1001) / 10 + 1;
            Some(pattern.replacen("u%d_v%d", &format!("u{u}_v{v}"), 1))
        }
        UdimTileFormat::None => None,
    }
}

/// Expected multilayer structure of the upstream test assets (asset files
/// themselves are not loaded in this self-contained port).
pub struct MultilayerExpectation {
    pub asset: &'static str,
    pub layers: &'static [&'static str],
    pub passes: &'static [&'static str],
}

pub const MULTILAYER_EXPECTATIONS: &[MultilayerExpectation] = &[
    MultilayerExpectation {
        asset: "multilayer/108980.exr",
        layers: &[""],
        passes: &[
            "Combined", "Albedo", "Nsx", "Nsy", "Nsz", "Nx", "Ny", "Nz", "Px", "Py", "Pz",
            "RelativeVariance", "Variance", "dzdx", "dzdy", "u",
        ],
    },
    MultilayerExpectation {
        asset: "multilayer/124217.exr",
        layers: &[""],
        passes: &[
            "Combined", "Depth", "AO", "ID", "crypto_material", "crypto_material00",
            "crypto_material01", "crypto_material02", "crypto_material03", "crypto_material04",
            "crypto_material05", "crypto_material06", "crypto_object", "crypto_object00",
            "crypto_object01", "crypto_object02", "crypto_object03", "crypto_object04",
            "crypto_object05", "crypto_object06", "diffuse", "opacity", "specular", "v",
        ],
    },
    MultilayerExpectation {
        asset: "multilayer/101227.exr",
        layers: &[""],
        passes: &["C", "N", "albedo", "depth"],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn verify(original: &str, expected: &str) {
        assert_eq!(ensure_tile_token_filename_only(original), expected, "{original}");
    }

    #[test]
    fn ensure_tile_token() {
        verify("test.<UDIM>.png", "test.<UDIM>.png");
        verify("test.<UVTILE>.png", "test.<UVTILE>.png");
        verify("test.1002.png", "test.<UDIM>.png");
        verify("test-1002-ao.png", "test-<UDIM>-ao.png");
        verify("test_1002_ao.png", "test_<UDIM>_ao.png");
        verify("test.1002.ver0023.png", "test.<UDIM>.ver0023.png");
        verify("test.ver0023.1002.png", "test.ver0023.<UDIM>.png");
        verify("test.1002.1.png", "test.<UDIM>.1.png");
        verify("test.1.1002.png", "test.1.<UDIM>.png");
        verify("test-2022-01-01.1002.png", "test-2022-01-01.<UDIM>.png");
        verify("1111_11.1002.png", "1111_11.<UDIM>.png");
        verify("2111_01.1002.png", "2111_01.<UDIM>.png");
        verify("2022_1002_100200.1002.png", "2022_1002_100200.<UDIM>.png");
        verify("uv-test.u2_v10.png", "uv-test.<UVTILE>.png");
        verify("uv-test-u2_v10-ao.png", "uv-test-<UVTILE>-ao.png");
        verify("uv-test_u2_v10_ao.png", "uv-test_<UVTILE>_ao.png");
        verify("uv-test.u10_v100.png", "uv-test.<UVTILE>.png");
        verify("u_v-test.u2_v10.png", "u_v-test.<UVTILE>.png");
        verify("u2_v10uv-test.png", "<UVTILE>uv-test.png");
        verify("u2_v10u_v-test.png", "<UVTILE>u_v-test.png");
        for incorrect in [
            "1002.png", "1002test.png", "test1002.png", "test(1002).png", "(1002)test.png",
            "test-1080p.png", "test-1920x1080.png", "test.123.png", "test.12345.png",
            "test.uv.png", "test.u1v.png", "test.uv1.png", "test.u_v.png", "test.u1_v.png",
            "test.u_v2.png", "test.u2v3.png", "test.u123_v1.png", "test.u1_v12345.png",
        ] {
            verify(incorrect, incorrect);
        }
    }

    #[test]
    fn tile_strformat() {
        assert_eq!(get_tile_strformat(None), (UdimTileFormat::None, None));
        assert_eq!(get_tile_strformat(Some("")), (UdimTileFormat::None, None));
        assert_eq!(get_tile_strformat(Some("test.<UNKNOWN>.png")), (UdimTileFormat::None, None));
        assert_eq!(
            get_tile_strformat(Some("test.<UDIM>.png")),
            (UdimTileFormat::Udim, Some("test.%d.png".to_string()))
        );
        assert_eq!(
            get_tile_strformat(Some("test.<UVTILE>.png")),
            (UdimTileFormat::Uvtile, Some("test.u%d_v%d.png".to_string()))
        );
    }

    #[test]
    fn tile_number_from_filepath() {
        let (format, pattern) = get_tile_strformat(Some("test.<UDIM>.png"));
        let pattern = pattern.as_deref();
        assert_eq!(get_tile_number_from_filepath(None, pattern, format), None);
        assert_eq!(get_tile_number_from_filepath(Some("test.1004.png"), None, format), None);
        assert_eq!(
            get_tile_number_from_filepath(Some("test.1004.png"), pattern, UdimTileFormat::None),
            None
        );
        assert_eq!(get_tile_number_from_filepath(Some("test.1004.png"), pattern, format), Some(1004));
        assert_eq!(get_tile_number_from_filepath(Some("has_no_number.png"), pattern, format), None);
        assert_eq!(get_tile_number_from_filepath(Some("test.X.png"), pattern, format), None);
        assert_eq!(get_tile_number_from_filepath(Some("wrong.1004.png"), pattern, format), None);

        let (format, pattern) = get_tile_strformat(Some("test.<UVTILE>.png"));
        let pattern = pattern.as_deref();
        assert_eq!(get_tile_number_from_filepath(Some("test.u2_v2.png"), pattern, format), Some(1012));
        assert_eq!(get_tile_number_from_filepath(Some("test.u1_vX.png"), pattern, format), None);
        assert_eq!(get_tile_number_from_filepath(Some("test.uX_v1.png"), pattern, format), None);
        assert_eq!(get_tile_number_from_filepath(Some("wrong.u2_v2.png"), pattern, format), None);
    }

    #[test]
    fn set_filepath_from_tile() {
        let (format, pattern) = get_tile_strformat(Some("test.<UDIM>.png"));
        assert_eq!(
            set_filepath_from_tile_number(pattern.as_deref(), format, 1028).as_deref(),
            Some("test.1028.png")
        );
        assert_eq!(set_filepath_from_tile_number(None, format, 1028), None);
        assert_eq!(
            set_filepath_from_tile_number(pattern.as_deref(), UdimTileFormat::None, 1028),
            None
        );
        let (format, pattern) = get_tile_strformat(Some("test.<UVTILE>.png"));
        assert_eq!(
            set_filepath_from_tile_number(pattern.as_deref(), format, 1028).as_deref(),
            Some("test.u8_v3.png")
        );
    }

    #[test]
    fn multilayer_expectations_present() {
        assert_eq!(MULTILAYER_EXPECTATIONS.len(), 3);
        assert!(MULTILAYER_EXPECTATIONS.iter().all(|e| e.layers == [""]));
        assert_eq!(MULTILAYER_EXPECTATIONS[0].passes.len(), 16);
        assert_eq!(MULTILAYER_EXPECTATIONS[2].passes, ["C", "N", "albedo", "depth"]);
    }
}
