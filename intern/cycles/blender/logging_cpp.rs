//! Routes Cycles log messages into Blender's CLOG ("cycles" log ref) and
//! seeds the Cycles log level from CLOG's configured level.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/logging.cpp";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: CLG/CLOG backend is a stand-in sink";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Fatal,
    DFatal,
    Error,
    DError,
    Warning,
    DWarning,
    Info,
    InfoImportant,
    Debug,
    Trace,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClgLevel { Fatal, Error, Warn, Info, Debug, Trace }

/// Debug variants collapse onto their non-debug CLOG level; unknown and
/// trace both land on trace, matching upstream's switch.
pub fn cycles_to_clg(level: LogLevel) -> ClgLevel {
    match level {
        LogLevel::Fatal | LogLevel::DFatal => ClgLevel::Fatal,
        LogLevel::Error | LogLevel::DError => ClgLevel::Error,
        LogLevel::Warning | LogLevel::DWarning => ClgLevel::Warn,
        LogLevel::Info | LogLevel::InfoImportant => ClgLevel::Info,
        LogLevel::Debug => ClgLevel::Debug,
        LogLevel::Trace | LogLevel::Unknown => ClgLevel::Trace,
    }
}

pub fn clg_to_cycles(level: ClgLevel) -> LogLevel {
    match level {
        ClgLevel::Fatal => LogLevel::Fatal,
        ClgLevel::Error => LogLevel::Error,
        ClgLevel::Warn => LogLevel::Warning,
        ClgLevel::Info => LogLevel::Info,
        ClgLevel::Debug => LogLevel::Debug,
        ClgLevel::Trace => LogLevel::Trace,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LogRecord {
    pub level: ClgLevel,
    pub file_line: String,
    pub func: String,
    pub msg: String,
}

pub const LOG_REF_NAME: &str = "cycles";

/// Stand-in CLOG sink plus the Cycles-side level set at init.
#[derive(Debug, Default)]
pub struct CyclesLog {
    pub records: Vec<LogRecord>,
    pub cycles_level: Option<LogLevel>,
}

impl CyclesLog {
    /// `CCL_log_init`: install forwarding callback and map CLOG level back.
    pub fn init(clg_level: ClgLevel) -> Self {
        Self { records: Vec::new(), cycles_level: Some(clg_to_cycles(clg_level)) }
    }
    pub fn log(&mut self, level: LogLevel, file_line: &str, func: &str, msg: &str) {
        self.records.push(LogRecord {
            level: cycles_to_clg(level),
            file_line: file_line.to_string(),
            func: func.to_string(),
            msg: msg.to_string(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapping() {
        assert_eq!(cycles_to_clg(LogLevel::DWarning), ClgLevel::Warn);
        assert_eq!(cycles_to_clg(LogLevel::Unknown), ClgLevel::Trace);
        assert_eq!(clg_to_cycles(ClgLevel::Warn), LogLevel::Warning);
        let mut log = CyclesLog::init(ClgLevel::Info);
        log.log(LogLevel::Error, "a.cpp:1", "f", "boom");
        assert_eq!(log.records[0].level, ClgLevel::Error);
        assert_eq!(log.cycles_level, Some(LogLevel::Info));
    }
}
