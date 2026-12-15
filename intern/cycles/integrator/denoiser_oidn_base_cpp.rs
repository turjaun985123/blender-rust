//! Rust port of `intern/cycles/integrator/denoiser_oidn_base.cpp`: OIDN
//! filter creation (quality/srgb/hdr/weights), custom-weight loading,
//! resource release and size configuration.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser_oidn_base.cpp";
pub const ORIGINAL_LINES: u32 = 145;
pub const STATUS: &str = "written-partial: OIDN library calls are stand-ins recording filter parameters";

pub const CUSTOM_WEIGHTS_ENV: &str = "CYCLES_OIDN_CUSTOM_WEIGHTS";
pub const FILTER_TYPE: &str = "RT";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenoiserQuality { Fast, Balanced, High }
impl DenoiserQuality {
    /// OIDN quality enum name; Fast only exists on OIDN >= 2.3, older
    /// builds fall through to Balanced (modelled by `oidn_version`).
    pub fn oidn_name(&self, oidn_version: u32) -> &'static str {
        match self {
            DenoiserQuality::Fast if oidn_version >= 20300 => "OIDN_QUALITY_FAST",
            DenoiserQuality::Fast | DenoiserQuality::Balanced =>
                "OIDN_QUALITY_BALANCED",
            DenoiserQuality::High => "OIDN_QUALITY_HIGH",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilterDesc {
    pub filter_type: String,
    pub params: Vec<(String, String)>,
}
impl FilterDesc {
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
}

#[derive(Clone, Debug, Default)]
pub struct OidnDenoiserBase {
    pub has_device: bool,
    pub filter: Option<FilterDesc>,
    pub albedo_filter: Option<FilterDesc>,
    pub normal_filter: Option<FilterDesc>,
    pub quality: DenoiserQuality,
    pub is_configured: bool,
    pub configured_size: (i32, i32),
    pub custom_weights: Vec<u8>,
    pub use_pass_albedo: bool,
    pub use_pass_normal: bool,
    pub oidn_version: u32,
    pub error: Option<String>,
    pub released: Vec<&'static str>,
}
impl Default for DenoiserQuality { fn default() -> Self { DenoiserQuality::High } }

impl OidnDenoiserBase {
    pub fn new(oidn_version: u32) -> Self {
        Self { oidn_version, ..Default::default() }
    }
    /// New RT filter with quality, srgb=false and custom weights if loaded.
    pub fn new_filter(&mut self, create_ok: bool) -> Option<FilterDesc> {
        if !create_ok {
            self.error = Some("OIDN error: filter creation failed".to_string());
            return None;
        }
        let mut params = Vec::new();
        if self.oidn_version >= 20000 {
            params.push(("quality".to_string(),
                         self.quality.oidn_name(self.oidn_version).to_string()));
        }
        params.push(("srgb".to_string(), "false".to_string()));
        if !self.custom_weights.is_empty() {
            params.push(("weights".to_string(),
                         format!("{} bytes", self.custom_weights.len())));
        }
        Some(FilterDesc { filter_type: FILTER_TYPE.to_string(), params })
    }
    /// Create main (hdr) filter plus optional albedo/normal prefilters.
    pub fn create_filters(&mut self, quality: DenoiserQuality,
                          use_albedo: bool, use_normal: bool,
                          create_ok: bool) -> bool {
        self.quality = quality;
        let Some(mut main) = self.new_filter(create_ok) else { return false };
        main.params.push(("hdr".to_string(), "true".to_string()));
        self.filter = Some(main);
        if use_albedo {
            match self.new_filter(create_ok) {
                Some(f) => self.albedo_filter = Some(f),
                None => return false,
            }
        }
        if use_normal {
            match self.new_filter(create_ok) {
                Some(f) => self.normal_filter = Some(f),
                None => return false,
            }
        }
        self.use_pass_albedo = use_albedo;
        self.use_pass_normal = use_normal;
        self.is_configured = false; // created, needs configuration
        true
    }
    /// Custom weights come from the env-named file when set.
    pub fn load_custom_weights(&mut self, env_path: Option<&str>,
                               file_bytes: Option<Vec<u8>>) {
        let Some(_path) = env_path else { return };
        match file_bytes {
            Some(bytes) => self.custom_weights = bytes,
            None => {
                self.error =
                    Some("Failed to load custom OpenImageDenoise weights".into());
            }
        }
    }
    pub fn release_all_resources(&mut self) {
        if self.albedo_filter.take().is_some() { self.released.push("albedo_filter"); }
        if self.normal_filter.take().is_some() { self.released.push("normal_filter"); }
        if self.filter.take().is_some() { self.released.push("filter"); }
        if self.has_device {
            self.has_device = false;
            self.released.push("device");
        }
        self.is_configured = false;
        self.use_pass_albedo = false;
        self.use_pass_normal = false;
    }
    pub fn denoise_configure_if_needed(&mut self, width: i32, height: i32) -> bool {
        if self.is_configured && self.configured_size == (width, height) {
            return true;
        }
        self.configured_size = (width, height);
        self.is_configured = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filter_creation_and_release() {
        let mut b = OidnDenoiserBase::new(20300);
        b.has_device = true;
        b.load_custom_weights(Some("weights.bin"), Some(vec![1, 2, 3]));
        assert!(b.create_filters(DenoiserQuality::Fast, true, false, true));
        let main = b.filter.as_ref().unwrap();
        assert_eq!(main.param("quality"), Some("OIDN_QUALITY_FAST"));
        assert_eq!(main.param("srgb"), Some("false"));
        assert_eq!(main.param("hdr"), Some("true"));
        assert_eq!(main.param("weights"), Some("3 bytes"));
        assert!(b.albedo_filter.is_some() && b.normal_filter.is_none());
        assert!(!b.is_configured);
        assert!(b.denoise_configure_if_needed(64, 32));
        assert!(b.is_configured);
        b.release_all_resources();
        assert_eq!(b.released, ["albedo_filter", "filter", "device"]);
        assert!(!b.use_pass_albedo);
    }
    #[test]
    fn old_oidn_fast_falls_to_balanced() {
        assert_eq!(DenoiserQuality::Fast.oidn_name(20200), "OIDN_QUALITY_BALANCED");
        let mut b = OidnDenoiserBase::new(20300);
        assert!(!b.create_filters(DenoiserQuality::High, false, false, false));
        assert!(b.error.is_some());
        b.load_custom_weights(None, None); // no env: no-op
        assert!(b.custom_weights.is_empty());
    }
}
