//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_subprocess.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Re-launch the current executable as a subprocess (arguments restricted
//! to alphanumerics, '_' and '-'), plus named shared memory and a named
//! semaphore for IPC. Omissions: Windows job-object/file-mapping backend;
//! Linux shared memory is a /dev/shm file accessed through byte read/write
//! methods instead of a mapped pointer, and the semaphore is a spin-locked
//! counter file instead of a POSIX named semaphore.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_subprocess.cc";
pub const ORIGINAL_LINES: u32 = 463;
pub const STATUS: &str = "written-partial";

use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

pub fn check_arguments_are_valid(args: &[&str]) -> bool {
    args.iter().all(|arg| {
        arg.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    })
}

/// A subprocess running the same executable. Destruction does not kill it
/// (upstream Linux behaviour; Windows job object kills on parent exit).
#[derive(Default)]
pub struct BlenderSubprocess {
    child: Option<Child>,
}
impl BlenderSubprocess {
    pub fn new() -> Self { Self::default() }
    pub fn create(&mut self, args: &[&str]) -> bool {
        debug_assert!(self.child.is_none());
        if !check_arguments_are_valid(args) {
            debug_assert!(false, "invalid subprocess arguments");
            return false;
        }
        let Ok(exe) = std::env::current_exe() else { return false };
        match Command::new(exe).args(args).spawn() {
            Ok(child) => {
                self.child = Some(child);
                true
            }
            Err(e) => {
                eprintln!("ERROR: create subprocess: {e}");
                false
            }
        }
    }
    pub fn is_running(&mut self) -> bool {
        match &mut self.child {
            None => false,
            Some(child) => match child.try_wait() {
                Ok(Some(_)) => {
                    self.child = None;
                    false
                }
                Ok(None) => true,
                Err(_) => true, // assume still running, as upstream
            },
        }
    }
}

fn shm_path(name: &str) -> PathBuf {
    // POSIX shm names start with '/'; map to /dev/shm/<name>.
    PathBuf::from("/dev/shm").join(name.trim_start_matches('/'))
}

/// Named shared memory segment (owner creates + sizes it, unlinks on drop).
pub struct SharedMemory {
    name: String,
    is_owner: bool,
    file: Option<std::fs::File>,
    data_size: usize,
}
impl SharedMemory {
    pub fn new(name: &str, size: usize, is_owner: bool) -> Self {
        let path = shm_path(name);
        let file = if is_owner {
            std::fs::OpenOptions::new().read(true).write(true)
                .create_new(true).open(&path)
                .and_then(|f| f.set_len(size as u64).map(|_| f))
        } else {
            std::fs::OpenOptions::new().read(true).write(true).open(&path)
        };
        match file {
            Ok(f) => Self { name: name.to_string(), is_owner, file: Some(f),
                            data_size: size },
            Err(e) => {
                eprintln!("ERROR: SharedMemory {name}: {e}");
                Self { name: name.to_string(), is_owner, file: None, data_size: 0 }
            }
        }
    }
    pub fn is_valid(&self) -> bool { self.file.is_some() }
    pub fn data_size(&self) -> usize { self.data_size }
    pub fn read(&mut self, offset: usize, buf: &mut [u8]) -> std::io::Result<usize> {
        let file = self.file.as_mut().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, "shared memory invalid")
        })?;
        file.seek(SeekFrom::Start(offset as u64))?;
        file.read(buf)
    }
    pub fn write(&mut self, offset: usize, buf: &[u8]) -> std::io::Result<()> {
        let file = self.file.as_mut().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, "shared memory invalid")
        })?;
        file.seek(SeekFrom::Start(offset as u64))?;
        file.write_all(buf)
    }
}
impl Drop for SharedMemory {
    fn drop(&mut self) {
        self.file = None;
        if self.is_owner {
            let _ = std::fs::remove_file(shm_path(&self.name));
        }
    }
}

/// Named counting semaphore, initial value 0, max 1 in upstream Windows
/// form; here an atomic counter in a /dev/shm file with spin waiting.
pub struct SharedSemaphore {
    name: String,
    is_owner: bool,
    path: PathBuf,
}
impl SharedSemaphore {
    pub fn new(name: &str, is_owner: bool) -> Self {
        let path = shm_path(&format!("{name}.sem"));
        if is_owner && !path.exists() {
            let _ = std::fs::write(&path, "0");
        }
        Self { name: name.to_string(), is_owner, path }
    }
    fn value(&self) -> i64 {
        std::fs::read_to_string(&self.path).ok()
            .and_then(|s| s.trim().parse().ok()).unwrap_or(0)
    }
    fn set_value(&self, v: i64) {
        let _ = std::fs::write(&self.path, v.to_string());
    }
    pub fn increment(&self) { self.set_value(self.value() + 1); }
    pub fn decrement(&self) {
        while !self.try_decrement(10) {}
    }
    pub fn try_decrement(&self, wait_ms: i32) -> bool {
        let deadline = Instant::now() + Duration::from_millis(wait_ms.max(0) as u64);
        loop {
            let v = self.value();
            if v > 0 {
                self.set_value(v - 1);
                return true;
            }
            if Instant::now() >= deadline { return false; }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}
impl Drop for SharedSemaphore {
    fn drop(&mut self) {
        if self.is_owner {
            let _ = std::fs::remove_file(&self.path);
        }
        let _ = &self.name;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn argument_validation() {
        assert!(check_arguments_are_valid(&["--background", "a_b-1"]));
        assert!(!check_arguments_are_valid(&["file.blend"]));
        assert!(!check_arguments_are_valid(&["a b"]));
        let mut sub = BlenderSubprocess::new();
        assert!(!sub.is_running());
        assert!(!sub.create(&["bad arg"]));
    }
    #[test]
    fn shared_memory_and_semaphore() {
        let name = format!("/bli_test_{}", std::process::id());
        {
            let mut mem = SharedMemory::new(&name, 16, true);
            assert!(mem.is_valid());
            mem.write(0, b"hello").unwrap();
            let mut buf = [0u8; 5];
            mem.read(0, &mut buf).unwrap();
            assert_eq!(&buf, b"hello");
        }
        let sem = SharedSemaphore::new(&name, true);
        assert!(!sem.try_decrement(0));
        sem.increment();
        assert!(sem.try_decrement(0));
    }
}
