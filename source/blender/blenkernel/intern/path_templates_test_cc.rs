//! Tests for the path-template engine, converted from the upstream gtest
//! suite. The engine under test is included from the sibling conversion so
//! this file stays runnable before module wiring exists.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/path_templates_test.cc";
pub const ORIGINAL_LINES: usize = 572;
pub const STATUS: &str = "written";

#[cfg(test)]
mod path_templates {
    include!("path_templates_cc.rs");
}

#[cfg(test)]
use path_templates::{Error, ErrorType, VariableMap};

/// `(TYPE, (start, size))` rendering used in failure messages upstream.
#[cfg(test)]
fn error_to_string(error: &Error) -> String {
    let type_name = match error.error_type {
        ErrorType::UnescapedCurlyBrace => "UNESCAPED_CURLY_BRACE",
        ErrorType::VariableSyntax => "VARIABLE_SYNTAX",
        ErrorType::FormatSpecifier => "FORMAT_SPECIFIER",
        ErrorType::UnknownVariable => "UNKNOWN_VARIABLE",
    };
    format!(
        "({}, ({}, {}))",
        type_name,
        error.byte_range.start,
        error.byte_range.len()
    )
}

#[cfg(test)]
fn errors_to_string(errors: &[Error]) -> String {
    let parts: Vec<String> = errors.iter().map(error_to_string).collect();
    format!("[{}]", parts.join(", "))
}

#[cfg(test)]
struct PathTemplateTestCase {
    path_in: String,
    path_result: String,
    expected_errors: Vec<Error>,
}

#[cfg(test)]
impl PathTemplateTestCase {
    fn ok(path_in: &str, path_result: &str) -> Self {
        Self {
            path_in: path_in.to_owned(),
            path_result: path_result.to_owned(),
            expected_errors: Vec::new(),
        }
    }

    fn err(path_in: &str, expected_errors: Vec<Error>) -> Self {
        // On error the path is left unaltered.
        Self {
            path_in: path_in.to_owned(),
            path_result: path_in.to_owned(),
            expected_errors,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::path_templates::*;
    use super::*;

    #[test]
    fn variable_map() {
        let mut map = VariableMap::new();
        assert!(!map.contains("hello"));
        assert!(!map.remove("hello"));
        assert_eq!(map.get_string("hello"), None);
        assert_eq!(map.get_filepath("hello"), None);
        assert_eq!(map.get_integer("hello"), None);
        assert_eq!(map.get_float("hello"), None);

        assert!(map.add_string("hello", "What a wonderful world."));
        assert!(map.add_filepath("where", "/my/path"));
        assert!(map.add_integer("bye", 42));
        assert!(map.add_float("what", 3.14159));

        // Names are taken across all types.
        for name in ["hello", "where", "bye", "what"] {
            assert!(!map.add_string(name, "Sup."));
            assert!(!map.add_filepath(name, "/place"));
            assert!(!map.add_integer(name, 2));
            assert!(!map.add_float(name, 2.71828));
            assert!(map.contains(name));
        }
        assert!(!map.contains("not here"));

        assert_eq!(map.get_string("hello"), Some("What a wonderful world."));
        assert_eq!(map.get_filepath("where"), Some("/my/path"));
        assert_eq!(map.get_integer("bye"), Some(42));
        assert_eq!(map.get_float("what"), Some(3.14159));
        assert_eq!(map.get_filepath("hello"), None);
        assert_eq!(map.get_string("where"), None);
        assert_eq!(map.get_string("bye"), None);
        assert_eq!(map.get_string("what"), None);

        for name in ["hello", "where", "bye", "what"] {
            assert!(map.remove(name));
            assert!(!map.contains(name));
            assert!(!map.remove(name));
        }
    }

    #[test]
    fn variable_map_add_filename_only() {
        let mut map = VariableMap::new();
        let cases = [
            ("a", "/home/bob/project_joe/scene_3.blend", "scene_3"),
            ("b", "/home/bob/project_joe/scene_3", "scene_3"),
            ("c", "/home/bob/project_joe/scene.03.blend", "scene.03"),
            ("d", "/home/bob/project_joe/.scene_3.blend", ".scene_3"),
            ("e", "/home/bob/project_joe/.scene_3", ".scene_3"),
            ("f", "scene_3.blend", "scene_3"),
            ("g", "scene_3", "scene_3"),
            ("h", "/home/bob/project_joe/", "fallback"),
            ("i", "", "fallback"),
        ];
        for (name, path, expected) in cases {
            assert!(map.add_filename_only(name, path, "fallback"));
            assert_eq!(map.get_filepath(name), Some(expected), "case {name}");
        }
        assert!(!map.add_filename_only("i", "", "fallback"));
    }

    #[test]
    fn variable_map_add_path_up_to_file() {
        let mut map = VariableMap::new();
        let cases = [
            ("a", "/home/bob/project_joe/scene_3.blend", "/home/bob/project_joe/"),
            ("b", "project_joe/scene_3.blend", "project_joe/"),
            ("c", "/scene_3.blend", "/"),
            ("e", "/home/bob/project_joe/", "/home/bob/project_joe/"),
            ("f", "/", "/"),
            ("d", "scene_3.blend", "fallback"),
            ("g", "", "fallback"),
        ];
        for (name, path, expected) in cases {
            assert!(map.add_path_up_to_file(name, path, "fallback"));
            assert_eq!(map.get_filepath(name), Some(expected), "case {name}");
        }
        assert!(!map.add_filename_only("g", "", "fallback"));
    }

    fn template_variables() -> VariableMap {
        let mut variables = VariableMap::new();
        variables.add_string("hi", "hello");
        variables.add_string("bye", "goodbye");
        variables.add_string("empty", "");
        variables.add_string("sanitize", "./\\?*:|\"<>");
        variables.add_string("long", "This string is exactly 32 bytes_");
        variables.add_filepath("path", "C:\\and/or/../nor/");
        variables.add_integer("the_answer", 42);
        variables.add_integer("prime", 7);
        variables.add_integer("i_negative", -7);
        variables.add_float("pi", 3.14159265358979323846);
        variables.add_float("e", 2.71828182845904523536);
        variables.add_float("ntsc", 30.0 / 1.001);
        variables.add_float("two", 2.0);
        variables.add_float("f_negative", -3.14159265358979323846);
        variables.add_float("huge", 200000000000000000000000000000000.0);
        variables.add_float("tiny", 0.000000000000000000000000000000002);
        variables
    }

    fn validate_and_apply_cases() -> Vec<PathTemplateTestCase> {
        let long_template = format!("___{}", "{long}".repeat(128));
        let long_expanded = format!("___{}", "This string is exactly 32 bytes_".repeat(128));
        let long_result = long_expanded[..FILE_MAX - 1].to_owned();
        vec![
            PathTemplateTestCase::ok(
                "{hi}_{bye}_{empty}_{sanitize}_{path}_{the_answer}_{prime}_{i_negative}_{pi}_{e}_{ntsc}_{two}_{f_negative}_{huge}_{tiny}",
                "hello_goodbye__.__________C:\\and/or/../nor/_42_7_-7_3.141592653589793_2.718281828459045_29.970029970029973_2.0_-3.141592653589793_2e+32_2e-33",
            ),
            PathTemplateTestCase::ok(
                "{the_answer:#}_{the_answer:##}_{the_answer:####}_{i_negative:####}",
                "42_42_0042_-007",
            ),
            PathTemplateTestCase::ok(
                "{the_answer:.###}_{the_answer:#.##}_{the_answer:###.##}_{i_negative:###.####}",
                "42.000_42.00_042.00_-07.0000",
            ),
            PathTemplateTestCase::ok(
                "{pi:.####}_{e:.###}_{ntsc:.########}_{two:.##}_{f_negative:.##}_{huge:.##}_{tiny:.##}",
                "3.1416_2.718_29.97002997_2.00_-3.14_200000000000000010732324408786944.00_0.00",
            ),
            PathTemplateTestCase::ok(
                "{pi:##.####}_{e:####.###}_{ntsc:#.########}_{two:###.##}_{f_negative:###.##}_{huge:###.##}_{tiny:###.##}",
                "03.1416_0002.718_29.97002997_002.00_-03.14_200000000000000010732324408786944.00_000.00",
            ),
            PathTemplateTestCase::ok(
                "{pi:##}_{e:####}_{ntsc:#}_{two:###}",
                "03_0003_30_002",
            ),
            PathTemplateTestCase::ok(
                "{hi}_{{hi}}_{{{bye}}}_{bye}",
                "hello_{hi}_{goodbye}_goodbye",
            ),
            // String variables do not support format specifiers.
            PathTemplateTestCase::err(
                "{hi:##}_{bye:#}",
                vec![
                    Error::new(ErrorType::FormatSpecifier, 0, 7),
                    Error::new(ErrorType::FormatSpecifier, 8, 7),
                ],
            ),
            // Integer-digits-only float format is unsupported.
            PathTemplateTestCase::err(
                "{pi:##.}_{e:####.}_{ntsc:#.}_{two:###.}_{f_negative:###.}_{huge:###.}_{tiny:###.}",
                vec![
                    Error::new(ErrorType::FormatSpecifier, 0, 8),
                    Error::new(ErrorType::FormatSpecifier, 9, 9),
                    Error::new(ErrorType::FormatSpecifier, 19, 9),
                    Error::new(ErrorType::FormatSpecifier, 29, 10),
                    Error::new(ErrorType::FormatSpecifier, 40, 17),
                    Error::new(ErrorType::FormatSpecifier, 58, 11),
                    Error::new(ErrorType::FormatSpecifier, 70, 11),
                ],
            ),
            PathTemplateTestCase::err(
                "{hi}_{missing}_{bye}",
                vec![Error::new(ErrorType::UnknownVariable, 5, 9)],
            ),
            PathTemplateTestCase::err(
                "foo{hi",
                vec![Error::new(ErrorType::VariableSyntax, 3, 3)],
            ),
            PathTemplateTestCase::err(
                "foo{bye}{hi",
                vec![Error::new(ErrorType::VariableSyntax, 8, 3)],
            ),
            PathTemplateTestCase::err(
                "{prime:}_{prime:.}_{prime:#.#.#}_{prime:sup}_{prime::sup}_{prime}",
                vec![
                    Error::new(ErrorType::FormatSpecifier, 0, 8),
                    Error::new(ErrorType::FormatSpecifier, 9, 9),
                    Error::new(ErrorType::FormatSpecifier, 19, 13),
                    Error::new(ErrorType::FormatSpecifier, 33, 11),
                    Error::new(ErrorType::FormatSpecifier, 45, 12),
                ],
            ),
            PathTemplateTestCase::err(
                "{hi_{hi}_{bye}",
                vec![Error::new(ErrorType::VariableSyntax, 0, 4)],
            ),
            PathTemplateTestCase::err(
                "{hi_{{hi}}_{bye}",
                vec![Error::new(ErrorType::VariableSyntax, 0, 4)],
            ),
            // Expansion longer than FILE_MAX is truncated to fit.
            PathTemplateTestCase {
                path_in: long_template,
                path_result: long_result,
                expected_errors: Vec::new(),
            },
        ]
    }

    #[test]
    fn validate_and_apply_template() {
        let variables = template_variables();
        for case in validate_and_apply_cases() {
            let validation_errors = path_validate_template(&case.path_in, &variables);
            assert_eq!(
                validation_errors, case.expected_errors,
                "validate {:?}: {} vs {}",
                case.path_in,
                errors_to_string(&validation_errors),
                errors_to_string(&case.expected_errors)
            );
            let mut path = case.path_in.clone();
            let application_errors = path_apply_template(&mut path, &variables);
            assert_eq!(
                application_errors, case.expected_errors,
                "apply {:?}: {} vs {}",
                case.path_in,
                errors_to_string(&application_errors),
                errors_to_string(&case.expected_errors)
            );
            assert_eq!(path, case.path_result, "result for {:?}", case.path_in);
        }
    }

    #[test]
    fn escape_template() {
        assert_eq!(path_template_escape(""), "");
        assert_eq!(path_template_escape("{"), "{{");
        assert_eq!(path_template_escape("}"), "}}");
        assert_eq!(
            path_template_escape("/studio/pröj/日本語.ocio"),
            "/studio/pröj/日本語.ocio"
        );
        assert_eq!(
            path_template_escape("/studio/{pröj}/日本語.ocio"),
            "/studio/{{pröj}}/日本語.ocio"
        );
    }

    #[test]
    fn apply_template_alloc() {
        let mut variables = VariableMap::new();
        variables.add_string("long", "This string is exactly 32 bytes_");
        variables.add_string("short", "hi");
        variables.add_string("empty", "");
        variables.add_integer("number", 42);

        let cases = vec![
            PathTemplateTestCase::ok(
                "{long}{short}{empty}{number}",
                "This string is exactly 32 bytes_hi42",
            ),
            PathTemplateTestCase::ok("foo{long}bar", "fooThis string is exactly 32 bytes_bar"),
            PathTemplateTestCase::ok("foo{short}bar", "foohibar"),
            PathTemplateTestCase::ok("foo{empty}bar", "foobar"),
            PathTemplateTestCase::ok("foo{number}bar", "foo42bar"),
            PathTemplateTestCase::ok("foo{number:####}bar", "foo0042bar"),
            PathTemplateTestCase::ok("{empty}", ""),
            PathTemplateTestCase::ok("", ""),
            PathTemplateTestCase::ok(
                "No template expressions here.",
                "No template expressions here.",
            ),
            PathTemplateTestCase::ok(
                "foo{long}{long}{long}{long}bar",
                "fooThis string is exactly 32 bytes_This",
            ),
            PathTemplateTestCase::err(
                "foo{non_existant_variable}bar",
                vec![Error::new(ErrorType::UnknownVariable, 3, 23)],
            ),
            PathTemplateTestCase::err(
                "foo{bar",
                vec![Error::new(ErrorType::VariableSyntax, 3, 4)],
            ),
            // Error past the truncation point is still flagged.
            PathTemplateTestCase::err(
                "foo{long}{long}{long}{long}{long}{long}{long}{bar",
                vec![Error::new(ErrorType::VariableSyntax, 45, 4)],
            ),
        ];
        for case in cases {
            let mut path = case.path_in.clone();
            let errors = path_apply_template_alloc(&mut path, 40, &variables);
            assert_eq!(
                errors, case.expected_errors,
                "apply_alloc {:?}: {} vs {}",
                case.path_in,
                errors_to_string(&errors),
                errors_to_string(&case.expected_errors)
            );
            assert_eq!(path, case.path_result, "result for {:?}", case.path_in);
        }
    }
}
