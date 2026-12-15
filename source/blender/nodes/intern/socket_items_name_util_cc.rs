//! Rust port of `source/blender/nodes/intern/socket_items_name_util.cc`: short/valid variable names for socket items.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/socket_items_name_util.cc";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

/// Find an unused single-letter name, ideally starting with the source's first
/// letter (lower-cased), wrapping from 'z' back to 'a'. Falls back to the source
/// name when every letter is taken.
pub fn variable_name_find_short<F: Fn(&str) -> bool>(src_name: &str, exists_fn: F) -> String {
    let mut initial = b'a';
    if let Some(&first) = src_name.as_bytes().first() {
        if first.is_ascii_lowercase() { initial = first; }
        else if first.is_ascii_uppercase() { initial = first - b'A' + b'a'; }
    }
    for i in 0..26u8 {
        let mut c = initial + i;
        if c > b'z' { c = c - b'z' + b'a' - 1; }
        let potential = (c as char).to_string();
        if !exists_fn(&potential) { return potential; }
    }
    src_name.to_string()
}

/// Make a name a valid variable name: must start with a letter or underscore
/// (a leading '_' is prepended otherwise); alphanumerics and '_' are kept,
/// '-', '.', ' ' and tab become '_', everything else is dropped.
pub fn variable_name_validate(name: &str) -> String {
    if name.is_empty() { return String::new(); }
    let mut result = String::new();
    let first = name.chars().next().unwrap();
    if !first.is_ascii_alphabetic() && first != '_' { result.push('_'); }
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '_' { result.push(c); }
        if matches!(c, '-' | '.' | ' ' | '\t') { result.push('_'); }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn short_name() {
        assert_eq!(variable_name_find_short("Value", |_| false), "v");
        assert_eq!(variable_name_find_short("Value", |s| s == "v"), "w");
        assert_eq!(variable_name_find_short("Zebra", |s| s == "z"), "a");
        assert_eq!(variable_name_find_short("", |_| false), "a");
        assert_eq!(variable_name_find_short("9lives", |_| false), "a");
        assert_eq!(variable_name_find_short("Value", |_| true), "Value");
    }
    #[test] fn validate() {
        assert_eq!(variable_name_validate(""), "");
        assert_eq!(variable_name_validate("my var-1.5"), "my_var_1_5");
        assert_eq!(variable_name_validate("9x"), "_9x");
        assert_eq!(variable_name_validate("_ok!"), "_ok");
        assert_eq!(variable_name_validate("a\tb"), "a_b");
    }
}
