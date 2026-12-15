//! POV-Ray INI syntax highlighting: option tables and per-line formatting with string continuation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/text_format_pov_ini.cc";
pub const ORIGINAL_LINES: u32 = 545;
pub const STATUS: &str = "written";

// Format type codes (one byte per flattened column).
pub const FMT_TYPE_WHITESPACE: u8 = b'_';
pub const FMT_TYPE_COMMENT: u8 = b'#';
pub const FMT_TYPE_SYMBOL: u8 = b'!';
pub const FMT_TYPE_NUMERAL: u8 = b'n';
pub const FMT_TYPE_STRING: u8 = b'l';
pub const FMT_TYPE_DIRECTIVE: u8 = b'd';
pub const FMT_TYPE_SPECIAL: u8 = b'v';
pub const FMT_TYPE_RESERVED: u8 = b'r';
pub const FMT_TYPE_KEYWORD: u8 = b'b';
pub const FMT_TYPE_DEFAULT: u8 = b'q';
// Continuation flags carried to the next line.
pub const FMT_CONT_NOP: u8 = 0;
pub const FMT_CONT_QUOTESINGLE: u8 = 1 << 0;
pub const FMT_CONT_QUOTEDOUBLE: u8 = 1 << 1;
pub const FMT_CONT_TRIPLE: u8 = 1 << 2;
pub const FMT_CONT_COMMENT_C: u8 = 1 << 3;
pub const FMT_CONT_ALL: u8 =
    FMT_CONT_QUOTESINGLE | FMT_CONT_QUOTEDOUBLE | FMT_CONT_TRIPLE | FMT_CONT_COMMENT_C;

pub fn text_check_identifier(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}
pub fn text_check_digit(c: char) -> bool { c.is_ascii_digit() }
pub fn text_check_whitespace(c: char) -> bool { matches!(c, ' ' | '\t' | '\r' | '\n') }
pub fn text_check_delim(c: char) -> bool {
    matches!(c, '(' | ')' | ':' | '"' | '\'' | ' ' | '~' | '!' | '%' | '^' | '&' | '*'
        | '-' | '+' | '=' | '[' | ']' | '{' | '}' | ';' | '/' | '<' | '>' | '|' | '.'
        | '#' | '\t' | ',' | '@')
}

/// Length of the sorted-table literal that prefixes `text`, if any.
/// Mirrors the upper-bound lookup: only the greatest literal not
/// exceeding `text` can be a prefix of it.
pub fn text_format_string_literal_find(table: &[&str], text: &str) -> usize {
    let idx = table.partition_point(|lit| *lit <= text);
    if idx == 0 { return 0; }
    let lit = table[idx - 1];
    if text.starts_with(lit) { lit.len() } else { 0 }
}

pub fn literals_are_sorted(table: &[&str]) -> bool {
    table.windows(2).all(|w| w[0] <= w[1])
}

/// A table hit counts only when the following character cannot extend
/// the identifier (so `definite` does not match `def`).
pub fn find_literal(table: &[&str], text: &str) -> Option<usize> {
    let n = text_format_string_literal_find(table, text);
    if n == 0 { return None; }
    match text[n..].chars().next() {
        Some(c) if text_check_identifier(c) => None,
        _ => Some(n),
    }
}

/// Expand tabs to the next tab stop; other characters occupy one column.
pub fn flatten_string(line: &str, tabnumber: usize) -> Vec<char> {
    let tab = if tabnumber == 0 { 4 } else { tabnumber };
    let mut out = Vec::new();
    for c in line.chars() {
        if c == '\t' {
            let n = tab - (out.len() % tab);
            out.extend(std::iter::repeat_n(' ', n));
        } else {
            out.push(c);
        }
    }
    out
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextLine {
    pub line: String,
    /// Format bytes plus the continuation flag that follows them.
    pub format: Option<(Vec<u8>, u8)>,
}
impl TextLine {
    pub fn new(line: &str) -> Self { Self { line: line.to_string(), format: None } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextFormatType {
    pub extensions: &'static [&'static str],
    pub comment_line: &'static str,
}
pub const KEYWORDS: &[&str] = &[
    "A", "C", "F", "I", "N", "P",
    "Q", "S", "T", "U", "append", "break",
    "case", "debug", "declare", "default", "deprecated", "else",
    "elseif", "end", "error", "fclose", "fopen", "for",
    "if", "ifdef", "ifndef", "include", "local", "macro",
    "range", "read", "render", "statistics", "switch", "undef",
    "version", "warning", "while", "write",
];
pub const RESERVED: &[&str] = &[
    "AlertOnCompletion", "AlertSound", "All_Console", "All_File", "Antialias", "Antialias_Confidence",
    "Antialias_Depth", "Antialias_Depth", "Antialias_Gamma", "Antialias_Threshold", "Append_File", "AutoClose",
    "AutoRender", "BackgroundColour", "BackgroundFile", "Band0Width", "Band1Width", "Band2Width",
    "Band3Width", "Band4Width", "BetaVersionNo64", "Bits_Per_Color", "Bounding", "Bounding_Method",
    "Bounding_Threshold", "CheckNewVersion", "CommandLine", "Completion", "Compression", "Continue_Trace",
    "Create_Continue_Trace_Log", "Create_Ini", "CurrentDirectory", "Cyclic_Animation", "Debug_Console", "Debug_File",
    "Display", "Display_Gamma", "Dither", "Dither_Method", "DropToEditor", "DutyCycle",
    "End_Column", "End_Row", "ErrorColour", "Fatal_Console", "Fatal_Error_Command", "Fatal_Error_Return",
    "Fatal_File", "Field_Render", "Flags", "Font", "FontSize", "FontWeight",
    "Frame_Step", "Glare_Desaturation", "Height", "HideNewUserHelp", "HideWhenMainMinimized", "Include_Header",
    "IniOutputFile", "Input_File_Name", "ItsAboutTime", "Jitter", "Jitter_Amount", "KeepAboveMain",
    "KeepMessages", "LastBitmapName", "LastBitmapPath", "LastINIPath", "LastPath", "LastQueuePath",
    "LastRenderName", "LastRenderPath", "Library_Path", "Light_Buffer", "MakeActive", "NoShellOuts",
    "NoShelloutWait", "NormalPositionBottom", "NormalPositionLeft", "NormalPositionRight", "NormalPositionTop", "NormalPositionX",
    "NormalPositionY", "Odd_Field", "OutputFile", "Output_Alpha", "Output_File_Name", "Output_File_Type",
    "Output_to_File", "ParseErrorSound", "ParseErrorSoundEnabled", "Pause_When_Done", "Post_Frame_Command", "Post_Frame_Return",
    "Post_Scene_Command", "Post_Scene_Return", "Pre_Frame_Command", "Pre_Frame_Return", "Pre_Scene_Command", "Pre_Scene_Return",
    "PreserveBitmap", "PreventSleep", "Preview_End_Size", "Preview_Start_Size", "Priority", "Quality",
    "ReadWriteSourceDir", "Remove_Bounds", "RenderCompleteSound", "RenderCompleteSoundEnabled", "RenderErrorSound", "RenderErrorSoundEnabled",
    "Render_Console", "Render_File", "Rendering", "RenderwinClose", "RunCount", "Sampling_Method",
    "SaveSettingsOnExit", "SceneFile", "SecondaryINIFile", "SecondaryINISection", "SendSystemInfo", "ShowCmd",
    "SourceFile", "Split_Unions", "Start_Column", "Start_Row", "Statistic_Console", "Statistic_File",
    "Stochastic_Seed", "Subset_End_Frame", "Subset_Start_Frame", "SystemNoActive", "Test_Abort", "Test_Abort_Count",
    "TextColour", "TileBackground", "Transparency", "Use8BitMode", "UseExtensions", "UseToolbar",
    "UseTooltips", "User_Abort_Command", "User_Abort_Return", "Verbose", "Version", "VideoSource",
    "Vista_Buffer", "Warning Level", "WarningColour", "Warning_Console", "Warning_File", "Warning_Level",
    "Width", "ascii", "clock", "clock_delta", "clock_on", "df3",
    "exr", "final_clock", "final_frame", "frame_number", "gif", "hdr",
    "iff", "image_height", "image_width", "initial_clock", "initial_frame", "input_file_name",
    "jpeg", "pgm", "png", "ppm", "sint16be", "sint16le",
    "sint32be", "sint32le", "sint8", "sys", "tga", "tiff",
    "uint16be", "uint16le", "uint8", "utf8",
];
pub const BOOL_LITERALS: &[&str] = &[
    "%h", "%k", "%n", "%o", "%s", "%w",
    "false", "no", "off", "on", "pi", "tau",
    "true", "yes",
];

pub fn txtfmt_ini_find_keyword(s: &str) -> Option<usize> { find_literal(KEYWORDS, s) }
pub fn txtfmt_ini_find_reserved(s: &str) -> Option<usize> { find_literal(RESERVED, s) }
pub fn txtfmt_ini_find_bool(s: &str) -> Option<usize> { find_literal(BOOL_LITERALS, s) }
pub fn txtfmt_pov_ini_format_identifier(s: &str) -> u8 {
    if txtfmt_ini_find_keyword(s).is_some() { FMT_TYPE_KEYWORD }
    else if txtfmt_ini_find_reserved(s).is_some() { FMT_TYPE_RESERVED }
    else { FMT_TYPE_DEFAULT }
}
fn identifier_at(s: &str) -> (u8, usize) {
    if let Some(n) = txtfmt_ini_find_keyword(s) { (FMT_TYPE_KEYWORD, n) }
    else if let Some(n) = txtfmt_ini_find_reserved(s) { (FMT_TYPE_RESERVED, n) }
    else { (FMT_TYPE_DEFAULT, 1) }
}

fn rest(chars: &[char], i: usize) -> String { chars[i..].iter().collect() }

pub fn txtfmt_pov_ini_format_line(line: &str, prev_cont: u8, tabnumber: usize) -> (Vec<u8>, u8) {
    let chars = flatten_string(line, tabnumber);
    let mut fmt = vec![0u8; chars.len()];
    let mut cont = prev_cont & FMT_CONT_ALL;
    let mut prev: u8 = b' ';
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied().unwrap_or('\0');
        if c == '\\' {
            fmt[i] = prev;
            if i + 1 < chars.len() { fmt[i + 1] = prev; i += 2; } else { i += 1; }
            continue;
        }
        if cont != 0 {
            if cont & FMT_CONT_COMMENT_C != 0 {
                if (c, next) == (']', ']') {
                    fmt[i] = FMT_TYPE_COMMENT;
                    fmt[i + 1] = FMT_TYPE_COMMENT;
                    i += 1;
                    cont = FMT_CONT_NOP;
                } else {
                    fmt[i] = FMT_TYPE_COMMENT;
                }
            } else {
                let find = if cont & FMT_CONT_QUOTEDOUBLE != 0 { '"' } else { '\'' };
                if c == find { cont = FMT_CONT_NOP; }
                fmt[i] = FMT_TYPE_STRING;
            }
        } else if false {
            cont = FMT_CONT_COMMENT_C;
            fmt[i] = FMT_TYPE_COMMENT;
            fmt[i + 1] = FMT_TYPE_COMMENT;
            i += 1;
        } else if c == ';' {
            for f in fmt.iter_mut().skip(i) { *f = FMT_TYPE_COMMENT; }
            break;
        } else if c == '"' || c == '\'' {
            cont = if c == '"' { FMT_CONT_QUOTEDOUBLE } else { FMT_CONT_QUOTESINGLE };
            fmt[i] = FMT_TYPE_STRING;
        } else if c == ' ' {
            fmt[i] = FMT_TYPE_WHITESPACE;
        } else if (prev != FMT_TYPE_DEFAULT && text_check_digit(c))
            || (c == '.' && text_check_digit(next))
        {
            fmt[i] = FMT_TYPE_NUMERAL;
        } else if prev != FMT_TYPE_DEFAULT {
            if let Some(n) = find_literal(BOOL_LITERALS, &rest(&chars, i)) {
                for f in fmt.iter_mut().skip(i).take(n) { *f = FMT_TYPE_NUMERAL; }
                i += n - 1;
            } else if c != '#' && text_check_delim(c) {
                fmt[i] = FMT_TYPE_SYMBOL;
            } else {
                let (kind, n) = identifier_at(&rest(&chars, i));
                for f in fmt.iter_mut().skip(i).take(n) { *f = kind; }
                i += n - 1;
            }
        } else if c != '#' && text_check_delim(c) {
            fmt[i] = FMT_TYPE_SYMBOL;
        } else {
            fmt[i] = FMT_TYPE_DEFAULT;
        }
        prev = fmt[i];
        i += 1;
    }
    (fmt, cont)
}

pub fn format_lines(lines: &mut [TextLine], index: usize, do_next: bool, tabnumber: usize) {
    if index >= lines.len() { return; }
    let prev_cont = if index == 0 { 0 } else {
        lines[index - 1].format.as_ref().map(|f| f.1).unwrap_or(0)
    };
    let cont_orig = lines[index].format.as_ref().map(|f| f.1).unwrap_or(0xFF);
    let (fmt, cont) = txtfmt_pov_ini_format_line(&lines[index].line.clone(), prev_cont, tabnumber);
    lines[index].format = Some((fmt, cont));
    if cont != cont_orig && do_next {
        format_lines(lines, index + 1, do_next, tabnumber);
    }
}

pub fn ed_text_format_register_pov_ini() -> TextFormatType {
    debug_assert!(literals_are_sorted(KEYWORDS));
    debug_assert!(literals_are_sorted(RESERVED));
    debug_assert!(literals_are_sorted(BOOL_LITERALS));
    TextFormatType { extensions: &["ini"], comment_line: "//" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers() {
        assert_eq!(txtfmt_pov_ini_format_identifier("Width=800"), FMT_TYPE_RESERVED);
        assert_eq!(txtfmt_pov_ini_format_identifier("declare"), FMT_TYPE_KEYWORD);
        assert_eq!(txtfmt_pov_ini_format_identifier("Widthx"), FMT_TYPE_DEFAULT);
        assert_eq!(txtfmt_ini_find_bool("%s."), Some(2));
        assert_eq!(txtfmt_ini_find_bool("true"), Some(4));
    }
    #[test]
    fn lines() {
        let (fmt, cont) = txtfmt_pov_ini_format_line("Width=800 ; note", 0, 4);
        assert_eq!(cont, 0);
        assert_eq!(&fmt[..5], b"rrrrr");
        assert_eq!(fmt[6], FMT_TYPE_NUMERAL);
        assert_eq!(fmt[10], FMT_TYPE_COMMENT);
        let (_, cont) = txtfmt_pov_ini_format_line("Input_File_Name=\"a", 0, 4);
        assert_eq!(cont, FMT_CONT_QUOTEDOUBLE);
        assert_eq!(ed_text_format_register_pov_ini().extensions, &["ini"]);
    }
}
