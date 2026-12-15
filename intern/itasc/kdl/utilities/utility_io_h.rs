//! Rust port of upstream Blender file `intern/itasc/kdl/utilities/utility_io.h`.
//! Upstream commit: 7d892b4e. Eat/EatWord/EatEnd stream-scanner declarations.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/utilities/utility_io.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 77;
/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, PartialEq)]
pub struct IoError { pub type_nr: i32, pub description: &'static str }
pub fn err_exp_delim() -> IoError {
    IoError { type_nr: 2, description: "Expected Delimiter not encountered" } }
pub fn err_not_a_space() -> IoError {
    IoError { type_nr: 3,
              description: "Expected space,tab or newline not encountered" } }
pub fn err_unexpected() -> IoError {
    IoError { type_nr: 4, description: "Unexpected character" } }
pub fn err_to_big() -> IoError {
    IoError { type_nr: 5,
              description: "Word that is read out of stream is bigger than maxsize" } }
pub fn err_file() -> IoError {
    IoError { type_nr: 1, description: "Error while reading stream" } }

/// Byte cursor stand-in for std::istream with one-char putback.
#[derive(Clone, Debug)]
pub struct Scanner {
    pub data: Vec<u8>,
    pub pos: usize,
    pub putback: Option<u8>,
}
impl Scanner {
    pub fn new(s: &str) -> Self {
        Self { data: s.as_bytes().to_vec(), pos: 0, putback: None } }
    pub fn get(&mut self) -> Option<u8> {
        if let Some(c) = self.putback.take() { return Some(c); }
        let c = self.data.get(self.pos).cloned();
        if c.is_some() { self.pos += 1; }
        c }
    pub fn putback(&mut self, c: u8) { self.putback = Some(c); }
    pub fn eof(&self) -> bool {
        self.putback.is_none() && self.pos >= self.data.len() }
}
