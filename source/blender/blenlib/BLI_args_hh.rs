//! Rust port of upstream Blender file `source/blender/blenlib/BLI_args.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_args.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 72;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! General argument parsing with multiple passes: arguments are
//! registered with short/long forms and a callback, then parsed in
//! passes (pass -1 = valid in every pass). A callback receives the
//! remaining argv starting at its argument and returns how many extra
//! arguments it consumed (0 = normal, -1 = stop parsing).
//!
//! Omissions: exact upstream pass/skip semantics for other negative
//! returns and doc-print formatting are reconstructed from the header;
//! callbacks are boxed closures instead of function pointer + void data.

/// Argument callback: returns extra arguments consumed, or -1 to stop.
pub type ArgCallback = Box<dyn FnMut(&[String]) -> i32>;
/// Print callback (`bArgPrintFn`).
pub type ArgPrintFn = Box<dyn FnMut(&str)>;

struct ArgEntry {
    short_arg: Option<String>,
    long_arg: Option<String>,
    short_case_sensitive: bool,
    long_case_sensitive: bool,
    doc: String,
    pass: i32,
    callback: Option<ArgCallback>,
}

pub struct BArgs {
    argv: Vec<String>,
    entries: Vec<ArgEntry>,
    current_pass: i32,
    print_fn: Option<ArgPrintFn>,
    /// Captured output when no print function is set.
    pub output: String,
}

impl BArgs {
    /// `BLI_args_create`.
    pub fn create(argv: Vec<String>) -> Self {
        Self { argv, entries: Vec::new(), current_pass: 1, print_fn: None, output: String::new() }
    }
    pub fn argc(&self) -> usize {
        self.argv.len()
    }
    /// `BLI_args_printf` (formatted text to the print function/output).
    pub fn printf(&mut self, text: &str) {
        match &mut self.print_fn {
            Some(f) => f(text),
            None => self.output.push_str(text),
        }
    }
    /// `BLI_args_print_fn_set`.
    pub fn print_fn_set(&mut self, print_fn: ArgPrintFn) {
        self.print_fn = Some(print_fn);
    }
    /// Pass used by subsequent `add` calls (`BLI_args_pass_set`).
    pub fn pass_set(&mut self, current_pass: i32) {
        self.current_pass = current_pass;
    }
    /// Register an argument (`BLI_args_add`); either form may be `None`.
    pub fn add(
        &mut self,
        short_arg: Option<&str>,
        long_arg: Option<&str>,
        doc: &str,
        callback: Option<ArgCallback>,
    ) {
        self.add_case(short_arg, true, long_arg, true, doc, callback);
    }
    /// Register with case-sensitivity flags (`BLI_args_add_case`).
    pub fn add_case(
        &mut self,
        short_arg: Option<&str>,
        short_case_sensitive: bool,
        long_arg: Option<&str>,
        long_case_sensitive: bool,
        doc: &str,
        callback: Option<ArgCallback>,
    ) {
        self.entries.push(ArgEntry {
            short_arg: short_arg.map(str::to_owned),
            long_arg: long_arg.map(str::to_owned),
            short_case_sensitive,
            long_case_sensitive,
            doc: doc.to_owned(),
            pass: self.current_pass,
            callback,
        });
    }
    fn matches(entry: &ArgEntry, arg: &str) -> bool {
        let eq = |form: &Option<String>, sensitive: bool| match form {
            Some(f) if sensitive => f == arg,
            Some(f) => f.eq_ignore_ascii_case(arg),
            None => false,
        };
        eq(&entry.short_arg, entry.short_case_sensitive)
            || eq(&entry.long_arg, entry.long_case_sensitive)
    }
    /// Parse argv (skipping argv[0]) for `pass`; unmatched arguments go
    /// to `default_cb` when given (`BLI_args_parse`).
    pub fn parse(&mut self, pass: i32, mut default_cb: Option<ArgCallback>) {
        let argv = self.argv.clone();
        let mut i = 1usize;
        while i < argv.len() {
            let arg = &argv[i];
            let entry_idx = self.entries.iter().position(|e| {
                (e.pass == -1 || e.pass == pass) && Self::matches(e, arg)
            });
            let result = match entry_idx {
                Some(idx) => match &mut self.entries[idx].callback {
                    Some(cb) => cb(&argv[i..]),
                    None => 0,
                },
                None => match &mut default_cb {
                    Some(cb) => cb(&argv[i..]),
                    None => 0,
                },
            };
            if result == -1 {
                break;
            }
            // Non-negative: extra arguments consumed. Other negatives:
            // skip just this argument.
            i += 1 + if result > 0 { result as usize } else { 0 };
        }
    }
    fn doc_line(entry: &ArgEntry) -> String {
        let forms: Vec<&str> = [entry.short_arg.as_deref(), entry.long_arg.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        if forms.is_empty() {
            format!("{}\n", entry.doc)
        } else {
            format!("{}: {}\n", forms.join(" / "), entry.doc)
        }
    }
    /// Print doc for one argument form (`BLI_args_print_arg_doc`).
    pub fn print_arg_doc(&mut self, arg: &str) {
        let lines: Vec<String> = self
            .entries
            .iter()
            .filter(|e| Self::matches(e, arg))
            .map(Self::doc_line)
            .collect();
        for line in lines {
            self.printf(&line);
        }
    }
    /// Entries with neither short nor long form are "other" doc.
    pub fn has_other_doc(&self) -> bool {
        self.entries.iter().any(|e| e.short_arg.is_none() && e.long_arg.is_none())
    }
    pub fn print_other_doc(&mut self) {
        let lines: Vec<String> = self
            .entries
            .iter()
            .filter(|e| e.short_arg.is_none() && e.long_arg.is_none())
            .map(Self::doc_line)
            .collect();
        for line in lines {
            self.printf(&line);
        }
    }
    /// Print all argument docs (`BLI_args_print`).
    pub fn print(&mut self) {
        let lines: Vec<String> = self.entries.iter().map(Self::doc_line).collect();
        for line in lines {
            self.printf(&line);
        }
    }
}

/// `BLI_args_destroy`.
pub fn bli_args_destroy(ba: BArgs) {
    drop(ba);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[test]
    fn passes_and_consumption() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let mut ba = BArgs::create(
            ["blender", "-b", "--render-frame", "3", "file.blend", "--unknown"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        );
        ba.pass_set(1);
        let s = seen.clone();
        ba.add(Some("-b"), Some("--background"), "background mode", Some(Box::new(move |_| {
            s.borrow_mut().push("background".to_string());
            0
        })));
        ba.pass_set(-1);
        let s = seen.clone();
        ba.add(None, Some("--render-frame"), "render frame", Some(Box::new(move |args| {
            s.borrow_mut().push(format!("frame {}", args[1]));
            1 // consume the frame number too
        })));
        ba.add(None, None, "other doc text", None);
        assert!(ba.has_other_doc());
        let s = seen.clone();
        ba.parse(1, Some(Box::new(move |args| {
            s.borrow_mut().push(format!("default {}", args[0]));
            0
        })));
        assert_eq!(
            *seen.borrow(),
            vec!["background", "frame 3", "default file.blend", "default --unknown"]
        );
        ba.print_arg_doc("-b");
        assert!(ba.output.contains("background mode"));
        ba.print_other_doc();
        assert!(ba.output.contains("other doc text"));
        bli_args_destroy(ba);
    }
    #[test]
    fn stop_and_case() {
        let mut ba = BArgs::create(vec!["prog".into(), "-STOP".into(), "-b".into()]);
        let hits = Rc::new(RefCell::new(0));
        let h = hits.clone();
        ba.add_case(Some("-stop"), false, None, true, "stop", Some(Box::new(move |_| {
            *h.borrow_mut() += 1;
            -1
        })));
        let h = hits.clone();
        ba.add(Some("-b"), None, "b", Some(Box::new(move |_| {
            *h.borrow_mut() += 10;
            0
        })));
        ba.parse(1, None);
        assert_eq!(*hits.borrow(), 1); // case-insensitive match, then stop
    }
}
