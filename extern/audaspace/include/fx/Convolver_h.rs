//! Rust port of upstream Blender file `extern/audaspace/include/fx/Convolver.h`.
//!
//! The Convolver class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/Convolver.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 177;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: partitioned FFT/FDL convolution and thread pool in Convolver.cpp; direct convolution ported";

use std::sync::{Arc, Mutex};
use std::collections::VecDeque;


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


/// Worker-pool descriptor (util/ThreadPool.h).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreadPool { pub threads: usize }
impl Default for ThreadPool { fn default() -> Self { Self { threads: 1 } } }
impl ThreadPool { pub fn new(threads: usize) -> Self { Self { threads: threads.max(1) } } }

/// FFT convolver descriptor (fx/FFTConvolver.h).
#[derive(Debug, Clone, Default)] pub struct FFTConvolver { pub tail: Vec<f32> }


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

/// `Convolver` (upstream bases: none).
pub struct Convolver {
    pub n: i32,
    pub m: i32,
    pub l: i32,
    pub ir_buffers: Option<Arc<Vec<Option<Arc<Vec<ComplexSample>>>>>>,
    pub thread_acc_buffers: Vec<Vec<f32>>,
    pub fft_convolvers: Vec<Option<Box<FFTConvolver>>>,
    pub num_threads: i32,
    pub thread_pool: Option<Arc<ThreadPool>>,
    pub futures: Vec<bool>,
    pub sum_mutex: Mutex<()>,
    pub reset_flag: Mutex<bool>,
    pub acc_buffer: Vec<ComplexSample>,
    pub delay_line: VecDeque<Vec<ComplexSample>>,
    pub ir_length: i32,
    pub tail_counter: i32,
    pub eos: bool,
    pub ir: Option<Arc<Vec<Option<Arc<Vec<ComplexSample>>>>>>,
    pub plan: Option<Arc<FFTPlan>>,
    pub impulse_response: Option<Arc<Vec<Option<Arc<Vec<ComplexSample>>>>>>,
    pub tail: Vec<f32>,
}
impl Convolver {
    pub fn new(ir: Option<Arc<Vec<Option<Arc<Vec<ComplexSample>>>>>>, ir_length: i32, thread_pool: Option<Arc<ThreadPool>>, plan: Option<Arc<FFTPlan>>) -> Self {
        Self {
                    n: 0,
                    m: 0,
                    l: 0,
                    ir_buffers: ir.clone(),
                    thread_acc_buffers: Vec::new(),
                    fft_convolvers: Vec::new(),
                    num_threads: 0,
                    thread_pool: thread_pool,
                    futures: Vec::new(),
                    sum_mutex: Mutex::new(()),
                    reset_flag: Mutex::new(false),
                    acc_buffer: Vec::new(),
                    delay_line: VecDeque::new(),
                    ir_length: ir_length,
                    tail_counter: 0,
                    eos: false,
                    ir: None,
                    plan: plan,
                    impulse_response: None,
                    tail: Vec::new(),
                }
    }
    pub fn get_next(&mut self, in_buffer: &mut [f32], out_buffer: &mut [f32], length: &mut i32, eos: &mut bool) {
        let taps: Vec<f32> = self.ir_buffers.as_ref().and_then(|v| v.first().cloned().flatten()).map(|c| c.iter().map(|x| x.re).collect()).unwrap_or_default();
        let frames = (*length).max(0) as usize;
        let n = frames.min(in_buffer.len()).min(out_buffer.len());
        out_buffer[..n].copy_from_slice(&in_buffer[..n]);
        convolve_in_place(&mut out_buffer[..n], 1, &taps, &mut self.tail);
        *eos = n == 0;
    }
    pub fn reset(&mut self) {
        self.tail_counter = 0; self.eos = false; *self.reset_flag.lock().unwrap() = true;
    }
    pub fn get_impulse_response(&mut self) -> Option<Arc<Vec<Option<Arc<Vec<ComplexSample>>>>>> {
        self.ir_buffers.clone()
    }
    pub fn set_impulse_response(&mut self, ir: Option<Arc<Vec<Option<Arc<Vec<ComplexSample>>>>>>) {
        self.ir_buffers = ir;
    }
    pub fn thread_function(&mut self, id: i32) -> bool {
        let _ = id; false
    }
}
impl Default for Convolver {
    fn default() -> Self {
        Self {
            n: 0,
            m: 0,
            l: 0,
            ir_buffers: None,
            thread_acc_buffers: Vec::new(),
            fft_convolvers: Vec::new(),
            num_threads: 0,
            thread_pool: None,
            futures: Vec::new(),
            sum_mutex: Mutex::new(()),
            reset_flag: Mutex::new(false),
            acc_buffer: Vec::new(),
            delay_line: VecDeque::new(),
            ir_length: -1,
            tail_counter: 0,
            eos: false,
            ir: None,
            plan: None,
            impulse_response: None,
            tail: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = Convolver::new(None, 2, None, None);
    }
}
