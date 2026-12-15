//! Rust equivalent of upstream Blender file `source/blender/io/csv/importer/csv_reader.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/csv/importer/csv_reader.cc";
pub const ORIGINAL_LINES: u32 = 363;
pub const STATUS: &str = "written-partial: BLI csv parser, threading and point-cloud attributes replaced by local parser and stand-in attribute buffers; column type inference preserved";

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Debug, PartialEq)]
pub struct CsvImportParams {
    pub filepath: String,
    pub delimiter: char,
    pub reports: Option<u64>,
}
impl Default for CsvImportParams {
    fn default() -> Self { Self { filepath: String::new(), delimiter: ',', reports: None } }
}

#[derive(Debug, Default)]
pub struct ColumnInfo {
    pub name: String,
    pub has_invalid_name: bool,
    pub found_invalid: AtomicBool,
    pub found_int: AtomicBool,
    pub found_float: AtomicBool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum ColumnData {
    None,
    Floats(Vec<f32>),
    Ints(Vec<i32>),
}
#[derive(Clone, Debug)]
pub struct ChunkResult {
    pub rows_num: usize,
    pub columns: Vec<ColumnData>,
}
pub struct ParseFloatColumnResult {
    pub data: Vec<f32>,
    pub found_invalid: bool,
}
pub struct ParseIntColumnResult {
    pub data: Vec<i32>,
    pub found_invalid: bool,
    pub found_float: bool,
}

/// Records of one chunk: rows of fields.
pub type CsvRecords = Vec<Vec<String>>;

fn trim_leading_space_plus(field: &str) -> &str {
    field.trim_start_matches([' ', '+'])
}
pub fn parse_column_as_floats(records: &CsvRecords, column_i: usize) -> ParseFloatColumnResult {
    let mut result = ParseFloatColumnResult {
        data: Vec::with_capacity(records.len()), found_invalid: false,
    };
    for row in records {
        let field = trim_leading_space_plus(row.get(column_i).map(String::as_str).unwrap_or(""));
        // Trailing spaces are allowed; anything else trailing is invalid.
        let trimmed = field.trim_end_matches(' ');
        match trimmed.parse::<f32>() {
            Ok(value) if value.is_finite() || trimmed.eq_ignore_ascii_case("inf")
                || trimmed.eq_ignore_ascii_case("infinity") => result.data.push(value),
            _ => {
                result.found_invalid = true;
                return result;
            }
        }
    }
    result
}
pub fn parse_column_as_ints(records: &CsvRecords, column_i: usize) -> ParseIntColumnResult {
    let mut result = ParseIntColumnResult {
        data: Vec::with_capacity(records.len()), found_invalid: false, found_float: false,
    };
    for row in records {
        let field = trim_leading_space_plus(row.get(column_i).map(String::as_str).unwrap_or(""));
        let digits_end = field.char_indices()
            .skip_while(|(i, c)| *i == 0 && *c == '-')
            .find(|(_, c)| !c.is_ascii_digit())
            .map(|(i, _)| i)
            .unwrap_or(field.len());
        let (token, rest) = field.split_at(digits_end);
        if token.is_empty() || token == "-" {
            result.found_invalid = true;
            return result;
        }
        if rest.starts_with('.') {
            // A dot after the integer: reparse the column as floats.
            result.found_float = true;
            return result;
        }
        if !rest.trim_start_matches(' ').is_empty() {
            result.found_invalid = true;
            return result;
        }
        match token.parse::<i32>() {
            Ok(value) => result.data.push(value),
            Err(_) => {
                result.found_invalid = true;
                return result;
            }
        }
    }
    result
}

pub fn parse_records_chunk(records: &CsvRecords, columns_info: &mut [ColumnInfo]) -> ChunkResult {
    let columns_num = columns_info.len();
    let mut chunk = ChunkResult {
        rows_num: records.len(),
        columns: vec![ColumnData::None; columns_num],
    };
    for column_i in 0..columns_num {
        let info = &mut columns_info[column_i];
        if info.has_invalid_name { continue; }
        if info.found_invalid.load(Ordering::Relaxed) { continue; }
        if info.found_float.load(Ordering::Relaxed) {
            let parsed = parse_column_as_floats(records, column_i);
            if parsed.found_invalid {
                info.found_invalid.store(true, Ordering::Relaxed);
                continue;
            }
            chunk.columns[column_i] = ColumnData::Floats(parsed.data);
            continue;
        }
        // Try integers first; a float sighting reparses as floats.
        let parsed_int = parse_column_as_ints(records, column_i);
        if parsed_int.found_invalid {
            info.found_invalid.store(true, Ordering::Relaxed);
            continue;
        }
        if !parsed_int.found_float {
            chunk.columns[column_i] = ColumnData::Ints(parsed_int.data);
            info.found_int.store(true, Ordering::Relaxed);
            continue;
        }
        info.found_float.store(true, Ordering::Relaxed);
        let parsed = parse_column_as_floats(records, column_i);
        if parsed.found_invalid {
            info.found_invalid.store(true, Ordering::Relaxed);
            continue;
        }
        chunk.columns[column_i] = ColumnData::Floats(parsed.data);
    }
    chunk
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttributeData {
    Floats(Vec<f32>),
    Ints(Vec<i32>),
}
/// Flatten chunked columns into continuous attribute buffers.
/// Integer chunks in a float column are converted. (Upstream writes
/// converted ints without the chunk offset; the offset is applied
/// here so later chunks do not overwrite earlier ones.)
pub fn flatten_valid_attribute_chunks(
    columns_info: &[ColumnInfo],
    chunk_offsets: &[usize],
    chunks: &mut [ChunkResult],
) -> Vec<Option<AttributeData>> {
    let points_num = *chunk_offsets.last().unwrap_or(&0);
    let mut flattened: Vec<Option<AttributeData>> = vec![None; columns_info.len()];
    for (column_i, info) in columns_info.iter().enumerate() {
        if info.has_invalid_name || info.found_invalid.load(Ordering::Relaxed) {
            continue;
        }
        if info.found_float.load(Ordering::Relaxed) {
            let mut buffer = vec![0.0f32; points_num];
            for (chunk_i, chunk) in chunks.iter_mut().enumerate() {
                let dst = chunk_offsets[chunk_i];
                match std::mem::replace(&mut chunk.columns[column_i], ColumnData::None) {
                    ColumnData::Floats(values) => {
                        buffer[dst..dst + values.len()].copy_from_slice(&values);
                    }
                    ColumnData::Ints(values) => {
                        for (k, v) in values.iter().enumerate() {
                            buffer[dst + k] = *v as f32;
                        }
                    }
                    ColumnData::None => debug_assert!(false, "expected column data"),
                }
            }
            flattened[column_i] = Some(AttributeData::Floats(buffer));
        } else if info.found_int.load(Ordering::Relaxed) {
            let mut buffer = vec![0i32; points_num];
            for (chunk_i, chunk) in chunks.iter_mut().enumerate() {
                let dst = chunk_offsets[chunk_i];
                match std::mem::replace(&mut chunk.columns[column_i], ColumnData::None) {
                    ColumnData::Ints(values) => {
                        buffer[dst..dst + values.len()].copy_from_slice(&values);
                    }
                    _ => debug_assert!(false, "expected int column data"),
                }
            }
            flattened[column_i] = Some(AttributeData::Ints(buffer));
        }
    }
    flattened
}

/// Minimal CSV record parser stand-in: delimiter separated, double
/// quotes escape by doubling, quoted fields may contain delimiters
/// and newlines. Returns header plus data rows.
pub fn parse_csv(buffer: &str, delimiter: char) -> Option<(Vec<String>, Vec<Vec<String>>)> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut field = String::new();
    let mut row: Vec<String> = Vec::new();
    let mut chars = buffer.chars().peekable();
    let mut in_quotes = false;
    let mut field_started = false;
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else if c == '"' && !field_started {
            in_quotes = true;
            field_started = true;
        } else if c == delimiter {
            row.push(std::mem::take(&mut field));
            field_started = false;
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') { chars.next(); }
            row.push(std::mem::take(&mut field));
            field_started = false;
            rows.push(std::mem::take(&mut row));
        } else {
            field.push(c);
            field_started = true;
        }
    }
    if in_quotes { return None; }
    if field_started || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    if rows.is_empty() { return None; }
    let header = rows.remove(0);
    Some((header, rows))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCloud {
    pub positions: Vec<[f32; 3]>,
    pub attributes: Vec<(String, AttributeData)>,
    /// Eager bounds: all positions are zero.
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
}

fn attribute_name_valid(name: &str) -> bool {
    // Procedural-access and anonymous attribute names are rejected,
    // as are empty names. Anonymous names start with a dot upstream.
    !name.is_empty() && !name.starts_with('.')
}

/// Import CSV text as a point cloud: one point per row at the origin,
/// one attribute per valid numeric column. Errors mirror upstream
/// report messages.
pub fn import_csv_as_pointcloud_from_text(
    params: &CsvImportParams, buffer: Option<&str>,
) -> Result<PointCloud, String> {
    let buffer = buffer.ok_or_else(|| {
        format!("CSV Import: Cannot open file '{}'", params.filepath)
    })?;
    if buffer.is_empty() {
        return Err(format!("CSV Import: empty file '{}'", params.filepath));
    }
    let (header, rows) = parse_csv(buffer, params.delimiter).ok_or_else(|| {
        format!("CSV import: failed to parse file '{}'", params.filepath)
    })?;
    let mut columns_info: Vec<ColumnInfo> = header.iter().map(|name| ColumnInfo {
        name: name.clone(),
        has_invalid_name: !attribute_name_valid(name),
        ..ColumnInfo::default()
    }).collect();
    // Upstream parses in parallel chunks; one chunk preserves results.
    let mut chunks = vec![parse_records_chunk(&rows, &mut columns_info)];
    let chunk_offsets = vec![0, rows.len()];
    let points_num = rows.len();
    let flattened = flatten_valid_attribute_chunks(&columns_info, &chunk_offsets, &mut chunks);
    let mut pointcloud = PointCloud {
        positions: vec![[0.0; 3]; points_num],
        ..PointCloud::default()
    };
    for (info, attribute) in columns_info.iter().zip(flattened) {
        if let Some(attribute) = attribute {
            pointcloud.attributes.push((info.name.clone(), attribute));
        }
    }
    Ok(pointcloud)
}

/// File-reading entry point.
pub fn import_csv_as_pointcloud(params: &CsvImportParams) -> Result<PointCloud, String> {
    let buffer = std::fs::read_to_string(&params.filepath).ok();
    import_csv_as_pointcloud_from_text(params, buffer.as_deref())
}
