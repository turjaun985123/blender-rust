//! Rust transcription of upstream
//! `tests/coverage/coverage_report/build_report.py`: turn the analysis
//! directory produced by `parse` into a static HTML report by filling
//! templates with gzip+base64-embedded data.
//!
//! Std-only: base64 and gzip (stored DEFLATE blocks, valid gzip) are
//! implemented here; reading `.json.zip` entries supports stored entries.

pub const ORIGINAL_PATH: &str = "tests/coverage/coverage_report/build_report.py";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str =
    "written-partial: deflated zip-entry decoding (inflate) omitted; stored zip entries supported, gzip written with stored DEFLATE blocks";

use std::path::{Path, PathBuf};

/// Template paths, next to this module in the original
/// (`Path(__file__).parent / "index_template.html"` etc.).
pub fn index_template_path(module_dir: &Path) -> PathBuf {
    module_dir.join("index_template.html")
}
pub fn single_file_template_path(module_dir: &Path) -> PathBuf {
    module_dir.join("single_file_template.html")
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `base64.b64encode`.
pub fn base64_encode(data: &[u8]) -> String {
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(BASE64[(n >> 18) as usize & 63] as char);
        out.push(BASE64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            BASE64[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            BASE64[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// CRC-32 (IEEE), as used by gzip and zip.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// `gzip.compress` equivalent producing a valid gzip stream whose DEFLATE
/// payload uses stored (uncompressed) blocks.
pub fn gzip_compress(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255];
    if data.is_empty() {
        out.extend_from_slice(&[1, 0, 0, 0xff, 0xff]);
    }
    let mut chunks = data.chunks(65535).peekable();
    while let Some(chunk) = chunks.next() {
        let last = chunks.peek().is_none();
        out.push(if last { 1 } else { 0 });
        let len = chunk.len() as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    out.extend_from_slice(&crc32(data).to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out
}

/// `bytes_to_compressed_base64`.
pub fn bytes_to_compressed_base64(data: &[u8]) -> String {
    base64_encode(&gzip_compress(data))
}

/// `file_to_compressed_base64`.
pub fn file_to_compressed_base64(file_path: &Path) -> Result<String, String> {
    let data = std::fs::read(file_path).map_err(|e| e.to_string())?;
    Ok(bytes_to_compressed_base64(&data))
}

/// Read one stored entry from a zip archive by scanning local headers.
/// (Deflated entries are the named omission in `STATUS`.)
pub fn zip_read_entry(zip_bytes: &[u8], wanted: &str) -> Result<Vec<u8>, String> {
    let mut pos = 0usize;
    while pos + 30 <= zip_bytes.len() {
        if &zip_bytes[pos..pos + 4] != b"PK\x03\x04" {
            break;
        }
        let method = u16::from_le_bytes([zip_bytes[pos + 8], zip_bytes[pos + 9]]);
        let compressed_size = u32::from_le_bytes([
            zip_bytes[pos + 18],
            zip_bytes[pos + 19],
            zip_bytes[pos + 20],
            zip_bytes[pos + 21],
        ]) as usize;
        let name_len =
            u16::from_le_bytes([zip_bytes[pos + 26], zip_bytes[pos + 27]]) as usize;
        let extra_len =
            u16::from_le_bytes([zip_bytes[pos + 28], zip_bytes[pos + 29]]) as usize;
        let name_start = pos + 30;
        let data_start = name_start + name_len + extra_len;
        let name = String::from_utf8_lossy(&zip_bytes[name_start..name_start + name_len]);
        if name == wanted {
            if method != 0 {
                return Err(format!(
                    "zip entry {wanted} uses compression method {method}; only stored supported"
                ));
            }
            return Ok(zip_bytes[data_start..data_start + compressed_size].to_vec());
        }
        pos = data_start + compressed_size;
    }
    Err(format!("zip entry {wanted} not found"))
}

/// `zip_file_to_compressed_base64`: the entry inside `foo.json.zip` is
/// named `foo.json` (`with_suffix("")` drops only `.zip`).
pub fn zip_file_to_compressed_base64(zip_file_path: &Path) -> Result<String, String> {
    let file_name = zip_file_path
        .file_stem()
        .ok_or("zip path has no file name")?
        .to_string_lossy()
        .into_owned();
    let zip_bytes = std::fs::read(zip_file_path).map_err(|e| e.to_string())?;
    let data = zip_read_entry(&zip_bytes, &file_name)?;
    Ok(bytes_to_compressed_base64(&data))
}

/// `build_summary`: fill `ANALYSIS_DATA` / `REFERENCE_DATA` in the index
/// template and write `report_dir/index.html`.
pub fn build_summary(
    module_dir: &Path,
    analysis_dir: &Path,
    report_dir: &Path,
    reference_dir: Option<&Path>,
) -> Result<(), String> {
    println!("Write index...");
    let template =
        std::fs::read_to_string(index_template_path(module_dir)).map_err(|e| e.to_string())?;
    let mut result = template.replace(
        "ANALYSIS_DATA",
        &zip_file_to_compressed_base64(&analysis_dir.join("summary.json.zip"))?,
    );
    let mut reference_data_str = String::new();
    if let Some(reference_dir) = reference_dir {
        let reference_summary_path = reference_dir.join("summary.json.zip");
        if reference_summary_path.exists() {
            reference_data_str = zip_file_to_compressed_base64(&reference_summary_path)?;
        }
    }
    result = result.replace("REFERENCE_DATA", &reference_data_str);
    let report_summary_path = report_dir.join("index.html");
    if let Some(parent) = report_summary_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&report_summary_path, result).map_err(|e| e.to_string())
}

/// `build_report_for_source_file`: fill one single-file template.
pub fn build_report_for_source_file(
    template_str: &str,
    source_path: &Path,
    analysis_path: &Path,
    report_path: &Path,
    index_page_link: &str,
) -> Result<(), String> {
    let mut result = template_str.replace(
        "TITLE",
        &source_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
    );
    result = result.replace("INDEX_PAGE_LINK", index_page_link);
    result = result.replace("SOURCE_FILE_PATH", &source_path.display().to_string());
    result = result.replace("SOURCE_CODE", &file_to_compressed_base64(source_path)?);
    result = result.replace(
        "ANALYSIS_DATA",
        &zip_file_to_compressed_base64(analysis_path)?,
    );
    if let Some(parent) = report_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(report_path, result).map_err(|e| e.to_string())
}

fn glob_json_zip(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.display().to_string().ends_with(".json.zip") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// `build_file_pages`: one HTML page per analysed source file, mirroring
/// the analysis tree under `report_dir/files/`.
pub fn build_file_pages(
    module_dir: &Path,
    analysis_dir: &Path,
    report_dir: &Path,
) -> Result<(), String> {
    let template = std::fs::read_to_string(single_file_template_path(module_dir))
        .map_err(|e| e.to_string())?;
    let analysis_files_dir = analysis_dir.join("files");
    let analysis_paths = glob_json_zip(&analysis_files_dir);
    println!("Write report pages...");
    for (i, analysis_path) in analysis_paths.iter().enumerate() {
        let relative = analysis_path
            .strip_prefix(&analysis_files_dir)
            .map_err(|e| e.to_string())?;
        let relative_str = relative.display().to_string();
        let relative_path = PathBuf::from(&relative_str[..relative_str.len() - ".json.zip".len()]);
        let source_path = PathBuf::from("/").join(&relative_path);
        let report_path =
            PathBuf::from(format!("{}.html", report_dir.join("files").join(&relative_path).display()));
        let depth = relative_path.ancestors().count() - 1;
        let index_page_link = format!("{}index.html", "../".repeat(depth));
        build_report_for_source_file(
            &template,
            &source_path,
            analysis_path,
            &report_path,
            &index_page_link,
        )?;
        print!(
            "\r[{}/{}] written: {}",
            i + 1,
            analysis_paths.len(),
            report_path.display()
        );
    }
    println!();
    Ok(())
}

/// `report_as_html(analysis_dir, report_dir, reference_dir=None)`.
pub fn report_as_html(
    module_dir: &Path,
    analysis_dir: &Path,
    report_dir: &Path,
    reference_dir: Option<&Path>,
) -> Result<(), String> {
    let analysis_dir = std::path::absolute(analysis_dir).map_err(|e| e.to_string())?;
    let report_dir = std::path::absolute(report_dir).map_err(|e| e.to_string())?;
    let reference_dir = reference_dir
        .map(|p| std::path::absolute(p))
        .transpose()
        .map_err(|e| e.to_string())?;
    if !analysis_dir.exists() {
        return Err(format!("Missing analysis at: {}", analysis_dir.display()));
    }
    let _ = std::fs::remove_dir_all(&report_dir);
    build_summary(module_dir, &analysis_dir, &report_dir, reference_dir.as_deref())?;
    build_file_pages(module_dir, &analysis_dir, &report_dir)?;
    println!(
        "Report written to {}.",
        report_dir.join("index.html").display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn crc32_known_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn gzip_header_and_trailer() {
        let gz = gzip_compress(b"hello");
        assert_eq!(&gz[..3], &[0x1f, 0x8b, 8]);
        let isize = u32::from_le_bytes(gz[gz.len() - 4..].try_into().unwrap());
        assert_eq!(isize, 5);
        let crc = u32::from_le_bytes(gz[gz.len() - 8..gz.len() - 4].try_into().unwrap());
        assert_eq!(crc, crc32(b"hello"));
    }

    fn stored_zip(name: &str, data: &[u8]) -> Vec<u8> {
        let mut zip = Vec::new();
        zip.extend_from_slice(b"PK\x03\x04");
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes()); // flags
        zip.extend_from_slice(&0u16.to_le_bytes()); // method = stored
        zip.extend_from_slice(&0u16.to_le_bytes()); // time
        zip.extend_from_slice(&0u16.to_le_bytes()); // date
        zip.extend_from_slice(&crc32(data).to_le_bytes());
        zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(name.as_bytes());
        zip.extend_from_slice(data);
        zip
    }

    #[test]
    fn zip_entry_round_trip_and_missing() {
        let zip = stored_zip("summary.json", b"{\"files\":{}}");
        assert_eq!(zip_read_entry(&zip, "summary.json").unwrap(), b"{\"files\":{}}");
        assert!(zip_read_entry(&zip, "nope.json").is_err());
    }

    #[test]
    fn missing_analysis_is_error() {
        let err = report_as_html(
            Path::new("/nonexistent-module"),
            Path::new("/nonexistent-analysis-xyz"),
            Path::new("/tmp/tst9-report-out"),
            None,
        )
        .unwrap_err();
        assert!(err.contains("Missing analysis at:"));
    }

    #[test]
    fn summary_template_filling() {
        let base = std::env::temp_dir().join("tst9-build-report");
        let _ = std::fs::remove_dir_all(&base);
        let module_dir = base.join("module");
        let analysis_dir = base.join("analysis");
        let report_dir = base.join("report");
        std::fs::create_dir_all(&module_dir).unwrap();
        std::fs::create_dir_all(&analysis_dir).unwrap();
        std::fs::write(
            module_dir.join("index_template.html"),
            "A=ANALYSIS_DATA R=REFERENCE_DATA",
        )
        .unwrap();
        std::fs::write(
            analysis_dir.join("summary.json.zip"),
            stored_zip("summary.json", b"{}"),
        )
        .unwrap();
        build_summary(&module_dir, &analysis_dir, &report_dir, None).unwrap();
        let html = std::fs::read_to_string(report_dir.join("index.html")).unwrap();
        assert!(html.starts_with("A="));
        assert!(html.ends_with(" R="));
        assert!(!html.contains("ANALYSIS_DATA"));
        let _ = std::fs::remove_dir_all(&base);
    }
}
