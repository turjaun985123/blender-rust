//! Rust port of `intern/cycles/hydra/output_driver.cpp`: copying finished
//! render tiles into the bound Hydra AOV buffers, with a direct-map fast
//! path when tile and buffer geometry/format line up.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/output_driver.cpp";
pub const ORIGINAL_LINES: u32 = 81;
pub const STATUS: &str = "written-partial: session/AOV binding and render-buffer objects are stand-ins recording writes";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HdFormat {
    Invalid, UNorm8, SNorm8, Float16, Float32, Float32Vec2, Float32Vec3,
    Float32Vec4, Int32,
}
impl HdFormat {
    pub fn components(&self) -> usize {
        match self {
            HdFormat::Invalid => 0,
            HdFormat::Float32Vec2 => 2, HdFormat::Float32Vec3 => 3,
            HdFormat::Float32Vec4 => 4, _ => 1,
        }
    }
    pub fn is_float32_family(&self) -> bool {
        matches!(self, HdFormat::Float32 | HdFormat::Float32Vec2
            | HdFormat::Float32Vec3 | HdFormat::Float32Vec4)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub offset: (i32, i32),
    pub size: (i32, i32),
    /// Pass pixels by AOV name; missing name models a failed lookup.
    pub passes: Vec<(String, Vec<f32>)>,
}
impl Tile {
    pub fn pass_pixels(&self, name: &str, channels: usize) -> Option<Vec<f32>> {
        let (_, px) = self.passes.iter().find(|(n, _)| n == name)?;
        let need = channels * (self.size.0.max(0) as usize) * (self.size.1.max(0) as usize);
        if px.len() < need { return None; }
        Some(px[..need].to_vec())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AovBuffer {
    pub name: String,
    pub format: HdFormat,
    pub width: u32,
    pub height: u32,
    pub resource_used: bool,
    pub converged: bool,
    pub writes: Vec<WriteRecord>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct WriteRecord {
    pub direct_map: bool,
    pub offset: (i32, i32),
    pub size: (i32, i32),
    pub channels: usize,
    pub is_id: bool,
    pub pixels: Vec<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesOutputDriver {
    pub display_aov: Option<String>,
    pub errors: Vec<String>,
}
impl HdCyclesOutputDriver {
    pub fn new(display_aov: Option<String>) -> Self {
        Self { display_aov, errors: Vec::new() }
    }
    /// Final tile: update pixels, then mark every buffer converged.
    pub fn write_render_tile(&mut self, tile: &Tile, buffers: &mut [AovBuffer]) {
        self.update_render_tile(tile, buffers);
        for b in buffers.iter_mut() { b.converged = true; }
    }
    pub fn update_render_tile(&mut self, tile: &Tile, buffers: &mut [AovBuffer]) -> bool {
        for buffer in buffers.iter_mut() {
            // Display AOV with a live GPU resource is fed by the display
            // driver instead; do not double-write it here.
            if self.display_aov.as_deref() == Some(buffer.name.as_str())
                && buffer.resource_used {
                continue;
            }
            if buffer.format == HdFormat::Invalid { continue; }
            let channels = buffer.format.components();
            let direct = tile.offset == (0, 0)
                && tile.size.0.max(0) as u32 == buffer.width
                && tile.size.1.max(0) as u32 == buffer.height
                && buffer.format.is_float32_family();
            match tile.pass_pixels(&buffer.name, channels) {
                Some(pixels) => {
                    let is_id = matches!(buffer.name.as_str(),
                                         "primId" | "elementId" | "instanceId");
                    buffer.writes.push(WriteRecord {
                        direct_map: direct, offset: tile.offset, size: tile.size,
                        channels, is_id, pixels,
                    });
                }
                None => {
                    // elementId is a standard AOV that is not implemented;
                    // missing it is not an error.
                    if buffer.name != "elementId" {
                        self.errors.push(format!(
                            "Could not find pass for AOV '{}'", buffer.name));
                    }
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn buffer(name: &str, format: HdFormat) -> AovBuffer {
        AovBuffer { name: name.into(), format, width: 2, height: 1,
                    resource_used: false, converged: false, writes: Vec::new() }
    }
    #[test]
    fn direct_map_and_convergence() {
        let tile = Tile { offset: (0, 0), size: (2, 1),
            passes: vec![("color".into(), vec![1.0; 8])] };
        let mut buffers = vec![buffer("color", HdFormat::Float32Vec4),
                               buffer("elementId", HdFormat::Int32)];
        let mut d = HdCyclesOutputDriver::new(None);
        d.write_render_tile(&tile, &mut buffers);
        assert!(buffers[0].writes[0].direct_map);
        assert!(buffers.iter().all(|b| b.converged));
        assert!(d.errors.is_empty()); // elementId miss is silent
    }
    #[test]
    fn display_resource_skips_and_missing_pass_errors() {
        let tile = Tile { offset: (1, 0), size: (1, 1), passes: Vec::new() };
        let mut color = buffer("color", HdFormat::Float32Vec4);
        color.resource_used = true;
        let mut buffers = vec![color, buffer("depth", HdFormat::Float32)];
        let mut d = HdCyclesOutputDriver::new(Some("color".into()));
        assert!(d.update_render_tile(&tile, &mut buffers));
        assert!(buffers[0].writes.is_empty());
        assert_eq!(d.errors.len(), 1);
    }
}
