//! Rust port of upstream Blender file `source/blender/makesrna/rna_cleanup/rna_cleaner.py`.
//!
//! RNA API cleanup helper: parses property rename work files, checks boolean naming conventions, sorts entries, and writes editable text/Python outputs plus the compact rna_api.py.
//!
//! Upstream commit: 7d892b4e. Write-only conversion phase: this file is
//! self-contained, neighbouring types are duplicated locally, and module
//! wiring/deduplication happens in a later phase.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/rna_cleanup/rna_cleaner.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 330;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Python work-file input is parsed as string-tuple literals rather than executed as Python (the upstream .py reader imports the file); text format, checks, sorting and all three outputs are fully implemented";

// RNA API cleanup helper.
//
// Reads a work file listing RNA properties and their proposed new names,
// checks boolean naming conventions, sorts the entries, and writes three
// outputs: an editable text file, an editable Python file, and the final
// `rna_api.py`. Each entry has eight fields: comment, changed marker,
// class, original name, new name, keyword check, type, description.

/// Sort orders the command line accepts; the last is the default.
pub const SORT_CHOICES: [&str; 7] = [
    "note", "changed", "class", "from", "to", "kw", "class.to",
];
pub const DEFAULT_SORT_CHOICE: &str = "class.to";

/// Accepted prefixes for boolean property names.
pub const KW_PREFIXES: [&str; 16] = [
    "active",
    "apply",
    "bl",
    "exclude",
    "has",
    "invert",
    "is",
    "lock",
    "pressed",
    "show",
    "show_only",
    "use",
    "use_only",
    "layers",
    "states",
    "select",
];

/// Boolean names that are acceptable without a prefix.
pub const KW: [&str; 9] = [
    "active", "hide", "invert", "select", "layers", "mute", "states", "use", "lock",
];

/// One property entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PropEntry {
    pub comment: String,
    pub changed: String,
    pub class: String,
    pub from: String,
    pub to: String,
    pub kwcheck: String,
    pub prop_type: String,
    pub description: String,
}

impl PropEntry {
    pub fn fields(&self) -> [&str; 8] {
        [
            &self.comment,
            &self.changed,
            &self.class,
            &self.from,
            &self.to,
            &self.kwcheck,
            &self.prop_type,
            &self.description,
        ]
    }
    fn recompute(&mut self) {
        self.kwcheck = check_prefix(&self.to, &self.prop_type);
        self.changed = check_if_changed(&self.from, &self.to).to_string();
    }
}

/// Wrap text in the ANSI bold sequence used for terminal emphasis.
pub fn font_bold(text: &str) -> String {
    format!("\u{1b}[1m{text}\u{1b}[0;0m")
}

pub fn usage_text(script_name: &str) -> String {
    format!(
        "USAGE:\n{} input-file (.txt|.py) order-priority ({}).\n{} -h for help\n",
        font_bold(script_name),
        SORT_CHOICES.join("|"),
        font_bold(script_name)
    )
}

pub fn help_text(script_name: &str) -> String {
    let mut out = String::from(
        "HELP:\n\
         Run this script to re-format the edits you make in the input file.\n\
         Do quick modification to important fields like 'to' and don't care about \
         fields like 'changed' or 'description' and save.\n\
         The script outputs 3 files:\n\
         \x20 1) *_clean.txt: is formatted same as the .txt input, can be edited by user.\n\
         \x20 2) *_clean.py: is formatted same as the .py input, can be edited by user.\n\
         \x20 3) rna_api.py is not formatted for readability and go under complete check. \
         Can be used for rna cleanup.\n",
    );
    out.push_str(&usage_text(script_name));
    out
}

/// Parsed command line: input file and sort priority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandLine {
    pub input_file: String,
    pub sort_priority: String,
}

/// Validate arguments (excluding the program name). Returns an error
/// message to print before the usage text, or the parsed command line.
/// `-h` is reported as the special error `HELP`.
pub fn check_commandline(args: &[String]) -> Result<CommandLine, String> {
    if args.is_empty() || args.len() > 2 {
        return Err(String::new());
    }
    if args[0] == "-h" {
        return Err("HELP".to_string());
    }
    if !(args[0].ends_with(".txt") || args[0].ends_with(".py")) {
        return Err("\nBad input file extension... exiting.".to_string());
    }
    let input_file = args[0].clone();
    let sort_priority = if args.len() == 1 {
        DEFAULT_SORT_CHOICE.to_string()
    } else if SORT_CHOICES.contains(&args[1].as_str()) {
        args[1].clone()
    } else {
        return Err("\nWrong sort_priority... exiting.".to_string());
    };
    Ok(CommandLine { input_file, sort_priority })
}

/// Keyword check for a proposed name. Only booleans are checked: the
/// first `_`-separated segment must be a known prefix, or the whole name
/// a known keyword.
pub fn check_prefix(prop: &str, prop_type: &str) -> String {
    if prop_type != "boolean" {
        return String::new();
    }
    if prop.contains('_') {
        let prefix = prop.split('_').next().unwrap_or("");
        if KW_PREFIXES.contains(&prefix) {
            format!("{prefix}_")
        } else {
            format!("BAD-PREFIX: {prefix}")
        }
    } else if KW.contains(&prop) {
        format!("SPECIAL-KEYWORD: {prop}")
    } else {
        format!("BAD-KEYWORD: {prop}")
    }
}

pub fn check_if_changed(a: &str, b: &str) -> &'static str {
    if a != b {
        "changed"
    } else {
        "same"
    }
}

fn strip_description_quotes(text: &str) -> String {
    text.replace('\'', "")
        .replace('"', "")
        .replace('\\', "")
        .trim()
        .to_string()
}

/// Parse the text work-file format:
/// `[comment *] Class.from_name -> to_name:    type  "description"`,
/// with `#` marking unchanged entries and `EOF` ending the list.
/// Returns the entries, per-field maximum lengths, and the percentage of
/// entries whose comment contains the done marker `+`.
pub fn get_props_from_txt(text: &str) -> Result<(Vec<PropEntry>, [usize; 8], f64), String> {
    let mut props_list = Vec::new();
    let mut done = 0usize;
    let mut total = 0usize;
    for raw_line in text.lines() {
        let stripped = raw_line.trim();
        if stripped.is_empty() {
            continue;
        }
        if stripped == "EOF" {
            break;
        }
        let line = raw_line.strip_prefix('#').unwrap_or(raw_line);
        let (class_part, tail) = line
            .split_once('.')
            .ok_or_else(|| format!("malformed line (no class): {raw_line}"))?;
        let (comment, class) = match class_part.split_once('*') {
            Some((comment, class)) => (comment.trim().to_string(), class.trim().to_string()),
            None => (String::new(), class_part.trim().to_string()),
        };
        // Skip the header line when present.
        if comment == "NOTE" && class == "CLASS" {
            continue;
        }
        let (from, tail) = tail
            .split_once("->")
            .ok_or_else(|| format!("malformed line (no '->'): {raw_line}"))?;
        let (to, tail) = tail
            .split_once(':')
            .ok_or_else(|| format!("malformed line (no ':'): {raw_line}"))?;
        let tail = tail.trim();
        let (prop_type, description) = match tail.split_once(char::is_whitespace) {
            Some((prop_type, description)) => {
                (prop_type.to_string(), strip_description_quotes(description))
            }
            None => (tail.to_string(), "NO DESCRIPTION".to_string()),
        };
        let mut entry = PropEntry {
            comment,
            class,
            from: from.trim().to_string(),
            to: to.trim().to_string(),
            prop_type,
            description,
            ..Default::default()
        };
        entry.recompute();
        if entry.comment.contains('+') {
            done += 1;
        }
        total += 1;
        props_list.push(entry);
    }
    let max_lengths = field_max_lengths(&props_list);
    let done_percent = if total == 0 {
        0.0
    } else {
        done as f64 / total as f64 * 100.0
    };
    Ok((props_list, max_lengths, done_percent))
}

/// Recompute the derived fields of entries read from a Python work file
/// (keyword check, changed marker, description cleanup).
pub fn get_props_from_py(entries: Vec<PropEntry>) -> (Vec<PropEntry>, [usize; 8]) {
    let mut entries = entries;
    for entry in &mut entries {
        entry.description = strip_description_quotes(&entry.description);
        entry.recompute();
    }
    let max_lengths = field_max_lengths(&entries);
    (entries, max_lengths)
}

fn field_max_lengths(entries: &[PropEntry]) -> [usize; 8] {
    let mut max_lengths = [0usize; 8];
    for entry in entries {
        for (index, field) in entry.fields().iter().enumerate() {
            max_lengths[index] = max_lengths[index].max(field.len());
        }
    }
    max_lengths
}

/// Sort entries by the chosen priority. `note` sorts in reverse (done
/// entries first); `class.to` sorts by class then new name; the rest
/// sort by their single field.
pub fn sort_props(entries: &[PropEntry], sort_priority: &str) -> Vec<PropEntry> {
    let mut sorted = entries.to_vec();
    match sort_priority {
        "class.to" => sorted.sort_by(|a, b| (&a.class, &a.to).cmp(&(&b.class, &b.to))),
        "note" => sorted.sort_by(|a, b| b.comment.cmp(&a.comment)),
        "changed" => sorted.sort_by(|a, b| a.changed.cmp(&b.changed)),
        "class" => sorted.sort_by(|a, b| a.class.cmp(&b.class)),
        "from" => sorted.sort_by(|a, b| a.from.cmp(&b.from)),
        "to" => sorted.sort_by(|a, b| a.to.cmp(&b.to)),
        "kw" => sorted.sort_by(|a, b| a.kwcheck.cmp(&b.kwcheck)),
        _ => {}
    }
    sorted
}

/// Output base name: strip the extension and a `_work` suffix.
pub fn file_basename(input_filename: &str) -> String {
    for extension in [".txt", ".py"] {
        if let Some(stem) = input_filename.strip_suffix(extension) {
            return stem.strip_suffix("_work").unwrap_or(stem).to_string();
        }
    }
    input_filename.to_string()
}

/// The three output documents: editable text, editable Python, and the
/// compact `rna_api.py`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputFiles {
    pub txt_name: String,
    pub txt: String,
    pub py_name: String,
    pub py: String,
    pub rna_name: String,
    pub rna: String,
}

pub fn write_files(
    basename: &str,
    entries: &[PropEntry],
    max_lengths: [usize; 8],
) -> OutputFiles {
    let header = PropEntry {
        comment: "NOTE".into(),
        changed: "CHANGED".into(),
        class: "CLASS".into(),
        from: "FROM".into(),
        to: "TO".into(),
        kwcheck: "KEYWORD-CHECK".into(),
        prop_type: "TYPE".into(),
        description: "DESCRIPTION".into(),
    };
    let mut all = vec![header];
    all.extend(entries.iter().cloned());

    let mut txt = String::new();
    let mut py = String::new();
    let mut rna = String::new();
    for entry in &all {
        // Text form: '#' marks unchanged entries.
        if entry.from == entry.to {
            txt.push('#');
        } else {
            txt.push(' ');
        }
        if !entry.comment.is_empty() {
            txt.push_str(&format!("{} * ", entry.comment));
        }
        txt.push_str(&format!(
            "{}.{} -> {}:   {}  \"{}\"\n",
            entry.class, entry.from, entry.to, entry.prop_type, entry.description
        ));

        let indent = if entry.comment == "NOTE" { "#   " } else { "    " };
        rna.push_str(&format!(
            "{indent}(\"{}\", \"{}\", \"{}\", \"{}\", \"{}\"),\n",
            entry.class, entry.from, entry.to, entry.prop_type, entry.description
        ));

        // Python form: fields padded to aligned columns; the description
        // is quoted separately at the end.
        let fields = entry.fields();
        let mut padded: Vec<String> = Vec::new();
        for (index, field) in fields.iter().enumerate() {
            let blanks = " ".repeat(max_lengths[index].saturating_sub(field.len()));
            if index == fields.len() - 1 {
                padded.push(format!("\"{field}\"{blanks}"));
            } else {
                padded.push(format!("\"{field}\"{blanks}"));
            }
        }
        py.push_str(&format!("{indent}({}),\n", padded.join(", ")));
    }

    let py_document = format!(
        "rna_api = [\n{py}]\n\n'''\nfor p_note, p_changed, p_class, p_from, p_to, p_check, p_type, p_desc in rna_api:\n    print(p_to)\n\n'''\n"
    );
    OutputFiles {
        txt_name: format!("{basename}_work.txt"),
        txt,
        py_name: format!("{basename}_work.py"),
        py: py_document,
        rna_name: "rna_api.py".to_string(),
        rna: format!("rna_api = [\n{rna}]\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
NOTE * CLASS.FROM -> TO:   TYPE  \"DESCRIPTION\"
+ * ToolSettings.snap_align_rotation -> use_snap_align_rotation:    boolean    \"Align description\"
#Object.hide -> hide:   boolean  \"Hide it\"
Scene.frame_current -> frame_current:   int
EOF
Ignored.after_eof -> after_eof:   boolean
";

    #[test]
    fn prefix_checks() {
        assert_eq!(check_prefix("use_snap", "boolean"), "use_");
        assert_eq!(check_prefix("show_only_x", "boolean"), "show_");
        assert_eq!(check_prefix("bad_name", "boolean"), "BAD-PREFIX: bad");
        assert_eq!(check_prefix("hide", "boolean"), "SPECIAL-KEYWORD: hide");
        assert_eq!(check_prefix("whatever", "boolean"), "BAD-KEYWORD: whatever");
        assert_eq!(check_prefix("anything", "int"), "");
        assert_eq!(check_if_changed("a", "b"), "changed");
        assert_eq!(check_if_changed("a", "a"), "same");
    }

    #[test]
    fn parse_txt_work_file() {
        let (entries, max_lengths, done_percent) = get_props_from_txt(SAMPLE).unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].comment, "+");
        assert_eq!(entries[0].class, "ToolSettings");
        assert_eq!(entries[0].kwcheck, "use_");
        assert_eq!(entries[0].changed, "changed");
        assert_eq!(entries[1].changed, "same");
        assert_eq!(entries[2].description, "NO DESCRIPTION");
        assert!((done_percent - 100.0 / 3.0).abs() < 1e-9);
        assert_eq!(max_lengths[2], "ToolSettings".len());
    }

    #[test]
    fn sorting_and_basename() {
        let (entries, _, _) = get_props_from_txt(SAMPLE).unwrap();
        let by_class_to = sort_props(&entries, "class.to");
        assert_eq!(by_class_to[0].class, "Object");
        let by_note = sort_props(&entries, "note");
        assert_eq!(by_note[0].comment, "+");
        assert_eq!(file_basename("rna_booleans_work.txt"), "rna_booleans");
        assert_eq!(file_basename("out.py"), "out");
        assert_eq!(file_basename("out_work.py"), "out");
    }

    #[test]
    fn write_three_outputs() {
        let (entries, max_lengths, _) = get_props_from_txt(SAMPLE).unwrap();
        let sorted = sort_props(&entries, DEFAULT_SORT_CHOICE);
        let outputs = write_files("rna_booleans", &sorted, max_lengths);
        assert_eq!(outputs.txt_name, "rna_booleans_work.txt");
        assert!(outputs.txt.contains("ToolSettings.snap_align_rotation -> use_snap_align_rotation"));
        assert!(outputs.py.starts_with("rna_api = [\n#   (\"NOTE\""));
        assert!(outputs.py.contains("for p_note, p_changed"));
        assert_eq!(outputs.rna_name, "rna_api.py");
        assert!(outputs.rna.contains("(\"Object\", \"hide\", \"hide\", \"boolean\", \"Hide it\")"));
    }

    #[test]
    fn command_line_validation() {
        assert_eq!(
            check_commandline(&["in.txt".into()]).unwrap(),
            CommandLine { input_file: "in.txt".into(), sort_priority: "class.to".into() }
        );
        assert_eq!(
            check_commandline(&["in.py".into(), "kw".into()]).unwrap().sort_priority,
            "kw"
        );
        assert!(check_commandline(&[]).is_err());
        assert_eq!(check_commandline(&["-h".into()]).unwrap_err(), "HELP");
        assert!(check_commandline(&["in.md".into()]).is_err());
        assert!(check_commandline(&["in.txt".into(), "bogus".into()]).is_err());
        assert!(usage_text("rna_cleaner.py").contains("class|from|to|kw|class.to"));
    }
}
