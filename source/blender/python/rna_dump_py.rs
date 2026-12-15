//! Rust equivalent of `rna_dump.py`: a recursive walker that enumerates an
//! RNA-like object graph, printing attribute paths, optionally with data.
//! The Python original runs against `bpy.data`; here the graph is abstracted
//! behind the `RnaNode` trait so the same traversal logic is testable.
pub const ORIGINAL_PATH: &str = "source/blender/python/rna_dump.py";
pub const ORIGINAL_LINES: u32 = 128;
pub const STATUS: &str = "written";

/// Traversal configuration (the script's module-level switches).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DumpConfig {
    pub gen_path: bool,
    pub print_data: bool,
    /// Print progress every N visited items; 0 disables.
    pub print_data_int: usize,
    pub verbose: bool,
    pub verbose_type: bool,
    pub max_recursive: usize,
}
impl Default for DumpConfig {
    /// The active (`if 1:`) branch of the original script.
    fn default() -> Self {
        Self {
            gen_path: true,
            print_data: false,
            print_data_int: 1000,
            verbose: false,
            verbose_type: false,
            max_recursive: 8,
        }
    }
}
impl DumpConfig {
    /// The inactive (`else:`) "print everything" branch.
    pub fn print_everything() -> Self {
        Self { print_data: true, print_data_int: 0, ..Self::default() }
    }
}

/// A node in the object graph being dumped.
pub enum RnaValue<'a> {
    Float(f64),
    Int(i64),
    Bool(bool),
    None,
    Str(String),
    Object(&'a dyn RnaNode),
}

/// Interface an RNA-like object exposes to the walker.
pub trait RnaNode {
    /// Attribute names (the `dir()` of the object).
    fn members(&self) -> Vec<String>;
    fn getattr(&self, name: &str) -> RnaValue<'_>;
    /// Mapping keys, if the object behaves like a dict (`keys()`), else None.
    fn keys(&self) -> Option<Vec<String>> { None }
    fn getitem_key(&self, _key: &str) -> RnaValue<'_> { RnaValue::None }
    /// Sequence length (`len()`), 0 when not a sequence.
    fn len(&self) -> usize { 0 }
    fn getitem_index(&self, _index: usize) -> RnaValue<'_> { RnaValue::None }
}

/// Sink for printed lines, so tests can capture instead of printing.
pub trait LineSink {
    fn emit(&mut self, line: String);
}
impl LineSink for Vec<String> {
    fn emit(&mut self, line: String) { self.push(line); }
}
pub struct StdoutSink;
impl LineSink for StdoutSink {
    fn emit(&mut self, line: String) { println!("{line}"); }
}

/// The recursive `seek()` walk. Returns the total visited-item count.
pub struct Seeker<'c, S: LineSink> {
    pub config: &'c DumpConfig,
    pub sink: &'c mut S,
    pub seek_count: usize,
}
impl<'c, S: LineSink> Seeker<'c, S> {
    pub fn new(config: &'c DumpConfig, sink: &'c mut S) -> Self {
        Self { config, sink, seek_count: 0 }
    }

    pub fn seek(&mut self, value: RnaValue<'_>, txt: &str, recurs: usize) {
        self.seek_count += 1;
        let cfg = *self.config;
        if cfg.print_data_int != 0 && self.seek_count % cfg.print_data_int == 0 {
            self.sink.emit(format!("{} {}", self.seek_count, txt));
        }
        if cfg.print_data {
            self.sink.emit(txt.to_string());
        }
        if recurs > cfg.max_recursive {
            return;
        }
        let node = match value {
            RnaValue::Float(v) => {
                if cfg.print_data { self.sink.emit(format!("{txt} -> {v}")); }
                return;
            }
            RnaValue::Int(v) => {
                if cfg.print_data { self.sink.emit(format!("{txt} -> {v}")); }
                return;
            }
            RnaValue::Bool(v) => {
                if cfg.print_data {
                    self.sink.emit(format!("{txt} -> {}", if v { "True" } else { "False" }));
                }
                return;
            }
            RnaValue::None => {
                if cfg.print_data { self.sink.emit(format!("{txt} -> None")); }
                return;
            }
            RnaValue::Str(v) => {
                if cfg.print_data { self.sink.emit(format!("{txt} -> \"{v}\"")); }
                return;
            }
            RnaValue::Object(node) => node,
        };

        let keys = node.keys();
        if let Some(keys) = &keys {
            if cfg.print_data {
                self.sink.emit(format!("{txt}.keys() - {keys:?}"));
            }
        }

        for item in node.members() {
            if item.starts_with("__") {
                continue;
            }
            let newtxt = if cfg.gen_path { format!("{txt}.{item}") } else { String::new() };
            if item == "rna_type" && !cfg.verbose_type {
                continue;
            }
            let value = node.getattr(&item);
            self.seek(value, &newtxt, recurs + 1);
        }

        match keys {
            Some(keys) if !keys.is_empty() => {
                for k in &keys {
                    let newtxt = if cfg.gen_path {
                        format!("{txt}[\"{k}\"]")
                    } else {
                        String::new()
                    };
                    let value = node.getitem_key(k);
                    self.seek(value, &newtxt, recurs + 1);
                }
            }
            _ => {
                let length = node.len();
                if !cfg.verbose && length >= 4 {
                    for i in [0, length - 1] {
                        if i > 0 && cfg.print_data {
                            self.sink.emit(format!(
                                "{} ... skipping {} items ...",
                                " ".repeat(txt.len()),
                                length - 2
                            ));
                        }
                        let newtxt = if cfg.gen_path {
                            format!("{txt}[{i}]")
                        } else {
                            String::new()
                        };
                        let value = node.getitem_index(i);
                        self.seek(value, &newtxt, recurs + 1);
                    }
                } else {
                    for i in 0..length {
                        let newtxt = if cfg.gen_path {
                            format!("{txt}[{i}]")
                        } else {
                            String::new()
                        };
                        let value = node.getitem_index(i);
                        self.seek(value, &newtxt, recurs + 1);
                    }
                }
            }
        }
    }
}

/// Entry point mirroring the script body: walk `bpy.data`, then report.
pub fn dump_rna<S: LineSink>(root: &dyn RnaNode, root_path: &str, config: &DumpConfig, sink: &mut S)
    -> usize
{
    let mut seeker = Seeker::new(config, sink);
    seeker.seek(RnaValue::Object(root), root_path, 0);
    let count = seeker.seek_count;
    sink.emit(format!("iter over  [{count}] rna items"));
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Leaf;
    impl RnaNode for Leaf {
        fn members(&self) -> Vec<String> {
            vec!["name".into(), "__hidden".into(), "rna_type".into()]
        }
        fn getattr(&self, name: &str) -> RnaValue<'_> {
            match name {
                "name" => RnaValue::Str("Cube".into()),
                _ => RnaValue::None,
            }
        }
    }
    struct Root(Leaf);
    impl RnaNode for Root {
        fn members(&self) -> Vec<String> { vec!["objects".into()] }
        fn getattr(&self, _name: &str) -> RnaValue<'_> { RnaValue::Object(&self.0) }
        fn keys(&self) -> Option<Vec<String>> { Some(vec!["Cube".into()]) }
        fn getitem_key(&self, _key: &str) -> RnaValue<'_> { RnaValue::Int(3) }
    }

    #[test]
    fn walk_counts_and_skips() {
        let cfg = DumpConfig { print_data: true, print_data_int: 0, ..DumpConfig::default() };
        let mut lines: Vec<String> = Vec::new();
        let root = Root(Leaf);
        let count = dump_rna(&root, "bpy.data", &cfg, &mut lines);
        // root, objects(leaf), name; __hidden and rna_type skipped; key item.
        assert_eq!(count, 4);
        assert!(lines.iter().any(|l| l.contains("bpy.data.objects.name -> \"Cube\"")));
        assert!(lines.last().unwrap().contains("rna items"));
    }
    #[test]
    fn recursion_cap() {
        struct SelfRef;
        impl RnaNode for SelfRef {
            fn members(&self) -> Vec<String> { vec!["child".into()] }
            fn getattr(&self, _n: &str) -> RnaValue<'_> { RnaValue::Object(self) }
        }
        let cfg = DumpConfig::default();
        let mut lines: Vec<String> = Vec::new();
        let count = dump_rna(&SelfRef, "x", &cfg, &mut lines);
        assert_eq!(count, cfg.max_recursive + 2);
    }
}
