//! Retiming key operators and key selection/mouse-over logic over a
//! strip stand-in. Key flags verified against DNA_sequence_types.h.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_retiming.cc";
pub const ORIGINAL_LINES: u32 = 1093;
pub const STATUS: &str = "written-partial: seq retiming internals (key storage in DNA, strip length recomputation, fake-key realization in transform) modelled locally; operator tables and key/segment logic complete";

pub const SEQ_RETIMING_FLAG_NONE: u32 = 0;
pub const SEQ_SPEED_TRANSITION_IN: u32 = 1 << 0;
pub const SEQ_SPEED_TRANSITION_OUT: u32 = 1 << 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeqRetimingKey {
    pub timeline_frame: i32,
    pub strip_frame: f32,
    pub flag: u32,
    pub selected: bool,
}
impl SeqRetimingKey {
    pub fn new(timeline_frame: i32, strip_frame: f32) -> Self {
        Self { timeline_frame, strip_frame, flag: SEQ_RETIMING_FLAG_NONE, selected: false }
    }
    pub fn is_transition_in(&self) -> bool { self.flag & SEQ_SPEED_TRANSITION_IN != 0 }
    pub fn is_transition_out(&self) -> bool { self.flag & SEQ_SPEED_TRANSITION_OUT != 0 }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub name: String, pub selected: bool, pub locked: bool,
    pub start: i32, pub end: i32,
    pub show_retiming_keys: bool,
    pub keys: Vec<SeqRetimingKey>,
}
impl Strip {
    pub fn new(name: &str, start: i32, end: i32) -> Self {
        Self { name: name.into(), selected: false, locked: false, start, end,
               show_retiming_keys: false,
               keys: vec![SeqRetimingKey::new(start, 0.0),
                          SeqRetimingKey::new(end, (end - start) as f32)] }
    }
    pub fn ensure_left_and_right_keys(&mut self) {
        if self.keys.first().map(|k| k.timeline_frame) != Some(self.start) {
            self.keys.insert(0, SeqRetimingKey::new(self.start, 0.0));
        }
        if self.keys.last().map(|k| k.timeline_frame) != Some(self.end) {
            let sf = (self.end - self.start) as f32;
            self.keys.push(SeqRetimingKey::new(self.end, sf));
        }
        self.keys.sort_by_key(|k| k.timeline_frame);
    }
    /// Interpolated strip-local frame at a timeline frame.
    pub fn strip_frame_at(&self, frame: i32) -> f32 {
        if self.keys.is_empty() { return (frame - self.start) as f32; }
        for pair in self.keys.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if frame >= a.timeline_frame && frame <= b.timeline_frame {
                let span = (b.timeline_frame - a.timeline_frame).max(1) as f32;
                let t = (frame - a.timeline_frame) as f32 / span;
                return a.strip_frame + (b.strip_frame - a.strip_frame) * t;
            }
        }
        if frame < self.keys[0].timeline_frame { self.keys[0].strip_frame }
        else { self.keys[self.keys.len() - 1].strip_frame }
    }
    pub fn add_key(&mut self, frame: i32) -> Option<usize> {
        if frame <= self.start || frame >= self.end { return None; }
        if let Some(pos) = self.keys.iter().position(|k| k.timeline_frame == frame) {
            return Some(pos);
        }
        let sf = self.strip_frame_at(frame);
        let pos = self.keys.partition_point(|k| k.timeline_frame < frame);
        self.keys.insert(pos, SeqRetimingKey::new(frame, sf));
        Some(pos)
    }
    /// Segment speed as percent: strip frames per timeline frame * 100.
    pub fn segment_speed(&self, index: usize) -> Option<f32> {
        let a = self.keys.get(index)?;
        let b = self.keys.get(index + 1)?;
        let span = (b.timeline_frame - a.timeline_frame) as f32;
        if span == 0.0 { return None; }
        Some((b.strip_frame - a.strip_frame) / span * 100.0)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled }

pub fn retiming_poll(has_editing: bool, has_active_strip: bool) -> bool {
    has_editing && has_active_strip
}
pub fn sequencer_retiming_data_show_exec(strips: &mut [Strip]) -> OpStatus {
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected) {
        s.show_retiming_keys = true;
        s.ensure_left_and_right_keys();
        changed = true;
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn sequencer_retiming_reset_exec(strips: &mut [Strip]) -> OpStatus {
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected && !s.locked) {
        s.keys = vec![SeqRetimingKey::new(s.start, 0.0),
                      SeqRetimingKey::new(s.end, (s.end - s.start) as f32)];
        changed = true;
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn sequencer_retiming_key_add_exec(strips: &mut [Strip], timeline_frame: i32) -> OpStatus {
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected && !s.locked) {
        s.ensure_left_and_right_keys();
        if s.add_key(timeline_frame).is_some() { changed = true; }
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
/// Freeze frame: two keys at one strip frame, `duration` apart.
pub fn freeze_frame_add_new_for_strip(strip: &mut Strip, frame: i32, duration: i32) -> bool {
    if duration <= 0 { return false; }
    strip.ensure_left_and_right_keys();
    let Some(first) = strip.add_key(frame) else { return false };
    let sf = strip.keys[first].strip_frame;
    // Shift following keys right to make room, then pin the second key.
    for k in strip.keys.iter_mut().skip(first + 1) { k.timeline_frame += duration; }
    strip.end += duration;
    strip.keys.insert(first + 1, SeqRetimingKey::new(frame + duration, sf));
    true
}
pub fn sequencer_retiming_freeze_frame_add_exec(strips: &mut [Strip], frame: i32, duration: i32) -> OpStatus {
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected && !s.locked) {
        if freeze_frame_add_new_for_strip(s, frame, duration) { changed = true; }
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
/// Speed transition: keys flagged in/out spanning `duration`.
pub fn transition_add_new_for_strip(strip: &mut Strip, frame: i32, duration: i32) -> bool {
    if duration <= 0 { return false; }
    strip.ensure_left_and_right_keys();
    let Some(first) = strip.add_key(frame) else { return false };
    strip.keys[first].flag |= SEQ_SPEED_TRANSITION_IN;
    if strip.add_key(frame + duration).is_none() { return false; }
    let pos = strip.keys.iter().position(|k| k.timeline_frame == frame + duration).unwrap();
    strip.keys[pos].flag |= SEQ_SPEED_TRANSITION_OUT;
    true
}
pub fn sequencer_retiming_transition_add_exec(strips: &mut [Strip], frame: i32, duration: i32) -> OpStatus {
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected && !s.locked) {
        if transition_add_new_for_strip(s, frame, duration) { changed = true; }
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn sequencer_retiming_key_delete_exec(strips: &mut [Strip]) -> OpStatus {
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| !s.locked) {
        let before = s.keys.len();
        // End keys are structural and never deleted.
        let last = s.keys.len().saturating_sub(1);
        s.keys = s.keys.iter().enumerate()
            .filter(|(i, k)| *i == 0 || *i == last || !k.selected)
            .map(|(_, k)| *k).collect();
        if s.keys.len() != before { changed = true; }
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
/// Set a segment's speed (percent) by moving its end key in time.
pub fn segment_speed_set(strip: &mut Strip, index: usize, speed_percent: f32) -> bool {
    if speed_percent <= 0.0 || index + 1 >= strip.keys.len() { return false; }
    let a = strip.keys[index];
    let b = strip.keys[index + 1];
    let strip_span = b.strip_frame - a.strip_frame;
    if strip_span == 0.0 { return false; }
    let new_span = (strip_span / (speed_percent / 100.0)).round() as i32;
    let delta = (a.timeline_frame + new_span.max(1)) - b.timeline_frame;
    for k in strip.keys.iter_mut().skip(index + 1) { k.timeline_frame += delta; }
    strip.end += delta;
    true
}
pub fn sequencer_retiming_segment_speed_set_exec(strips: &mut [Strip], speed: f32) -> OpStatus {
    let mut changed = false;
    for s in strips.iter_mut().filter(|s| s.selected && !s.locked) {
        // Apply to the segment starting at a selected key, else first segment.
        let index = s.keys.iter().position(|k| k.selected).unwrap_or(0);
        if segment_speed_set(s, index, speed) { changed = true; }
    }
    if changed { OpStatus::Finished } else { OpStatus::Cancelled }
}
pub fn retiming_key_mouseover_threshold(ui_scale: f32) -> f32 { 16.0 * ui_scale }
/// Nearest key within threshold pixels of the mouse frame position.
pub fn retiming_mouseover_key_get<'a>(
    strip: &'a Strip, mouse_frame: f32, pixel_size_frames: f32, ui_scale: f32,
) -> Option<usize> {
    let threshold = retiming_key_mouseover_threshold(ui_scale) * pixel_size_frames;
    strip.keys.iter().enumerate()
        .map(|(i, k)| (i, (k.timeline_frame as f32 - mouse_frame).abs()))
        .filter(|(_, d)| *d <= threshold)
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .map(|(i, _)| i)
}
pub fn is_mouse_over_retiming_keys_box(
    strip: &Strip, mouse_frame: f32, mouse_channel: f32, channel: i32,
) -> bool {
    mouse_frame >= strip.start as f32 && mouse_frame <= strip.end as f32
        && mouse_channel >= channel as f32 && mouse_channel < (channel + 1) as f32
}
/// Select a key and every following key (retiming selection behaviour).
pub fn select_key_and_following(strip: &mut Strip, index: usize) {
    for (i, k) in strip.keys.iter_mut().enumerate() { k.selected = i >= index; }
}
pub fn realize_fake_keys_in_rect(strip: &mut Strip, rect_min: f32, rect_max: f32) -> usize {
    // Fake keys are the implicit end keys; realizing materializes any
    // missing end key inside the rect.
    let before = strip.keys.len();
    if (strip.start as f32) >= rect_min && (strip.start as f32) <= rect_max
        || (strip.end as f32) >= rect_min && (strip.end as f32) <= rect_max {
        strip.ensure_left_and_right_keys();
    }
    strip.keys.len() - before
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub poll: &'static str, pub flag: &'static str, pub properties: &'static [&'static str],
}
const FLAG: &str = "OPTYPE_REGISTER | OPTYPE_UNDO";
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "SEQUENCER_OT_retiming_show", name: "Retime Strips",
        description: "Show retiming keys in selected strips",
        poll: "sequencer_editing_initialized_and_active", flag: FLAG, properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_retiming_reset", name: "Reset Retiming",
        description: "Reset strip retiming", poll: "retiming_poll", flag: FLAG, properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_retiming_key_add", name: "Add Retiming Key",
        description: "Add retiming Key", poll: "retiming_poll", flag: FLAG,
        properties: &["timeline_frame:int(range 0..INT_MAX)"] },
    OperatorDef { idname: "SEQUENCER_OT_retiming_freeze_frame_add", name: "Add Freeze Frame",
        description: "Add freeze frame", poll: "retiming_poll", flag: FLAG,
        properties: &["duration:int(range 0..INT_MAX)"] },
    OperatorDef { idname: "SEQUENCER_OT_retiming_transition_add", name: "Add Speed Transition",
        description: "Add smooth transition between 2 retimed segments", poll: "retiming_poll",
        flag: FLAG, properties: &["duration:int(range 0..INT_MAX)"] },
    OperatorDef { idname: "SEQUENCER_OT_retiming_key_delete", name: "Delete Retiming Keys",
        description: "Delete selected retiming keys from the sequencer", poll: "retiming_poll",
        flag: FLAG, properties: &[] },
    OperatorDef { idname: "SEQUENCER_OT_retiming_segment_speed_set", name: "Set Speed",
        description: "Set speed of retimed segment", poll: "retiming_poll", flag: FLAG,
        properties: &["speed:float(default 100, range 0.001..FLT_MAX, soft 0.1..)"] },
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn key_and_speed() {
        let mut s = Strip::new("a", 1, 101);
        s.selected = true;
        assert_eq!(sequencer_retiming_key_add_exec(std::slice::from_mut(&mut s), 51), OpStatus::Finished);
        assert_eq!(s.keys.len(), 3);
        assert_eq!(s.segment_speed(0), Some(100.0));
        assert!(segment_speed_set(&mut s, 0, 200.0));
        assert_eq!(s.keys[1].timeline_frame, 26);
    }
    #[test] fn freeze_and_delete() {
        let mut s = Strip::new("a", 1, 101);
        assert!(freeze_frame_add_new_for_strip(&mut s, 51, 10));
        assert_eq!(s.segment_speed(1), Some(0.0));
        s.keys[1].selected = true;
        assert_eq!(sequencer_retiming_key_delete_exec(std::slice::from_mut(&mut s)), OpStatus::Finished);
        assert_eq!(OPERATORS.len(), 7);
    }
}
