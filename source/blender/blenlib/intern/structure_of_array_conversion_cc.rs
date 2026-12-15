//! Rust port of upstream Blender file `source/blender/blenlib/intern/structure_of_array_conversion.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/structure_of_array_conversion.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 612;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! AoS <-> SoA conversion for 3x4-byte and 4x4-byte elements. Upstream
//! hand-writes SSE/AVX2 inline assembly (8/16-element blocks, runtime
//! AVX2 dispatch) with a scalar tail; semantics are a plain transpose.
//! This port does the transpose in unrolled blocks and lets the compiler
//! vectorize.
//!
//! Omissions: no inline asm / explicit SIMD dispatch (performance only).

pub fn aos_to_soa_3x4byte(src: &[[u32; 3]], a: &mut [u32], b: &mut [u32], c: &mut [u32]) {
    assert!(a.len() >= src.len() && b.len() >= src.len() && c.len() >= src.len());
    let mut i = 0;
    while i + 8 <= src.len() {
        for j in 0..8 {
            a[i + j] = src[i + j][0];
            b[i + j] = src[i + j][1];
            c[i + j] = src[i + j][2];
        }
        i += 8;
    }
    while i < src.len() {
        a[i] = src[i][0];
        b[i] = src[i][1];
        c[i] = src[i][2];
        i += 1;
    }
}
pub fn soa_to_aos_3x4byte(a: &[u32], b: &[u32], c: &[u32], dst: &mut [[u32; 3]]) {
    assert!(a.len() >= dst.len() && b.len() >= dst.len() && c.len() >= dst.len());
    let mut i = 0;
    while i + 8 <= dst.len() {
        for j in 0..8 {
            dst[i + j] = [a[i + j], b[i + j], c[i + j]];
        }
        i += 8;
    }
    while i < dst.len() {
        dst[i] = [a[i], b[i], c[i]];
        i += 1;
    }
}
pub fn aos_to_soa_4x4byte(
    src: &[[u32; 4]],
    a: &mut [u32],
    b: &mut [u32],
    c: &mut [u32],
    d: &mut [u32],
) {
    assert!(
        a.len() >= src.len() && b.len() >= src.len() && c.len() >= src.len() && d.len() >= src.len()
    );
    let mut i = 0;
    while i + 8 <= src.len() {
        for j in 0..8 {
            a[i + j] = src[i + j][0];
            b[i + j] = src[i + j][1];
            c[i + j] = src[i + j][2];
            d[i + j] = src[i + j][3];
        }
        i += 8;
    }
    while i < src.len() {
        a[i] = src[i][0];
        b[i] = src[i][1];
        c[i] = src[i][2];
        d[i] = src[i][3];
        i += 1;
    }
}
pub fn soa_to_aos_4x4byte(a: &[u32], b: &[u32], c: &[u32], d: &[u32], dst: &mut [[u32; 4]]) {
    assert!(
        a.len() >= dst.len() && b.len() >= dst.len() && c.len() >= dst.len() && d.len() >= dst.len()
    );
    let mut i = 0;
    while i + 8 <= dst.len() {
        for j in 0..8 {
            dst[i + j] = [a[i + j], b[i + j], c[i + j], d[i + j]];
        }
        i += 8;
    }
    while i < dst.len() {
        dst[i] = [a[i], b[i], c[i], d[i]];
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_3_and_4() {
        let src: Vec<[u32; 3]> = (0..21).map(|i| [i, i + 100, i + 200]).collect();
        let (mut a, mut b, mut c) = (vec![0; 21], vec![0; 21], vec![0; 21]);
        aos_to_soa_3x4byte(&src, &mut a, &mut b, &mut c);
        assert_eq!(b[20], 120);
        let mut dst = vec![[0; 3]; 21];
        soa_to_aos_3x4byte(&a, &b, &c, &mut dst);
        assert_eq!(dst, src);

        let src4: Vec<[u32; 4]> = (0..17).map(|i| [i, i + 1, i + 2, i + 3]).collect();
        let (mut a, mut b, mut c, mut d) =
            (vec![0; 17], vec![0; 17], vec![0; 17], vec![0; 17]);
        aos_to_soa_4x4byte(&src4, &mut a, &mut b, &mut c, &mut d);
        let mut dst4 = vec![[0; 4]; 17];
        soa_to_aos_4x4byte(&a, &b, &c, &d, &mut dst4);
        assert_eq!(dst4, src4);
    }
}
