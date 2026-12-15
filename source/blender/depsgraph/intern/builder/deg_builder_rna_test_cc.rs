//! Test port for the RNA path component-containment helper. The helper
//! is reproduced locally so the test file is self-contained.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_rna_test.cc";
pub const ORIGINAL_LINES: usize = 45;
pub const STATUS: &str = "written";

pub struct TestableRnaNodeQuery;
impl TestableRnaNodeQuery {
    pub fn contains(prop_identifier: &str, rna_path_component: &str) -> bool {
        let Some(pos) = prop_identifier.find(rna_path_component) else { return false };
        if pos != 0 && prop_identifier.as_bytes()[pos - 1] != b'.' { return false; }
        matches!(prop_identifier.as_bytes().get(pos + rna_path_component.len()),
                 None | Some(b'.') | Some(b'['))
    }
}
#[cfg(test)]
mod tests {
    use super::TestableRnaNodeQuery as Q;
    #[test]
    fn contains() {
        assert!(Q::contains("location", "location"));
        assert!(Q::contains("location.x", "location"));
        assert!(Q::contains("pose.bone[\"blork\"].location", "location"));
        assert!(Q::contains("pose.bone[\"blork\"].location.x", "location"));
        assert!(Q::contains("pose.bone[\"blork\"].location[0]", "location"));
        assert!(!Q::contains("", "location"));
        assert!(!Q::contains("locatio", "location"));
        assert!(!Q::contains("locationnn", "location"));
        assert!(!Q::contains("test_location", "location"));
        assert!(!Q::contains("location_test", "location"));
        assert!(!Q::contains("test_location_test", "location"));
        assert!(!Q::contains("pose.bone[\"location\"].scale", "location"));
        assert!(!Q::contains("pose.bone[\"location\"].scale[0]", "location"));
    }
}
