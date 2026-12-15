//! Merge one or more .po files into the first (dest) one. First file wins
//! per msgkey unless fuzzy and a later one is not; fuzzy flag removed as
//! needed; commented messages stay commented and are never merged in.
//! I18nMessages is modelled here in miniature (full class in utils.py port).
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_i18n_utils/merge_po.py";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written-partial: utils.I18nMessages PO parse/write (modelled)";
use std::collections::{BTreeMap, HashSet};
pub type MsgKey = (String, String);
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Msg { pub msgstr: String, pub is_commented: bool, pub is_tooltip: bool }
#[derive(Clone, Debug, Default)]
pub struct PoFile {
    pub msgs: BTreeMap<MsgKey, Msg>,
    pub trans_msgs: HashSet<MsgKey>,
    pub fuzzy_msgs: HashSet<MsgKey>,
    pub comm_msgs: HashSet<MsgKey>,
    pub parsing_errors: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MergeStats { pub merged: usize, pub replaced: usize, pub added: usize, pub unfuzzied: usize }
impl MergeStats {
    pub fn summary(&self) -> String {
        format!("Merged completed. {} messages were merged (among which {} were replaced), {} were added, {} were \"un-fuzzied\".",
            self.merged, self.replaced, self.added, self.unfuzzied)
    }
}
#[derive(Clone, Debug)]
pub struct MergeArgs { pub stats: bool, pub replace: bool, pub dst: String, pub src: Vec<String> }
pub const CLI_TABLE: &[(&str, &str)] = &[
    ("-s/--stats", "Show statistics info."),
    ("-r/--replace", "Replace existing messages of same \"level\" already in dest po."),
    ("dst.po", "The dest po into which merge the others."),
    ("src.po...", "The po's to merge into the dst.po one."),
];
pub fn parse_args(argv: &[String]) -> Result<MergeArgs, String> {
    let mut stats = false;
    let mut replace = false;
    let mut positional: Vec<String> = Vec::new();
    for a in argv {
        match a.as_str() {
            "-s" | "--stats" => stats = true,
            "-r" | "--replace" => replace = true,
            _ if a.starts_with('-') => return Err(format!("unknown argument {a}")),
            _ => positional.push(a.clone()),
        }
    }
    if positional.len() < 2 { return Err("dst.po and at least one src.po required".into()); }
    Ok(MergeArgs { stats, replace, dst: positional[0].clone(), src: positional[1..].to_vec() })
}
/// The merge loop of main(), over already-parsed files. Returns
/// (exit code, stats, log lines); broken dest aborts with 1, broken
/// sources are skipped and set the exit code to 1.
pub fn merge(dst: &mut PoFile, sources: Vec<(String, PoFile)>, replace: bool,
             show_stats: bool) -> (i32, MergeStats, Vec<String>) {
    let mut log: Vec<String> = Vec::new();
    let mut ret = 0;
    let mut stats = MergeStats::default();
    if !dst.parsing_errors.is_empty() {
        log.push("Dest po is BROKEN, aborting.".into());
        return (1, stats, log);
    }
    if show_stats { log.push("Dest po, before merging:".into()); }
    let mut done_msgkeys: HashSet<MsgKey> = HashSet::new();
    let mut done_fuzzy_msgkeys: HashSet<MsgKey> = HashSet::new();
    if !replace {
        done_msgkeys = dst.trans_msgs.clone();
        done_fuzzy_msgkeys = dst.fuzzy_msgs.clone();
    }
    for (po_name, msgs) in &sources {
        if !msgs.parsing_errors.is_empty() {
            log.push(format!("\tSrc po {po_name} is BROKEN, skipping."));
            ret = 1;
            continue;
        }
        log.push(format!("\tMerging {po_name}..."));
        if show_stats { log.push("\t\tMerged po stats:".into()); }
        for (msgkey, msg) in &msgs.msgs {
            if done_msgkeys.contains(msgkey)
                || dst.comm_msgs.contains(msgkey)
                || msgs.comm_msgs.contains(msgkey) {
                continue;
            }
            if !dst.msgs.contains_key(msgkey) {
                dst.msgs.insert(msgkey.clone(), msg.clone());
                if msgs.fuzzy_msgs.contains(msgkey) {
                    done_fuzzy_msgkeys.insert(msgkey.clone());
                    dst.fuzzy_msgs.insert(msgkey.clone());
                } else if msgs.trans_msgs.contains(msgkey) {
                    done_msgkeys.insert(msgkey.clone());
                    dst.trans_msgs.insert(msgkey.clone());
                }
                stats.added += 1;
            } else if !msgs.trans_msgs.contains(msgkey) && !msgs.fuzzy_msgs.contains(msgkey) {
                continue;
            } else if msgs.trans_msgs.contains(msgkey) {
                dst.msgs.get_mut(msgkey).unwrap().msgstr = msg.msgstr.clone();
                done_msgkeys.insert(msgkey.clone());
                done_fuzzy_msgkeys.remove(msgkey);
                if dst.fuzzy_msgs.remove(msgkey) { stats.unfuzzied += 1; }
                if !dst.trans_msgs.insert(msgkey.clone()) { stats.replaced += 1; }
                stats.merged += 1;
            } else if !dst.trans_msgs.contains(msgkey) && !done_fuzzy_msgkeys.contains(msgkey) {
                dst.msgs.get_mut(msgkey).unwrap().msgstr = msg.msgstr.clone();
                done_fuzzy_msgkeys.insert(msgkey.clone());
                dst.fuzzy_msgs.insert(msgkey.clone());
                stats.merged += 1;
                stats.replaced += 1;
            }
        }
    }
    log.push(stats.summary());
    if show_stats { log.push("Final merged po stats:".into()); }
    (ret, stats, log)
}
#[cfg(test)] mod tests { use super::*;
    fn key(id: &str) -> MsgKey { ("*".into(), id.into()) }
    #[test] fn fuzzy_replaced_by_translated() {
        let mut dst = PoFile::default();
        dst.msgs.insert(key("Hello"), Msg { msgstr: "Bonjour?".into(), ..Default::default() });
        dst.fuzzy_msgs.insert(key("Hello"));
        let mut src = PoFile::default();
        src.msgs.insert(key("Hello"), Msg { msgstr: "Bonjour".into(), ..Default::default() });
        src.trans_msgs.insert(key("Hello"));
        src.msgs.insert(key("Bye"), Msg { msgstr: "Au revoir".into(), ..Default::default() });
        src.trans_msgs.insert(key("Bye"));
        let (ret, stats, _) = merge(&mut dst, vec![("fr.po".into(), src)], false, false);
        assert_eq!(ret, 0);
        assert_eq!(dst.msgs[&key("Hello")].msgstr, "Bonjour");
        assert_eq!(stats.unfuzzied, 1);
        assert_eq!(stats.added, 1);
    } }
