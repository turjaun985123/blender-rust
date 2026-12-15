//! Keyframe value/tangent holder for one animation target.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/keyframes.py";
pub const ORIGINAL_LINES: u32 = 139;
pub const STATUS: &str = "written";

/// Component count for a Blender data-path target; `None` for
/// material/node-tree/light targets whose length comes from the value.
pub fn target_len(target: &str, id_type: &str, morph_len: usize) -> Option<usize> {
    match target {
        "delta_location" | "delta_rotation_euler" | "location" | "rotation_euler" | "scale" => Some(3),
        "delta_rotation_quaternion" | "rotation_axis_angle" | "rotation_quaternion" => Some(4),
        "value" => Some(morph_len),
        _ if matches!(id_type, "MATERIAL" | "NODETREE" | "LIGHT") => None,
        _ => Some(1),
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Keyframe {
    pub frame: f64, pub fps: f64, pub seconds: f64,
    pub target: String, pub id_type: String,
    indices: Vec<usize>, morph_len: usize,
    value: Option<Vec<f64>>, in_tangent: Option<Vec<f64>>, out_tangent: Option<Vec<f64>>,
}
impl Keyframe {
    /// `channels` holds (data_path, array_index) per F-curve, `None` for
    /// unanimated shape keys. `bake_channel` overrides the derived target.
    pub fn new(channels: &[Option<(&str, usize)>], frame: f64, fps: f64, bake_channel: Option<&str>) -> Self {
        let mut morph_len = 0; let target: String; let mut indices: Vec<usize> = Vec::new();
        if let Some(bake) = bake_channel {
            if bake == "value" { morph_len = channels.len(); }
            target = bake.to_string();
            let n = target_len(&target, "", morph_len).unwrap_or(0);
            indices = (0..n).collect();
        } else if channels.iter().any(|c| c.is_some()) {
            let first = channels.iter().flatten().next().unwrap();
            target = first.0.rsplit('.').next().unwrap_or(first.0).to_string();
            if target != "value" {
                indices = channels.iter().map(|c| c.map(|x| x.1).unwrap_or(0)).collect();
            } else {
                indices = channels.iter().enumerate().filter(|(_, c)| c.is_some()).map(|(i, _)| i).collect();
                morph_len = channels.len();
            }
        } else {
            target = "value".into(); morph_len = channels.len();
            indices = (0..morph_len).collect();
        }
        Self { frame, fps, seconds: if fps != 0.0 { frame / fps } else { 0.0 },
            target, id_type: String::new(), indices, morph_len,
            value: None, in_tangent: None, out_tangent: None }
    }
    pub fn set_id_type(&mut self, id_type: &str) { self.id_type = id_type.into(); }
    pub fn get_target_len(&self) -> Option<usize> { target_len(&self.target, &self.id_type, self.morph_len) }
    fn set_indexed(&self, value: &[f64]) -> Vec<f64> {
        let n = self.get_target_len().unwrap_or(value.len());
        let mut r = vec![0.0; n];
        for (i, v) in self.indices.iter().zip(value) { if *i < n { r[*i] = *v; } }
        r
    }
    pub fn get_indices(&self) -> &[usize] { &self.indices }
    pub fn set_value_index(&mut self, idx: usize, val: f64) { if let Some(v) = &mut self.value { v[idx] = val; } }
    pub fn set_value_index_in(&mut self, idx: usize, val: f64) { if let Some(v) = &mut self.in_tangent { v[idx] = val; } }
    pub fn set_value_index_out(&mut self, idx: usize, val: f64) { if let Some(v) = &mut self.out_tangent { v[idx] = val; } }
    pub fn set_first_tangent(&mut self) { self.in_tangent = self.value.clone(); }
    pub fn set_last_tangent(&mut self) { self.out_tangent = self.value.clone(); }
    pub fn value(&self) -> Option<&[f64]> { self.value.as_deref() }
    pub fn set_value(&mut self, v: &[f64]) { self.value = Some(self.set_indexed(v)); }
    pub fn set_value_total(&mut self, v: Vec<f64>) { self.value = Some(v); }
    pub fn in_tangent(&self) -> Option<&[f64]> { self.in_tangent.as_deref() }
    pub fn set_in_tangent(&mut self, v: &[f64]) { self.in_tangent = Some(self.set_indexed(v)); }
    pub fn out_tangent(&self) -> Option<&[f64]> { self.out_tangent.as_deref() }
    pub fn set_out_tangent(&mut self, v: &[f64]) { self.out_tangent = Some(self.set_indexed(v)); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn morph_indices_skip_unanimated() {
        let k = Keyframe::new(&[Some(("key_blocks[\"a\"].value",0)), None, Some(("key_blocks[\"c\"].value",0))], 24.0, 24.0, None);
        assert_eq!(k.seconds, 1.0); assert_eq!(k.get_indices(), &[0,2]); assert_eq!(k.get_target_len(), Some(3));
    }
    #[test] fn indexed_value_zero_fills() {
        let mut k = Keyframe::new(&[Some(("location",1))], 0.0, 30.0, None);
        k.set_value(&[5.0]); assert_eq!(k.value(), Some(&[0.0,5.0,0.0][..]));
    }
}

