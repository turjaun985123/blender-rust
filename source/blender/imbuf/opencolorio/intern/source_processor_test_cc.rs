//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/source_processor_test.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/source_processor_test.cc";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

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
    #[test] fn ocio_source_processor() {
        let mut s = "int main() { return 0; }".to_string();
        source_comment_out_uniforms(&mut s);
        assert_eq!(s, "int main() { return 0; }");
        let mut s = "uniform vec3 pos;\nuniform vec4 color;\n".to_string();
        source_comment_out_uniforms(&mut s);
        assert_eq!(s, "//iform vec3 pos;\n//iform vec4 color;\n");
    }
}
