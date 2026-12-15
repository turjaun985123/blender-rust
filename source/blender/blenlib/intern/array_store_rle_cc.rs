//! Rust port of `source/blender/blenlib/intern/array_store_rle.cc`
//! (commit 7d892b4e). Run-length encoding used by the array store.
//! Wire format (identical to upstream, native-endian `usize` heads):
//! - span: `span_size: usize` (non-zero) + `value: u8`, repeated span_size;
//! - literal: `0: usize` + `len: usize` + `len` raw bytes;
//! - terminator: two zero `usize`s.
//! Runs of at least `RLE_SKIP_THRESHOLD` (16) equal bytes become spans;
//! shorter runs are folded into literals. `extra_size` prefix bytes are
//! reserved before the encoded data, as upstream.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/array_store_rle.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 511;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Upstream `rle_skip_threshold = sizeof(RLE_Literal)` (16 on 64-bit).
pub const RLE_SKIP_THRESHOLD: usize = 2 * std::mem::size_of::<usize>();

fn find_byte_not_equal_to(data: &[u8], start: usize, value: u8) -> usize {
    let mut i = start;
    while i < data.len() && data[i] == value { i += 1; }
    i
}
/// First index >= start where a run of >= threshold equal bytes begins,
/// or `data.len()`.
fn find_next_rle_span_start(data: &[u8], start: usize) -> usize {
    let mut i = start;
    while i < data.len() {
        let end = find_byte_not_equal_to(data, i + 1, data[i]);
        if end - i >= RLE_SKIP_THRESHOLD { return i; }
        i = end;
    }
    data.len()
}

/// `BLI_array_store_rle_encode`. Returns buffer with `extra_size` zeroed
/// prefix bytes followed by the encoded data (upstream returns a pointer
/// offset into the allocation and reports encoded length separately;
/// here encoded length = `buf.len() - extra_size`).
pub fn array_store_rle_encode(data_dec: &[u8], extra_size: usize) -> Vec<u8> {
    let mut out = vec![0u8; extra_size];
    let mut ofs = 0;
    while ofs < data_dec.len() {
        let value = data_dec[ofs];
        let run_end = find_byte_not_equal_to(data_dec, ofs + 1, value);
        if run_end - ofs >= RLE_SKIP_THRESHOLD {
            out.extend_from_slice(&(run_end - ofs).to_ne_bytes());
            out.push(value);
            ofs = run_end;
        } else {
            let lit_end = find_next_rle_span_start(data_dec, ofs);
            let lit_end = if lit_end == ofs { run_end } else { lit_end };
            out.extend_from_slice(&0usize.to_ne_bytes());
            out.extend_from_slice(&(lit_end - ofs).to_ne_bytes());
            out.extend_from_slice(&data_dec[ofs..lit_end]);
            ofs = lit_end;
        }
    }
    // Terminator: zeroed RLE_Literal.
    out.extend_from_slice(&[0u8; 2 * std::mem::size_of::<usize>()]);
    out
}

/// `BLI_array_store_rle_decode`: decode into `data_dec` (exact length).
/// Panics on corrupt input (upstream asserts on length mismatch).
pub fn array_store_rle_decode(data_enc: &[u8], data_dec: &mut [u8]) {
    let word = std::mem::size_of::<usize>();
    let read_word = |at: usize| -> usize {
        usize::from_ne_bytes(data_enc[at..at + word].try_into().expect("word"))
    };
    let (mut ofs_enc, mut ofs_dec) = (0usize, 0usize);
    loop {
        let span_size = read_word(ofs_enc);
        ofs_enc += word;
        if span_size != 0 {
            let value = data_enc[ofs_enc];
            ofs_enc += 1;
            data_dec[ofs_dec..ofs_dec + span_size].fill(value);
            ofs_dec += span_size;
        } else {
            let literal_len = read_word(ofs_enc);
            ofs_enc += word;
            if literal_len == 0 { break; }
            data_dec[ofs_dec..ofs_dec + literal_len]
                .copy_from_slice(&data_enc[ofs_enc..ofs_enc + literal_len]);
            ofs_enc += literal_len;
            ofs_dec += literal_len;
        }
    }
    assert_eq!(ofs_dec, data_dec.len(), "decoded length mismatch");
    assert_eq!(ofs_enc, data_enc.len(), "encoded length mismatch");
}

/// Convenience: decode to a fresh `Vec` of `data_dec_len` bytes.
pub fn array_store_rle_decode_to_vec(data_enc: &[u8], data_dec_len: usize) -> Vec<u8> {
    let mut out = vec![0u8; data_dec_len];
    array_store_rle_decode(data_enc, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn roundtrip(data: &[u8]) {
        let enc = array_store_rle_encode(data, 0);
        assert_eq!(array_store_rle_decode_to_vec(&enc, data.len()), data);
    }
    #[test]
    fn roundtrips() {
        roundtrip(&[]);
        roundtrip(&[1, 2, 3]);
        roundtrip(&vec![7u8; 100]);
        roundtrip(&[vec![1u8; 20], vec![2, 3, 4], vec![9u8; 16], vec![5]].concat());
        let random: Vec<u8> = (0..500u32).map(|i| (i * 37 % 251) as u8).collect();
        roundtrip(&random);
    }
    #[test]
    fn extra_prefix_and_compression() {
        let data = vec![3u8; 1000];
        let enc = array_store_rle_encode(&data, 8);
        assert_eq!(&enc[..8], &[0; 8]);
        assert!(enc.len() < 64, "span encoding is compact: {}", enc.len());
        assert_eq!(array_store_rle_decode_to_vec(&enc[8..], 1000), data);
    }
}
