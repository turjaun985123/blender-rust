//! Rust port of upstream Blender file `source/blender/sequencer/CMakeLists.txt` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: none; build description as data.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 158;
pub const STATUS: &str = "written";

pub const INCLUDE_DIRS: &[&str] = &[".", "intern", "../compositor", "../compositor/algorithms",
    "../compositor/cached_resources", "../compositor/derived_resources", "../functions",
    "../editors/include", "../animrig", "../makesrna", "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const INCLUDE_SYS_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "SEQ_add.hh","SEQ_animation.hh","SEQ_channels.hh","SEQ_connect.hh","SEQ_edit.hh",
    "SEQ_effects.hh","SEQ_iterator.hh","SEQ_modifier.hh","SEQ_modifiertypes.hh",
    "SEQ_offscreen.hh","SEQ_prefetch.hh","SEQ_preview_cache.hh","SEQ_proxy.hh",
    "SEQ_relations.hh","SEQ_render.hh","SEQ_retiming.hh","SEQ_scene_strip.hh",
    "SEQ_select.hh","SEQ_sequencer.hh","SEQ_sound.hh","SEQ_thumbnail_cache.hh",
    "SEQ_time.hh","SEQ_transform.hh","SEQ_utils.hh",
    "intern/animation.cc","intern/cache/compositor_cache.cc","intern/cache/compositor_cache.hh",
    "intern/cache/final_image_cache.cc","intern/cache/final_image_cache.hh",
    "intern/cache/intra_frame_cache.cc","intern/cache/intra_frame_cache.hh",
    "intern/cache/movie_reader_cache.cc","intern/cache/movie_reader_cache.hh",
    "intern/cache/preview_cache.cc","intern/cache/source_image_cache.cc",
    "intern/cache/source_image_cache.hh","intern/cache/thumbnail_cache.cc",
    "intern/channels.cc","intern/compositor.cc","intern/compositor.hh",
    "intern/effects/effect_add_sub_mul.cc","intern/effects/effect_adjustment.cc",
    "intern/effects/effect_blend.cc","intern/effects/effect_compositor.cc",
    "intern/effects/effect_cross.cc","intern/effects/effect_gaussian_blur.cc",
    "intern/effects/effect_glow.cc","intern/effects/effect_multi_camera.cc",
    "intern/effects/effect_solid_color.cc","intern/effects/effect_speed.cc",
    "intern/effects/effect_text.cc","intern/effects/effect_wipe.cc",
    "intern/effects/effects.cc","intern/effects/effects.hh",
    "intern/modifiers/MOD_brightness_contrast.cc","intern/modifiers/MOD_color_balance.cc",
    "intern/modifiers/MOD_compositor.cc","intern/modifiers/MOD_curves.cc",
    "intern/modifiers/MOD_hue_correct.cc","intern/modifiers/MOD_mask.cc",
    "intern/modifiers/MOD_none.cc","intern/modifiers/MOD_sound_compressor.cc",
    "intern/modifiers/MOD_sound_echo.cc","intern/modifiers/MOD_sound_equalizer.cc",
    "intern/modifiers/MOD_sound_pitch.cc","intern/modifiers/MOD_tonemap.cc",
    "intern/modifiers/MOD_white_balance.cc","intern/modifiers/modifier.cc",
    "intern/modifiers/modifier.hh","intern/iterator.cc","intern/media_presence.cc",
    "intern/multiview.cc","intern/multiview.hh","intern/prefetch.cc","intern/prefetch.hh",
    "intern/proxy.cc","intern/proxy.hh","intern/proxy_job.cc","intern/render.cc",
    "intern/render.hh","intern/scene_strip.cc","intern/sequencer.cc","intern/sequencer.hh",
    "intern/sound.cc","intern/strip_add.cc","intern/strip_connect.cc","intern/strip_edit.cc",
    "intern/strip_lookup.cc","intern/strip_relations.cc","intern/strip_retiming.cc",
    "intern/strip_select.cc","intern/strip_time.cc","intern/strip_time.hh",
    "intern/strip_transform.cc","intern/utils.cc","intern/utils.hh"];
pub const LIBRARIES: &[&str] = &["bf::blenfont","bf::blenkernel","bf::blenlib","bf::blenloader",
    "bf::blentranslation","bf::depsgraph","bf::dna","bf::draw","bf::extern::xxhash","bf::gpu",
    "bf::imbuf","bf::imbuf::movie","bf::intern::clog","bf::intern::guardedalloc",
    "bf::intern::profile","bf::nodes","bf::render","bf::windowmanager","bf_compositor",
    "bf::dependencies::optional::audaspace","bf::dependencies::optional::fftw3"];
pub const LIBRARY_NAME: &str = "bf_sequencer";
pub const LIBRARY_ALIAS: &str = "bf::sequencer";
/// `WITH_CONVOLUTION` is defined only with both Audaspace and FFTW3.
pub fn definitions(with_audaspace: bool, with_fftw3: bool) -> Vec<&'static str> {
    if with_audaspace && with_fftw3 { vec!["WITH_CONVOLUTION"] } else { Vec::new() }
}
/// RNA prototypes must be generated before this library builds.
pub const DEPENDENCIES: &[&str] = &["bf_rna"];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest_shape() {
        assert!(SOURCES.contains(&"SEQ_sequencer.hh"));
        assert!(SOURCES.contains(&"intern/cache/movie_reader_cache.cc"));
        assert_eq!(definitions(true, true), vec!["WITH_CONVOLUTION"]);
        assert!(definitions(true, false).is_empty());
    }
}
