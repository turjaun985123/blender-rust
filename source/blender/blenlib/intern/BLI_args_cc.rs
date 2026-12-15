// Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_args.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
// Multi-pass command-line argument parsing: arguments are registered per
// pass (pass -1 = wildcard), callbacks consume extra argv entries by
// returning how many, -1 stops the pass. Omissions: callbacks are boxed
// closures instead of function pointer + void* data; printf-style print
// function becomes a FnMut(&str).

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_args.cc";
pub const ORIGINAL_LINES: u32 = 385;
pub const STATUS: &str = "written-partial";

pub const NO_DOCS: &str = "NO DOCUMENTATION SPECIFIED";

/// Callback: receives argv from the matched argument onward; returns the
/// number of *extra* arguments consumed, or -1 to stop this pass.
pub type ArgCallback = Box<dyn FnMut(&[String]) -> i32>;

struct ArgDoc {
    short_arg: Option<String>,
    long_arg: Option<String>,
    documentation: String,
    done: bool,
}
struct Argument {
    arg: String,
    pass: i32,
    /// 1 = case-insensitive comparison (upstream `case_str`).
    case_insensitive: bool,
    doc_index: usize,
    func: Option<ArgCallback>,
}

pub struct BArgs {
    docs: Vec<ArgDoc>,
    items: Vec<Argument>,
    argv: Vec<String>,
    passes: Vec<i32>,
    print_fn: Box<dyn FnMut(&str)>,
    current_pass: i32,
    pass_max: i32,
}

fn arg_matches(registered: &Argument, arg: &str, pass: i32, case_insensitive: Option<bool>)
    -> bool {
    if !(registered.pass == pass || registered.pass == -1 || pass == -1) {
        return false;
    }
    // Upstream keycmp: insensitive if either side requests it; the lookup
    // side passes case_str=-1 (not 1), so only registration matters there.
    if registered.case_insensitive || case_insensitive == Some(true) {
        registered.arg.eq_ignore_ascii_case(arg)
    } else {
        registered.arg == arg
    }
}

impl BArgs {
    pub fn create(argv: Vec<String>) -> Self {
        let argc = argv.len();
        Self {
            docs: Vec::new(),
            items: Vec::new(),
            argv,
            passes: vec![0; argc],
            print_fn: Box::new(|s| print!("{s}")),
            current_pass: 0,
            pass_max: 0,
        }
    }
    pub fn set_print_fn(&mut self, f: impl FnMut(&str) + 'static) {
        self.print_fn = Box::new(f);
    }
    pub fn printf(&mut self, text: &str) { (self.print_fn)(text); }
    pub fn pass_set(&mut self, current_pass: i32) {
        assert!(current_pass != 0 && current_pass >= -1);
        self.current_pass = current_pass;
        self.pass_max = self.pass_max.max(current_pass);
    }
    pub fn print_argv(&self) {
        for (i, arg) in self.argv.iter().enumerate() {
            println!("argv[{i}] = {arg}");
        }
    }
    fn lookup_index(&self, arg: &str, pass: i32) -> Option<usize> {
        self.items.iter().position(|item| arg_matches(item, arg, pass, None))
    }
    fn add_one(&mut self, arg: &str, case_insensitive: bool,
               doc_index: usize, func: Option<ArgCallback>) {
        if let Some(existing) = self.lookup_index(arg, self.current_pass) {
            let e = &self.items[existing];
            eprintln!("WARNING: conflicting argument");
            eprintln!("\ttrying to add '{arg}' on pass {}, {}case sensitive",
                      self.current_pass, if case_insensitive { "not " } else { "" });
            eprintln!("\tconflict with '{}' on pass {}, {}case sensitive\n",
                      e.arg, e.pass, if e.case_insensitive { "not " } else { "" });
        }
        self.items.push(Argument {
            arg: arg.to_string(),
            pass: self.current_pass,
            case_insensitive,
            doc_index,
            func,
        });
    }
    /// Register short/long forms. The callback is attached to the first
    /// form present; the other form shares it via doc-index dispatch in
    /// `parse` (both forms resolve to the same doc, and the callback is
    /// taken from whichever entry has it).
    pub fn add_case(&mut self, short_arg: Option<&str>, short_case_insensitive: bool,
                    long_arg: Option<&str>, long_case_insensitive: bool,
                    doc: Option<&str>, cb: ArgCallback) {
        self.docs.push(ArgDoc {
            short_arg: short_arg.map(str::to_string),
            long_arg: long_arg.map(str::to_string),
            documentation: doc.unwrap_or(NO_DOCS).to_string(),
            done: false,
        });
        let doc_index = self.docs.len() - 1;
        let mut cb = Some(cb);
        if let Some(short) = short_arg {
            self.add_one(short, short_case_insensitive, doc_index, cb.take());
        }
        if let Some(long) = long_arg {
            self.add_one(long, long_case_insensitive, doc_index, cb.take());
        }
    }
    pub fn add(&mut self, short_arg: Option<&str>, long_arg: Option<&str>,
               doc: Option<&str>, cb: ArgCallback) {
        self.add_case(short_arg, false, long_arg, false, doc, cb);
    }
    fn doc_text(&self, doc_index: usize) -> String {
        let d = &self.docs[doc_index];
        let names = match (&d.short_arg, &d.long_arg) {
            (Some(s), Some(l)) => format!("{s} or {l}"),
            (Some(s), None) => s.clone(),
            (None, Some(l)) => l.clone(),
            (None, None) => String::new(),
        };
        format!("{names} {}\n\n", d.documentation)
    }
    /// Print doc for one argument; duplicate names across passes print the
    /// first not-yet-printed one (upstream duplicate-arg workaround).
    pub fn print_arg_doc(&mut self, arg: &str) {
        for pass in 0..=self.pass_max {
            if let Some(index) = self.lookup_index(arg, pass) {
                let doc_index = self.items[index].doc_index;
                if !self.docs[doc_index].done {
                    let text = self.doc_text(doc_index);
                    self.printf(&text);
                    self.docs[doc_index].done = true;
                    return;
                }
            }
        }
    }
    pub fn print_other_doc(&mut self) {
        for i in 0..self.docs.len() {
            if !self.docs[i].done {
                let text = self.doc_text(i);
                self.printf(&text);
            }
        }
    }
    pub fn has_other_doc(&self) -> bool {
        self.docs.iter().any(|d| !d.done)
    }
    /// Run one pass over argv (skipping argv[0] and entries consumed by
    /// earlier passes). Unmatched args go to `default_cb` if given.
    pub fn parse(&mut self, pass: i32, default_cb: Option<&mut dyn FnMut(&[String]) -> i32>) {
        assert!(pass != 0 && pass >= -1);
        let mut default_cb = default_cb;
        let mut i = 1;
        while i < self.argv.len() {
            if self.passes[i] == 0 {
                let matched = self.lookup_index(&self.argv[i].clone(), pass);
                let rest: Vec<String> = self.argv[i..].to_vec();
                let retval = match matched {
                    Some(index) => {
                        // Find the callback: this entry, or its sibling form.
                        let doc_index = self.items[index].doc_index;
                        let cb_index = if self.items[index].func.is_some() {
                            Some(index)
                        } else {
                            self.items.iter().position(|item| {
                                item.doc_index == doc_index && item.func.is_some()
                            })
                        };
                        match cb_index {
                            Some(ci) => {
                                let mut func = self.items[ci].func.take().unwrap();
                                let r = func(&rest);
                                self.items[ci].func = Some(func);
                                Some(r)
                            }
                            None => None,
                        }
                    }
                    None => default_cb.as_mut().map(|cb| cb(&rest)),
                };
                if let Some(retval) = retval {
                    if retval >= 0 {
                        for j in 0..=retval as usize {
                            if i + j < self.passes.len() {
                                self.passes[i + j] = pass;
                            }
                        }
                        i += retval as usize;
                    } else if retval == -1 {
                        if let Some(index) = matched {
                            if self.items[index].pass != -1 {
                                self.passes[i] = pass;
                            }
                        }
                        break;
                    }
                }
            }
            i += 1;
        }
    }
    /// Pass that consumed argv[i] (0 = unconsumed); for tests/inspection.
    pub fn pass_of(&self, i: usize) -> i32 { self.passes[i] }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[test]
    fn passes_and_consumption() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let mut ba = BArgs::create(vec![
            "blender".into(), "-a".into(), "file.blend".into(),
            "--render".into(), "-a".into(),
        ]);
        ba.pass_set(1);
        let s = seen.clone();
        ba.add(Some("-a"), None, Some("first pass a"), Box::new(move |args| {
            // Upstream `lookUp` matches every unconsumed "-a" during
            // pass 1, including the trailing one (argc-i == 1 there);
            // real callbacks must check the argument count.
            if args.len() > 1 {
                s.borrow_mut().push(format!("pass1:{}", args[1]));
                1 // consume the following argument too
            } else {
                s.borrow_mut().push("pass1:bare".to_string());
                0
            }
        }));
        ba.pass_set(2);
        let s = seen.clone();
        ba.add(Some("-a"), Some("--render"), Some("second pass"), Box::new(move |args| {
            s.borrow_mut().push(format!("pass2:{}", args[0]));
            0
        }));
        ba.parse(1, None);
        ba.parse(2, None);
        // The trailing "-a" is consumed by pass 1 (see callback note),
        // so pass 2 only sees "--render".
        assert_eq!(*seen.borrow(),
                   vec!["pass1:file.blend", "pass1:bare", "pass2:--render"]);
        assert_eq!(ba.pass_of(2), 1);
        assert_eq!(ba.pass_of(4), 1);
    }
    #[test]
    fn default_and_stop() {
        let mut ba = BArgs::create(vec!["x".into(), "unknown".into(), "--".into(), "rest".into()]);
        ba.pass_set(-1);
        ba.add(Some("--"), None, None, Box::new(|_| -1));
        let mut defaults = Vec::new();
        ba.parse(-1, Some(&mut |args: &[String]| {
            defaults.push(args[0].clone());
            0
        }));
        assert_eq!(defaults, vec!["unknown"]);
        assert!(ba.has_other_doc());
    }
}
