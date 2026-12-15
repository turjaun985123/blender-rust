//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/lexit/identifier.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! Atoms keep the original layout invariant: each identifier occupies
//! 1 + ceil(len/8) slots, so atoms step by at least 2 (the keyword table
//! divides by 2). Storage is safe `Vec`-based instead of trailing arrays.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/lexit/identifier.hh";
pub const ORIGINAL_LINES: u32 = 219;
pub const STATUS: &str = "written";

pub const PADDED_STRING_MASKS: [u64; 8] = [
    0xFFFF_FFFF_FFFF_FFFF, 0x0000_0000_0000_00FF, 0x0000_0000_0000_FFFF,
    0x0000_0000_00FF_FFFF, 0x0000_0000_FFFF_FFFF, 0x0000_00FF_FFFF_FFFF,
    0x0000_FFFF_FFFF_FFFF, 0x00FF_FFFF_FFFF_FFFF,
];

/// Small string copied onto aligned words to avoid memcmp. `N` words;
/// valid for lengths in ((N-1)*8, N*8]. The original requires readable
/// padding past the end; this mirror zero-pads safely.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaddedString<const N: usize> {
    pub data: [u64; N],
    pub size: u32,
}
impl<const N: usize> PaddedString<N> {
    pub fn new(s: &str) -> Self {
        assert!(s.len() > 8 * (N - 1) && s.len() <= 8 * N);
        let mut data = [0u64; N];
        for (i, chunk) in s.as_bytes().chunks(8).enumerate() {
            let mut buf = [0u8; 8];
            buf[..chunk.len()].copy_from_slice(chunk);
            data[i] = u64::from_le_bytes(buf);
        }
        data[N - 1] &= PADDED_STRING_MASKS[s.len() & 7];
        Self { data, size: s.len() as u32 }
    }
    pub fn as_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.size as usize);
        for word in self.data { out.extend_from_slice(&word.to_le_bytes()); }
        out.truncate(self.size as usize);
        out
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keyword {
    pub str: String,
    pub ty: u8,
    pub atom: u16,
}
impl Keyword {
    pub fn new(str: impl Into<String>, ty: u8, atom: u16) -> Self {
        Self { str: str.into(), ty, atom }
    }
}

#[derive(Clone, Debug)]
struct Identifier {
    next: u16,
    size: u16,
    hash: u32,
    text: String,
}

pub struct IdentifierMap {
    /// Slot-indexed storage; `None` slots are string payload space.
    slots: Vec<Option<Identifier>>,
    pub hash_table: Box<[u16; Self::HASH_TABLE_SIZE]>,
}
impl IdentifierMap {
    pub const HASH_TABLE_SIZE: usize = 16384;
    pub const HASH_TABLE_INDEX_MASK: u32 = (Self::HASH_TABLE_SIZE as u32) - 1;
    pub const INVALID_INDEX: u16 = 0xFFFF;

    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            hash_table: Box::new([Self::INVALID_INDEX; Self::HASH_TABLE_SIZE]),
        }
    }
    pub fn reserve(&mut self, token_count: usize) { self.slots.reserve(token_count); }
    /// Maximum atom value currently allocated (slot count).
    pub fn max_atom_value(&self) -> u16 { self.slots.len() as u16 }

    /// djb2-style hash over length, first, middle and last bytes,
    /// truncated to 16 bits, exactly as the original.
    pub fn str_hash(s: &str) -> u32 {
        let b = s.as_bytes();
        let mut hash: u32 = 5381;
        hash = ((hash << 5).wrapping_add(hash)).wrapping_add(s.len() as u32);
        hash = ((hash << 5).wrapping_add(hash)).wrapping_add(b[0] as u32);
        hash = ((hash << 5).wrapping_add(hash)).wrapping_add(b[s.len() / 2] as u32);
        hash = ((hash << 5).wrapping_add(hash)).wrapping_add(b[s.len() - 1] as u32);
        (hash as u16) as u32
    }

    pub fn lookup_or_add(&mut self, s: &str) -> u16 {
        let hash = Self::str_hash(s);
        let mut index = self.hash_table[(hash & Self::HASH_TABLE_INDEX_MASK) as usize];
        let mut last: Option<u16> = None;
        while index != Self::INVALID_INDEX {
            let id = self.slots[index as usize].as_ref().expect("identifier slot");
            if id.hash == hash && id.text == s {
                return index;
            }
            last = Some(index);
            index = id.next;
        }
        self.add_after(hash, s, last)
    }

    pub fn lookup_or_add_padded<const N: usize>(&mut self, s: &PaddedString<N>) -> u16 {
        let bytes = s.as_bytes();
        // Identifiers are ASCII words.
        let text = String::from_utf8_lossy(&bytes).into_owned();
        self.lookup_or_add(&text)
    }

    fn add_after(&mut self, hash: u32, s: &str, prev: Option<u16>) -> u16 {
        let new_index = self.slots.len() as u16;
        match prev {
            Some(p) => {
                if let Some(id) = self.slots[p as usize].as_mut() { id.next = new_index; }
            }
            None => {
                self.hash_table[(hash & Self::HASH_TABLE_INDEX_MASK) as usize] = new_index;
            }
        }
        // 1 header slot + ceil(len / 8) payload slots (8-byte Identifier).
        let payload = (s.len() + 7) / 8;
        self.slots.push(Some(Identifier {
            next: Self::INVALID_INDEX,
            size: s.len() as u16,
            hash,
            text: s.to_string(),
        }));
        for _ in 0..payload { self.slots.push(None); }
        new_index
    }

    pub fn make_keyword(&mut self, s: &str, ty: u8) -> Keyword {
        let atom = self.lookup_or_add(s);
        Keyword::new(s, ty, atom)
    }

    pub fn text_of(&self, atom: u16) -> Option<&str> {
        self.slots.get(atom as usize)?.as_ref().map(|id| id.text.as_str())
    }
}
impl Default for IdentifierMap {
    fn default() -> Self { Self::new() }
}

/// Atom -> keyword type conversion. Indexed by atom/2 (atoms step by at
/// least 2); atoms >= 128 fall back to slot 0, which yields `Word`.
pub struct KeywordTable {
    pub map: [u8; 64],
}
impl KeywordTable {
    pub const WORD: u8 = b'A';
    pub fn new(keywords: &[Keyword]) -> Self {
        let mut map = [Self::WORD; 64];
        for kw in keywords {
            assert!(kw.atom < 128);
            assert!(kw.atom != 0);
            map[(kw.atom / 2) as usize] = kw.ty;
        }
        Self { map }
    }
    pub fn get(&self, atom: u16) -> u8 {
        let idx = if atom < 128 { (atom / 2) as usize } else { 0 };
        self.map[idx]
    }
}
impl std::ops::Index<u16> for KeywordTable {
    type Output = u8;
    fn index(&self, atom: u16) -> &u8 {
        let idx = if atom < 128 { (atom / 2) as usize } else { 0 };
        &self.map[idx]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atoms_step_and_lookup() {
        let mut map = IdentifierMap::new();
        let a = map.lookup_or_add("float");
        let b = map.lookup_or_add("int");
        assert_eq!(map.lookup_or_add("float"), a);
        assert!(b >= a + 2);
        assert_eq!(map.text_of(a), Some("float"));
        let kw = map.make_keyword("struct", b's');
        let table = KeywordTable::new(&[kw.clone()]);
        assert_eq!(table.get(kw.atom), b's');
        assert_eq!(table.get(500), KeywordTable::WORD);
        let padded = PaddedString::<1>::new("float");
        assert_eq!(padded.as_bytes(), b"float");
    }
}
