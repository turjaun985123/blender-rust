// Rust port of `source/blender/editors/physics/particle_edit.cc` (stand-ins).
pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/particle_edit.cc";
pub const ORIGINAL_LINES: u32 = 5723;
pub const STATUS: &str = "written-partial: view3d mouse/modal brush stroke, BVH shape tree, emitter mesh deflection/interpolation, depsgraph/object mode integration over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub poll: &'static str,
    pub flags: &'static [&'static str], pub props: &'static [&'static str] }
const REG_UNDO: &[&str] = &["OPTYPE_REGISTER", "OPTYPE_UNDO"];
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "PARTICLE_OT_select_all", name: "(De)select All", description: "(De)select all particles' keys", poll: "PE_poll", flags: REG_UNDO, props: &["action"] },
    OperatorDef { idname: "PARTICLE_OT_select_roots", name: "Select Roots", description: "Select roots of all visible particles", poll: "PE_poll", flags: REG_UNDO, props: &["action"] },
    OperatorDef { idname: "PARTICLE_OT_select_tips", name: "Select Tips", description: "Select tips of all visible particles", poll: "PE_poll", flags: REG_UNDO, props: &["action"] },
    OperatorDef { idname: "PARTICLE_OT_select_random", name: "Select Random", description: "Select a randomly distributed set of hair or points", poll: "PE_poll", flags: REG_UNDO, props: &["percent", "seed", "action", "type=HAIR"] },
    OperatorDef { idname: "PARTICLE_OT_select_linked", name: "Select Linked All", description: "Select all keys linked to already selected ones", poll: "PE_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_select_linked_pick", name: "Select Linked", description: "Select nearest particle from mouse pointer", poll: "PE_poll_view3d", flags: REG_UNDO, props: &["deselect", "location"] },
    OperatorDef { idname: "PARTICLE_OT_hide", name: "Hide Selected", description: "Hide selected particles", poll: "PE_poll", flags: REG_UNDO, props: &["unselected=false"] },
    OperatorDef { idname: "PARTICLE_OT_reveal", name: "Reveal", description: "Show hidden particles", poll: "PE_poll", flags: REG_UNDO, props: &["select=true"] },
    OperatorDef { idname: "PARTICLE_OT_select_less", name: "Select Less", description: "Deselect boundary selected keys of each particle", poll: "PE_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_select_more", name: "Select More", description: "Select keys linked to boundary selected keys of each particle", poll: "PE_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_rekey", name: "Rekey", description: "Change the number of keys of selected particles (root and tip keys included)", poll: "PE_hair_poll", flags: REG_UNDO, props: &["keys_number"] },
    OperatorDef { idname: "PARTICLE_OT_subdivide", name: "Subdivide", description: "Subdivide selected particles segments (adds keys)", poll: "PE_hair_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_remove_doubles", name: "Remove Doubles", description: "Remove selected particles close enough to others", poll: "PE_hair_poll", flags: REG_UNDO, props: &["threshold"] },
    OperatorDef { idname: "PARTICLE_OT_weight_set", name: "Weight Set", description: "Set the weight of selected keys", poll: "PE_poll", flags: REG_UNDO, props: &["factor"] },
    OperatorDef { idname: "PARTICLE_OT_delete", name: "Delete", description: "Delete selected particles or keys", poll: "PE_poll", flags: REG_UNDO, props: &["type=PARTICLE"] },
    OperatorDef { idname: "PARTICLE_OT_mirror", name: "Mirror", description: "Duplicate and mirror the selected particles along the local X axis", poll: "mirror_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_brush_edit", name: "Brush Edit", description: "Apply a stroke of brush to the particles", poll: "brush_edit_poll", flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_BLOCKING"], props: &["pen_flip"] },
    OperatorDef { idname: "PARTICLE_OT_shape_cut", name: "Shape Cut", description: "Cut hair to conform to the set shape object", poll: "shape_cut_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_particle_edit_toggle", name: "Particle Edit Toggle", description: "Toggle particle edit mode", poll: "particle_edit_toggle_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_edited_clear", name: "Clear Edited", description: "Undo all edition performed on the particle system", poll: "PE_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_unify_length", name: "Unify Length", description: "Make selected hair the same length", poll: "PE_hair_poll", flags: REG_UNDO, props: &[] },
];
pub const PEP_HIDE: u32 = 1 << 0;
pub const PEP_TAG: u32 = 1 << 1;
pub const PEK_SELECT: u32 = 1 << 0;
pub const PEK_HIDE: u32 = 1 << 1;
pub const PEK_TAG: u32 = 1 << 2;
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum SelectMode { Point, End, Path }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum SelectAction { Select, Deselect, Toggle }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum BrushType { Comb, Cut, Length, Puff, Add, Smooth, Weight }
#[derive(Clone, Debug, PartialEq)]
pub struct EditKey { pub co: [f32; 3], pub world_co: [f32; 3], pub flag: u32,
    pub time: f32, pub weight: f32 }
impl Default for EditKey { fn default() -> Self { EditKey { co: [0.0;3], world_co: [0.0;3],
    flag: 0, time: 0.0, weight: 1.0 } } }
impl EditKey { pub fn selected(&self) -> bool { self.flag & PEK_SELECT != 0 && self.flag & PEK_HIDE == 0 } }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditPoint { pub keys: Vec<EditKey>, pub flag: u32, pub lengths: Vec<f32> }
impl EditPoint {
    pub fn visible(&self) -> bool { self.flag & PEP_HIDE == 0 }
    pub fn is_selected(&self) -> bool { self.keys.iter().any(|k| k.selected()) }
    pub fn length(&self) -> f32 { self.keys.windows(2).map(|w| dist(w[0].co, w[1].co)).sum() }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PtCacheEdit { pub points: Vec<EditPoint>, pub edited: bool }
pub fn dist(a: [f32;3], b: [f32;3]) -> f32 {
    ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)).sqrt() }
fn lerp(a: [f32;3], b: [f32;3], t: f32) -> [f32;3] {
    [0,1,2].map(|i| a[i] + (b[i]-a[i]) * t) }
#[derive(Clone, Debug)]
pub struct PeData { pub selectmode: SelectMode, pub is_hair: bool, pub in_edit_mode: bool,
    pub has_object: bool, pub has_scene: bool, pub mirror_x: bool }
impl Default for PeData { fn default() -> Self { PeData { selectmode: SelectMode::Point,
    is_hair: true, in_edit_mode: true, has_object: true, has_scene: true, mirror_x: false } } }
pub fn pe_poll(d: &PeData) -> bool { d.has_scene && d.has_object && d.in_edit_mode }
pub fn pe_hair_poll(d: &PeData) -> bool { pe_poll(d) && d.is_hair }
pub fn pe_poll_view3d(d: &PeData, has_view3d: bool) -> bool { pe_poll(d) && has_view3d }
pub fn count_selected_keys(edit: &PtCacheEdit) -> usize {
    edit.points.iter().flat_map(|p| &p.keys).filter(|k| k.selected()).count() }
pub fn pe_minmax(edit: &PtCacheEdit) -> Option<([f32;3],[f32;3])> {
    let mut it = edit.points.iter().filter(|p| p.visible()).flat_map(|p| &p.keys);
    let first = it.next()?.co; let (mut lo, mut hi) = (first, first);
    for k in it { for a in 0..3 { lo[a] = lo[a].min(k.co[a]); hi[a] = hi[a].max(k.co[a]); } }
    Some((lo, hi)) }
fn apply_action(key: &mut EditKey, action: SelectAction) -> bool {
    let before = key.flag & PEK_SELECT != 0;
    let after = match action { SelectAction::Select => true,
        SelectAction::Deselect => false, SelectAction::Toggle => !before };
    if after { key.flag |= PEK_SELECT; } else { key.flag &= !PEK_SELECT; }
    before != after }
/// Select-all with toggle resolving to deselect if anything is selected.
pub fn select_all_exec(edit: &mut PtCacheEdit, action: SelectAction) -> bool {
    let resolved = if action == SelectAction::Toggle {
        if count_selected_keys(edit) > 0 { SelectAction::Deselect } else { SelectAction::Select }
    } else { action };
    let mut changed = false;
    for p in edit.points.iter_mut().filter(|p| p.visible()) {
        for k in &mut p.keys { changed |= apply_action(k, resolved); } }
    changed }
fn select_end_keys(edit: &mut PtCacheEdit, action: SelectAction, tip: bool) -> bool {
    let resolved = if action == SelectAction::Toggle {
        let any = edit.points.iter().filter(|p| p.visible()).any(|p| {
            let k = if tip { p.keys.last() } else { p.keys.first() };
            k.is_some_and(|k| k.selected()) });
        if any { SelectAction::Deselect } else { SelectAction::Select } } else { action };
    let mut changed = false;
    for p in edit.points.iter_mut().filter(|p| p.visible()) {
        let k = if tip { p.keys.last_mut() } else { p.keys.first_mut() };
        if let Some(k) = k { changed |= apply_action(k, resolved); } }
    changed }
pub fn select_roots_exec(edit: &mut PtCacheEdit, a: SelectAction) -> bool { select_end_keys(edit, a, false) }
pub fn select_tips_exec(edit: &mut PtCacheEdit, a: SelectAction) -> bool { select_end_keys(edit, a, true) }
pub struct Rng(u64);
impl Rng { pub fn new(seed: i32) -> Self { Rng((seed as i64 as u64) ^ 0x2545_F491_4F6C_DD1D | 1) }
    pub fn next_f32(&mut self) -> f32 { let mut x = self.0;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x;
        (x >> 40) as f32 / (1u64 << 24) as f32 } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum RandomType { Hair, Points }
pub fn select_random_exec(edit: &mut PtCacheEdit, percent: f32, seed: i32,
        select: bool, ty: RandomType) -> bool {
    let mut rng = Rng::new(seed); let mut changed = false;
    for p in edit.points.iter_mut().filter(|p| p.visible()) {
        match ty { RandomType::Hair => {
                let a = if (rng.next_f32() < percent) == select { SelectAction::Select }
                    else { SelectAction::Deselect };
                for k in &mut p.keys { changed |= apply_action(k, a); } }
            RandomType::Points => for k in &mut p.keys {
                let a = if (rng.next_f32() < percent) == select { SelectAction::Select }
                    else { SelectAction::Deselect };
                changed |= apply_action(k, a); } } }
    changed }
pub fn select_linked_exec(edit: &mut PtCacheEdit) {
    for p in edit.points.iter_mut().filter(|p| p.visible() && p.is_selected()) {
        for k in &mut p.keys { k.flag |= PEK_SELECT; } } }
pub fn deselect_all_visible(edit: &mut PtCacheEdit) {
    for p in edit.points.iter_mut().filter(|p| p.visible()) {
        for k in &mut p.keys { k.flag &= !PEK_SELECT; } } }
/// Nearest visible point/key to a 3D cursor within radius.
pub fn nearest_point_and_key(edit: &PtCacheEdit, co: [f32;3], radius: f32) -> Option<(usize, usize, f32)> {
    let mut best: Option<(usize, usize, f32)> = None;
    for (pi, p) in edit.points.iter().enumerate().filter(|(_, p)| p.visible()) {
        for (ki, k) in p.keys.iter().enumerate() {
            let d = dist(k.co, co);
            if d <= radius && best.is_none_or(|(_, _, bd)| d < bd) { best = Some((pi, ki, d)); } } }
    best }
pub fn select_linked_pick(edit: &mut PtCacheEdit, co: [f32;3], radius: f32, deselect: bool) -> bool {
    let Some((pi, _, _)) = nearest_point_and_key(edit, co, radius) else { return false };
    if !deselect { deselect_all_visible(edit); }
    for k in &mut edit.points[pi].keys {
        if deselect { k.flag &= !PEK_SELECT; } else { k.flag |= PEK_SELECT; } }
    true }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum SelectOp { Set, Add, Sub, Xor }
fn region_select(edit: &mut PtCacheEdit, screen: &[[f32;2]], inside: impl Fn([f32;2]) -> bool,
        op: SelectOp) -> bool {
    let mut idx = 0; let mut changed = false;
    for p in edit.points.iter_mut() { let visible = p.visible(); for k in &mut p.keys {
        if visible { if let Some(&s) = screen.get(idx) { if inside(s) {
            changed = true;
            match op { SelectOp::Set | SelectOp::Add => k.flag |= PEK_SELECT,
                SelectOp::Sub => k.flag &= !PEK_SELECT,
                SelectOp::Xor => k.flag ^= PEK_SELECT } } } }
        idx += 1; } }
    changed }
pub fn box_select(edit: &mut PtCacheEdit, screen: &[[f32;2]], rect: [f32;4], op: SelectOp) -> bool {
    if op == SelectOp::Set { deselect_all_visible(edit); }
    region_select(edit, screen, |s| s[0]>=rect[0] && s[0]<=rect[2] && s[1]>=rect[1] && s[1]<=rect[3], op) }
pub fn circle_select(edit: &mut PtCacheEdit, screen: &[[f32;2]], center: [f32;2], radius: f32, op: SelectOp) -> bool {
    if op == SelectOp::Set { deselect_all_visible(edit); }
    region_select(edit, screen, |s| (s[0]-center[0]).powi(2)+(s[1]-center[1]).powi(2) <= radius*radius, op) }
pub fn hide_exec(edit: &mut PtCacheEdit, unselected: bool) -> usize {
    let mut n = 0;
    for p in &mut edit.points { if p.visible() && p.is_selected() != unselected {
        p.flag |= PEP_HIDE; n += 1; } } n }
pub fn reveal_exec(edit: &mut PtCacheEdit, select: bool) -> usize {
    let mut n = 0;
    for p in &mut edit.points { if !p.visible() { p.flag &= !PEP_HIDE; n += 1;
        if select { for k in &mut p.keys { k.flag |= PEK_SELECT; } } } } n }
pub fn select_less_exec(edit: &mut PtCacheEdit) {
    for p in edit.points.iter_mut().filter(|p| p.visible()) {
        let sel: Vec<bool> = p.keys.iter().map(|k| k.selected()).collect();
        for (i, k) in p.keys.iter_mut().enumerate() {
            let boundary = sel[i] && (i == 0 || !sel[i-1] || i+1 == sel.len() || !sel[i+1]);
            if boundary { k.flag &= !PEK_SELECT; } } } }
pub fn select_more_exec(edit: &mut PtCacheEdit) {
    for p in edit.points.iter_mut().filter(|p| p.visible()) {
        let sel: Vec<bool> = p.keys.iter().map(|k| k.selected()).collect();
        for (i, k) in p.keys.iter_mut().enumerate() {
            if (i > 0 && sel[i-1]) || (i+1 < sel.len() && sel[i+1]) { k.flag |= PEK_SELECT; } } } }
/// Resample a strand to `keys_number` keys by arc length.
pub fn rekey_particle(point: &EditPoint, keys_number: usize) -> EditPoint {
    if point.keys.len() < 2 || keys_number < 2 { return point.clone(); }
    let total = point.length();
    let mut keys = Vec::with_capacity(keys_number);
    for i in 0..keys_number {
        let target = total * i as f32 / (keys_number - 1) as f32;
        let mut acc = 0.0; let mut co = point.keys.last().unwrap().co;
        let mut weight = point.keys.last().unwrap().weight;
        for w in point.keys.windows(2) { let seg = dist(w[0].co, w[1].co);
            if acc + seg >= target && seg > 0.0 { let t = (target - acc) / seg;
                co = lerp(w[0].co, w[1].co, t);
                weight = w[0].weight + (w[1].weight - w[0].weight) * t; break; }
            acc += seg; }
        keys.push(EditKey { co, world_co: co, flag: PEK_SELECT,
            time: i as f32 / (keys_number - 1) as f32, weight }); }
    EditPoint { keys, flag: point.flag, lengths: Vec::new() } }
pub fn rekey_exec(edit: &mut PtCacheEdit, keys_number: usize) -> usize {
    let mut n = 0;
    for p in edit.points.iter_mut().filter(|p| p.visible() && p.is_selected()) {
        *p = rekey_particle(p, keys_number); n += 1; } n }
pub fn subdivide_exec(edit: &mut PtCacheEdit) -> usize {
    let mut added = 0;
    for p in edit.points.iter_mut().filter(|p| p.visible() && p.is_selected()) {
        let mut keys = Vec::with_capacity(p.keys.len() * 2);
        for w in p.keys.windows(2) { keys.push(w[0].clone());
            keys.push(EditKey { co: lerp(w[0].co, w[1].co, 0.5),
                world_co: lerp(w[0].world_co, w[1].world_co, 0.5),
                flag: w[0].flag & w[1].flag & PEK_SELECT,
                time: (w[0].time + w[1].time) * 0.5,
                weight: (w[0].weight + w[1].weight) * 0.5 }); added += 1; }
        if let Some(last) = p.keys.last() { keys.push(last.clone()); }
        p.keys = keys; } added }
pub fn remove_doubles_exec(edit: &mut PtCacheEdit, threshold: f32) -> usize {
    let mut keep: Vec<EditPoint> = Vec::new(); let mut removed = 0;
    for p in edit.points.drain(..) {
        let root = p.keys.first().map(|k| k.co);
        let dup = p.is_selected() && root.is_some_and(|r| keep.iter().any(|q: &EditPoint|
            q.keys.first().is_some_and(|k| dist(k.co, r) <= threshold)));
        if dup { removed += 1; } else { keep.push(p); } }
    edit.points = keep; removed }
pub fn weight_set_exec(edit: &mut PtCacheEdit, factor: f32) -> usize {
    let mut n = 0;
    for p in edit.points.iter_mut().filter(|p| p.visible()) {
        for k in p.keys.iter_mut().filter(|k| k.selected()) { k.weight = factor; n += 1; } } n }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum DeleteType { Particle, Key }
pub fn delete_exec(edit: &mut PtCacheEdit, ty: DeleteType) -> usize {
    match ty { DeleteType::Particle => { let before = edit.points.len();
            edit.points.retain(|p| !(p.visible() && p.is_selected()));
            before - edit.points.len() }
        DeleteType::Key => { let mut n = 0;
            for p in edit.points.iter_mut().filter(|p| p.visible()) {
                let before = p.keys.len();
                p.keys.retain(|k| !k.selected()); n += before - p.keys.len(); }
            edit.points.retain(|p| !p.keys.is_empty()); n } } }
pub fn mirror_exec(edit: &mut PtCacheEdit) -> usize {
    let mirrored: Vec<EditPoint> = edit.points.iter()
        .filter(|p| p.visible() && p.is_selected()).map(|p| {
            let mut q = p.clone();
            for k in &mut q.keys { k.co[0] = -k.co[0]; k.world_co[0] = -k.world_co[0]; }
            q }).collect();
    let n = mirrored.len(); edit.points.extend(mirrored); n }
pub fn recalc_lengths(edit: &mut PtCacheEdit) {
    for p in &mut edit.points {
        p.lengths = p.keys.windows(2).map(|w| dist(w[0].co, w[1].co)).collect(); } }
pub fn update_world_cos(edit: &mut PtCacheEdit, offset: [f32;3]) {
    for p in &mut edit.points { for k in &mut p.keys {
        k.world_co = [k.co[0]+offset[0], k.co[1]+offset[1], k.co[2]+offset[2]]; } } }
/// Scale selected strands to their average length, root fixed.
pub fn unify_length_exec(edit: &mut PtCacheEdit) -> Option<f32> {
    let lens: Vec<f32> = edit.points.iter().filter(|p| p.visible() && p.is_selected())
        .map(|p| p.length()).filter(|l| *l > 0.0).collect();
    if lens.is_empty() { return None; }
    let avg = lens.iter().sum::<f32>() / lens.len() as f32;
    for p in edit.points.iter_mut().filter(|p| p.visible() && p.is_selected()) {
        let len = p.length(); if len <= 0.0 { continue; }
        let root = p.keys[0].co; let f = avg / len;
        for k in p.keys.iter_mut().skip(1) {
            k.co = [0,1,2].map(|a| root[a] + (k.co[a]-root[a]) * f); } }
    Some(avg) }
#[derive(Clone, Copy, Debug)]
pub struct Brush { pub ty: BrushType, pub size: f32, pub strength: f32, pub count: i32 }
fn falloff(d: f32, size: f32) -> f32 {
    if size <= 0.0 || d >= size { 0.0 } else { let t = 1.0 - d / size; t * t } }
/// One brush dab at `center` moving toward `delta` (comb) etc.
pub fn brush_apply(edit: &mut PtCacheEdit, brush: &Brush, center: [f32;3], delta: [f32;3]) -> usize {
    let mut touched = 0;
    match brush.ty {
        BrushType::Cut => { // shorten strands whose keys fall in radius
            for p in edit.points.iter_mut().filter(|p| p.visible()) {
                if let Some(pos) = p.keys.iter().position(|k| dist(k.co, center) < brush.size) {
                    if pos > 0 { p.keys.truncate(pos + 1); touched += 1; } } } }
        BrushType::Add => { // duplicate nearest strand offset by delta
            if let Some((pi, _, _)) = nearest_point_and_key(edit, center, brush.size) {
                for _ in 0..brush.count.max(1) { let mut q = edit.points[pi].clone();
                    for k in &mut q.keys { k.co = [k.co[0]+delta[0], k.co[1]+delta[1], k.co[2]+delta[2]]; }
                    edit.points.push(q); touched += 1; } } }
        BrushType::Smooth => {
            for p in edit.points.iter_mut().filter(|p| p.visible()) {
                let orig: Vec<[f32;3]> = p.keys.iter().map(|k| k.co).collect();
                for i in 1..orig.len().saturating_sub(1) {
                    let f = falloff(dist(orig[i], center), brush.size) * brush.strength;
                    if f > 0.0 { let avg = lerp(orig[i-1], orig[i+1], 0.5);
                        p.keys[i].co = lerp(orig[i], avg, f.min(1.0)); touched += 1; } } } }
        BrushType::Weight => {
            for p in edit.points.iter_mut().filter(|p| p.visible()) {
                for k in &mut p.keys { let f = falloff(dist(k.co, center), brush.size);
                    if f > 0.0 { k.weight = (k.weight + brush.strength * f).clamp(0.0, 1.0);
                        touched += 1; } } } }
        BrushType::Comb | BrushType::Length | BrushType::Puff => {
            for p in edit.points.iter_mut().filter(|p| p.visible()) {
                let root = p.keys.first().map(|k| k.co).unwrap_or([0.0;3]);
                for (i, k) in p.keys.iter_mut().enumerate() {
                    if i == 0 { continue; }
                    let f = falloff(dist(k.co, center), brush.size) * brush.strength;
                    if f <= 0.0 { continue; }
                    match brush.ty {
                        BrushType::Comb => { k.co = [k.co[0]+delta[0]*f, k.co[1]+delta[1]*f, k.co[2]+delta[2]*f]; }
                        BrushType::Length => { let s = 1.0 + f;
                            k.co = [0,1,2].map(|a| root[a] + (k.co[a]-root[a]) * s); }
                        _ => { let dir = [k.co[0]-root[0], k.co[1]-root[1], k.co[2]-root[2]];
                            k.co = [k.co[0]+dir[0]*f, k.co[1]+dir[1]*f, k.co[2]+dir[2]*f]; } }
                    touched += 1; } } }
    }
    if touched > 0 { edit.edited = true; }
    touched }
/// Shape cut against a plane: truncate keys beyond it.
pub fn shape_cut_exec(edit: &mut PtCacheEdit, plane_co: [f32;3], plane_no: [f32;3]) -> usize {
    let mut n = 0;
    for p in edit.points.iter_mut().filter(|p| p.visible()) {
        if let Some(pos) = p.keys.iter().position(|k|
            (k.co[0]-plane_co[0])*plane_no[0] + (k.co[1]-plane_co[1])*plane_no[1]
            + (k.co[2]-plane_co[2])*plane_no[2] > 0.0) {
            if pos > 0 { p.keys.truncate(pos); n += 1; } } } n }
pub fn particle_edit_toggle_exec(d: &mut PeData) -> bool {
    d.in_edit_mode = !d.in_edit_mode; d.in_edit_mode }
pub fn edited_clear_exec(edit: &mut PtCacheEdit, original: &PtCacheEdit) {
    *edit = original.clone(); edit.edited = false; }
#[cfg(test)] mod tests { use super::*;
    fn strand(n: usize, x: f32) -> EditPoint { EditPoint { flag: 0, lengths: vec![],
        keys: (0..n).map(|i| EditKey { co: [x, 0.0, i as f32], flag: PEK_SELECT,
            ..Default::default() }).collect() } }
    #[test] fn ops() { let mut e = PtCacheEdit { points: vec![strand(3, 0.0), strand(2, 5.0)], edited: false };
        assert_eq!(count_selected_keys(&e), 5);
        select_less_exec(&mut e); assert_eq!(count_selected_keys(&e), 1);
        select_all_exec(&mut e, SelectAction::Select);
        assert_eq!(subdivide_exec(&mut e), 3);
        assert_eq!(mirror_exec(&mut e), 2);
        assert!(unify_length_exec(&mut e).is_some());
        let mut e2 = PtCacheEdit { points: vec![strand(4, 0.0)], edited: false };
        rekey_exec(&mut e2, 2); assert_eq!(e2.points[0].keys.len(), 2); } }
