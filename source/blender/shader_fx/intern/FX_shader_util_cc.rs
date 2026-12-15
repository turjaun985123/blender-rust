//! Rust port of upstream Blender file `source/blender/shader_fx/intern/FX_shader_util.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/shader_fx/intern/FX_shader_util.cc";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";


/// eShaderFxType index -> type-info symbol, as shaderfx_type_init fills `types[]`.
/// Index 0 (None) is left untouched upstream.
pub fn shaderfx_type_init(types: &mut [Option<&'static str>]) {
    const INIT: [(usize, &str); 9] = [
        (1, "shaderfx_Type_Blur"), (2, "shaderfx_Type_Colorize"),
        (3, "shaderfx_Type_Flip"), (4, "shaderfx_Type_Glow"),
        (5, "shaderfx_Type_Pixel"), (6, "shaderfx_Type_Rim"),
        (7, "shaderfx_Type_Shadow"), (8, "shaderfx_Type_Swirl"),
        (9, "shaderfx_Type_Wave"),
    ];
    for (index, symbol) in INIT {
        if let Some(slot) = types.get_mut(index) { *slot = Some(symbol); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn init() {
        let mut t = [None; 10];
        shaderfx_type_init(&mut t);
        assert_eq!(t[0], None);
        assert_eq!(t[1], Some("shaderfx_Type_Blur"));
        assert_eq!(t[9], Some("shaderfx_Type_Wave"));
    }
}
