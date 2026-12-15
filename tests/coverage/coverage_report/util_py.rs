//! Rust transcription of upstream `tests/coverage/coverage_report/util.py`:
//! a progress line that overwrites itself on the terminal.

pub const ORIGINAL_PATH: &str = "tests/coverage/coverage_report/util.py";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";

use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Length of the previously printed line (`last_line_length` global).
static LAST_LINE_LENGTH: AtomicUsize = AtomicUsize::new(0);

/// Render what `print_updateable_line` writes for `data` given the previous
/// line length: blank the old line, carriage-return, write the new text,
/// carriage-return. Pure, so the exact byte sequence is testable.
pub fn render_updateable_line(data: &str, last_line_length: usize) -> String {
    let mut out = " ".repeat(last_line_length);
    out.push('\r');
    out.push_str(data);
    out.push('\r');
    out
}

/// `print_updateable_line(data)`: overwrite the current terminal line and
/// remember its length for the next call.
pub fn print_updateable_line(data: &str) {
    let last = LAST_LINE_LENGTH.load(Ordering::Relaxed);
    let rendered = render_updateable_line(data, last);
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(rendered.as_bytes());
    let _ = stdout.flush();
    LAST_LINE_LENGTH.store(data.len(), Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_line_has_no_blanking() {
        assert_eq!(render_updateable_line("hello", 0), "\rhello\r");
    }

    #[test]
    fn shorter_line_blanks_previous() {
        // Previous line was 10 chars; it is blanked before the new text.
        assert_eq!(
            render_updateable_line("hi", 10),
            "          \rhi\r"
        );
    }
}
