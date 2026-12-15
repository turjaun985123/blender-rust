//! CLI exposing I18nMessages operations: update/cleanup/strip/rtl PO files
//! and generate the language menu. I18nMessages/settings are stand-ins
//! (operation sequence and argument table ported in full).
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_i18n_utils/utils_cli.py";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written-partial: utils.I18nMessages + settings load (stand-in ops)";
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    UpdatePo { template: String, dst: String },
    CleanupPo { src: String, dst: Option<String> },
    StripPo { src: String, dst: Option<String> },
    RtlProcessPo { src: String, dst: Option<String> },
    LanguageMenu,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CliArgs { pub settings: Option<String>, pub command: Command }
pub const CLI_TABLE: &[(&str, &str)] = &[
    ("-s/--settings", "Override (some) default settings. Either a JSON file name, or a JSON string."),
    ("update_po --template template.pot --dst dst.po", "Update a PO file from a given POT template file"),
    ("cleanup_po --src src.po [--dst dst.po]", "Cleanup a PO file (check for and fix some common errors, remove commented messages)."),
    ("strip_po --src src.po [--dst dst.po]", "Reduce all non-essential data from given PO file (reduce its size)."),
    ("rtl_process_po --src src.po [--dst dst.po]", "Pre-process PO files for RTL languages."),
    ("language_menu", "Generate the text file used by Blender to create its language menu."),
];
pub fn parse_args(argv: &[String]) -> Result<CliArgs, String> {
    let mut settings: Option<String> = None;
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "-s" | "--settings" => {
                i += 1;
                settings = Some(argv.get(i).cloned().ok_or("missing settings value")?);
            }
            _ => break,
        }
        i += 1;
    }
    let sub = argv.get(i).ok_or("no subcommand")?.as_str();
    let rest = &argv[i + 1..];
    let opt = |name: &str| -> Option<String> {
        rest.windows(2).find(|w| w[0] == name).map(|w| w[1].clone())
    };
    let command = match sub {
        "update_po" => Command::UpdatePo {
            template: opt("--template").ok_or("--template required")?,
            dst: opt("--dst").ok_or("--dst required")?,
        },
        "cleanup_po" => Command::CleanupPo {
            src: opt("--src").ok_or("--src required")?, dst: opt("--dst") },
        "strip_po" => Command::StripPo {
            src: opt("--src").ok_or("--src required")?, dst: opt("--dst") },
        "rtl_process_po" => Command::RtlProcessPo {
            src: opt("--src").ok_or("--src required")?, dst: opt("--dst") },
        "language_menu" => Command::LanguageMenu,
        other => return Err(format!("unknown subcommand {other}")),
    };
    Ok(CliArgs { settings, command })
}
pub fn uid_from_po_path(path: &str) -> String {
    let base = path.rsplit('/').next().unwrap_or(path);
    base.rsplit_once('.').map(|(stem, _)| stem.to_string()).unwrap_or_else(|| base.to_string())
}
/// One recorded operation against the I18nMessages stand-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    LoadPot { src: String },
    LoadPo { uid: String, src: String },
    UpdateFromPot,
    CheckFix,
    CleanCommented,
    RtlProcess,
    Write { kind: &'static str, dest: String },
    GenMenuFile { stats: Vec<(String, String)> },
}
/// Plan the exact operation sequence each subcommand performs.
/// `dst_exists` mirrors os.path.isfile(args.dst) for update_po;
/// `po_stats` is (uid, translated, total) for language_menu.
pub fn plan(command: &Command, dst_exists: bool,
            po_stats: &[(String, usize, usize)]) -> Vec<Op> {
    match command {
        Command::UpdatePo { template, dst } => {
            let mut ops = vec![Op::LoadPot { src: template.clone() }];
            if dst_exists {
                ops.push(Op::LoadPo { uid: uid_from_po_path(dst), src: dst.clone() });
                ops.push(Op::UpdateFromPot);
            }
            ops.push(Op::Write { kind: "PO", dest: dst.clone() });
            ops
        }
        Command::CleanupPo { src, dst } => vec![
            Op::LoadPo { uid: uid_from_po_path(src), src: src.clone() },
            Op::CheckFix,
            Op::CleanCommented,
            Op::Write { kind: "PO", dest: dst.clone().unwrap_or_else(|| src.clone()) },
        ],
        Command::StripPo { src, dst } => vec![
            Op::LoadPo { uid: uid_from_po_path(src), src: src.clone() },
            Op::CleanCommented,
            Op::Write { kind: "PO_COMPACT", dest: dst.clone().unwrap_or_else(|| src.clone()) },
        ],
        Command::RtlProcessPo { src, dst } => vec![
            Op::LoadPo { uid: uid_from_po_path(src), src: src.clone() },
            Op::RtlProcess,
            Op::Write { kind: "PO", dest: dst.clone().unwrap_or_else(|| src.clone()) },
        ],
        Command::LanguageMenu => {
            // 'DEFAULT' and en_US are always fully translated.
            let mut stats: Vec<(String, String)> = vec![
                ("DEFAULT".into(), "1.0".into()), ("en_US".into(), "1.0".into())];
            for (uid, trans, total) in po_stats {
                let lvl = if *total > 0 { *trans as f64 / *total as f64 } else { 0.0 };
                stats.push((uid.clone(), format!("{lvl}")));
            }
            vec![Op::GenMenuFile { stats }]
        }
    }
}
/// main(): settings load, FILE_NAME_POT override from --template, dispatch.
pub fn main_plan(argv: &[String], dst_exists: bool,
                 po_stats: &[(String, usize, usize)]) -> Result<(Option<String>, Option<String>, Vec<Op>), String> {
    let args = parse_args(argv)?;
    let pot_override = match &args.command {
        Command::UpdatePo { template, .. } => Some(template.clone()),
        _ => None,
    };
    Ok((args.settings.clone(), pot_override, plan(&args.command, dst_exists, po_stats)))
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn parse_and_plan() {
        let argv: Vec<String> = ["-s", "cfg.json", "strip_po", "--src", "fr.po"]
            .iter().map(|s| s.to_string()).collect();
        let (settings, _, ops) = main_plan(&argv, false, &[]).unwrap();
        assert_eq!(settings.as_deref(), Some("cfg.json"));
        assert_eq!(ops.last(), Some(&Op::Write { kind: "PO_COMPACT", dest: "fr.po".into() }));
        assert_eq!(uid_from_po_path("/x/y/fr_FR.po"), "fr_FR");
    } }
