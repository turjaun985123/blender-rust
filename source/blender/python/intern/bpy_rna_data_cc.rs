//! Rust port of `source/blender/python/intern/bpy_rna_data.cc`.
//!
//! `BlendData.temp_data(filepath=None)`: a static context manager creating
//! a temporary `Main` (filepath defaulting to the open file's), yielding
//! its BlendData RNA, and freeing + invalidating it on exit. The three
//! misuse errors match the original RuntimeError messages.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_data.cc";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written-partial";
// Omitted: CPython GC type, live Main allocation/free (C-API runtime /
// DNA); lifecycle state machine ported over a stand-in Main record.

pub const TEMP_DATA_METHOD: (&str, &str) =
    ("temp_data", "METH_STATIC|METH_VARARGS|METH_KEYWORDS");
pub const TEMP_DATA_KEYWORDS: [&str; 1] = ["filepath"];
pub const DATA_CONTEXT_METHODS: [(&str, &str); 2] =
    [("__enter__", "METH_NOARGS"), ("__exit__", "METH_VARARGS")];

/// Stand-in temporary Main.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TempMain { pub filepath: String, pub id_count: usize, pub freed: bool }

#[derive(Clone, Debug, PartialEq, Eq)]
enum State { Created, Entered, Exited }

/// The context-manager object (`bpy_rna_data_context`).
#[derive(Clone, Debug)]
pub struct DataContext {
    filepath: String,
    state: State,
    main: Option<TempMain>,
}

impl DataContext {
    /// `temp_data(filepath=None)`: None inherits the current file path.
    pub fn temp_data(filepath: Option<&str>, current_filepath: &str) -> Self {
        Self { filepath: filepath.unwrap_or(current_filepath).to_string(),
               state: State::Created, main: None }
    }

    /// `__enter__`: create the temporary Main, return its BlendData view.
    pub fn enter(&mut self) -> Result<&TempMain, &'static str> {
        if self.state != State::Created {
            return Err("Context manager already entered");
        }
        self.main = Some(TempMain { filepath: self.filepath.clone(), id_count: 0, freed: false });
        self.state = State::Entered;
        Ok(self.main.as_ref().unwrap())
    }

    /// `__exit__`: free the Main and invalidate the yielded BlendData.
    pub fn exit(&mut self) -> Result<(), &'static str> {
        match self.state {
            State::Created => Err("Context manager not entered"),
            State::Exited => Err("Context manager already exited"),
            State::Entered => {
                if let Some(m) = &mut self.main { m.freed = true; m.id_count = 0; }
                self.state = State::Exited;
                Ok(())
            }
        }
    }

    pub fn is_valid(&self) -> bool { self.state == State::Entered }
}

/// `BPY_rna_data_context_type_ready`: 0 on success.
pub fn bpy_rna_data_context_type_ready(ready: &mut bool) -> i32 { *ready = true; 0 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_errors() {
        let mut ctx = DataContext::temp_data(None, "/tmp/a.blend");
        assert_eq!(ctx.exit().unwrap_err(), "Context manager not entered");
        assert_eq!(ctx.enter().unwrap().filepath, "/tmp/a.blend");
        assert!(ctx.is_valid());
        assert_eq!(ctx.enter().unwrap_err(), "Context manager already entered");
        ctx.exit().unwrap();
        assert!(!ctx.is_valid());
        assert_eq!(ctx.exit().unwrap_err(), "Context manager already exited");
        let mut named = DataContext::temp_data(Some("/tmp/b.blend"), "/tmp/a.blend");
        assert_eq!(named.enter().unwrap().filepath, "/tmp/b.blend");
    }
}
