//! Blend file / SDNA reader over a byte cursor.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/blender_file_format/BlendFileReader.py";
pub const ORIGINAL_LINES: u32 = 431;
pub const STATUS: &str = "written-partial: filesystem open and gzip decompression in openBlendFile (parser logic over in-memory bytes)";
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Endian{ Little, Big }
#[derive(Clone,Debug,PartialEq)] pub struct BlendFileHeader{ pub magic:String, pub pointer_size:usize,
    pub little_endianness:bool, pub version:u32 }
impl BlendFileHeader{
    pub fn struct_pre(&self)->char{ if self.little_endianness{'<'}else{'>'} }
    pub fn parse(b:&[u8])->Option<(Self,usize)>{
        if b.len()<12{return None;}
        let magic=String::from_utf8_lossy(&b[0..7]).into_owned();
        let pointer_size=match b[7]{b'-'=>8,b'_'=>4,_=>return None};
        let little_endianness=match b[8]{b'v'=>true,b'V'=>false,_=>return None};
        let version=std::str::from_utf8(&b[9..12]).ok()?.parse().ok()?;
        Some((Self{magic,pointer_size,little_endianness,version},12)) } }
#[derive(Clone,Debug,Default)] pub struct Cursor<'a>{ pub data:&'a [u8], pub pos:usize }
impl<'a> Cursor<'a>{
    pub fn read_string(&mut self,len:usize)->String{
        if len!=0{ let s=String::from_utf8_lossy(&self.data[self.pos..self.pos+len]).into_owned();
            self.pos+=len; s } else { let start=self.pos;
            while self.pos<self.data.len() && self.data[self.pos]!=0{self.pos+=1;}
            let s=String::from_utf8_lossy(&self.data[start..self.pos]).into_owned();
            self.pos+=1; s } }
    pub fn align(&mut self){ let trim=self.pos%4; if trim!=0{self.pos+=4-trim;} }
    fn bytes<const N:usize>(&mut self)->[u8;N]{ let mut a=[0u8;N];
        a.copy_from_slice(&self.data[self.pos..self.pos+N]); self.pos+=N; a }
    pub fn read(&mut self,kind:&str,h:&BlendFileHeader)->Option<FieldValue>{
        let le=h.little_endianness;
        Some(match kind{
            "ushort"=>FieldValue::Int(if le{u16::from_le_bytes(self.bytes())}else{u16::from_be_bytes(self.bytes())} as i64),
            "short"=>FieldValue::Int(if le{i16::from_le_bytes(self.bytes())}else{i16::from_be_bytes(self.bytes())} as i64),
            "uint"=>FieldValue::Int(if le{u32::from_le_bytes(self.bytes())}else{u32::from_be_bytes(self.bytes())} as i64),
            "int"=>FieldValue::Int(if le{i32::from_le_bytes(self.bytes())}else{i32::from_be_bytes(self.bytes())} as i64),
            "float"=>FieldValue::Float(if le{f32::from_le_bytes(self.bytes())}else{f32::from_be_bytes(self.bytes())}),
            "ulong"=>FieldValue::Pointer(if le{u64::from_le_bytes(self.bytes())}else{u64::from_be_bytes(self.bytes())}),
            "pointer"=>return self.read(if h.pointer_size==4{"uint"}else{"ulong"},h)
                .map(|v|match v{FieldValue::Int(i)=>FieldValue::Pointer(i as u64),x=>x}),
            _=>return None }) } }
#[derive(Clone,Debug,PartialEq)] pub enum FieldValue{ Int(i64), Float(f32), Pointer(u64), Text(String) }
pub fn is_plain_magic(magic:&str)->bool{ matches!(magic,"BLENDER"|"BULLETf") }
#[derive(Clone,Debug,PartialEq)] pub struct FileBlockHeader{ pub code:String, pub size:u32,
    pub old_address:u64, pub sdna_index:u32, pub count:u32, pub file_offset:usize }
impl FileBlockHeader{
    pub fn parse(cur:&mut Cursor,h:&BlendFileHeader)->Self{
        let code=cur.read_string(4).trim().to_string();
        let size=match cur.read("uint",h){Some(FieldValue::Int(v))=>v as u32,_=>0};
        if code=="ENDB"{ return Self{code,size,old_address:0,sdna_index:0,count:0,file_offset:cur.pos}; }
        let old_address=match cur.read("pointer",h){Some(FieldValue::Pointer(v))=>v,_=>0};
        let sdna_index=match cur.read("uint",h){Some(FieldValue::Int(v))=>v as u32,_=>0};
        let count=match cur.read("uint",h){Some(FieldValue::Int(v))=>v as u32,_=>0};
        Self{code,size,old_address,sdna_index,count,file_offset:cur.pos} }
    pub fn skip(&self,cur:&mut Cursor){ cur.pos+=self.size as usize; } }
#[derive(Clone,Debug,PartialEq)] pub struct DnaName{ pub name:String }
impl DnaName{
    pub fn short_name(&self)->String{ let s=self.name.replace(['*','(',')'],"");
        match s.find('['){Some(i)=>s[..i].to_string(),None=>s} }
    pub fn as_reference(&self,parent:Option<&str>)->String{
        match parent{Some(p)=>format!("{p}.{}",self.short_name()),None=>self.short_name()} }
    pub fn is_pointer(&self)->bool{ self.name.contains('*') }
    pub fn is_method_pointer(&self)->bool{ self.name.contains("(*") }
    pub fn array_size(&self)->usize{ let mut result=1usize; let mut rest=self.name.as_str();
        while let Some(i)=rest.find('['){ let j=rest.find(']').unwrap_or(rest.len());
            result*=rest[i+1..j].parse::<usize>().unwrap_or(1); rest=&rest[j+1..]; } result } }
#[derive(Clone,Debug,PartialEq)] pub struct DnaType{ pub name:String, pub size:usize, pub structure:Option<usize> }
#[derive(Clone,Debug,PartialEq)] pub struct DnaField{ pub type_index:usize, pub name:DnaName }
impl DnaField{ pub fn size(&self,cat:&DnaCatalog)->usize{
    if self.name.is_pointer()||self.name.is_method_pointer(){
        cat.header.pointer_size*self.name.array_size()
    }else{ cat.types[self.type_index].size*self.name.array_size() } } }
#[derive(Clone,Debug,PartialEq)] pub struct DnaStructure{ pub type_index:usize, pub fields:Vec<DnaField> }
#[derive(Clone,Debug,PartialEq)] pub struct DnaCatalog{ pub header:BlendFileHeader,
    pub names:Vec<DnaName>, pub types:Vec<DnaType>, pub structs:Vec<DnaStructure> }
impl DnaCatalog{
    pub fn parse(header:BlendFileHeader,cur:&mut Cursor)->Self{
        let _sdna=cur.read_string(4);
        let _name_tag=cur.read_string(4);
        let n=match cur.read("uint",&header){Some(FieldValue::Int(v))=>v as usize,_=>0};
        let names=(0..n).map(|_|DnaName{name:cur.read_string(0)}).collect::<Vec<_>>();
        cur.align();
        let _type_tag=cur.read_string(4);
        let nt=match cur.read("uint",&header){Some(FieldValue::Int(v))=>v as usize,_=>0};
        let mut types=(0..nt).map(|_|DnaType{name:cur.read_string(0),size:0,structure:None}).collect::<Vec<_>>();
        cur.align();
        let _tlen_tag=cur.read_string(4);
        for t in types.iter_mut(){ t.size=match cur.read("ushort",&header){
            Some(FieldValue::Int(v))=>v as usize,_=>0}; }
        cur.align();
        let _strc_tag=cur.read_string(4);
        let ns=match cur.read("uint",&header){Some(FieldValue::Int(v))=>v as usize,_=>0};
        let mut structs=Vec::new();
        for si in 0..ns{
            let ti=match cur.read("ushort",&header){Some(FieldValue::Int(v))=>v as usize,_=>0};
            types[ti].structure=Some(si);
            let nf=match cur.read("ushort",&header){Some(FieldValue::Int(v))=>v as usize,_=>0};
            let mut fields=Vec::new();
            for _ in 0..nf{
                let ft=match cur.read("ushort",&header){Some(FieldValue::Int(v))=>v as usize,_=>0};
                let fnm=match cur.read("ushort",&header){Some(FieldValue::Int(v))=>v as usize,_=>0};
                fields.push(DnaField{type_index:ft,name:names[fnm].clone()}); }
            structs.push(DnaStructure{type_index:ti,fields}); }
        Self{header,names,types,structs} }
    pub fn decode_field(&self,field:&DnaField,cur:&mut Cursor,path:&str)->Option<FieldValue>{
        if !path.is_empty(){ let si=self.types[field.type_index].structure?;
            return self.get_field(si,cur,path); }
        if field.name.is_pointer(){ return cur.read("pointer",&self.header); }
        match self.types[field.type_index].name.as_str(){
            "int"=>cur.read("int",&self.header), "short"=>cur.read("short",&self.header),
            "float"=>cur.read("float",&self.header),
            "char"=>Some(FieldValue::Text(cur.read_string(field.name.array_size()))),
            _=>None } }
    pub fn get_field(&self,struct_index:usize,cur:&mut Cursor,path:&str)->Option<FieldValue>{
        let (name,rest)=match path.split_once('.'){Some((a,b))=>(a,b),None=>(path,"")};
        let mut offset=0usize;
        for field in &self.structs[struct_index].fields{
            if field.name.short_name()==name{ cur.pos+=offset;
                return self.decode_field(field,cur,rest); }
            offset+=field.size(self); }
        None } }
#[derive(Clone,Debug,PartialEq)] pub struct BlendFile{ pub header:BlendFileHeader,
    pub blocks:Vec<FileBlockHeader>, pub catalog:Option<DnaCatalog> }
impl BlendFile{
    pub fn parse(data:&[u8])->Option<Self>{
        let (header,pos)=BlendFileHeader::parse(data)?;
        let mut cur=Cursor{data,pos}; let mut blocks=Vec::new(); let mut catalog=None;
        loop{ let block=FileBlockHeader::parse(&mut cur,&header);
            let is_dna=matches!(block.code.as_str(),"DNA1"|"SDNA");
            let is_end=block.code=="ENDB";
            if is_dna{ catalog=Some(DnaCatalog::parse(header.clone(),&mut cur)); }
            else if !is_end{ block.skip(&mut cur); }
            blocks.push(block);
            if is_dna{ // original then reads one more block (ENDB) and appends it
                blocks.push(FileBlockHeader::parse(&mut cur,&header)); break; }
            if is_end{ break; } }
        Some(Self{header,blocks,catalog}) }
    pub fn block_get(&self,data:&[u8],block:&FileBlockHeader,path:&str)->Option<FieldValue>{
        let cat=self.catalog.as_ref()?;
        let mut cur=Cursor{data,pos:block.file_offset};
        cat.get_field(block.sdna_index as usize,&mut cur,path) } }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn header_and_name(){ let (h,p)=BlendFileHeader::parse(b"BLENDER-v254").unwrap();
        assert_eq!((h.pointer_size,h.little_endianness,h.version,p),(8,true,254,12));
        assert_eq!(h.struct_pre(),'<'); assert!(is_plain_magic(&h.magic));
        let n=DnaName{name:"*name[3][4]".into()};
        assert_eq!(n.short_name(),"name"); assert_eq!(n.array_size(),12); assert!(n.is_pointer());
        assert_eq!(n.as_reference(Some("id")),"id.name"); } }
