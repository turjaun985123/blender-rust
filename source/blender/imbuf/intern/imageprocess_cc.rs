//! Alpha-under compositing onto a solid background color.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/imageprocess.cc";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";
/// Float RGBA, premultiplied: rgb += backcol*(1-a); a = 1.
pub fn alpha_under_color_float(rect: &mut [f32], x: usize, y: usize, backcol: [f32;3]) {
    for pix in rect.chunks_exact_mut(4).take(x*y) {
        let mul = 1.0 - pix[3];
        pix[0] += backcol[0]*mul; pix[1] += backcol[1]*mul; pix[2] += backcol[2]*mul;
        pix[3] = 1.0;
    }
}
/// Byte RGBA. Note upstream partial-alpha branch mixes `pix*alpha`
/// (0..255 scale) with `mul*backcol` (0..1 scale); reproduced faithfully.
pub fn alpha_under_color_byte(rect: &mut [u8], x: usize, y: usize, backcol: [f32;3]) {
    for pix in rect.chunks_exact_mut(4).take(x*y) {
        if pix[3] == 255 {
        } else if pix[3] == 0 {
            pix[0] = (backcol[0]*255.0) as u8;
            pix[1] = (backcol[1]*255.0) as u8;
            pix[2] = (backcol[2]*255.0) as u8;
        } else {
            let alpha = pix[3] as f32 / 255.0;
            let mul = 1.0 - alpha;
            for c in 0..3 { pix[c] = (pix[c] as f32*alpha + mul*backcol[c]) as u8; }
        }
        pix[3] = 255;
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn under(){ let mut f=vec![0.5,0.0,0.0,0.5];
        alpha_under_color_float(&mut f,1,1,[0.0,1.0,0.0]);
        assert_eq!(f, vec![0.5,0.5,0.0,1.0]);
        let mut b=vec![10u8,20,30,0];
        alpha_under_color_byte(&mut b,1,1,[1.0,0.5,0.0]);
        assert_eq!(b, vec![255,127,0,255]); } }
