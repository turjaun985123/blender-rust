//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/source_processor.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/source_processor.hh";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

/// Comment out every `uniform ` declaration by replacing its first two
/// characters with `//` (so `uniform` becomes `//iform`).
pub fn source_comment_out_uniforms(source: &mut String) {
    let mut index = 0usize;
    while let Some(rel) = source[index..].find("uniform ") {
        let pos = index + rel;
        source.replace_range(pos..pos + 2, "//");
        index = pos + 2;
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn comment_out() {
        let mut s = "int main() { return 0; }".to_string();
        source_comment_out_uniforms(&mut s);
        assert_eq!(s, "int main() { return 0; }");
        let mut s = "uniform vec3 pos;\nuniform vec4 color;\n".to_string();
        source_comment_out_uniforms(&mut s);
        assert_eq!(s, "//iform vec3 pos;\n//iform vec4 color;\n");
    }
}
