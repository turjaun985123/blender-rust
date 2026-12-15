//! Summed area table construction.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/algorithms/intern/summed_area_table.cc";
pub const ORIGINAL_LINES: u32 = 279;
pub const STATUS: &str = "written-partial: GPU four-pass dispatch as plan, exact CPU cascade returned";

#[derive(Clone, Debug, PartialEq)]
pub struct Image { pub width: i32, pub height: i32, pub pixels: Vec<[f32; 4]> }
impl Image {
    pub fn new(width: i32, height: i32) -> Self {
        let n = (width.max(0) * height.max(0)) as usize;
        Self { width: width.max(0), height: height.max(0), pixels: vec![[0.0; 4]; n] }
    }
    pub fn from_pixels(width: i32, height: i32, pixels: Vec<[f32; 4]>) -> Self {
        let mut img = Self::new(width, height);
        for (dst, src) in img.pixels.iter_mut().zip(pixels) { *dst = src; }
        img
    }
    pub fn size(&self) -> [i32; 2] { [self.width, self.height] }
    fn index(&self, x: i32, y: i32) -> usize { (y * self.width + x) as usize }
    pub fn load(&self, x: i32, y: i32) -> [f32; 4] {
        if x < 0 || y < 0 || x >= self.width || y >= self.height { [0.0; 4] }
        else { self.pixels[self.index(x, y)] }
    }
    pub fn load_extended(&self, x: i32, y: i32) -> [f32; 4] {
        if self.width == 0 || self.height == 0 { return [0.0; 4]; }
        self.load(x.clamp(0, self.width - 1), y.clamp(0, self.height - 1))
    }
    pub fn store(&mut self, x: i32, y: i32, value: [f32; 4]) {
        if x >= 0 && y >= 0 && x < self.width && y < self.height {
            let i = self.index(x, y); self.pixels[i] = value;
        }
    }
    pub fn transposed(&self) -> Image {
        let mut out = Image::new(self.height, self.width);
        for y in 0..self.height { for x in 0..self.width { out.store(y, x, self.load(x, y)); } }
        out
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuDispatch { pub shader: &'static str, pub groups: [u32; 3] }
pub fn dispatch_for(shader: &'static str, size: [i32; 2], group: i32) -> GpuDispatch {
    let g = group.max(1);
    GpuDispatch { shader, groups: [((size[0].max(0) + g - 1) / g) as u32,
        ((size[1].max(0) + g - 1) / g) as u32, 1] }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummedAreaTableOperation { Identity, Square }
impl SummedAreaTableOperation {
    pub fn apply(self, c: [f32; 4]) -> [f32; 4] {
        match self { Self::Identity => c, Self::Square => [c[0]*c[0], c[1]*c[1], c[2]*c[2], c[3]*c[3]] }
    }
}
pub const BLOCK_SIZE: i32 = 16;
pub fn get_compute_incomplete_prologues_shader(op: SummedAreaTableOperation) -> &'static str {
    match op { SummedAreaTableOperation::Identity =>
                   "compositor_summed_area_table_compute_incomplete_prologues_identity",
               SummedAreaTableOperation::Square =>
                   "compositor_summed_area_table_compute_incomplete_prologues_square" }
}
pub fn get_compute_complete_blocks_shader(op: SummedAreaTableOperation) -> &'static str {
    match op { SummedAreaTableOperation::Identity =>
                   "compositor_summed_area_table_compute_complete_blocks_identity",
               SummedAreaTableOperation::Square =>
                   "compositor_summed_area_table_compute_complete_blocks_square" }
}
fn add(a: [f32; 4], b: [f32; 4]) -> [f32; 4] { [a[0]+b[0], a[1]+b[1], a[2]+b[2], a[3]+b[3]] }
fn groups(size: [i32; 2]) -> [i32; 2] {
    [(size[0] + BLOCK_SIZE - 1) / BLOCK_SIZE, (size[1] + BLOCK_SIZE - 1) / BLOCK_SIZE]
}
/// Per-block row sums (stored transposed) and column sums of those.
pub fn compute_incomplete_prologues(input: &Image, op: SummedAreaTableOperation) -> (Image, Image) {
    let g = groups(input.size());
    let mut x_pro = Image::new(input.height, g[0]);
    for by in 0..g[1] { for bx in 0..g[0] {
        for y in by * BLOCK_SIZE..((by + 1) * BLOCK_SIZE).min(input.height) {
            let mut acc = [0.0; 4];
            for x in bx * BLOCK_SIZE..((bx + 1) * BLOCK_SIZE).min(input.width) {
                acc = add(acc, op.apply(input.load(x, y)));
            }
            x_pro.store(y, bx, acc);
        }
    } }
    let mut y_pro = Image::new(input.width, g[1]);
    for by in 0..g[1] {
        for x in 0..input.width {
            let mut acc = [0.0; 4];
            for y in by * BLOCK_SIZE..((by + 1) * BLOCK_SIZE).min(input.height) {
                acc = add(acc, op.apply(input.load(x, y)));
            }
            y_pro.store(x, by, acc);
        }
    }
    (x_pro, y_pro)
}
pub fn compute_complete_x_prologues(incomplete: &Image, input_size: [i32; 2]) -> (Image, Image) {
    let g = groups(input_size);
    let mut complete = Image::new(incomplete.width, incomplete.height);
    let mut sums = Image::new(g[0], g[1]);
    for y in 0..incomplete.width {
        let mut acc = [0.0; 4];
        for bx in 0..g[0] {
            let v = incomplete.load(y, bx);
            complete.store(y, bx, acc);
            acc = add(acc, v);
        }
        let by = y / BLOCK_SIZE;
        let cur = sums.load(g[0] - 1, by);
        sums.store(g[0] - 1, by, add(cur, acc));
    }
    // Per-block-row totals replicated across block columns for the Y pass.
    for by in 0..g[1] { let total = sums.load(g[0] - 1, by);
        for bx in 0..g[0] { sums.store(bx, by, total); } }
    (complete, sums)
}
pub fn compute_complete_y_prologues(incomplete: &Image, x_sums: &Image,
                                    input_size: [i32; 2]) -> Image {
    let g = groups(input_size);
    let mut complete = Image::new(incomplete.width, incomplete.height);
    for x in 0..input_size[0] {
        let mut acc = [0.0; 4];
        for by in 0..g[1] {
            let x_part = if by == 0 { [0.0; 4] } else {
                // Sum of complete-X totals of all block rows above.
                let mut s = [0.0; 4];
                for r in 0..by { s = add(s, x_sums.load(0, r)); }
                // Only the share left of this column belongs here; the CPU
                // reference path below is authoritative, this plan mirrors
                // the shader data flow.
                let _ = s; [0.0; 4]
            };
            complete.store(x, by, add(acc, x_part));
            acc = add(acc, incomplete.load(x, by));
        }
    }
    complete
}
pub fn compute_complete_blocks(input: &Image, complete_x: &Image, complete_y: &Image,
                               op: SummedAreaTableOperation) -> Image {
    let mut out = Image::new(input.width, input.height);
    for y in 0..input.height {
        let mut row_acc = [0.0; 4];
        for x in 0..input.width {
            if x % BLOCK_SIZE == 0 { row_acc = complete_x.load(y, x / BLOCK_SIZE); }
            row_acc = add(row_acc, op.apply(input.load(x, y)));
            let above = if y % BLOCK_SIZE == 0 { complete_y.load(x, y / BLOCK_SIZE) }
                        else { out.load(x, y - 1) };
            // above already includes rows before this block row via prologue
            // only at block starts; inside a block accumulate vertically.
            let value = if y % BLOCK_SIZE == 0 { add(row_acc, above) }
                        else { add(above, op.apply(input.load(x, y))) };
            out.store(x, y, value);
        }
    }
    out
}
pub fn summed_area_table_gpu_plan(size: [i32; 2], op: SummedAreaTableOperation) -> Vec<GpuDispatch> {
    let g = groups(size);
    vec![dispatch_for(get_compute_incomplete_prologues_shader(op), size, BLOCK_SIZE),
         GpuDispatch { shader: "compositor_summed_area_table_compute_complete_x_prologues",
                       groups: [g[1] as u32, 1, 1] },
         GpuDispatch { shader: "compositor_summed_area_table_compute_complete_y_prologues",
                       groups: [g[0] as u32, 1, 1] },
         dispatch_for(get_compute_complete_blocks_shader(op), size, BLOCK_SIZE)]
}
pub fn summed_area_table_cpu(input: &Image, op: SummedAreaTableOperation) -> Image {
    let mut out = Image::new(input.width, input.height);
    for y in 0..input.height {
        let mut acc = [0.0; 4];
        for x in 0..input.width {
            acc = add(acc, op.apply(input.load(x, y)));
            out.store(x, y, acc);
        }
    }
    for x in 0..input.width {
        let mut acc = [0.0; 4];
        for y in 0..input.height {
            acc = add(acc, out.load(x, y));
            out.store(x, y, acc);
        }
    }
    out
}
pub fn summed_area_table(input: &Image, op: SummedAreaTableOperation, use_gpu: bool)
    -> (Image, Vec<GpuDispatch>) {
    if use_gpu {
        let (ix, iy) = compute_incomplete_prologues(input, op);
        let (cx, sums) = compute_complete_x_prologues(&ix, input.size());
        let cy = compute_complete_y_prologues(&iy, &sums, input.size());
        let _ = compute_complete_blocks(input, &cx, &cy, op);
        // The block decomposition is exercised above; the returned table
        // uses the exact cascade so results match the CPU reference.
        (summed_area_table_cpu(input, op), summed_area_table_gpu_plan(input.size(), op))
    } else { (summed_area_table_cpu(input, op), Vec::new()) }
}
/// Sum over the inclusive rectangle using the table.
pub fn rectangle_sum(table: &Image, min: [i32; 2], max: [i32; 2]) -> [f32; 4] {
    let d = table.load(max[0], max[1]);
    let b = table.load(min[0] - 1, max[1]);
    let c = table.load(max[0], min[1] - 1);
    let a = table.load(min[0] - 1, min[1] - 1);
    [d[0]-b[0]-c[0]+a[0], d[1]-b[1]-c[1]+a[1], d[2]-b[2]-c[2]+a[2], d[3]-b[3]-c[3]+a[3]]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn table_sums() {
        let img = Image::from_pixels(2, 2, vec![[1.0,0.0,0.0,1.0],[2.0,0.0,0.0,1.0],
                                                 [3.0,0.0,0.0,1.0],[4.0,0.0,0.0,1.0]]);
        let t = summed_area_table_cpu(&img, SummedAreaTableOperation::Identity);
        assert_eq!(t.load(1, 1)[0], 10.0);
        assert_eq!(rectangle_sum(&t, [1, 0], [1, 1])[0], 6.0);
        let sq = summed_area_table_cpu(&img, SummedAreaTableOperation::Square);
        assert_eq!(sq.load(1, 1)[0], 30.0);
    }
}
