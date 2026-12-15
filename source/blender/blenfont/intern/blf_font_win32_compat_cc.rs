//! Rust port of upstream Blender `source/blender/blenfont/intern/blf_font_win32_compat.cc`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Windows-only upstream: FreeType's own file opening cannot handle
//! Unicode paths there, so Blender feeds it a custom stream backed by
//! its UTF-8-aware fopen. The stream logic is ported over an injected
//! byte source; FT_Open_Face is a recorded action.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/intern/blf_font_win32_compat.cc";
pub const ORIGINAL_LINES: u32 = 128;
pub const STATUS: &str = "written-partial: FT_Open_Face/FT_Stream C ABI recorded as actions; file access via injected byte source instead of BLI_fopen";

/// FT_Error stand-in: 0 ok, -1 generic failure (upstream FT_THROW).
pub type FtError = i32;
pub const FT_ERR_OK: FtError = 0;
pub const FT_ERR_FAILED: FtError = -1;

/// Recorded FreeType actions for this file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FtAction {
    /// FT_Open_Face(library, FT_OPEN_STREAM, face_index).
    OpenFace { pathname: String, face_index: i64 },
}

/// Custom FT_Stream equivalent: random-access reads over font bytes.
#[derive(Clone, Debug, Default)]
pub struct AnsiStream {
    pub pathname: String,
    pub data: Option<Vec<u8>>,
    pub size: usize,
    pub pos: usize,
    pub base: usize,
    pub read_fn_set: bool,
    pub close_fn_set: bool,
}

impl AnsiStream {
    /// `FT_Stream_Open__win32_compat`: open via injected reader.
    /// Missing file and zero-sized file are both errors, with the
    /// stream left unusable (no read/close callbacks installed).
    pub fn open(pathname: &str, read_file: impl Fn(&str) -> Option<Vec<u8>>)
        -> Result<Self, FtError>
    {
        let mut stream = Self { pathname: pathname.to_string(), ..Self::default() };
        let Some(data) = read_file(pathname) else {
            return Err(FT_ERR_FAILED); // Cannot_Open_Resource
        };
        if data.is_empty() {
            return Err(FT_ERR_FAILED); // Cannot_Open_Stream
        }
        stream.size = data.len();
        stream.data = Some(data);
        stream.pos = 0;
        stream.read_fn_set = true;
        stream.close_fn_set = true;
        Ok(stream)
    }

    /// `ft_ansi_stream_io`: seek if needed, then read up to `count`.
    /// A zero-count probe past the end returns 1 (FreeType convention);
    /// reads clamp at EOF and advance `pos` by bytes actually read.
    pub fn io(&mut self, offset: usize, buffer: &mut [u8], count: usize) -> usize {
        if count == 0 && offset > self.size {
            return 1;
        }
        let Some(data) = &self.data else { return 0 };
        if offset >= data.len() {
            self.pos = offset;
            return 0;
        }
        let n = count.min(buffer.len()).min(data.len() - offset);
        buffer[..n].copy_from_slice(&data[offset..offset + n]);
        self.pos = offset + n;
        n
    }

    /// `ft_ansi_stream_close`: drop the file, zero the stream.
    pub fn close(&mut self) {
        self.data = None;
        self.size = 0;
        self.base = 0;
        self.pos = 0;
        self.read_fn_set = false;
        self.close_fn_set = false;
    }
}

/// `FT_New_Face__win32_compat`: open the stream, then hand it to
/// FT_Open_Face (recorded). On open failure nothing is recorded,
/// matching upstream freeing the stream and returning the error.
pub fn ft_new_face_win32_compat(
    pathname: &str,
    face_index: i64,
    read_file: impl Fn(&str) -> Option<Vec<u8>>,
    actions: &mut Vec<FtAction>,
) -> Result<AnsiStream, FtError> {
    let stream = AnsiStream::open(pathname, read_file)?;
    actions.push(FtAction::OpenFace { pathname: pathname.to_string(), face_index });
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stream_io_semantics() {
        let mut actions = Vec::new();
        let mut s = ft_new_face_win32_compat(
            "C:/fonts/ünïcode.ttf", 0, |_| Some(b"0123456789".to_vec()), &mut actions)
            .unwrap();
        assert_eq!(actions.len(), 1);
        assert_eq!(s.size, 10);
        let mut buf = [0u8; 4];
        assert_eq!(s.io(2, &mut buf, 4), 4);
        assert_eq!(&buf, b"2345");
        assert_eq!(s.pos, 6);
        assert_eq!(s.io(8, &mut buf, 4), 2, "clamped at EOF");
        assert_eq!(s.io(99, &mut buf, 0), 1, "past-end probe");
        assert_eq!(s.io(99, &mut buf, 4), 0);
        s.close();
        assert_eq!(s.size, 0);
        assert!(AnsiStream::open("missing", |_| None).is_err());
        assert!(AnsiStream::open("empty", |_| Some(Vec::new())).is_err());
    }
}
