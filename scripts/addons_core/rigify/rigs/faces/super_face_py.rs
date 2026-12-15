//! faces.super_face: legacy monolithic face rig (deprecated; upgrade_face converts it to modular skin face).
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/faces/super_face.py";
pub const ORIGINAL_LINES:u32=2392;
pub const STATUS:&str="written-partial: bpy bone creation/parenting/constraints/drivers/widgets for the full legacy face";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("Rig",&[])];
pub const PARAMETERS:&[Param]=&[
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[];
const DELEGATED_TABLE:&[(&str,&str)]=&[("add_parameters","ControlLayersOption.FACE_PRIMARY.add_parameters"),("add_parameters","ControlLayersOption.FACE_SECONDARY.add_parameters"),("parameters_ui","ControlLayersOption.FACE_PRIMARY.parameters_ui"),("parameters_ui","ControlLayersOption.FACE_SECONDARY.parameters_ui")];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("Rig","__init__",""),("Rig","orient_org_bones",""),("Rig","symmetrical_split",""),("Rig","create_deformation",""),("Rig","create_ctrl",""),("Rig","create_tweak",""),("Rig","all_controls",""),("Rig","create_mch",""),("Rig","parent_bones",""),("Rig","make_constraints",""),("Rig","constraints",""),("Rig","drivers_and_props",""),("Rig","create_bones",""),("Rig","generate",""),("","add_parameters",""),("","parameters_ui",""),("","create_sample",""),("","create_square_widget","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
    SampleBone{name:"face",head:[-0.0,-0.0013,0.0437],tail:[-0.0,-0.0013,0.1048],roll:0.0,connect:false,parent:"",rigify_type:"faces.super_face",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"nose",head:[0.0,-0.0905,0.1125],tail:[0.0,-0.1105,0.0864],roll:0.0,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip.T.L",head:[0.0,-0.1022,0.0563],tail:[0.0131,-0.0986,0.0567],roll:0.0,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip.B.L",head:[0.0,-0.0993,0.0455],tail:[0.0124,-0.0938,0.0488],roll:-0.0789,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"jaw",head:[0.0,-0.0389,0.0222],tail:[0.0,-0.0923,0.0044],roll:0.0,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"ear.L",head:[0.0616,-0.0083,0.0886],tail:[0.0663,-0.0101,0.1151],roll:-0.0324,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"ear.R",head:[-0.0616,-0.0083,0.0886],tail:[-0.0663,-0.0101,0.1151],roll:0.0324,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip.T.R",head:[-0.0,-0.1022,0.0563],tail:[-0.0131,-0.0986,0.0567],roll:-0.0,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip.B.R",head:[-0.0,-0.0993,0.0455],tail:[-0.0124,-0.0938,0.0488],roll:0.0789,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.B.L",head:[0.053,-0.0705,0.1153],tail:[0.0472,-0.078,0.1192],roll:0.0412,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.T.L",head:[0.0515,-0.0692,0.1104],tail:[0.0474,-0.0785,0.1136],roll:0.1166,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.B.R",head:[-0.053,-0.0705,0.1153],tail:[-0.0472,-0.078,0.1192],roll:-0.0412,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.T.R",head:[-0.0515,-0.0692,0.1104],tail:[-0.0474,-0.0785,0.1136],roll:-0.1166,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"forehead.L",head:[0.0113,-0.0764,0.1611],tail:[0.0144,-0.0912,0.1236],roll:1.4313,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"forehead.R",head:[-0.0113,-0.0764,0.1611],tail:[-0.0144,-0.0912,0.1236],roll:-1.4313,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"eye.L",head:[0.036,-0.0686,0.1107],tail:[0.036,-0.0848,0.1107],roll:0.0,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"eye.R",head:[-0.036,-0.0686,0.1107],tail:[-0.036,-0.0848,0.1107],roll:0.0,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"cheek.T.L",head:[0.0568,-0.0506,0.1052],tail:[0.0379,-0.0834,0.0816],roll:-0.0096,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"cheek.T.R",head:[-0.0568,-0.0506,0.1052],tail:[-0.0379,-0.0834,0.0816],roll:0.0096,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"teeth.T",head:[0.0,-0.0927,0.0613],tail:[0.0,-0.0621,0.0613],roll:0.0,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"teeth.B",head:[0.0,-0.0881,0.0397],tail:[0.0,-0.0575,0.0397],roll:0.0,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"tongue",head:[0.0,-0.0781,0.0493],tail:[0.0,-0.062,0.0567],roll:0.0,connect:false,parent:"face",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"nose.001",head:[0.0,-0.1105,0.0864],tail:[0.0,-0.1193,0.0771],roll:0.0,connect:true,parent:"nose",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip.T.L.001",head:[0.0131,-0.0986,0.0567],tail:[0.0236,-0.0877,0.0519],roll:0.0236,connect:true,parent:"lip.T.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip.B.L.001",head:[0.0124,-0.0938,0.0488],tail:[0.0236,-0.0877,0.0519],roll:0.0731,connect:true,parent:"lip.B.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"chin",head:[0.0,-0.0923,0.0044],tail:[0.0,-0.0921,0.0158],roll:0.0,connect:true,parent:"jaw",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"ear.L.001",head:[0.0663,-0.0101,0.1151],tail:[0.0804,0.0065,0.1189],roll:0.0656,connect:true,parent:"ear.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"ear.R.001",head:[-0.0663,-0.0101,0.1151],tail:[-0.0804,0.0065,0.1189],roll:-0.0656,connect:true,parent:"ear.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip.T.R.001",head:[-0.0131,-0.0986,0.0567],tail:[-0.0236,-0.0877,0.0519],roll:-0.0236,connect:true,parent:"lip.T.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lip.B.R.001",head:[-0.0124,-0.0938,0.0488],tail:[-0.0236,-0.0877,0.0519],roll:-0.0731,connect:true,parent:"lip.B.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.B.L.001",head:[0.0472,-0.078,0.1192],tail:[0.0387,-0.0832,0.1202],roll:0.0192,connect:true,parent:"brow.B.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.T.L.001",head:[0.0474,-0.0785,0.1136],tail:[0.0394,-0.0838,0.1147],roll:0.0791,connect:true,parent:"lid.T.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.B.R.001",head:[-0.0472,-0.078,0.1192],tail:[-0.0387,-0.0832,0.1202],roll:-0.0192,connect:true,parent:"brow.B.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.T.R.001",head:[-0.0474,-0.0785,0.1136],tail:[-0.0394,-0.0838,0.1147],roll:-0.0791,connect:true,parent:"lid.T.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"forehead.L.001",head:[0.0321,-0.0663,0.1646],tail:[0.0394,-0.0828,0.131],roll:0.9928,connect:false,parent:"forehead.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"forehead.R.001",head:[-0.0321,-0.0663,0.1646],tail:[-0.0394,-0.0828,0.131],roll:-0.9928,connect:false,parent:"forehead.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"cheek.T.L.001",head:[0.0379,-0.0834,0.0816],tail:[0.0093,-0.0846,0.1002],roll:0.032,connect:true,parent:"cheek.T.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"cheek.T.R.001",head:[-0.0379,-0.0834,0.0816],tail:[-0.0093,-0.0846,0.1002],roll:-0.032,connect:true,parent:"cheek.T.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"tongue.001",head:[0.0,-0.062,0.0567],tail:[0.0,-0.0406,0.0584],roll:0.0,connect:true,parent:"tongue",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"nose.002",head:[0.0,-0.1193,0.0771],tail:[0.0,-0.1118,0.0739],roll:0.0,connect:true,parent:"nose.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"chin.001",head:[0.0,-0.0921,0.0158],tail:[0.0,-0.0914,0.0404],roll:0.0,connect:true,parent:"chin",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"ear.L.002",head:[0.0804,0.0065,0.1189],tail:[0.0808,0.0056,0.0935],roll:-0.0265,connect:true,parent:"ear.L.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"ear.R.002",head:[-0.0804,0.0065,0.1189],tail:[-0.0808,0.0056,0.0935],roll:0.0265,connect:true,parent:"ear.R.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.B.L.002",head:[0.0387,-0.0832,0.1202],tail:[0.0295,-0.0826,0.1179],roll:-0.0278,connect:true,parent:"brow.B.L.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.T.L.002",head:[0.0394,-0.0838,0.1147],tail:[0.0317,-0.0832,0.1131],roll:-0.0356,connect:true,parent:"lid.T.L.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.B.R.002",head:[-0.0387,-0.0832,0.1202],tail:[-0.0295,-0.0826,0.1179],roll:0.0278,connect:true,parent:"brow.B.R.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.T.R.002",head:[-0.0394,-0.0838,0.1147],tail:[-0.0317,-0.0832,0.1131],roll:0.0356,connect:true,parent:"lid.T.R.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"forehead.L.002",head:[0.0482,-0.0506,0.162],tail:[0.0556,-0.0689,0.1249],roll:0.4509,connect:false,parent:"forehead.L.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"forehead.R.002",head:[-0.0482,-0.0506,0.162],tail:[-0.0556,-0.0689,0.1249],roll:-0.4509,connect:false,parent:"forehead.R.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"nose.L",head:[0.0093,-0.0846,0.1002],tail:[0.0118,-0.0966,0.0757],roll:-0.0909,connect:true,parent:"cheek.T.L.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"nose.R",head:[-0.0093,-0.0846,0.1002],tail:[-0.0118,-0.0966,0.0757],roll:0.0909,connect:true,parent:"cheek.T.R.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"tongue.002",head:[0.0,-0.0406,0.0584],tail:[0.0,-0.0178,0.0464],roll:0.0,connect:true,parent:"tongue.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"nose.003",head:[0.0,-0.1118,0.0739],tail:[0.0,-0.1019,0.0733],roll:0.0,connect:true,parent:"nose.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"ear.L.003",head:[0.0808,0.0056,0.0935],tail:[0.0677,-0.0109,0.0752],roll:0.3033,connect:true,parent:"ear.L.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"ear.R.003",head:[-0.0808,0.0056,0.0935],tail:[-0.0677,-0.0109,0.0752],roll:-0.3033,connect:true,parent:"ear.R.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.B.L.003",head:[0.0295,-0.0826,0.1179],tail:[0.0201,-0.0812,0.1095],roll:0.0417,connect:true,parent:"brow.B.L.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.T.L.003",head:[0.0317,-0.0832,0.1131],tail:[0.0237,-0.0826,0.1058],roll:0.0245,connect:true,parent:"lid.T.L.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.B.R.003",head:[-0.0295,-0.0826,0.1179],tail:[-0.0201,-0.0812,0.1095],roll:-0.0417,connect:true,parent:"brow.B.R.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.T.R.003",head:[-0.0317,-0.0832,0.1131],tail:[-0.0237,-0.0826,0.1058],roll:-0.0245,connect:true,parent:"lid.T.R.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"temple.L",head:[0.0585,-0.0276,0.149],tail:[0.0607,-0.0295,0.0962],roll:-0.065,connect:false,parent:"forehead.L.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"temple.R",head:[-0.0585,-0.0276,0.149],tail:[-0.0607,-0.0295,0.0962],roll:0.065,connect:false,parent:"forehead.R.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"nose.L.001",head:[0.0118,-0.0966,0.0757],tail:[0.0,-0.1193,0.0771],roll:0.107,connect:true,parent:"nose.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"nose.R.001",head:[-0.0118,-0.0966,0.0757],tail:[-0.0,-0.1193,0.0771],roll:-0.107,connect:true,parent:"nose.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"nose.004",head:[0.0,-0.1019,0.0733],tail:[0.0,-0.1014,0.0633],roll:0.0,connect:true,parent:"nose.003",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"ear.L.004",head:[0.0677,-0.0109,0.0752],tail:[0.0616,-0.0083,0.0886],roll:0.1518,connect:true,parent:"ear.L.003",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"ear.R.004",head:[-0.0677,-0.0109,0.0752],tail:[-0.0616,-0.0083,0.0886],roll:-0.1518,connect:true,parent:"ear.R.003",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.B.L",head:[0.0237,-0.0826,0.1058],tail:[0.0319,-0.0831,0.105],roll:-0.1108,connect:true,parent:"lid.T.L.003",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.B.R",head:[-0.0237,-0.0826,0.1058],tail:[-0.0319,-0.0831,0.105],roll:0.1108,connect:true,parent:"lid.T.R.003",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"jaw.L",head:[0.0607,-0.0295,0.0962],tail:[0.0451,-0.0338,0.0533],roll:0.0871,connect:true,parent:"temple.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"jaw.R",head:[-0.0607,-0.0295,0.0962],tail:[-0.0451,-0.0338,0.0533],roll:-0.0871,connect:true,parent:"temple.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.B.L.001",head:[0.0319,-0.0831,0.105],tail:[0.0389,-0.0826,0.105],roll:-0.0207,connect:true,parent:"lid.B.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.B.R.001",head:[-0.0319,-0.0831,0.105],tail:[-0.0389,-0.0826,0.105],roll:0.0207,connect:true,parent:"lid.B.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"jaw.L.001",head:[0.0451,-0.0338,0.0533],tail:[0.0166,-0.0758,0.0187],roll:0.0458,connect:true,parent:"jaw.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"jaw.R.001",head:[-0.0451,-0.0338,0.0533],tail:[-0.0166,-0.0758,0.0187],roll:-0.0458,connect:true,parent:"jaw.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.B.L.002",head:[0.0389,-0.0826,0.105],tail:[0.0472,-0.0781,0.1068],roll:0.0229,connect:true,parent:"lid.B.L.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.B.R.002",head:[-0.0389,-0.0826,0.105],tail:[-0.0472,-0.0781,0.1068],roll:-0.0229,connect:true,parent:"lid.B.R.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"chin.L",head:[0.0166,-0.0758,0.0187],tail:[0.0236,-0.0877,0.0519],roll:0.1513,connect:true,parent:"jaw.L.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"chin.R",head:[-0.0166,-0.0758,0.0187],tail:[-0.0236,-0.0877,0.0519],roll:-0.1513,connect:true,parent:"jaw.R.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.B.L.003",head:[0.0472,-0.0781,0.1068],tail:[0.0515,-0.0692,0.1104],roll:-0.0147,connect:true,parent:"lid.B.L.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"lid.B.R.003",head:[-0.0472,-0.0781,0.1068],tail:[-0.0515,-0.0692,0.1104],roll:0.0147,connect:true,parent:"lid.B.R.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"cheek.B.L",head:[0.0236,-0.0877,0.0519],tail:[0.0493,-0.0691,0.0632],roll:0.0015,connect:true,parent:"chin.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"cheek.B.R",head:[-0.0236,-0.0877,0.0519],tail:[-0.0493,-0.0691,0.0632],roll:-0.0015,connect:true,parent:"chin.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"cheek.B.L.001",head:[0.0493,-0.0691,0.0632],tail:[0.0568,-0.0506,0.1052],roll:-0.0,connect:true,parent:"cheek.B.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"cheek.B.R.001",head:[-0.0493,-0.0691,0.0632],tail:[-0.0568,-0.0506,0.1052],roll:0.0,connect:true,parent:"cheek.B.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.T.L",head:[0.0568,-0.0506,0.1052],tail:[0.0556,-0.0689,0.1249],roll:0.199,connect:true,parent:"cheek.B.L.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.T.R",head:[-0.0568,-0.0506,0.1052],tail:[-0.0556,-0.0689,0.1249],roll:-0.199,connect:true,parent:"cheek.B.R.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.T.L.001",head:[0.0556,-0.0689,0.1249],tail:[0.0394,-0.0828,0.131],roll:0.2372,connect:true,parent:"brow.T.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.T.R.001",head:[-0.0556,-0.0689,0.1249],tail:[-0.0394,-0.0828,0.131],roll:-0.2372,connect:true,parent:"brow.T.R",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.T.L.002",head:[0.0394,-0.0828,0.131],tail:[0.0144,-0.0912,0.1236],roll:0.0724,connect:true,parent:"brow.T.L.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.T.R.002",head:[-0.0394,-0.0828,0.131],tail:[-0.0144,-0.0912,0.1236],roll:-0.0724,connect:true,parent:"brow.T.R.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.T.L.003",head:[0.0144,-0.0912,0.1236],tail:[0.0003,-0.0905,0.1125],roll:-0.0423,connect:true,parent:"brow.T.L.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"brow.T.R.003",head:[-0.0144,-0.0912,0.1236],tail:[-0.0003,-0.0905,0.1125],roll:0.0423,connect:true,parent:"brow.T.R.002",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
];
const SAMPLE_ASSIGNMENTS_TABLE:&[(&str,&str,&str)]=&[];

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Param{pub name:&'static str,pub kind:&'static str,pub ui_name:&'static str,pub default:&'static str,pub description:&'static str,pub items:&'static str,pub min:&'static str,pub max:&'static str}
pub fn parameter(name:&str)->Option<&'static Param>{PARAMETERS.iter().find(|p|p.name==name)}
/// (property, label override, index) rows in parameters_ui order.
pub const UI_ROWS:&[(&str,&str,&str)]=UI_ROWS_TABLE;
/// Delegated parameter/UI registration: (enclosing fn, callee).
pub const DELEGATED:&[(&str,&str)]=DELEGATED_TABLE;
/// (class, method, stage decorator or "") in source order.
pub const PLAN:&[(&str,&str,&str)]=PLAN_TABLE;
pub fn methods_in_stage(stage:&str)->Vec<&'static str>{PLAN.iter().filter(|p|p.2==stage).map(|p|p.1).collect()}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct SampleBone{pub name:&'static str,pub head:[f64;3],pub tail:[f64;3],pub roll:f64,pub connect:bool,pub parent:&'static str,pub rigify_type:&'static str,pub rotation_mode:&'static str,pub lock_location:[bool;3],pub lock_rotation:[bool;3],pub lock_scale:[bool;3],pub lock_rotation_w:bool}
impl SampleBone{pub fn length(&self)->f64{let d=[self.tail[0]-self.head[0],self.tail[1]-self.head[1],self.tail[2]-self.head[2]];(d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt()}}
pub fn sample_bone(name:&str)->Option<&'static SampleBone>{SAMPLE_BONES.iter().find(|b|b.name==name)}
pub fn sample_roots()->Vec<&'static SampleBone>{SAMPLE_BONES.iter().filter(|b|b.parent.is_empty()).collect()}
pub fn sample_children(name:&str)->Vec<&'static SampleBone>{SAMPLE_BONES.iter().filter(|b|b.parent==name).collect()}
pub fn typed_sample_bones()->Vec<&'static SampleBone>{SAMPLE_BONES.iter().filter(|b|!b.rigify_type.is_empty()).collect()}
pub fn chain_to_root(name:&str)->Vec<&'static str>{let mut out=vec![];let mut cur=sample_bone(name);while let Some(b)=cur{out.push(b.name);if b.parent.is_empty(){break;}cur=sample_bone(b.parent);}out}
/// Structural checks mirroring create_sample invariants.
pub fn validate_sample()->Result<(),String>{
    for (i,b) in SAMPLE_BONES.iter().enumerate(){
        if SAMPLE_BONES[..i].iter().any(|o|o.name==b.name){return Err(format!("duplicate sample bone {}",b.name));}
        if b.length()<=0.0{return Err(format!("zero-length sample bone {}",b.name));}
        if !b.parent.is_empty()&&sample_bone(b.parent).is_none(){return Err(format!("{} parent {} missing",b.name,b.parent));}
        if b.connect&&b.parent.is_empty(){return Err(format!("{} connected without parent",b.name));}
    }
    Ok(())
}
/// Extra pose/edit-bone assignments in create_sample: (bone, attribute, value repr).
pub const SAMPLE_ASSIGNMENTS:&[(&str,&str,&str)]=SAMPLE_ASSIGNMENTS_TABLE;


/// Required direct children of the face bone, in __init__ order; their
/// connected descendants complete org_bones.
pub const FACE_CHILDREN:&[&str]=&["nose","lip.T.L","lip.B.L","jaw","ear.L","ear.R","lip.T.R","lip.B.R","brow.B.L","lid.T.L","brow.B.R","lid.T.R","forehead.L","forehead.R","forehead.L.001","forehead.R.001","forehead.L.002","forehead.R.002","eye.L","eye.R","cheek.T.L","cheek.T.R","teeth.T","teeth.B","tongue","temple.L","temple.R"];
/// symmetrical_split(): names ending L/R with optional dot+digits.
pub fn side_of(name:&str)->Option<char>{
    let trimmed=name.trim_end_matches(|c:char|c.is_ascii_digit());
    let trimmed=trimmed.strip_suffix('.').unwrap_or(trimmed);
    match trimmed.chars().last(){Some('L')=>Some('L'),Some('R')=>Some('R'),_=>None}
}
pub fn symmetrical_split(names:&[&str])->(Vec<String>,Vec<String>){
    let mut left:Vec<String>=names.iter().filter(|n|side_of(n)==Some('L')).map(|s|s.to_string()).collect();
    let mut right:Vec<String>=names.iter().filter(|n|side_of(n)==Some('R')).map(|s|s.to_string()).collect();
    left.sort();right.sort();(left,right)
}
/// Deform bones skip face/teeth/eye org bones.
pub fn makes_deform(org:&str)->bool{!["face","teeth","eye"].iter().any(|k|org.contains(k))}
pub fn deform_name(org:&str)->String{format!("DEF-{}",org.strip_prefix("ORG-").unwrap_or(org))}
/// Eye control placement: offset by 3x interpupillary vector crossed
/// with +Z; tail length = interpupillary distance * 0.3144.
pub const EYE_CTRL_TAIL_FACTOR:f64=0.3144;
pub fn eye_ctrl_offset(eye_l:[f64;3],eye_r:[f64;3])->[f64;3]{
    let d=[(eye_l[0]-eye_r[0])*3.0,(eye_l[1]-eye_r[1])*3.0,(eye_l[2]-eye_r[2])*3.0];
    [d[1],-d[0],0.0] // d x (0,0,1)
}
/// make_constraints() kinds and their distinguishing settings.
pub fn constraint_settings(kind:&str)->Option<&'static str>{
    match kind{
        "stretch"=>"STRETCH_TO keep_axis=SWING_Y",
        "damped_track"=>"DAMPED_TRACK",
        "copy_location"=>"COPY_LOCATION",
        "copy_transforms"=>"COPY_TRANSFORMS",
        "copy_location_local"=>"COPY_LOCATION LOCAL/LOCAL",
        "copy_rotation_offset"=>"COPY_ROTATION mix=OFFSET LOCAL/LOCAL",
        "copy_scale_local"=>"COPY_SCALE LOCAL/LOCAL",
        _=>None,
    }
}
/// Tongue MCH influence divider: factor counts down from len+1.
pub fn tongue_influences(mch_count:usize)->Vec<f64>{
    let divider=(mch_count+1)as f64;
    (0..mch_count).map(|i|(mch_count-i)as f64/divider).collect()
}
/// UI script sliders: jaw and eyes custom properties, shown when any
/// control is selected. Parameter UI warns deprecated + upgrade op.
pub const UPGRADE_OPERATOR:&str="pose.rigify_upgrade_face";
pub const DEPRECATED_LABEL:&str="This monolithic face rig is deprecated.";
pub fn slider_properties()->[&'static str;2]{["jaw","eyes"]}

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
