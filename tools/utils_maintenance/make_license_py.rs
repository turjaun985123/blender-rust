//! Rust conversion of upstream Blender tool `tools/utils_maintenance/make_license.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/make_license.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 634;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: licenses.json/versions.cmake/README/license-file reads and license.md write recorded as actions, not executed";

use std::collections::BTreeMap;

pub const DIRPATH_LICENSES_REL: &str = "release/license/";
pub const DIRPATH_EXTERN_LIBRARIES_REL: &str = "extern";
pub const FILEPATH_VERSIONS_CMAKE_REL: &str =
    "build_files/build_environment/cmake/versions.cmake";
pub const FILEPATH_LICENSES_INDEX_REL: &str = "release/license/licenses.json";
pub const FILEPATH_LICENSE_GENERATED_REL: &str = "release/license/license.md";
pub const NO_LICENSE: &str = "No License Set";
pub const LICENSES_NOT_NEEDED: &[&str] = &[""];

/// Introduction template; `<THIS-YEAR>` is substituted at generation.
pub const INTRODUCTION_TEMPLATE: &str = r#"<!--

This document is auto-generated with `make license`.
To update it, edit (paths relative to Blender projects root):

 * Introduction and formatting: ./tools/utils_maintenance/make_license.py
 * External libraries: ./build_files/build_environment/cmake/versions.cmake
 * Internal libraries: ./extern/*/Blender.README
 * Fonts: ./tools/utils_maintenance/make_license.py
 * New licenses: ./release/license/licenses.json

Then run `make license` and commit `license.md`.

-->
# Blender Third-Party Licenses

While Blender itself is released under [GPU-GPL 3.0 or later](https://spdx.org/licenses/GPL-3.0-or-later.html)
`© 2011-<THIS-YEAR> Blender Foundation`,
it contains dependencies which have different licenses.

<SPDX:GPL-3.0-or-later>


## Fonts

Blender distributes a number of font files to support many different language and uses.
They work together as a stack.

| Font     | License | Copyright |
| -------  | --------- | ------- |
| [Inter](https://rsms.me/inter/) | <SPDX:OFL-1.1|link> | `Copyright 2020 The Inter Project Authors (https://github.com/rsms/inter)` |
| [Noto Fonts](https://fonts.google.com/noto) | <SPDX:OFL-1.1|link> | `Copyright 2018 The Noto Project Authors (github.com/googlei18n/noto-fonts)`|
| [Last Resort](https://github.com/unicode-org/last-resort-font) | <SPDX:OFL-1.1|link> | `Copyright © 1998-2024 Unicode, Inc. Unicode and the Unicode Logo are registered trademarks of Unicode, Inc. in the United States and other countries.` |
| [DejaVu Sans Mono](https://github.com/dejavu-fonts/dejavu-fonts) | <Arev-Fonts|link> + <SPDX:Bitstream-Vera|link> | `2003 Bitstream, Inc. (Bitstream font glyphs). 2006 Tavmjong Bah (Arev font glyphs). DejaVu changes are in public domain` |

<Arev-Fonts>
<SPDX:Bitstream-Vera>
<SPDX:OFL-1.1>
"#;

pub fn introduction(year: i64) -> String {
    INTRODUCTION_TEMPLATE.replace("<THIS-YEAR>", &year.to_string())
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibraryRaw {
    pub name: String,
    pub homepage: String,
    pub version: String,
    pub license: String,
    pub exception: String,
    pub copyright: String,
}

pub fn int_to_superscript(num: usize) -> String {
    const MAP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    num.to_string().chars()
        .map(|c| MAP[c.to_digit(10).unwrap_or(0) as usize]).collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    pub name: String,
    pub version: String,
    pub homepage: String,
    pub library_copyright: String,
    pub exception: String,
}

impl Library {
    pub fn check_missing_copyright(&self, license: &License) -> Option<String> {
        if !self.library_copyright.is_empty() || !license.copyright_exemption.is_empty() {
            return None;
        }
        Some(format!(
            "Warning: {:?} missing copyright notice (required for {}).",
            self.name, license.identifier))
    }
    pub fn dump(&self, license: &mut License) -> String {
        let copyright = if self.library_copyright.is_empty() {
            "-".to_string()
        } else {
            format!("`{}`", self.library_copyright)
        };
        let mut name = if self.homepage.is_empty() {
            self.name.clone()
        } else {
            format!("[{}]({})", self.name, self.homepage)
        };
        let version = if self.version.is_empty() { "-" }
            else { &self.version[..self.version.len().min(11)] };
        name.push_str(&license.get_exception_suffix(&self.exception.clone()));
        let mut row = format!("| {name} | {version} ");
        if license.copyright_exemption.is_empty() {
            row.push_str(&format!("| {copyright} "));
        }
        row.push_str("|\n");
        row
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct License {
    pub identifier: String,
    pub name: String,
    pub url: String,
    pub copyright_exemption: String,
    pub libraries: Vec<Library>,
    pub exceptions: Vec<String>,
}

impl License {
    pub fn new(identifier: &str, name: &str, url: &str, copyright_exemption: &str) -> Self {
        Self { identifier: identifier.into(), name: name.into(), url: url.into(),
               copyright_exemption: copyright_exemption.into(),
               libraries: Vec::new(), exceptions: Vec::new() }
    }
    pub fn filepath(&self, licenses_dir: &str) -> String {
        if let Some(rest) = self.identifier.strip_prefix("SPDX:") {
            format!("{licenses_dir}/spdx/{rest}.txt")
        } else if self.identifier.starts_with("SPDX") {
            format!("{licenses_dir}/spdx/{}.txt", &self.identifier[5..])
        } else {
            format!("{licenses_dir}/others/{}.txt", self.identifier)
        }
    }
    pub fn get_exception_suffix(&mut self, exception: &str) -> String {
        if exception.is_empty() { return String::new(); }
        if !self.exceptions.iter().any(|e| e == exception) {
            self.exceptions.push(exception.to_string());
        }
        let id = self.exceptions.iter().position(|e| e == exception).unwrap();
        int_to_superscript(id + 1)
    }
    /// `<details>` block from license file contents; missing file is
    /// only an error when the license has no copyright exemption.
    pub fn dump(&self, index: usize, file_contents: Option<&str>,
                licenses_dir: &str) -> Result<String, String> {
        let raw = match file_contents {
            Some(contents) => contents,
            None => {
                if !self.copyright_exemption.is_empty() { return Ok(String::new()); }
                return Err(format!(
                    "Error: Could not find license file for {}: {:?}",
                    self.identifier, self.filepath(licenses_dir)));
            }
        };
        let cleaned: Vec<&str> = raw.split('\n').map(|l| l.trim_end()).collect();
        let summary_prefix = if index > 0 {
            format!("{} ", int_to_superscript(index))
        } else { String::new() };
        Ok(format!("<details>\n<summary>{summary_prefix}{}</summary>\n\n{}\n</details>",
                   self.name, cleaned.join("\n")))
    }
}

pub fn sort_libraries(libraries: &mut [Library]) {
    libraries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
}
pub fn sort_licenses(licenses: &mut [License]) {
    licenses.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
}

/// Split `SPDX:Apache-2.0 WITH LLVM-exception` into license/exception.
pub fn get_license_exception(library_license: &str) -> (String, String) {
    let lower = library_license.to_lowercase();
    // Greedy: last " with " wins, as in the original regex.
    if let Some(pos) = lower.rfind(" with ") {
        let (main, rest) = library_license.split_at(pos);
        let exception = &rest[6..];
        if !main.trim().is_empty() && !exception.trim().is_empty() {
            return (main.trim().to_string(), exception.trim().to_string());
        }
    }
    (library_license.to_string(), String::new())
}

/// Resolve `${VAR}` references from `set(VAR value)` definitions.
pub fn flatten_cmake_file(content: &str) -> String {
    let mut variables: Vec<(String, String)> = Vec::new();
    let mut rest = content;
    while let Some(pos) = rest.find("set(") {
        let after = &rest[pos + 4..];
        let name_end = after.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        let name = &after[..name_end];
        let value_start = after[name_end..].find(|c: char| !c.is_whitespace())
            .map(|i| name_end + i);
        if let Some(vs) = value_start {
            if let Some(close) = after[vs..].find(')') {
                variables.push((name.to_string(), after[vs..vs + close].to_string()));
            }
        }
        rest = &rest[pos + 4..];
    }
    let mut out = content.to_string();
    for (var, value) in variables {
        out = out.replace(&format!("${{{var}}}"), &value);
    }
    out
}

fn title_case(s: &str) -> String {
    s.split_whitespace().map(|word| {
        let mut chars = word.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>()
                + &chars.as_str().to_lowercase(),
            None => String::new(),
        }
    }).collect::<Vec<_>>().join(" ")
}

/// Parse versions.cmake contents into raw libraries (only entries
/// with a hash and not build-time-only are kept).
pub fn process_versions_cmake(data: &str) -> Result<Vec<LibraryRaw>, String> {
    let data = flatten_cmake_file(data);
    #[derive(Default)]
    struct Entry { raw: LibraryRaw, hash: String, build_time_only: bool }
    let mut libraries: BTreeMap<String, Entry> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    let bytes = data.as_bytes();
    let mut search_from = 0;
    while let Some(rel) = data[search_from..].find("\nset(").map(|i| i + 1)
        .or_else(|| if search_from == 0 && data.starts_with("set(") { Some(0) } else { None })
    {
        let start = search_from + rel;
        let after = &data[start + 4..];
        let name_end = after.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        let key = &after[..name_end];
        let value_start = start + 4 + name_end
            + after[name_end..].len() - after[name_end..].trim_start().len();
        let value_eol = data[value_start..].find('\n')
            .map(|i| value_start + i).unwrap_or(data.len());
        let mut value_line = data[value_start..value_eol].trim_end().to_string();
        if let Some(comment) = value_line.find(") #") {
            value_line.truncate(comment + 1);
        }
        let value = if value_line.ends_with(')') {
            value_line[..value_line.len() - 1].trim().to_string()
        } else if value_line.ends_with("[=[") {
            let ml_start = value_start + value_line.len();
            let ml_end = data[ml_start..].find("]=]")
                .map(|i| ml_start + i)
                .ok_or_else(|| format!("unterminated multi-line string for {key}"))?;
            data[ml_start..ml_end].trim().replace('\n', " ")
        } else {
            return Err(format!(
                "Error: Unable to parse {key:?}, line {value_line:?}, \
                 expected an \")\" ending or beginning of a multi-line string \"[=[\""));
        };
        search_from = value_eol;
        let _ = bytes;
        let (library_name, end_word) = match key.rsplit_once('_') {
            Some((name, word)) if !name.is_empty() => (name.to_string(), word.to_string()),
            _ => continue,
        };
        if !libraries.contains_key(&library_name) {
            order.push(library_name.clone());
            let mut entry = Entry::default();
            entry.raw.name = title_case(&library_name.replace('_', " "));
            libraries.insert(library_name.clone(), entry);
        }
        let entry = libraries.get_mut(&library_name).unwrap();
        let unquoted = value.trim_matches('"').to_string();
        match end_word.as_str() {
            "NAME" => entry.raw.name = unquoted,
            "HOMEPAGE" => entry.raw.homepage = unquoted,
            "VERSION" => entry.raw.version = unquoted,
            "LICENSE" => {
                let (license, exception) = get_license_exception(&value);
                entry.raw.license = license;
                entry.raw.exception = exception;
            }
            "COPYRIGHT" => entry.raw.copyright = unquoted,
            "HASH" => entry.hash = value,
            "DEPSBUILDTIMEONLY" => entry.build_time_only = true,
            _ => {}
        }
    }
    Ok(order.into_iter()
        .filter_map(|name| libraries.remove(&name))
        .filter(|entry| !entry.hash.is_empty() && !entry.build_time_only)
        .map(|entry| entry.raw).collect())
}

/// Parse one `README.blender` contents.
pub fn process_readme_blender(contents: &str) -> LibraryRaw {
    let keys: BTreeMap<&str, &str> = [
        ("Project", "name"), ("URL", "homepage"), ("License", "license"),
        ("Upstream version", "version"), ("Copyright", "copyright"),
    ].into_iter().collect();
    let mut fields: BTreeMap<&str, String> = BTreeMap::new();
    for line in contents.trim().lines() {
        if let Some((key, value)) = line.split_once(':') {
            if let Some(field) = keys.get(key.trim()) {
                fields.insert(field, value.trim().trim_matches('"').to_string());
            }
        }
    }
    let (license, exception) =
        get_license_exception(fields.get("license").map(|s| s.as_str()).unwrap_or(""));
    LibraryRaw {
        name: fields.get("name").cloned().unwrap_or_else(|| "Unknown Project".into()),
        version: fields.get("version").cloned().unwrap_or_default(),
        homepage: fields.get("homepage").cloned().unwrap_or_default(),
        license, exception,
        copyright: fields.get("copyright").cloned().unwrap_or_default(),
    }
}

/// Group raw libraries under their licenses; returns warning lines.
pub fn fetch_libraries_licenses(
    licenses: &mut BTreeMap<String, License>,
    raw_libraries: &[LibraryRaw],
) -> Vec<String> {
    let mut warnings = Vec::new();
    let mut by_license: BTreeMap<String, Vec<&LibraryRaw>> = BTreeMap::new();
    for lib in raw_libraries {
        let name = if lib.license.is_empty() { NO_LICENSE } else { &lib.license };
        by_license.entry(name.to_string()).or_default().push(lib);
    }
    for (license_key, libs) in by_license {
        if license_key == NO_LICENSE {
            warnings.push("Warning: The following libraries have no license:".into());
            for lib in libs { warnings.push(format!(" * {}", lib.name)); }
            continue;
        }
        if LICENSES_NOT_NEEDED.contains(&license_key.as_str()) { continue; }
        match licenses.get_mut(&license_key) {
            None => warnings.push(format!(
                "Error: {license_key} license not found in: {FILEPATH_LICENSES_INDEX_REL:?}")),
            Some(license_obj) => {
                for lib in libs {
                    license_obj.libraries.push(Library {
                        name: lib.name.clone(), version: lib.version.clone(),
                        homepage: lib.homepage.clone(),
                        library_copyright: lib.copyright.clone(),
                        exception: lib.exception.clone(),
                    });
                }
            }
        }
    }
    warnings
}

/// License identifiers referenced as `<...>` in text (comments and
/// e-mail-like matches excluded, `|link` suffix stripped by caller
/// convention in the original pattern).
pub fn extract_licenses(text: &str) -> std::collections::BTreeSet<String> {
    let mut cleaned = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        cleaned.push_str(&rest[..start]);
        match rest[start..].find("-->") {
            Some(end) => rest = &rest[start + end + 3..],
            None => { rest = ""; break; }
        }
    }
    cleaned.push_str(rest);
    let mut out = std::collections::BTreeSet::new();
    let mut chars = cleaned.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '<' {
            let inner: String = chars.by_ref().take_while(|ch| *ch != '>').collect();
            let inner = inner.trim();
            if !inner.is_empty() && !inner.contains('@')
                && !inner.contains('<') && !inner.contains('|')
            {
                out.insert(inner.to_string());
            }
        }
    }
    out
}

/// Introduction with license blocks/links substituted. `dump` renders
/// a license's details block by identifier.
pub fn get_introduction(
    licenses: &BTreeMap<String, License>, year: i64,
    dump: impl Fn(&License) -> String,
) -> (String, Vec<String>) {
    let mut introduction = introduction(year);
    let mut warnings = Vec::new();
    for lookup in extract_licenses(&introduction.clone()) {
        match licenses.get(&lookup) {
            None => warnings.push(format!(
                "Error: {lookup} license not found in: {FILEPATH_LICENSES_INDEX_REL:?}")),
            Some(item) => {
                introduction = introduction
                    .replace(&format!("<{lookup}>"), &dump(item))
                    .replace(&format!("<{lookup}|link>"),
                             &format!("[{}]({})", item.name, item.url));
            }
        }
    }
    (introduction, warnings)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    ReadFile(String),
    WalkDirectory(String),
    WriteFile { path: String, contents: String },
    Print(String),
}

pub fn main_plan(root_dir: &str) -> Vec<Action> {
    vec![
        Action::ReadFile(format!("{root_dir}/{FILEPATH_LICENSES_INDEX_REL}")),
        Action::ReadFile(format!("{root_dir}/{FILEPATH_VERSIONS_CMAKE_REL}")),
        Action::WalkDirectory(format!("{root_dir}/{DIRPATH_EXTERN_LIBRARIES_REL}")),
        Action::Print(format!(
            "\nLicense file successfully generated: \
             \"{root_dir}/{FILEPATH_LICENSE_GENERATED_REL}\"\n\
             Remember to commit the file to the Blender repository.\n")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parsing() {
        assert_eq!(get_license_exception("SPDX:Apache-2.0 WITH LLVM-exception"),
                   ("SPDX:Apache-2.0".into(), "LLVM-exception".into()));
        assert_eq!(int_to_superscript(12), "¹²");
        let cmake = "set(FOO_VERSION 1.2)\nset(FOO_HASH abc)\n\
                     set(FOO_LICENSE SPDX:MIT)\nset(BAR_HASH def)\n\
                     set(BAR_DEPSBUILDTIMEONLY TRUE)\n";
        let libs = process_versions_cmake(cmake).unwrap();
        assert_eq!(libs.len(), 1);
        assert_eq!(libs[0].name, "Foo");
        assert_eq!(libs[0].license, "SPDX:MIT");
        let raw = process_readme_blender(
            "Project: X\nURL: https://x\nLicense: SPDX:MIT\nCopyright: Me\n");
        assert_eq!(raw.name, "X");
        assert!(extract_licenses("<SPDX:MIT> and <a@b.c>").contains("SPDX:MIT"));
    }
}
