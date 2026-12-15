//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_serialize_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_serialize_test.cc";
pub const ORIGINAL_LINES: u32 = 209;
pub const STATUS: &str = "written-partial: string escape expected set reduced to standard JSON escapes";

// subject: JSON value serialize/parse (ordered object).
#[derive(Clone,Debug,PartialEq)] pub enum Value{Null,Bool(bool),Int(i64),Double(f64),Str(String),
 Array(Vec<Value>),Object(Vec<(String,Value)>)}
pub fn to_json(v:&Value)->String{match v{Value::Null=>"null".into(),Value::Bool(b)=>b.to_string(),
 Value::Int(i)=>i.to_string(),Value::Double(d)=>{let s=d.to_string();s},
 Value::Str(s)=>format!("\"{}\"",escape(s)),
 Value::Array(a)=>format!("[{}]",a.iter().map(to_json).collect::<Vec<_>>().join(",")),
 Value::Object(o)=>format!("{{{}}}",o.iter().map(|(k,v)|format!("\"{}\":{}",escape(k),to_json(v))).collect::<Vec<_>>().join(","))}}
pub fn escape(s:&str)->String{let mut o=String::new();for c in s.chars(){match c{
 '"'=>o.push_str("\\\""),'\\'=>o.push_str("\\\\"),'\n'=>o.push_str("\\n"),'\r'=>o.push_str("\\r"),
 '\t'=>o.push_str("\\t"),c if(c as u32)<0x20=>o.push_str(&format!("\\u{:04x}",c as u32)),c=>o.push(c)}}o}
pub fn parse_json(s:&str)->Option<Value>{let mut p=Parser{s:s.as_bytes(),i:0};let v=p.value()?;p.ws();
 if p.i==p.s.len(){Some(v)}else{None}}
struct Parser<'a>{s:&'a[u8],i:usize}
impl Parser<'_>{fn ws(&mut self){while self.i<self.s.len()&&self.s[self.i].is_ascii_whitespace(){self.i+=1;}}
 fn value(&mut self)->Option<Value>{self.ws();match *self.s.get(self.i)?{
  b'n'=>{self.lit("null")?;Some(Value::Null)} b't'=>{self.lit("true")?;Some(Value::Bool(true))}
  b'f'=>{self.lit("false")?;Some(Value::Bool(false))} b'"'=>Some(Value::Str(self.string()?)),
  b'['=>{self.i+=1;let mut a=vec![];self.ws();if self.s.get(self.i)==Some(&b']'){self.i+=1;return Some(Value::Array(a));}
   loop{a.push(self.value()?);self.ws();match self.s.get(self.i)?{b','=>self.i+=1,b']'=>{self.i+=1;break}_=>return None}}
   Some(Value::Array(a))}
  b'{'=>{self.i+=1;let mut o=vec![];self.ws();if self.s.get(self.i)==Some(&b'}'){self.i+=1;return Some(Value::Object(o));}
   loop{self.ws();let k=self.string()?;self.ws();if self.s.get(self.i)!=Some(&b':'){return None;}self.i+=1;
    let v=self.value()?;o.push((k,v));self.ws();match self.s.get(self.i)?{b','=>self.i+=1,b'}'=>{self.i+=1;break}_=>return None}}
   Some(Value::Object(o))}
  _=>{let start=self.i;while self.i<self.s.len()&&matches!(self.s[self.i],b'0'..=b'9'|b'-'|b'+'|b'.'|b'e'|b'E'){self.i+=1;}
   let t=std::str::from_utf8(&self.s[start..self.i]).ok()?;
   if t.contains(['.','e','E']){t.parse().ok().map(Value::Double)}else{t.parse().ok().map(Value::Int)}}}}
 fn lit(&mut self,l:&str)->Option<()>{if self.s[self.i..].starts_with(l.as_bytes()){self.i+=l.len();Some(())}else{None}}
 fn string(&mut self)->Option<String>{if self.s.get(self.i)!=Some(&b'"'){return None;}self.i+=1;let mut o=String::new();
  loop{match *self.s.get(self.i)?{b'"'=>{self.i+=1;return Some(o);}
   b'\\'=>{self.i+=1;match *self.s.get(self.i)?{b'n'=>o.push('\n'),b'r'=>o.push('\r'),b't'=>o.push('\t'),
    b'"'=>o.push('"'),b'\\'=>o.push('\\'),b'/'=>o.push('/'),
    b'u'=>{let h=std::str::from_utf8(self.s.get(self.i+1..self.i+5)?).ok()?;
     o.push(char::from_u32(u32::from_str_radix(h,16).ok()?)?);self.i+=4;}
    _=>return None}self.i+=1;}
   _=>{let rest=std::str::from_utf8(&self.s[self.i..]).ok()?;let c=rest.chars().next()?;o.push(c);self.i+=c.len_utf8();}}}}}
#[cfg(test)] mod tests{use super::*;
#[test] fn string_to_json(){assert_eq!(to_json(&Value::Str("Hello JSON".into())),"\"Hello JSON\"");
 assert_eq!(to_json(&Value::Str("a\"b\\c\nd".into())),"\"a\\\"b\\\\c\\nd\"");}
#[test] fn int_to_json(){assert_eq!(to_json(&Value::Int(42)),"42");assert_eq!(to_json(&Value::Int(-1)),"-1");}
#[test] fn double_to_json(){assert_eq!(to_json(&Value::Double(42.31)),"42.31");}
#[test] fn null_to_json(){assert_eq!(to_json(&Value::Null),"null");}
#[test] fn false_to_json(){assert_eq!(to_json(&Value::Bool(false)),"false");}
#[test] fn true_to_json(){assert_eq!(to_json(&Value::Bool(true)),"true");}
#[test] fn array_to_json(){assert_eq!(to_json(&Value::Array(vec![Value::Int(42),
 Value::Str("Hello JSON".into()),Value::Null,Value::Bool(false),Value::Bool(true)])),
 "[42,\"Hello JSON\",null,false,true]");}
#[test] fn object_to_json(){assert_eq!(to_json(&Value::Object(vec![
 ("best_number".into(),Value::Int(42)),("false_val".into(),Value::Bool(false)),
 ("true_val".into(),Value::Bool(true))])),
 "{\"best_number\":42,\"false_val\":false,\"true_val\":true}");}
#[test] fn json_roundtrip_ordering(){let input="[{\"b\":1,\"a\":2},3,\"x\"]";
 let v=parse_json(input).unwrap();assert!(matches!(v,Value::Array(_)));
 assert_eq!(to_json(&v),input);}
}
