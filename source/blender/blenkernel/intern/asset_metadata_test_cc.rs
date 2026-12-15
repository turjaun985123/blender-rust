//! Rust port of upstream `source/blender/blenkernel/intern/asset_metadata_test.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/asset_metadata_test.cc";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

//! Port of the gtest: catalog-id set/clear semantics it exercises.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetMetaData { pub catalog_id: [u8;16], pub catalog_simple_name: String }
pub fn uuid_is_nil(u:&[u8;16])->bool{ u.iter().all(|&b|b==0) }
pub fn metadata_catalog_id_clear(m:&mut AssetMetaData){ m.catalog_id=[0;16]; m.catalog_simple_name.clear(); }
/// Trim whitespace, then truncate to 63 *bytes* on a char boundary
/// (upstream truncates the fixed 64-byte buffer; a split UTF-8 sequence
/// is dropped rather than kept invalid).
pub fn metadata_catalog_id_set(m:&mut AssetMetaData, uuid:[u8;16], simple_name:&str){
    m.catalog_id=uuid;
    let trimmed=simple_name.trim();
    let mut out=String::new();
    for ch in trimmed.chars(){ if out.len()+ch.len_utf8()>63 {break;} out.push(ch); }
    m.catalog_simple_name=out;
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn set_catalog_id(){
   let mut meta=AssetMetaData::default(); let uuid=[7u8;16];
   metadata_catalog_id_clear(&mut meta);
   assert!(uuid_is_nil(&meta.catalog_id)); assert_eq!("",meta.catalog_simple_name);
   metadata_catalog_id_set(&mut meta,uuid,"simple");
   assert_eq!(uuid,meta.catalog_id); assert_eq!("simple",meta.catalog_simple_name);
   metadata_catalog_id_set(&mut meta,uuid," Govoriš angleško?    ");
   assert_eq!("Govoriš angleško?",meta.catalog_simple_name);
   let len66="000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20";
   let len63="000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1";
   metadata_catalog_id_set(&mut meta,uuid,len66); assert_eq!(len63,meta.catalog_simple_name);
   metadata_catalog_id_set(&mut meta,uuid,&format!("     {len66} "));
   assert_eq!(len63,meta.catalog_simple_name);
   // Check mark is 3 bytes: total kept must be <=63 bytes.
   metadata_catalog_id_set(&mut meta,uuid,"00010203040506\u{2713}0708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20");
   assert_eq!("00010203040506\u{2713}0708090a0b0c0d0e0f101112131415161718191a1b1c1d",meta.catalog_simple_name);
   assert!(meta.catalog_simple_name.len()<=63);
 }
}
