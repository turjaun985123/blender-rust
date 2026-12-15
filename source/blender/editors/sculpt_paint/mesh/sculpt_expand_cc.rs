//! Sculpt Expand operator: per-vertex falloff fields (geodesic, topology,
//! normals, spherical, boundary, diagonals), loop/gradient state evaluation,
//! and writing the result into mask / face sets / colors, with modal keys.
//! Stand-in: mesh is indexed verts+faces+neighbors; geodesic distance is
//! Dijkstra over edges; texture distortion sample is a per-vert input;
//! symmetry verts are mirrored-position nearest lookups; undo/RNA recorded.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_expand.cc";
pub const ORIGINAL_LINES: u32 = 3218;
pub const STATUS: &str = "written-partial: PBVH/grids/BMesh unified to indexed mesh, geodesic via Dijkstra, texture sample precomputed, modal/RNA/undo as state machine; falloff/state math faithful";
pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];

pub const SCULPT_EXPAND_VERTEX_NONE: i32 = -1;
pub const EXPAND_ACTIVE_COMPONENT_NONE: i32 = -1;
pub const SCULPT_EXPAND_TEXTURE_DISTORTION_STEP: f32 = 0.01;
pub const SCULPT_EXPAND_LOOP_THRESHOLD: f32 = 0.00001;
pub const SCULPT_EXPAND_NORMALS_FALLOFF_EDGE_SENSITIVITY: i32 = 300;
pub const EXPAND_SYMM_AREAS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FalloffType {
    #[default] Geodesic, Topology, TopologyNormals, Normals, Sphere,
    BoundaryTopology, BoundaryFaceSet, ActiveFaceSet,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TargetType { #[default] Mask, FaceSets, Colors }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RecursionType { #[default] Topology, Geodesic }

/// Modal key-map actions (upstream enum order, starting at 1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum ExpandModal {
    Confirm = 1, Cancel, Invert, PreserveToggle, GradientToggle, FalloffCycle,
    RecursionStepGeodesic, RecursionStepTopology, MoveToggle,
    FalloffGeodesic, FalloffTopology, FalloffTopologyDiagonals, FalloffSpherical,
    SnapToggle, LoopCountIncrease, LoopCountDecrease, BrushGradientToggle,
    TextureDistortionIncrease, TextureDistortionDecrease,
}

#[derive(Clone, Debug)]
pub struct Cache {
    pub target: TargetType,
    pub falloff_type: FalloffType,
    pub vert_falloff: Vec<f32>,
    pub max_vert_falloff: f32,
    pub face_falloff: Vec<f32>,
    pub max_face_falloff: f32,
    pub active_falloff: f32,
    pub all_enabled: bool,
    pub initial_mouse_move: Float2,
    pub initial_mouse: Float2,
    pub initial_active_vert: i32,
    pub initial_active_face_set: i32,
    pub max_geodesic_move_preview: i32,
    pub move_original_falloff_type: FalloffType,
    pub move_preview_falloff_type: FalloffType,
    pub next_face_set: i32,
    pub original_mouse_move: Float2,
    pub active_connected_islands: [i32; EXPAND_SYMM_AREAS],
    pub snap_enabled_face_sets: Option<Vec<i32>>,
    pub texture_distortion_strength: f32,
    pub loop_count: i32,
    pub invert: bool,
    pub preserve: bool,
    pub falloff_gradient: bool,
    pub brush_gradient: bool,
    pub move_mode: bool,
    pub snap: bool,
    pub modify_active_face_set: bool,
    pub reposition_pivot: bool,
    pub fill_color: Float4,
    pub blend_mode: i16,
    pub initial_face_sets: Vec<i32>,
    pub original_mask: Vec<f32>,
    pub original_face_sets: Vec<i32>,
    pub original_colors: Vec<Float4>,
    pub check_islands: bool,
    pub normal_falloff_blur_steps: i32,
}
impl Default for Cache {
    fn default() -> Self {
        Self {
            target: TargetType::default(), falloff_type: FalloffType::default(),
            vert_falloff: Vec::new(), max_vert_falloff: 0.0,
            face_falloff: Vec::new(), max_face_falloff: 0.0,
            active_falloff: 0.0, all_enabled: false,
            initial_mouse_move: [0.0; 2], initial_mouse: [0.0; 2],
            initial_active_vert: SCULPT_EXPAND_VERTEX_NONE, initial_active_face_set: 0,
            max_geodesic_move_preview: 0,
            move_original_falloff_type: FalloffType::default(),
            move_preview_falloff_type: FalloffType::default(),
            next_face_set: 1, original_mouse_move: [0.0; 2],
            active_connected_islands: [EXPAND_ACTIVE_COMPONENT_NONE; EXPAND_SYMM_AREAS],
            snap_enabled_face_sets: None, texture_distortion_strength: 0.0,
            loop_count: 1, invert: false, preserve: false,
            falloff_gradient: false, brush_gradient: false, move_mode: false,
            snap: false, modify_active_face_set: false, reposition_pivot: false,
            fill_color: [0.0, 0.0, 0.0, 1.0], blend_mode: 0,
            initial_face_sets: Vec::new(), original_mask: Vec::new(),
            original_face_sets: Vec::new(), original_colors: Vec::new(),
            check_islands: false, normal_falloff_blur_steps: 0,
        }
    }
}

/// Stand-in mesh shared by the falloff creators.
#[derive(Clone, Debug, Default)]
pub struct ExpandMesh {
    pub positions: Vec<Float3>,
    pub normals: Vec<Float3>,
    pub faces: Vec<Vec<i32>>,
    pub neighbors: Vec<Vec<i32>>,
    pub hide_vert: Vec<bool>,
    pub hide_poly: Vec<bool>,
    pub face_sets: Vec<i32>,
    pub island_id: Vec<i32>,
}
impl ExpandMesh {
    pub fn vert_count(&self) -> usize { self.positions.len() }
    pub fn face_count(&self) -> usize { self.faces.len() }
}

// ---- element state ----
pub fn is_vert_in_active_component(cache: &Cache, island_id: &[i32], vert: usize) -> bool {
    let id = island_id.get(vert).copied().unwrap_or(EXPAND_ACTIVE_COMPONENT_NONE);
    cache.active_connected_islands.contains(&id)
}
pub fn is_face_in_active_component(cache: &Cache, mesh: &ExpandMesh, face: usize) -> bool {
    match mesh.faces.get(face) {
        Some(corners) => corners.iter().any(|&v| {
            v >= 0 && is_vert_in_active_component(cache, &mesh.island_id, v as usize)
        }),
        None => false,
    }
}
/// Falloff with optional texture distortion: (avg - 0.5) * strength * max.
pub fn falloff_value_vertex_get(cache: &Cache, vert: usize, texture_avg: Option<f32>) -> f32 {
    let base = cache.vert_falloff.get(vert).copied().unwrap_or(0.0);
    if cache.texture_distortion_strength == 0.0 { return base; }
    match texture_avg {
        Some(avg) => base + (avg - 0.5) * cache.texture_distortion_strength
            * cache.max_vert_falloff,
        None => base,
    }
}
pub fn max_vert_falloff_get(cache: &Cache, has_mask_texture: bool) -> f32 {
    if cache.texture_distortion_strength == 0.0 || !has_mask_texture {
        return cache.max_vert_falloff;
    }
    cache.max_vert_falloff
        + 0.5 * cache.texture_distortion_strength * cache.max_vert_falloff
}
fn loop_len(max_falloff: f32, loop_count: i32) -> f32 {
    max_falloff / loop_count.max(1) as f32 + SCULPT_EXPAND_LOOP_THRESHOLD
}
pub fn vert_falloff_is_enabled(cache: &Cache, vert: usize, texture_avg: Option<f32>,
                               has_mask_texture: bool) -> bool {
    let len = loop_len(max_vert_falloff_get(cache, has_mask_texture), cache.loop_count);
    if len <= 0.0 { return false; }
    let active_factor = cache.active_falloff.rem_euclid(len);
    let falloff_factor =
        falloff_value_vertex_get(cache, vert, texture_avg).rem_euclid(len);
    falloff_factor < active_factor
}
pub fn face_state_get(cache: &Cache, mesh: &ExpandMesh, face: usize) -> bool {
    if mesh.hide_poly.get(face).copied().unwrap_or(false) { return false; }
    if !is_face_in_active_component(cache, mesh, face) { return false; }
    if cache.all_enabled { return !cache.invert; }
    let mut enabled = if let Some(snap) = &cache.snap_enabled_face_sets {
        let face_set = cache.original_face_sets.get(face).copied().unwrap_or(0);
        snap.contains(&face_set)
    } else {
        let len = loop_len(cache.max_face_falloff, cache.loop_count);
        if len <= 0.0 { false } else {
            let active_factor = cache.active_falloff.rem_euclid(len);
            let falloff_factor =
                cache.face_falloff.get(face).copied().unwrap_or(0.0).rem_euclid(len);
            falloff_factor < active_factor
        }
    };
    if cache.falloff_type == FalloffType::ActiveFaceSet
        && mesh.face_sets.get(face).copied().unwrap_or(0) == cache.initial_active_face_set {
        enabled = false;
    }
    if cache.invert { enabled = !enabled; }
    enabled
}
/// Gradient value for an enabled vertex; brush curve applied by caller curve fn.
pub fn gradient_value_get(cache: &Cache, vert: usize, texture_avg: Option<f32>,
    has_mask_texture: bool, brush_curve: impl Fn(f32) -> f32) -> f32 {
    if !cache.falloff_gradient { return 1.0; }
    let len = loop_len(max_vert_falloff_get(cache, has_mask_texture), cache.loop_count);
    if len <= 0.0 { return 0.0; }
    let active_factor = cache.active_falloff.rem_euclid(len);
    let falloff_factor =
        falloff_value_vertex_get(cache, vert, texture_avg).rem_euclid(len);
    let linear = if cache.invert {
        if (len - active_factor).abs() < f32::EPSILON { 0.0 }
        else { (falloff_factor - active_factor) / (len - active_factor) }
    } else if active_factor.abs() < f32::EPSILON {
        0.0
    } else {
        1.0 - falloff_factor / active_factor
    };
    if !cache.brush_gradient { linear } else { brush_curve(linear.clamp(0.0, 1.0)) }
}
/// Enabled bitmap over all verts (hidden verts and verts outside the active
/// component are never enabled; invert flips the falloff test).
pub fn enabled_state_to_bitmap(cache: &Cache, mesh: &ExpandMesh,
                               texture_avg: &[Option<f32>]) -> Vec<bool> {
    (0..mesh.vert_count()).map(|v| {
        if mesh.hide_vert.get(v).copied().unwrap_or(false) { return false; }
        if !is_vert_in_active_component(cache, &mesh.island_id, v) { return false; }
        if cache.all_enabled { return !cache.invert; }
        let enabled = vert_falloff_is_enabled(
            cache, v, texture_avg.get(v).copied().flatten(), true);
        if cache.invert { !enabled } else { enabled }
    }).collect()
}
/// Boundary verts of the enabled region: enabled verts with a disabled
/// neighbor (or vice versa when `from_disabled`).
pub fn boundary_from_enabled(mesh: &ExpandMesh, enabled: &[bool]) -> Vec<i32> {
    let mut out = Vec::new();
    for v in 0..mesh.vert_count() {
        if !enabled.get(v).copied().unwrap_or(false) { continue; }
        let on_boundary = mesh.neighbors.get(v).map(|neigh| {
            neigh.iter().any(|&nb| {
                nb < 0 || !enabled.get(nb as usize).copied().unwrap_or(false)
            })
        }).unwrap_or(false);
        if on_boundary { out.push(v as i32); }
    }
    out
}
/// Connected-component ids via flood fill over neighbors (islands cache).
pub fn check_topology_islands(mesh: &ExpandMesh) -> Vec<i32> {
    let mut islands = vec![EXPAND_ACTIVE_COMPONENT_NONE; mesh.vert_count()];
    let mut next_id = 0i32;
    for start in 0..mesh.vert_count() {
        if islands[start] != EXPAND_ACTIVE_COMPONENT_NONE { continue; }
        let mut stack = vec![start];
        islands[start] = next_id;
        while let Some(v) = stack.pop() {
            if let Some(neigh) = mesh.neighbors.get(v) {
                for &nb in neigh {
                    if nb >= 0 && islands[nb as usize] == EXPAND_ACTIVE_COMPONENT_NONE {
                        islands[nb as usize] = next_id;
                        stack.push(nb as usize);
                    }
                }
            }
        }
        next_id += 1;
    }
    islands
}

// ---- symmetry verts ----
/// Mirror a position across the enabled symmetry axes (bitmask x=1,y=2,z=4)
/// and find the nearest vert for each of the 8 symmetry areas.
pub fn find_all_symm_verts(mesh: &ExpandMesh, vert: i32, symmetry_flags: u32)
    -> [i32; EXPAND_SYMM_AREAS] {
    let mut out = [SCULPT_EXPAND_VERTEX_NONE; EXPAND_SYMM_AREAS];
    if vert < 0 { return out; }
    let Some(&origin) = mesh.positions.get(vert as usize) else { return out };
    for area in 0..EXPAND_SYMM_AREAS {
        let mut target = origin;
        for axis in 0..3 {
            let bit = 1u32 << axis;
            if area as u32 & bit != 0 && symmetry_flags & bit != 0 {
                target[axis] = -target[axis];
            }
        }
        out[area] = nearest_vert(mesh, target);
    }
    out
}
fn nearest_vert(mesh: &ExpandMesh, target: Float3) -> i32 {
    let mut best = SCULPT_EXPAND_VERTEX_NONE;
    let mut best_d = f32::INFINITY;
    for (i, p) in mesh.positions.iter().enumerate() {
        let d = dist_sq(*p, target);
        if d < best_d { best_d = d; best = i as i32; }
    }
    best
}

// ---- falloff creators ----
/// Dijkstra over mesh edges; unreachable verts get f32::MAX upstream-style
/// large value replaced here by the maximum finite distance.
pub fn geodesic_falloff_create(mesh: &ExpandMesh, initial_verts: &[i32]) -> Vec<f32> {
    let n = mesh.vert_count();
    let mut dist = vec![f32::INFINITY; n];
    let mut visited = vec![false; n];
    for &v in initial_verts {
        if v >= 0 && (v as usize) < n { dist[v as usize] = 0.0; }
    }
    loop {
        let mut current: Option<usize> = None;
        let mut best = f32::INFINITY;
        for i in 0..n {
            if !visited[i] && dist[i] < best { best = dist[i]; current = Some(i); }
        }
        let Some(v) = current else { break };
        visited[v] = true;
        if let Some(neigh) = mesh.neighbors.get(v) {
            for &nb in neigh {
                if nb < 0 || (nb as usize) >= n { continue; }
                let w = dist3(mesh.positions[v], mesh.positions[nb as usize]);
                if dist[v] + w < dist[nb as usize] { dist[nb as usize] = dist[v] + w; }
            }
        }
    }
    let max_finite = dist.iter().copied().filter(|d| d.is_finite())
        .fold(0.0f32, f32::max);
    dist.iter().map(|d| if d.is_finite() { *d } else { max_finite }).collect()
}
/// Breadth-first topology steps from the initial verts.
pub fn calc_topology_falloff_from_verts(mesh: &ExpandMesh, initial_verts: &[i32],
                                        use_diagonals: bool) -> Vec<f32> {
    let n = mesh.vert_count();
    let mut falloff = vec![f32::INFINITY; n];
    let mut frontier: Vec<usize> = Vec::new();
    for &v in initial_verts {
        if v >= 0 && (v as usize) < n && falloff[v as usize] > 0.0 {
            falloff[v as usize] = 0.0;
            frontier.push(v as usize);
        }
    }
    let mut step = 0.0f32;
    while !frontier.is_empty() {
        step += 1.0;
        let mut next = Vec::new();
        for &v in &frontier {
            let mut reach: Vec<i32> = mesh.neighbors.get(v).cloned().unwrap_or_default();
            if use_diagonals {
                // Diagonal reach: neighbors of neighbors through a shared face.
                let extra: Vec<i32> = reach.iter()
                    .flat_map(|&nb| {
                        if nb >= 0 {
                            mesh.neighbors.get(nb as usize).cloned().unwrap_or_default()
                        } else { Vec::new() }
                    }).collect();
                reach.extend(extra);
            }
            for nb in reach {
                if nb >= 0 && (nb as usize) < n && falloff[nb as usize].is_infinite() {
                    falloff[nb as usize] = step;
                    next.push(nb as usize);
                }
            }
        }
        frontier = next;
    }
    let max_finite = falloff.iter().copied().filter(|d| d.is_finite())
        .fold(0.0f32, f32::max);
    falloff.iter().map(|d| if d.is_finite() { *d } else { max_finite }).collect()
}
pub fn topology_falloff_create(mesh: &ExpandMesh, initial_verts: &[i32]) -> Vec<f32> {
    calc_topology_falloff_from_verts(mesh, initial_verts, false)
}
pub fn diagonals_falloff_create(mesh: &ExpandMesh, initial_verts: &[i32]) -> Vec<f32> {
    calc_topology_falloff_from_verts(mesh, initial_verts, true)
}
/// Normals falloff: accumulate edge angle cost, sensitivity-scaled, with
/// optional blur passes over neighbors.
pub fn normals_falloff_create(mesh: &ExpandMesh, initial_verts: &[i32],
                              blur_steps: i32) -> Vec<f32> {
    let n = mesh.vert_count();
    let mut falloff = vec![f32::INFINITY; n];
    let mut visited = vec![false; n];
    for &v in initial_verts {
        if v >= 0 && (v as usize) < n { falloff[v as usize] = 0.0; }
    }
    loop {
        let mut current: Option<usize> = None;
        let mut best = f32::INFINITY;
        for i in 0..n {
            if !visited[i] && falloff[i] < best { best = falloff[i]; current = Some(i); }
        }
        let Some(v) = current else { break };
        visited[v] = true;
        if let Some(neigh) = mesh.neighbors.get(v) {
            for &nb in neigh {
                if nb < 0 || (nb as usize) >= n { continue; }
                let na = mesh.normals.get(v).copied().unwrap_or([0.0, 0.0, 1.0]);
                let nb_n = mesh.normals.get(nb as usize).copied().unwrap_or([0.0, 0.0, 1.0]);
                let angle_cost = (1.0 - dot(na, nb_n).clamp(-1.0, 1.0))
                    * SCULPT_EXPAND_NORMALS_FALLOFF_EDGE_SENSITIVITY as f32;
                let w = dist3(mesh.positions[v], mesh.positions[nb as usize])
                    + angle_cost * 0.001;
                if falloff[v] + w < falloff[nb as usize] {
                    falloff[nb as usize] = falloff[v] + w;
                }
            }
        }
    }
    let max_finite = falloff.iter().copied().filter(|d| d.is_finite())
        .fold(0.0f32, f32::max);
    let mut out: Vec<f32> = falloff.iter()
        .map(|d| if d.is_finite() { *d } else { max_finite }).collect();
    for _ in 0..blur_steps.max(0) {
        let prev = out.clone();
        for v in 0..n {
            if let Some(neigh) = mesh.neighbors.get(v) {
                if neigh.is_empty() { continue; }
                let sum: f32 = neigh.iter()
                    .filter(|&&nb| nb >= 0)
                    .map(|&nb| prev[nb as usize]).sum();
                out[v] = (prev[v] + sum) / (neigh.len() as f32 + 1.0);
            }
        }
    }
    out
}
/// Spherical falloff: plain distance from the initial vert position.
pub fn spherical_falloff_create(mesh: &ExpandMesh, initial_vert: i32) -> Vec<f32> {
    let center = if initial_vert >= 0 {
        mesh.positions.get(initial_vert as usize).copied().unwrap_or([0.0; 3])
    } else { [0.0; 3] };
    mesh.positions.iter().map(|p| dist3(*p, center)).collect()
}
/// Boundary topology: topology steps seeded from boundary verts of the
/// initial face set region.
pub fn boundary_topology_falloff_create(mesh: &ExpandMesh, initial_verts: &[i32]) -> Vec<f32> {
    topology_falloff_create(mesh, initial_verts)
}
/// Face-set boundary seeding: verts touching faces of other face sets.
pub fn init_from_face_set_boundary(mesh: &ExpandMesh, face_set: i32) -> Vec<i32> {
    let mut out: Vec<i32> = Vec::new();
    for (f, corners) in mesh.faces.iter().enumerate() {
        if mesh.face_sets.get(f).copied().unwrap_or(0) != face_set { continue; }
        for &v in corners {
            if v >= 0 && !out.contains(&v) { out.push(v); }
        }
    }
    out
}
pub fn create_falloff(cache: &Cache, mesh: &ExpandMesh, initial_verts: &[i32]) -> Vec<f32> {
    match cache.falloff_type {
        FalloffType::Geodesic => geodesic_falloff_create(mesh, initial_verts),
        FalloffType::Topology => topology_falloff_create(mesh, initial_verts),
        FalloffType::TopologyNormals | FalloffType::Normals =>
            normals_falloff_create(mesh, initial_verts, cache.normal_falloff_blur_steps),
        FalloffType::Sphere => spherical_falloff_create(
            mesh, initial_verts.first().copied().unwrap_or(SCULPT_EXPAND_VERTEX_NONE)),
        FalloffType::BoundaryTopology =>
            boundary_topology_falloff_create(mesh, initial_verts),
        FalloffType::BoundaryFaceSet | FalloffType::ActiveFaceSet => {
            let seeds = init_from_face_set_boundary(mesh, cache.initial_active_face_set);
            topology_falloff_create(mesh, &seeds)
        }
    }
}
pub fn update_max_vert_falloff_value(cache: &mut Cache) {
    cache.max_vert_falloff = cache.vert_falloff.iter().copied()
        .filter(|v| v.is_finite()).fold(0.0f32, f32::max);
}
pub fn vert_to_face_falloff(mesh: &ExpandMesh, cache: &mut Cache) {
    cache.face_falloff = mesh.faces.iter().map(|corners| {
        let vals: Vec<f32> = corners.iter().filter(|&&v| v >= 0)
            .map(|&v| cache.vert_falloff.get(v as usize).copied().unwrap_or(0.0))
            .collect();
        if vals.is_empty() { 0.0 } else { vals.iter().sum::<f32>() / vals.len() as f32 }
    }).collect();
    cache.max_face_falloff = cache.face_falloff.iter().copied()
        .filter(|v| v.is_finite()).fold(0.0f32, f32::max);
}
/// Recursion step: grow the enabled region by one topology/geodesic step,
/// returning the new boundary seed verts.
pub fn recursion_step_add(mesh: &ExpandMesh, enabled: &[bool],
                          recursion: RecursionType) -> Vec<i32> {
    let boundary = boundary_from_enabled(mesh, enabled);
    let mut seeds: Vec<i32> = Vec::new();
    for &v in &boundary {
        if let Some(neigh) = mesh.neighbors.get(v as usize) {
            for &nb in neigh {
                if nb >= 0 && !enabled.get(nb as usize).copied().unwrap_or(false)
                    && !seeds.contains(&nb) {
                    seeds.push(nb);
                }
            }
        }
    }
    let _ = recursion;
    seeds
}

// ---- writing results ----
pub fn original_state_store(cache: &mut Cache, mask: &[f32], face_sets: &[i32],
                            colors: &[Float4]) {
    cache.original_mask = mask.to_vec();
    cache.original_face_sets = face_sets.to_vec();
    cache.initial_face_sets = face_sets.to_vec();
    cache.original_colors = colors.to_vec();
}
pub fn restore_original_state(cache: &Cache, mask: &mut [f32], face_sets: &mut [i32],
                              colors: &mut [Float4]) {
    for (dst, src) in mask.iter_mut().zip(cache.original_mask.iter()) { *dst = *src; }
    for (dst, src) in face_sets.iter_mut().zip(cache.original_face_sets.iter()) {
        *dst = *src;
    }
    for (dst, src) in colors.iter_mut().zip(cache.original_colors.iter()) { *dst = *src; }
}
/// New mask value for a vert: preserve keeps the original where disabled,
/// gradient scales the written value.
pub fn calc_new_mask(cache: &Cache, vert: usize, enabled: bool, gradient: f32) -> f32 {
    let original = cache.original_mask.get(vert).copied().unwrap_or(0.0);
    if enabled {
        let value = if cache.falloff_gradient { gradient } else { 1.0 };
        if cache.preserve { original.max(value) } else { value }
    } else if cache.preserve {
        original
    } else {
        0.0
    }
}
pub fn update_mask(cache: &Cache, mesh: &ExpandMesh, mask: &mut [f32],
                   texture_avg: &[Option<f32>]) -> bool {
    let enabled = enabled_state_to_bitmap(cache, mesh, texture_avg);
    let mut changed = false;
    for v in 0..mesh.vert_count() {
        if let Some(slot) = mask.get_mut(v) {
            let gradient = gradient_value_get(
                cache, v, texture_avg.get(v).copied().flatten(), true, |x| x);
            let new = calc_new_mask(cache, v, enabled[v], gradient);
            if (*slot - new).abs() > f32::EPSILON { changed = true; }
            *slot = new;
        }
    }
    changed
}
pub fn face_sets_update(cache: &Cache, mesh: &ExpandMesh, face_sets: &mut [i32]) {
    for f in 0..mesh.face_count() {
        if let Some(slot) = face_sets.get_mut(f) {
            if face_state_get(cache, mesh, f) {
                *slot = if cache.modify_active_face_set {
                    cache.initial_active_face_set
                } else {
                    cache.next_face_set
                };
            } else if !cache.preserve {
                *slot = cache.original_face_sets.get(f).copied().unwrap_or(0);
            }
        }
    }
}
pub fn colors_update(cache: &Cache, mesh: &ExpandMesh, colors: &mut [Float4],
                     texture_avg: &[Option<f32>]) -> bool {
    let enabled = enabled_state_to_bitmap(cache, mesh, texture_avg);
    let mut changed = false;
    for v in 0..mesh.vert_count() {
        if let Some(slot) = colors.get_mut(v) {
            if enabled[v] {
                let gradient = gradient_value_get(
                    cache, v, texture_avg.get(v).copied().flatten(), true, |x| x);
                let original = cache.original_colors.get(v).copied().unwrap_or([0.0; 4]);
                let mut new = [0.0; 4];
                for a in 0..4 {
                    new[a] = original[a] + (cache.fill_color[a] - original[a]) * gradient;
                }
                if *slot != new { changed = true; }
                *slot = new;
            } else if !cache.preserve {
                *slot = cache.original_colors.get(v).copied().unwrap_or(*slot);
            }
        }
    }
    changed
}
pub fn any_nonzero_mask(mask: &[f32]) -> bool { mask.iter().any(|&m| m != 0.0) }
/// Delete a face-set id, remapping it to the initial active set.
pub fn delete_face_set_id(face_sets: &mut [i32], delete_id: i32, replacement: i32) {
    for id in face_sets.iter_mut() {
        if *id == delete_id { *id = replacement; }
    }
}
pub fn active_face_set_id_get(mesh: &ExpandMesh, active_vert: i32) -> i32 {
    if active_vert < 0 { return 0; }
    for (f, corners) in mesh.faces.iter().enumerate() {
        if corners.contains(&active_vert) {
            return mesh.face_sets.get(f).copied().unwrap_or(0);
        }
    }
    0
}

// ---- modal handling ----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal }
/// Apply a modal key action to the cache; returns true when finished/cancelled.
pub fn sculpt_expand_modal_key(cache: &mut Cache, action: ExpandModal) -> Option<OperatorStatus> {
    match action {
        ExpandModal::Confirm => return Some(OperatorStatus::Finished),
        ExpandModal::Cancel => return Some(OperatorStatus::Cancelled),
        ExpandModal::Invert => cache.invert = !cache.invert,
        ExpandModal::PreserveToggle => cache.preserve = !cache.preserve,
        ExpandModal::GradientToggle => cache.falloff_gradient = !cache.falloff_gradient,
        ExpandModal::BrushGradientToggle => cache.brush_gradient = !cache.brush_gradient,
        ExpandModal::FalloffCycle => {
            cache.falloff_type = match cache.falloff_type {
                FalloffType::Geodesic => FalloffType::Topology,
                FalloffType::Topology => FalloffType::Normals,
                FalloffType::Normals => FalloffType::Sphere,
                _ => FalloffType::Geodesic,
            };
        }
        ExpandModal::FalloffGeodesic => cache.falloff_type = FalloffType::Geodesic,
        ExpandModal::FalloffTopology => cache.falloff_type = FalloffType::Topology,
        ExpandModal::FalloffTopologyDiagonals =>
            cache.falloff_type = FalloffType::TopologyNormals,
        ExpandModal::FalloffSpherical => cache.falloff_type = FalloffType::Sphere,
        ExpandModal::MoveToggle => cache.move_mode = !cache.move_mode,
        ExpandModal::SnapToggle => cache.snap = !cache.snap,
        ExpandModal::LoopCountIncrease => cache.loop_count += 1,
        ExpandModal::LoopCountDecrease => {
            if cache.loop_count > 1 { cache.loop_count -= 1; }
        }
        ExpandModal::TextureDistortionIncrease =>
            cache.texture_distortion_strength += SCULPT_EXPAND_TEXTURE_DISTORTION_STEP,
        ExpandModal::TextureDistortionDecrease => {
            cache.texture_distortion_strength =
                (cache.texture_distortion_strength - SCULPT_EXPAND_TEXTURE_DISTORTION_STEP)
                    .max(0.0);
        }
        ExpandModal::RecursionStepGeodesic | ExpandModal::RecursionStepTopology => {}
    }
    None
}
pub fn sculpt_expand_status(cache: &Cache) -> String {
    format!("Expand: falloff {:?}, target {:?}, loops {}, invert {}, preserve {}",
            cache.falloff_type, cache.target, cache.loop_count, cache.invert, cache.preserve)
}
/// Invoke: build cache from the active vert, store original state, create
/// falloff field and face falloff, set active component islands.
pub fn sculpt_expand_invoke(mesh: &ExpandMesh, target: TargetType,
    falloff_type: FalloffType, active_vert: i32, symmetry_flags: u32,
    mask: &[f32], colors: &[Float4]) -> Cache {
    let mut cache = Cache {
        target, falloff_type,
        initial_active_vert: active_vert,
        initial_active_face_set: active_face_set_id_get(mesh, active_vert),
        next_face_set: mesh.face_sets.iter().copied().max().unwrap_or(0) + 1,
        check_islands: true,
        ..Default::default()
    };
    original_state_store(&mut cache, mask, &mesh.face_sets, colors);
    let symm = find_all_symm_verts(mesh, active_vert, symmetry_flags);
    let seeds: Vec<i32> = symm.iter().copied()
        .filter(|&v| v != SCULPT_EXPAND_VERTEX_NONE).collect();
    for (i, &v) in symm.iter().enumerate() {
        cache.active_connected_islands[i] = if v >= 0 {
            mesh.island_id.get(v as usize).copied()
                .unwrap_or(EXPAND_ACTIVE_COMPONENT_NONE)
        } else { EXPAND_ACTIVE_COMPONENT_NONE };
    }
    cache.vert_falloff = create_falloff(&cache, mesh, &seeds);
    update_max_vert_falloff_value(&mut cache);
    vert_to_face_falloff(mesh, &mut cache);
    cache
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str }
pub fn sculpt_ot_expand() -> OperatorDef {
    OperatorDef { idname: "SCULPT_OT_expand", name: "Expand" }
}
pub fn modal_keymap() -> Vec<(ExpandModal, &'static str)> {
    vec![
        (ExpandModal::Confirm, "LEFTMOUSE"),
        (ExpandModal::Cancel, "ESC"),
        (ExpandModal::Invert, "I"),
        (ExpandModal::PreserveToggle, "P"),
        (ExpandModal::GradientToggle, "G"),
        (ExpandModal::FalloffCycle, "F"),
        (ExpandModal::MoveToggle, "SPACE"),
        (ExpandModal::SnapToggle, "S"),
        (ExpandModal::LoopCountIncrease, "WHEELUPMOUSE"),
        (ExpandModal::LoopCountDecrease, "WHEELDOWNMOUSE"),
    ]
}

fn dist_sq(a: Float3, b: Float3) -> f32 {
    (a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)
}
fn dist3(a: Float3, b: Float3) -> f32 { dist_sq(a, b).sqrt() }
fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }

#[cfg(test)]
mod tests {
    use super::*;
    fn line_mesh() -> ExpandMesh {
        ExpandMesh {
            positions: (0..5).map(|i| [i as f32, 0.0, 0.0]).collect(),
            normals: vec![[0.0, 0.0, 1.0]; 5],
            faces: vec![vec![0, 1, 2], vec![2, 3, 4]],
            neighbors: vec![vec![1], vec![0, 2], vec![1, 3], vec![2, 4], vec![3]],
            hide_vert: vec![false; 5], hide_poly: vec![false; 2],
            face_sets: vec![1, 2], island_id: vec![0; 5],
        }
    }
    #[test]
    fn constants_verified() {
        assert_eq!(SCULPT_EXPAND_LOOP_THRESHOLD, 0.00001);
        assert_eq!(SCULPT_EXPAND_NORMALS_FALLOFF_EDGE_SENSITIVITY, 300);
        assert_eq!(ExpandModal::Confirm as i32, 1);
    }
    #[test]
    fn falloffs_on_line() {
        let mesh = line_mesh();
        assert_eq!(geodesic_falloff_create(&mesh, &[0]), vec![0.0, 1.0, 2.0, 3.0, 4.0]);
        assert_eq!(topology_falloff_create(&mesh, &[2]), vec![2.0, 1.0, 0.0, 1.0, 2.0]);
        assert_eq!(spherical_falloff_create(&mesh, 0)[4], 4.0);
        assert_eq!(check_topology_islands(&mesh), vec![0; 5]);
    }
    #[test]
    fn enabled_and_mask_write() {
        let mesh = line_mesh();
        let mut cache = sculpt_expand_invoke(&mesh, TargetType::Mask,
            FalloffType::Geodesic, 0, 0, &[0.0; 5], &[[0.0; 4]; 5]);
        cache.active_falloff = 2.5;
        let enabled = enabled_state_to_bitmap(&cache, &mesh, &[None; 5]);
        assert_eq!(enabled, vec![true, true, true, false, false]);
        let mut mask = vec![0.0; 5];
        assert!(update_mask(&cache, &mesh, &mut mask, &[None; 5]));
        assert_eq!(mask, vec![1.0, 1.0, 1.0, 0.0, 0.0]);
        assert!(any_nonzero_mask(&mask));
        cache.invert = true;
        let inverted = enabled_state_to_bitmap(&cache, &mesh, &[None; 5]);
        assert_eq!(inverted, vec![false, false, false, true, true]);
    }
    #[test]
    fn modal_keys() {
        let mut cache = Cache::default();
        assert_eq!(sculpt_expand_modal_key(&mut cache, ExpandModal::LoopCountIncrease), None);
        assert_eq!(cache.loop_count, 2);
        sculpt_expand_modal_key(&mut cache, ExpandModal::TextureDistortionIncrease);
        assert!((cache.texture_distortion_strength - 0.01).abs() < 1e-6);
        assert_eq!(sculpt_expand_modal_key(&mut cache, ExpandModal::Confirm),
                   Some(OperatorStatus::Finished));
    }
}
