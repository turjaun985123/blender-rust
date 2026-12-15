//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_index_buffer.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_index_buffer.mm";
pub const ORIGINAL_LINES: u32 = 644;
pub const STATUS: &str = "written-partial: native buffer upload/encoder binding recorded as actions; index expansion, restart stripping and copy logic are CPU mirrors";

//! Index buffer implementation: upload, sub-range update/copy, SSBO
//! binding, and optimized buffers that expand triangle fans / line loops
//! and strip restart indices Metal cannot consume directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuPrimType { None, Points, Lines, LineStrip, LineLoop, LinesAdj,
    LineStripAdj, Tris, TriStrip, TriFan, TrisAdj }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuIndexBufType { U16, U32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexBufCopyRange { pub src_start: u32, pub dst_start: u32, pub len: u32 }
#[derive(Clone, Debug, PartialEq)]
pub enum MtlIndexAction {
    AllocateBuffer { handle: u64, bytes: u64 },
    Upload { handle: u64, offset: u64, bytes: u64 },
    ReleaseBuffer { handle: u64 },
    BindAsSsbo { binding: u32, handle: u64 },
    CopyBuffer { src: u64, dst: u64, src_offset: u64, dst_offset: u64, bytes: u64 },
}
pub fn needs_emulation(p: GpuPrimType) -> bool {
    matches!(p, GpuPrimType::TriFan | GpuPrimType::LineLoop) }

#[derive(Clone, Debug)]
pub struct MtlIndexBuf {
    pub ibo: u64, pub alloc_size: u64, pub ssbo_wrapper: u64,
    pub point_restarts_stripped: bool,
    pub optimized_primitive_type: GpuPrimType, pub optimized_ibo: u64,
    pub emulated_v_count: u32, pub can_optimize: bool,
    pub index_type: GpuIndexBufType, pub index_count: u32,
    pub prim_type: GpuPrimType,
    pub data: Vec<u32>, pub optimized_data: Vec<u32>,
    pub uploaded: bool, next_handle: u64, pub actions: Vec<MtlIndexAction>,
}
impl MtlIndexBuf {
    pub fn new(index_type: GpuIndexBufType, prim_type: GpuPrimType,
               data: Vec<u32>) -> Self { Self { ibo: 0, alloc_size: 0,
        ssbo_wrapper: 0, point_restarts_stripped: false,
        optimized_primitive_type: GpuPrimType::None, optimized_ibo: 0,
        emulated_v_count: 0, can_optimize: true, index_type,
        index_count: data.len() as u32, prim_type, data,
        optimized_data: Vec::new(), uploaded: false, next_handle: 1,
        actions: Vec::new() } }
    pub fn restart_index(&self) -> u32 {
        match self.index_type { GpuIndexBufType::U16 => 0xFFFF,
                                GpuIndexBufType::U32 => u32::MAX } }
    pub fn index_byte_size(&self) -> u64 {
        match self.index_type { GpuIndexBufType::U16 => 2, GpuIndexBufType::U32 => 4 } }
    fn alloc(&mut self) -> u64 { let h = self.next_handle; self.next_handle += 1; h }
    pub fn flag_can_optimize(&mut self, can: bool) {
        self.can_optimize = can;
        if !can { self.free_optimized_buffer(); }
    }
    pub fn free_optimized_buffer(&mut self) {
        if self.optimized_ibo != 0 {
            self.actions.push(MtlIndexAction::ReleaseBuffer { handle: self.optimized_ibo });
            self.optimized_ibo = 0; self.optimized_data.clear();
            self.optimized_primitive_type = GpuPrimType::None; self.emulated_v_count = 0;
        }
    }
    pub fn upload_data(&mut self) {
        if self.ibo == 0 {
            self.ibo = self.alloc();
            self.alloc_size = self.index_count as u64 * self.index_byte_size();
            self.actions.push(MtlIndexAction::AllocateBuffer {
                handle: self.ibo, bytes: self.alloc_size });
        }
        self.actions.push(MtlIndexAction::Upload { handle: self.ibo, offset: 0,
            bytes: self.alloc_size });
        self.uploaded = true;
        self.free_optimized_buffer();
    }
    pub fn update_sub(&mut self, start: u32, values: &[u32]) {
        let start = start as usize;
        if start >= self.data.len() { return; }
        let n = values.len().min(self.data.len() - start);
        self.data[start..start + n].copy_from_slice(&values[..n]);
        if self.ibo != 0 {
            self.actions.push(MtlIndexAction::Upload { handle: self.ibo,
                offset: start as u64 * self.index_byte_size(),
                bytes: n as u64 * self.index_byte_size() });
        }
        self.free_optimized_buffer();
    }
    pub fn copy_sub(&mut self, source: &MtlIndexBuf, ranges: &[IndexBufCopyRange]) {
        for r in ranges {
            for i in 0..r.len {
                let (s, d) = ((r.src_start + i) as usize, (r.dst_start + i) as usize);
                if s < source.data.len() && d < self.data.len() {
                    self.data[d] = source.data[s];
                }
            }
            if self.ibo != 0 && source.ibo != 0 {
                self.actions.push(MtlIndexAction::CopyBuffer { src: source.ibo,
                    dst: self.ibo,
                    src_offset: r.src_start as u64 * self.index_byte_size(),
                    dst_offset: r.dst_start as u64 * self.index_byte_size(),
                    bytes: r.len as u64 * self.index_byte_size() });
            }
        }
        self.free_optimized_buffer();
    }
    pub fn read(&self, out: &mut [u32]) {
        let n = out.len().min(self.data.len());
        out[..n].copy_from_slice(&self.data[..n]);
    }
    pub fn bind_as_ssbo(&mut self, binding: u32) {
        if !self.uploaded { self.upload_data(); }
        if self.ssbo_wrapper == 0 { self.ssbo_wrapper = self.ibo; }
        self.actions.push(MtlIndexAction::BindAsSsbo { binding, handle: self.ssbo_wrapper });
    }
    /// Remove restart markers, splitting strips into independent
    /// primitives where a restart occurs (points/lines/tris per segment).
    pub fn strip_restart_indices(&mut self) {
        let restart = self.restart_index();
        if !self.data.contains(&restart) { self.point_restarts_stripped = true; return; }
        let seg = match self.prim_type {
            GpuPrimType::TriStrip => 3, GpuPrimType::LineStrip | GpuPrimType::LineLoop => 2,
            _ => 1 };
        let mut out = Vec::new(); let mut run: Vec<u32> = Vec::new();
        let mut flush = |run: &mut Vec<u32>, out: &mut Vec<u32>| {
            if seg == 1 { out.extend(run.iter().copied()); }
            else if run.len() >= seg {
                // Expand strip segment to independent primitives.
                for i in 0..=run.len() - seg {
                    if seg == 3 && i % 2 == 1 { out.extend([run[i + 1], run[i], run[i + 2]]); }
                    else { out.extend(&run[i..i + seg]); }
                }
            }
            run.clear();
        };
        for &idx in &self.data.clone() {
            if idx == restart { flush(&mut run, &mut out); } else { run.push(idx); }
        }
        flush(&mut run, &mut out);
        self.data = out; self.index_count = self.data.len() as u32;
        self.point_restarts_stripped = true; self.uploaded = false;
    }
    /// Expand a triangle fan into a triangle list.
    pub fn populate_emulated_tri_fan_buf(&mut self) {
        let restart = self.restart_index();
        let mut out = Vec::new(); let mut fan: Vec<u32> = Vec::new();
        let mut flush = |fan: &mut Vec<u32>, out: &mut Vec<u32>| {
            for i in 1..fan.len().saturating_sub(1) {
                out.extend([fan[0], fan[i], fan[i + 1]]);
            }
            fan.clear();
        };
        for &idx in &self.data.clone() {
            if idx == restart { flush(&mut fan, &mut out); } else { fan.push(idx); }
        }
        flush(&mut fan, &mut out);
        self.optimized_data = out;
        self.optimized_primitive_type = GpuPrimType::Tris;
        self.emulated_v_count = self.optimized_data.len() as u32;
    }
    /// Expand a line loop into a line list, closing each loop segment.
    pub fn populate_optimized_tri_strip_buf(&mut self) {
        // Also serves line loops: strip-like input to independent segments.
        let restart = self.restart_index();
        let mut out = Vec::new(); let mut run: Vec<u32> = Vec::new();
        let mut flush = |run: &mut Vec<u32>, out: &mut Vec<u32>| {
            if run.len() > 1 {
                for i in 0..run.len() { out.extend([run[i], run[(i + 1) % run.len()]]); }
            }
            run.clear();
        };
        for &idx in &self.data.clone() {
            if idx == restart { flush(&mut run, &mut out); } else { run.push(idx); }
        }
        flush(&mut run, &mut out);
        self.optimized_data = out;
        self.optimized_primitive_type = GpuPrimType::Lines;
        self.emulated_v_count = self.optimized_data.len() as u32;
    }
    /// Buffer to draw with, possibly the optimized one; updates the
    /// primitive type / vertex count in-out parameters like upstream.
    pub fn get_index_buffer(&mut self, prim: &mut GpuPrimType, v_count: &mut u32) -> u64 {
        if !self.uploaded { self.upload_data(); }
        if self.can_optimize && needs_emulation(*prim) {
            if self.optimized_ibo == 0 {
                match prim { GpuPrimType::TriFan => self.populate_emulated_tri_fan_buf(),
                             _ => self.populate_optimized_tri_strip_buf() }
                self.optimized_ibo = self.alloc();
                self.actions.push(MtlIndexAction::AllocateBuffer {
                    handle: self.optimized_ibo,
                    bytes: self.emulated_v_count as u64 * self.index_byte_size() });
                self.actions.push(MtlIndexAction::Upload { handle: self.optimized_ibo,
                    offset: 0, bytes: self.emulated_v_count as u64 * self.index_byte_size() });
            }
            *prim = self.optimized_primitive_type;
            *v_count = self.emulated_v_count;
            self.optimized_ibo
        } else { *v_count = self.index_count; self.ibo }
    }
    pub fn free(&mut self) {
        self.free_optimized_buffer();
        if self.ibo != 0 {
            self.actions.push(MtlIndexAction::ReleaseBuffer { handle: self.ibo });
            self.ibo = 0; self.uploaded = false;
        }
    }
}
impl Drop for MtlIndexBuf { fn drop(&mut self) { /* stand-in handles */ } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn tri_fan_expands() {
        let mut b = MtlIndexBuf::new(GpuIndexBufType::U32, GpuPrimType::TriFan,
            vec![0, 1, 2, 3, 4]);
        let (mut prim, mut count) = (GpuPrimType::TriFan, 5);
        let handle = b.get_index_buffer(&mut prim, &mut count);
        assert_ne!(handle, b.ibo); assert_eq!(prim, GpuPrimType::Tris);
        assert_eq!(count, 9);
        assert_eq!(b.optimized_data, vec![0,1,2, 0,2,3, 0,3,4]);
    }
    #[test] fn line_loop_and_restart_strip() {
        let mut b = MtlIndexBuf::new(GpuIndexBufType::U32, GpuPrimType::LineLoop,
            vec![0, 1, 2]);
        let (mut prim, mut count) = (GpuPrimType::LineLoop, 3);
        b.get_index_buffer(&mut prim, &mut count);
        assert_eq!(b.optimized_data, vec![0,1, 1,2, 2,0]); assert_eq!(count, 6);
        let mut s = MtlIndexBuf::new(GpuIndexBufType::U16, GpuPrimType::TriStrip,
            vec![0, 1, 2, 3, 0xFFFF, 4, 5, 6]);
        s.strip_restart_indices();
        assert_eq!(s.data, vec![0,1,2, 2,1,3, 4,5,6]);
        assert!(s.point_restarts_stripped);
    }
    #[test] fn update_copy_read() {
        let mut a = MtlIndexBuf::new(GpuIndexBufType::U32, GpuPrimType::Tris, vec![0; 6]);
        a.upload_data(); a.update_sub(2, &[7, 8]);
        let src = MtlIndexBuf::new(GpuIndexBufType::U32, GpuPrimType::Tris, vec![1, 2, 3]);
        a.copy_sub(&src, &[IndexBufCopyRange { src_start: 0, dst_start: 3, len: 3 }]);
        let mut out = [0u32; 6]; a.read(&mut out);
        assert_eq!(out, [0, 0, 7, 1, 2, 3]);
        a.bind_as_ssbo(3);
        assert!(matches!(a.actions.last(), Some(MtlIndexAction::BindAsSsbo { binding: 3, .. })));
    }
}
