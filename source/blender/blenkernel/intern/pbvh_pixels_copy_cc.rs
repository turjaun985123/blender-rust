// Non-manifold seam bleeding fix for texture painting.
//
// Pixels just outside a UV island near a non-manifold edge would
// otherwise sample unpainted texels. For each image tile this unit
// finds destination pixels within the seam margin of a non-manifold
// edge, picks the closest painted ("brush") pixels as sources, and
// packs the copies as delta-encoded command groups bucketed by
// 64x64 seam tiles so painting only replays affected groups.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pbvh_pixels_copy.cc";
pub const ORIGINAL_LINES: usize = 711;
pub const STATUS: &str = "written-partial: Image/ImBuf acquisition and tile enumeration from DNA, PBVH pixel-node gathering from Tree (encoded rows supplied by caller), undo-tile callback wiring in paint, parallel row scans";

use std::collections::HashMap;
use std::marker::PhantomData;

pub type Float2 = [f32; 2];
pub type Int2 = [i32; 2];
pub const SEAM_TILE_BITS: i32 = 6;
pub const SEAM_TILE_SIZE: i32 = 1 << SEAM_TILE_BITS;

// ----- coordinate spaces -----
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UvSpace;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileSpace;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex<S> { pub coordinate: Float2, _space: PhantomData<S> }
impl<S> Vertex<S> {
    pub fn new(coordinate: Float2) -> Self {
        Self { coordinate, _space: PhantomData }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge<S> { pub vertex_1: Vertex<S>, pub vertex_2: Vertex<S> }
impl<S> Edge<S> {
    pub fn new(a: Float2, b: Float2) -> Self {
        Self { vertex_1: Vertex::new(a), vertex_2: Vertex::new(b) }
    }
}

pub fn convert_vertex(uv: Vertex<UvSpace>, tile_offset: Int2,
                      tile_resolution: Int2) -> Vertex<TileSpace> {
    Vertex::new([(uv.coordinate[0] - tile_offset[0] as f32) * tile_resolution[0] as f32,
                 (uv.coordinate[1] - tile_offset[1] as f32) * tile_resolution[1] as f32])
}
pub fn convert_edge(edge: Edge<UvSpace>, tile_offset: Int2,
                    tile_resolution: Int2) -> Edge<TileSpace> {
    Edge { vertex_1: convert_vertex(edge.vertex_1, tile_offset, tile_resolution),
           vertex_2: convert_vertex(edge.vertex_2, tile_offset, tile_resolution) }
}

// ----- integer rect -----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl RectI {
    pub fn empty() -> Self {
        Self { xmin: i32::MAX, xmax: i32::MIN, ymin: i32::MAX, ymax: i32::MIN }
    }
    pub fn include(&mut self, p: Int2) {
        self.xmin = self.xmin.min(p[0]); self.xmax = self.xmax.max(p[0]);
        self.ymin = self.ymin.min(p[1]); self.ymax = self.ymax.max(p[1]);
    }
    pub fn size_x(&self) -> i32 { (self.xmax - self.xmin + 1).max(0) }
    pub fn size_y(&self) -> i32 { (self.ymax - self.ymin + 1).max(0) }
}
pub fn get_bounds(edge: &Edge<TileSpace>) -> RectI {
    let mut b = RectI::empty();
    b.include([edge.vertex_1.coordinate[0] as i32,
               edge.vertex_1.coordinate[1] as i32]);
    b.include([edge.vertex_2.coordinate[0] as i32,
               edge.vertex_2.coordinate[1] as i32]);
    b
}
pub fn add_margin(bounds: &mut RectI, margin: i32) {
    bounds.xmin -= margin; bounds.xmax += margin;
    bounds.ymin -= margin; bounds.ymax += margin;
}
pub fn clamp_rect(bounds: &mut RectI, resolution: Int2) {
    bounds.xmin = bounds.xmin.max(0);
    bounds.ymin = bounds.ymin.max(0);
    bounds.xmax = bounds.xmax.min(resolution[0] - 1);
    bounds.ymax = bounds.ymax.min(resolution[1] - 1);
}

// ----- mesh input (duplicated neighbour shape) -----
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub corner_tris: Vec<[i32; 3]>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub mesh_edges: Vec<[i32; 2]>,
    pub uv_map: Vec<Float2>,
    pub edge_to_face_offsets: Vec<i32>,
    pub edge_to_face_indices: Vec<i32>,
}
impl MeshData {
    pub fn is_edge_manifold(&self, edge: usize) -> bool {
        self.edge_to_face_offsets[edge + 1] - self.edge_to_face_offsets[edge] == 2
    }
    /// Real mesh edge behind each corner-tri side, -1 for the
    /// internal diagonal of a split polygon.
    pub fn corner_tri_real_edges(&self, tri: [i32; 3]) -> [i32; 3] {
        let mut out = [-1; 3];
        for j in 0..3 {
            let (c0, c1) = (tri[j] as usize, tri[(j + 1) % 3] as usize);
            let (v0, v1) = (self.corner_verts[c0], self.corner_verts[c1]);
            let e = self.corner_edges[c0];
            if e >= 0 {
                let me = self.mesh_edges[e as usize];
                if (me[0] == v0 && me[1] == v1) || (me[0] == v1 && me[1] == v0) {
                    out[j] = e;
                }
            }
        }
        out
    }
}

#[derive(Clone, Debug, Default)]
pub struct NonManifoldUvEdges(pub Vec<Edge<UvSpace>>);
impl NonManifoldUvEdges {
    pub fn from_mesh(mesh: &MeshData) -> Self {
        let mut edges = Vec::new();
        for tri in &mesh.corner_tris {
            let real = mesh.corner_tri_real_edges(*tri);
            for j in 0..3 {
                let edge_id = real[j];
                if edge_id == -1 || mesh.is_edge_manifold(edge_id as usize) {
                    continue;
                }
                edges.push(Edge::new(mesh.uv_map[tri[j] as usize],
                                     mesh.uv_map[tri[(j + 1) % 3] as usize]));
            }
        }
        Self(edges)
    }
    pub fn extract_tile_edges(&self, tile_offset: Int2,
                              tile_resolution: Int2) -> Vec<Edge<TileSpace>> {
        self.0.iter().map(|e| convert_edge(*e, tile_offset, tile_resolution))
            .collect()
    }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
}

// ----- commands -----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CopyPixelCommand {
    pub destination: Int2,
    pub source_1: Int2,
    pub source_2: Int2,
    pub mix_factor: f32,
}
impl Default for CopyPixelCommand {
    fn default() -> Self {
        Self { destination: [0; 2], source_1: [0; 2], source_2: [0; 2],
               mix_factor: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeltaCopyPixelCommand {
    pub delta_source_1: [i8; 2],
    pub delta_source_2: [i8; 2],
    pub mix_factor: u8,
}

pub fn encode_delta(previous: &CopyPixelCommand,
                    next: &CopyPixelCommand) -> DeltaCopyPixelCommand {
    DeltaCopyPixelCommand {
        delta_source_1: [(next.source_1[0] - previous.source_1[0]) as i8,
                         (next.source_1[1] - previous.source_1[1]) as i8],
        delta_source_2: [(next.source_2[0] - next.source_1[0]) as i8,
                         (next.source_2[1] - next.source_1[1]) as i8],
        mix_factor: (next.mix_factor * 255.0) as u8,
    }
}

/// Can `next` extend a group whose last command is `previous`?
/// Destinations must step one pixel in +x and the source delta must
/// fit the signed-byte encoding.
pub fn can_be_extended(previous: &CopyPixelCommand,
                       next: &CopyPixelCommand) -> bool {
    if previous.destination[0] != next.destination[0] - 1
        || previous.destination[1] != next.destination[1] { return false; }
    let d = [previous.source_1[0] - next.source_1[0],
             previous.source_1[1] - next.source_1[1]];
    d[0].abs().max(d[1].abs()) <= 127
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopyPixelGroup {
    pub start_destination: Int2,
    pub start_source_1: Int2,
    pub start_delta_index: i64,
    pub num_deltas: i32,
}

#[derive(Clone, Debug)]
pub struct CopyPixelTile {
    pub tile_number: i32,
    pub groups: Vec<CopyPixelGroup>,
    pub command_deltas: Vec<DeltaCopyPixelCommand>,
    pub seam_tile_to_groups: HashMap<i32, std::ops::Range<usize>>,
}
impl CopyPixelTile {
    pub fn new(tile_number: i32) -> Self {
        Self { tile_number, groups: Vec::new(), command_deltas: Vec::new(),
               seam_tile_to_groups: HashMap::new() }
    }
    pub fn seam_tile_index(source: Int2, seam_tiles_x: i32) -> i32 {
        (source[0] >> SEAM_TILE_BITS) + (source[1] >> SEAM_TILE_BITS) * seam_tiles_x
    }
    pub fn build_seam_tile_map(&mut self, resolution: Int2) {
        let tiles_x = (resolution[0] + SEAM_TILE_SIZE - 1) >> SEAM_TILE_BITS;
        self.groups.sort_by_key(|g| Self::seam_tile_index(g.start_source_1, tiles_x));
        self.seam_tile_to_groups.clear();
        let mut start = 0;
        while start < self.groups.len() {
            let tile = Self::seam_tile_index(self.groups[start].start_source_1, tiles_x);
            let mut end = start + 1;
            while end < self.groups.len()
                && Self::seam_tile_index(self.groups[end].start_source_1, tiles_x) == tile {
                end += 1;
            }
            self.seam_tile_to_groups.insert(tile, start..end);
            start = end;
        }
    }
    /// (decoded bytes, encoded bytes, encoded as percent of decoded)
    pub fn compression_rate(&self) -> (usize, usize, usize) {
        let decoded = self.command_deltas.len()
            * std::mem::size_of::<CopyPixelCommand>();
        let encoded = self.groups.len() * std::mem::size_of::<CopyPixelGroup>()
            + self.command_deltas.len()
                * std::mem::size_of::<DeltaCopyPixelCommand>();
        let pct = if decoded > 0 { 100 * encoded / decoded } else { 0 };
        (decoded, encoded, pct)
    }
    pub fn print_compression_rate(&self) {
        let (d, e, pct) = self.compression_rate();
        println!("Tile {} compression rate: {}->{} = {}%",
                 self.tile_number, d, e, pct);
    }
}

#[derive(Clone, Debug, Default)]
pub struct CopyPixelTiles { pub tiles: Vec<CopyPixelTile> }
impl CopyPixelTiles {
    pub fn find_tile(&self, tile_number: i32) -> Option<&CopyPixelTile> {
        self.tiles.iter().find(|t| t.tile_number == tile_number)
    }
    pub fn clear(&mut self) { self.tiles.clear(); }
}

// ----- per-tile pixel classification -----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PixelType {
    Undecided,
    /// Painted by the brush; acts as a copy source.
    Brush,
    SelectedForCloserExamination,
    CopyFromClosestEdge,
}

#[derive(Clone, Copy, Debug)]
pub struct RowPixel {
    pub distance: f32,
    pub edge_index: i32,
    pub pixel_type: PixelType,
}
impl Default for RowPixel {
    fn default() -> Self {
        Self { distance: f32::MAX, edge_index: -1,
               pixel_type: PixelType::Undecided }
    }
}

/// Encoded pixel rows of one tile, as produced by pixel encoding:
/// runs of (start coord, row lengths).
#[derive(Clone, Debug, Default)]
pub struct EncodedTileRows {
    pub run_starts: Vec<i32>,
    pub run_start_coords: Vec<[u16; 2]>,
    pub row_lengths: Vec<u16>,
}

pub struct Rows {
    pub resolution: Int2,
    pub margin: i32,
    pub pixels: Vec<RowPixel>,
}
impl Rows {
    pub fn new(resolution: Int2, margin: i32) -> Self {
        Self { resolution, margin,
               pixels: vec![RowPixel::default();
                            (resolution[0] * resolution[1]).max(0) as usize] }
    }
    pub fn coordinate_of(&self, index: usize) -> Int2 {
        [(index as i32) % self.resolution[0],
         (index as i32) / self.resolution[0]]
    }
    fn index(&self, x: i32, y: i32) -> usize {
        (y * self.resolution[0] + x) as usize
    }

    pub fn mark_pixels_effected_by_brush(&mut self, tiles: &[EncodedTileRows]) {
        for tile in tiles {
            let runs = tile.run_starts.len().saturating_sub(1);
            for run in 0..runs {
                let (mut x, y) = (tile.run_start_coords[run][0] as i32,
                                  tile.run_start_coords[run][1] as i32);
                let (a, b) = (tile.run_starts[run] as usize,
                              tile.run_starts[run + 1] as usize);
                for &len in &tile.row_lengths[a..b] {
                    for _ in 0..len {
                        if x >= 0 && y >= 0 && x < self.resolution[0]
                            && y < self.resolution[1] {
                            let i = self.index(x, y);
                            self.pixels[i].pixel_type = PixelType::Brush;
                            self.pixels[i].distance = 0.0;
                        }
                        x += 1;
                    }
                }
            }
        }
    }

    /// Second source: closest brush pixel neighbouring the first
    /// source (or the first source itself when none exists).
    pub fn find_second_source(&self, destination: Int2,
                              first_source: Int2) -> Int2 {
        let mut found = first_source;
        let mut found_distance = f32::MAX;
        for sy in (first_source[1] - 1).max(0)
            ..=(first_source[1] + 1).min(self.resolution[1] - 1) {
            for sx in (first_source[0] - 1).max(0)
                ..=(first_source[0] + 1).min(self.resolution[0] - 1) {
                if [sx, sy] == first_source { continue; }
                if self.pixels[self.index(sx, sy)].pixel_type != PixelType::Brush {
                    continue;
                }
                let d = dist([sx as f32, sy as f32],
                             [destination[0] as f32, destination[1] as f32]);
                if d < found_distance { found_distance = d; found = [sx, sy]; }
            }
        }
        found
    }

    pub fn determine_mix_factor(&self, destination: Int2, source_1: Int2,
                                source_2: Int2, edge: &Edge<TileSpace>) -> f32 {
        if source_1 == source_2 { return 0.0; }
        let lambda = |p: Int2| closest_to_line_lambda(
            [p[0] as f32, p[1] as f32],
            edge.vertex_1.coordinate, edge.vertex_2.coordinate);
        let (ld, l1, l2) = (lambda(destination), lambda(source_1), lambda(source_2));
        if l2 == l1 { return 0.0; }
        ((ld - l1) / (l2 - l1)).clamp(0.0, 1.0)
    }

    /// Resolve one selected pixel to a copy command; false when no
    /// brush pixel lies within the margin.
    pub fn find_copy_source(&mut self, index: usize,
                            command: &mut CopyPixelCommand,
                            tile_edges: &[Edge<TileSpace>]) -> bool {
        let destination = self.coordinate_of(index);
        let mut bounds = RectI { xmin: destination[0], xmax: destination[0],
                                 ymin: destination[1], ymax: destination[1] };
        add_margin(&mut bounds, self.margin);
        clamp_rect(&mut bounds, self.resolution);
        let mut found_distance = f32::MAX;
        let mut found_source = [0; 2];
        for sy in bounds.ymin..=bounds.ymax {
            for sx in bounds.xmin..=bounds.xmax {
                if self.pixels[self.index(sx, sy)].pixel_type != PixelType::Brush {
                    continue;
                }
                let d = dist([sx as f32, sy as f32],
                             [destination[0] as f32, destination[1] as f32]);
                if d < found_distance {
                    found_distance = d;
                    found_source = [sx, sy];
                }
            }
        }
        if found_distance == f32::MAX { return false; }
        let edge_index = self.pixels[index].edge_index;
        self.pixels[index].pixel_type = PixelType::CopyFromClosestEdge;
        self.pixels[index].distance = found_distance;
        command.destination = destination;
        command.source_1 = found_source;
        command.source_2 = self.find_second_source(destination, found_source);
        command.mix_factor = if edge_index >= 0 {
            self.determine_mix_factor(destination, found_source,
                                      command.source_2,
                                      &tile_edges[edge_index as usize])
        } else { 0.0 };
        true
    }

    /// Non-brush pixels within margin of a non-manifold edge,
    /// keeping the closest edge per pixel.
    pub fn filter_pixels_for_closer_examination(
        &mut self, tile_edges: &[Edge<TileSpace>]) -> Vec<usize> {
        let mut selected = Vec::new();
        for (edge_index, edge) in tile_edges.iter().enumerate() {
            let mut bounds = get_bounds(edge);
            add_margin(&mut bounds, self.margin);
            clamp_rect(&mut bounds, self.resolution);
            for sy in bounds.ymin..=bounds.ymax {
                for sx in bounds.xmin..=bounds.xmax {
                    let index = self.index(sx, sy);
                    if self.pixels[index].pixel_type == PixelType::Brush {
                        continue;
                    }
                    let closest = closest_to_segment(
                        [sx as f32, sy as f32],
                        edge.vertex_1.coordinate, edge.vertex_2.coordinate);
                    let d = dist(closest, [sx as f32, sy as f32]);
                    if d < self.margin as f32 && d < self.pixels[index].distance {
                        if self.pixels[index].pixel_type
                            != PixelType::SelectedForCloserExamination {
                            selected.push(index);
                        }
                        self.pixels[index].pixel_type =
                            PixelType::SelectedForCloserExamination;
                        self.pixels[index].distance = d;
                        self.pixels[index].edge_index = edge_index as i32;
                    }
                }
            }
        }
        selected
    }

    /// Delta-pack resolved commands into groups, splitting at seam
    /// tile boundaries and non-extendable steps.
    pub fn pack_into(&self, selected: &[usize],
                     commands: &[CopyPixelCommand],
                     copy_tile: &mut CopyPixelTile) {
        let seam_tiles_x = (self.resolution[0] + SEAM_TILE_SIZE - 1)
            >> SEAM_TILE_BITS;
        let mut last_command: Option<CopyPixelCommand> = None;
        let mut last_seam_tile = -1;
        for (i, &index) in selected.iter().enumerate() {
            if self.pixels[index].pixel_type != PixelType::CopyFromClosestEdge {
                continue;
            }
            let command = commands[i];
            let seam_tile = CopyPixelTile::seam_tile_index(
                command.source_1, seam_tiles_x);
            let need_group = match last_command {
                None => true,
                Some(prev) => !can_be_extended(&prev, &command)
                    || seam_tile != last_seam_tile,
            };
            if need_group {
                let group = CopyPixelGroup {
                    start_destination: [command.destination[0] - 1,
                                        command.destination[1]],
                    start_source_1: command.source_1,
                    start_delta_index: copy_tile.command_deltas.len() as i64,
                    num_deltas: 0,
                };
                last_seam_tile = seam_tile;
                copy_tile.groups.push(group);
                last_command = Some(CopyPixelCommand {
                    destination: group.start_destination,
                    source_1: group.start_source_1,
                    source_2: [0; 2], mix_factor: 0.0,
                });
            }
            let delta = encode_delta(&last_command.unwrap(), &command);
            copy_tile.command_deltas.push(delta);
            copy_tile.groups.last_mut().unwrap().num_deltas += 1;
            last_command = Some(command);
        }
    }
}

fn dist(a: Float2, b: Float2) -> f32 {
    ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2)).sqrt()
}
pub fn closest_to_segment(p: Float2, a: Float2, b: Float2) -> Float2 {
    let ab = [b[0]-a[0], b[1]-a[1]];
    let len_sq = ab[0]*ab[0] + ab[1]*ab[1];
    let t = if len_sq > 0.0 {
        (((p[0]-a[0])*ab[0] + (p[1]-a[1])*ab[1]) / len_sq).clamp(0.0, 1.0)
    } else { 0.0 };
    [a[0] + ab[0]*t, a[1] + ab[1]*t]
}
pub fn closest_to_line_lambda(p: Float2, a: Float2, b: Float2) -> f32 {
    let ab = [b[0]-a[0], b[1]-a[1]];
    let len_sq = ab[0]*ab[0] + ab[1]*ab[1];
    if len_sq > 0.0 {
        ((p[0]-a[0])*ab[0] + (p[1]-a[1])*ab[1]) / len_sq
    } else { 0.0 }
}

// ----- applying copies -----
pub fn pixel_offset(width: i32, coordinate: Int2) -> usize {
    ((coordinate[1] as i64 * width as i64 + coordinate[0] as i64) * 4) as usize
}

pub trait PixelBuffer {
    fn read_pixel(&self, width: i32, coordinate: Int2) -> [f32; 4];
    fn write_pixel(&mut self, width: i32, coordinate: Int2, value: [f32; 4]);
}
impl PixelBuffer for [f32] {
    fn read_pixel(&self, width: i32, c: Int2) -> [f32; 4] {
        let o = pixel_offset(width, c);
        [self[o], self[o+1], self[o+2], self[o+3]]
    }
    fn write_pixel(&mut self, width: i32, c: Int2, v: [f32; 4]) {
        let o = pixel_offset(width, c);
        self[o..o+4].copy_from_slice(&v);
    }
}
impl PixelBuffer for [u8] {
    fn read_pixel(&self, width: i32, c: Int2) -> [f32; 4] {
        let o = pixel_offset(width, c);
        [self[o] as f32 / 255.0, self[o+1] as f32 / 255.0,
         self[o+2] as f32 / 255.0, self[o+3] as f32 / 255.0]
    }
    fn write_pixel(&mut self, width: i32, c: Int2, v: [f32; 4]) {
        let o = pixel_offset(width, c);
        for i in 0..4 {
            self[o+i] = (v[i].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
}

pub fn copy_pixels_in_groups<B: PixelBuffer + ?Sized>(
    buffer: &mut B, width: i32, groups: &[CopyPixelGroup],
    command_deltas: &[DeltaCopyPixelCommand]) {
    for group in groups {
        let mut command = CopyPixelCommand {
            destination: group.start_destination,
            source_1: group.start_source_1,
            source_2: group.start_source_1,
            mix_factor: 0.0,
        };
        let start = group.start_delta_index as usize;
        for delta in &command_deltas[start..start + group.num_deltas as usize] {
            command.destination[0] += 1;
            command.source_1 = [command.source_1[0] + delta.delta_source_1[0] as i32,
                                command.source_1[1] + delta.delta_source_1[1] as i32];
            command.source_2 = [command.source_1[0] + delta.delta_source_2[0] as i32,
                                command.source_1[1] + delta.delta_source_2[1] as i32];
            command.mix_factor = delta.mix_factor as f32 / 255.0;
            let c1 = buffer.read_pixel(width, command.source_1);
            let c2 = buffer.read_pixel(width, command.source_2);
            let dst = [0,1,2,3].map(|i| c1[i] + (c2[i] - c1[i]) * command.mix_factor);
            buffer.write_pixel(width, command.destination, dst);
        }
    }
}

impl CopyPixelTile {
    pub fn copy_pixels_float(&self, buffer: &mut [f32], width: i32,
                             group_range: std::ops::Range<usize>) {
        copy_pixels_in_groups(buffer, width, &self.groups[group_range],
                              &self.command_deltas);
    }
    pub fn copy_pixels_byte(&self, buffer: &mut [u8], width: i32,
                            group_range: std::ops::Range<usize>) {
        copy_pixels_in_groups(buffer, width, &self.groups[group_range],
                              &self.command_deltas);
    }
}

/// One tile's inputs for `copy_update`.
pub struct TileCopyInput {
    pub tile_number: i32,
    pub udim_offset: Int2,
    pub resolution: Int2,
    pub encoded_rows: Vec<EncodedTileRows>,
}

/// Rebuild all copy tiles. Returns empty when the mesh has no
/// non-manifold edges (the common early-out).
pub fn copy_update(mesh: &MeshData, seam_margin: i32,
                   tiles: &[TileCopyInput]) -> CopyPixelTiles {
    let mut result = CopyPixelTiles::default();
    let non_manifold = NonManifoldUvEdges::from_mesh(mesh);
    if non_manifold.is_empty() { return result; }
    for tile in tiles {
        let tile_edges = non_manifold.extract_tile_edges(
            tile.udim_offset, tile.resolution);
        let mut copy_tile = CopyPixelTile::new(tile.tile_number);
        let mut rows = Rows::new(tile.resolution, seam_margin);
        rows.mark_pixels_effected_by_brush(&tile.encoded_rows);
        let selected = rows.filter_pixels_for_closer_examination(&tile_edges);
        let mut commands = vec![CopyPixelCommand::default(); selected.len()];
        for (i, &index) in selected.iter().enumerate() {
            rows.find_copy_source(index, &mut commands[i], &tile_edges);
        }
        rows.pack_into(&selected, &commands, &mut copy_tile);
        copy_tile.build_seam_tile_map(tile.resolution);
        result.tiles.push(copy_tile);
    }
    result
}

/// Replay copies for seam tiles flagged modified, reporting undo
/// spans `(x_start, x_end, y)` before each group is applied.
pub fn copy_pixels(tiles: &CopyPixelTiles, tile_number: i32,
                   buffer: &mut [f32], width: i32,
                   seam_tiles_modified: &[bool],
                   mut push_undo_tiles: impl FnMut(i32, i32, i32)) {
    let Some(tile) = tiles.find_tile(tile_number) else { return };
    for (&seam_tile, range) in &tile.seam_tile_to_groups {
        if !seam_tiles_modified.get(seam_tile as usize).copied().unwrap_or(false) {
            continue;
        }
        for group in &tile.groups[range.clone()] {
            push_undo_tiles(group.start_destination[0] + 1,
                            group.start_destination[0] + group.num_deltas,
                            group.start_destination[1]);
        }
        tile.copy_pixels_float(buffer, width, range.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delta_roundtrip_and_extension() {
        let prev = CopyPixelCommand{destination:[4,2],source_1:[4,2],
                                    source_2:[5,2],mix_factor:0.0};
        let next = CopyPixelCommand{destination:[5,2],source_1:[5,2],
                                    source_2:[5,3],mix_factor:0.5};
        assert!(can_be_extended(&prev, &next));
        let d = encode_delta(&prev, &next);
        assert_eq!(d.delta_source_1, [1,0]);
        assert_eq!(d.delta_source_2, [0,1]);
        assert_eq!(d.mix_factor, 127);
        let far = CopyPixelCommand{destination:[5,2],source_1:[200,2],
                                   source_2:[200,2],mix_factor:0.0};
        assert!(!can_be_extended(&prev, &far));
    }
    #[test]
    fn rect_margin_clamp() {
        let edge = Edge::<TileSpace>::new([1.5, 2.5], [5.5, 2.5]);
        let mut b = get_bounds(&edge);
        assert_eq!((b.xmin, b.xmax, b.ymin, b.ymax), (1, 5, 2, 2));
        add_margin(&mut b, 3);
        clamp_rect(&mut b, [8, 8]);
        assert_eq!((b.xmin, b.xmax, b.ymin, b.ymax), (0, 8 - 1, 0, 5));
    }
    #[test]
    fn seam_tile_index_buckets() {
        assert_eq!(CopyPixelTile::seam_tile_index([0,0], 4), 0);
        assert_eq!(CopyPixelTile::seam_tile_index([64,0], 4), 1);
        assert_eq!(CopyPixelTile::seam_tile_index([0,64], 4), 4);
    }
    #[test]
    fn copy_bleeds_across_edge() {
        // 8x4 tile: brush pixels in column 3, non-manifold edge
        // along x=3.5; margin 2 should fill columns 4..5 from col 3.
        let mut rows = Rows::new([8,4], 2);
        let encoded = EncodedTileRows {
            run_starts: vec![0,1,2,3,4],
            run_start_coords: vec![[3,0],[3,1],[3,2],[3,3]],
            row_lengths: vec![1,1,1,1],
        };
        rows.mark_pixels_effected_by_brush(&[encoded]);
        let edges = vec![Edge::<TileSpace>::new([3.5,0.0],[3.5,4.0])];
        let selected = rows.filter_pixels_for_closer_examination(&edges);
        assert!(!selected.is_empty());
        let mut commands = vec![CopyPixelCommand::default(); selected.len()];
        for (i, &idx) in selected.iter().enumerate() {
            rows.find_copy_source(idx, &mut commands[i], &edges);
        }
        let mut tile = CopyPixelTile::new(1001);
        rows.pack_into(&selected, &commands, &mut tile);
        tile.build_seam_tile_map([8,4]);
        assert!(!tile.command_deltas.is_empty());
        // Apply to a buffer where column 3 is red, rest black.
        let mut buf = vec![0.0f32; 8*4*4];
        for y in 0..4 { buf[(y*8+3)*4] = 1.0; buf[(y*8+3)*4+3] = 1.0; }
        tile.copy_pixels_float(&mut buf, 8, 0..tile.groups.len());
        assert_eq!(buf[(1*8+4)*4], 1.0); // bled right of the edge
    }
    #[test]
    fn manifold_mesh_early_out() {
        let mesh = MeshData::default();
        let tiles = copy_update(&mesh, 4, &[]);
        assert!(tiles.tiles.is_empty());
    }
}
