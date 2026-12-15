//! Rust port of upstream Blender file `extern/audaspace/include/fx/FFTConvolver.h`.
//!
//! The FFTConvolver class.
//!
//! Upstream: Audaspace (Blender `extern/audaspace`), commit 7d892b4e.
//! License: Apache License 2.0 (Copyright Jörg Müller and contributors);
//! this is an independent Rust reimplementation of the declared API and
//! semantics, not a verbatim copy of the C++ source.
//!
//! Mapping notes: C++ `shared_ptr<IReader>`/`shared_ptr<ISound>` become
//! `Option<ReaderHandle>`/`Option<SoundHandle>`; `sample_t` is `f32`;
//! interleaved buffers are `&mut [f32]` with frame counts in `length`;
//! deleted copy constructors map to non-`Copy` structs. Types from
//! sibling headers (Specs, Vector3, traits) are defined locally so the
//! file is self-contained.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/FFTConvolver.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 196;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: FFTW plans and FDL partitioning in FFTConvolver.cpp; direct convolution and tail ported";

use std::sync::{Arc, Mutex};


/// Complex FFT bin (`std::complex<sample_t>` / `fftwf_complex`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ComplexSample { pub re: f32, pub im: f32 }
impl ComplexSample {
    pub fn new(re: f32, im: f32) -> Self { Self { re, im } }
    pub fn magnitude(&self) -> f32 { (self.re*self.re + self.im*self.im).sqrt() }
    pub fn mul(&self, o: &Self) -> Self { Self::new(self.re*o.re - self.im*o.im, self.re*o.im + self.im*o.re) }
    pub fn add(&self, o: &Self) -> Self { Self::new(self.re + o.re, self.im + o.im) }
}


/// FFT plan descriptor (util/FFTPlan.h); size is a power of two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FFTPlan { pub size: usize }
impl Default for FFTPlan { fn default() -> Self { Self { size: 1024 } } }
impl FFTPlan { pub fn new(size: usize) -> Self { Self { size: size.max(2).next_power_of_two() } } }


/// Direct convolution with carried tail (overlap-add, time domain).
pub fn convolve_in_place(buffer: &mut [f32], channels: usize, taps: &[f32], tail: &mut Vec<f32>) {
    if channels == 0 || taps.is_empty() { return; }
    let frames = buffer.len() / channels;
    let src: Vec<f32> = buffer.to_vec();
    if tail.len() != taps.len() * channels { *tail = vec![0.0; taps.len() * channels]; }
    for f in 0..frames {
        for c in 0..channels {
            let mut acc = tail[c];
            for (k, &tap) in taps.iter().enumerate() {
                if f >= k { acc += src[(f-k)*channels+c] * tap; }
            }
            buffer[f*channels+c] = acc;
        }
        tail.drain(..channels);
        tail.extend(std::iter::repeat(0.0).take(channels));
        for (k, &tap) in taps.iter().enumerate().skip(1) {
            for c in 0..channels { tail[(k-1)*channels+c] += src[f*channels+c] * tap; }
        }
    }
}

/// `FFTConvolver` (upstream bases: none).
#[derive(Clone)]
pub struct FFTConvolver {
    pub plan: Option<Arc<FFTPlan>>,
    pub n: i32,
    pub m: i32,
    pub l: i32,
    pub real_buf_len: i32,
    pub in_buffer: Option<Box<ComplexSample>>,
    pub shift_buffer: Vec<f32>,
    pub tail: Vec<f32>,
    pub ir_buffer: Option<Arc<Vec<ComplexSample>>>,
    pub tail_pos: i32,
    pub ir: Option<Arc<Vec<ComplexSample>>>,
    pub impulse_response: Option<Arc<Vec<ComplexSample>>>,
}
impl FFTConvolver {
    pub fn new(ir: Option<Arc<Vec<ComplexSample>>>, plan: Option<Arc<FFTPlan>>) -> Self {
        Self {
                    plan: plan,
                    n: ir.as_ref().map(|v| v.len() as i32).unwrap_or(0),
                    m: 0,
                    l: 0,
                    real_buf_len: 0,
                    in_buffer: None,
                    shift_buffer: Vec::new(),
                    tail: vec![0.0; ir.as_ref().map(|v| v.len()).unwrap_or(0)],
                    ir_buffer: ir.clone(),
                    tail_pos: 0,
                    ir: None,
                    impulse_response: None,
                }
    }
    pub fn get_next_in_buffer(&mut self, in_buffer: &mut [f32], out_buffer: &mut [f32], length: &mut i32) {
        let taps: Vec<f32> = self.ir_buffer.as_ref().map(|v| v.iter().map(|x| x.re).collect()).unwrap_or_default();
        let frames = (*length).max(0) as usize;
        let n = frames.min(in_buffer.len()).min(out_buffer.len());
        out_buffer[..n].copy_from_slice(&in_buffer[..n]);
        convolve_in_place(&mut out_buffer[..n], 1, &taps, &mut self.tail);
        let _ = ();
    }
    pub fn get_next_in_buffer_4(&mut self, in_buffer: &mut [f32], out_buffer: &mut [f32], length: &mut i32, transformed_data: Vec<ComplexSample>) {
        let taps: Vec<f32> = self.ir_buffer.as_ref().map(|v| v.iter().map(|x| x.re).collect()).unwrap_or_default();
        let frames = (*length).max(0) as usize;
        let n = frames.min(in_buffer.len()).min(out_buffer.len());
        out_buffer[..n].copy_from_slice(&in_buffer[..n]);
        convolve_in_place(&mut out_buffer[..n], 1, &taps, &mut self.tail);
        let _ = transformed_data;
    }
    pub fn get_next_in_buffer_3(&mut self, in_buffer: Vec<ComplexSample>, out_buffer: &mut [f32], length: &mut i32) {
        let taps: Vec<f32> = self.ir_buffer.as_ref().map(|v| v.iter().map(|x| x.re).collect()).unwrap_or_default();
        let frames = (*length).max(0) as usize;
        let n = frames.min(in_buffer.len()).min(out_buffer.len());
        for i in 0..n { out_buffer[i] = in_buffer[i].re; }
        convolve_in_place(&mut out_buffer[..n], 1, &taps, &mut self.tail);
    }
    pub fn get_tail(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) {
        let frames = (*length).max(0) as usize;
        let n = frames.min(buffer.len()).min(self.tail.len());
        buffer[..n].copy_from_slice(&self.tail[..n]);
        self.tail.drain(..n);
        *length = n as i32;
        *eos = self.tail.is_empty();
    }
    pub fn clear(&mut self) {
        for s in self.tail.iter_mut() { *s = 0.0; } self.tail_pos = 0;
    }
    pub fn i_fft_fdl(&mut self, in_buffer: Vec<ComplexSample>, out_buffer: &mut [f32], length: &mut i32) {
        let _ = (in_buffer, out_buffer, length);
    }
    pub fn get_next_fdl_in_buffer(&mut self, in_buffer: &mut ComplexSample, acc_buffer: &mut ComplexSample) {
        let _ = (in_buffer, acc_buffer);
    }
    pub fn get_next_fdl_in_buffer_4(&mut self, in_buffer: &mut [f32], acc_buffer: &mut ComplexSample, length: &mut i32, transformed_data: Vec<ComplexSample>) {
        let _ = (in_buffer, acc_buffer, length, transformed_data);
    }
    pub fn set_impulse_response(&mut self, ir: Option<Arc<Vec<ComplexSample>>>) {
        self.ir_buffer = ir;
    }
    pub fn get_impulse_response(&mut self) -> Option<Arc<Vec<ComplexSample>>> {
        self.ir_buffer.clone()
    }
}
impl Default for FFTConvolver {
    fn default() -> Self {
        Self {
            plan: None,
            n: 0,
            m: 0,
            l: 0,
            real_buf_len: 0,
            in_buffer: None,
            shift_buffer: Vec::new(),
            tail: Vec::new(),
            ir_buffer: None,
            tail_pos: 0,
            ir: None,
            impulse_response: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = FFTConvolver::new(None, None);
    }
}
