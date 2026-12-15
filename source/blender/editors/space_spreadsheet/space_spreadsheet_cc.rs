//! Spreadsheet space type: creation, tables/columns, regions, listeners.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/space_spreadsheet.cc";
pub const ORIGINAL_LINES: u32 = 884;
pub const STATUS: &str = "written-partial: geometry data-source evaluation, table drawing and message-bus subscription are stand-ins; space/table/column state logic implemented";
pub const SPACE_SPREADSHEET: i32 = 23;
pub const SPREADSHEET_COLUMN_FLAG_UNAVAILABLE: i32 = 1;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum RegionType { Header, Footer, Tools, Ui, Window }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Alignment { Top, Bottom, Left, Right, None }
#[derive(Debug, Clone, PartialEq)] pub struct Region{pub region_type:RegionType,pub alignment:Alignment,pub hidden:bool}
#[derive(Debug, Clone, PartialEq)]
pub struct SpreadsheetColumn{pub id:String,pub display_name:String,pub data_type:String,pub flag:i32,pub width:f32,pub last_used:i64}
impl SpreadsheetColumn{pub fn is_available(&self)->bool{self.flag&SPREADSHEET_COLUMN_FLAG_UNAVAILABLE==0}}
#[derive(Debug, Clone, PartialEq)]
pub struct SpreadsheetTable{pub id:String,pub columns:Vec<SpreadsheetColumn>,pub flag:i32,pub last_used:i64,pub column_use_clock:i64}
#[derive(Debug, Clone, PartialEq)]
pub struct RowFilter{pub column_name:String,pub operation:i32,pub flag:i32,pub value:String}
#[derive(Debug, Clone, PartialEq)]
pub struct SpaceSpreadsheet{pub spacetype:i32,pub regions:Vec<Region>,pub tables:Vec<SpreadsheetTable>,
    pub row_filters:Vec<RowFilter>,pub filter_flag:i32,pub flag:i32,pub object_name:Option<String>,
    pub geometry_table_id:String,pub table_use_clock:i64,pub context_path:Vec<String>}
pub const SPREADSHEET_FILTER_ENABLE:i32=1;
pub fn spreadsheet_create(header_bottom:bool)->SpaceSpreadsheet{
    let ha=if header_bottom{Alignment::Bottom}else{Alignment::Top};
    let fa=if header_bottom{Alignment::Top}else{Alignment::Bottom};
    SpaceSpreadsheet{spacetype:SPACE_SPREADSHEET,
        regions:vec![Region{region_type:RegionType::Header,alignment:ha,hidden:false},
            Region{region_type:RegionType::Footer,alignment:fa,hidden:false},
            Region{region_type:RegionType::Tools,alignment:Alignment::Left,hidden:false},
            Region{region_type:RegionType::Ui,alignment:Alignment::Right,hidden:true},
            Region{region_type:RegionType::Window,alignment:Alignment::None,hidden:false}],
        tables:Vec::new(),row_filters:Vec::new(),filter_flag:SPREADSHEET_FILTER_ENABLE,flag:0,
        object_name:None,geometry_table_id:"geometry".into(),table_use_clock:0,context_path:Vec::new()}
}
pub fn spreadsheet_free(space:SpaceSpreadsheet){drop(space);}
pub fn spreadsheet_duplicate(space:&SpaceSpreadsheet)->SpaceSpreadsheet{space.clone()}
pub fn spreadsheet_keymap()->&'static str{"Spreadsheet"}
pub fn spreadsheet_id_remap(space:&mut SpaceSpreadsheet,old:&str,new:&str){
    if space.object_name.as_deref()==Some(old){space.object_name=Some(new.to_owned());}}
pub fn spreadsheet_foreach_id(space:&SpaceSpreadsheet)->Vec<String>{space.object_name.clone().into_iter().collect()}
pub fn get_current_id(space:&SpaceSpreadsheet)->Option<&str>{space.object_name.as_deref()}
pub fn view_active_object(space:&mut SpaceSpreadsheet,active:Option<&str>){space.object_name=active.map(|s|s.to_owned());}
pub fn spreadsheet_update_context(space:&mut SpaceSpreadsheet,path:Vec<String>){space.context_path=path;}
pub fn spreadsheet_get_object_eval(space:&SpaceSpreadsheet)->Option<String>{space.object_name.clone()}
pub fn get_active_table_id(space:&SpaceSpreadsheet)->Option<&str>{space.tables.first().map(|t|t.id.as_str())}
pub fn get_active_table(space:&mut SpaceSpreadsheet)->Option<&mut SpreadsheetTable>{space.tables.first_mut()}
pub fn get_index_column_width(tot_rows:i32,char_width:f32,ui_unit_x:f32)->i32{
    let digits=(tot_rows-1).max(0).to_string().len() as f32;
    (digits*char_width+ui_unit_x*0.75) as i32
}
#[derive(Debug,Clone,PartialEq)]
pub struct DataSourceColumns{pub available:Vec<String>,pub defaults:Vec<(String,bool)>}
pub fn update_visible_columns(table:&mut SpreadsheetTable,source:&DataSourceColumns){
    let mut handled:Vec<String>=Vec::new();let mut new_columns:Vec<SpreadsheetColumn>=Vec::new();
    for col in table.columns.drain(..){
        if handled.contains(&col.id){continue;}
        handled.push(col.id.clone());let mut col=col;
        if source.available.contains(&col.id){col.flag&=!SPREADSHEET_COLUMN_FLAG_UNAVAILABLE;}
        else{col.flag|=SPREADSHEET_COLUMN_FLAG_UNAVAILABLE;}
        new_columns.push(col);
    }
    for (id,is_extra) in &source.defaults{
        if handled.contains(id)||!source.available.contains(id){continue;}
        table.column_use_clock+=1;
        let col=SpreadsheetColumn{id:id.clone(),display_name:id.clone(),data_type:String::new(),flag:0,width:0.0,last_used:table.column_use_clock};
        if *is_extra{new_columns.insert(0,col);}else{new_columns.push(col);}
        handled.push(id.clone());
    }
    for col in &mut new_columns{
        if table.column_use_clock<col.last_used||col.is_available(){col.last_used=table.column_use_clock;}
    }
    table.columns=new_columns;
    spreadsheet_table_remove_unused_columns(table,64);
}
pub fn spreadsheet_table_remove_unused_columns(table:&mut SpreadsheetTable,max_columns:usize){
    while table.columns.len()>max_columns{
        if let Some((pos,_))=table.columns.iter().enumerate().filter(|(_,c)|!c.is_available()).min_by_key(|(_,c)|c.last_used){
            table.columns.remove(pos);
        }else{break;}
    }
}
#[derive(Debug,Clone,PartialEq)]
pub enum DrawCommand{Header,Footer,Dataset,Sidebar,Table(String,usize),Empty}
pub fn spreadsheet_main_region_draw(space:&SpaceSpreadsheet)->Vec<DrawCommand>{
    match space.tables.first(){Some(t)=>vec![DrawCommand::Table(t.id.clone(),t.columns.len())],None=>vec![DrawCommand::Empty]}}
pub fn spreadsheet_header_region_draw()->DrawCommand{DrawCommand::Header}
pub fn spreadsheet_footer_region_draw()->DrawCommand{DrawCommand::Footer}
pub fn spreadsheet_dataset_region_draw()->DrawCommand{DrawCommand::Dataset}
#[derive(Debug,Clone,Copy,PartialEq,Eq)] pub enum Notifier{Object,Geometry,SpaceChanged,Other}
pub fn spreadsheet_main_region_listener(note:Notifier)->bool{matches!(note,Notifier::Object|Notifier::Geometry|Notifier::SpaceChanged)}
pub fn spreadsheet_header_region_listener(note:Notifier)->bool{note==Notifier::SpaceChanged}
pub fn spreadsheet_dataset_region_listener(note:Notifier)->bool{matches!(note,Notifier::Object|Notifier::Geometry)}
#[derive(Debug,Clone,Copy,PartialEq,Eq)] pub enum Cursor{Default,Text,ResizeX}
pub fn spreadsheet_cursor(over_column_border:bool,over_cell:bool)->Cursor{
    if over_column_border{Cursor::ResizeX}else if over_cell{Cursor::Text}else{Cursor::Default}}
#[derive(Debug,Clone,PartialEq)] pub struct RegionTypeDef{pub region_type:RegionType,pub draw:&'static str,pub pref_size_x:f32,pub pref_size_y:f32}
pub const REGION_TYPES:&[RegionTypeDef]=&[
    RegionTypeDef{region_type:RegionType::Window,draw:"spreadsheet_main_region_draw",pref_size_x:0.0,pref_size_y:0.0},
    RegionTypeDef{region_type:RegionType::Header,draw:"spreadsheet_header_region_draw",pref_size_x:0.0,pref_size_y:26.0},
    RegionTypeDef{region_type:RegionType::Footer,draw:"spreadsheet_footer_region_draw",pref_size_x:0.0,pref_size_y:26.0},
    RegionTypeDef{region_type:RegionType::Ui,draw:"panels",pref_size_x:280.0,pref_size_y:0.0},
    RegionTypeDef{region_type:RegionType::Tools,draw:"spreadsheet_dataset_region_draw",pref_size_x:150.0,pref_size_y:0.0},
];
#[derive(Debug,Clone,PartialEq)] pub struct SpaceTypeDef{pub spaceid:i32,pub name:&'static str,pub regions:&'static [RegionTypeDef]}
pub fn register_spacetype()->SpaceTypeDef{SpaceTypeDef{spaceid:SPACE_SPREADSHEET,name:"Spreadsheet",regions:REGION_TYPES}}
#[derive(Debug,Clone,PartialEq)] pub struct BlendRecord{pub fields:Vec<(String,String)>}
pub fn spreadsheet_blend_write(space:&SpaceSpreadsheet)->BlendRecord{
    BlendRecord{fields:vec![("filter_flag".into(),space.filter_flag.to_string()),
        ("object".into(),space.object_name.clone().unwrap_or_default()),
        ("tables".into(),space.tables.iter().map(|t|t.id.clone()).collect::<Vec<_>>().join(","))]}}
pub fn spreadsheet_blend_read_data(rec:&BlendRecord,space:&mut SpaceSpreadsheet){
    for (k,v) in &rec.fields{match k.as_str(){
        "filter_flag"=>space.filter_flag=v.parse().unwrap_or(space.filter_flag),
        "object"=>space.object_name=if v.is_empty(){None}else{Some(v.clone())},
        "tables"=>space.tables=v.split(',').filter(|s|!s.is_empty()).map(|id|SpreadsheetTable{id:id.into(),columns:vec![],flag:0,last_used:0,column_use_clock:0}).collect(),
        _=>{}}}}
#[cfg(test)]
mod tests{use super::*;#[test]fn space_and_columns(){
    let mut s=spreadsheet_create(false);assert_eq!(s.regions.len(),5);
    view_active_object(&mut s,Some("Cube"));assert_eq!(get_current_id(&s),Some("Cube"));
    let mut table=SpreadsheetTable{id:"points".into(),columns:vec![SpreadsheetColumn{id:"old".into(),display_name:"old".into(),data_type:String::new(),flag:0,width:0.0,last_used:0}],flag:0,last_used:0,column_use_clock:0};
    update_visible_columns(&mut table,&DataSourceColumns{available:vec!["position".into()],defaults:vec![("position".into(),true)]});
    assert_eq!(table.columns[0].id,"position");assert!(!table.columns[1].is_available());
    assert!(get_index_column_width(1000,7.0,20.0)>get_index_column_width(10,7.0,20.0));
    assert_eq!(register_spacetype().name,"Spreadsheet");
}}
