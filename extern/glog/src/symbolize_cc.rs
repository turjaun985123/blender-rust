//! Rust port of upstream `extern/glog/src/symbolize.cc` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/symbolize.cc";
pub const ORIGINAL_LINES: u32 = 952;
pub const STATUS: &str = "written-partial: unported C body: /proc/self/maps file reading, ELF section/symbol table file IO, Itanium demangling, async-signal-safe fd handling";

// ELF symbolizer core: find symbol containing a PC, append name safely.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElfSymbol { pub name: String, pub value: u64, pub size: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElfType { Elf32, Elf64, NotElf }
pub fn file_get_elf_type(header: &[u8]) -> ElfType {
    if header.len() < 5 || &header[..4] != b"\x7fELF" { return ElfType::NotElf; }
    match header[4] { 1 => ElfType::Elf32, 2 => ElfType::Elf64, _ => ElfType::NotElf }
}
pub fn read_from_offset(data: &[u8], offset: u64, out: &mut [u8]) -> Option<usize> {
    let start = usize::try_from(offset).ok()?;
    let avail = data.get(start..)?;
    let n = avail.len().min(out.len());
    out[..n].copy_from_slice(&avail[..n]);
    Some(n)
}
pub fn read_from_offset_exact(data: &[u8], offset: u64, out: &mut [u8]) -> bool {
    read_from_offset(data, offset, out) == Some(out.len())
}
/// Symbol containing pc (value <= pc < value+size; size 0 = unbounded
/// until next symbol, approximated by closest preceding symbol).
pub fn get_symbol_from_object_file<'a>(symbols: &'a [ElfSymbol], pc: u64) -> Option<&'a ElfSymbol> {
    let mut best: Option<&ElfSymbol> = None;
    for s in symbols {
        if s.value <= pc && (s.size == 0 || pc < s.value + s.size) {
            if best.map_or(true, |b| s.value >= b.value) { best = Some(s); }
        }
    }
    best
}
pub fn get_hex(v: u64) -> String { format!("{v:#x}") }
pub fn itoa_r(mut v: u64, radix: u32) -> String {
    if v == 0 { return "0".into(); }
    let mut s = Vec::new();
    while v > 0 { s.push(char::from_digit((v % u64::from(radix)) as u32, radix).unwrap_or('?')); v /= u64::from(radix); }
    s.iter().rev().collect()
}
pub fn safe_append_string(out: &mut String, cap: usize, s: &str) -> bool {
    if out.len() + s.len() > cap { return false; }
    out.push_str(s); true
}
pub fn safe_append_hex_number(out: &mut String, cap: usize, v: u64) -> bool {
    safe_append_string(out, cap, &get_hex(v))
}
/// Minimal Itanium check: `_Z...` names are mangled; full demangle unported.
pub fn is_mangled(name: &str) -> bool { name.starts_with("_Z") || name.starts_with("__Z") }
pub fn demangle_inplace(name: &str) -> String {
    // Strip leading underscores / length prefix of simple _Z<len><name> forms.
    let s = name.trim_start_matches('_');
    if let Some(rest) = s.strip_prefix('Z') {
        let digits: usize = rest.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 {
            if let Ok(len) = rest[..digits].parse::<usize>() {
                let body = &rest[digits..];
                if body.len() >= len { return body[..len].to_string(); }
            }
        }
    }
    name.to_string()
}
#[derive(Clone, Debug)]
pub struct MapEntry { pub start: u64, pub end: u64, pub offset: u64, pub path: String }
pub fn parse_maps_line(line: &str) -> Option<MapEntry> {
    // "00400000-0040c000 r-xp 00000000 08:02 1234 /path"
    let mut it = line.split_whitespace();
    let range = it.next()?; let _perms = it.next()?;
    let offset = u64::from_str_radix(it.next()?, 16).ok()?;
    let _dev = it.next()?; let _inode = it.next()?;
    let path = it.next().unwrap_or("").to_string();
    let (a, b) = range.split_once('-')?;
    Some(MapEntry { start: u64::from_str_radix(a, 16).ok()?,
                    end: u64::from_str_radix(b, 16).ok()?, offset, path })
}
pub fn find_map_containing<'a>(maps: &'a [MapEntry], pc: u64) -> Option<&'a MapEntry> {
    maps.iter().find(|m| pc >= m.start && pc < m.end)
}
pub type SymbolizeCallback = fn(fd: i32, pc: u64, out: &mut String, relocation: u64) -> i32;
pub type SymbolizeOpenObjectFileCallback = fn(pc: u64) -> Option<(i32, u64, u64, String)>;
#[derive(Default)]
pub struct Symbolizer {
    pub callback: Option<SymbolizeCallback>,
    pub open_callback: Option<SymbolizeOpenObjectFileCallback>,
    pub symbols: Vec<ElfSymbol>,
    pub maps: Vec<MapEntry>,
}
impl Symbolizer {
    pub fn install_symbolize_callback(&mut self, cb: SymbolizeCallback) { self.callback = Some(cb); }
    pub fn install_symbolize_open_object_file_callback(&mut self, cb: SymbolizeOpenObjectFileCallback) {
        self.open_callback = Some(cb);
    }
    pub fn symbolize(&self, pc: u64, out_size: usize) -> Option<String> {
        let map = find_map_containing(&self.maps, pc);
        let reloc = map.map_or(0, |m| m.start - m.offset);
        let sym = get_symbol_from_object_file(&self.symbols, pc - reloc)
            .or_else(|| get_symbol_from_object_file(&self.symbols, pc))?;
        let mut out = String::new();
        if let Some(cb) = self.callback { cb(-1, pc, &mut out, reloc); }
        if !safe_append_string(&mut out, out_size, &demangle_inplace(&sym.name)) { return None; }
        Some(out)
    }
    pub fn symbolize_and_demangle(&self, pc: u64) -> Option<String> { self.symbolize(pc, 1024) }
}
pub struct LineReader<'a> { data: &'a [u8], pos: usize }
impl<'a> LineReader<'a> {
    pub fn new(data: &'a [u8]) -> Self { Self { data, pos: 0 } }
    pub fn next_line(&mut self) -> Option<&'a str> {
        if self.pos >= self.data.len() { return None; }
        let start = self.pos;
        while self.pos < self.data.len() && self.data[self.pos] != b'\n' { self.pos += 1; }
        let line = std::str::from_utf8(&self.data[start..self.pos]).ok()?;
        self.pos += 1; Some(line)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn elf_and_symbol() {
        assert_eq!(file_get_elf_type(b"\x7fELF\x02"), ElfType::Elf64);
        assert_eq!(file_get_elf_type(b"nope"), ElfType::NotElf);
        let syms = vec![ElfSymbol { name: "_Z3foov".into(), value: 0x1000, size: 0x40 }];
        assert_eq!(get_symbol_from_object_file(&syms, 0x1010).unwrap().name, "_Z3foov");
        assert!(get_symbol_from_object_file(&syms, 0x2000).is_none());
        assert_eq!(demangle_inplace("_Z3foov"), "foo");
        assert_eq!(itoa_r(255, 16), "ff");
        let m = parse_maps_line("00400000-0040c000 r-xp 00000000 08:02 1 /bin/x").unwrap();
        assert_eq!(m.path, "/bin/x");
    }
}
