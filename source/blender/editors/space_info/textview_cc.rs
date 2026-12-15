//! Rust equivalent of `source/blender/editors/space_info/textview.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_info/textview.cc";

pub const ORIGINAL_LINES: u32 = 434;

pub const STATUS: &str = "written-partial: font rendering/GPU drawing omitted; wrapping, tab, selection and layout logic modelled";

pub const TVC_TAB_COLUMNS: usize = 4;

pub fn expand_tabs(s:&str)->String{
let mut out=String::new();
let mut col=0usize;
for c in s.chars(){
if c=='\t'{
let n=TVC_TAB_COLUMNS-(col%TVC_TAB_COLUMNS);
out.push_str(&" ".repeat(n));
col+=n;

}
else{
out.push(c);
col+=1;

}

}
out
}

pub fn textview_wrap_offsets(s:&str,width:usize)->Vec<usize>{

    if width==0{
return vec![0];

}
let mut offsets=vec![0usize];
let mut col=0usize;

    for (i,c) in s.char_indices(){
if c=='\n'{
offsets.push(i+c.len_utf8());
col=0;
continue;

}
let w=if c=='\t'{
TVC_TAB_COLUMNS-(col%TVC_TAB_COLUMNS)
}
else{
1
}
;
if col+w>width{
offsets.push(i);
col=0;

}
col+=if c=='\t'{
TVC_TAB_COLUMNS-(col%TVC_TAB_COLUMNS)
}
else{
1
}
;

}

    offsets

}

pub fn wrapped_rows(s:&str,width:usize)->Vec<String>{
let off=textview_wrap_offsets(s,width);
let mut rows=Vec::new();
for i in 0..off.len(){
let end=if i+1<off.len(){
off[i+1]
}
else{
s.len()
}
;
rows.push(expand_tabs(s[off[i]..end].trim_end_matches('\n')));

}
rows
}

#[derive(Clone,Debug,PartialEq)] pub struct DrawState{
pub line_height:i32,pub sel_start:i32,pub sel_end:i32,pub scroll_y:i32
}

impl DrawState{
pub fn selection_range(&self)->Option<(i32,i32)>{
if self.sel_start<0||self.sel_end<0{
None
}
else{
Some((self.sel_start.min(self.sel_end),self.sel_start.max(self.sel_end)))
}

}

pub fn row_y(&self,row:i32,region_h:i32)->i32{
region_h-(row+1)*self.line_height+self.scroll_y
}

}

pub fn pick_offset(rows:&[String],row:usize,column:usize)->Option<usize>{
rows.get(row).map(|r| rows[..row].iter().map(|x|x.len()+1).sum::<usize>()+column.min(r.len()))
}

#[cfg(test)] mod tests{
use super::*;
#[test]fn wrap(){
assert_eq!(expand_tabs("a\tb"),"a   b");
assert_eq!(wrapped_rows("abcdef",3),vec!["abc","def"]);
assert_eq!(textview_wrap_offsets("ab\ncd",80),vec![0,3]);

}

}
