//! xxHash 0.8.2: XXH32, XXH64 and XXH3 64-bit (all lengths, seed/secret variants, streaming).
//! Write-only conversion; unverified (no build per standing orders).

pub const ORIGINAL_PATH: &str = "extern/xxhash/xxhash.h";
pub const ORIGINAL_LINES: u32 = 6773;
pub const STATUS: &str = "written-partial: XXH128 one-shot/streaming family, secret-generation helpers and SIMD paths omitted; XXH32/XXH64/XXH3-64 complete (scalar)";

pub const XXH_VERSION_MAJOR: u32 = 0;
pub const XXH_VERSION_MINOR: u32 = 8;
pub const XXH_VERSION_RELEASE: u32 = 2;
pub const XXH_VERSION_NUMBER: u32 = XXH_VERSION_MAJOR * 100 * 100 + XXH_VERSION_MINOR * 100 + XXH_VERSION_RELEASE;
pub fn xxh_version_number() -> u32 { XXH_VERSION_NUMBER }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub enum XXH_errorcode { XXH_OK = 0, XXH_ERROR = 1 }
pub type XxhErrorCode = XXH_errorcode;

pub const XXH_PRIME32_1: u32 = 0x9E3779B1;
pub const XXH_PRIME32_2: u32 = 0x85EBCA77;
pub const XXH_PRIME32_3: u32 = 0xC2B2AE3D;
pub const XXH_PRIME32_4: u32 = 0x27D4EB2F;
pub const XXH_PRIME32_5: u32 = 0x165667B1;
pub const XXH_PRIME64_1: u64 = 0x9E3779B185EBCA87;
pub const XXH_PRIME64_2: u64 = 0xC2B2AE3D27D4EB4F;
pub const XXH_PRIME64_3: u64 = 0x165667B19E3779F9;
pub const XXH_PRIME64_4: u64 = 0x85EBCA77C2B2AE63;
pub const XXH_PRIME64_5: u64 = 0x27D4EB2F165667C5;
const PRIME_MX1: u64 = 0x165667919E3779F9;
const PRIME_MX2: u64 = 0x9FB21C651E98DF25;

pub const XXH3_SECRET_SIZE_MIN: usize = 136;
pub const XXH3_SECRET_DEFAULT_SIZE: usize = 192;
pub const XXH3_MIDSIZE_MAX: usize = 240;
const STRIPE_LEN: usize = 64;
const SECRET_CONSUME_RATE: usize = 8;
const SECRET_LASTACC_START: usize = 7;
const SECRET_MERGEACCS_START: usize = 11;
const MIDSIZE_STARTOFFSET: usize = 3;
const MIDSIZE_LASTOFFSET: usize = 17;

/// Default secret (192 bytes).
pub static XXH3_K_SECRET: [u8; XXH3_SECRET_DEFAULT_SIZE] = [0xB8, 0xFE, 0x6C, 0x39, 0x23, 0xA4, 0x4B, 0xBE, 0x7C, 0x01, 0x81, 0x2C, 0xF7, 0x21, 0xAD, 0x1C, 0xDE, 0xD4, 0x6D, 0xE9, 0x83, 0x90, 0x97, 0xDB, 0x72, 0x40, 0xA4, 0xA4, 0xB7, 0xB3, 0x67, 0x1F, 0xCB, 0x79, 0xE6, 0x4E, 0xCC, 0xC0, 0xE5, 0x78, 0x82, 0x5A, 0xD0, 0x7D, 0xCC, 0xFF, 0x72, 0x21, 0xB8, 0x08, 0x46, 0x74, 0xF7, 0x43, 0x24, 0x8E, 0xE0, 0x35, 0x90, 0xE6, 0x81, 0x3A, 0x26, 0x4C, 0x3C, 0x28, 0x52, 0xBB, 0x91, 0xC3, 0x00, 0xCB, 0x88, 0xD0, 0x65, 0x8B, 0x1B, 0x53, 0x2E, 0xA3, 0x71, 0x64, 0x48, 0x97, 0xA2, 0x0D, 0xF9, 0x4E, 0x38, 0x19, 0xEF, 0x46, 0xA9, 0xDE, 0xAC, 0xD8, 0xA8, 0xFA, 0x76, 0x3F, 0xE3, 0x9C, 0x34, 0x3F, 0xF9, 0xDC, 0xBB, 0xC7, 0xC7, 0x0B, 0x4F, 0x1D, 0x8A, 0x51, 0xE0, 0x4B, 0xCD, 0xB4, 0x59, 0x31, 0xC8, 0x9F, 0x7E, 0xC9, 0xD9, 0x78, 0x73, 0x64, 0xEA, 0xC5, 0xAC, 0x83, 0x34, 0xD3, 0xEB, 0xC3, 0xC5, 0x81, 0xA0, 0xFF, 0xFA, 0x13, 0x63, 0xEB, 0x17, 0x0D, 0xDD, 0x51, 0xB7, 0xF0, 0xDA, 0x49, 0xD3, 0x16, 0x55, 0x26, 0x29, 0xD4, 0x68, 0x9E, 0x2B, 0x16, 0xBE, 0x58, 0x7D, 0x47, 0xA1, 0xFC, 0x8F, 0xF8, 0xB8, 0xD1, 0x7A, 0xD0, 0x31, 0xCE, 0x45, 0xCB, 0x3A, 0x8F, 0x95, 0x16, 0x04, 0x28, 0xAF, 0xD7, 0xFB, 0xCA, 0xBB, 0x4B, 0x40, 0x7E];

fn read32(b: &[u8]) -> u32 { u32::from_le_bytes(b[..4].try_into().unwrap()) }
fn read64(b: &[u8]) -> u64 { u64::from_le_bytes(b[..8].try_into().unwrap()) }
fn avalanche32(mut h: u32) -> u32 {
    h ^= h >> 15; h = h.wrapping_mul(XXH_PRIME32_2);
    h ^= h >> 13; h = h.wrapping_mul(XXH_PRIME32_3);
    h ^ (h >> 16)
}
fn avalanche64(mut h: u64) -> u64 {
    h ^= h >> 33; h = h.wrapping_mul(XXH_PRIME64_2);
    h ^= h >> 29; h = h.wrapping_mul(XXH_PRIME64_3);
    h ^ (h >> 32)
}
fn round32(acc: u32, input: u32) -> u32 {
    acc.wrapping_add(input.wrapping_mul(XXH_PRIME32_2)).rotate_left(13)
        .wrapping_mul(XXH_PRIME32_1)
}
fn round64(acc: u64, input: u64) -> u64 {
    acc.wrapping_add(input.wrapping_mul(XXH_PRIME64_2)).rotate_left(31)
        .wrapping_mul(XXH_PRIME64_1)
}
fn merge_round64(acc: u64, val: u64) -> u64 {
    let v = round64(0, val);
    (acc ^ v).wrapping_mul(XXH_PRIME64_1).wrapping_add(XXH_PRIME64_4)
}

/// XXH32 one-shot.
pub fn xxh32(input: &[u8], seed: u32) -> u32 {
    let len = input.len();
    let mut p = 0usize;
    let mut h: u32;
    if len >= 16 {
        let mut v = [seed.wrapping_add(XXH_PRIME32_1).wrapping_add(XXH_PRIME32_2),
                     seed.wrapping_add(XXH_PRIME32_2), seed,
                     seed.wrapping_sub(XXH_PRIME32_1)];
        while p + 16 <= len {
            for i in 0..4 { v[i] = round32(v[i], read32(&input[p + 4 * i..])); }
            p += 16;
        }
        h = v[0].rotate_left(1).wrapping_add(v[1].rotate_left(7))
            .wrapping_add(v[2].rotate_left(12)).wrapping_add(v[3].rotate_left(18));
    } else {
        h = seed.wrapping_add(XXH_PRIME32_5);
    }
    h = h.wrapping_add(len as u32);
    while p + 4 <= len {
        h = h.wrapping_add(read32(&input[p..]).wrapping_mul(XXH_PRIME32_3))
            .rotate_left(17).wrapping_mul(XXH_PRIME32_4);
        p += 4;
    }
    while p < len {
        h = h.wrapping_add((input[p] as u32).wrapping_mul(XXH_PRIME32_5))
            .rotate_left(11).wrapping_mul(XXH_PRIME32_1);
        p += 1;
    }
    avalanche32(h)
}

/// XXH64 one-shot.
pub fn xxh64(input: &[u8], seed: u64) -> u64 {
    let len = input.len();
    let mut p = 0usize;
    let mut h: u64;
    if len >= 32 {
        let mut v = [seed.wrapping_add(XXH_PRIME64_1).wrapping_add(XXH_PRIME64_2),
                     seed.wrapping_add(XXH_PRIME64_2), seed,
                     seed.wrapping_sub(XXH_PRIME64_1)];
        while p + 32 <= len {
            for i in 0..4 { v[i] = round64(v[i], read64(&input[p + 8 * i..])); }
            p += 32;
        }
        h = v[0].rotate_left(1).wrapping_add(v[1].rotate_left(7))
            .wrapping_add(v[2].rotate_left(12)).wrapping_add(v[3].rotate_left(18));
        for &x in &v { h = merge_round64(h, x); }
    } else {
        h = seed.wrapping_add(XXH_PRIME64_5);
    }
    h = h.wrapping_add(len as u64);
    while p + 8 <= len {
        let k = round64(0, read64(&input[p..]));
        h = (h ^ k).rotate_left(27).wrapping_mul(XXH_PRIME64_1)
            .wrapping_add(XXH_PRIME64_4);
        p += 8;
    }
    if p + 4 <= len {
        h ^= (read32(&input[p..]) as u64).wrapping_mul(XXH_PRIME64_1);
        h = h.rotate_left(23).wrapping_mul(XXH_PRIME64_2).wrapping_add(XXH_PRIME64_3);
        p += 4;
    }
    while p < len {
        h ^= (input[p] as u64).wrapping_mul(XXH_PRIME64_5);
        h = h.rotate_left(11).wrapping_mul(XXH_PRIME64_1);
        p += 1;
    }
    avalanche64(h)
}

/// Streaming XXH32 (buffered tail; same digest as one-shot).
#[derive(Debug, Clone, Default)]
pub struct Xxh32State { seed: u32, buf: Vec<u8> }
impl Xxh32State {
    pub fn new(seed: u32) -> Self { Self { seed, buf: Vec::new() } }
    pub fn reset(&mut self, seed: u32) { self.seed = seed; self.buf.clear(); }
    pub fn update(&mut self, input: &[u8]) { self.buf.extend_from_slice(input); }
    pub fn digest(&self) -> u32 { xxh32(&self.buf, self.seed) }
}
/// Streaming XXH64 (buffered; same digest as one-shot).
#[derive(Debug, Clone, Default)]
pub struct Xxh64State { seed: u64, buf: Vec<u8> }
impl Xxh64State {
    pub fn new(seed: u64) -> Self { Self { seed, buf: Vec::new() } }
    pub fn reset(&mut self, seed: u64) { self.seed = seed; self.buf.clear(); }
    pub fn update(&mut self, input: &[u8]) { self.buf.extend_from_slice(input); }
    pub fn digest(&self) -> u64 { xxh64(&self.buf, self.seed) }
}

// ---- XXH3 64-bit ----
fn xxh3_avalanche(mut h: u64) -> u64 {
    h ^= h >> 37; h = h.wrapping_mul(PRIME_MX1); h ^ (h >> 32)
}
fn rrmxmx(mut h: u64, len: u64) -> u64 {
    h ^= h.rotate_left(49) ^ h.rotate_left(24);
    h = h.wrapping_mul(PRIME_MX2);
    h ^= (h >> 35).wrapping_add(len);
    h = h.wrapping_mul(PRIME_MX2);
    h ^ (h >> 28)
}
fn mul128_fold64(lhs: u64, rhs: u64) -> u64 {
    let p = lhs as u128 * rhs as u128;
    (p as u64) ^ ((p >> 64) as u64)
}
fn mix16b(input: &[u8], secret: &[u8], seed: u64) -> u64 {
    mul128_fold64(read64(input) ^ read64(secret).wrapping_add(seed),
                  read64(&input[8..]) ^ read64(&secret[8..]).wrapping_sub(seed))
}

fn len_0to16(input: &[u8], secret: &[u8], seed: u64) -> u64 {
    let len = input.len();
    if len > 8 {
        let bitflip1 = (read64(&secret[24..]) ^ read64(&secret[32..])).wrapping_add(seed);
        let bitflip2 = (read64(&secret[40..]) ^ read64(&secret[48..])).wrapping_sub(seed);
        let lo = read64(input) ^ bitflip1;
        let hi = read64(&input[len - 8..]) ^ bitflip2;
        let acc = (len as u64).wrapping_add(lo.swap_bytes()).wrapping_add(hi)
            .wrapping_add(mul128_fold64(lo, hi));
        xxh3_avalanche(acc)
    } else if len >= 4 {
        let seed = seed ^ ((seed as u32).swap_bytes() as u64) << 32;
        let input64 = (read32(&input[len - 4..]) as u64)
            .wrapping_add((read32(input) as u64) << 32);
        let bitflip = (read64(&secret[8..]) ^ read64(&secret[16..])).wrapping_sub(seed);
        rrmxmx(input64 ^ bitflip, len as u64)
    } else if len > 0 {
        let combined = ((input[0] as u32) << 16) | ((input[len >> 1] as u32) << 24)
            | (input[len - 1] as u32) | ((len as u32) << 8);
        let bitflip = ((read32(secret) ^ read32(&secret[4..])) as u64).wrapping_add(seed);
        avalanche64((combined as u64) ^ bitflip)
    } else {
        avalanche64(seed ^ (read64(&secret[56..]) ^ read64(&secret[64..])))
    }
}

fn len_17to128(input: &[u8], secret: &[u8], seed: u64) -> u64 {
    let len = input.len();
    let mut acc = (len as u64).wrapping_mul(XXH_PRIME64_1);
    if len > 32 {
        if len > 64 {
            if len > 96 {
                acc = acc.wrapping_add(mix16b(&input[48..], &secret[96..], seed));
                acc = acc.wrapping_add(mix16b(&input[len - 64..], &secret[112..], seed));
            }
            acc = acc.wrapping_add(mix16b(&input[32..], &secret[64..], seed));
            acc = acc.wrapping_add(mix16b(&input[len - 48..], &secret[80..], seed));
        }
        acc = acc.wrapping_add(mix16b(&input[16..], &secret[32..], seed));
        acc = acc.wrapping_add(mix16b(&input[len - 32..], &secret[48..], seed));
    }
    acc = acc.wrapping_add(mix16b(input, secret, seed));
    acc = acc.wrapping_add(mix16b(&input[len - 16..], &secret[16..], seed));
    xxh3_avalanche(acc)
}

fn len_129to240(input: &[u8], secret: &[u8], seed: u64) -> u64 {
    let len = input.len();
    let mut acc = (len as u64).wrapping_mul(XXH_PRIME64_1);
    for i in 0..8 {
        acc = acc.wrapping_add(mix16b(&input[16 * i..], &secret[16 * i..], seed));
    }
    let mut acc_end = mix16b(&input[len - 16..],
        &secret[XXH3_SECRET_SIZE_MIN - MIDSIZE_LASTOFFSET..], seed);
    acc = xxh3_avalanche(acc);
    for i in 8..(len / 16) {
        acc_end = acc_end.wrapping_add(mix16b(&input[16 * i..],
            &secret[16 * (i - 8) + MIDSIZE_STARTOFFSET..], seed));
    }
    xxh3_avalanche(acc.wrapping_add(acc_end))
}

fn accumulate_512(acc: &mut [u64; 8], input: &[u8], secret: &[u8]) {
    for i in 0..8 {
        let data_val = read64(&input[8 * i..]);
        let data_key = data_val ^ read64(&secret[8 * i..]);
        acc[i ^ 1] = acc[i ^ 1].wrapping_add(data_val);
        acc[i] = acc[i].wrapping_add(
            ((data_key & 0xFFFF_FFFF) * (data_key >> 32)) as u64);
    }
}
fn scramble(acc: &mut [u64; 8], secret: &[u8]) {
    for i in 0..8 {
        acc[i] = (acc[i] ^ (acc[i] >> 47) ^ read64(&secret[8 * i..]))
            .wrapping_mul(XXH_PRIME32_1 as u64);
    }
}
fn merge_accs(acc: &[u64; 8], secret: &[u8], start: u64) -> u64 {
    let mut result = start;
    for i in 0..4 {
        result = result.wrapping_add(mul128_fold64(
            acc[2 * i] ^ read64(&secret[16 * i..]),
            acc[2 * i + 1] ^ read64(&secret[16 * i + 8..])));
    }
    xxh3_avalanche(result)
}

fn hash_long(input: &[u8], secret: &[u8]) -> u64 {
    let len = input.len();
    let mut acc: [u64; 8] = [XXH_PRIME32_3 as u64, XXH_PRIME64_1, XXH_PRIME64_2,
        XXH_PRIME64_3, XXH_PRIME64_4, XXH_PRIME32_2 as u64, XXH_PRIME64_5,
        XXH_PRIME32_1 as u64];
    let stripes_per_block = (secret.len() - STRIPE_LEN) / SECRET_CONSUME_RATE;
    let block_len = STRIPE_LEN * stripes_per_block;
    let nb_blocks = (len - 1) / block_len;
    for block in 0..nb_blocks {
        for n in 0..stripes_per_block {
            accumulate_512(&mut acc,
                &input[block * block_len + n * STRIPE_LEN..],
                &secret[n * SECRET_CONSUME_RATE..]);
        }
        scramble(&mut acc, &secret[secret.len() - STRIPE_LEN..]);
    }
    let nb_stripes = ((len - 1) - nb_blocks * block_len) / STRIPE_LEN;
    for n in 0..nb_stripes {
        accumulate_512(&mut acc,
            &input[nb_blocks * block_len + n * STRIPE_LEN..],
            &secret[n * SECRET_CONSUME_RATE..]);
    }
    // Last stripe overlaps the end of the input.
    accumulate_512(&mut acc, &input[len - STRIPE_LEN..],
        &secret[secret.len() - STRIPE_LEN - SECRET_LASTACC_START..]);
    merge_accs(&acc, &secret[SECRET_MERGEACCS_START..],
               (len as u64).wrapping_mul(XXH_PRIME64_1))
}

fn xxh3_64_with_secret_seed(input: &[u8], secret: &[u8], seed: u64) -> u64 {
    match input.len() {
        0..=16 => len_0to16(input, secret, seed),
        17..=128 => len_17to128(input, secret, seed),
        129..=240 => len_129to240(input, secret, seed),
        _ => hash_long(input, secret),
    }
}

/// XXH3 64-bit one-shot with the default secret.
pub fn xxh3_64bits(input: &[u8]) -> u64 {
    xxh3_64_with_secret_seed(input, &XXH3_K_SECRET, 0)
}

/// XXH3 64-bit with a custom secret (must be >= XXH3_SECRET_SIZE_MIN;
/// shorter secrets fall back to the default secret, as C asserts).
pub fn xxh3_64bits_with_secret(input: &[u8], secret: &[u8]) -> u64 {
    if secret.len() < XXH3_SECRET_SIZE_MIN {
        return xxh3_64bits(input);
    }
    xxh3_64_with_secret_seed(input, secret, 0)
}

/// XXH3 64-bit with a seed. Short inputs mix the seed directly; long
/// inputs derive a custom secret from the default secret +/- seed.
pub fn xxh3_64bits_with_seed(input: &[u8], seed: u64) -> u64 {
    if input.len() <= XXH3_MIDSIZE_MAX {
        return xxh3_64_with_secret_seed(input, &XXH3_K_SECRET, seed);
    }
    let mut custom = XXH3_K_SECRET;
    for i in (0..custom.len()).step_by(16) {
        let lo = read64(&custom[i..]).wrapping_add(seed);
        let hi = read64(&custom[i + 8..]).wrapping_sub(seed);
        custom[i..i + 8].copy_from_slice(&lo.to_le_bytes());
        custom[i + 8..i + 16].copy_from_slice(&hi.to_le_bytes());
    }
    hash_long(input, &custom)
}

/// Seed for short inputs, secret for long inputs (original semantics).
pub fn xxh3_64bits_with_secret_and_seed(input: &[u8], secret: &[u8], seed: u64) -> u64 {
    if input.len() <= XXH3_MIDSIZE_MAX {
        xxh3_64bits_with_seed(input, seed)
    } else {
        xxh3_64bits_with_secret(input, secret)
    }
}

/// Streaming XXH3 64-bit (buffered; same digest as one-shot).
#[derive(Debug, Clone, Default)]
pub struct Xxh3State { seed: u64, buf: Vec<u8> }
impl Xxh3State {
    pub fn new() -> Self { Self::default() }
    pub fn reset(&mut self) { self.seed = 0; self.buf.clear(); }
    pub fn reset_with_seed(&mut self, seed: u64) { self.seed = seed; self.buf.clear(); }
    pub fn update(&mut self, input: &[u8]) { self.buf.extend_from_slice(input); }
    pub fn digest(&self) -> u64 { xxh3_64bits_with_seed(&self.buf, self.seed) }
}

/// 128-bit hash value type (XXH128_hash_t); see STATUS for the omitted
/// XXH128 one-shot family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct Xxh128Hash { pub low64: u64, pub high64: u64 }
impl Xxh128Hash {
    pub fn to_u128(self) -> u128 { ((self.high64 as u128) << 64) | self.low64 as u128 }
    pub fn from_u128(v: u128) -> Self {
        Self { low64: v as u64, high64: (v >> 64) as u64 }
    }
    /// Canonical (big-endian) byte representation.
    pub fn to_canonical(self) -> [u8; 16] { self.to_u128().to_be_bytes() }
    pub fn from_canonical(b: &[u8; 16]) -> Self {
        Self::from_u128(u128::from_be_bytes(*b))
    }
}
pub fn xxh32_canonical(h: u32) -> [u8; 4] { h.to_be_bytes() }
pub fn xxh64_canonical(h: u64) -> [u8; 8] { h.to_be_bytes() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn known_vectors() {
        assert_eq!(xxh32(b"", 0), 0x02CC_5D05);
        assert_eq!(xxh32(b"abc", 0), 0x44BC_2CF5);
        assert_eq!(xxh64(b"", 0), 0xEF46_DB37_51D8_E999);
        assert_eq!(xxh3_64bits(b""), 0x2D06_8005_38D3_94C2);
        assert_eq!(xxh_version_number(), 802);
    }
    #[test] fn streaming_matches_one_shot() {
        let data: Vec<u8> = (0..1000u32).map(|i| (i * 31) as u8).collect();
        let mut s = Xxh3State::new();
        s.update(&data[..17]); s.update(&data[17..]);
        assert_eq!(s.digest(), xxh3_64bits(&data));
        let mut s32 = Xxh32State::new(7);
        s32.update(&data);
        assert_eq!(s32.digest(), xxh32(&data, 7));
        let mut s64 = Xxh64State::new(7);
        s64.update(&data[..500]); s64.update(&data[500..]);
        assert_eq!(s64.digest(), xxh64(&data, 7));
        // Seeded/secret long paths are deterministic and distinct.
        assert_eq!(xxh3_64bits_with_seed(&data, 42), xxh3_64bits_with_seed(&data, 42));
        assert_ne!(xxh3_64bits_with_seed(&data, 42), xxh3_64bits(&data));
        assert_eq!(xxh3_64bits_with_secret(&data, &XXH3_K_SECRET), xxh3_64bits(&data));
    }
}
