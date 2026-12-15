//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_id_hash.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Deep hashes of linked IDs including dependencies, with missing/updated file reporting.
//! Omissions: reading .blend files and the real dependency walk; inputs are ID records with dependency names and file state.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_id_hash.hh";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written-partial";

use std::collections::{BTreeMap, BTreeSet};

pub type IdHash = [u8; 16];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ValidDeepHashes {
    pub hashes: BTreeMap<String, IdHash>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeepHashErrors {
    pub missing_files: BTreeSet<String>,
    pub missing_from_files: BTreeSet<String>,
    pub updated_files: BTreeSet<String>,
}
impl DeepHashErrors {
    pub fn is_empty(&self) -> bool {
        self.missing_files.is_empty() && self.missing_from_files.is_empty()
            && self.updated_files.is_empty()
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum IdHashResult { Valid(ValidDeepHashes), Errors(DeepHashErrors) }

#[derive(Clone, Debug, PartialEq)]
pub enum LibraryFileState { Ok, Missing, MissingId, Updated }
#[derive(Clone, Debug)]
pub struct IdRecord {
    pub name: String,
    pub library_filepath: Option<String>,
    pub file_state: LibraryFileState,
    pub content_seed: u64,
    pub dependencies: Vec<String>,
}

fn mix(hash: &mut IdHash, mut value: u64) {
    for byte in hash.iter_mut() {
        value ^= value << 13; value ^= value >> 7; value ^= value << 17;
        *byte ^= (value & 0xff) as u8;
        value = value.rotate_left(8);
    }
}
fn deep_hash(name: &str, records: &BTreeMap<String, IdRecord>, visiting: &mut Vec<String>) -> IdHash {
    let mut hash = [0u8; 16];
    for b in name.bytes() { mix(&mut hash, b as u64); }
    if visiting.contains(&name.to_string()) { return hash; }
    if let Some(record) = records.get(name) {
        mix(&mut hash, record.content_seed);
        visiting.push(name.to_string());
        let mut deps = record.dependencies.clone();
        deps.sort();
        for dep in deps {
            let dep_hash = deep_hash(&dep, records, visiting);
            for (i, b) in dep_hash.iter().enumerate() { hash[i] ^= b; }
        }
        visiting.pop();
    }
    hash
}

/// Compute deep hashes for root IDs; any library problem turns the whole
/// result into the error variant, as upstream.
pub fn compute_linked_id_deep_hashes(
    records: &BTreeMap<String, IdRecord>,
    root_ids: &[String],
) -> IdHashResult {
    let mut errors = DeepHashErrors::default();
    for record in records.values() {
        if let Some(path) = &record.library_filepath {
            match record.file_state {
                LibraryFileState::Missing => { errors.missing_files.insert(path.clone()); }
                LibraryFileState::MissingId => { errors.missing_from_files.insert(path.clone()); }
                LibraryFileState::Updated => { errors.updated_files.insert(path.clone()); }
                LibraryFileState::Ok => {}
            }
        }
    }
    if !errors.is_empty() { return IdHashResult::Errors(errors); }
    let mut hashes = BTreeMap::new();
    for root in root_ids {
        hashes.insert(root.clone(), deep_hash(root, records, &mut Vec::new()));
    }
    IdHashResult::Valid(ValidDeepHashes { hashes })
}
pub fn id_hash_to_hex(hash: &IdHash) -> String {
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn record(name: &str, seed: u64, deps: Vec<&str>) -> IdRecord {
        IdRecord { name: name.into(), library_filepath: None,
            file_state: LibraryFileState::Ok, content_seed: seed,
            dependencies: deps.into_iter().map(|s| s.to_string()).collect() }
    }
    #[test]
    fn deep_hash_and_errors() {
        let mut records = BTreeMap::new();
        records.insert("A".into(), record("A", 1, vec!["B"]));
        records.insert("B".into(), record("B", 2, vec![]));
        let IdHashResult::Valid(valid) =
            compute_linked_id_deep_hashes(&records, &["A".to_string()]) else { panic!() };
        assert_eq!(id_hash_to_hex(&valid.hashes["A"]).len(), 32);
        records.get_mut("B").unwrap().library_filepath = Some("/lib.blend".into());
        records.get_mut("B").unwrap().file_state = LibraryFileState::Updated;
        let IdHashResult::Errors(errors) =
            compute_linked_id_deep_hashes(&records, &["A".to_string()]) else { panic!() };
        assert!(errors.updated_files.contains("/lib.blend"));
    }
}
