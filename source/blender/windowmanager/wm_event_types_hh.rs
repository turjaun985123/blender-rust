//! Rust equivalent of the event-type constants and classification
//! helpers. Values are saved in keymap files and must not change.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/wm_event_types.hh";
pub const ORIGINAL_LINES: u32 = 554;
pub const STATUS: &str = "written";

pub const EVT_DATA_TIMER: i32 = 2;
pub const EVT_DATA_DRAGDROP: i32 = 3;
pub const EVT_DATA_NDOF_MOTION: i32 = 4;
pub const EVT_DATA_XR: i32 = 5;

pub const EVT_TABLET_NONE: i32 = 0;
pub const EVT_TABLET_STYLUS: i32 = 1;
pub const EVT_TABLET_ERASER: i32 = 2;

pub const EVENT_NONE: i32 = 0x0000;
pub const LEFTMOUSE: i32 = 0x0001;
pub const MIDDLEMOUSE: i32 = 0x0002;
pub const RIGHTMOUSE: i32 = 0x0003;
pub const MOUSEMOVE: i32 = 0x0004;
pub const BUTTON4MOUSE: i32 = 0x0007;
pub const BUTTON5MOUSE: i32 = 0x0008;
pub const BUTTON6MOUSE: i32 = 0x0012;
pub const BUTTON7MOUSE: i32 = 0x0013;
pub const MOUSEPAN: i32 = 0x000e;
pub const MOUSEZOOM: i32 = 0x000f;
pub const MOUSEROTATE: i32 = 0x0010;
pub const MOUSESMARTZOOM: i32 = 0x0017;
pub const WHEELUPMOUSE: i32 = 0x000a;
pub const WHEELDOWNMOUSE: i32 = 0x000b;
pub const WHEELINMOUSE: i32 = 0x000c;
pub const WHEELOUTMOUSE: i32 = 0x000d;
pub const INBETWEEN_MOUSEMOVE: i32 = 0x0011;
pub const WHEELLEFTMOUSE: i32 = 0x0014;
pub const WHEELRIGHTMOUSE: i32 = 0x0015;
pub const WM_IME_COMPOSITE_START: i32 = 0x0016;
pub const WM_IME_COMPOSITE_EVENT: i32 = 0x0018;
pub const WM_IME_COMPOSITE_END: i32 = 0x0019;
pub const TABLET_STYLUS: i32 = 0x001a;
pub const TABLET_ERASER: i32 = 0x001b;
pub const EVT_ZEROKEY: i32 = 0x0030;
pub const EVT_ONEKEY: i32 = 0x0031;
pub const EVT_TWOKEY: i32 = 0x0032;
pub const EVT_THREEKEY: i32 = 0x0033;
pub const EVT_FOURKEY: i32 = 0x0034;
pub const EVT_FIVEKEY: i32 = 0x0035;
pub const EVT_SIXKEY: i32 = 0x0036;
pub const EVT_SEVENKEY: i32 = 0x0037;
pub const EVT_EIGHTKEY: i32 = 0x0038;
pub const EVT_NINEKEY: i32 = 0x0039;
pub const EVT_AKEY: i32 = 0x0061;
pub const EVT_BKEY: i32 = 0x0062;
pub const EVT_CKEY: i32 = 0x0063;
pub const EVT_DKEY: i32 = 0x0064;
pub const EVT_EKEY: i32 = 0x0065;
pub const EVT_FKEY: i32 = 0x0066;
pub const EVT_GKEY: i32 = 0x0067;
pub const EVT_HKEY: i32 = 0x0068;
pub const EVT_IKEY: i32 = 0x0069;
pub const EVT_JKEY: i32 = 0x006a;
pub const EVT_KKEY: i32 = 0x006b;
pub const EVT_LKEY: i32 = 0x006c;
pub const EVT_MKEY: i32 = 0x006d;
pub const EVT_NKEY: i32 = 0x006e;
pub const EVT_OKEY: i32 = 0x006f;
pub const EVT_PKEY: i32 = 0x0070;
pub const EVT_QKEY: i32 = 0x0071;
pub const EVT_RKEY: i32 = 0x0072;
pub const EVT_SKEY: i32 = 0x0073;
pub const EVT_TKEY: i32 = 0x0074;
pub const EVT_UKEY: i32 = 0x0075;
pub const EVT_VKEY: i32 = 0x0076;
pub const EVT_WKEY: i32 = 0x0077;
pub const EVT_XKEY: i32 = 0x0078;
pub const EVT_YKEY: i32 = 0x0079;
pub const EVT_ZKEY: i32 = 0x007a;
pub const EVT_LEFTARROWKEY: i32 = 0x0089;
pub const EVT_DOWNARROWKEY: i32 = 0x008a;
pub const EVT_RIGHTARROWKEY: i32 = 0x008b;
pub const EVT_UPARROWKEY: i32 = 0x008c;
pub const EVT_PAD0: i32 = 0x0096;
pub const EVT_PAD1: i32 = 0x0097;
pub const EVT_PAD2: i32 = 0x0098;
pub const EVT_PAD3: i32 = 0x0099;
pub const EVT_PAD4: i32 = 0x009a;
pub const EVT_PAD5: i32 = 0x009b;
pub const EVT_PAD6: i32 = 0x009c;
pub const EVT_PAD7: i32 = 0x009d;
pub const EVT_PAD8: i32 = 0x009e;
pub const EVT_PAD9: i32 = 0x009f;
pub const EVT_PADASTERKEY: i32 = 0x00a0;
pub const EVT_PADSLASHKEY: i32 = 0x00a1;
pub const EVT_PADMINUS: i32 = 0x00a2;
pub const EVT_PADENTER: i32 = 0x00a3;
pub const EVT_PADPLUSKEY: i32 = 0x00a4;
pub const EVT_PAUSEKEY: i32 = 0x00a5;
pub const EVT_INSERTKEY: i32 = 0x00a6;
pub const EVT_HOMEKEY: i32 = 0x00a7;
pub const EVT_PAGEUPKEY: i32 = 0x00a8;
pub const EVT_PAGEDOWNKEY: i32 = 0x00a9;
pub const EVT_ENDKEY: i32 = 0x00aa;
pub const EVT_UNKNOWNKEY: i32 = 0x00ab;
pub const EVT_OSKEY: i32 = 0x00ac;
pub const EVT_GRLESSKEY: i32 = 0x00ad;
pub const EVT_MEDIAPLAY: i32 = 0x00ae;
pub const EVT_MEDIASTOP: i32 = 0x00af;
pub const EVT_MEDIAFIRST: i32 = 0x00b0;
pub const EVT_MEDIALAST: i32 = 0x00b1;
pub const EVT_APPKEY: i32 = 0x00b2;
pub const EVT_HYPER: i32 = 0x00b3;
pub const EVT_PADPERIOD: i32 = 0x00c7;
pub const EVT_CAPSLOCKKEY: i32 = 0x00d3;
pub const EVT_LEFTCTRLKEY: i32 = 0x00d4;
pub const EVT_LEFTALTKEY: i32 = 0x00d5;
pub const EVT_RIGHTALTKEY: i32 = 0x00d6;
pub const EVT_RIGHTCTRLKEY: i32 = 0x00d7;
pub const EVT_RIGHTSHIFTKEY: i32 = 0x00d8;
pub const EVT_LEFTSHIFTKEY: i32 = 0x00d9;
pub const EVT_ESCKEY: i32 = 0x00da;
pub const EVT_TABKEY: i32 = 0x00db;
pub const EVT_RETKEY: i32 = 0x00dc;
pub const EVT_SPACEKEY: i32 = 0x00dd;
pub const EVT_LINEFEEDKEY: i32 = 0x00de;
pub const EVT_BACKSPACEKEY: i32 = 0x00df;
pub const EVT_DELKEY: i32 = 0x00e0;
pub const EVT_SEMICOLONKEY: i32 = 0x00e1;
pub const EVT_PERIODKEY: i32 = 0x00e2;
pub const EVT_COMMAKEY: i32 = 0x00e3;
pub const EVT_QUOTEKEY: i32 = 0x00e4;
pub const EVT_ACCENTGRAVEKEY: i32 = 0x00e5;
pub const EVT_MINUSKEY: i32 = 0x00e6;
pub const EVT_PLUSKEY: i32 = 0x00e7;
pub const EVT_SLASHKEY: i32 = 0x00e8;
pub const EVT_BACKSLASHKEY: i32 = 0x00e9;
pub const EVT_EQUALKEY: i32 = 0x00ea;
pub const EVT_LEFTBRACKETKEY: i32 = 0x00eb;
pub const EVT_RIGHTBRACKETKEY: i32 = 0x00ec;
pub const EVT_F1KEY: i32 = 0x012c;
pub const EVT_F2KEY: i32 = 0x012d;
pub const EVT_F3KEY: i32 = 0x012e;
pub const EVT_F4KEY: i32 = 0x012f;
pub const EVT_F5KEY: i32 = 0x0130;
pub const EVT_F6KEY: i32 = 0x0131;
pub const EVT_F7KEY: i32 = 0x0132;
pub const EVT_F8KEY: i32 = 0x0133;
pub const EVT_F9KEY: i32 = 0x0134;
pub const EVT_F10KEY: i32 = 0x0135;
pub const EVT_F11KEY: i32 = 0x0136;
pub const EVT_F12KEY: i32 = 0x0137;
pub const EVT_F13KEY: i32 = 0x0138;
pub const EVT_F14KEY: i32 = 0x0139;
pub const EVT_F15KEY: i32 = 0x013a;
pub const EVT_F16KEY: i32 = 0x013b;
pub const EVT_F17KEY: i32 = 0x013c;
pub const EVT_F18KEY: i32 = 0x013d;
pub const EVT_F19KEY: i32 = 0x013e;
pub const EVT_F20KEY: i32 = 0x013f;
pub const EVT_F21KEY: i32 = 0x0140;
pub const EVT_F22KEY: i32 = 0x0141;
pub const EVT_F23KEY: i32 = 0x0142;
pub const EVT_F24KEY: i32 = 0x0143;
pub const NDOF_MOTION: i32 = 0x0190;
pub const NDOF_BUTTON_MENU: i32 = 0x0191;
pub const NDOF_BUTTON_FIT: i32 = 0x0192;
pub const NDOF_BUTTON_TOP: i32 = 0x0193;
pub const NDOF_BUTTON_BOTTOM: i32 = 0x0194;
pub const NDOF_BUTTON_LEFT: i32 = 0x0195;
pub const NDOF_BUTTON_RIGHT: i32 = 0x0196;
pub const NDOF_BUTTON_FRONT: i32 = 0x0197;
pub const NDOF_BUTTON_BACK: i32 = 0x0198;
pub const NDOF_BUTTON_ISO1: i32 = 0x0199;
pub const NDOF_BUTTON_ISO2: i32 = 0x019a;
pub const NDOF_BUTTON_ROLL_CW: i32 = 0x019b;
pub const NDOF_BUTTON_ROLL_CCW: i32 = 0x019c;
pub const NDOF_BUTTON_SPIN_CW: i32 = 0x019d;
pub const NDOF_BUTTON_SPIN_CCW: i32 = 0x019e;
pub const NDOF_BUTTON_TILT_CW: i32 = 0x019f;
pub const NDOF_BUTTON_TILT_CCW: i32 = 0x01a0;
pub const NDOF_BUTTON_ROTATE: i32 = 0x01a1;
pub const NDOF_BUTTON_PANZOOM: i32 = 0x01a2;
pub const NDOF_BUTTON_DOMINANT: i32 = 0x01a3;
pub const NDOF_BUTTON_PLUS: i32 = 0x01a4;
pub const NDOF_BUTTON_MINUS: i32 = 0x01a5;
pub const NDOF_BUTTON_V1: i32 = 0x01a6;
pub const NDOF_BUTTON_V2: i32 = 0x01a7;
pub const NDOF_BUTTON_V3: i32 = 0x01a8;
pub const NDOF_BUTTON_1: i32 = 0x01aa;
pub const NDOF_BUTTON_2: i32 = 0x01ab;
pub const NDOF_BUTTON_3: i32 = 0x01ac;
pub const NDOF_BUTTON_4: i32 = 0x01ad;
pub const NDOF_BUTTON_5: i32 = 0x01ae;
pub const NDOF_BUTTON_6: i32 = 0x01af;
pub const NDOF_BUTTON_7: i32 = 0x01b0;
pub const NDOF_BUTTON_8: i32 = 0x01b1;
pub const NDOF_BUTTON_9: i32 = 0x01b2;
pub const NDOF_BUTTON_10: i32 = 0x01b3;
pub const NDOF_BUTTON_11: i32 = 0x01b4;
pub const NDOF_BUTTON_12: i32 = 0x01b5;
pub const NDOF_BUTTON_ESC: i32 = 0x01b6;
pub const NDOF_BUTTON_ENTER: i32 = 0x01b7;
pub const NDOF_BUTTON_DELETE: i32 = 0x01b8;
pub const NDOF_BUTTON_TAB: i32 = 0x01b9;
pub const NDOF_BUTTON_SPACE: i32 = 0x01ba;
pub const NDOF_BUTTON_ALT: i32 = 0x01bb;
pub const NDOF_BUTTON_SHIFT: i32 = 0x01bc;
pub const NDOF_BUTTON_CTRL: i32 = 0x01bd;
pub const NDOF_BUTTON_SAVE_V1: i32 = 0x01be;
pub const NDOF_BUTTON_SAVE_V2: i32 = 0x01bf;
pub const NDOF_BUTTON_SAVE_V3: i32 = 0x01c0;
pub const WINDEACTIVATE: i32 = 0x0104;
pub const TIMER: i32 = 0x0110;
pub const TIMER0: i32 = 0x0111;
pub const TIMER1: i32 = 0x0112;
pub const TIMER2: i32 = 0x0113;
pub const TIMERJOBS: i32 = 0x0114;
pub const TIMERAUTOSAVE: i32 = 0x0115;
pub const TIMERREPORT: i32 = 0x0116;
pub const TIMERREGION: i32 = 0x0117;
pub const TIMERNOTIFIER: i32 = 0x0118;
pub const EVT_ACTIONZONE_AREA: i32 = 0x5000;
pub const EVT_ACTIONZONE_REGION: i32 = 0x5001;
pub const EVT_ACTIONZONE_REGION_QUAD: i32 = 0x5002;
pub const EVT_ACTIONZONE_FULLSCREEN: i32 = 0x5011;
pub const EVT_FILESELECT: i32 = 0x5020;
pub const EVT_BUT_OPEN: i32 = 0x5021;
pub const EVT_MODAL_MAP: i32 = 0x5022;
pub const EVT_DROP: i32 = 0x5023;
pub const EVT_BUT_CANCEL: i32 = 0x5024;
pub const EVT_XR_ACTION: i32 = 0x5030;

pub const EVT_MOUSE_MIN: i32 = 0x0001;
pub const EVT_MOUSE_MAX: i32 = 0x0015;
pub const EVT_KEYBOARD_MIN: i32 = 0x0020;
pub const EVT_KEYBOARD_MAX: i32 = 0x00ff;
pub const NDOF_MIN: i32 = NDOF_MOTION;
pub const NDOF_BUTTON_MIN: i32 = NDOF_BUTTON_MENU;
pub const NDOF_MAX: i32 = NDOF_BUTTON_SAVE_V3;
pub const NDOF_BUTTON_MAX: i32 = NDOF_BUTTON_SAVE_V3;
pub const TIMER_MAX: i32 = 0x011f;

/// KM_TEXTINPUT lives in the keymap headers; text-input events use it.
pub const KM_TEXTINPUT: i32 = -2;

pub const EVENT_TYPE_TABLE: &[(&str, i32)] = &[
    ("EVENT_NONE", EVENT_NONE),
    ("LEFTMOUSE", LEFTMOUSE),
    ("MIDDLEMOUSE", MIDDLEMOUSE),
    ("RIGHTMOUSE", RIGHTMOUSE),
    ("MOUSEMOVE", MOUSEMOVE),
    ("BUTTON4MOUSE", BUTTON4MOUSE),
    ("BUTTON5MOUSE", BUTTON5MOUSE),
    ("BUTTON6MOUSE", BUTTON6MOUSE),
    ("BUTTON7MOUSE", BUTTON7MOUSE),
    ("MOUSEPAN", MOUSEPAN),
    ("MOUSEZOOM", MOUSEZOOM),
    ("MOUSEROTATE", MOUSEROTATE),
    ("MOUSESMARTZOOM", MOUSESMARTZOOM),
    ("WHEELUPMOUSE", WHEELUPMOUSE),
    ("WHEELDOWNMOUSE", WHEELDOWNMOUSE),
    ("WHEELINMOUSE", WHEELINMOUSE),
    ("WHEELOUTMOUSE", WHEELOUTMOUSE),
    ("INBETWEEN_MOUSEMOVE", INBETWEEN_MOUSEMOVE),
    ("WHEELLEFTMOUSE", WHEELLEFTMOUSE),
    ("WHEELRIGHTMOUSE", WHEELRIGHTMOUSE),
    ("WM_IME_COMPOSITE_START", WM_IME_COMPOSITE_START),
    ("WM_IME_COMPOSITE_EVENT", WM_IME_COMPOSITE_EVENT),
    ("WM_IME_COMPOSITE_END", WM_IME_COMPOSITE_END),
    ("TABLET_STYLUS", TABLET_STYLUS),
    ("TABLET_ERASER", TABLET_ERASER),
    ("EVT_ZEROKEY", EVT_ZEROKEY),
    ("EVT_ONEKEY", EVT_ONEKEY),
    ("EVT_TWOKEY", EVT_TWOKEY),
    ("EVT_THREEKEY", EVT_THREEKEY),
    ("EVT_FOURKEY", EVT_FOURKEY),
    ("EVT_FIVEKEY", EVT_FIVEKEY),
    ("EVT_SIXKEY", EVT_SIXKEY),
    ("EVT_SEVENKEY", EVT_SEVENKEY),
    ("EVT_EIGHTKEY", EVT_EIGHTKEY),
    ("EVT_NINEKEY", EVT_NINEKEY),
    ("EVT_AKEY", EVT_AKEY),
    ("EVT_BKEY", EVT_BKEY),
    ("EVT_CKEY", EVT_CKEY),
    ("EVT_DKEY", EVT_DKEY),
    ("EVT_EKEY", EVT_EKEY),
    ("EVT_FKEY", EVT_FKEY),
    ("EVT_GKEY", EVT_GKEY),
    ("EVT_HKEY", EVT_HKEY),
    ("EVT_IKEY", EVT_IKEY),
    ("EVT_JKEY", EVT_JKEY),
    ("EVT_KKEY", EVT_KKEY),
    ("EVT_LKEY", EVT_LKEY),
    ("EVT_MKEY", EVT_MKEY),
    ("EVT_NKEY", EVT_NKEY),
    ("EVT_OKEY", EVT_OKEY),
    ("EVT_PKEY", EVT_PKEY),
    ("EVT_QKEY", EVT_QKEY),
    ("EVT_RKEY", EVT_RKEY),
    ("EVT_SKEY", EVT_SKEY),
    ("EVT_TKEY", EVT_TKEY),
    ("EVT_UKEY", EVT_UKEY),
    ("EVT_VKEY", EVT_VKEY),
    ("EVT_WKEY", EVT_WKEY),
    ("EVT_XKEY", EVT_XKEY),
    ("EVT_YKEY", EVT_YKEY),
    ("EVT_ZKEY", EVT_ZKEY),
    ("EVT_LEFTARROWKEY", EVT_LEFTARROWKEY),
    ("EVT_DOWNARROWKEY", EVT_DOWNARROWKEY),
    ("EVT_RIGHTARROWKEY", EVT_RIGHTARROWKEY),
    ("EVT_UPARROWKEY", EVT_UPARROWKEY),
    ("EVT_PAD0", EVT_PAD0),
    ("EVT_PAD1", EVT_PAD1),
    ("EVT_PAD2", EVT_PAD2),
    ("EVT_PAD3", EVT_PAD3),
    ("EVT_PAD4", EVT_PAD4),
    ("EVT_PAD5", EVT_PAD5),
    ("EVT_PAD6", EVT_PAD6),
    ("EVT_PAD7", EVT_PAD7),
    ("EVT_PAD8", EVT_PAD8),
    ("EVT_PAD9", EVT_PAD9),
    ("EVT_PADASTERKEY", EVT_PADASTERKEY),
    ("EVT_PADSLASHKEY", EVT_PADSLASHKEY),
    ("EVT_PADMINUS", EVT_PADMINUS),
    ("EVT_PADENTER", EVT_PADENTER),
    ("EVT_PADPLUSKEY", EVT_PADPLUSKEY),
    ("EVT_PAUSEKEY", EVT_PAUSEKEY),
    ("EVT_INSERTKEY", EVT_INSERTKEY),
    ("EVT_HOMEKEY", EVT_HOMEKEY),
    ("EVT_PAGEUPKEY", EVT_PAGEUPKEY),
    ("EVT_PAGEDOWNKEY", EVT_PAGEDOWNKEY),
    ("EVT_ENDKEY", EVT_ENDKEY),
    ("EVT_UNKNOWNKEY", EVT_UNKNOWNKEY),
    ("EVT_OSKEY", EVT_OSKEY),
    ("EVT_GRLESSKEY", EVT_GRLESSKEY),
    ("EVT_MEDIAPLAY", EVT_MEDIAPLAY),
    ("EVT_MEDIASTOP", EVT_MEDIASTOP),
    ("EVT_MEDIAFIRST", EVT_MEDIAFIRST),
    ("EVT_MEDIALAST", EVT_MEDIALAST),
    ("EVT_APPKEY", EVT_APPKEY),
    ("EVT_HYPER", EVT_HYPER),
    ("EVT_PADPERIOD", EVT_PADPERIOD),
    ("EVT_CAPSLOCKKEY", EVT_CAPSLOCKKEY),
    ("EVT_LEFTCTRLKEY", EVT_LEFTCTRLKEY),
    ("EVT_LEFTALTKEY", EVT_LEFTALTKEY),
    ("EVT_RIGHTALTKEY", EVT_RIGHTALTKEY),
    ("EVT_RIGHTCTRLKEY", EVT_RIGHTCTRLKEY),
    ("EVT_RIGHTSHIFTKEY", EVT_RIGHTSHIFTKEY),
    ("EVT_LEFTSHIFTKEY", EVT_LEFTSHIFTKEY),
    ("EVT_ESCKEY", EVT_ESCKEY),
    ("EVT_TABKEY", EVT_TABKEY),
    ("EVT_RETKEY", EVT_RETKEY),
    ("EVT_SPACEKEY", EVT_SPACEKEY),
    ("EVT_LINEFEEDKEY", EVT_LINEFEEDKEY),
    ("EVT_BACKSPACEKEY", EVT_BACKSPACEKEY),
    ("EVT_DELKEY", EVT_DELKEY),
    ("EVT_SEMICOLONKEY", EVT_SEMICOLONKEY),
    ("EVT_PERIODKEY", EVT_PERIODKEY),
    ("EVT_COMMAKEY", EVT_COMMAKEY),
    ("EVT_QUOTEKEY", EVT_QUOTEKEY),
    ("EVT_ACCENTGRAVEKEY", EVT_ACCENTGRAVEKEY),
    ("EVT_MINUSKEY", EVT_MINUSKEY),
    ("EVT_PLUSKEY", EVT_PLUSKEY),
    ("EVT_SLASHKEY", EVT_SLASHKEY),
    ("EVT_BACKSLASHKEY", EVT_BACKSLASHKEY),
    ("EVT_EQUALKEY", EVT_EQUALKEY),
    ("EVT_LEFTBRACKETKEY", EVT_LEFTBRACKETKEY),
    ("EVT_RIGHTBRACKETKEY", EVT_RIGHTBRACKETKEY),
    ("EVT_F1KEY", EVT_F1KEY),
    ("EVT_F2KEY", EVT_F2KEY),
    ("EVT_F3KEY", EVT_F3KEY),
    ("EVT_F4KEY", EVT_F4KEY),
    ("EVT_F5KEY", EVT_F5KEY),
    ("EVT_F6KEY", EVT_F6KEY),
    ("EVT_F7KEY", EVT_F7KEY),
    ("EVT_F8KEY", EVT_F8KEY),
    ("EVT_F9KEY", EVT_F9KEY),
    ("EVT_F10KEY", EVT_F10KEY),
    ("EVT_F11KEY", EVT_F11KEY),
    ("EVT_F12KEY", EVT_F12KEY),
    ("EVT_F13KEY", EVT_F13KEY),
    ("EVT_F14KEY", EVT_F14KEY),
    ("EVT_F15KEY", EVT_F15KEY),
    ("EVT_F16KEY", EVT_F16KEY),
    ("EVT_F17KEY", EVT_F17KEY),
    ("EVT_F18KEY", EVT_F18KEY),
    ("EVT_F19KEY", EVT_F19KEY),
    ("EVT_F20KEY", EVT_F20KEY),
    ("EVT_F21KEY", EVT_F21KEY),
    ("EVT_F22KEY", EVT_F22KEY),
    ("EVT_F23KEY", EVT_F23KEY),
    ("EVT_F24KEY", EVT_F24KEY),
    ("NDOF_MOTION", NDOF_MOTION),
    ("NDOF_BUTTON_MENU", NDOF_BUTTON_MENU),
    ("NDOF_BUTTON_FIT", NDOF_BUTTON_FIT),
    ("NDOF_BUTTON_TOP", NDOF_BUTTON_TOP),
    ("NDOF_BUTTON_BOTTOM", NDOF_BUTTON_BOTTOM),
    ("NDOF_BUTTON_LEFT", NDOF_BUTTON_LEFT),
    ("NDOF_BUTTON_RIGHT", NDOF_BUTTON_RIGHT),
    ("NDOF_BUTTON_FRONT", NDOF_BUTTON_FRONT),
    ("NDOF_BUTTON_BACK", NDOF_BUTTON_BACK),
    ("NDOF_BUTTON_ISO1", NDOF_BUTTON_ISO1),
    ("NDOF_BUTTON_ISO2", NDOF_BUTTON_ISO2),
    ("NDOF_BUTTON_ROLL_CW", NDOF_BUTTON_ROLL_CW),
    ("NDOF_BUTTON_ROLL_CCW", NDOF_BUTTON_ROLL_CCW),
    ("NDOF_BUTTON_SPIN_CW", NDOF_BUTTON_SPIN_CW),
    ("NDOF_BUTTON_SPIN_CCW", NDOF_BUTTON_SPIN_CCW),
    ("NDOF_BUTTON_TILT_CW", NDOF_BUTTON_TILT_CW),
    ("NDOF_BUTTON_TILT_CCW", NDOF_BUTTON_TILT_CCW),
    ("NDOF_BUTTON_ROTATE", NDOF_BUTTON_ROTATE),
    ("NDOF_BUTTON_PANZOOM", NDOF_BUTTON_PANZOOM),
    ("NDOF_BUTTON_DOMINANT", NDOF_BUTTON_DOMINANT),
    ("NDOF_BUTTON_PLUS", NDOF_BUTTON_PLUS),
    ("NDOF_BUTTON_MINUS", NDOF_BUTTON_MINUS),
    ("NDOF_BUTTON_V1", NDOF_BUTTON_V1),
    ("NDOF_BUTTON_V2", NDOF_BUTTON_V2),
    ("NDOF_BUTTON_V3", NDOF_BUTTON_V3),
    ("NDOF_BUTTON_1", NDOF_BUTTON_1),
    ("NDOF_BUTTON_2", NDOF_BUTTON_2),
    ("NDOF_BUTTON_3", NDOF_BUTTON_3),
    ("NDOF_BUTTON_4", NDOF_BUTTON_4),
    ("NDOF_BUTTON_5", NDOF_BUTTON_5),
    ("NDOF_BUTTON_6", NDOF_BUTTON_6),
    ("NDOF_BUTTON_7", NDOF_BUTTON_7),
    ("NDOF_BUTTON_8", NDOF_BUTTON_8),
    ("NDOF_BUTTON_9", NDOF_BUTTON_9),
    ("NDOF_BUTTON_10", NDOF_BUTTON_10),
    ("NDOF_BUTTON_11", NDOF_BUTTON_11),
    ("NDOF_BUTTON_12", NDOF_BUTTON_12),
    ("NDOF_BUTTON_ESC", NDOF_BUTTON_ESC),
    ("NDOF_BUTTON_ENTER", NDOF_BUTTON_ENTER),
    ("NDOF_BUTTON_DELETE", NDOF_BUTTON_DELETE),
    ("NDOF_BUTTON_TAB", NDOF_BUTTON_TAB),
    ("NDOF_BUTTON_SPACE", NDOF_BUTTON_SPACE),
    ("NDOF_BUTTON_ALT", NDOF_BUTTON_ALT),
    ("NDOF_BUTTON_SHIFT", NDOF_BUTTON_SHIFT),
    ("NDOF_BUTTON_CTRL", NDOF_BUTTON_CTRL),
    ("NDOF_BUTTON_SAVE_V1", NDOF_BUTTON_SAVE_V1),
    ("NDOF_BUTTON_SAVE_V2", NDOF_BUTTON_SAVE_V2),
    ("NDOF_BUTTON_SAVE_V3", NDOF_BUTTON_SAVE_V3),
    ("WINDEACTIVATE", WINDEACTIVATE),
    ("TIMER", TIMER),
    ("TIMER0", TIMER0),
    ("TIMER1", TIMER1),
    ("TIMER2", TIMER2),
    ("TIMERJOBS", TIMERJOBS),
    ("TIMERAUTOSAVE", TIMERAUTOSAVE),
    ("TIMERREPORT", TIMERREPORT),
    ("TIMERREGION", TIMERREGION),
    ("TIMERNOTIFIER", TIMERNOTIFIER),
    ("EVT_ACTIONZONE_AREA", EVT_ACTIONZONE_AREA),
    ("EVT_ACTIONZONE_REGION", EVT_ACTIONZONE_REGION),
    ("EVT_ACTIONZONE_REGION_QUAD", EVT_ACTIONZONE_REGION_QUAD),
    ("EVT_ACTIONZONE_FULLSCREEN", EVT_ACTIONZONE_FULLSCREEN),
    ("EVT_FILESELECT", EVT_FILESELECT),
    ("EVT_BUT_OPEN", EVT_BUT_OPEN),
    ("EVT_MODAL_MAP", EVT_MODAL_MAP),
    ("EVT_DROP", EVT_DROP),
    ("EVT_BUT_CANCEL", EVT_BUT_CANCEL),
    ("EVT_XR_ACTION", EVT_XR_ACTION),
];

pub fn event_type_name(event_type: i32) -> Option<&'static str> {
    EVENT_TYPE_TABLE.iter().find(|(_, v)| *v == event_type).map(|(n, _)| *n)
}
pub fn event_type_from_name(name: &str) -> Option<i32> {
    EVENT_TYPE_TABLE.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

pub fn is_timer(t: i32) -> bool { (TIMER..=TIMER_MAX).contains(&t) }
pub fn is_keyboard(t: i32) -> bool {
    (EVT_KEYBOARD_MIN..=EVT_KEYBOARD_MAX).contains(&t)
        || (EVT_F1KEY..=EVT_F24KEY).contains(&t)
}
pub fn is_mouse_button(t: i32) -> bool {
    matches!(t, LEFTMOUSE | MIDDLEMOUSE | RIGHTMOUSE | BUTTON4MOUSE
        | BUTTON5MOUSE | BUTTON6MOUSE | BUTTON7MOUSE)
}
pub fn is_ndof_button(t: i32) -> bool {
    (NDOF_BUTTON_MIN..=NDOF_BUTTON_MAX).contains(&t)
}
pub fn is_keyboard_or_button(t: i32) -> bool {
    is_mouse_button(t) || is_keyboard(t) || is_ndof_button(t)
}
pub fn is_key_modifier(t: i32) -> bool {
    (EVT_LEFTCTRLKEY..=EVT_LEFTSHIFTKEY).contains(&t)
        || matches!(t, EVT_OSKEY | EVT_HYPER)
}
pub fn is_mouse(t: i32) -> bool { (EVT_MOUSE_MIN..=EVT_MOUSE_MAX).contains(&t) }
pub fn is_mouse_motion(t: i32) -> bool {
    matches!(t, MOUSEMOVE | INBETWEEN_MOUSEMOVE)
}
pub fn is_mouse_wheel(t: i32) -> bool {
    (WHEELUPMOUSE..=WHEELOUTMOUSE).contains(&t)
        || matches!(t, WHEELLEFTMOUSE | WHEELRIGHTMOUSE)
}
/// Note the upstream range also spans wheel/IME-adjacent values
/// between MOUSEPAN and MOUSESMARTZOOM; preserved as written.
pub fn is_mouse_gesture(t: i32) -> bool {
    (MOUSEPAN..=MOUSESMARTZOOM).contains(&t)
}
pub fn is_ndof(t: i32) -> bool { (NDOF_MIN..=NDOF_MAX).contains(&t) }
pub fn is_event_ime_any(t: i32) -> bool {
    (WM_IME_COMPOSITE_START..=WM_IME_COMPOSITE_END).contains(&t)
}
pub fn is_textinput_or_ime(t: i32) -> bool {
    t == KM_TEXTINPUT || is_event_ime_any(t)
}
pub fn is_event_actionzone(t: i32) -> bool {
    matches!(t, EVT_ACTIONZONE_AREA | EVT_ACTIONZONE_REGION
        | EVT_ACTIONZONE_REGION_QUAD | EVT_ACTIONZONE_FULLSCREEN)
}
pub fn is_hotkey(t: i32) -> bool {
    (is_keyboard(t) || is_mouse_button(t) || is_mouse_wheel(t)
        || is_ndof_button(t)) && !is_key_modifier(t)
}

pub const EVT_TYPE_MASK_KEYBOARD_MODIFIER: i32 = 1 << 0;
pub const EVT_TYPE_MASK_KEYBOARD: i32 = 1 << 1;
pub const EVT_TYPE_MASK_MOUSE_WHEEL: i32 = 1 << 2;
pub const EVT_TYPE_MASK_MOUSE_GESTURE: i32 = 1 << 3;
pub const EVT_TYPE_MASK_MOUSE_BUTTON: i32 = 1 << 4;
pub const EVT_TYPE_MASK_MOUSE: i32 = 1 << 5;
pub const EVT_TYPE_MASK_NDOF: i32 = 1 << 6;
pub const EVT_TYPE_MASK_ACTIONZONE: i32 = 1 << 7;
pub const EVT_TYPE_MASK_ALL: i32 = EVT_TYPE_MASK_KEYBOARD | EVT_TYPE_MASK_MOUSE
    | EVT_TYPE_MASK_NDOF | EVT_TYPE_MASK_ACTIONZONE;
pub const EVT_TYPE_MASK_HOTKEY_INCLUDE: i32 =
    EVT_TYPE_MASK_KEYBOARD | EVT_TYPE_MASK_MOUSE | EVT_TYPE_MASK_NDOF;
pub const EVT_TYPE_MASK_HOTKEY_EXCLUDE: i32 = EVT_TYPE_MASK_KEYBOARD_MODIFIER;

/// Mask test with upstream precedence: the broad keyboard/mouse bits
/// shadow their narrower modifier/wheel/gesture bits (else-if chain).
/// The mouse-button bit has no branch upstream and never matches here.
pub fn wm_event_type_mask_test(event_type: i32, mask: i32) -> bool {
    if mask & EVT_TYPE_MASK_KEYBOARD != 0 {
        if is_keyboard(event_type) { return true; }
    } else if mask & EVT_TYPE_MASK_KEYBOARD_MODIFIER != 0 {
        if is_key_modifier(event_type) { return true; }
    }
    if mask & EVT_TYPE_MASK_MOUSE != 0 {
        if is_mouse(event_type) { return true; }
    } else if mask & EVT_TYPE_MASK_MOUSE_WHEEL != 0 {
        if is_mouse_wheel(event_type) { return true; }
    } else if mask & EVT_TYPE_MASK_MOUSE_GESTURE != 0 {
        if is_mouse_gesture(event_type) { return true; }
    }
    if mask & EVT_TYPE_MASK_NDOF != 0 && is_ndof(event_type) {
        return true;
    }
    if mask & EVT_TYPE_MASK_ACTIONZONE != 0 && is_event_actionzone(event_type) {
        return true;
    }
    false
}

pub const EVT_FILESELECT_FULL_OPEN: i32 = 1;
pub const EVT_FILESELECT_EXEC: i32 = 2;
pub const EVT_FILESELECT_CANCEL: i32 = 3;
pub const EVT_FILESELECT_EXTERNAL_CANCEL: i32 = 4;

pub const GESTURE_MODAL_CANCEL: i32 = 1;
pub const GESTURE_MODAL_CONFIRM: i32 = 2;
pub const GESTURE_MODAL_SELECT: i32 = 3;
pub const GESTURE_MODAL_DESELECT: i32 = 4;
pub const GESTURE_MODAL_NOP: i32 = 5;
pub const GESTURE_MODAL_CIRCLE_ADD: i32 = 6;
pub const GESTURE_MODAL_CIRCLE_SUB: i32 = 7;
pub const GESTURE_MODAL_BEGIN: i32 = 8;
pub const GESTURE_MODAL_IN: i32 = 9;
pub const GESTURE_MODAL_OUT: i32 = 10;
pub const GESTURE_MODAL_CIRCLE_SIZE: i32 = 11;
pub const GESTURE_MODAL_MOVE: i32 = 12;
pub const GESTURE_MODAL_SNAP: i32 = 13;
pub const GESTURE_MODAL_FLIP: i32 = 14;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spot_values() {
        assert_eq!(EVENT_NONE, 0);
        assert_eq!(LEFTMOUSE, 1);
        assert_eq!(EVT_AKEY, 0x61);
        assert_eq!(EVT_F1KEY, 300);
        assert_eq!(NDOF_MOTION, 400);
        assert_eq!(TIMER, 0x110);
        assert_eq!(EVT_XR_ACTION, 0x5030);
        assert_eq!(event_type_name(EVT_ESCKEY), Some("EVT_ESCKEY"));
        assert_eq!(event_type_from_name("LEFTMOUSE"), Some(1));
    }
    #[test]
    fn classification() {
        assert!(is_timer(TIMERJOBS) && !is_timer(EVT_AKEY));
        assert!(is_keyboard(EVT_F24KEY) && is_keyboard(EVT_SPACEKEY));
        assert!(is_key_modifier(EVT_LEFTCTRLKEY) && !is_hotkey(EVT_LEFTCTRLKEY));
        assert!(is_hotkey(EVT_AKEY) && is_hotkey(LEFTMOUSE));
        assert!(is_mouse_wheel(WHEELLEFTMOUSE));
        assert!(is_event_actionzone(EVT_ACTIONZONE_FULLSCREEN));
        assert!(is_ndof_button(NDOF_BUTTON_SAVE_V3));
    }
    #[test]
    fn mask_precedence() {
        assert!(wm_event_type_mask_test(EVT_AKEY, EVT_TYPE_MASK_ALL));
        assert!(wm_event_type_mask_test(LEFTMOUSE, EVT_TYPE_MASK_MOUSE));
        // Broad mouse bit shadows the wheel bit, still matches as mouse.
        assert!(wm_event_type_mask_test(WHEELUPMOUSE,
            EVT_TYPE_MASK_MOUSE | EVT_TYPE_MASK_MOUSE_WHEEL));
        assert!(!wm_event_type_mask_test(EVT_AKEY, EVT_TYPE_MASK_MOUSE));
        assert!(wm_event_type_mask_test(EVT_LEFTSHIFTKEY,
            EVT_TYPE_MASK_KEYBOARD_MODIFIER));
    }
}
