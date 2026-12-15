//! Rust conversion of upstream Blender tool `release/lts/lts_download.py`.
//!
//! Generates the HTML download list for an LTS release. The current
//! date and console printing are supplied/recorded by the caller.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "release/lts/lts_download.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 70;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: today's date supplied by caller and print recorded as action, not executed";

/// Used date format: "September 30, 2020" (strftime pattern upstream).
pub const DATE_FORMAT: &str = "%B %d, %Y";

const MONTH_NAMES: [&str; 12] = [
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
];

/// Format a date the way `DATE_FORMAT` does (`%B %d, %Y`, zero-padded day).
pub fn format_date(year: i32, month: u32, day: u32) -> String {
    let name = MONTH_NAMES.get((month.wrapping_sub(1)) as usize).unwrap_or(&"");
    format!("{name} {day:02}, {year}")
}

/// Version extracted from a `major.minor.build` string. Components are
/// kept as strings, exactly as upstream (no numeric parsing).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub version: String,
    pub major: String,
    pub minor: String,
    pub build: String,
}

impl Version {
    pub fn new(version: &str) -> Result<Self, String> {
        let parts: Vec<&str> = version.split('.').collect();
        if parts.len() < 3 {
            return Err(format!("version {version:?} is not major.minor.build"));
        }
        Ok(Self {
            version: version.to_string(),
            major: parts[0].to_string(),
            minor: parts[1].to_string(),
            build: parts[2].to_string(),
        })
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.version)
    }
}

/// `(file name, display name)` pairs for every download, in order.
pub fn get_download_file_names(version: &Version) -> Vec<(String, &'static str)> {
    vec![
        (format!("blender-{version}-linux-x64.tar.xz"), "Linux"),
        (format!("blender-{version}-macos-x64.dmg"), "macOS - Intel"),
        (format!("blender-{version}-macos-arm64.dmg"), "macOS - Apple Silicon"),
        (format!("blender-{version}-windows-x64.msi"), "Windows - Installer"),
        (format!("blender-{version}-windows-x64.zip"), "Windows - Portable (.zip)"),
    ]
}

pub fn get_download_url(version: &Version, file_name: &str) -> String {
    format!(
        "https://www.blender.org/download/release/Blender{}.{}/{}",
        version.major, version.minor, file_name
    )
}

/// Generate download URLs formatted as an HTML string. `today` is the
/// already-formatted release date (see [`format_date`]).
pub fn generate_html(version: &Version, today: &str) -> String {
    let mut lines = vec![format!("Released on {today}."), String::new(), "<ul>".into()];
    for (file_name, display_name) in get_download_file_names(version) {
        let download_url = get_download_url(version, &file_name);
        lines.push(format!("  <li><a href=\"{download_url}\">{display_name}</a></li>"));
    }
    lines.push("</ul>".into());
    lines.join("\n")
}

/// Recorded effect of `print_urls`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Print(String),
}

/// Generate the download URLs and record printing them to the console.
pub fn print_urls(version: &str, today: &str) -> Result<Vec<Action>, String> {
    let version = Version::new(version)?;
    Ok(vec![Action::Print(generate_html(&version, today))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_split_and_display() {
        let v = Version::new("4.2.1").unwrap();
        assert_eq!((v.major.as_str(), v.minor.as_str(), v.build.as_str()), ("4", "2", "1"));
        assert_eq!(v.to_string(), "4.2.1");
        assert!(Version::new("4.2").is_err());
    }

    #[test]
    fn html_list() {
        let v = Version::new("3.6.5").unwrap();
        let html = generate_html(&v, &format_date(2023, 9, 5));
        assert!(html.starts_with("Released on September 05, 2023.\n\n<ul>\n"));
        assert!(html.contains(
            "<li><a href=\"https://www.blender.org/download/release/Blender3.6/blender-3.6.5-linux-x64.tar.xz\">Linux</a></li>"));
        assert!(html.contains("blender-3.6.5-macos-arm64.dmg\">macOS - Apple Silicon</a>"));
        assert!(html.ends_with("</ul>"));
        assert_eq!(get_download_file_names(&v).len(), 5);
    }
}
