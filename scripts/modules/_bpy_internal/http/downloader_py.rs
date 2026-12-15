//! Scaffold stub for upstream Blender file `scripts/modules/_bpy_internal/http/downloader.py`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/http/downloader.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1917;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] ConditionalDownloader
// - [ ] DownloaderOptions
// - [ ] QueueSide
// - [ ] BackgroundDownloader
// - [ ] PipeMsgType
// - [ ] PipeMessage
// - [ ] DownloadReporter
// - [ ] _DummyReporter
// - [ ] QueueingReporter
// - [ ] MetadataProvider
// - [ ] MetadataProviderFilesystem
// - [ ] HTTPMetadata
// - [ ] RequestDescription
// - [ ] RequestDescriptionCounter
// - [ ] DownloadProgress
// - [ ] HTTPRequestDownloadError
// - [ ] ContentLengthUnknownError
// - [ ] ContentLengthError
// - [ ] ContentLengthTooBigError
// - [ ] HTTPRequestUnknownContentEncoding
// - [ ] DownloadCancelled
// - [ ] BackgroundProcessNotRunningError
// - [ ] __init__
// - [ ] download_to_file
// - [ ] _download_to_file
// - [ ] _request_and_stream
// - [ ] _stream_to_file
// - [ ] write_and_report
// - [ ] _add_compression_request_headers
// - [ ] _add_conditional_request_headers
