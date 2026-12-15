//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_csv_parse_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_csv_parse_test.cc";
pub const ORIGINAL_LINES: u32 = 273;
pub const STATUS: &str = "written";

// subject: CSV field/record parsing (delimiter ',', quote '"', escapes '"' and '\\').
pub fn find_end_of_simple_field(b:&str,start:usize,delim:char)->Option<usize>{
 let s=b.as_bytes();let mut i=start;while i<s.len()&&s[i] as char!=delim&&s[i]!=b'\n'&&s[i]!=b'\r'{i+=1;}Some(i)}
pub fn find_end_of_quoted_field(b:&str,start:usize)->Option<usize>{
 // Content starts at `start` (after opening quote in upstream detail fn);
 // returns index of closing quote, skipping "" and \" escape pairs.
 let s=b.as_bytes();let mut i=start;while i<s.len(){
  if s[i]==b'\\'&&i+1<s.len()&&s[i+1]==b'"'{i+=2;continue;}
  if s[i]==b'"'{if i+1<s.len()&&s[i+1]==b'"'{i+=2;continue;}return Some(i);}i+=1;}None}
pub fn parse_record_fields(b:&str)->Option<Vec<String>>{
 if b.is_empty()||b.starts_with('\n')||b.starts_with("\r\n"){return Some(vec![]);}
 let s=b.as_bytes();let mut fields=vec![];let mut i=0usize;
 loop{
  if i<s.len()&&s[i]==b'"'{let end=find_end_of_quoted_field(b,i+1)?;fields.push(b[i+1..end].to_string());i=end+1;
   // skip trailing spaces to delimiter/newline/end
   while i<s.len()&&s[i]==b' '{i+=1;}}
  else{let end=find_end_of_simple_field(b,i,',').unwrap();fields.push(b[i..end].to_string());i=end;}
  if i<s.len()&&s[i]==b','{i+=1;if i>=s.len(){fields.push(String::new());break;}continue;}
  break;}
 Some(fields)}
pub fn unescape_field(f:&str)->String{let mut out=String::new();let mut ch=f.chars().peekable();
 while let Some(c)=ch.next(){if c=='\\'&&ch.peek()==Some(&'"'){ch.next();out.push('"');}
  else if c=='"'&&ch.peek()==Some(&'"'){ch.next();out.push('"');}else{out.push(c);}}out}
pub struct ParseResult{pub success:bool,pub column_names:Vec<String>,pub records:Vec<Vec<String>>}
pub fn parse_csv(str_:&str)->ParseResult{
 // Split into records respecting quoted newlines.
 let mut recs:Vec<Vec<String>>=vec![];let mut rest=str_;
 if rest.is_empty(){return ParseResult{success:true,column_names:vec![],records:vec![]};}
 loop{
  // find record end: newline outside quotes
  let s=rest.as_bytes();let mut i=0;let mut inq=false;let mut end=None;
  while i<s.len(){if s[i]==b'"'{if inq&&i+1<s.len()&&s[i+1]==b'"'{i+=2;continue;}inq=!inq;}
   else if s[i]==b'\n'&&!inq{end=Some(i);break;}i+=1;}
  if inq{return ParseResult{success:false,column_names:vec![],records:vec![]};}
  let (line,next)=match end{Some(e)=>(&rest[..e],Some(&rest[e+1..])),None=>(rest,None)};
  let line=line.strip_suffix('\r').unwrap_or(line);
  match parse_record_fields(line){Some(f)=>recs.push(f),None=>return ParseResult{success:false,column_names:vec![],records:vec![]}}
  match next{Some(n)if !n.is_empty()=>rest=n,_=>break}}
 let mut it=recs.into_iter();let cols=it.next().unwrap_or_default();
 ParseResult{success:true,column_names:cols,records:it.collect()}}
#[cfg(test)] mod tests{use super::*;
#[test] fn find_end_of_simple_field_t(){for(b,s,e)in[("123",0,3),("123",1,3),("123",2,3),("123",3,3),("1'3",3,3),("123,",0,3),("123,456",0,3),("123,456,789",0,3),(" 23",0,3),("",0,0),("\n",0,0),("12\n",0,2),("0,12\n",0,1),("0,12\n",2,4),("\r\n",0,0),("12\r\n",0,2),("0,12\r\n",0,1),("0,12\r\n",2,4),("0,\t12\r\n",2,5)]{assert_eq!(find_end_of_simple_field(b,s,','),Some(e),"{b:?} {s}");}
 assert_eq!(find_end_of_simple_field("0,\t12\r\n",2,'\t'),Some(2));}
#[test] fn find_end_of_quoted_field_t(){for(b,e)in[("",None),("123",None),("123\n",None),("123\r\n",None),("123\"",Some(3)),("\"",Some(0)),("\"\"",None),("\"\"\"",Some(2)),("123\"\"",None),("123\"\"\"",Some(5)),("123\"\"\"\"",None),("123\"\"\"\"\"",Some(7)),("123\"\"0\"\"\"",Some(8)),(",",None),(",\"",Some(1)),("0,1\"",Some(3)),("0,1\n",None),("0,1\"\"",None),("0,1\"\"\"",Some(5)),("0\n1\n\"",Some(4)),("\n\"",Some(1)),("\\\"",None),("\\\"\"",Some(2)),("\\\"\"\"",None),("\\\"\"\"\"",Some(4))]{assert_eq!(find_end_of_quoted_field(b,0),e,"{b:?}");}}
#[test] fn parse_record_fields_t(){let v=|x:&[&str]|Some(x.iter().map(|s|s.to_string()).collect::<Vec<_>>());
 assert_eq!(parse_record_fields(""),v(&[]));assert_eq!(parse_record_fields("1"),v(&["1"]));
 assert_eq!(parse_record_fields("1,2"),v(&["1","2"]));assert_eq!(parse_record_fields("1,2,3"),v(&["1","2","3"]));
 assert_eq!(parse_record_fields("1\n,2,3"),v(&["1"]));assert_eq!(parse_record_fields("1, 2\n,3"),v(&["1"," 2"]));
 assert_eq!(parse_record_fields("1, 2\r\n,3"),v(&["1"," 2"]));assert_eq!(parse_record_fields("\"1,2,3\""),v(&["1,2,3"]));
 assert_eq!(parse_record_fields("\"1,2,3"),None);assert_eq!(parse_record_fields("\"1,\n2\t\r\n,3\""),v(&["1,\n2\t\r\n,3"]));
 assert_eq!(parse_record_fields("\"1,2,3\",\"4,5\""),v(&["1,2,3","4,5"]));assert_eq!(parse_record_fields(","),v(&["",""]));
 assert_eq!(parse_record_fields(",,"),v(&["","",""]));assert_eq!(parse_record_fields(",,\n"),v(&["","",""]));
 assert_eq!(parse_record_fields("\r\n,,"),v(&[]));assert_eq!(parse_record_fields("\"a\"\"b\""),v(&["a\"\"b"]));
 assert_eq!(parse_record_fields("\"a\\\"b\""),v(&["a\\\"b"]));assert_eq!(parse_record_fields("\"a\"\nb"),v(&["a"]));
 assert_eq!(parse_record_fields("\"a\"  \nb"),v(&["a"]));}
#[test] fn parse_csv_basic(){let r=parse_csv("a,b,c\n1,2,3,4\n4\n77,88,99\n");assert!(r.success);
 assert_eq!(r.column_names,vec!["a","b","c"]);assert_eq!(r.records.len(),3);
 assert_eq!(r.records[0],vec!["1","2","3","4"]);assert_eq!(r.records[1],vec!["4"]);assert_eq!(r.records[2],vec!["77","88","99"]);}
#[test] fn parse_csv_missing_end(){assert!(!parse_csv("a,b,c\n1,\"2").success);}
#[test] fn parse_csv_multi_line(){let r=parse_csv("a,b,c\n1,\"2\n\n\",3,4");assert!(r.success);assert_eq!(r.records,vec![vec!["1","2\n\n","3","4"]]);}
#[test] fn parse_csv_empty(){let r=parse_csv("");assert!(r.success);assert!(r.column_names.is_empty()&&r.records.is_empty());}
#[test] fn parse_csv_titles_only(){let r=parse_csv("a,b,c");assert!(r.success);assert_eq!(r.column_names,vec!["a","b","c"]);assert!(r.records.is_empty());}
#[test] fn parse_csv_trailing_newline(){let r=parse_csv("a\n1\n2\n");assert!(r.success);assert_eq!(r.column_names,vec!["a"]);assert_eq!(r.records,vec![vec!["1"],vec!["2"]]);}
#[test] fn unescape_field_t(){for(a,e)in[("",""),("a","a"),("abcd","abcd"),("ab\\cd","ab\\cd"),("ab\\\"cd","ab\"cd"),("ab\"\"cd","ab\"cd"),("ab\"\"\"\"cd","ab\"\"cd"),("ab\"\"\\\"cd","ab\"\"cd")]{assert_eq!(unescape_field(a),e);}}
}
