// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/lexit/lexit.cc`.
// Self-contained; not module-wired. Written, not run (write-only program).
// Scalar implementation of the same algorithms; the original's SIMD
// stream-compaction and short-token atomize fast paths are mirrored by
// their scalar equivalents (shuffle indices are generated, not tabled).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/lexit/lexit.cc";
pub const ORIGINAL_LINES: u32 = 1072;
pub const STATUS: &str = "written-partial: SIMD stream compaction and padded-string atomize fast paths (scalar equivalents)";

use std::collections::HashMap;

pub fn builtin_ctzll(a: u64) -> u32 { a.trailing_zeros() }
pub fn divide_ceil(a: u32, b: u32) -> u32 { (a + b - 1) / b }
pub fn count_bits(i: u32) -> u32 { i.count_ones() }

/// Realloc aligned array keeping `elem_count` elements.
pub fn realloc_aligned_array<T: Clone + Default>(
    ptr: &mut Vec<T>, elem_count: usize, new_size: usize,
) {
    assert!(new_size >= elem_count);
    let mut new_ptr = vec![T::default(); new_size];
    if !ptr.is_empty() {
        new_ptr[..elem_count].clone_from_slice(&ptr[..elem_count]);
    }
    *ptr = new_ptr;
}

/// Shuffle indices for stream compaction: for an 8-bit emit mask, the
/// source index of each kept element, zero-padded (the original's
/// 256x8 table, generated here).
pub fn shuffle_table_8(mask: u8) -> [u8; 8] {
    let mut out = [0u8; 8];
    let mut n = 0;
    for i in 0..8 {
        if mask & (1 << i) != 0 {
            out[n] = i;
            n += 1;
        }
    }
    out
}
pub fn mask_popcount(mask: u8) -> u8 { mask.count_ones() as u8 }

pub struct ShuffleIndicesResult<const N: usize> {
    pub indices: [u8; N],
    pub popcount: usize,
}
/// 16-wide shuffle indices from a 16-bit emit mask.
pub fn shuffle_indices_from_emit_mask16(emit_mask: u16) -> ShuffleIndicesResult<16> {
    let lo = (emit_mask & 0xFF) as u8;
    let hi = (emit_mask >> 8) as u8;
    let pop_lo = mask_popcount(lo) as usize;
    let mut indices = [0u8; 16];
    indices[..8].copy_from_slice(&shuffle_table_8(lo));
    let hi_indices = shuffle_table_8(hi);
    for (i, v) in hi_indices.iter().enumerate() {
        if pop_lo + i < 16 { indices[pop_lo + i] = v | 0x08; }
    }
    ShuffleIndicesResult {
        indices,
        popcount: pop_lo + mask_popcount(hi) as usize,
    }
}
/// 64-wide shuffle indices from a 64-bit emit mask.
pub fn shuffle_indices_from_emit_mask64(emit_mask: u64) -> ShuffleIndicesResult<64> {
    let mut indices = [0u8; 64];
    let mut popcount = 0usize;
    for part in 0..8 {
        let mask = (emit_mask >> (part * 8)) as u8;
        let table = shuffle_table_8(mask);
        for (i, v) in table.iter().enumerate() {
            if popcount + i < 64 {
                indices[popcount + i] = v | ((part as u8) << 3);
            }
        }
        popcount += mask_popcount(mask) as usize;
    }
    ShuffleIndicesResult { indices, popcount }
}

pub mod class {
    pub const NONE: u8 = 0;
    pub const SEPARATOR: u8 = 1 << 1;
    pub const MULTI_TOK: u8 = 1 << 2;
    pub const WHITE_SPACE: u8 = 1 << 3;
    pub const ALPHA: u8 = b'A';
    pub const NUMERIC: u8 = b'1';
    pub const CAN_MERGE: u8 = ALPHA | NUMERIC | MULTI_TOK | WHITE_SPACE;
    pub const CLASS_TO_TYPE_THRESHOLD: u8 = NUMERIC - 1;
}
pub const END_OF_FILE: u8 = 0;
pub const WORD: u8 = b'A';
pub const COMMENT: u8 = b'Z';

pub fn select(char_value: u8, char_class: u8, cond: bool) -> u8 {
    if cond { char_class } else { char_value }
}

/// Identifier interning stand-in (see identifier.hh mirror for the
/// slot-layout version); atoms step by at least 2 here as well.
pub struct IdentifierMap {
    map: HashMap<String, u16>,
    next_atom: u16,
}
impl Default for IdentifierMap {
    fn default() -> Self {
        // Atom 0 is reserved as invalid: upstream's lex pass interns " "
        // first (preprocessor.cc `hash(" ")`) before creating keywords,
        // whose KeywordTable asserts atom != 0. " " occupies 2 slots
        // (header + 1 data slot), so the next atom is 2.
        let mut map = HashMap::new();
        map.insert(" ".to_string(), 0);
        Self { map, next_atom: 2 }
    }
}
impl IdentifierMap {
    pub fn new() -> Self { Self::default() }
    pub fn lookup_or_add(&mut self, s: &str) -> u16 {
        if let Some(atom) = self.map.get(s) { return *atom; }
        let atom = self.next_atom;
        self.next_atom += 2 + ((s.len() as u16) / 8);
        self.map.insert(s.to_string(), atom);
        atom
    }
}
/// Keyword lookup by atom (atom/2 indexing, >=128 falls back to Word).
pub struct KeywordTable { pub map: [u8; 64] }
impl KeywordTable {
    pub fn new(keywords: &[(u16, u8)]) -> Self {
        let mut map = [WORD; 64];
        for (atom, ty) in keywords {
            assert!(*atom < 128 && *atom != 0);
            map[(atom / 2) as usize] = *ty;
        }
        Self { map }
    }
    pub fn get(&self, atom: u16) -> u8 {
        self.map[if atom < 128 { (atom / 2) as usize } else { 0 }]
    }
}

#[derive(Clone, Debug, Default)]
pub struct TokenBuffer {
    pub str_: String,
    pub types: Vec<u8>,
    pub offsets: Vec<u32>,
    pub offsets_end: Vec<u32>,
    pub lengths: Vec<u8>,
    pub atoms: Vec<u16>,
    pub size_: u32,
    pub allocated_size: u32,
}
impl TokenBuffer {
    pub fn clear(&mut self) { self.size_ = 0; }
    pub fn reserve(&mut self, count: u32) {
        if self.allocated_size >= count + 1 { return; }
        self.allocated_size = count + 1;
        let keep = (self.size_ + 1) as usize;
        let n = self.allocated_size as usize;
        let keep_types = keep.min(self.types.len());
        realloc_aligned_array(&mut self.types, keep_types, n);
        let keep_offsets = keep.min(self.offsets.len());
        realloc_aligned_array(&mut self.offsets, keep_offsets, n);
        let keep_offsets_end = keep.min(self.offsets_end.len());
        realloc_aligned_array(&mut self.offsets_end, keep_offsets_end, n);
        let keep_atoms = keep.min(self.atoms.len());
        realloc_aligned_array(&mut self.atoms, keep_atoms, n);
        let keep_lengths = keep.min(self.lengths.len());
        realloc_aligned_array(&mut self.lengths, keep_lengths, n);
    }
    pub fn process(&mut self, s: &str, table: &[u8; 128]) {
        self.str_ = s.to_string();
        self.clear();
        self.tokenize(table);
        self.compute_lengths();
    }

    /// Scalar tokenize (the original runs this for head/tail and SIMD
    /// stream compaction for 64-byte strides in between).
    pub fn tokenize(&mut self, table: &[u8; 128]) {
        self.reserve(self.str_.len() as u32);
        if self.str_.is_empty() {
            self.size_ = 0;
            self.types[0] = END_OF_FILE;
            return;
        }
        let bytes = self.str_.as_bytes().to_vec();
        let class_of = |b: u8| if b < 128 { table[b as usize] } else { class::NONE };
        let mut prev_class = class_of(bytes[0]);
        let mut prev_ws = prev_class == class::WHITE_SPACE;
        self.types[0] = select(bytes[0], prev_class,
                               prev_class > class::CLASS_TO_TYPE_THRESHOLD);
        self.offsets[0] = 0;
        self.offsets_end[0] = 0;
        let mut cursor = 1usize;
        let mut cursor_end = if prev_ws { 1 } else { 0 };
        self.tokenize_scalar(&bytes, 1, &mut cursor, &mut cursor_end,
                             &mut prev_class, &mut prev_ws, bytes.len(), table);
        self.offsets[cursor] = bytes.len() as u32;
        self.offsets_end[cursor_end] = bytes.len() as u32;
        self.types[cursor] = END_OF_FILE;
        self.size_ = cursor as u32;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tokenize_scalar(
        &mut self, bytes: &[u8], start: usize,
        cursor_begin: &mut usize, cursor_end: &mut usize,
        prev_char_class: &mut u8, prev_whitespace: &mut bool,
        end: usize, table: &[u8; 128],
    ) {
        for offset in start..end {
            let c = bytes[offset];
            let curr_class = if c < 128 { table[c as usize] } else { class::NONE };
            self.types[*cursor_begin] =
                select(c, curr_class, curr_class > class::CLASS_TO_TYPE_THRESHOLD);
            self.offsets[*cursor_begin] = offset as u32;
            self.offsets_end[*cursor_end] = offset as u32;
            // Split if no class in common.
            let emit = (curr_class & *prev_char_class & class::CAN_MERGE) == 0;
            *prev_char_class = curr_class;
            let curr_ws = curr_class == class::WHITE_SPACE;
            let emit_ws = emit && curr_ws;
            let emit_start = emit && !curr_ws;
            let follow_non_ws = emit_start && !*prev_whitespace;
            let emit_end = emit_ws || follow_non_ws;
            *prev_whitespace = curr_ws;
            if emit_start { *cursor_begin += 1; }
            if emit_end { *cursor_end += 1; }
        }
    }

    pub fn compute_lengths(&mut self) {
        for i in 0..self.size_ as usize {
            let len = self.offsets_end[i] - self.offsets[i];
            self.lengths[i] = select(len as u8, 127, len > 127);
        }
    }

    /// Assign keyword types and atoms to word tokens. The original first
    /// builds per-64-token masks split by length class (<=8/16/24/32,
    /// larger) and atomizes short tokens via padded strings; the result
    /// is identical to this scalar pass.
    pub fn atomize_words(&mut self, identifiers: &mut IdentifierMap,
                         keywords: &KeywordTable) {
        #[derive(Default, Clone, Copy)]
        struct Masks { mask8: u64, mask16: u64, mask24: u64, mask32: u64 }
        let stride = 64usize;
        let chunks = divide_ceil(self.size_, stride as u32) as usize;
        let mut masks_small = vec![Masks::default(); chunks];
        let mut masks_large = vec![0u64; chunks];
        for chunk in 0..chunks {
            let (mut is_word, mut less8, mut less16, mut less24, mut less32) =
                (0u64, 0u64, 0u64, 0u64, 0u64);
            for i in 0..stride {
                let tok = chunk * stride + i;
                if tok >= self.size_ as usize { break; }
                let bit = 1u64 << i;
                let size = self.lengths[tok];
                if self.types[tok] == WORD { is_word |= bit; }
                if size < 9 { less8 |= bit; }
                if size < 17 { less16 |= bit; }
                if size < 25 { less24 |= bit; }
                if size < 33 { less32 |= bit; }
            }
            masks_small[chunk] = Masks {
                mask8: is_word & less8,
                mask16: is_word & less16 & !less8,
                mask24: is_word & less24 & !less16,
                mask32: is_word & less32 & !less24,
            };
            masks_large[chunk] = is_word & !less32;
        }
        for chunk in 0..chunks {
            let base = (chunk * stride) as u32;
            let m = masks_small[chunk];
            self.atomize_tokens_in_mask(m.mask8, base, identifiers, keywords);
            self.atomize_tokens_in_mask(m.mask16, base, identifiers, keywords);
            self.atomize_tokens_in_mask(m.mask24, base, identifiers, keywords);
            self.atomize_tokens_in_mask(m.mask32, base, identifiers, keywords);
            self.atomize_tokens_in_mask(masks_large[chunk], base, identifiers, keywords);
        }
    }

    pub fn atomize_tokens_in_mask(&mut self, mut mask: u64, tok_id_base: u32,
                                  id_map: &mut IdentifierMap,
                                  kw_table: &KeywordTable) {
        while mask != 0 {
            let index = builtin_ctzll(mask);
            let tok_id = (tok_id_base + index) as usize;
            let start = self.offsets[tok_id] as usize;
            let end = self.offsets_end[tok_id] as usize;
            let text = self.str_[start..end].to_string();
            let atom = id_map.lookup_or_add(&text);
            self.atoms[tok_id] = atom;
            self.types[tok_id] = kw_table.get(atom);
            mask &= mask - 1; // Pop lowest set bit.
        }
    }

    pub fn str_of(&self, i: usize) -> &str {
        &self.str_[self.offsets[i] as usize..self.offsets_end[i] as usize]
    }

    pub fn merge_complex_literals(&mut self, do_bsl_literals: bool) {
        let in_types = self.types.clone();
        let in_offsets = self.offsets.clone();
        let in_ends = self.offsets_end.clone();
        let s = self.str_.clone();
        let mut out = 0usize;
        let mut i = 0usize;
        while i < self.size_ as usize {
            let ty = in_types[i];
            self.types[out] = ty;
            self.offsets[out] = in_offsets[i];
            self.offsets_end[out] = in_ends[i];
            match ty {
                b'"' => lex_string(&in_types, &mut i),
                b'1' => lex_float(&s, &in_types, &in_offsets, &in_ends, &mut i),
                b'/' => {
                    let mut out_ty = self.types[out];
                    lex_comment(&s, &in_types, &in_offsets, &mut i, &mut out_ty);
                    self.types[out] = out_ty;
                }
                b'>' | b'<' if do_bsl_literals => {
                    let prev = if out == 0 { END_OF_FILE } else { self.types[out - 1] };
                    lex_angle(&s, &in_types, &in_offsets, &in_ends, &mut i, ty, prev);
                }
                b'*' if do_bsl_literals => {
                    let mut out_ty = self.types[out];
                    lex_mul_assign(&in_types, &mut i, &mut out_ty);
                    self.types[out] = out_ty;
                }
                _ => {}
            }
            self.offsets_end[out] = in_ends[i];
            out += 1;
            i += 1;
        }
        self.size_ = out as u32;
        self.types[out] = END_OF_FILE;
        self.offsets[out] = s.len() as u32;
        self.compute_lengths();
    }
}

pub fn lex_string(types: &[u8], cursor: &mut usize) {
    loop {
        *cursor += 1;
        if *cursor >= types.len() { return; }
        if types[*cursor] == b'\\' {
            *cursor += 1; // Escaped character: skip next.
            continue;
        }
        if types[*cursor] == b'"' || types[*cursor] == END_OF_FILE {
            return;
        }
    }
}

pub fn lex_float(s: &str, types: &[u8], offsets: &[u32],
                 offsets_end: &[u32], cursor: &mut usize) {
    if offsets_end[*cursor] != offsets[*cursor + 1] {
        return; // Followed by whitespace itself.
    }
    loop {
        *cursor += 1;
        let ty = types[*cursor];
        if (ty == b'+' || ty == b'-')
            && s.as_bytes()[(offsets[*cursor] - 1) as usize] != b'e' {
            break;
        }
        if !(ty == WORD || ty == b'1' || ty == b'.' || ty == b'+' || ty == b'-') {
            break;
        }
        if offsets_end[*cursor] != offsets[*cursor + 1] {
            return; // Merge this token, then stop.
        }
    }
    *cursor -= 1; // Re-evaluate the token we broke on.
}

pub fn lex_comment(s: &str, types: &[u8], offsets: &[u32],
                   cursor: &mut usize, out_type: &mut u8) {
    let start = offsets[*cursor] as usize;
    let c = s.as_bytes().get(start + 1).copied().unwrap_or(0);
    let end_pos = if c == b'/' {
        s[start + 2..].find('\n').map(|p| start + 2 + p)
    } else if c == b'*' {
        s[start + 2..].find("*/").map(|p| start + 2 + p + 1)
    } else {
        return; // Not a comment.
    };
    *out_type = COMMENT;
    let end = end_pos.unwrap_or(usize::MAX);
    while types[*cursor] != END_OF_FILE && (offsets[*cursor] as usize) <= end {
        *cursor += 1;
    }
    *cursor -= 1;
}

pub fn is_whitespace(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C)
}

/// BSL angle handling: template brackets stay split; comparison/shift
/// operators merge back (`<<`, `<=`, `<<=`, `>>`, `>=`, `>>=`).
pub fn lex_angle(s: &str, types: &[u8], offsets: &[u32],
                 offsets_end: &[u32], cursor: &mut usize,
                 out_type: u8, prev: u8) {
    if prev == END_OF_FILE && *cursor == 0 { return; }
    let start = offsets[*cursor] as usize;
    let preceded_by_space = start > 0 && is_whitespace(s.as_bytes()[start - 1]);
    if out_type == b'<' {
        if !preceded_by_space && prev != b'<' {
            return; // Template open.
        }
    } else if !preceded_by_space && prev != b'-' {
        if prev != b'>' {
            return; // Template close.
        }
        // Backtrack over '>' run: template close unless whitespace found.
        let mut curr = start;
        let mut template_close = true;
        while curr > 0 {
            curr -= 1;
            if s.as_bytes()[curr] != b'>' {
                if !is_whitespace(s.as_bytes()[curr]) {
                    return;
                }
                template_close = false;
                break;
            }
        }
        if template_close && curr == 0 { return; }
    }
    for _ in 0..2 {
        if offsets_end[*cursor] == offsets[*cursor + 1]
            && (types[*cursor + 1] == out_type || types[*cursor + 1] == b'=') {
            *cursor += 1;
        } else {
            break;
        }
    }
}

pub fn lex_mul_assign(types: &[u8], cursor: &mut usize, out_type: &mut u8) {
    if types[*cursor + 1] == b'=' {
        *out_type = b'3'; // AssignMul
        *cursor += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn table() -> [u8; 128] {
        use class::*;
        let mut t = [NONE; 128];
        t[b'\t' as usize] = WHITE_SPACE;
        t[b'\n' as usize] = SEPARATOR;
        t[b'\r' as usize] = SEPARATOR;
        t[b' ' as usize] = WHITE_SPACE;
        for c in b"!%&*+-./<=>^|" { t[*c as usize] = MULTI_TOK; }
        for c in b"\"#$'(),:;?@[\\]`{}~" { t[*c as usize] = SEPARATOR; }
        for c in b'0'..=b'9' { t[c as usize] = NUMERIC; }
        for c in b'A'..=b'Z' { t[c as usize] = ALPHA; }
        for c in b'a'..=b'z' { t[c as usize] = ALPHA; }
        t[b'_' as usize] = ALPHA;
        t
    }
    #[test]
    fn tokenize_and_merge() {
        let mut buf = TokenBuffer::default();
        buf.process("int a = 1.5e-2f; /* x */ \"s\\\"t\"", &table());
        buf.merge_complex_literals(false);
        let texts: Vec<&str> = (0..buf.size_ as usize).map(|i| buf.str_of(i)).collect();
        assert_eq!(texts[0], "int");
        assert!(texts.contains(&"1.5e-2f"));
        assert!(texts.iter().any(|t| t.starts_with("/*")));
        assert!(texts.iter().any(|t| t.starts_with('"')));
        assert_eq!(shuffle_table_8(0b1010), [1, 3, 0, 0, 0, 0, 0, 0]);
        assert_eq!(shuffle_indices_from_emit_mask64(0b101).popcount, 2);
        let mut ids = IdentifierMap::new();
        let kw_atom = ids.lookup_or_add("int");
        let table_kw = KeywordTable::new(&[(kw_atom, b'i')]);
        buf.atomize_words(&mut ids, &table_kw);
        assert_eq!(buf.types[0], b'i');
    }
}
