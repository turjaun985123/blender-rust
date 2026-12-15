//! Rust mirror of upstream `intern/cycles/kernel/util/lookup_table.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/util/lookup_table.h";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written";

fn saturate(x: f32) -> f32 { x.clamp(0.0, 1.0) }
fn fetch(table: &[f32], idx: i32) -> f32 { table.get(idx.max(0) as usize).copied().unwrap_or(0.0) }
pub fn lookup_table_read(table: &[f32], x: f32, offset: i32, size: i32) -> f32 {
    if size <= 0 { return 0.0; }
    let x = saturate(x) * (size - 1) as f32;
    let index = (x as i32).min(size - 1);
    let nindex = (index + 1).min(size - 1);
    let t = x - index as f32;
    let d0 = fetch(table, index + offset);
    if t == 0.0 { d0 } else { (1.0 - t) * d0 + t * fetch(table, nindex + offset) }
}
pub fn lookup_table_read_2d(table: &[f32], x: f32, y: f32, offset: i32, xsize: i32, ysize: i32) -> f32 {
    if ysize <= 0 { return 0.0; }
    let y = saturate(y) * (ysize - 1) as f32;
    let index = (y as i32).min(ysize - 1);
    let nindex = (index + 1).min(ysize - 1);
    let t = y - index as f32;
    let d0 = lookup_table_read(table, x, offset + xsize * index, xsize);
    if t == 0.0 { d0 } else {
        (1.0 - t) * d0 + t * lookup_table_read(table, x, offset + xsize * nindex, xsize)
    }
}
pub fn lookup_table_read_3d(table: &[f32], x: f32, y: f32, z: f32, offset: i32,
                            xsize: i32, ysize: i32, zsize: i32) -> f32 {
    if zsize <= 0 { return 0.0; }
    let z = saturate(z) * (zsize - 1) as f32;
    let index = (z as i32).min(zsize - 1);
    let nindex = (index + 1).min(zsize - 1);
    let t = z - index as f32;
    let stride = xsize * ysize;
    let d0 = lookup_table_read_2d(table, x, y, offset + stride * index, xsize, ysize);
    if t == 0.0 { d0 } else {
        (1.0 - t) * d0 + t * lookup_table_read_2d(table, x, y, offset + stride * nindex, xsize, ysize)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn interp() {
        let t = [0.0, 10.0, 20.0, 30.0];
        assert_eq!(lookup_table_read(&t, 0.5, 0, 4), 15.0);
        assert_eq!(lookup_table_read_2d(&t, 1.0, 1.0, 0, 2, 2), 30.0);
        assert_eq!(lookup_table_read_3d(&t, 0.0, 0.0, 0.0, 0, 2, 2, 1), 0.0);
        assert_eq!(lookup_table_read(&t, 2.0, 0, 4), 30.0);
    }
}
