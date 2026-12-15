// Rust mirror of `source/blender/editors/object/object_transform.cc`:
// clear/apply/origin/axis-target operator definitions and transform
// mathematics over stand-in object types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_transform.cc";
pub const ORIGINAL_LINES: u32 = 2469;
pub const STATUS: &str =
    "written-partial: DNA object/data application per type, depsgraph, multi-user isolation, modal axis-target raycast/UI and undo replaced by stand-ins";

#[derive(Clone, Copy, Debug)]
pub struct PropDef {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub default: &'static str,
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flags: &'static [&'static str],
    pub props: &'static [PropDef],
}
const REG_UNDO: &[&str] = &["OPTYPE_REGISTER", "OPTYPE_UNDO"];
const fn bp(name: &'static str, label: &'static str, default: &'static str) -> PropDef {
    PropDef { name, label, kind: "bool", default }
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Clear Location", idname: "OBJECT_OT_location_clear", description: "Clear the object's location", poll: "ED_operator_objectmode", flags: REG_UNDO,
        props: &[bp("clear_delta", "Clear Delta", "false")] },
    OperatorDef { name: "Clear Rotation", idname: "OBJECT_OT_rotation_clear", description: "Clear the object's rotation", poll: "ED_operator_objectmode", flags: REG_UNDO,
        props: &[bp("clear_delta", "Clear Delta", "false")] },
    OperatorDef { name: "Clear Scale", idname: "OBJECT_OT_scale_clear", description: "Clear the object's scale", poll: "ED_operator_objectmode", flags: REG_UNDO,
        props: &[bp("clear_delta", "Clear Delta", "false")] },
    OperatorDef { name: "Clear Origin", idname: "OBJECT_OT_origin_clear", description: "Clear the object's origin", poll: "ED_operator_objectmode", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Apply Visual Transform", idname: "OBJECT_OT_visual_transform_apply", description: "Apply the object's visual transformation to its data", poll: "ED_operator_scene_editable", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Apply Object Transform", idname: "OBJECT_OT_transform_apply", description: "Apply the object's transformation to its data", poll: "ED_operator_objectmode", flags: REG_UNDO,
        props: &[
            bp("location", "Location", "true"), bp("rotation", "Rotation", "true"),
            bp("scale", "Scale", "true"), bp("properties", "Apply Properties", "true"),
            bp("corrective_flip_normals", "Corrective Flip Normals", "true"),
            bp("isolate_users", "Isolate Multi User Data", "false"),
        ] },
    OperatorDef { name: "Apply Parent Inverse", idname: "OBJECT_OT_parent_inverse_apply", description: "Apply the object's parent inverse to its data", poll: "ED_operator_objectmode", flags: REG_UNDO, props: &[] },
    OperatorDef { name: "Set Origin", idname: "OBJECT_OT_origin_set", description: "Set the object's origin, by either moving the data, or set to center of data, or use 3D cursor", poll: "ED_operator_objectmode", flags: REG_UNDO,
        props: &[
            PropDef { name: "type", label: "Type", kind: "enum:GEOMETRY_ORIGIN,ORIGIN_GEOMETRY,ORIGIN_CURSOR,ORIGIN_CENTER_OF_MASS,ORIGIN_CENTER_OF_VOLUME", default: "GEOMETRY_ORIGIN" },
            PropDef { name: "center", label: "Center", kind: "enum:MEDIAN,BOUNDS", default: "MEDIAN" },
        ] },
    OperatorDef { name: "Look at Surface", idname: "OBJECT_OT_transform_axis_target", description: "Interactively point cameras and lights to the surface under the pointer (Ctrl to translate)", poll: "ED_operator_region_view3d_active",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_BLOCKING"], props: &[] },
];

/// Modal keymap items for the axis-target operator.
pub const AXIS_TARGET_MODAL_ITEMS: &[(&str, &str)] = &[
    ("CONFIRM", "Confirm"), ("CANCEL", "Cancel"),
    ("TRANSLATE_ENABLE", "Translate On"), ("TRANSLATE_DISABLE", "Translate Off"),
];

pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}
pub fn mat4_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}
pub fn mat4_translation(t: [f32; 3]) -> Mat4 {
    let mut m = IDENTITY;
    m[0][3] = t[0];
    m[1][3] = t[1];
    m[2][3] = t[2];
    m
}
pub fn mat4_scale(s: [f32; 3]) -> Mat4 {
    let mut m = IDENTITY;
    m[0][0] = s[0];
    m[1][1] = s[1];
    m[2][2] = s[2];
    m
}
/// XYZ Euler rotation matrix (Blender default order).
pub fn mat4_euler_xyz(e: [f32; 3]) -> Mat4 {
    let (sx, cx) = e[0].sin_cos();
    let (sy, cy) = e[1].sin_cos();
    let (sz, cz) = e[2].sin_cos();
    let rx: Mat4 = [[1.0, 0.0, 0.0, 0.0], [0.0, cx, -sx, 0.0], [0.0, sx, cx, 0.0], [0.0, 0.0, 0.0, 1.0]];
    let ry: Mat4 = [[cy, 0.0, sy, 0.0], [0.0, 1.0, 0.0, 0.0], [-sy, 0.0, cy, 0.0], [0.0, 0.0, 0.0, 1.0]];
    let rz: Mat4 = [[cz, -sz, 0.0, 0.0], [sz, cz, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
    mat4_mul(&rz, &mat4_mul(&ry, &rx))
}
pub fn mat4_invert_affine(m: &Mat4) -> Option<Mat4> {
    let (a, b, c) = (m[0][0], m[0][1], m[0][2]);
    let (d, e, f) = (m[1][0], m[1][1], m[1][2]);
    let (g, h, i) = (m[2][0], m[2][1], m[2][2]);
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let mut out = IDENTITY;
    out[0][0] = (e * i - f * h) * inv;
    out[0][1] = (c * h - b * i) * inv;
    out[0][2] = (b * f - c * e) * inv;
    out[1][0] = (f * g - d * i) * inv;
    out[1][1] = (a * i - c * g) * inv;
    out[1][2] = (c * d - a * f) * inv;
    out[2][0] = (d * h - e * g) * inv;
    out[2][1] = (b * g - a * h) * inv;
    out[2][2] = (a * e - b * d) * inv;
    let t = [m[0][3], m[1][3], m[2][3]];
    for r in 0..3 {
        out[r][3] = -(out[r][0] * t[0] + out[r][1] * t[1] + out[r][2] * t[2]);
    }
    Some(out)
}
pub fn mat4_determinant3(m: &Mat4) -> f32 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

#[derive(Clone, Debug, PartialEq)]
pub struct TransformObject {
    pub name: String,
    pub location: [f32; 3],
    pub rotation_euler: [f32; 3],
    pub scale: [f32; 3],
    pub delta_location: [f32; 3],
    pub delta_rotation: [f32; 3],
    pub delta_scale: [f32; 3],
    pub parent: Option<usize>,
    pub parent_inverse: Mat4,
    pub selected: bool,
    pub editable: bool,
    /// Data users > 1 means applying needs single-user isolation.
    pub data_users: usize,
    /// Geometry points in local space (stand-in for object data).
    pub points: Vec<[f32; 3]>,
    /// Whether face winding currently needs flipping for negative scale.
    pub normals_flipped: bool,
}
impl TransformObject {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(), location: [0.0; 3], rotation_euler: [0.0; 3],
            scale: [1.0; 3], delta_location: [0.0; 3], delta_rotation: [0.0; 3],
            delta_scale: [1.0; 3], parent: None, parent_inverse: IDENTITY,
            selected: false, editable: true, data_users: 1,
            points: Vec::new(), normals_flipped: false,
        }
    }
    /// Local matrix: delta composed with the base transform, as upstream.
    pub fn local_matrix(&self) -> Mat4 {
        let loc = [
            self.location[0] + self.delta_location[0],
            self.location[1] + self.delta_location[1],
            self.location[2] + self.delta_location[2],
        ];
        let rot = [
            self.rotation_euler[0] + self.delta_rotation[0],
            self.rotation_euler[1] + self.delta_rotation[1],
            self.rotation_euler[2] + self.delta_rotation[2],
        ];
        let scale = [
            self.scale[0] * self.delta_scale[0],
            self.scale[1] * self.delta_scale[1],
            self.scale[2] * self.delta_scale[2],
        ];
        mat4_mul(
            &mat4_translation(loc),
            &mat4_mul(&mat4_euler_xyz(rot), &mat4_scale(scale)),
        )
    }
}

/// World matrices for all objects (parent chain * parent_inverse * local).
pub fn world_matrices(objects: &[TransformObject]) -> Vec<Mat4> {
    fn resolve(objects: &[TransformObject], idx: usize, depth: usize) -> Mat4 {
        let ob = &objects[idx];
        let local = mat4_mul(&ob.parent_inverse, &ob.local_matrix());
        match ob.parent {
            Some(p) if depth < objects.len() => {
                mat4_mul(&resolve(objects, p, depth + 1), &local)
            }
            _ => local,
        }
    }
    (0..objects.len()).map(|i| resolve(objects, i, 0)).collect()
}

/// Sorted selected editable objects, parents before children
/// (`sorted_selected_editable_objects` / hierarchy append).
pub fn sorted_selected_editable(objects: &[TransformObject]) -> Vec<usize> {
    fn depth(objects: &[TransformObject], mut idx: usize) -> usize {
        let mut d = 0;
        while let Some(p) = objects[idx].parent {
            idx = p;
            d += 1;
            if d > objects.len() {
                break;
            }
        }
        d
    }
    let mut indices: Vec<usize> = objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.selected && o.editable)
        .map(|(i, _)| i)
        .collect();
    indices.sort_by_key(|&i| depth(objects, i));
    indices
}

// --- Clear operators -------------------------------------------------------
pub fn clear_location(ob: &mut TransformObject, clear_delta: bool) {
    ob.location = [0.0; 3];
    if clear_delta {
        ob.delta_location = [0.0; 3];
    }
}
pub fn clear_rotation(ob: &mut TransformObject, clear_delta: bool) {
    ob.rotation_euler = [0.0; 3];
    if clear_delta {
        ob.delta_rotation = [0.0; 3];
    }
}
pub fn clear_scale(ob: &mut TransformObject, clear_delta: bool) {
    ob.scale = [1.0; 3];
    if clear_delta {
        ob.delta_scale = [1.0; 3];
    }
}
/// Generic clear over the selected editable set; returns count changed.
/// Parented objects keep their parent-inverse (upstream `ignore_parent_tx`
/// only suppresses the parent contribution while clearing).
pub fn clear_transform_generic(
    objects: &mut [TransformObject],
    kind: ClearKind,
    clear_delta: bool,
) -> usize {
    let indices = sorted_selected_editable(objects);
    for &i in &indices {
        match kind {
            ClearKind::Location => clear_location(&mut objects[i], clear_delta),
            ClearKind::Rotation => clear_rotation(&mut objects[i], clear_delta),
            ClearKind::Scale => clear_scale(&mut objects[i], clear_delta),
        }
    }
    indices.len()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearKind {
    Location,
    Rotation,
    Scale,
}

/// `object_origin_clear_exec`: origin to world origin, geometry stays put
/// (points absorb the inverse world transform, transform reset).
pub fn origin_clear(objects: &mut [TransformObject]) -> usize {
    let worlds = world_matrices(objects);
    let indices = sorted_selected_editable(objects);
    for &i in &indices {
        let world = worlds[i];
        for p in &mut objects[i].points {
            *p = mat4_point(&world, *p);
        }
        objects[i].location = [0.0; 3];
        objects[i].rotation_euler = [0.0; 3];
        objects[i].scale = [1.0; 3];
        objects[i].parent_inverse = IDENTITY;
    }
    indices.len()
}

// --- Apply operators -------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApplyOptions {
    pub location: bool,
    pub rotation: bool,
    pub scale: bool,
    pub properties: bool,
    pub corrective_flip_normals: bool,
    pub isolate_users: bool,
}
impl Default for ApplyOptions {
    fn default() -> Self {
        Self {
            location: true, rotation: true, scale: true, properties: true,
            corrective_flip_normals: true, isolate_users: false,
        }
    }
}

/// Whether apply can proceed without making data single-user, and whether
/// it needs to (`apply_objects_internal_can_multiuser` / `_need_single_user`).
pub fn apply_need_single_user(ob: &TransformObject, options: &ApplyOptions) -> bool {
    ob.data_users > 1 && !options.isolate_users
}

/// Bake the chosen transform components into the points and reset them.
/// Children keep their world transform via parent-inverse compensation.
pub fn transform_apply(objects: &mut [TransformObject], options: ApplyOptions) -> usize {
    let indices = sorted_selected_editable(objects);
    let mut applied = 0;
    for &i in &indices {
        if apply_need_single_user(&objects[i], &options) {
            continue;
        }
        let ob = &objects[i];
        let loc = if options.location { ob.location } else { [0.0; 3] };
        let rot = if options.rotation { ob.rotation_euler } else { [0.0; 3] };
        let scale = if options.scale { ob.scale } else { [1.0; 3] };
        let bake = mat4_mul(
            &mat4_translation(loc),
            &mat4_mul(&mat4_euler_xyz(rot), &mat4_scale(scale)),
        );
        let flip = options.corrective_flip_normals && mat4_determinant3(&bake) < 0.0;
        // Children compensation matrix (inverse of what was baked).
        let compensation = mat4_invert_affine(&bake).unwrap_or(IDENTITY);
        for p in &mut objects[i].points {
            *p = mat4_point(&bake, *p);
        }
        if flip {
            objects[i].normals_flipped = !objects[i].normals_flipped;
        }
        if options.location {
            objects[i].location = [0.0; 3];
        }
        if options.rotation {
            objects[i].rotation_euler = [0.0; 3];
        }
        if options.scale {
            objects[i].scale = [1.0; 3];
        }
        if objects[i].data_users > 1 && options.isolate_users {
            objects[i].data_users = 1;
        }
        for child in objects.iter_mut() {
            if child.parent == Some(i) {
                child.parent_inverse = mat4_mul(&compensation, &child.parent_inverse);
            }
        }
        applied += 1;
    }
    applied
}

/// `visual_transform_apply_exec`: bake the full world matrix into data and
/// clear parent + transform (constraints/modifiers already evaluated).
pub fn visual_transform_apply(objects: &mut [TransformObject]) -> usize {
    let worlds = world_matrices(objects);
    let indices = sorted_selected_editable(objects);
    for &i in &indices {
        let world = worlds[i];
        for p in &mut objects[i].points {
            *p = mat4_point(&world, *p);
        }
        objects[i].location = [0.0; 3];
        objects[i].rotation_euler = [0.0; 3];
        objects[i].scale = [1.0; 3];
        objects[i].parent = None;
        objects[i].parent_inverse = IDENTITY;
    }
    indices.len()
}

/// `object_parent_inverse_apply_exec`: bake parent-inverse into data.
pub fn parent_inverse_apply(objects: &mut [TransformObject]) -> usize {
    let indices = sorted_selected_editable(objects);
    let mut count = 0;
    for &i in &indices {
        if objects[i].parent.is_none() {
            continue;
        }
        let inv = objects[i].parent_inverse;
        for p in &mut objects[i].points {
            *p = mat4_point(&inv, *p);
        }
        objects[i].parent_inverse = IDENTITY;
        count += 1;
    }
    count
}

// --- Origin set ------------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OriginSetType {
    GeometryToOrigin,
    OriginToGeometry,
    OriginToCursor,
    OriginToCenterOfMassSurface,
    OriginToCenterOfMassVolume,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenterType {
    Median,
    Bounds,
}

pub fn arithmetic_mean(points: &[[f32; 3]]) -> Option<[f32; 3]> {
    if points.is_empty() {
        return None;
    }
    let mut sum = [0.0; 3];
    for p in points {
        for axis in 0..3 {
            sum[axis] += p[axis];
        }
    }
    let n = points.len() as f32;
    Some([sum[0] / n, sum[1] / n, sum[2] / n])
}
pub fn bounds_center(points: &[[f32; 3]]) -> Option<[f32; 3]> {
    let first = points.first()?;
    let (mut min, mut max) = (*first, *first);
    for p in points {
        for axis in 0..3 {
            min[axis] = min[axis].min(p[axis]);
            max[axis] = max[axis].max(p[axis]);
        }
    }
    Some([
        (min[0] + max[0]) * 0.5,
        (min[1] + max[1]) * 0.5,
        (min[2] + max[2]) * 0.5,
    ])
}

/// Move one object's origin to `new_origin_world`, shifting local points
/// so world geometry does not move. Assumes no parent rotation/scale
/// beyond what the world matrix carries (stand-in simplification).
fn move_origin(ob: &mut TransformObject, world: &Mat4, new_origin_world: [f32; 3]) {
    let Some(inv_world) = mat4_invert_affine(world) else { return };
    let new_origin_local = mat4_point(&inv_world, new_origin_world);
    for p in &mut ob.points {
        for axis in 0..3 {
            p[axis] -= new_origin_local[axis];
        }
    }
    // Location shifts by the world-space delta of the origin.
    let old_origin = [world[0][3], world[1][3], world[2][3]];
    for axis in 0..3 {
        ob.location[axis] += new_origin_world[axis] - old_origin[axis];
    }
}

/// `object_origin_set_exec` over selected editable objects.
/// `face_centers`/`face_areas` feed the surface center of mass;
/// `volume_centroid` the volume variant (computed by caller stand-in).
pub fn origin_set(
    objects: &mut [TransformObject],
    kind: OriginSetType,
    center: CenterType,
    cursor: [f32; 3],
    face_centers: &[[f32; 3]],
    face_areas: &[f32],
    volume_centroid: Option<[f32; 3]>,
) -> usize {
    let worlds = world_matrices(objects);
    let indices = sorted_selected_editable(objects);
    let mut count = 0;
    for &i in &indices {
        let world = worlds[i];
        let world_points: Vec<[f32; 3]> =
            objects[i].points.iter().map(|p| mat4_point(&world, *p)).collect();
        match kind {
            OriginSetType::GeometryToOrigin => {
                // Move geometry so its center sits at the origin; the
                // object transform itself is untouched.
                let c = match center {
                    CenterType::Median => arithmetic_mean(&objects[i].points),
                    CenterType::Bounds => bounds_center(&objects[i].points),
                };
                if let Some(c) = c {
                    for p in &mut objects[i].points {
                        for axis in 0..3 {
                            p[axis] -= c[axis];
                        }
                    }
                    count += 1;
                }
            }
            OriginSetType::OriginToGeometry => {
                let c = match center {
                    CenterType::Median => arithmetic_mean(&world_points),
                    CenterType::Bounds => bounds_center(&world_points),
                };
                if let Some(c) = c {
                    move_origin(&mut objects[i], &world, c);
                    count += 1;
                }
            }
            OriginSetType::OriginToCursor => {
                move_origin(&mut objects[i], &world, cursor);
                count += 1;
            }
            OriginSetType::OriginToCenterOfMassSurface => {
                let total: f32 = face_areas.iter().sum();
                if total > 0.0 && face_centers.len() == face_areas.len() {
                    let mut c = [0.0; 3];
                    for (fc, area) in face_centers.iter().zip(face_areas) {
                        let w = mat4_point(&world, *fc);
                        for axis in 0..3 {
                            c[axis] += w[axis] * area;
                        }
                    }
                    for axis in 0..3 {
                        c[axis] /= total;
                    }
                    move_origin(&mut objects[i], &world, c);
                    count += 1;
                }
            }
            OriginSetType::OriginToCenterOfMassVolume => {
                if let Some(c) = volume_centroid {
                    let w = mat4_point(&world, c);
                    move_origin(&mut objects[i], &world, w);
                    count += 1;
                }
            }
        }
    }
    count
}

// --- Axis target (Look at Surface) -----------------------------------------
fn normalize(v: [f32; 3]) -> Option<[f32; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len < 1e-9 {
        None
    } else {
        Some([v[0] / len, v[1] / len, v[2] / len])
    }
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Orientation matrix pointing the object's -Z (camera/light axis) from
/// `location` toward `target`, keeping world Z as up where possible
/// (`object_orient_to_location` core).
pub fn orient_to_location(location: [f32; 3], target: [f32; 3]) -> Option<Mat4> {
    let forward = normalize([
        target[0] - location[0],
        target[1] - location[1],
        target[2] - location[2],
    ])?;
    // Object +Z points away from the target.
    let z_axis = [-forward[0], -forward[1], -forward[2]];
    let up_hint = if z_axis[2].abs() > 0.99 { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let x_axis = normalize(cross(up_hint, z_axis))?;
    let y_axis = cross(z_axis, x_axis);
    let mut m = IDENTITY;
    for row in 0..3 {
        m[row][0] = x_axis[row];
        m[row][1] = y_axis[row];
        m[row][2] = z_axis[row];
        m[row][3] = location[row];
    }
    Some(m)
}

/// Depth-sorted target candidates for the modal operator: nearest hit
/// first (`object_transform_axis_target_calc_depth_init` stand-in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisTargetHit {
    pub object: usize,
    pub location: [f32; 3],
    pub normal: [f32; 3],
    pub depth: f32,
}
pub fn sort_axis_target_hits(hits: &mut [AxisTargetHit]) {
    hits.sort_by(|a, b| a.depth.total_cmp(&b.depth));
}
/// Cameras/lights (and empties) are compatible targets to orient.
pub fn is_axis_target_compatible(kind: &str) -> bool {
    matches!(kind, "CAMERA" | "LIGHT" | "EMPTY")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cube() -> TransformObject {
        let mut ob = TransformObject::new("Cube");
        ob.selected = true;
        ob.points = vec![[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]];
        ob
    }
    #[test]
    fn clear_ops() {
        let mut objects = vec![cube()];
        objects[0].location = [1.0, 2.0, 3.0];
        objects[0].delta_location = [0.5; 3];
        assert_eq!(clear_transform_generic(&mut objects, ClearKind::Location, false), 1);
        assert_eq!(objects[0].location, [0.0; 3]);
        assert_eq!(objects[0].delta_location, [0.5; 3]);
    }
    #[test]
    fn apply_scale_and_flip_normals() {
        let mut objects = vec![cube()];
        objects[0].scale = [-2.0, 1.0, 1.0];
        let opts = ApplyOptions { location: false, rotation: false, ..Default::default() };
        assert_eq!(transform_apply(&mut objects, opts), 1);
        assert_eq!(objects[0].points[0], [-2.0, 0.0, 0.0]);
        assert_eq!(objects[0].scale, [1.0; 3]);
        assert!(objects[0].normals_flipped);
    }
    #[test]
    fn apply_skips_multiuser_without_isolation() {
        let mut objects = vec![cube()];
        objects[0].data_users = 2;
        objects[0].scale = [2.0; 3];
        assert_eq!(transform_apply(&mut objects, ApplyOptions::default()), 0);
        let opts = ApplyOptions { isolate_users: true, ..Default::default() };
        assert_eq!(transform_apply(&mut objects, opts), 1);
        assert_eq!(objects[0].data_users, 1);
    }
    #[test]
    fn origin_to_geometry_and_cursor() {
        let mut objects = vec![cube()];
        objects[0].location = [10.0, 0.0, 0.0];
        assert_eq!(
            origin_set(&mut objects, OriginSetType::OriginToGeometry, CenterType::Median,
                       [0.0; 3], &[], &[], None),
            1
        );
        // Points were symmetric, so origin stays at x=10, points unchanged.
        assert_eq!(objects[0].location[0], 10.0);
        assert_eq!(
            origin_set(&mut objects, OriginSetType::OriginToCursor, CenterType::Median,
                       [12.0, 0.0, 0.0], &[], &[], None),
            1
        );
        assert_eq!(objects[0].location[0], 12.0);
        assert_eq!(objects[0].points[0][0], -1.0);
    }
    #[test]
    fn geometry_to_origin() {
        let mut objects = vec![cube()];
        objects[0].points = vec![[2.0, 0.0, 0.0], [4.0, 0.0, 0.0]];
        origin_set(&mut objects, OriginSetType::GeometryToOrigin, CenterType::Bounds,
                   [0.0; 3], &[], &[], None);
        assert_eq!(objects[0].points, vec![[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]]);
    }
    #[test]
    fn orient_points_minus_z_at_target() {
        let m = orient_to_location([0.0; 3], [0.0, 0.0, -5.0]).unwrap();
        // +Z column should be +Z world (looking down -Z already).
        assert!((m[2][2] - 1.0).abs() < 1e-6);
        let m2 = orient_to_location([0.0; 3], [5.0, 0.0, 0.0]).unwrap();
        assert!((m2[0][2] + 1.0).abs() < 1e-6);
    }
    #[test]
    fn parent_inverse_apply() {
        let mut parent = TransformObject::new("P");
        parent.selected = false;
        let mut child = cube();
        child.parent = Some(0);
        child.parent_inverse = mat4_translation([0.0, 3.0, 0.0]);
        let mut objects = vec![parent, child];
        assert_eq!(super::parent_inverse_apply(&mut objects), 1);
        assert_eq!(objects[1].points[0], [1.0, 3.0, 0.0]);
    }
}
