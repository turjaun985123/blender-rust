//! Rust port of `intern/cycles/cmake/zstd_compress.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/cmake/zstd_compress.cpp";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written-partial: actual zstd compression and file I/O omitted; argument validation, read/compress/write stage ordering, level-19 choice and -1-on-any-failure contract modelled over stand-ins";

/// Compression level used for embedded kernel binaries.
pub const ZSTD_LEVEL: i32 = 19;

/// Stage at which the helper can fail; every failure exits -1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompressStage {
    Arguments,
    OpenInput,
    OpenOutput,
    SeekInput,
    ReadInput,
    CompressBound,
    Compress,
    WriteOutput,
    Done,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CompressInputs {
    pub argc: usize,
    pub input_open: bool,
    pub output_open: bool,
    pub seek_ok: bool,
    pub read_ok: bool,
    pub bound_is_error: bool,
    pub compress_is_error: bool,
    pub write_ok: bool,
    pub input_size: usize,
}

/// Run the helper's decision chain; returns (exit code, final stage,
/// output bound size when reached).
pub fn run_compress(inputs: &CompressInputs) -> (i32, CompressStage, usize) {
    if inputs.argc < 3 {
        return (-1, CompressStage::Arguments, 0);
    }
    if !inputs.input_open {
        return (-1, CompressStage::OpenInput, 0);
    }
    if !inputs.output_open {
        return (-1, CompressStage::OpenOutput, 0);
    }
    if !inputs.seek_ok {
        return (-1, CompressStage::SeekInput, 0);
    }
    if !inputs.read_ok {
        return (-1, CompressStage::ReadInput, 0);
    }
    if inputs.bound_is_error {
        return (-1, CompressStage::CompressBound, 0);
    }
    let bound = compress_bound(inputs.input_size);
    if inputs.compress_is_error {
        return (-1, CompressStage::Compress, bound);
    }
    if !inputs.write_ok {
        return (-1, CompressStage::WriteOutput, bound);
    }
    (0, CompressStage::Done, bound)
}

/// Upper bound on compressed size (stand-in for the zstd bound:
/// input plus a small frame overhead).
pub fn compress_bound(input_size: usize) -> usize {
    input_size + input_size / 255 + 64
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ok() -> CompressInputs {
        CompressInputs {
            argc: 3,
            input_open: true,
            output_open: true,
            seek_ok: true,
            read_ok: true,
            bound_is_error: false,
            compress_is_error: false,
            write_ok: true,
            input_size: 1000,
        }
    }
    #[test]
    fn success_and_failures() {
        assert_eq!(run_compress(&ok()).0, 0);
        let mut bad = ok();
        bad.argc = 2;
        assert_eq!(run_compress(&bad), (-1, CompressStage::Arguments, 0));
        bad = ok();
        bad.compress_is_error = true;
        assert_eq!(run_compress(&bad).1, CompressStage::Compress);
        assert!(compress_bound(1000) > 1000);
        assert_eq!(ZSTD_LEVEL, 19);
    }
}
