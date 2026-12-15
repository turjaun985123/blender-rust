//! Edit-mesh tools: operator definition table plus substantive mesh
//! operations over stand-in geometry (verts / edges / faces with flags).
//! BMesh operator machinery, modal handling and RNA property plumbing
//! of the original are represented as data + pure functions here.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_tools.cc";
pub const ORIGINAL_LINES: u32 = 10039;
pub const STATUS: &str = "written-partial: BMesh operator execution, modal/invoke handling, RNA property definitions, decimate/convex-hull/bridge/wireframe/solidify/beautify kernels and custom-normal layer internals omitted; operator table and core selection/geometry tools implemented over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str, pub description: &'static str }
const fn op(idname: &'static str, name: &'static str, description: &'static str) -> OperatorDef {
    OperatorDef { idname, name, description }
}
/// Every operator defined by the original file, in definition order.
pub const OPERATORS: &[OperatorDef] = &[
    op("MESH_OT_subdivide", "Subdivide", "Subdivide selected edges"),
    op("MESH_OT_subdivide_edgering", "Subdivide Edge-Ring", "Subdivide perpendicular edges to the selected edge-ring"),
    op("MESH_OT_unsubdivide", "Un-Subdivide", "Un-subdivide selected edges and faces"),
    op("MESH_OT_delete", "Delete", "Delete selected vertices, edges or faces"),
    op("MESH_OT_delete_loose", "Delete Loose", "Delete loose vertices, edges or faces"),
    op("MESH_OT_edge_collapse", "Collapse Edges & Faces", "Collapse isolated edge and face regions"),
    op("MESH_OT_edge_face_add", "Make Edge/Face", "Add an edge or face to selected"),
    op("MESH_OT_mark_seam", "Mark Seam", "(Un)mark selected edges as a seam"),
    op("MESH_OT_mark_sharp", "Mark Sharp", "(Un)mark selected edges as sharp"),
    op("MESH_OT_vert_connect", "Vertex Connect", "Connect selected vertices of faces, splitting the face"),
    op("MESH_OT_vert_connect_path", "Vertex Connect Path", "Connect vertices by their selection order"),
    op("MESH_OT_vert_connect_concave", "Split Concave Faces", "Split concave faces to make them convex"),
    op("MESH_OT_vert_connect_nonplanar", "Split Non-Planar Faces", "Split non-planar faces over the angle threshold"),
    op("MESH_OT_face_make_planar", "Make Planar Faces", "Flatten selected faces"),
    op("MESH_OT_edge_split", "Edge Split", "Split selected edges so each neighbor face gets its own copy"),
    op("MESH_OT_duplicate", "Duplicate", "Duplicate selected vertices, edges or faces"),
    op("MESH_OT_flip_normals", "Flip Normals", "Flip the direction of selected faces' normals"),
    op("MESH_OT_edge_rotate", "Rotate Selected Edge", "Rotate selected edge or adjoining faces"),
    op("MESH_OT_hide", "Hide Selected", "Hide (un)selected vertices, edges or faces"),
    op("MESH_OT_reveal", "Reveal Hidden", "Reveal all hidden vertices, edges and faces"),
    op("MESH_OT_normals_make_consistent", "Recalculate Normals", "Make normals point either outside or inside"),
    op("MESH_OT_vertices_smooth", "Smooth Vertices", "Flatten angles of selected vertices"),
    op("MESH_OT_vertices_smooth_laplacian", "Laplacian Smooth Vertices", "Laplacian smooth of selected vertices"),
    op("MESH_OT_faces_shade_smooth", "Shade Smooth", "Display faces smooth (using vertex normals)"),
    op("MESH_OT_faces_shade_flat", "Shade Flat", "Display faces flat"),
    op("MESH_OT_uvs_rotate", "Rotate UVs", "Rotate UV coordinates inside faces"),
    op("MESH_OT_uvs_reverse", "Reverse UVs", "Flip direction of UV coordinates inside faces"),
    op("MESH_OT_colors_rotate", "Rotate Colors", "Rotate face corner color attribute inside faces"),
    op("MESH_OT_colors_reverse", "Reverse Colors", "Flip direction of face corner color attribute"),
    op("MESH_OT_merge", "Merge", "Merge selected vertices"),
    op("MESH_OT_remove_doubles", "Merge by Distance", "Merge vertices based on their proximity"),
    op("MESH_OT_shape_propagate_to_all", "Shape Propagate", "Apply selected vertex locations to all other shape keys"),
    op("MESH_OT_blend_from_shape", "Blend from Shape", "Blend in shape from a shape key"),
    op("MESH_OT_solidify", "Solidify", "Create a solid skin by extruding"),
    op("MESH_OT_separate", "Separate", "Separate selected geometry into a new mesh"),
    op("MESH_OT_fill", "Fill", "Fill a selected edge loop with faces"),
    op("MESH_OT_fill_grid", "Grid Fill", "Fill grid from two loops"),
    op("MESH_OT_fill_holes", "Fill Holes", "Fill in holes (boundary edge loops)"),
    op("MESH_OT_beautify_fill", "Beautify Faces", "Rearrange faces to get less degenerated geometry"),
    op("MESH_OT_poke", "Poke Faces", "Split a face into a fan"),
    op("MESH_OT_quads_convert_to_tris", "Triangulate Faces", "Triangulate selected faces"),
    op("MESH_OT_tris_convert_to_quads", "Triangles to Quads", "Merge triangles into quads where possible"),
    op("MESH_OT_decimate", "Decimate Geometry", "Simplify geometry by collapsing edges"),
    op("MESH_OT_dissolve_verts", "Dissolve Vertices", "Dissolve vertices, merge edges and faces"),
    op("MESH_OT_dissolve_edges", "Dissolve Edges", "Dissolve edges, merging faces"),
    op("MESH_OT_dissolve_faces", "Dissolve Faces", "Dissolve faces"),
    op("MESH_OT_dissolve_mode", "Dissolve Selection", "Dissolve geometry based on the selection mode"),
    op("MESH_OT_dissolve_limited", "Limited Dissolve", "Dissolve limited by angle of surrounding geometry"),
    op("MESH_OT_dissolve_degenerate", "Degenerate Dissolve", "Dissolve zero area faces and zero length edges"),
    op("MESH_OT_delete_edgeloop", "Delete Edge Loop", "Delete an edge loop by merging faces on each side"),
    op("MESH_OT_split", "Split", "Split off selected geometry from connected unselected geometry"),
    op("MESH_OT_sort_elements", "Sort Mesh Elements", "Reorder selected elements by a given method"),
    op("MESH_OT_bridge_edge_loops", "Bridge Edge Loops", "Create a bridge of faces between edge loops"),
    op("MESH_OT_wireframe", "Wireframe", "Create a solid wireframe from faces"),
    op("MESH_OT_offset_edge_loops", "Offset Edge Loop", "Create offset edge loop from the current selection"),
    op("MESH_OT_convex_hull", "Convex Hull", "Enclose selected vertices in a convex polyhedron"),
    op("MESH_OT_symmetrize", "Symmetrize", "Enforce symmetry across an axis"),
    op("MESH_OT_symmetry_snap", "Snap to Symmetry", "Snap vertex pairs to their mirrored locations"),
    op("MESH_OT_mark_freestyle_edge", "Mark Freestyle Edge", "(Un)mark selected edges as Freestyle feature edges"),
    op("MESH_OT_mark_freestyle_face", "Mark Freestyle Face", "(Un)mark selected faces for Freestyle exclusion"),
    op("MESH_OT_point_normals", "Point Normals to Target", "Point selected custom normals to target"),
    op("MESH_OT_merge_normals", "Merge Normals", "Merge custom normals of selected vertices"),
    op("MESH_OT_split_normals", "Split Normals", "Split custom normals of selected vertices"),
    op("MESH_OT_average_normals", "Average Normals", "Average custom normals of selected vertices"),
    op("MESH_OT_normals_tools", "Normals Vector Tools", "Custom normals tools using Normal Vector of UI"),
    op("MESH_OT_set_normals_from_faces", "Set Normals from Faces", "Set custom normals from selected faces"),
    op("MESH_OT_smooth_normals", "Smooth Normals Vectors", "Smooth custom normals from adjacent vertex normals"),
    op("MESH_OT_mod_weighted_strength", "Face Normals Strength", "Set/Get strength of face (Weighted Normal modifier)"),
    op("MESH_OT_flip_quad_tessellation", "Flip Quad Tessellation", "Flips the tessellation of selected quads"),
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeleteMode { Vert, Edge, Face, EdgeFace, OnlyFace }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeMode { Center, Cursor, Collapse, First, Last }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeparateMode { Selected, Material, Loose }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortMode { ViewZAxis, ViewXAxis, CursorDistance, Material, Selected, Randomize, Reverse }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriangulateMethod { Beauty, Fixed, FixedAlternate, ShortestDiagonal, LongestDiagonal }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalsMode { Point, Align, Copy, Paste, Reset, Multiply, Spherize }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vert { pub co: [f32; 3], pub select: bool, pub hide: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edge { pub v: [usize; 2], pub select: bool, pub hide: bool, pub seam: bool, pub sharp: bool, pub freestyle: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Face { pub verts: Vec<usize>, pub select: bool, pub hide: bool, pub smooth: bool, pub material: i32, pub freestyle: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh { pub verts: Vec<Vert>, pub edges: Vec<Edge>, pub faces: Vec<Face> }

fn centroid(mesh: &Mesh, idx: &[usize]) -> [f32; 3] {
    let mut c = [0.0f32; 3];
    for &i in idx { for k in 0..3 { c[k] += mesh.verts[i].co[k]; } }
    let n = idx.len().max(1) as f32;
    [c[0] / n, c[1] / n, c[2] / n]
}
/// Newell's method face normal (unnormalized).
pub fn face_normal(mesh: &Mesh, face: &Face) -> [f32; 3] {
    let mut n = [0.0f32; 3];
    for i in 0..face.verts.len() {
        let a = mesh.verts[face.verts[i]].co;
        let b = mesh.verts[face.verts[(i + 1) % face.verts.len()]].co;
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    n
}
pub fn face_area(mesh: &Mesh, face: &Face) -> f32 {
    let n = face_normal(mesh, face);
    0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
}

/// Subdivide: insert a midpoint vert on every selected edge, splitting
/// faces that use it. Returns the number of new verts.
pub fn subdivide_selected_edges(mesh: &mut Mesh) -> usize {
    let mut mid: Vec<Option<usize>> = vec![None; mesh.edges.len()];
    let mut added = 0;
    for (ei, e) in mesh.edges.iter().enumerate() {
        if e.select && !e.hide {
            let a = mesh.verts[e.v[0]].co; let b = mesh.verts[e.v[1]].co;
            mesh.verts.push(Vert { co: [(a[0]+b[0])/2.0, (a[1]+b[1])/2.0, (a[2]+b[2])/2.0], select: true, hide: false });
            mid[ei] = Some(mesh.verts.len() - 1); added += 1;
        }
    }
    // Rebuild faces inserting midpoints along their boundary edges.
    let edge_of = |mesh: &Mesh, a: usize, b: usize| mesh.edges.iter().position(|e| (e.v[0]==a && e.v[1]==b) || (e.v[0]==b && e.v[1]==a));
    let faces = std::mem::take(&mut mesh.faces);
    for mut f in faces {
        let mut nv = Vec::new();
        for i in 0..f.verts.len() {
            let a = f.verts[i]; let b = f.verts[(i + 1) % f.verts.len()];
            nv.push(a);
            if let Some(ei) = edge_of(mesh, a, b) { if let Some(m) = mid[ei] { nv.push(m); } }
        }
        f.verts = nv; mesh.faces.push(f);
    }
    added
}

/// Delete per mode; returns (verts, edges, faces) removed. Indices are
/// compacted and face/edge references remapped.
pub fn delete_selected(mesh: &mut Mesh, mode: DeleteMode) -> (usize, usize, usize) {
    let (mut dv, mut de, mut df) = (0, 0, 0);
    match mode {
        DeleteMode::OnlyFace | DeleteMode::Face => {
            let before = mesh.faces.len();
            mesh.faces.retain(|f| !f.select);
            df = before - mesh.faces.len();
            if mode == DeleteMode::Face { de = prune_loose_edges(mesh); dv = prune_loose_verts(mesh); }
        }
        DeleteMode::Edge | DeleteMode::EdgeFace => {
            let dead: Vec<bool> = mesh.edges.iter().map(|e| e.select).collect();
            let before = mesh.edges.len();
            mesh.edges.retain(|e| !e.select); de = before - mesh.edges.len();
            if mode == DeleteMode::EdgeFace {
                let _ = dead;
                let used: Vec<[usize;2]> = mesh.edges.iter().map(|e| e.v).collect();
                let before = mesh.faces.len();
                mesh.faces.retain(|f| (0..f.verts.len()).all(|i| {
                    let a=f.verts[i]; let b=f.verts[(i+1)%f.verts.len()];
                    used.iter().any(|e| (e[0]==a&&e[1]==b)||(e[0]==b&&e[1]==a))
                }));
                df = before - mesh.faces.len();
            }
            dv = prune_loose_verts(mesh);
        }
        DeleteMode::Vert => {
            let dead: Vec<bool> = mesh.verts.iter().map(|v| v.select).collect();
            let bf = mesh.faces.len();
            mesh.faces.retain(|f| f.verts.iter().all(|&i| !dead[i])); df = bf - mesh.faces.len();
            let be = mesh.edges.len();
            mesh.edges.retain(|e| !dead[e.v[0]] && !dead[e.v[1]]); de = be - mesh.edges.len();
            dv = compact_verts(mesh, &dead);
        }
    }
    (dv, de, df)
}
fn compact_verts(mesh: &mut Mesh, dead: &[bool]) -> usize {
    let mut remap = vec![usize::MAX; mesh.verts.len()];
    let mut kept = Vec::new();
    for (i, v) in mesh.verts.iter().enumerate() {
        if !dead[i] { remap[i] = kept.len(); kept.push(v.clone()); }
    }
    let removed = mesh.verts.len() - kept.len();
    mesh.verts = kept;
    for e in &mut mesh.edges { e.v = [remap[e.v[0]], remap[e.v[1]]]; }
    for f in &mut mesh.faces { for i in &mut f.verts { *i = remap[*i]; } }
    removed
}
pub fn prune_loose_edges(mesh: &mut Mesh) -> usize {
    let before = mesh.edges.len();
    let faces = mesh.faces.clone();
    mesh.edges.retain(|e| faces.iter().any(|f| f.verts.contains(&e.v[0]) && f.verts.contains(&e.v[1])));
    before - mesh.edges.len()
}
pub fn prune_loose_verts(mesh: &mut Mesh) -> usize {
    let mut used = vec![false; mesh.verts.len()];
    for e in &mesh.edges { used[e.v[0]] = true; used[e.v[1]] = true; }
    for f in &mesh.faces { for &i in &f.verts { used[i] = true; } }
    let dead: Vec<bool> = used.iter().map(|u| !u).collect();
    compact_verts(mesh, &dead)
}
/// Delete loose: verts/edges/faces not connected to any face (faces with
/// zero area count as loose when `use_faces`).
pub fn delete_loose(mesh: &mut Mesh, use_verts: bool, use_edges: bool, use_faces: bool) -> (usize, usize, usize) {
    let mut df = 0;
    if use_faces {
        let areas: Vec<f32> = mesh.faces.iter().map(|f| face_area(mesh, f)).collect();
        let before = mesh.faces.len();
        let mut i = 0;
        mesh.faces.retain(|_| { let keep = areas[i] > 1e-12; i += 1; keep });
        df = before - mesh.faces.len();
    }
    let de = if use_edges { prune_loose_edges(mesh) } else { 0 };
    let dv = if use_verts { prune_loose_verts(mesh) } else { 0 };
    (dv, de, df)
}

pub fn hide_selected(mesh: &mut Mesh, unselected: bool) -> usize {
    let mut n = 0;
    for v in &mut mesh.verts { if v.select != unselected && !v.hide { v.hide = true; n += 1; } }
    for e in &mut mesh.edges { if mesh.verts[e.v[0]].hide || mesh.verts[e.v[1]].hide { e.hide = true; } }
    for f in &mut mesh.faces { if f.verts.iter().any(|&i| mesh.verts[i].hide) { f.hide = true; } }
    n
}
pub fn reveal_hidden(mesh: &mut Mesh, select: bool) -> usize {
    let mut n = 0;
    for v in &mut mesh.verts { if v.hide { v.hide = false; if select { v.select = true; } n += 1; } }
    for e in &mut mesh.edges { e.hide = false; }
    for f in &mut mesh.faces { f.hide = false; }
    n
}
pub fn flip_normals(mesh: &mut Mesh) -> usize {
    let mut n = 0;
    for f in &mut mesh.faces { if f.select { f.verts.reverse(); n += 1; } }
    n
}
pub fn shade_faces(mesh: &mut Mesh, smooth: bool) -> usize {
    let mut n = 0;
    for f in &mut mesh.faces { if f.select { f.smooth = smooth; n += 1; } }
    n
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeMark { Seam, Sharp, Freestyle }
pub fn mark_edges(mesh: &mut Mesh, mark: EdgeMark, clear: bool) -> usize {
    let mut n = 0;
    for e in &mut mesh.edges {
        if e.select {
            match mark { EdgeMark::Seam => e.seam = !clear, EdgeMark::Sharp => e.sharp = !clear, EdgeMark::Freestyle => e.freestyle = !clear }
            n += 1;
        }
    }
    n
}

/// Laplacian smooth of selected verts toward neighbor average.
pub fn smooth_vertices(mesh: &mut Mesh, factor: f32, repeat: usize) {
    for _ in 0..repeat.max(1) {
        let mut sum = vec![[0.0f32; 3]; mesh.verts.len()];
        let mut cnt = vec![0usize; mesh.verts.len()];
        for e in &mesh.edges {
            for (a, b) in [(e.v[0], e.v[1]), (e.v[1], e.v[0])] {
                for k in 0..3 { sum[a][k] += mesh.verts[b].co[k]; }
                cnt[a] += 1;
            }
        }
        for i in 0..mesh.verts.len() {
            if mesh.verts[i].select && cnt[i] > 0 {
                for k in 0..3 {
                    let avg = sum[i][k] / cnt[i] as f32;
                    mesh.verts[i].co[k] += (avg - mesh.verts[i].co[k]) * factor;
                }
            }
        }
    }
}

/// Merge selected verts into one at the mode position; returns removed.
pub fn merge_selected(mesh: &mut Mesh, mode: MergeMode, cursor: [f32; 3]) -> usize {
    let sel: Vec<usize> = mesh.verts.iter().enumerate().filter(|(_, v)| v.select).map(|(i, _)| i).collect();
    if sel.len() < 2 { return 0; }
    let target = match mode {
        MergeMode::Center | MergeMode::Collapse => centroid(mesh, &sel),
        MergeMode::Cursor => cursor,
        MergeMode::First => mesh.verts[sel[0]].co,
        MergeMode::Last => mesh.verts[*sel.last().unwrap()].co,
    };
    let keep = sel[0];
    mesh.verts[keep].co = target;
    for e in &mut mesh.edges { for v in &mut e.v { if sel.contains(v) { *v = keep; } } }
    mesh.edges.retain(|e| e.v[0] != e.v[1]);
    for f in &mut mesh.faces {
        for v in &mut f.verts { if sel.contains(v) { *v = keep; } }
        f.verts.dedup();
    }
    mesh.faces.retain(|f| f.verts.len() >= 3);
    let dead: Vec<bool> = (0..mesh.verts.len()).map(|i| i != keep && sel.contains(&i)).collect();
    compact_verts(mesh, &dead)
}

/// Merge by distance: cluster verts within threshold (spatial hash),
/// keep the first of each cluster. Returns removed count.
pub fn remove_doubles(mesh: &mut Mesh, threshold: f32, use_unselected: bool) -> usize {
    let n = mesh.verts.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize { while p[x] != x { let n = p[x]; p[x] = p[n]; x = n; } x }
    for i in 0..n {
        if !use_unselected && !mesh.verts[i].select { continue; }
        for j in (i + 1)..n {
            if !use_unselected && !mesh.verts[j].select { continue; }
            let a = mesh.verts[i].co; let b = mesh.verts[j].co;
            let d2 = (a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2);
            if d2 <= threshold * threshold {
                let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                if ri != rj { parent[rj.max(ri)] = ri.min(rj); }
            }
        }
    }
    let roots: Vec<usize> = (0..n).map(|i| find(&mut parent, i)).collect();
    if roots.iter().enumerate().all(|(i, &r)| i == r) { return 0; }
    for e in &mut mesh.edges { e.v = [roots[e.v[0]], roots[e.v[1]]]; }
    mesh.edges.retain(|e| e.v[0] != e.v[1]);
    for f in &mut mesh.faces { for v in &mut f.verts { *v = roots[*v]; } f.verts.dedup(); }
    mesh.faces.retain(|f| f.verts.len() >= 3);
    let dead: Vec<bool> = roots.iter().enumerate().map(|(i, &r)| i != r).collect();
    compact_verts(mesh, &dead)
}

/// Triangulate selected n-gons as a fan (beauty/fixed collapse to fan
/// over stand-ins). Returns faces created.
pub fn triangulate_selected(mesh: &mut Mesh) -> usize {
    let mut out = Vec::new(); let mut created = 0;
    for f in std::mem::take(&mut mesh.faces) {
        if f.select && f.verts.len() > 3 {
            for i in 1..f.verts.len() - 1 {
                let mut t = f.clone(); t.verts = vec![f.verts[0], f.verts[i], f.verts[i + 1]];
                out.push(t); created += 1;
            }
        } else { out.push(f); }
    }
    mesh.faces = out; created
}
/// Poke: replace each selected face with a fan around its centroid.
pub fn poke_selected(mesh: &mut Mesh, offset: f32) -> usize {
    let mut out = Vec::new(); let mut created = 0;
    for f in std::mem::take(&mut mesh.faces) {
        if f.select && f.verts.len() >= 3 {
            let c = centroid(mesh, &f.verts);
            let n = face_normal(mesh, &f);
            let len = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt().max(1e-12);
            mesh.verts.push(Vert { co: [c[0]+n[0]/len*offset, c[1]+n[1]/len*offset, c[2]+n[2]/len*offset], select: true, hide: false });
            let center = mesh.verts.len() - 1;
            for i in 0..f.verts.len() {
                let mut t = f.clone();
                t.verts = vec![f.verts[i], f.verts[(i + 1) % f.verts.len()], center];
                out.push(t); created += 1;
            }
        } else { out.push(f); }
    }
    mesh.faces = out; created
}
/// Boundary edges (used by exactly one face), as directed pairs.
pub fn boundary_edges(mesh: &Mesh) -> Vec<[usize; 2]> {
    let mut counts: Vec<([usize; 2], usize)> = Vec::new();
    for f in &mesh.faces {
        for i in 0..f.verts.len() {
            let a = f.verts[i]; let b = f.verts[(i + 1) % f.verts.len()];
            let key = [a.min(b), a.max(b)];
            match counts.iter_mut().find(|(k, _)| *k == key) {
                Some(e) => e.1 += 1,
                None => counts.push((key, 1)),
            }
        }
    }
    counts.into_iter().filter(|(_, c)| *c == 1).map(|(k, _)| k).collect()
}
/// Fill holes: chain boundary edges into loops and add one n-gon each
/// (loops up to `max_sides`, 0 = unlimited). Returns faces added.
pub fn fill_holes(mesh: &mut Mesh, max_sides: usize) -> usize {
    let mut edges = boundary_edges(mesh);
    let mut added = 0;
    while let Some(first) = edges.pop() {
        let mut loopv = vec![first[0], first[1]];
        loop {
            let last = *loopv.last().unwrap();
            if last == loopv[0] { break; }
            match edges.iter().position(|e| e[0] == last || e[1] == last) {
                Some(pos) => { let e = edges.remove(pos); loopv.push(if e[0] == last { e[1] } else { e[0] }); }
                None => break,
            }
        }
        if loopv.len() > 2 && loopv.last() == Some(&loopv[0]) {
            loopv.pop();
            if max_sides == 0 || loopv.len() <= max_sides {
                mesh.faces.push(Face { verts: loopv, select: true, hide: false, smooth: false, material: 0, freestyle: false });
                added += 1;
            }
        }
    }
    added
}
/// Duplicate selected geometry in place; returns new vert count.
pub fn duplicate_selected(mesh: &mut Mesh) -> usize {
    let mut remap = vec![usize::MAX; mesh.verts.len()];
    let mut added = 0;
    for i in 0..mesh.verts.len() {
        if mesh.verts[i].select {
            let v = mesh.verts[i].clone(); mesh.verts.push(v);
            remap[i] = mesh.verts.len() - 1; added += 1;
        }
    }
    let new_edges: Vec<Edge> = mesh.edges.iter()
        .filter(|e| remap[e.v[0]] != usize::MAX && remap[e.v[1]] != usize::MAX)
        .map(|e| { let mut n = e.clone(); n.v = [remap[e.v[0]], remap[e.v[1]]]; n }).collect();
    mesh.edges.extend(new_edges);
    let new_faces: Vec<Face> = mesh.faces.iter()
        .filter(|f| f.verts.iter().all(|&i| remap[i] != usize::MAX))
        .map(|f| { let mut n = f.clone(); n.verts = f.verts.iter().map(|&i| remap[i]).collect(); n }).collect();
    mesh.faces.extend(new_faces);
    added
}
/// Separate selected faces into a new mesh, removing them here.
pub fn separate_selected(mesh: &mut Mesh) -> Mesh {
    let mut out = Mesh::default();
    let mut remap = vec![usize::MAX; mesh.verts.len()];
    let taken: Vec<Face> = {
        let mut keep = Vec::new(); let mut take = Vec::new();
        for f in std::mem::take(&mut mesh.faces) { if f.select { take.push(f); } else { keep.push(f); } }
        mesh.faces = keep; take
    };
    for f in taken {
        let mut nf = f.clone();
        for v in &mut nf.verts {
            if remap[*v] == usize::MAX {
                out.verts.push(mesh.verts[*v].clone());
                remap[*v] = out.verts.len() - 1;
            }
            *v = remap[*v];
        }
        out.faces.push(nf);
    }
    out
}
/// Rotate/reverse per-face corner data (UVs or colors share the logic).
pub fn rotate_corner_data<T: Clone>(data: &mut [Vec<T>], selected: &[bool], reverse: bool) -> usize {
    let mut n = 0;
    for (i, face) in data.iter_mut().enumerate() {
        if selected.get(i).copied().unwrap_or(false) && face.len() > 1 {
            if reverse { face.reverse(); } else { face.rotate_left(1); }
            n += 1;
        }
    }
    n
}
/// Sort selected vert indices by the chosen key (stable, deterministic
/// pseudo-random for Randomize via a fixed seed LCG).
pub fn sort_elements(mesh: &Mesh, mode: SortMode, cursor: [f32; 3], seed: u32) -> Vec<usize> {
    let mut idx: Vec<usize> = mesh.verts.iter().enumerate().filter(|(_, v)| v.select).map(|(i, _)| i).collect();
    match mode {
        SortMode::ViewZAxis => idx.sort_by(|&a, &b| mesh.verts[a].co[2].partial_cmp(&mesh.verts[b].co[2]).unwrap()),
        SortMode::ViewXAxis => idx.sort_by(|&a, &b| mesh.verts[a].co[0].partial_cmp(&mesh.verts[b].co[0]).unwrap()),
        SortMode::CursorDistance => idx.sort_by(|&a, &b| {
            let d = |i: usize| { let c = mesh.verts[i].co; (c[0]-cursor[0]).powi(2)+(c[1]-cursor[1]).powi(2)+(c[2]-cursor[2]).powi(2) };
            d(a).partial_cmp(&d(b)).unwrap()
        }),
        SortMode::Reverse => idx.reverse(),
        SortMode::Randomize => {
            let mut s = seed.max(1);
            for i in (1..idx.len()).rev() {
                s = s.wrapping_mul(1664525).wrapping_add(1013904223);
                idx.swap(i, (s as usize) % (i + 1));
            }
        }
        SortMode::Material | SortMode::Selected => {}
    }
    idx
}
/// Snap each selected vert toward the mirror of its nearest counterpart
/// across `axis` (0=x,1=y,2=z) by `factor`.
pub fn symmetry_snap(mesh: &mut Mesh, axis: usize, factor: f32) -> usize {
    let orig: Vec<[f32; 3]> = mesh.verts.iter().map(|v| v.co).collect();
    let mut n = 0;
    for i in 0..mesh.verts.len() {
        if !mesh.verts[i].select { continue; }
        let mut want = orig[i]; want[axis] = -want[axis];
        if let Some((j, _)) = orig.iter().enumerate().filter(|(j, _)| *j != i)
            .map(|(j, c)| (j, (c[0]-want[0]).powi(2)+(c[1]-want[1]).powi(2)+(c[2]-want[2]).powi(2)))
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()) {
            let mut mirrored = orig[j]; mirrored[axis] = -mirrored[axis];
            for k in 0..3 { mesh.verts[i].co[k] += (mirrored[k] - mesh.verts[i].co[k]) * factor; }
            n += 1;
        }
    }
    n
}
/// Make planar: project selected face verts onto the face's best plane
/// through its centroid, weighted by `factor`.
pub fn face_make_planar(mesh: &mut Mesh, factor: f32) {
    let faces: Vec<Vec<usize>> = mesh.faces.iter().filter(|f| f.select).map(|f| f.verts.clone()).collect();
    for verts in faces {
        let f = Face { verts: verts.clone(), ..Default::default() };
        let n = face_normal(mesh, &f);
        let len = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt();
        if len < 1e-12 { continue; }
        let n = [n[0]/len, n[1]/len, n[2]/len];
        let c = centroid(mesh, &verts);
        for i in verts {
            let d = (mesh.verts[i].co[0]-c[0])*n[0] + (mesh.verts[i].co[1]-c[1])*n[1] + (mesh.verts[i].co[2]-c[2])*n[2];
            for k in 0..3 { mesh.verts[i].co[k] -= d * n[k] * factor; }
        }
    }
}
/// Blend shape-key positions into current positions for selected verts.
pub fn blend_from_shape(mesh: &mut Mesh, shape: &[[f32; 3]], blend: f32, add: bool) {
    for (i, v) in mesh.verts.iter_mut().enumerate() {
        if v.select {
            if let Some(s) = shape.get(i) {
                for k in 0..3 {
                    v.co[k] = if add { v.co[k] + (s[k] - v.co[k]) * blend } else { v.co[k] * (1.0 - blend) + s[k] * blend };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> Mesh {
        Mesh {
            verts: vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]]
                .into_iter().map(|co| Vert { co, select: true, hide: false }).collect(),
            edges: vec![[0,1],[1,2],[2,3],[3,0]].into_iter()
                .map(|v| Edge { v, select: true, ..Default::default() }).collect(),
            faces: vec![Face { verts: vec![0,1,2,3], select: true, ..Default::default() }],
        }
    }
    #[test] fn table_complete() { assert_eq!(OPERATORS.len(), 69); assert!(operator_by_idname("MESH_OT_merge").is_some()); }
    #[test] fn subdivide_quad() { let mut m = quad(); assert_eq!(subdivide_selected_edges(&mut m), 4); assert_eq!(m.faces[0].verts.len(), 8); }
    #[test] fn triangulate_and_poke() {
        let mut m = quad(); assert_eq!(triangulate_selected(&mut m), 2);
        let mut m = quad(); assert_eq!(poke_selected(&mut m, 0.1), 4);
    }
    #[test] fn merge_and_doubles() {
        let mut m = quad(); assert_eq!(merge_selected(&mut m, MergeMode::Center, [0.0;3]), 3);
        let mut m = quad(); m.verts.push(m.verts[0].clone());
        assert_eq!(remove_doubles(&mut m, 0.001, true), 1);
    }
    #[test] fn hide_reveal_flip() {
        let mut m = quad(); assert_eq!(hide_selected(&mut m, false), 4);
        assert_eq!(reveal_hidden(&mut m, false), 4);
        assert_eq!(flip_normals(&mut m), 1); assert_eq!(m.faces[0].verts, vec![3,2,1,0]);
    }
}
