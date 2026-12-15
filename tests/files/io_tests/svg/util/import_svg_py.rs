//! Rust transcription of upstream
//! `tests/files/io_tests/svg/util/import_svg.py`: import the `.svg` file
//! sitting next to the current `.blend` file as curves.

pub const ORIGINAL_PATH: &str = "tests/files/io_tests/svg/util/import_svg.py";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written";

use std::path::{Path, PathBuf};

/// Stand-in for the `bpy` surface used: current blend filepath and the
/// `bpy.ops.import_curve.svg` operator.
pub trait Bpy {
    fn data_filepath(&self) -> &Path;
    fn import_curve_svg(&mut self, filepath: &Path);
}

/// `Path(bpy.data.filepath).with_suffix(".svg")`.
pub fn svg_filepath(blend_filepath: &Path) -> PathBuf {
    blend_filepath.with_extension("svg")
}

/// `import_svg(context)`.
pub fn import_svg<B: Bpy>(bpy: &mut B) {
    let path = svg_filepath(bpy.data_filepath());
    bpy.import_curve_svg(&path);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeBpy {
        filepath: PathBuf,
        imported: Vec<PathBuf>,
    }
    impl Bpy for FakeBpy {
        fn data_filepath(&self) -> &Path {
            &self.filepath
        }
        fn import_curve_svg(&mut self, filepath: &Path) {
            self.imported.push(filepath.to_path_buf());
        }
    }

    #[test]
    fn imports_sibling_svg() {
        let mut bpy = FakeBpy {
            filepath: PathBuf::from("/tests/svg/curve_test.blend"),
            imported: Vec::new(),
        };
        import_svg(&mut bpy);
        assert_eq!(bpy.imported, vec![PathBuf::from("/tests/svg/curve_test.svg")]);
    }

    #[test]
    fn suffix_replacement() {
        assert_eq!(
            svg_filepath(Path::new("a/b.blend")),
            PathBuf::from("a/b.svg")
        );
    }
}
