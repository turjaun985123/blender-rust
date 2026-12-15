//! In-preview text-strip editing: cursor, selection, clipboard, operators.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_text_edit.cc";
pub const ORIGINAL_LINES: u32 = 1039;
pub const STATUS: &str = "written-partial: preview hit-testing, IME/modal cursor-set and system clipboard are stand-ins; text model and operator definitions complete";
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum OperatorStatus { Finished, Cancelled }
#[derive(Debug, Clone, PartialEq)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str, pub description: &'static str, pub flag: u32, pub poll: &'static str, pub properties: &'static [&'static str] }
pub const OPTYPE_REGISTER: u32 = 1; pub const OPTYPE_UNDO: u32 = 2;
pub const MOVE_TYPE_ITEMS: &[(i32,&str,&str)] = &[(0,"LINE_BEGIN","Line Begin"),(1,"LINE_END","Line End"),(2,"TEXT_BEGIN","Text Begin"),(3,"TEXT_END","Text End"),(4,"PREVIOUS_CHARACTER","Previous Character"),(5,"NEXT_CHARACTER","Next Character"),(6,"PREVIOUS_WORD","Previous Word"),(7,"NEXT_WORD","Next Word"),(8,"PREVIOUS_LINE","Previous Line"),(9,"NEXT_LINE","Next Line")];
pub const DELETE_TYPE_ITEMS: &[(i32,&str,&str)] = &[(0,"NEXT_OR_SELECTION","Next or Selection"),(1,"PREVIOUS_OR_SELECTION","Previous or Selection")];
macro_rules! op { ($n:expr,$i:expr,$d:expr,$f:expr,$p:expr,$pr:expr) => { OperatorDef{name:$n,idname:$i,description:$d,flag:$f,poll:$p,properties:$pr} } }
pub const OPERATORS: &[OperatorDef] = &[
    op!("Select All","SEQUENCER_OT_text_select_all","Select all characters",OPTYPE_UNDO,"sequencer_text_editing_active_poll",&[]),
    op!("Deselect All","SEQUENCER_OT_text_deselect_all","Deselect all characters",OPTYPE_UNDO,"sequencer_text_editing_active_poll",&[]),
    op!("Copy Text","SEQUENCER_OT_text_edit_copy","Copy text to clipboard",OPTYPE_UNDO,"sequencer_text_editing_active_poll",&[]),
    op!("Cut Text","SEQUENCER_OT_text_edit_cut","Cut text to clipboard",OPTYPE_UNDO,"sequencer_text_editing_active_poll",&[]),
    op!("Paste Text","SEQUENCER_OT_text_edit_paste","Paste text from clipboard",OPTYPE_UNDO,"sequencer_text_editing_active_poll",&[]),
    op!("Move Cursor","SEQUENCER_OT_text_cursor_move","Move cursor in text",OPTYPE_REGISTER|OPTYPE_UNDO,"sequencer_text_editing_active_poll",&["type:enum=LINE_BEGIN","select_text:bool skip_save"]),
    op!("Delete Text","SEQUENCER_OT_text_delete","Delete text at cursor position",OPTYPE_UNDO,"sequencer_text_editing_active_poll",&["type:enum=NEXT_OR_SELECTION"]),
    op!("Insert Text","SEQUENCER_OT_text_insert","Insert text at cursor position",OPTYPE_UNDO,"sequencer_text_editing_active_poll",&["string:string maxlength=512"]),
    op!("Insert Line Break","SEQUENCER_OT_text_line_break","Insert line break at cursor position",OPTYPE_UNDO,"sequencer_text_editing_active_poll",&[]),
    op!("Set Cursor","SEQUENCER_OT_text_cursor_set","Set cursor position in text",OPTYPE_REGISTER|OPTYPE_UNDO,"sequencer_text_editing_active_poll",&["select_text:bool skip_save"]),
    op!("Edit Text","SEQUENCER_OT_text_edit_mode_toggle","Toggle text editing",OPTYPE_UNDO,"sequencer_text_editing_poll",&[]),
];
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct CharInfo { pub ch: char, pub offset: usize, pub line: usize, pub column: usize }
#[derive(Debug, Clone, PartialEq)]
pub struct TextVars { pub text: String, pub cursor_offset: usize, pub selection_start: Option<usize>, pub editing_active: bool, pub is_text_strip: bool }
impl TextVars {
    pub fn new(text: impl Into<String>) -> Self { let t=text.into(); let n=t.chars().count(); Self{text:t,cursor_offset:n,selection_start:None,editing_active:false,is_text_strip:true} }
    pub fn chars(&self) -> Vec<char> { self.text.chars().collect() }
    pub fn lines(&self) -> Vec<Vec<char>> { self.text.split('\n').map(|l| l.chars().collect()).collect() }
    pub fn text_len_bytes(&self) -> usize { self.text.len() }
}
pub fn sequencer_text_editing_poll(active: Option<&TextVars>) -> bool { active.map(|t| t.is_text_strip).unwrap_or(false) }
pub fn sequencer_text_editing_active_poll(active: Option<&TextVars>) -> bool { active.map(|t| t.is_text_strip && t.editing_active).unwrap_or(false) }
pub fn strip_text_cursor_offset_to_position(data: &TextVars, cursor_offset: usize) -> (usize, usize) {
    let mut line=0; let mut col=0;
    for (i,ch) in data.text.chars().enumerate() { if i>=cursor_offset { break; } if ch=='\n' { line+=1; col=0; } else { col+=1; } }
    (col,line)
}
pub fn cursor_position_to_offset(data: &TextVars, pos: (usize,usize)) -> usize {
    let lines=data.lines(); let y=pos.1.min(lines.len().saturating_sub(1));
    let mut off=0; for l in &lines[..y] { off+=l.len()+1; } off+pos.0.min(lines[y].len())
}
pub fn character_at_cursor_offset_get(data: &TextVars, offset: usize) -> Option<CharInfo> {
    let (col,line)=strip_text_cursor_offset_to_position(data,offset);
    data.text.chars().nth(offset).map(|ch| CharInfo{ch,offset,line,column:col})
}
pub fn character_at_cursor_pos_get(data: &TextVars, pos: (usize,usize)) -> Option<CharInfo> { character_at_cursor_offset_get(data,cursor_position_to_offset(data,pos)) }
pub fn text_selection_cancel(data: &mut TextVars) { data.selection_start=None; }
pub fn strip_text_selection_range_get(data: &TextVars) -> Option<(usize,usize)> {
    data.selection_start.map(|s| (s.min(data.cursor_offset), s.max(data.cursor_offset))).filter(|(a,b)| a!=b)
}
pub fn text_has_selection(data: &TextVars) -> bool { strip_text_selection_range_get(data).is_some() }
pub fn text_runtime_update(data: &mut TextVars) { let n=data.text.chars().count(); data.cursor_offset=data.cursor_offset.min(n); if let Some(s)=data.selection_start { data.selection_start=Some(s.min(n)); } }
fn replace_range(data: &mut TextVars, a: usize, b: usize, insert: &str) {
    let chars=data.chars(); let mut out: String=chars[..a].iter().collect(); out.push_str(insert); out.extend(&chars[b..]); data.text=out;
}
pub fn delete_selected_text(data: &mut TextVars) -> bool {
    if let Some((a,b))=strip_text_selection_range_get(data) { replace_range(data,a,b,""); data.cursor_offset=a; data.selection_start=None; true } else { false }
}
pub fn text_insert(data: &mut TextVars, buf: &str) -> bool {
    delete_selected_text(data); let at=data.cursor_offset; replace_range(data,at,at,buf);
    data.cursor_offset=at+buf.chars().count(); text_runtime_update(data); true
}
pub fn sequencer_text_select_all_exec(data: &mut TextVars) -> OperatorStatus { data.selection_start=Some(0); data.cursor_offset=data.text.chars().count(); OperatorStatus::Finished }
pub fn sequencer_text_deselect_all_exec(data: &mut TextVars) -> OperatorStatus { text_selection_cancel(data); OperatorStatus::Finished }
pub fn text_edit_copy(data: &TextVars) -> String {
    match strip_text_selection_range_get(data) { Some((a,b))=>data.chars()[a..b].iter().collect(), None=>String::new() }
}
pub fn sequencer_text_edit_cut_exec(data: &mut TextVars, clipboard: &mut String) -> OperatorStatus {
    let s=text_edit_copy(data); if s.is_empty() { return OperatorStatus::Cancelled; } *clipboard=s; delete_selected_text(data); OperatorStatus::Finished
}
pub fn sequencer_text_edit_paste_exec(data: &mut TextVars, clipboard: &str) -> OperatorStatus {
    if clipboard.is_empty() { OperatorStatus::Cancelled } else { text_insert(data,clipboard); OperatorStatus::Finished }
}
pub fn is_whitespace_transition(a: char, b: char) -> bool { a.is_whitespace() != b.is_whitespace() }
pub fn cursor_move_by_character(data: &TextVars, pos: (usize,usize), offset: i32) -> (usize,usize) {
    let off=cursor_position_to_offset(data,pos) as i32+offset;
    strip_text_cursor_offset_to_position(data, off.clamp(0,data.text.chars().count() as i32) as usize)
}
pub fn cursor_move_by_line(data: &TextVars, pos: (usize,usize), offset: i32) -> (usize,usize) {
    let lines=data.lines(); let y=(pos.1 as i32+offset).clamp(0,lines.len().saturating_sub(1) as i32) as usize;
    (pos.0.min(lines[y].len()),y)
}
pub fn cursor_move_line_end(data: &TextVars, pos: (usize,usize)) -> (usize,usize) { let lines=data.lines(); (lines[pos.1.min(lines.len()-1)].len(),pos.1) }
fn word_move(data: &TextVars, pos: (usize,usize), dir: i32) -> (usize,usize) {
    let chars=data.chars(); let mut i=cursor_position_to_offset(data,pos) as i32;
    if dir>0 { while (i as usize)<chars.len() && chars[i as usize].is_whitespace() { i+=1; } while (i as usize)<chars.len() && !chars[i as usize].is_whitespace() { i+=1; } }
    else { i-=1; while i>=0 && chars[i as usize].is_whitespace() { i-=1; } while i>=0 && !chars[i as usize].is_whitespace() { i-=1; } i+=1; }
    strip_text_cursor_offset_to_position(data,i.clamp(0,chars.len() as i32) as usize)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum CursorMoveType { LineBegin, LineEnd, TextBegin, TextEnd, PrevChar, NextChar, PrevWord, NextWord, PrevLine, NextLine }
pub fn sequencer_text_cursor_move_exec(data: &mut TextVars, kind: CursorMoveType, select_text: bool) -> OperatorStatus {
    if select_text && data.selection_start.is_none() { data.selection_start=Some(data.cursor_offset); }
    if !select_text { data.selection_start=None; }
    let pos=strip_text_cursor_offset_to_position(data,data.cursor_offset);
    let new=match kind { CursorMoveType::LineBegin=>(0,pos.1), CursorMoveType::LineEnd=>cursor_move_line_end(data,pos),
        CursorMoveType::TextBegin=>(0,0), CursorMoveType::TextEnd=>strip_text_cursor_offset_to_position(data,data.text.chars().count()),
        CursorMoveType::PrevChar=>cursor_move_by_character(data,pos,-1), CursorMoveType::NextChar=>cursor_move_by_character(data,pos,1),
        CursorMoveType::PrevWord=>word_move(data,pos,-1), CursorMoveType::NextWord=>word_move(data,pos,1),
        CursorMoveType::PrevLine=>cursor_move_by_line(data,pos,-1), CursorMoveType::NextLine=>cursor_move_by_line(data,pos,1) };
    data.cursor_offset=cursor_position_to_offset(data,new); OperatorStatus::Finished
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum DeleteType { NextOrSelection, PreviousOrSelection }
pub fn sequencer_text_delete_exec(data: &mut TextVars, kind: DeleteType) -> OperatorStatus {
    if delete_selected_text(data) { return OperatorStatus::Finished; }
    let n=data.text.chars().count();
    match kind { DeleteType::NextOrSelection if data.cursor_offset<n=>{ let a=data.cursor_offset; replace_range(data,a,a+1,""); OperatorStatus::Finished }
        DeleteType::PreviousOrSelection if data.cursor_offset>0=>{ let a=data.cursor_offset; replace_range(data,a-1,a,""); data.cursor_offset=a-1; OperatorStatus::Finished }
        _=>OperatorStatus::Cancelled }
}
pub fn sequencer_text_insert_exec(data: &mut TextVars, s: &str) -> OperatorStatus { let s: String=s.chars().take(512).collect(); text_insert(data,&s); OperatorStatus::Finished }
pub fn sequencer_text_line_break_exec(data: &mut TextVars) -> OperatorStatus { text_insert(data,"\n"); OperatorStatus::Finished }
pub fn sequencer_text_cursor_set_exec(data: &mut TextVars, pos: (usize,usize), select_text: bool) -> OperatorStatus {
    if select_text && data.selection_start.is_none() { data.selection_start=Some(data.cursor_offset); }
    if !select_text { data.selection_start=None; }
    data.cursor_offset=cursor_position_to_offset(data,pos); OperatorStatus::Finished
}
pub fn sequencer_text_edit_mode_toggle_exec(data: &mut TextVars) -> OperatorStatus { data.editing_active=!data.editing_active; OperatorStatus::Finished }
pub fn sequencer_text_editing_cursor_region_xy_get(data: &TextVars, char_w: f32, line_h: f32) -> (f32,f32) {
    let (x,y)=strip_text_cursor_offset_to_position(data,data.cursor_offset); (x as f32*char_w, y as f32*line_h)
}
#[cfg(test)]
mod tests { use super::*; #[test] fn editing() {
    let mut d=TextVars::new("hello world\nsecond"); d.editing_active=true;
    assert!(sequencer_text_editing_active_poll(Some(&d)));
    d.cursor_offset=5; sequencer_text_cursor_move_exec(&mut d,CursorMoveType::NextWord,true);
    assert_eq!(text_edit_copy(&d)," world");
    let mut clip=String::new(); sequencer_text_edit_cut_exec(&mut d,&mut clip); assert_eq!(d.text,"hello\nsecond");
    sequencer_text_insert_exec(&mut d,"!"); assert!(d.text.starts_with("hello!"));
    assert_eq!(OPERATORS.len(),11);
} }
