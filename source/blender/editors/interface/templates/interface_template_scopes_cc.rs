//! Interface template: `interface_template_scopes.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_scopes.cc";
pub const ORIGINAL_LINES: u32 = 179;
pub const STATUS: &str = "written";

//! Histogram / waveform / vectorscope templates: shared height clamping
//! and grip, differing only in button type and backing data.
pub const WIDTH_UNITS: f32 = 10.0;
pub const MIN_HEIGHT_UNITS: f32 = 1.0;
pub const MAX_HEIGHT_UNITS: f32 = 20.0;
pub const GRIP_HEIGHT_FRACTION: f32 = 0.3;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeKind { Histogram, Waveform, Vectorscope }
impl ScopeKind {
    pub fn button_type(self) -> &'static str { match self {
        Self::Histogram => "Histogram", Self::Waveform => "Waveform", Self::Vectorscope => "Vectorscope" } }
    /// Backing RNA struct the property must point to.
    pub fn backing_struct(self) -> &'static str { match self {
        Self::Histogram => "Histogram", Self::Waveform | Self::Vectorscope => "Scopes" } }
}
pub fn clamp_height(height_units: f32) -> f32 {
    height_units.clamp(MIN_HEIGHT_UNITS, MAX_HEIGHT_UNITS) }
#[derive(Clone, Debug, PartialEq)]
pub struct ScopeTemplate { pub kind: ScopeKind, pub width_units: f32, pub height_units: f32,
    pub grip_height_units: f32, pub grip_icon: &'static str }
/// Common template body; `prop_is_pointer`/`struct_matches` mirror the RNA
/// checks that make the template draw nothing.
pub fn template_scope(kind: ScopeKind, prop_is_pointer: bool, struct_matches: bool,
                      height_units: f32) -> Option<ScopeTemplate> {
    if !prop_is_pointer || !struct_matches { return None; }
    Some(ScopeTemplate { kind, width_units: WIDTH_UNITS, height_units: clamp_height(height_units),
        grip_height_units: GRIP_HEIGHT_FRACTION, grip_icon: "GRIP" }) }
pub fn template_histogram(ok: bool, matches: bool, h: f32) -> Option<ScopeTemplate> {
    template_scope(ScopeKind::Histogram, ok, matches, h) }
pub fn template_waveform(ok: bool, matches: bool, h: f32) -> Option<ScopeTemplate> {
    template_scope(ScopeKind::Waveform, ok, matches, h) }
pub fn template_vectorscope(ok: bool, matches: bool, h: f32) -> Option<ScopeTemplate> {
    template_scope(ScopeKind::Vectorscope, ok, matches, h) }
/// Resize grip drag, clamped to the same range the grip declares.
pub fn resize_scope(height_units: f32, delta_units: f32) -> f32 {
    clamp_height(height_units + delta_units) }
/// Histogram binning helper for the backing data (256 bins per channel).
pub fn histogram_bins(samples: &[u8]) -> [u32; 256] {
    let mut bins = [0u32; 256];
    for &s in samples { bins[s as usize] += 1; } bins }
pub fn histogram_peak(bins: &[u32; 256]) -> u32 { bins.iter().copied().max().unwrap_or(0) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn clamping_and_guards() {
        assert_eq!(template_histogram(true, true, 0.1).unwrap().height_units, 1.0);
        assert_eq!(template_waveform(true, true, 99.0).unwrap().height_units, 20.0);
        assert!(template_vectorscope(false, true, 5.0).is_none());
        assert!(template_vectorscope(true, false, 5.0).is_none());
        assert_eq!(ScopeKind::Waveform.backing_struct(), "Scopes");
    }
    #[test] fn bins() {
        let bins = histogram_bins(&[0, 0, 255, 128]);
        assert_eq!(bins[0], 2); assert_eq!(histogram_peak(&bins), 2);
        assert_eq!(resize_scope(20.0, 5.0), 20.0);
    }
}
