//! Rust port of `blender/com/gltf2_blender_utils.py`:
//! `fast_structured_np_unique` (unique rows of a structured array, here
//! over byte-row keys with the same -0.0 collapsing and field-kind
//! validation) and `find_unused_name` (63-byte Blender name limit).

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/com/gltf2_blender_utils.py";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written";

use std::collections::HashSet;

/// One field of a structured dtype.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Float,
    SignedInt,
    UnsignedInt,
    Unicode,
    Bytes,
    Void,
    /// NumPy kind letter outside "iuUSV" and not float: unsupported.
    Other(char),
    /// Nested structured dtype: unsupported.
    Nested,
}

#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub name: &'static str,
    pub kind: FieldKind,
    pub offset: usize,
    pub size: usize,
}

#[derive(Clone, Debug)]
pub struct StructuredDtype {
    pub fields: Vec<Field>,
    pub itemsize: usize,
}

/// Validate a structured dtype the way the original does before viewing
/// rows as a single sortable dtype.
pub fn validate_structured_dtype(dtype: &StructuredDtype) -> Result<(), String> {
    for field in &dtype.fields {
        match field.kind {
            FieldKind::Nested => {
                return Err(format!("Nested structured types are not supported (field {})", field.name));
            }
            FieldKind::Float
            | FieldKind::SignedInt
            | FieldKind::UnsignedInt
            | FieldKind::Unicode
            | FieldKind::Bytes
            | FieldKind::Void => {}
            FieldKind::Other(kind) => {
                return Err(format!(
                    "Unsupported structured field type {kind} for field {}",
                    field.name
                ));
            }
        }
    }
    Ok(())
}

/// Unique rows of a structured array given as raw row bytes. Float fields
/// have -0.0 canonicalized to 0.0 first (different byte patterns, same
/// value). Result order is by row bytes, like the original's view trick.
/// Also returns, for each unique row, the index of its first occurrence
/// and the inverse mapping (NumPy `return_index` / `return_inverse`).
pub fn fast_structured_unique(
    rows: &[Vec<u8>],
    dtype: &StructuredDtype,
) -> Result<(Vec<Vec<u8>>, Vec<usize>, Vec<usize>), String> {
    validate_structured_dtype(dtype)?;
    let mut canon: Vec<Vec<u8>> = rows.to_vec();
    for row in canon.iter_mut() {
        if row.len() != dtype.itemsize {
            return Err(format!("row size {} != itemsize {}", row.len(), dtype.itemsize));
        }
        for field in &dtype.fields {
            if field.kind == FieldKind::Float {
                // -0.0 in f32/f64 little-endian: sign bit set, rest zero.
                let slice = &mut row[field.offset..field.offset + field.size];
                let is_neg_zero = slice[..field.size - 1].iter().all(|b| *b == 0)
                    && slice[field.size - 1] == 0x80;
                if is_neg_zero {
                    slice[field.size - 1] = 0;
                }
            }
        }
    }
    let mut order: Vec<usize> = (0..canon.len()).collect();
    order.sort_by(|a, b| canon[*a].cmp(&canon[*b]));
    let mut unique: Vec<Vec<u8>> = Vec::new();
    let mut first_index: Vec<usize> = Vec::new();
    let mut inverse = vec![0usize; canon.len()];
    for idx in order {
        if unique.last() != Some(&canon[idx]) {
            unique.push(canon[idx].clone());
            first_index.push(idx);
        }
        inverse[idx] = unique.len() - 1;
    }
    // first_index must be the first occurrence in the original order.
    for (u, row) in unique.iter().enumerate() {
        first_index[u] = canon.iter().position(|r| r == row).unwrap_or(0);
    }
    Ok((unique, first_index, inverse))
}

/// Find a name not in `haystack` and at most 63 UTF-8 bytes: tries the
/// desired name, then `.001`, `.002`, ... truncating the stem as needed.
pub fn find_unused_name(haystack: &HashSet<String>, desired_name: &str) -> String {
    let mut stem: String = desired_name.chars().take(63).collect();
    let mut suffix = String::new();
    let mut counter = 1u32;
    loop {
        let name = format!("{stem}{suffix}");
        if name.len() > 63 {
            stem.pop();
            continue;
        }
        if !haystack.contains(&name) {
            return name;
        }
        suffix = format!(".{counter:03}");
        counter += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unique_collapses_neg_zero() {
        let dtype = StructuredDtype {
            fields: vec![Field { name: "x", kind: FieldKind::Float, offset: 0, size: 4 }],
            itemsize: 4,
        };
        let rows = vec![
            0.0f32.to_le_bytes().to_vec(),
            (-0.0f32).to_le_bytes().to_vec(),
            1.0f32.to_le_bytes().to_vec(),
        ];
        let (unique, first, inverse) = fast_structured_unique(&rows, &dtype).unwrap();
        assert_eq!(unique.len(), 2);
        assert_eq!(inverse, [0, 0, 1]);
        assert_eq!(first, [0, 2]);
    }
    #[test]
    fn unused_name() {
        let mut taken = HashSet::new();
        taken.insert("Cube".to_string());
        taken.insert("Cube.001".to_string());
        assert_eq!(find_unused_name(&taken, "Cube"), "Cube.002");
        let long = "a".repeat(70);
        assert!(find_unused_name(&taken, &long).len() <= 63);
    }
}
