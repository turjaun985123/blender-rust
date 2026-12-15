//! SVG-as-curves importer entry point: `bl_info`, operator and file-handler
//! definitions as data, plus invoke/execute planning over file selections.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::path::{Path, PathBuf};
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_curve_svg/__init__.py";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written-partial: bpy operator/file-handler registration, file selector and import_svg.load execution are caller responsibilities";

pub struct BlInfo {
    pub name: &'static str, pub author: &'static str, pub blender: (u32, u32, u32),
    pub location: &'static str, pub description: &'static str, pub warning: &'static str,
    pub doc_url: &'static str, pub support: &'static str, pub category: &'static str,
}
pub const BL_INFO: BlInfo = BlInfo {
    name: "Scalable Vector Graphics (SVG) 1.1 format",
    author: "Blender Foundation", blender: (2, 80, 0),
    location: "File > Import > SVG as Curves (.svg)",
    description: "Import SVG as curves", warning: "",
    doc_url: "{BLENDER_MANUAL_URL}/addons/import_export/curve_svg.html",
    support: "OFFICIAL", category: "Import-Export",
};

pub const OPERATOR_IDNAME: &str = "import_curve.svg";
pub const OPERATOR_LABEL: &str = "Import SVG as Curves";
pub const OPERATOR_TOOLTIP: &str = "Load a SVG file";
pub const OPERATOR_OPTIONS: &[&str] = &["UNDO"];
pub const FILENAME_EXT: &str = ".svg";
pub const FILTER_GLOB: &str = "*.svg";
pub const FILE_HANDLER_IDNAME: &str = "IO_FH_svg_as_curves";
pub const FILE_HANDLER_LABEL: &str = "SVG as Curves";
pub const FILE_HANDLER_IMPORT_OPERATOR: &str = "import_curve.svg";
pub const FILE_HANDLER_EXTENSIONS: &str = ".svg";
pub const CLASSES: &[&str] = &["ImportSVG", "IO_FH_svg_as_curves"];
pub const MENU: &str = "TOPBAR_MT_file_import";
/// Module reloaded on add-on reload when `bpy` is already in locals.
pub const RELOAD_MODULE: &str = "import_svg";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportSvgOperator {
    pub filepath: String,
    /// `directory`: DIR_PATH, SKIP_SAVE + HIDDEN.
    pub directory: String,
    /// `files`: CollectionProperty of OperatorFileListElement names.
    pub files: Vec<String>,
    pub filepath_is_set: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InvokeResult { Execute, RunningModal }
/// `invoke`: a preset filepath executes immediately, otherwise the file
/// selector opens modally.
pub fn invoke(op: &ImportSvgOperator) -> InvokeResult {
    if op.filepath_is_set { InvokeResult::Execute } else { InvokeResult::RunningModal }
}

/// Paths `execute` will load, in order: every selected file joined onto
/// the directory, or the single filepath when no selection exists.
pub fn execute_paths(op: &ImportSvgOperator) -> Vec<PathBuf> {
    if op.files.is_empty() {
        vec![PathBuf::from(&op.filepath)]
    } else {
        op.files.iter().map(|f| Path::new(&op.directory).join(f)).collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OpResult { Finished, Cancelled }
/// Fold per-file load results the way `execute` does: FINISHED if any
/// file in a multi-selection loaded, CANCELLED if none did; a single
/// file passes its own result through.
pub fn execute_result(op: &ImportSvgOperator, load_results: &[OpResult]) -> OpResult {
    if op.files.is_empty() {
        load_results.first().copied().unwrap_or(OpResult::Cancelled)
    } else if load_results.iter().any(|r| *r == OpResult::Finished) {
        OpResult::Finished
    } else {
        OpResult::Cancelled
    }
}

/// `IO_FH_svg_as_curves.poll_drop` delegates to `poll_file_object_drop`.
pub fn poll_drop(file_object_drop_allowed: bool) -> bool { file_object_drop_allowed }

/// Menu entry: operator id plus the file-handler label with extensions.
pub fn menu_func_import() -> (&'static str, String) {
    (OPERATOR_IDNAME, format!("{} ({})", FILE_HANDLER_LABEL, FILE_HANDLER_EXTENSIONS))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registration { pub classes: Vec<&'static str>, pub menu_appended: bool }
impl Registration {
    pub fn register(&mut self) {
        for c in CLASSES { if !self.classes.contains(c) { self.classes.push(c); } }
        self.menu_appended = true;
    }
    pub fn unregister(&mut self) {
        // Original unregisters in the same (not reversed) class order.
        for c in CLASSES { self.classes.retain(|x| x != c); }
        self.menu_appended = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multi_file_execute_folds_results() {
        let op = ImportSvgOperator { directory: "/tmp".into(),
            files: vec!["a.svg".into(), "b.svg".into()], ..Default::default() };
        assert_eq!(execute_paths(&op), vec![PathBuf::from("/tmp/a.svg"), PathBuf::from("/tmp/b.svg")]);
        assert_eq!(execute_result(&op, &[OpResult::Cancelled, OpResult::Finished]), OpResult::Finished);
        assert_eq!(execute_result(&op, &[OpResult::Cancelled, OpResult::Cancelled]), OpResult::Cancelled);
        assert_eq!(invoke(&op), InvokeResult::RunningModal);
    }
    #[test]
    fn single_file_and_invoke() {
        let op = ImportSvgOperator { filepath: "/x.svg".into(), filepath_is_set: true, ..Default::default() };
        assert_eq!(invoke(&op), InvokeResult::Execute);
        assert_eq!(execute_result(&op, &[OpResult::Finished]), OpResult::Finished);
    }
}
