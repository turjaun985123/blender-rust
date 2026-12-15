//! Rust port of `extern/md4c/md4c.h` (third-party: md4c by Martin Mitáš, MIT).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/md4c/md4c.h";
pub const ORIGINAL_LINES: u32 = 407;
pub const STATUS: &str = "written";

pub type MdSize=u32;
pub type MdOffset=u32;
pub type MdChar=u8; // char build; MD4C_USE_UTF16 (Windows WCHAR) not modelled
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
#[repr(u32)]
pub enum MdBlockType{Doc=0,Quote,Ul,Ol,Li,Hr,H,Code,Html,P,Table,Thead,Tbody,Tr,Th,Td}
impl MdBlockType{
 pub fn name(self)->&'static str{match self{
  Self::Doc=>"MD_BLOCK_DOC",Self::Quote=>"MD_BLOCK_QUOTE",Self::Ul=>"MD_BLOCK_UL",
  Self::Ol=>"MD_BLOCK_OL",Self::Li=>"MD_BLOCK_LI",Self::Hr=>"MD_BLOCK_HR",
  Self::H=>"MD_BLOCK_H",Self::Code=>"MD_BLOCK_CODE",Self::Html=>"MD_BLOCK_HTML",
  Self::P=>"MD_BLOCK_P",Self::Table=>"MD_BLOCK_TABLE",Self::Thead=>"MD_BLOCK_THEAD",
  Self::Tbody=>"MD_BLOCK_TBODY",Self::Tr=>"MD_BLOCK_TR",Self::Th=>"MD_BLOCK_TH",Self::Td=>"MD_BLOCK_TD"}}
 pub fn is_table_part(self)->bool{matches!(self,Self::Table|Self::Thead|Self::Tbody|Self::Tr|Self::Th|Self::Td)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
#[repr(u32)]
pub enum MdSpanType{Em=0,Strong,A,Img,Code,Del,LatexMath,LatexMathDisplay,Wikilink,U}
impl MdSpanType{
 pub fn name(self)->&'static str{match self{
  Self::Em=>"MD_SPAN_EM",Self::Strong=>"MD_SPAN_STRONG",Self::A=>"MD_SPAN_A",
  Self::Img=>"MD_SPAN_IMG",Self::Code=>"MD_SPAN_CODE",Self::Del=>"MD_SPAN_DEL",
  Self::LatexMath=>"MD_SPAN_LATEXMATH",Self::LatexMathDisplay=>"MD_SPAN_LATEXMATH_DISPLAY",
  Self::Wikilink=>"MD_SPAN_WIKILINK",Self::U=>"MD_SPAN_U"}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
#[repr(u32)]
pub enum MdTextType{Normal=0,NullChar,Br,SoftBr,Entity,Code,Html,LatexMath}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,Default)]
#[repr(u32)]
pub enum MdAlign{#[default]Default=0,Left,Center,Right}
/// MD_ATTRIBUTE: text plus substring type/offset runs (entity segmentation).
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct MdAttribute{pub text:String,pub substr_types:Vec<MdTextType>,pub substr_offsets:Vec<MdOffset>}
impl MdAttribute{
 pub fn plain(text:impl Into<String>)->Self{
  let text=text.into();let len=text.len() as MdOffset;
  Self{substr_types:vec![MdTextType::Normal],substr_offsets:vec![0,len],text}}
 pub fn size(&self)->MdSize{self.text.len() as MdSize}
 pub fn is_empty(&self)->bool{self.text.is_empty()}
 /// Invariants from the header: offsets[0]==0, offsets[last]==size, monotonic.
 pub fn check_invariants(&self)->bool{
  !self.substr_offsets.is_empty()
   &&self.substr_offsets[0]==0
   &&*self.substr_offsets.last().unwrap()==self.size()
   &&self.substr_offsets.windows(2).all(|w|w[0]<=w[1])
   &&self.substr_types.len()+1==self.substr_offsets.len()}
 pub fn substrings(&self)->Vec<(MdTextType,&str)>{
  self.substr_types.iter().enumerate().map(|(i,t)|{
   (*t,&self.text[self.substr_offsets[i] as usize..self.substr_offsets[i+1] as usize])}).collect()}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct MdBlockUlDetail{pub is_tight:bool,pub mark:MdChar}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct MdBlockOlDetail{pub start:u32,pub is_tight:bool,pub mark_delimiter:MdChar}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct MdBlockLiDetail{pub is_task:bool,pub task_mark:MdChar,pub task_mark_offset:MdOffset}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct MdBlockHDetail{pub level:u32}
impl MdBlockHDetail{pub fn valid(&self)->bool{(1..=6).contains(&self.level)}}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct MdBlockCodeDetail{pub info:MdAttribute,pub lang:MdAttribute,pub fence_char:MdChar}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct MdBlockTableDetail{pub col_count:u32,pub head_row_count:u32,pub body_row_count:u32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct MdBlockTdDetail{pub align:MdAlign}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct MdSpanADetail{pub href:MdAttribute,pub title:MdAttribute,pub is_autolink:bool}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct MdSpanImgDetail{pub src:MdAttribute,pub title:MdAttribute}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct MdSpanWikilinkDetail{pub target:MdAttribute}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum MdBlockDetail{None,Ul(MdBlockUlDetail),Ol(MdBlockOlDetail),Li(MdBlockLiDetail),
 H(MdBlockHDetail),Code(MdBlockCodeDetail),Table(MdBlockTableDetail),Td(MdBlockTdDetail)}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum MdSpanDetail{None,A(MdSpanADetail),Img(MdSpanImgDetail),Wikilink(MdSpanWikilinkDetail)}
pub const MD_FLAG_COLLAPSEWHITESPACE:u32=0x0001;
pub const MD_FLAG_PERMISSIVEATXHEADERS:u32=0x0002;
pub const MD_FLAG_PERMISSIVEURLAUTOLINKS:u32=0x0004;
pub const MD_FLAG_PERMISSIVEEMAILAUTOLINKS:u32=0x0008;
pub const MD_FLAG_NOINDENTEDCODEBLOCKS:u32=0x0010;
pub const MD_FLAG_NOHTMLBLOCKS:u32=0x0020;
pub const MD_FLAG_NOHTMLSPANS:u32=0x0040;
pub const MD_FLAG_TABLES:u32=0x0100;
pub const MD_FLAG_STRIKETHROUGH:u32=0x0200;
pub const MD_FLAG_PERMISSIVEWWWAUTOLINKS:u32=0x0400;
pub const MD_FLAG_TASKLISTS:u32=0x0800;
pub const MD_FLAG_LATEXMATHSPANS:u32=0x1000;
pub const MD_FLAG_WIKILINKS:u32=0x2000;
pub const MD_FLAG_UNDERLINE:u32=0x4000;
pub const MD_FLAG_HARD_SOFT_BREAKS:u32=0x8000;
pub const MD_FLAG_PERMISSIVEAUTOLINKS:u32=
 MD_FLAG_PERMISSIVEEMAILAUTOLINKS|MD_FLAG_PERMISSIVEURLAUTOLINKS|MD_FLAG_PERMISSIVEWWWAUTOLINKS;
pub const MD_FLAG_NOHTML:u32=MD_FLAG_NOHTMLBLOCKS|MD_FLAG_NOHTMLSPANS;
pub const MD_DIALECT_COMMONMARK:u32=0;
pub const MD_DIALECT_GITHUB:u32=
 MD_FLAG_PERMISSIVEAUTOLINKS|MD_FLAG_TABLES|MD_FLAG_STRIKETHROUGH|MD_FLAG_TASKLISTS;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct MdFlags(pub u32);
impl MdFlags{
 pub fn has(self,flag:u32)->bool{self.0&flag!=0}
 pub fn tables(self)->bool{self.has(MD_FLAG_TABLES)}
 pub fn strikethrough(self)->bool{self.has(MD_FLAG_STRIKETHROUGH)}
 pub fn tasklists(self)->bool{self.has(MD_FLAG_TASKLISTS)}
 pub fn wikilinks(self)->bool{self.has(MD_FLAG_WIKILINKS)}
 pub fn underline(self)->bool{self.has(MD_FLAG_UNDERLINE)}
 pub fn latex_math(self)->bool{self.has(MD_FLAG_LATEXMATHSPANS)}
}
/// MD_PARSER callbacks; returning Err aborts parsing like non-zero C return.
pub trait MdParser{
 fn flags(&self)->u32{0}
 fn abi_version(&self)->u32{0}
 fn enter_block(&mut self,_t:MdBlockType,_d:&MdBlockDetail)->Result<(),i32>{Ok(())}
 fn leave_block(&mut self,_t:MdBlockType,_d:&MdBlockDetail)->Result<(),i32>{Ok(())}
 fn enter_span(&mut self,_t:MdSpanType,_d:&MdSpanDetail)->Result<(),i32>{Ok(())}
 fn leave_span(&mut self,_t:MdSpanType,_d:&MdSpanDetail)->Result<(),i32>{Ok(())}
 fn text(&mut self,_t:MdTextType,_text:&str)->Result<(),i32>{Ok(())}
 fn debug_log(&mut self,_msg:&str){}
}
pub type MdRenderer=dyn MdParser;
#[cfg(test)] mod tests{use super::*;
 #[test] fn dialects(){assert_eq!(MD_DIALECT_COMMONMARK,0);
  assert!(MdFlags(MD_DIALECT_GITHUB).tables());assert!(MdFlags(MD_DIALECT_GITHUB).tasklists());
  assert!(!MdFlags(MD_DIALECT_GITHUB).wikilinks());}
 #[test] fn attribute_invariants(){let a=MdAttribute::plain("foo &quot; bar");
  assert!(a.check_invariants());assert_eq!(a.size(),14);}
 #[test] fn names(){assert_eq!(MdBlockType::H.name(),"MD_BLOCK_H");
  assert!(MdBlockType::Td.is_table_part());assert_eq!(MdSpanType::U.name(),"MD_SPAN_U");}
}
