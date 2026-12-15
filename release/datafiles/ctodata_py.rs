//! Rust conversion of upstream Blender tool `release/datafiles/ctodata.py`.
//!
//! Converts a C array initializer (the text between the last `{` and
//! the first following `}`) into raw bytes written to `<file>.ctodata`.
//! Parsing logic is pure; file reading/writing and stdout are recorded
//! as [`Action`] values for a caller to perform.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "release/datafiles/ctodata.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 63;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: input file reading, .ctodata file writing and stdout recorded as actions, not executed";

/// Effects the original performs, recorded for a caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    ReadFile { path: String },
    WriteFile { path: String, data: Vec<u8> },
    Print(String),
}

/// Outcome of a run: process exit code plus recorded effects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub exit_code: i32,
    pub actions: Vec<Action>,
}

/// Extract the byte values from C source text, mirroring the original:
/// take the text after the last `{`, up to the first `}`, commas become
/// spaces, and every whitespace-separated token is parsed as an integer.
/// With `strip_byte`, the final value is dropped and must be zero
/// (string data carries a trailing NUL byte).
pub fn data_from_c_source(source: &str, strip_byte: bool) -> Result<Vec<u8>, String> {
    let after_brace = source.rsplit('{').next().unwrap_or("");
    let inner = after_brace.split('}').next().unwrap_or("");
    let spaced = inner.replace(',', " ");
    let mut values: Vec<i64> = Vec::new();
    for token in spaced.split_whitespace() {
        values.push(
            token
                .parse::<i64>()
                .map_err(|_| format!("invalid integer token {token:?}"))?,
        );
    }
    if strip_byte {
        // String data gets trailing byte.
        match values.pop() {
            Some(0) => {}
            Some(other) => return Err(format!("trailing byte must be 0, got {other}")),
            None => return Err("no data to strip trailing byte from".to_string()),
        }
    }
    values
        .iter()
        .map(|v| u8::try_from(*v).map_err(|_| format!("value {v} does not fit in a byte")))
        .collect()
}

/// Plan a run from `argv` (including program name at index 0) and the
/// already-read input contents. `input` is `None` when opening the
/// input file failed; `output_openable` mirrors opening the output.
pub fn main(argv: &[String], input: Option<&str>, output_openable: bool) -> Outcome {
    let mut argv: Vec<String> = argv.to_vec();
    let mut strip_byte = false;
    if let Some(pos) = argv.iter().position(|a| a == "--strip-byte") {
        argv.remove(pos);
        strip_byte = true;
    }
    if argv.len() < 2 {
        return Outcome {
            exit_code: 1,
            actions: vec![Action::Print("Usage: ctodata <c_file> [--strip-byte]\n".into())],
        };
    }
    let filename = argv[1].clone();
    let mut actions = vec![Action::ReadFile { path: filename.clone() }];
    let Some(source) = input else {
        actions.push(Action::Print(format!("Unable to open input {filename}\n")));
        return Outcome { exit_code: 1, actions };
    };
    let data = match data_from_c_source(source, strip_byte) {
        Ok(data) => data,
        Err(message) => {
            actions.push(Action::Print(format!("{message}\n")));
            return Outcome { exit_code: 1, actions };
        }
    };
    let dname = format!("{filename}.ctodata");
    actions.push(Action::Print(format!("Making DATA file <{dname}>\n")));
    if !output_openable {
        actions.push(Action::Print(format!("Unable to open output {dname}\n")));
        return Outcome { exit_code: 1, actions };
    }
    let size = data.len();
    actions.push(Action::WriteFile { path: dname, data });
    actions.push(Action::Print(format!("{size}\n")));
    Outcome { exit_code: 0, actions }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_bytes_after_last_brace() {
        let src = "static const unsigned char x[] = {1, 2,\n 255};";
        assert_eq!(data_from_c_source(src, false), Ok(vec![1, 2, 255]));
    }

    #[test]
    fn strip_byte_requires_trailing_zero() {
        assert_eq!(data_from_c_source("{65, 66, 0}", true), Ok(vec![65, 66]));
        assert!(data_from_c_source("{65, 66, 1}", true).is_err());
    }

    #[test]
    fn usage_and_open_failure() {
        assert_eq!(main(&["ctodata".into()], None, true).exit_code, 1);
        let out = main(&["ctodata".into(), "a.c".into()], None, true);
        assert_eq!(out.exit_code, 1);
        assert!(matches!(&out.actions[1],
            Action::Print(s) if s.contains("Unable to open input a.c")));
    }

    #[test]
    fn successful_run_records_write() {
        let argv = vec!["ctodata".into(), "--strip-byte".into(), "a.c".into()];
        let out = main(&argv, Some("{9, 0}"), true);
        assert_eq!(out.exit_code, 0);
        assert!(matches!(&out.actions[2],
            Action::WriteFile { path, data } if path == "a.c.ctodata" && data == &[9]));
    }
}
