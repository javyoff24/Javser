//! Structured, dependency-free logging and lightweight runtime metrics.
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel { Debug, Info, Warn, Error }

impl LogLevel {
    pub fn as_str(self) -> &'static str {
        match self { Self::Debug => "DEBUG", Self::Info => "INFO", Self::Warn => "WARN", Self::Error => "ERROR" }
    }
}

#[derive(Debug, Clone)]
pub struct LoggerConfig {
    pub minimum_level: LogLevel,
    pub console: bool,
    pub file: Option<PathBuf>,
    pub max_file_bytes: u64,
}

impl Default for LoggerConfig {
    fn default() -> Self {
        Self { minimum_level: LogLevel::Info, console: true, file: None, max_file_bytes: 5 * 1024 * 1024 }
    }
}

struct LoggerInner { config: LoggerConfig, file: Option<File>, file_size: u64 }

/// Cloneable logger. Writes are serialized so concurrent callers cannot interleave lines.
#[derive(Clone)]
pub struct Logger { inner: Arc<Mutex<LoggerInner>> }

impl Logger {
    pub fn new(config: LoggerConfig) -> io::Result<Self> {
        if config.max_file_bytes == 0 { return Err(io::Error::new(io::ErrorKind::InvalidInput, "max_file_bytes must be greater than zero")); }
        let (file, file_size) = if let Some(path) = &config.file {
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) { fs::create_dir_all(parent)?; }
            let size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            (Some(OpenOptions::new().create(true).append(true).open(path)?), size)
        } else { (None, 0) };
        Ok(Self { inner: Arc::new(Mutex::new(LoggerInner { config, file, file_size })) })
    }

    pub fn log(&self, level: LogLevel, message: impl AsRef<str>) -> io::Result<()> {
        let mut inner = self.inner.lock().map_err(|_| io::Error::other("logger lock poisoned"))?;
        if level < inner.config.minimum_level { return Ok(()); }
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let safe_message = message.as_ref().replace('\r', "\\r").replace('\n', "\\n");
        let line = format!("[{timestamp}] {} {safe_message}\n", level.as_str());
        if inner.config.console {
            let mut stderr = io::stderr().lock();
            stderr.write_all(line.as_bytes())?;
        }
        if let Some(path) = inner.config.file.clone() {
            if inner.file_size.saturating_add(line.len() as u64) > inner.config.max_file_bytes {
                inner.file.take();
                let rotated = rotation_path(&path);
                if rotated.exists() { fs::remove_file(&rotated)?; }
                if path.exists() { fs::rename(&path, &rotated)?; }
                inner.file = Some(OpenOptions::new().create(true).append(true).open(&path)?);
                inner.file_size = 0;
            }
            if let Some(file) = inner.file.as_mut() { file.write_all(line.as_bytes())?; file.flush()?; }
            inner.file_size = inner.file_size.saturating_add(line.len() as u64);
        }
        Ok(())
    }
    pub fn debug(&self, message: impl AsRef<str>) -> io::Result<()> { self.log(LogLevel::Debug, message) }
    pub fn info(&self, message: impl AsRef<str>) -> io::Result<()> { self.log(LogLevel::Info, message) }
    pub fn warn(&self, message: impl AsRef<str>) -> io::Result<()> { self.log(LogLevel::Warn, message) }
    pub fn error(&self, message: impl AsRef<str>) -> io::Result<()> { self.log(LogLevel::Error, message) }
}

fn rotation_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".1");
    PathBuf::from(name)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetricsSnapshot {
    pub requests_total: u64,
    pub requests_2xx: u64,
    pub requests_4xx: u64,
    pub requests_5xx: u64,
    pub errors_total: u64,
}

#[derive(Default)]
pub struct Metrics {
    requests_total: AtomicU64,
    requests_2xx: AtomicU64,
    requests_4xx: AtomicU64,
    requests_5xx: AtomicU64,
    errors_total: AtomicU64,
}

impl Metrics {
    pub fn new() -> Self { Self::default() }
    pub fn record_request(&self, status: u16) {
        self.requests_total.fetch_add(1, Ordering::Relaxed);
        match status {
            200..=299 => { self.requests_2xx.fetch_add(1, Ordering::Relaxed); }
            400..=499 => { self.requests_4xx.fetch_add(1, Ordering::Relaxed); }
            500..=599 => { self.requests_5xx.fetch_add(1, Ordering::Relaxed); }
            _ => {}
        }
    }
    pub fn record_error(&self) { self.errors_total.fetch_add(1, Ordering::Relaxed); }
    pub fn snapshot(&self) -> MetricsSnapshot {
        MetricsSnapshot {
            requests_total: self.requests_total.load(Ordering::Relaxed),
            requests_2xx: self.requests_2xx.load(Ordering::Relaxed),
            requests_4xx: self.requests_4xx.load(Ordering::Relaxed),
            requests_5xx: self.requests_5xx.load(Ordering::Relaxed),
            errors_total: self.errors_total.load(Ordering::Relaxed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, time::Duration};

    fn temp_file(label: &str) -> PathBuf {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_nanos();
        std::env::temp_dir().join(format!("javser-{label}-{}-{stamp}.log", std::process::id()))
    }

    #[test]
    fn writes_log_lines_and_escapes_newlines() {
        let path = temp_file("write");
        let logger = Logger::new(LoggerConfig { console: false, file: Some(path.clone()), ..Default::default() }).unwrap();
        logger.info("hello\nworld").unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("INFO hello\\nworld"));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn filters_below_minimum_level() {
        let path = temp_file("filter");
        let logger = Logger::new(LoggerConfig { minimum_level: LogLevel::Warn, console: false, file: Some(path.clone()), ..Default::default() }).unwrap();
        logger.info("hidden").unwrap();
        logger.warn("visible").unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(!text.contains("hidden"));
        assert!(text.contains("visible"));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn rotates_file_when_size_limit_is_reached() {
        let path = temp_file("rotate");
        let logger = Logger::new(LoggerConfig { console: false, file: Some(path.clone()), max_file_bytes: 30, ..Default::default() }).unwrap();
        logger.info("first entry").unwrap();
        logger.info("second entry").unwrap();
        assert!(rotation_path(&path).exists());
        assert!(path.exists());
        fs::remove_file(&path).unwrap();
        fs::remove_file(rotation_path(&path)).unwrap();
    }

    #[test]
    fn tracks_http_status_classes_and_errors() {
        let metrics = Metrics::new();
        metrics.record_request(200);
        metrics.record_request(404);
        metrics.record_request(503);
        metrics.record_error();
        assert_eq!(metrics.snapshot(), MetricsSnapshot { requests_total: 3, requests_2xx: 1, requests_4xx: 1, requests_5xx: 1, errors_total: 1 });
    }
}
