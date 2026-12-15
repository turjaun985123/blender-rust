//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/trace.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/trace.cc";
pub const ORIGINAL_LINES: u32 = 547;
pub const STATUS: &str = "written-partial: job/object/material/image-sequence handling and potrace are stand-ins; operator properties and transform implemented";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }
impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
    pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
    pub fn length(self)->f32{(self.x*self.x+self.y*self.y).sqrt()}
    pub fn distance(self,o:Self)->f32{self.sub(o).length()}
    pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y}
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
    pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
    pub fn length(self)->f32{(self.x*self.x+self.y*self.y+self.z*self.z).sqrt()}
}
pub const GRAIN_SIZE: usize = 4096;
/// Screen delta -> layer-space delta stand-in (identity in XY).
pub fn project_delta(delta: Vec2) -> Vec3 { Vec3::new(delta.x, delta.y, 0.0) }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color4 { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }
impl Color4 {
    pub fn new(r:f32,g:f32,b:f32,a:f32)->Self{Self{r,g,b,a}}
    pub fn interpolate(self, o: Self, f: f32) -> Self {
        Self::new(self.r+(o.r-self.r)*f, self.g+(o.g-self.g)*f,
                  self.b+(o.b-self.b)*f, self.a+(o.a-self.a)*f)
    }
    pub fn premultiply(self) -> Self {
        Self::new(self.r*self.a, self.g*self.a, self.b*self.a, self.a)
    }
    pub fn unpremultiply(self) -> Self {
        if self.a > 0.0 { Self::new(self.r/self.a, self.g/self.a, self.b/self.a, self.a) }
        else { self }
    }
}
pub const FILL_GRAIN_SIZE: usize = 1024;

pub const OPERATOR_IDNAME: &str = "GREASE_PENCIL_OT_trace_image";
pub const OPERATOR_NAME: &str = "Trace Image to Grease Pencil";
pub const OPERATOR_DESCRIPTION: &str = "Extract Grease Pencil strokes from image";
pub const DEFAULT_THRESHOLD: f32 = 0.5;
pub const FRAME_NUMBER_MAX: i32 = 9999;
pub const DIALOG_WIDTH: i32 = 250;
pub const JOB_TIMER_SECONDS: f64 = 0.1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum TargetObjectMode { New = 0, Selected = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum TraceMode { Single = 0, Sequence = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum TurnPolicy { Foreground=0, Background=1, Left=2, Right=3,
                      Minority=4, Majority=5, Random=6 }
pub const TURN_POLICY_ITEMS: &[(TurnPolicy, &str, &str)] = &[
    (TurnPolicy::Foreground, "FOREGROUND", "Foreground"),
    (TurnPolicy::Background, "BACKGROUND", "Background"),
    (TurnPolicy::Left, "LEFT", "Left"),
    (TurnPolicy::Right, "RIGHT", "Right"),
    (TurnPolicy::Minority, "MINORITY", "Minority"),
    (TurnPolicy::Majority, "MAJORITY", "Majority"),
    (TurnPolicy::Random, "RANDOM", "Random"),
];
#[derive(Clone, Debug, PartialEq)]
pub struct TraceProperties {
    pub target: TargetObjectMode, pub threshold: f32,
    pub turn_policy: TurnPolicy, pub mode: TraceMode,
    pub use_current_frame: bool, pub frame_number: i32,
}
impl Default for TraceProperties {
    fn default() -> Self { Self { target: TargetObjectMode::New,
        threshold: DEFAULT_THRESHOLD, turn_policy: TurnPolicy::Minority,
        mode: TraceMode::Single, use_current_frame: true, frame_number: 0 } }
}
impl TraceProperties {
    pub fn clamped(mut self) -> Self {
        self.threshold = self.threshold.clamp(0.0, 1.0);
        self.frame_number = self.frame_number.clamp(0, FRAME_NUMBER_MAX);
        self
    }
}
/// Foreground test: average rgb * alpha <= threshold (upstream).
pub fn is_foreground(color: Color4, threshold: f32) -> bool {
    (color.r + color.g + color.b) / 3.0 * color.a <= threshold
}
/// Pixel -> object transform as (scale, offset): aspect-preserving image
/// plane of size empty_drawsize, offset by image offset, pixel centre 0.5.
pub fn pixel_to_object_transform(image_size: (i32, i32), empty_drawsize: f32,
                                 image_offset: Vec2) -> (Vec2, Vec2) {
    let (w, h) = (image_size.0.max(1) as f32, image_size.1.max(1) as f32);
    let aspect = if w > h { Vec2::new(1.0, h / w) } else { Vec2::new(w / h, 1.0) };
    let scale = Vec2::new(aspect.x * empty_drawsize / w,
                          aspect.y * empty_drawsize / h);
    // Centre the plane on the image offset.
    let offset = Vec2::new(image_offset.x - aspect.x * empty_drawsize * 0.5,
                           image_offset.y - aspect.y * empty_drawsize * 0.5);
    (scale, offset)
}
pub fn pixel_to_object(pixel: Vec2, scale: Vec2, offset: Vec2) -> Vec3 {
    Vec3::new(offset.x + (pixel.x + 0.5) * scale.x,
              offset.y + (pixel.y + 0.5) * scale.y, 0.0)
}
/// Ensure material by name; new materials get black stroke+fill.
pub fn ensure_material(materials: &mut Vec<(String, [f32;4], [f32;4])>, name: &str) -> usize {
    if let Some(i) = materials.iter().position(|(n, _, _)| n == name) { return i; }
    materials.push((name.to_string(), [0.0,0.0,0.0,1.0], [0.0,0.0,0.0,1.0]));
    materials.len() - 1
}
#[derive(Clone, Debug, Default)]
pub struct TraceJob {
    pub props: TraceProperties, pub frame_target: i32,
    pub material_index: i32, pub success: bool, pub was_canceled: bool,
    pub was_ob_created: bool, pub progress: f32,
}
impl TraceJob {
    /// Frame to trace for single mode: explicit frame if in range else init.
    pub fn single_frame(&self, image_frames: i32) -> i32 {
        let init = if self.props.use_current_frame { self.frame_target.max(0) } else { 0 };
        if self.props.frame_number == 0 || self.props.frame_number > image_frames {
            init
        } else { self.props.frame_number }
    }
    pub fn sequence_frames(&self, image_frames: i32) -> Vec<i32> {
        let init = if self.props.use_current_frame { self.frame_target.max(0) } else { 0 };
        (init..=image_frames).collect()
    }
    pub fn progress_for(&self, frame: i32, image_frames: i32) -> f32 {
        if image_frames <= 0 { 1.0 } else { frame as f32 / image_frames as f32 }
    }
    /// Traced curves share one fill (fill_id 1) and hide their strokes.
    pub fn curve_attributes(&self, curve_count: usize)
        -> (Vec<i32>, Vec<i32>, Vec<bool>) {
        (vec![self.material_index; curve_count], vec![1; curve_count],
         vec![true; curve_count])
    }
}
pub fn trace_image_poll(has_active_object: bool, is_image_empty: bool,
                        has_image: bool) -> bool {
    has_active_object && is_image_empty && has_image
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn props_and_foreground() {
        let p = TraceProperties::default();
        assert_eq!(p.threshold, 0.5);
        assert!(is_foreground(Color4::new(0.0,0.0,0.0,1.0), 0.5));
        assert!(!is_foreground(Color4::new(1.0,1.0,1.0,1.0), 0.5));
        let (scale, offset) = pixel_to_object_transform((100, 50), 2.0, Vec2::default());
        assert!((scale.x - 0.02).abs() < 1e-6);
        assert_eq!(offset.x, -1.0);
        let mut mats = Vec::new();
        assert_eq!(ensure_material(&mut mats, "Material"), 0);
        assert_eq!(ensure_material(&mut mats, "Material"), 0);
    } }
