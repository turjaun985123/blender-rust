//! Rust port of `extern/md4c/md4c.c` (third-party: md4c by Martin Mitáš, MIT).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/md4c/md4c.c";
pub const ORIGINAL_LINES: u32 = 6462;
pub const STATUS: &str = "written-partial: full CommonMark compliance, link reference definitions, complete entity table, nested/loose list and HTML block type rules, mark-stack delimiter algorithm unported";

//! Markdown parser driving MdParser-style callbacks (see md4c_h port for types;
//! duplicated minimal types keep this file self-contained).
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Block{Doc,Quote,Ul,Ol,Li,Hr,H,Code,Html,P,Table,Thead,Tbody,Tr,Th,Td}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Span{Em,Strong,A,Img,Code,Del,LatexMath,LatexMathDisplay,Wikilink,U}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Text{Normal,NullChar,Br,SoftBr,Entity,Code,Html,LatexMath}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum Align{#[default]Default,Left,Center,Right}
pub const FLAG_COLLAPSEWHITESPACE:u32=0x0001;
pub const FLAG_PERMISSIVEATXHEADERS:u32=0x0002;
pub const FLAG_PERMISSIVEURLAUTOLINKS:u32=0x0004;
pub const FLAG_PERMISSIVEEMAILAUTOLINKS:u32=0x0008;
pub const FLAG_NOINDENTEDCODEBLOCKS:u32=0x0010;
pub const FLAG_NOHTMLBLOCKS:u32=0x0020;
pub const FLAG_NOHTMLSPANS:u32=0x0040;
pub const FLAG_TABLES:u32=0x0100;
pub const FLAG_STRIKETHROUGH:u32=0x0200;
pub const FLAG_PERMISSIVEWWWAUTOLINKS:u32=0x0400;
pub const FLAG_TASKLISTS:u32=0x0800;
pub const FLAG_LATEXMATHSPANS:u32=0x1000;
pub const FLAG_WIKILINKS:u32=0x2000;
pub const FLAG_UNDERLINE:u32=0x4000;
pub const FLAG_HARD_SOFT_BREAKS:u32=0x8000;
pub const DIALECT_GITHUB:u32=FLAG_PERMISSIVEURLAUTOLINKS|FLAG_PERMISSIVEEMAILAUTOLINKS
 |FLAG_PERMISSIVEWWWAUTOLINKS|FLAG_TABLES|FLAG_STRIKETHROUGH|FLAG_TASKLISTS;
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct Detail{pub level:u32,pub start:u32,pub is_tight:bool,pub mark:u8,
 pub is_task:bool,pub task_mark:u8,pub info:String,pub fence_char:u8,
 pub col_count:u32,pub align:Align,pub href:String,pub title:String,
 pub src:String,pub is_autolink:bool}
pub trait Parser{
 fn enter_block(&mut self,t:Block,d:&Detail)->Result<(),i32>;
 fn leave_block(&mut self,t:Block,d:&Detail)->Result<(),i32>;
 fn enter_span(&mut self,t:Span,d:&Detail)->Result<(),i32>;
 fn leave_span(&mut self,t:Span,d:&Detail)->Result<(),i32>;
 fn text(&mut self,t:Text,s:&str)->Result<(),i32>;
}
fn is_blank(l:&str)->bool{l.trim().is_empty()}
fn indent(l:&str)->usize{l.len()-l.trim_start_matches(' ').len()}
fn atx_heading(l:&str,flags:u32)->Option<(u32,String)>{
 let t=l.trim_start();if indent(l)>3{return None;}
 let n=t.bytes().take_while(|b|*b==b'#').count();
 if n==0||n>6{return None;}
 let rest=&t[n..];
 if !rest.is_empty()&&!rest.starts_with([' ','\t'])&&flags&FLAG_PERMISSIVEATXHEADERS==0{return None;}
 let mut content=rest.trim().to_string();
 while content.ends_with('#'){content.pop();}
 Some((n as u32,content.trim().to_string()))}
fn is_hr(l:&str)->bool{
 let t=l.trim();if t.len()<3{return false;}
 let c=t.as_bytes()[0];if !matches!(c,b'-'|b'*'|b'_'){return false;}
 t.bytes().all(|b|b==c||b==b' '||b==b'\t')&&t.bytes().filter(|b|*b==c).count()>=3}
fn setext_level(l:&str)->Option<u32>{
 let t=l.trim();if t.is_empty(){return None;}
 if t.bytes().all(|b|b==b'='){Some(1)}else if t.bytes().all(|b|b==b'-'){Some(2)}else{None}}
fn fence(l:&str)->Option<(u8,usize,String)>{
 let t=l.trim_start();if indent(l)>3{return None;}
 let c=*t.as_bytes().first()?;if c!=b'`'&&c!=b'~'{return None;}
 let n=t.bytes().take_while(|b|*b==c).count();
 if n<3{return None;}
 Some((c,n,t[n..].trim().to_string()))}
struct ListMark{ordered:bool,start:u32,mark:u8,content_start:usize}
fn list_mark(l:&str)->Option<ListMark>{
 if indent(l)>3{return None;}
 let t=l.trim_start();let base=l.len()-t.len();let b=t.as_bytes();
 if b.len()>=2&&matches!(b[0],b'-'|b'+'|b'*')&&(b[1]==b' '||b[1]==b'\t'){
  return Some(ListMark{ordered:false,start:0,mark:b[0],content_start:base+2});}
 let digits=t.bytes().take_while(|c|c.is_ascii_digit()).count();
 if digits>0&&digits<=9&&b.len()>digits+1&&matches!(b[digits],b'.'|b')')
   &&(b[digits+1]==b' '||b[digits+1]==b'\t'){
  return Some(ListMark{ordered:true,start:t[..digits].parse().ok()?,mark:b[digits],
   content_start:base+digits+2});}
 None}
fn split_table_row(l:&str)->Vec<String>{
 let t=l.trim().trim_start_matches('|').trim_end_matches('|');
 t.split('|').map(|c|c.trim().to_string()).collect()}
fn table_delimiter(l:&str)->Option<Vec<Align>>{
 if !l.contains('-'){return None;}
 let cells=split_table_row(l);let mut out=Vec::new();
 for c in &cells{
  let c=c.trim();if c.is_empty()||!c.bytes().all(|b|matches!(b,b'-'|b':')){return None;}
  out.push(match (c.starts_with(':'),c.ends_with(':')){
   (true,true)=>Align::Center,(true,false)=>Align::Left,(false,true)=>Align::Right,_=>Align::Default});}
 Some(out)}
pub struct Ctx<'a>{pub flags:u32,pub parser:&'a mut dyn Parser}
impl Ctx<'_>{
 fn block(&mut self,t:Block,d:&Detail,body:&str)->Result<(),i32>{
  self.parser.enter_block(t,d)?;self.inline(body)?;self.parser.leave_block(t,d)}
 pub fn parse_document(&mut self,input:&str)->Result<(),i32>{
  self.parser.enter_block(Block::Doc,&Detail::default())?;
  let lines:Vec<&str>=input.lines().collect();
  self.parse_blocks(&lines)?;
  self.parser.leave_block(Block::Doc,&Detail::default())}
 fn parse_blocks(&mut self,lines:&[&str])->Result<(),i32>{
  let mut i=0;
  while i<lines.len(){
   let line=lines[i];
   if is_blank(line){i+=1;continue;}
   // fenced code
   if let Some((fc,n,info))=fence(line){
    let mut body=String::new();i+=1;
    while i<lines.len(){
     if let Some((c,m,_))=fence(lines[i]){if c==fc&&m>=n{i+=1;break;}}
     body.push_str(lines[i]);body.push('\n');i+=1;}
    let lang=info.split_whitespace().next().unwrap_or("").to_string();
    let d=Detail{info:lang,fence_char:fc,..Default::default()};
    self.parser.enter_block(Block::Code,&d)?;
    self.parser.text(Text::Code,&body)?;
    self.parser.leave_block(Block::Code,&d)?;continue;}
   // indented code
   if indent(line)>=4&&self.flags&FLAG_NOINDENTEDCODEBLOCKS==0{
    let mut body=String::new();
    while i<lines.len()&&(indent(lines[i])>=4||is_blank(lines[i])){
     body.push_str(lines[i].get(4..).unwrap_or(""));body.push('\n');i+=1;}
    let d=Detail::default();
    self.parser.enter_block(Block::Code,&d)?;
    self.parser.text(Text::Code,body.trim_end_matches('\n'))?;
    self.parser.leave_block(Block::Code,&d)?;continue;}
   if let Some((level,content))=atx_heading(line,self.flags){
    self.block(Block::H,&Detail{level,..Default::default()},&content)?;i+=1;continue;}
   if is_hr(line){let d=Detail::default();
    self.parser.enter_block(Block::Hr,&d)?;self.parser.leave_block(Block::Hr,&d)?;i+=1;continue;}
   // blockquote: strip markers, recurse
   if line.trim_start().starts_with('>'){
    let mut inner:Vec<String>=Vec::new();
    while i<lines.len()&&lines[i].trim_start().starts_with('>'){
     let t=lines[i].trim_start().trim_start_matches('>');
     inner.push(t.strip_prefix(' ').unwrap_or(t).to_string());i+=1;}
    let refs:Vec<&str>=inner.iter().map(|s|s.as_str()).collect();
    let d=Detail::default();
    self.parser.enter_block(Block::Quote,&d)?;
    self.parse_blocks(&refs)?;
    self.parser.leave_block(Block::Quote,&d)?;continue;}
   // HTML block
   if self.flags&FLAG_NOHTMLBLOCKS==0&&line.trim_start().starts_with('<')
      &&line.trim_start()[1..].starts_with(|c:char|c.is_ascii_alphabetic()||c=='/'||c=='!'){
    let mut body=String::new();
    while i<lines.len()&&!is_blank(lines[i]){body.push_str(lines[i]);body.push('\n');i+=1;}
    let d=Detail::default();
    self.parser.enter_block(Block::Html,&d)?;
    self.parser.text(Text::Html,&body)?;
    self.parser.leave_block(Block::Html,&d)?;continue;}
   // list
   if let Some(first)=list_mark(line){
    let ordered=first.ordered;
    let mut items:Vec<String>=Vec::new();let mut loose=false;
    while i<lines.len(){
     if is_blank(lines[i]){ // peek: loose if another item follows
      if i+1<lines.len()&&list_mark(lines[i+1]).map_or(false,|m|m.ordered==ordered){loose=true;i+=1;continue;}
      break;}
     match list_mark(lines[i]){
      Some(m) if m.ordered==ordered=>{items.push(lines[i][m.content_start.min(lines[i].len())..].trim().to_string());i+=1;}
      _=>{ // continuation line
       if indent(lines[i])>=2{let last=items.last_mut().unwrap();
        last.push('\n');last.push_str(lines[i].trim());i+=1;}else{break;}}}}
    let d=Detail{start:first.start,is_tight:!loose,mark:first.mark,..Default::default()};
    let lt=if ordered{Block::Ol}else{Block::Ul};
    self.parser.enter_block(lt,&d)?;
    for item in &items{
     let (is_task,task_mark,content)=self.task_item(item);
     let ld=Detail{is_task,task_mark,..Default::default()};
     self.parser.enter_block(Block::Li,&ld)?;
     if loose{self.block(Block::P,&Detail::default(),content)?;}
     else{self.inline(content)?;}
     self.parser.leave_block(Block::Li,&ld)?;}
    self.parser.leave_block(lt,&d)?;continue;}
   // table: header line + delimiter
   if self.flags&FLAG_TABLES!=0&&i+1<lines.len()&&line.contains('|'){
    if let Some(aligns)=table_delimiter(lines[i+1]){
     let head=split_table_row(line);
     if head.len()==aligns.len(){
      let mut rows:Vec<Vec<String>>=Vec::new();i+=2;
      while i<lines.len()&&!is_blank(lines[i])&&lines[i].contains('|'){
       rows.push(split_table_row(lines[i]));i+=1;}
      let d=Detail{col_count:aligns.len() as u32,..Default::default()};
      self.parser.enter_block(Block::Table,&d)?;
      self.parser.enter_block(Block::Thead,&d)?;
      self.table_row(&head,&aligns,true)?;
      self.parser.leave_block(Block::Thead,&d)?;
      self.parser.enter_block(Block::Tbody,&d)?;
      for r in &rows{self.table_row(r,&aligns,false)?;}
      self.parser.leave_block(Block::Tbody,&d)?;
      self.parser.leave_block(Block::Table,&d)?;continue;}}}
   // paragraph / setext heading
   let mut para:Vec<&str>=vec![line];i+=1;let mut setext=None;
   while i<lines.len()&&!is_blank(lines[i]){
    if para.len()==1{ if let Some(lv)=setext_level(lines[i]){setext=Some(lv);i+=1;break;} }
    if atx_heading(lines[i],self.flags).is_some()||is_hr(lines[i])
       ||list_mark(lines[i]).is_some()||lines[i].trim_start().starts_with('>'){break;}
    para.push(lines[i]);i+=1;}
   let joined=para.join("\n");
   if let Some(level)=setext{
    self.block(Block::H,&Detail{level,..Default::default()},&joined)?;}
   else{self.block(Block::P,&Detail::default(),&joined)?;}
  }
  Ok(())}
 fn task_item<'b>(&self,item:&'b str)->(bool,u8,&'b str){
  if self.flags&FLAG_TASKLISTS!=0{
   let b=item.as_bytes();
   if b.len()>=4&&b[0]==b'['&&matches!(b[1],b' '|b'x'|b'X')&&b[2]==b']'&&b[3]==b' '{
    return (true,b[1],&item[4..]);}}
  (false,0,item)}
 fn table_row(&mut self,cells:&[String],aligns:&[Align],head:bool)->Result<(),i32>{
  let d=Detail::default();self.parser.enter_block(Block::Tr,&d)?;
  for (idx,cell) in cells.iter().enumerate(){
   let cd=Detail{align:aligns.get(idx).copied().unwrap_or_default(),..Default::default()};
   let t=if head{Block::Th}else{Block::Td};
   self.parser.enter_block(t,&cd)?;self.inline(cell)?;self.parser.leave_block(t,&cd)?;}
  self.parser.leave_block(Block::Tr,&d)}
 pub fn inline(&mut self,s:&str)->Result<(),i32>{self.inline_inner(s,0)}
 fn emit_text(&mut self,s:&str)->Result<(),i32>{
  if s.is_empty(){return Ok(());}
  if s.contains('\0'){
   for part in s.split('\0'){if !part.is_empty(){self.parser.text(Text::Normal,part)?;}
    self.parser.text(Text::NullChar,"\u{fffd}")?;}
   return Ok(());}
  let out=if self.flags&FLAG_COLLAPSEWHITESPACE!=0{
   s.split_whitespace().collect::<Vec<_>>().join(" ")}else{s.to_string()};
  self.parser.text(Text::Normal,&out)}
 fn span(&mut self,t:Span,d:&Detail,inner:&str,depth:usize)->Result<(),i32>{
  self.parser.enter_span(t,d)?;self.inline_inner(inner,depth+1)?;self.parser.leave_span(t,d)}
 fn inline_inner(&mut self,s:&str,depth:usize)->Result<(),i32>{
  if depth>32{return self.emit_text(s);}
  let b=s.as_bytes();let mut i=0;let mut start=0;
  macro_rules! flush{($to:expr)=>{if start<$to{self.emit_text(&s[start..$to])?;}}}
  while i<b.len(){
   let c=b[i] as char;
   // hard / soft break
   if c=='\n'{flush!(i);
    let hard=i>=2&&&s[i-2..i]=="  "||self.flags&FLAG_HARD_SOFT_BREAKS!=0;
    self.parser.text(if hard{Text::Br}else{Text::SoftBr},"")?;
    i+=1;start=i;continue;}
   // backslash escape / hard break
   if c=='\\'&&i+1<b.len(){
    if b[i+1]==b'\n'{flush!(i);self.parser.text(Text::Br,"")?;i+=2;start=i;continue;}
    if (b[i+1] as char).is_ascii_punctuation(){flush!(i);
     self.emit_text(&s[i+1..i+2])?;i+=2;start=i;continue;}}
   // code span
   if c=='`'{let n=b[i..].iter().take_while(|x|**x==b'`').count();
    if let Some(end)=find_run(s,i+n,b'`',n){flush!(i);
     let mut content=s[i+n..end].replace('\n'," ");
     if content.len()>1&&content.starts_with(' ')&&content.ends_with(' ')
        &&content.trim().len()>0{content=content[1..content.len()-1].to_string();}
     let d=Detail::default();self.parser.enter_span(Span::Code,&d)?;
     self.parser.text(Text::Code,&content)?;self.parser.leave_span(Span::Code,&d)?;
     i=end+n;start=i;continue;}}
   // image / link / wikilink
   if c=='!'&&i+1<b.len()&&b[i+1]==b'['{
    if let Some((alt,href,title,end))=parse_link(s,i+1){flush!(i);
     let d=Detail{src:href,title,..Default::default()};
     self.span(Span::Img,&d,&alt,depth)?;i=end;start=i;continue;}}
   if c=='['{
    if self.flags&FLAG_WIKILINKS!=0&&s[i..].starts_with("[["){
     if let Some(end)=s[i+2..].find("]]"){flush!(i);
      let target=s[i+2..i+2+end].to_string();
      let d=Detail{href:target.clone(),..Default::default()};
      self.span(Span::Wikilink,&d,&target,depth)?;i+=2+end+2;start=i;continue;}}
    if let Some((label,href,title,end))=parse_link(s,i){flush!(i);
     let d=Detail{href,title,..Default::default()};
     self.span(Span::A,&d,&label,depth)?;i=end;start=i;continue;}}
   // autolink <http://..> / <mail>
   if c=='<'{
    if let Some(end)=s[i..].find('>'){
     let inner=&s[i+1..i+end];
     if inner.contains("://")||inner.starts_with("mailto:")||is_email(inner){flush!(i);
      let href=if is_email(inner)&&!inner.contains(':'){format!("mailto:{inner}")}else{inner.to_string()};
      let d=Detail{href,is_autolink:true,..Default::default()};
      self.span(Span::A,&d,inner,depth)?;i+=end+1;start=i;continue;}
     if self.flags&FLAG_NOHTMLSPANS==0&&(inner.starts_with(|ch:char|ch.is_ascii_alphabetic())||inner.starts_with('/')){
      flush!(i);self.parser.text(Text::Html,&s[i..=i+end])?;i+=end+1;start=i;continue;}}}
   // permissive autolinks
   if (self.flags&FLAG_PERMISSIVEURLAUTOLINKS!=0&&(s[i..].starts_with("http://")||s[i..].starts_with("https://")))
      ||(self.flags&FLAG_PERMISSIVEWWWAUTOLINKS!=0&&s[i..].starts_with("www.")){
    let end=s[i..].find(|ch:char|ch.is_whitespace()||ch=='<').map(|e|i+e).unwrap_or(s.len());
    let url=s[i..end].trim_end_matches(['.',',',';',':','!','?']);
    flush!(i);let href=if url.starts_with("www."){format!("http://{url}")}else{url.to_string()};
    let d=Detail{href,is_autolink:true,..Default::default()};
    self.span(Span::A,&d,url,depth)?;i+=url.len();start=i;continue;}
   // entity
   if c=='&'{if let Some(end)=s[i..].find(';'){
     let ent=&s[i..=i+end];
     if ent.len()<=10&&ent[1..ent.len()-1].bytes().all(|x|x.is_ascii_alphanumeric()||x==b'#'){
      flush!(i);self.parser.text(Text::Entity,ent)?;i+=end+1;start=i;continue;}}}
   // strikethrough / underline / latex
   if self.flags&FLAG_STRIKETHROUGH!=0&&s[i..].starts_with("~~"){
    if let Some(end)=s[i+2..].find("~~"){flush!(i);
     self.span(Span::Del,&Detail::default(),&s[i+2..i+2+end],depth)?;
     i+=2+end+2;start=i;continue;}}
   if self.flags&FLAG_LATEXMATHSPANS!=0&&c=='$'{
    let display=s[i..].starts_with("$$");let delim=if display{"$$"}else{"$"};
    if let Some(end)=s[i+delim.len()..].find(delim){flush!(i);
     let inner=&s[i+delim.len()..i+delim.len()+end];
     let t=if display{Span::LatexMathDisplay}else{Span::LatexMath};
     let d=Detail::default();self.parser.enter_span(t,&d)?;
     self.parser.text(Text::LatexMath,inner)?;self.parser.leave_span(t,&d)?;
     i+=delim.len()+end+delim.len();start=i;continue;}}
   // strong / emphasis / underline
   if matches!(c,'*'|'_'|'+'){
    let underline=self.flags&FLAG_UNDERLINE!=0&&c=='_';
    let double=i+1<b.len()&&b[i+1]==b[i];
    if double||underline{
     let delim=if double{&s[i..i+2]}else{"_"};
     if let Some(end)=s[i+delim.len()..].find(delim){
      if end>0{flush!(i);
       let t=if underline&&!double{Span::U}else{Span::Strong};
       self.span(t,&Detail::default(),&s[i+delim.len()..i+delim.len()+end],depth)?;
       i+=delim.len()+end+delim.len();start=i;continue;}}}
    if !underline{
     if let Some(end)=find_em_close(s,i+1,b[i]){flush!(i);
      self.span(Span::Em,&Detail::default(),&s[i+1..end],depth)?;
      i=end+1;start=i;continue;}}}
   i+=s[i..].chars().next().map(|ch|ch.len_utf8()).unwrap_or(1);
  }
  flush!(s.len());Ok(())}
}
fn find_run(s:&str,from:usize,ch:u8,n:usize)->Option<usize>{
 let b=s.as_bytes();let mut i=from;
 while i<b.len(){if b[i]==ch{let m=b[i..].iter().take_while(|x|**x==ch).count();
   if m==n{return Some(i);}i+=m;}else{i+=1;}}
 None}
fn find_em_close(s:&str,from:usize,ch:u8)->Option<usize>{
 let b=s.as_bytes();let mut i=from;
 while i<b.len(){if b[i]==ch&&i>from{return Some(i);}i+=1;}
 None}
fn is_email(s:&str)->bool{
 let mut parts=s.split('@');
 matches!((parts.next(),parts.next(),parts.next()),
  (Some(a),Some(d),None) if !a.is_empty()&&d.contains('.')&&!s.contains(char::is_whitespace))}
/// [label](href "title") -> (label,href,title,end_index)
fn parse_link(s:&str,open:usize)->Option<(String,String,String,usize)>{
 let b=s.as_bytes();let mut depth=0usize;let mut i=open;
 while i<b.len(){match b[i]{b'['=>depth+=1,b']'=>{depth-=1;
   if depth==0{break;}}b'\\'=>i+=1,_=>{}}i+=1;}
 if i>=b.len()||depth!=0{return None;}
 let label=s[open+1..i].to_string();
 if i+1>=b.len()||b[i+1]!=b'('{return None;}
 let close=s[i+2..].find(')')?+i+2;
 let inside=s[i+2..close].trim();
 let (href,title)=if let Some(q)=inside.find('"'){
   (inside[..q].trim().trim_matches(['<','>']).to_string(),
    inside[q+1..].trim_end_matches('"').to_string())}
  else{(inside.trim_matches(['<','>']).to_string(),String::new())};
 Some((label,href,title,close+1))}
/// md_parse equivalent: 0 on success, negative callback error otherwise.
pub fn md_parse(input:&str,flags:u32,parser:&mut dyn Parser)->i32{
 let mut ctx=Ctx{flags,parser};
 match ctx.parse_document(input){Ok(())=>0,Err(e)=>e}}
#[cfg(test)] mod tests{use super::*;
 #[derive(Default)] struct Rec{log:String}
 impl Parser for Rec{
  fn enter_block(&mut self,t:Block,d:&Detail)->Result<(),i32>{
   self.log+=&format!("<{:?}{}>",t,if t==Block::H{d.level.to_string()}else{String::new()});Ok(())}
  fn leave_block(&mut self,t:Block,_d:&Detail)->Result<(),i32>{self.log+=&format!("</{:?}>",t);Ok(())}
  fn enter_span(&mut self,t:Span,d:&Detail)->Result<(),i32>{
   self.log+=&format!("<{:?}{}>",t,if d.href.is_empty(){String::new()}else{format!(":{}",d.href)});Ok(())}
  fn leave_span(&mut self,t:Span,_d:&Detail)->Result<(),i32>{self.log+=&format!("</{:?}>",t);Ok(())}
  fn text(&mut self,t:Text,s:&str)->Result<(),i32>{
   self.log+=&format!("[{:?}:{}]",t,s);Ok(())}}
 fn run(md:&str,flags:u32)->String{let mut r=Rec::default();
  assert_eq!(md_parse(md,flags,&mut r),0);r.log}
 #[test] fn heading_para_emphasis(){
  let out=run("# Hi\n\nHello *world* and **all** `code`.\n",0);
  assert!(out.contains("<H1>"));assert!(out.contains("<Em>"));assert!(out.contains("<Strong>"));
  assert!(out.contains("[Code:code]"));}
 #[test] fn list_quote_fence(){
  let out=run("- a\n- b\n\n> quoted\n\n```rust\nfn x(){}\n```\n",0);
  assert!(out.contains("<Ul>"));assert!(out.contains("<Quote>"));assert!(out.contains("[Code:fn x(){}"));}
 #[test] fn github_table_task_del(){
  let out=run("- [x] done\n\n|a|b|\n|:-|-:|\n|1|2|\n\n~~gone~~ [x](http://e \"t\")\n",DIALECT_GITHUB);
  assert!(out.contains("<Table>"));assert!(out.contains("<Del>"));assert!(out.contains("<A:http://e>"));}
 #[test] fn setext_hr_link_image(){
  let out=run("Title\n===\n\n---\n\n![alt](img.png)\n",0);
  assert!(out.contains("<H1>"));assert!(out.contains("<Hr>"));assert!(out.contains("<Img>"));}
}
