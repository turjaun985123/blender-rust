//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/file_handler_test.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! The upstream gtest cases (add/find/remove/label_with_extensions)
//! as `#[cfg(test)]` tests. Self-contained: a minimal local copy of
//! the registry/label logic under test lives here, since sibling
//! modules are not wired together yet. Upstream's tests share one
//! process-global registry across cases in order; here each test
//! builds its own registry with the same sequence of operations.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/file_handler_test.cc";
pub const ORIGINAL_LINES: u32 = 166;
pub const STATUS: &str = "written";

pub const MAX_FILE_HANDLERS_TEST_SIZE: usize = 8;

/// Minimal stand-in for `FileHandlerType` (fields the tests touch).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileHandlerType {
    pub idname: String,
    pub label: String,
    pub file_extensions_str: String,
    pub file_extensions: Vec<String>,
}

impl FileHandlerType {
    pub fn label_with_extensions(&self) -> String {
        if self.file_extensions.is_empty() {
            return self.label.clone();
        }
        let all = &self.file_extensions;
        let mut extensions = String::new();
        let mut group_start = 0usize;
        while group_start < all.len() {
            let mut group_size = 1usize;
            while group_start + group_size < all.len()
                && extensions_group_is_collapsible(&all[group_start..group_start + group_size + 1])
            {
                group_size += 1;
            }
            let group = &all[group_start..group_start + group_size];
            if !extensions.is_empty() {
                extensions.push('/');
            }
            if group.len() > 1 {
                extensions.push_str(&extensions_common_prefix(group));
                extensions.push('*');
            } else {
                extensions.push_str(&group[0]);
            }
            group_start += group_size;
        }
        format!("{} ({})", self.label, extensions)
    }
}

fn extensions_common_prefix(extensions: &[String]) -> String {
    let mut prefix = extensions.first().cloned().unwrap_or_default();
    for extension in extensions.iter().skip(1) {
        let max_len = prefix.len().min(extension.len());
        let mut i = 0;
        while i < max_len && prefix.as_bytes()[i] == extension.as_bytes()[i] {
            i += 1;
        }
        prefix.truncate(i);
    }
    prefix
}

fn extensions_group_is_collapsible(extensions: &[String]) -> bool {
    let prefix = extensions_common_prefix(extensions);
    let prefix_letters = prefix.len() - usize::from(prefix.starts_with('.'));
    prefix_letters >= 3 && extensions.iter().all(|e| e.len() <= prefix.len() + 1)
}

/// Local registry mirroring `file_handler_add/find/remove`.
#[derive(Default)]
pub struct FileHandlerRegistry {
    handlers: Vec<FileHandlerType>,
}

impl FileHandlerRegistry {
    pub fn len(&self) -> usize {
        self.handlers.len()
    }
    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }
    pub fn get(&self, index: usize) -> Option<&FileHandlerType> {
        self.handlers.get(index)
    }
    pub fn find(&self, idname: &str) -> Option<usize> {
        self.handlers.iter().position(|h| h.idname == idname)
    }
    pub fn add(&mut self, mut handler: FileHandlerType) -> usize {
        debug_assert!(self.find(&handler.idname).is_none());
        for segment in handler.file_extensions_str.split(';') {
            if segment.len() > 1 {
                handler.file_extensions.push(segment.to_string());
            }
        }
        self.handlers.push(handler);
        self.handlers.len() - 1
    }
    pub fn remove(&mut self, index: usize) {
        if index < self.handlers.len() {
            self.handlers.remove(index);
        }
    }
}

/// `file_handler_add_test`: register handler number `test_number`
/// (1-based) and check size, position and parsed extensions.
fn file_handler_add_test(
    registry: &mut FileHandlerRegistry,
    test_number: usize,
    idname: &str,
    label: &str,
    file_extensions_str: &str,
    expected_file_extensions: &[&str],
) {
    assert!(test_number <= MAX_FILE_HANDLERS_TEST_SIZE);
    assert!(test_number >= 1);
    assert_eq!(registry.len(), test_number - 1);
    let handler = FileHandlerType {
        idname: idname.to_string(),
        label: label.to_string(),
        file_extensions_str: file_extensions_str.to_string(),
        file_extensions: Vec::new(),
    };
    let index = registry.add(handler);
    assert_eq!(registry.len(), test_number);
    assert_eq!(index, test_number - 1);
    let expected: Vec<String> = expected_file_extensions.iter().map(|s| s.to_string()).collect();
    assert_eq!(registry.get(index).unwrap().file_extensions, expected);
}

fn expect_label_with_extensions(label: &str, file_extensions: &[&str], expected: &str) {
    let handler = FileHandlerType {
        idname: String::new(),
        label: label.to_string(),
        file_extensions_str: String::new(),
        file_extensions: file_extensions.iter().map(|s| s.to_string()).collect(),
    };
    assert_eq!(handler.label_with_extensions(), expected);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry_with_eight() -> FileHandlerRegistry {
        let mut registry = FileHandlerRegistry::default();
        file_handler_add_test(&mut registry, 1, "Test_FH_blender1", "File Handler Test 1",
                              ".blender;.blend;.ble", &[".blender", ".blend", ".ble"]);
        file_handler_add_test(&mut registry, 2, "Test_FH_blender2", "File Handler Test 2",
                              ".ble", &[".ble"]);
        file_handler_add_test(&mut registry, 3, "Test_FH_blender3", "File Handler Test 3",
                              ";;.ble", &[".ble"]);
        file_handler_add_test(&mut registry, 4, "Test_FH_blender4", "File Handler Test 4",
                              ";.ble;", &[".ble"]);
        file_handler_add_test(&mut registry, 5, "Test_FH_blender5", "File Handler Test 5",
                              "d", &[]);
        file_handler_add_test(&mut registry, 6, "Test_FH_blender6", "File Handler Test 6",
                              ";;", &[]);
        file_handler_add_test(&mut registry, 7, "Test_FH_blender7", "File Handler Test 7",
                              ".", &[]);
        file_handler_add_test(&mut registry, 8, "Test_FH_blender8", "File Handler Test 8",
                              "", &[]);
        registry
    }

    #[test]
    fn add() {
        let registry = registry_with_eight();
        assert_eq!(registry.len(), MAX_FILE_HANDLERS_TEST_SIZE);
    }

    #[test]
    fn find() {
        let registry = registry_with_eight();
        assert_eq!(registry.len(), MAX_FILE_HANDLERS_TEST_SIZE);
        for i in 1..=8usize {
            assert_eq!(registry.find(&format!("Test_FH_blender{i}")), Some(i - 1));
        }
        assert_eq!(registry.find("Test_FH_blende"), None);
        assert_eq!(registry.find("TstFH_blen"), None);
    }

    #[test]
    fn remove() {
        let mut registry = registry_with_eight();
        assert_eq!(registry.len(), MAX_FILE_HANDLERS_TEST_SIZE);

        let idx = registry.find("Test_FH_blender2").unwrap();
        registry.remove(idx);
        assert_eq!(registry.len(), MAX_FILE_HANDLERS_TEST_SIZE - 1);
        assert_eq!(registry.find("Test_FH_blender2"), None);
        // Remaining handlers keep their relative order.
        let order: Vec<&str> = (0..registry.len())
            .map(|i| registry.get(i).unwrap().idname.as_str())
            .collect();
        assert_eq!(order, ["Test_FH_blender1", "Test_FH_blender3", "Test_FH_blender4",
                           "Test_FH_blender5", "Test_FH_blender6", "Test_FH_blender7",
                           "Test_FH_blender8"]);

        let idx = registry.find("Test_FH_blender8").unwrap();
        registry.remove(idx);
        assert_eq!(registry.len(), MAX_FILE_HANDLERS_TEST_SIZE - 2);
        assert_eq!(registry.find("Test_FH_blender8"), None);
        let order: Vec<&str> = (0..registry.len())
            .map(|i| registry.get(i).unwrap().idname.as_str())
            .collect();
        assert_eq!(order, ["Test_FH_blender1", "Test_FH_blender3", "Test_FH_blender4",
                           "Test_FH_blender5", "Test_FH_blender6", "Test_FH_blender7"]);
    }

    #[test]
    fn label_with_extensions() {
        expect_label_with_extensions("Wavefront OBJ", &[], "Wavefront OBJ");
        expect_label_with_extensions("Wavefront OBJ", &[".obj"], "Wavefront OBJ (.obj)");
        expect_label_with_extensions("Collada", &[".dae", ".zae"], "Collada (.dae/.zae)");
        // Common prefix ".ab": only 2 letters, below the 3-letter threshold.
        expect_label_with_extensions("Prefix Too Short", &[".ab", ".abc"],
                                     "Prefix Too Short (.ab/.abc)");
        // ".blend" is longer than prefix + 1: not collapsible.
        expect_label_with_extensions("Extension Too Long", &[".ble", ".blend"],
                                     "Extension Too Long (.ble/.blend)");
        expect_label_with_extensions("Universal Scene Description",
                                     &[".usd", ".usda", ".usdc"],
                                     "Universal Scene Description (.usd*)");
        // Exactly 3 prefix letters: the minimum to collapse.
        expect_label_with_extensions("Prefix Length Boundary", &[".abc", ".abcd"],
                                     "Prefix Length Boundary (.abc*)");
        expect_label_with_extensions("Multiple Groups", &[".foo", ".fooz", ".bar"],
                                     "Multiple Groups (.foo*/.bar)");
    }
}
