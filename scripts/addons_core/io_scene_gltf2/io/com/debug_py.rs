//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Importer logging and profiling helpers.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/com/debug.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 129;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Python logging handlers/streams omitted (levels, popup buffer, formatting and profiling state modelled over plain data)";

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const LOGGER_NAME: &str = "glTFImporter";
pub const ERROR_LOGGER_NAME: &str = "glTFImporter_errors";
pub const LOG_FORMAT: &str = "%(asctime)s | %(levelname)s: %(message)s";
pub const TIME_FORMAT: &str = "%H:%M:%S";
pub const POPUP_CAPACITY: usize = 1024 * 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i64)]
pub enum Level { Debug = 10, Info = 20, Warning = 30, Error = 40, Critical = 50 }
impl Level {
    pub fn from_value(v: i64) -> Self {
        match v {
            i64::MIN..=10 => Self::Debug,
            11..=20 => Self::Info,
            21..=30 => Self::Warning,
            31..=40 => Self::Error,
            _ => Self::Critical,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Debug => "DEBUG", Self::Info => "INFO",
            Self::Warning => "WARNING", Self::Error => "ERROR",
            Self::Critical => "CRITICAL",
        }
    }
}

/// HH:MM:SS in UTC (time.gmtime equivalent).
pub fn get_timestamp() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO).as_secs();
    format_timestamp(secs)
}
pub fn format_timestamp(epoch_secs: u64) -> String {
    let day = epoch_secs % 86400;
    format!("{:02}:{:02}:{:02}", day / 3600, (day % 3600) / 60, day % 60)
}

#[derive(Debug, Default)]
pub struct Profiler {
    started: Option<Instant>,
    pub last_delta: Option<Duration>,
}
impl Profiler {
    pub fn profile_start(&mut self) -> Result<(), &'static str> {
        if self.started.is_some() { return Err("Profiling already started"); }
        self.started = Some(Instant::now());
        Ok(())
    }
    /// Returns the "Delta time: ..." profile line.
    pub fn profile_end(&mut self, label: Option<&str>) -> Result<String, &'static str> {
        let start = self.started.take().ok_or("Profiling not started")?;
        let delta = start.elapsed();
        self.last_delta = Some(delta);
        let mut out = format!("Delta time: {}", delta.as_secs_f64());
        if let Some(label) = label { out += &format!(" ({label})"); }
        Ok(out)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRecord { pub level: Level, pub message: String,
                       pub popup_label: Option<&'static str>,
                       pub to_stderr: bool }

/// Log with console level filtering, a separate error stream (ERROR
/// and above) and an in-memory popup buffer.
#[derive(Debug)]
pub struct Log {
    pub level: Level,
    pub records: Vec<LogRecord>,
    popup: Vec<(&'static str, String)>,
}
impl Log {
    pub fn new(loglevel: i64) -> Self {
        Self { level: Level::from_value(loglevel), records: vec![], popup: vec![] }
    }
    fn emit(&mut self, level: Level, popup_label: &'static str,
            message: &str, popup: bool) {
        // Error logger is fixed at ERROR; main logger uses `level`.
        let to_stderr = level >= Level::Error;
        let passes = if to_stderr { true } else { level >= self.level };
        if passes {
            self.records.push(LogRecord { level, message: message.to_string(),
                                          popup_label: None, to_stderr });
        }
        if popup && self.popup.len() < POPUP_CAPACITY {
            self.popup.push((popup_label, message.to_string()));
        }
    }
    pub fn error(&mut self, message: &str, popup: bool) {
        self.emit(Level::Error, "ERROR", message, popup);
    }
    pub fn warning(&mut self, message: &str, popup: bool) {
        self.emit(Level::Warning, "WARNING", message, popup);
    }
    pub fn info(&mut self, message: &str, popup: bool) {
        self.emit(Level::Info, "INFO", message, popup);
    }
    pub fn debug(&mut self, message: &str, popup: bool) {
        self.emit(Level::Debug, "DEBUG", message, popup);
    }
    /// Critical has no Blender level: popup label is ERROR.
    pub fn critical(&mut self, message: &str, popup: bool) {
        self.emit(Level::Critical, "ERROR", message, popup);
    }
    /// Profile has no logging level: emitted as INFO, popup PROFILE.
    pub fn profile(&mut self, message: &str, popup: bool) {
        self.emit(Level::Info, "PROFILE", message, popup);
    }
    pub fn messages(&self) -> &[(&'static str, String)] { &self.popup }
    pub fn flush(&mut self) { self.popup.clear(); }
    pub fn format_record(&self, record: &LogRecord, epoch_secs: u64) -> String {
        format!("{} | {}: {}", format_timestamp(epoch_secs),
                record.level.name(), record.message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timestamp_format() {
        assert_eq!(format_timestamp(0), "00:00:00");
        assert_eq!(format_timestamp(3661), "01:01:01");
    }
    #[test]
    fn level_filtering_and_popup() {
        let mut log = Log::new(30); // WARNING
        log.info("hidden", false);
        log.warning("shown", true);
        log.error("err", true);
        log.critical("crit", true);
        assert_eq!(log.records.len(), 3);
        assert_eq!(log.messages()[2].0, "ERROR");
        assert!(log.records[1].to_stderr);
    }
    #[test]
    fn profiler_state() {
        let mut p = Profiler::default();
        assert!(p.profile_end(None).is_err());
        p.profile_start().unwrap();
        assert!(p.profile_start().is_err());
        assert!(p.profile_end(Some("x")).unwrap().contains("(x)"));
    }
}
