//! Rust port of upstream Blender file `source/blender/blenlib/intern/hash_md5.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/hash_md5.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 398;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! MD5 message digest (RFC 1321) for buffers and streams. Upstream's
//! `SWAP` is the identity, i.e. it assumes little-endian words; this port
//! reads/writes little-endian explicitly, giving the standard digest on
//! every platform.

const S: [u32; 64] = [
    7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22,
    5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20,
    4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
    6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
];
const K: [u32; 64] = [
    0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee,
    0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
    0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be,
    0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
    0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa,
    0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
    0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
    0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
    0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c,
    0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
    0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05,
    0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
    0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039,
    0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
    0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1,
    0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
];

struct Md5Ctx { a: u32, b: u32, c: u32, d: u32 }
impl Md5Ctx {
    fn new() -> Self {
        Self { a: 0x67452301, b: 0xefcdab89, c: 0x98badcfe, d: 0x10325476 }
    }
    /// Process a multiple-of-64 byte block.
    fn process_block(&mut self, block: &[u8]) {
        debug_assert_eq!(block.len() % 64, 0);
        for chunk in block.chunks_exact(64) {
            let mut words = [0u32; 16];
            for i in 0..16 {
                words[i] = u32::from_le_bytes(
                    chunk[i * 4..i * 4 + 4].try_into().unwrap());
            }
            let (mut a, mut b, mut c, mut d) = (self.a, self.b, self.c, self.d);
            for i in 0..64 {
                let (f, g) = match i / 16 {
                    0 => ((b & c) | (!b & d), i),
                    1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                    2 => (b ^ c ^ d, (3 * i + 5) % 16),
                    _ => (c ^ (b | !d), (7 * i) % 16),
                };
                let tmp = d;
                d = c;
                c = b;
                b = b.wrapping_add(
                    a.wrapping_add(f).wrapping_add(K[i]).wrapping_add(words[g])
                        .rotate_left(S[i]));
                a = tmp;
            }
            self.a = self.a.wrapping_add(a);
            self.b = self.b.wrapping_add(b);
            self.c = self.c.wrapping_add(c);
            self.d = self.d.wrapping_add(d);
        }
    }
    fn digest(&self) -> [u8; 16] {
        let mut out = [0u8; 16];
        out[0..4].copy_from_slice(&self.a.to_le_bytes());
        out[4..8].copy_from_slice(&self.b.to_le_bytes());
        out[8..12].copy_from_slice(&self.c.to_le_bytes());
        out[12..16].copy_from_slice(&self.d.to_le_bytes());
        out
    }
}

fn finalize(ctx: &mut Md5Ctx, tail: &[u8], total_len: u64) -> [u8; 16] {
    // Padding: 0x80, zeros to 56 mod 64, then bit length as u64 LE.
    let mut buffer = Vec::with_capacity(tail.len() + 72);
    buffer.extend_from_slice(tail);
    buffer.push(0x80);
    while buffer.len() % 64 != 56 {
        buffer.push(0);
    }
    buffer.extend_from_slice(&total_len.wrapping_mul(8).to_le_bytes());
    ctx.process_block(&buffer);
    ctx.digest()
}

/// Digest of `buffer` (`BLI_hash_md5_buffer`).
pub fn hash_md5_buffer(buffer: &[u8]) -> [u8; 16] {
    let mut ctx = Md5Ctx::new();
    let blocks = buffer.len() & !63;
    ctx.process_block(&buffer[..blocks]);
    finalize(&mut ctx, &buffer[blocks..], buffer.len() as u64)
}

/// Digest of a stream read in 4096-byte blocks (`BLI_hash_md5_stream`).
/// Returns `Err(())` on read error, mirroring the non-zero return.
pub fn hash_md5_stream<R: std::io::Read>(stream: &mut R) -> Result<[u8; 16], ()> {
    const BLOCKSIZE: usize = 4096;
    let mut ctx = Md5Ctx::new();
    let mut total_len: u64 = 0;
    let mut buffer = vec![0u8; BLOCKSIZE];
    loop {
        let mut sum = 0usize;
        while sum < BLOCKSIZE {
            match stream.read(&mut buffer[sum..BLOCKSIZE]) {
                Ok(0) => break,
                Ok(n) => sum += n,
                Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => return Err(()),
            }
        }
        total_len = total_len.wrapping_add(sum as u64);
        if sum < BLOCKSIZE {
            // Final partial block (possibly empty).
            return Ok(finalize(&mut ctx, &buffer[..sum], total_len));
        }
        ctx.process_block(&buffer);
    }
}

/// Lowercase hex digest, 32 chars + NUL upstream (`BLI_hash_md5_to_hexdigest`).
pub fn hash_md5_to_hexdigest(digest: &[u8; 16]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(32);
    for &byte in digest {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 15) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_digests() {
        assert_eq!(hash_md5_to_hexdigest(&hash_md5_buffer(b"")),
                   "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(hash_md5_to_hexdigest(&hash_md5_buffer(b"abc")),
                   "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(hash_md5_to_hexdigest(&hash_md5_buffer(
            b"The quick brown fox jumps over the lazy dog")),
            "9e107d9d372bb6826bd81d3542a419d6");
        // Padding boundary lengths.
        for len in [55usize, 56, 57, 63, 64, 65, 119, 120, 128] {
            let data = vec![b'a'; len];
            let mut cursor = std::io::Cursor::new(data.clone());
            assert_eq!(hash_md5_stream(&mut cursor).unwrap(), hash_md5_buffer(&data));
        }
    }
}
