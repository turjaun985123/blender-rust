//! Global i18n settings: language table, PO prefixes, pygettext keyword
//! regexes (generated, extracted in full), warning allow-lists, paths,
//! and the I18nSettings singleton with JSON diff persistence.
//! bpy is a soft dependency in the original (only an assert); omitted.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_i18n_utils/settings.py";
pub const ORIGINAL_LINES: u32 = 826;
pub const STATUS: &str = "written-partial: bpy soft-dependency assert + settings_user/override imports";
/// (ID, UI English label, ISO code) — complete, IDs 34/36-39/43/44/50 are free.
pub const LANGUAGES: &[(i64, &str, &str)] = &[
    (0, "Automatic", "DEFAULT"),
    (1, "English (US)", "en_US"),
    (2, "Japanese - 日本語", "ja_JP"),
    (3, "Dutch - Nederlands", "nl_NL"),
    (4, "Italian - Italiano", "it_IT"),
    (5, "German - Deutsch", "de_DE"),
    (6, "Finnish - Suomi", "fi_FI"),
    (7, "Swedish - Svenska", "sv_SE"),
    (8, "French - Français", "fr_FR"),
    (9, "Spanish - Español", "es"),
    (10, "Catalan - Català", "ca_AD"),
    (11, "Czech - Čeština", "cs_CZ"),
    (12, "Portuguese (Portugal) - Português europeu", "pt_PT"),
    (13, "Chinese (Simplified) - 简体中文", "zh_HANS"),
    (14, "Chinese (Traditional) - 繁體中文", "zh_HANT"),
    (15, "Russian - Русский", "ru_RU"),
    (16, "Croatian - Hrvatski", "hr"),
    (17, "Serbian (Cyrillic) - Српски", "sr_RS"),
    (18, "Ukrainian - Українська", "uk_UA"),
    (19, "Polish - Polski", "pl_PL"),
    (20, "Romanian - Român", "ro_RO"),
    (21, "Arabic - ﺔﻴﺑﺮﻌﻟﺍ", "ar_EG"),
    (22, "Bulgarian - Български", "bg_BG"),
    (23, "Greek - Ελληνικά", "el_GR"),
    (24, "Korean - 한국어", "ko_KR"),
    (25, "Azerbaijani - Azərbaycan dili", "az"),
    (26, "Persian - ﯽﺳﺭﺎﻓ", "fa_IR"),
    (27, "Indonesian - Bahasa indonesia", "id_ID"),
    (28, "Serbian (Latin) - Srpski latinica", "sr_RS@latin"),
    (29, "Kyrgyz - Кыргыз тили", "ky_KG"),
    (30, "Turkish - Türkçe", "tr_TR"),
    (31, "Hungarian - Magyar", "hu_HU"),
    (32, "Portuguese (Brazil) - Português brasileiro", "pt_BR"),
    (33, "Hebrew - תירִבְעִ", "he_IL"),
    (35, "Esperanto - Esperanto", "eo"),
    (40, "Hindi - हिन्दी", "hi_IN"),
    (41, "Vietnamese - Tiếng Việt", "vi_VN"),
    (42, "Basque - Euskara", "eu_EU"),
    (45, "Abkhaz - Аԥсуа бызшәа", "ab"),
    (46, "Thai - ภาษาไทย", "th_TH"),
    (47, "Slovak - Slovenčina", "sk_SK"),
    (48, "Georgian - ქართული", "ka"),
    (49, "Tamil - தமிழ்", "ta"),
    (51, "Swahili - Kiswahili", "sw"),
    (52, "Belarusian - Беларуская", "be"),
    (53, "Danish - Dansk", "da"),
    (54, "Slovenian - Slovenščina", "sl"),
    (55, "Urdu - وُدرُا", "ur"),
    (56, "Lithuanian - Lietuviškai", "lt"),
    (57, "English (UK)", "en_GB"),
    (58, "Malayalam - മലയാളം", "ml"),
    (59, "Norwegian (Bokmål) - Norsk bokmål", "nb"),
];
pub const DEFAULT_CONTEXT: &str = "*";
pub const LANGUAGES_FILE: &str = "languages";
pub const IMPORT_MIN_LEVEL: f64 = 0.0;
pub const IMPORT_LANGUAGES_SKIP: &[&str] = &[];
pub const IMPORT_LANGUAGES_RTL: &[&str] = &["ar_EG", "fa_IR", "he_IL", "ur"];
pub const MSG_COMMENT_PREFIX: &str = "#~ ";
pub const MSG_CONTEXT_PREFIX: &str = "MSGCTXT:";
pub const PO_COMMENT_PREFIX: &str = "# ";
pub const PO_COMMENT_PREFIX_SOURCE: &str = "#: ";
pub const PO_COMMENT_PREFIX_SOURCE_CUSTOM: &str = "#. :src: ";
pub const PO_COMMENT_PREFIX_GENERATED: &str = "#. ";
pub const PO_COMMENT_PREFIX_MSG: &str = "#~ ";
pub const PO_COMMENT_FUZZY: &str = "#, fuzzy";
pub const PO_MSGCTXT: &str = "msgctxt ";
pub const PO_MSGID: &str = "msgid ";
pub const PO_MSGSTR: &str = "msgstr ";
pub const PO_HEADER_KEY: (&str, &str) = ("*", "");
pub const PO_HEADER_MSGSTR: &str = "Project-Id-Version: {blender_ver} ({blender_hash})\\n\nReport-Msgid-Bugs-To: \\n\nPOT-Creation-Date: {time}\\n\nPO-Revision-Date: YEAR-MO-DA HO:MI+ZONE\\n\nLast-Translator: FULL NAME <EMAIL@ADDRESS>\\n\nLanguage-Team: LANGUAGE <LL@li.org>\\n\nLanguage: {uid}\\n\nMIME-Version: 1.0\\n\nContent-Type: text/plain; charset=UTF-8\\n\nContent-Transfer-Encoding: 8bit\n";
pub const PO_HEADER_COMMENT_COPYRIGHT: &str = "# Blender's translation file (po format).\n# Copyright (C) {year} The Blender Authors.\n# This file is distributed under the same license as the Blender package.\n#\n";
pub const PO_HEADER_COMMENT: &str = "# FIRST AUTHOR <EMAIL@ADDRESS>, YEAR.\n#";
pub const TEMPLATE_ISO_ID: &str = "__TEMPLATE__";
pub const NUM_BUTTON_SUFFIX: &str = ": ";
pub const UNDOC_OPS_STR: &str = "(undocumented operator)";
pub const DOMAIN: &str = "blender";
pub const PYGETTEXT_ALLOWED_EXTS: &[&str] = &[".c", ".cc", ".cpp", ".cxx", ".h", ".hh", ".hpp", ".hxx"];
pub const PYGETTEXT_MAX_MULTI_CTXT: usize = 16;
pub const PYGETTEXT_CONTEXTS_DEFSRC: &str = "source/blender/blentranslation/BLT_translation.h";
pub const PYGETTEXT_CONTEXTS: &str = "#define\\s+(BLT_I18NCONTEXT_[A-Z_0-9]+)\\s+\"([^\"]*)\"";
pub const STR_CLEAN_RE: &str = "(?P<g1>[\"'])(?P=g1)|(?P<g2>[\"'])(?P<clean>(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=g2)))|.(?!(?P=g2)))*.)(?P=g2)(?:_ustr)?";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyGettextKeyword { pub re_expr: &'static str, pub context_override: Option<&'static str> }
/// All 42 generated keyword regexes, complete.
pub const PYGETTEXT_KEYWORDS: &[PyGettextKeyword] = &[
    PyGettextKeyword { re_expr: "IFACE_\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "TIP_\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "RPT_\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "DATA_\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "N_\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "CTX_IFACE_\\(\\s*(?P<ctxt_raw>(?:(?P<_ctxt1_1>[\"'])(?P=_ctxt1_1)|(?P<_ctxt1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt1_2)))|.(?!(?P=_ctxt1_2)))*.)(?P=_ctxt1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt2_1>[\"'])(?P=_ctxt2_1)|(?P<_ctxt2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt2_2)))|.(?!(?P=_ctxt2_2)))*.)(?P=_ctxt2_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "CTX_TIP_\\(\\s*(?P<ctxt_raw>(?:(?P<_ctxt1_1>[\"'])(?P=_ctxt1_1)|(?P<_ctxt1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt1_2)))|.(?!(?P=_ctxt1_2)))*.)(?P=_ctxt1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt2_1>[\"'])(?P=_ctxt2_1)|(?P<_ctxt2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt2_2)))|.(?!(?P=_ctxt2_2)))*.)(?P=_ctxt2_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "CTX_RPT_\\(\\s*(?P<ctxt_raw>(?:(?P<_ctxt1_1>[\"'])(?P=_ctxt1_1)|(?P<_ctxt1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt1_2)))|.(?!(?P=_ctxt1_2)))*.)(?P=_ctxt1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt2_1>[\"'])(?P=_ctxt2_1)|(?P<_ctxt2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt2_2)))|.(?!(?P=_ctxt2_2)))*.)(?P=_ctxt2_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "CTX_DATA_\\(\\s*(?P<ctxt_raw>(?:(?P<_ctxt1_1>[\"'])(?P=_ctxt1_1)|(?P<_ctxt1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt1_2)))|.(?!(?P=_ctxt1_2)))*.)(?P=_ctxt1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt2_1>[\"'])(?P=_ctxt2_1)|(?P<_ctxt2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt2_2)))|.(?!(?P=_ctxt2_2)))*.)(?P=_ctxt2_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "CTX_N_\\(\\s*(?P<ctxt_raw>(?:(?P<_ctxt1_1>[\"'])(?P=_ctxt1_1)|(?P<_ctxt1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt1_2)))|.(?!(?P=_ctxt1_2)))*.)(?P=_ctxt1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt2_1>[\"'])(?P=_ctxt2_1)|(?P<_ctxt2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt2_2)))|.(?!(?P=_ctxt2_2)))*.)(?P=_ctxt2_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "BKE_report\\((?:[^\"',]+,){1,2}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "BKE_reportf\\((?:[^\"',]+,){1,2}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "BKE_reports_prepend\\((?:[^\"',]+,){1,2}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "BKE_reports_prependf\\((?:[^\"',]+,){1,2}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "CTX_wm_operator_poll_msg_set\\((?:[^\"',]+,){1,2}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "WM_global_report\\((?:[^\"',]+,){1,2}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "WM_global_reportf\\((?:[^\"',]+,){1,2}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "button_disable\\((?:[^\"',]+,){1,2}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "ED_undo_push\\((?:[^\"',]+,)\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\))", context_override: Some("BLT_I18NCONTEXT_OPERATOR_DEFAULT") },
    PyGettextKeyword { re_expr: "ED_undo_grouped_push\\((?:[^\"',]+,)\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\))", context_override: Some("BLT_I18NCONTEXT_OPERATOR_DEFAULT") },
    PyGettextKeyword { re_expr: "STRNCPY_UTF8\\(fh->label,\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: Some("BLT_I18NCONTEXT_OPERATOR_DEFAULT") },
    PyGettextKeyword { re_expr: "BMO_error_raise\\((?:[^\"',]+,){3}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "BKE_modifier_set_error\\((?:[^\"',]+,){2}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "WM_jobs_get\\((?:[^\"',]+,){3}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*,", context_override: None },
    PyGettextKeyword { re_expr: "set_info_message\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "info_append_i18n\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "modifier_subpanel_register\\((?:[^,]+,){2}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "gpencil_modifier_subpanel_register\\((?:[^,]+,){2}\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*(?:\\)|,)", context_override: None },
    PyGettextKeyword { re_expr: "\\.add_input(?:<decl::.*?>\\(|[^,]+,)\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)(?:,[^),]+)*\\s*\\)(?![^;]*\\.translation_context\\()", context_override: None },
    PyGettextKeyword { re_expr: "\\.add_output(?:<decl::.*?>\\(|[^,]+,)\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)(?:,[^),]+)*\\s*\\)(?![^;]*\\.translation_context\\()", context_override: None },
    PyGettextKeyword { re_expr: "\\.add_input(?:<decl::.*?>\\(|[^,]+,)\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)[^;]*\\.translation_context\\(\\s*(?P<ctxt_raw>(?:(?P<_ctxt1_1>[\"'])(?P=_ctxt1_1)|(?P<_ctxt1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt1_2)))|.(?!(?P=_ctxt1_2)))*.)(?P=_ctxt1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt2_1>[\"'])(?P=_ctxt2_1)|(?P<_ctxt2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt2_2)))|.(?!(?P=_ctxt2_2)))*.)(?P=_ctxt2_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "\\.add_output(?:<decl::.*?>\\(|[^,]+,)\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)[^;]*\\.translation_context\\(\\s*(?P<ctxt_raw>(?:(?P<_ctxt1_1>[\"'])(?P=_ctxt1_1)|(?P<_ctxt1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt1_2)))|.(?!(?P=_ctxt1_2)))*.)(?P=_ctxt1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt2_1>[\"'])(?P=_ctxt2_1)|(?P<_ctxt2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt2_2)))|.(?!(?P=_ctxt2_2)))*.)(?P=_ctxt2_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "\\.description\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "\\.error_message_add\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "\\.short_label\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)(?![^;]*\\.translation_context\\()[^;]*;", context_override: None },
    PyGettextKeyword { re_expr: "\\.add_panel\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)(?![^;]*\\.translation_context\\()[^;]*;", context_override: None },
    PyGettextKeyword { re_expr: "\\.short_label\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)[^;]*\\.translation_context\\(\\s*(?P<ctxt_raw>(?:(?P<_ctxt1_1>[\"'])(?P=_ctxt1_1)|(?P<_ctxt1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt1_2)))|.(?!(?P=_ctxt1_2)))*.)(?P=_ctxt1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt2_1>[\"'])(?P=_ctxt2_1)|(?P<_ctxt2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt2_2)))|.(?!(?P=_ctxt2_2)))*.)(?P=_ctxt2_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "\\.add_panel\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)[^;]*\\.translation_context\\(\\s*(?P<ctxt_raw>(?:(?P<_ctxt1_1>[\"'])(?P=_ctxt1_1)|(?P<_ctxt1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt1_2)))|.(?!(?P=_ctxt1_2)))*.)(?P=_ctxt1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt2_1>[\"'])(?P=_ctxt2_1)|(?P<_ctxt2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt2_2)))|.(?!(?P=_ctxt2_2)))*.)(?P=_ctxt2_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "node_sock_label\\(\\s*[^,]+,\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "FieldInput\\(CPPType::get<.*?>\\(\\),\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*\\)", context_override: None },
    PyGettextKeyword { re_expr: "/\\*name_display\\*/\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*,", context_override: None },
    PyGettextKeyword { re_expr: "BLT_I18N_MSGID_MULTI_CTXT\\(\\s*(?P<msg_raw>(?P<_msg1_1>[\"'])(?P=_msg1_1)|(?P<_msg1_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg1_2)))|.(?!(?P=_msg1_2)))*.)(?P=_msg1_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_msg2_1>[\"'])(?P=_msg2_1)|(?P<_msg2_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_msg2_2)))|.(?!(?P=_msg2_2)))*.)(?P=_msg2_2)(?:_ustr)?))*)\\s*,\\s*(?:(?P<ctxt_raw0>(?:(?P<_ctxt01_1>[\"'])(?P=_ctxt01_1)|(?P<_ctxt01_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt01_2)))|.(?!(?P=_ctxt01_2)))*.)(?P=_ctxt01_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt02_1>[\"'])(?P=_ctxt02_1)|(?P<_ctxt02_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt02_2)))|.(?!(?P=_ctxt02_2)))*.)(?P=_ctxt02_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw1>(?:(?P<_ctxt11_1>[\"'])(?P=_ctxt11_1)|(?P<_ctxt11_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt11_2)))|.(?!(?P=_ctxt11_2)))*.)(?P=_ctxt11_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt12_1>[\"'])(?P=_ctxt12_1)|(?P<_ctxt12_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt12_2)))|.(?!(?P=_ctxt12_2)))*.)(?P=_ctxt12_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw2>(?:(?P<_ctxt21_1>[\"'])(?P=_ctxt21_1)|(?P<_ctxt21_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt21_2)))|.(?!(?P=_ctxt21_2)))*.)(?P=_ctxt21_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt22_1>[\"'])(?P=_ctxt22_1)|(?P<_ctxt22_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt22_2)))|.(?!(?P=_ctxt22_2)))*.)(?P=_ctxt22_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw3>(?:(?P<_ctxt31_1>[\"'])(?P=_ctxt31_1)|(?P<_ctxt31_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt31_2)))|.(?!(?P=_ctxt31_2)))*.)(?P=_ctxt31_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt32_1>[\"'])(?P=_ctxt32_1)|(?P<_ctxt32_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt32_2)))|.(?!(?P=_ctxt32_2)))*.)(?P=_ctxt32_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw4>(?:(?P<_ctxt41_1>[\"'])(?P=_ctxt41_1)|(?P<_ctxt41_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt41_2)))|.(?!(?P=_ctxt41_2)))*.)(?P=_ctxt41_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt42_1>[\"'])(?P=_ctxt42_1)|(?P<_ctxt42_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt42_2)))|.(?!(?P=_ctxt42_2)))*.)(?P=_ctxt42_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw5>(?:(?P<_ctxt51_1>[\"'])(?P=_ctxt51_1)|(?P<_ctxt51_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt51_2)))|.(?!(?P=_ctxt51_2)))*.)(?P=_ctxt51_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt52_1>[\"'])(?P=_ctxt52_1)|(?P<_ctxt52_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt52_2)))|.(?!(?P=_ctxt52_2)))*.)(?P=_ctxt52_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw6>(?:(?P<_ctxt61_1>[\"'])(?P=_ctxt61_1)|(?P<_ctxt61_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt61_2)))|.(?!(?P=_ctxt61_2)))*.)(?P=_ctxt61_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt62_1>[\"'])(?P=_ctxt62_1)|(?P<_ctxt62_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt62_2)))|.(?!(?P=_ctxt62_2)))*.)(?P=_ctxt62_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw7>(?:(?P<_ctxt71_1>[\"'])(?P=_ctxt71_1)|(?P<_ctxt71_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt71_2)))|.(?!(?P=_ctxt71_2)))*.)(?P=_ctxt71_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt72_1>[\"'])(?P=_ctxt72_1)|(?P<_ctxt72_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt72_2)))|.(?!(?P=_ctxt72_2)))*.)(?P=_ctxt72_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw8>(?:(?P<_ctxt81_1>[\"'])(?P=_ctxt81_1)|(?P<_ctxt81_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt81_2)))|.(?!(?P=_ctxt81_2)))*.)(?P=_ctxt81_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt82_1>[\"'])(?P=_ctxt82_1)|(?P<_ctxt82_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt82_2)))|.(?!(?P=_ctxt82_2)))*.)(?P=_ctxt82_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw9>(?:(?P<_ctxt91_1>[\"'])(?P=_ctxt91_1)|(?P<_ctxt91_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt91_2)))|.(?!(?P=_ctxt91_2)))*.)(?P=_ctxt91_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt92_1>[\"'])(?P=_ctxt92_1)|(?P<_ctxt92_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt92_2)))|.(?!(?P=_ctxt92_2)))*.)(?P=_ctxt92_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw10>(?:(?P<_ctxt101_1>[\"'])(?P=_ctxt101_1)|(?P<_ctxt101_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt101_2)))|.(?!(?P=_ctxt101_2)))*.)(?P=_ctxt101_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt102_1>[\"'])(?P=_ctxt102_1)|(?P<_ctxt102_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt102_2)))|.(?!(?P=_ctxt102_2)))*.)(?P=_ctxt102_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw11>(?:(?P<_ctxt111_1>[\"'])(?P=_ctxt111_1)|(?P<_ctxt111_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt111_2)))|.(?!(?P=_ctxt111_2)))*.)(?P=_ctxt111_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt112_1>[\"'])(?P=_ctxt112_1)|(?P<_ctxt112_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt112_2)))|.(?!(?P=_ctxt112_2)))*.)(?P=_ctxt112_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw12>(?:(?P<_ctxt121_1>[\"'])(?P=_ctxt121_1)|(?P<_ctxt121_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt121_2)))|.(?!(?P=_ctxt121_2)))*.)(?P=_ctxt121_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt122_1>[\"'])(?P=_ctxt122_1)|(?P<_ctxt122_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt122_2)))|.(?!(?P=_ctxt122_2)))*.)(?P=_ctxt122_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw13>(?:(?P<_ctxt131_1>[\"'])(?P=_ctxt131_1)|(?P<_ctxt131_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt131_2)))|.(?!(?P=_ctxt131_2)))*.)(?P=_ctxt131_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt132_1>[\"'])(?P=_ctxt132_1)|(?P<_ctxt132_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt132_2)))|.(?!(?P=_ctxt132_2)))*.)(?P=_ctxt132_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw14>(?:(?P<_ctxt141_1>[\"'])(?P=_ctxt141_1)|(?P<_ctxt141_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt141_2)))|.(?!(?P=_ctxt141_2)))*.)(?P=_ctxt141_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt142_1>[\"'])(?P=_ctxt142_1)|(?P<_ctxt142_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt142_2)))|.(?!(?P=_ctxt142_2)))*.)(?P=_ctxt142_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+))\\s*,\\s*)?(?:(?P<ctxt_raw15>(?:(?P<_ctxt151_1>[\"'])(?P=_ctxt151_1)|(?P<_ctxt151_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt151_2)))|.(?!(?P=_ctxt151_2)))*.)(?P=_ctxt151_2)(?:_ustr)?(?:(?<=[\"'])(?:\\s*(?:/\\*.*(?!\\*/).\\*/|//[^\\n]*\\n|[ a-zA-Z0-9_]*)?)*(?=[\"'])(?:(?P<_ctxt152_1>[\"'])(?P=_ctxt152_1)|(?P<_ctxt152_2>[\"'])(?:(?:(?:(?!<\\\\)(?:\\\\\\\\)*\\\\(?=(?P=_ctxt152_2)))|.(?!(?P=_ctxt152_2)))*.)(?P=_ctxt152_2)(?:_ustr)?))*)|(?:[A-Z_0-9]+)))?\\s*,?\\s*\\)", context_override: None },
];
pub const MSGID_FORMATTING_VALIDATION_SKIP: &[&str] = &[
    "Empty identifier cannot be used when explicit identifier was used before. For example, \"{} {x}\" is ok but \"{x} {}\" is not.",
    "Property is a path which supports the \"{variable_name}\" variable expression syntax, which substitutes the value of the referenced variable in place of the expression",
];
pub const WARN_MSGID_NOT_CAPITALIZED: bool = true;
pub const WARN_MSGID_NOT_CAPITALIZED_ALLOWED: &[&str] = &[
    "",
    "DEFAULT",
    "ab",
    "ac3",
    "all",
    "all and invert unselected",
    "along %s X",
    "along %s Y",
    "along %s Z",
    "along X",
    "along Y",
    "along Z",
    "along local Z",
    "and AMD Radeon Pro %s driver or newer",
    "and AMD driver version %s or newer",
    "and NVIDIA driver version %s or newer",
    "and Windows driver version %s or newer",
    "ar_EG",
    "arccos(A)",
    "arcsin(A)",
    "arctan(A)",
    "armatures",
    "ascii",
    "author",
    "available with",
    "az",
    "bItasc",
    "be",
    "bg_BG",
    "blender.org",
    "brown fox",
    "brushes",
    "bytes",
    "ca_AD",
    "cache_files",
    "cameras",
    "can't save image while rendering",
    "category",
    "collections",
    "color_index is invalid",
    "constructive modifier",
    "cos(A)",
    "cosh(A)",
    "cs_CZ",
    "cursor",
    "curves",
    "custom",
    "custom matrix",
    "custom orientation",
    "dB",
    "da",
    "dbl-",
    "de_DE",
    "description",
    "drag-",
    "dx",
    "edge data",
    "el_GR",
    "en_GB",
    "en_US",
    "eo",
    "es",
    "eu_EU",
    "exp(A)",
    "expected a timeline/animation area to be active",
    "expected a view3d region",
    "expected a view3d region & editcurve",
    "expected a view3d region & editmesh",
    "fBM",
    "fa_IR",
    "face data",
    "fi_FI",
    "flac",
    "fonts",
    "fps: %.2f",
    "fps: %i",
    "fr_FR",
    "gimbal",
    "glTF 2.0 (.glb/.gltf)",
    "glTF Binary (.glb)",
    "glTF Embedded (.gltf)",
    "glTF Material Output",
    "glTF Original PBR data",
    "glTF Separate (.gltf + .bin + textures)",
    "glTF Settings",
    "glTFpack file path",
    "global",
    "gltfpack",
    "grease_pencils",
    "hair_curves",
    "he_IL",
    "hi_IN",
    "hr",
    "hu_HU",
    "iScale",
    "iTaSC",
    "iTaSC parameters",
    "id_ID",
    "image file not found",
    "image format is read-only",
    "image path can't be written to",
    "in %i days",
    "in %i hours",
    "in %i minutes",
    "in memory to enable editing!",
    "in the asset shelf.",
    "insufficient content",
    "into",
    "invoke() needs to be called before execute()",
    "ipos",
    "iso-8859-15",
    "it_IT",
    "ja_JP",
    "jumps over",
    "ka",
    "kb",
    "ko_KR",
    "ky_KG",
    "lattices",
    "left",
    "libraries",
    "lightprobes",
    "lights",
    "linestyles",
    "link_placeholders",
    "local",
    "location",
    "locking %s X",
    "locking %s Y",
    "locking %s Z",
    "lt",
    "masks",
    "materials",
    "matrices",
    "meshes",
    "metaballs",
    "mkv",
    "ml",
    "mm",
    "movieclips",
    "mp2",
    "mp3",
    "multi-res modifier",
    "name",
    "nb",
    "nl_NL",
    "no matrices",
    "no positions",
    "node_groups",
    "non-triangle face",
    "normal",
    "objects",
    "ogg",
    "on {:%Y-%m-%d}",
    "oneAPI",
    "or AMD with macOS %s or newer",
    "p0",
    "paint_curves",
    "palettes",
    "parent",
    "parent_index (%d) should be less than the number of bone collections (%d)",
    "parent_index should not be less than -1: %d",
    "particles",
    "performance impact!",
    "pl_PL",
    "pointclouds",
    "positions",
    "pt_BR",
    "pt_PT",
    "px",
    "re",
    "read",
    "remove",
    "res",
    "right",
    "ro_RO",
    "ru_RU",
    "rv",
    "sRGB",
    "sRGB IEC 61966-2-1 compound (piece-wise) encoding",
    "sRGB display space",
    "sRGB display space with Filmic view transform",
    "screen",
    "screens",
    "seconds",
    "selected",
    "selected and lock unselected",
    "selected and unlock unselected",
    "shape_keys",
    "sin(A)",
    "sin(x) / x",
    "sinh(A)",
    "sk_SK",
    "sl",
    "sounds",
    "speakers",
    "sqrt(x*x+y*y+z*z)",
    "sr_RS",
    "sr_RS@latin",
    "sv_SE",
    "sw",
    "ta",
    "tan(A)",
    "tanh(A)",
    "texts",
    "textures",
    "th_TH",
    "the lazy dog",
    "this legacy pose library to pose assets",
    "to the top level of the tree",
    "tr_TR",
    "uk_UA",
    "unable to load movie clip",
    "unable to load text",
    "unable to open the file",
    "unknown error reading file",
    "unknown error statting file",
    "unknown error writing file",
    "unselected",
    "unsupported font format",
    "unsupported format",
    "unsupported image format",
    "unsupported movie clip format",
    "untitled",
    "ur",
    "utf-8",
    "uv_on_emitter() requires a modifier from an evaluated object",
    "vBVH",
    "var",
    "vertex data",
    "verts only",
    "vi_VN",
    "view",
    "virtual parents",
    "volumes",
    "wav",
    "which was replaced by the Asset Browser",
    "window_managers",
    "within seconds",
    "wmOwnerID '%s' not in workspace '%s'",
    "workspaces",
    "worlds",
    "write",
    "y",
    "y = (Ax + B)",
    "zh_HANS",
    "zh_HANT",
];
pub const WARN_MSGID_END_POINT_ALLOWED: &[&str] = &[
    "    RNA Path: bpy.types.",
    "Cannot figure out which object this bone belongs to.",
    "Circle|Alt .",
    "Float Neg. Exp.",
    "Invalid surface UVs on %d curves.",
    "Max Ext.",
    "Newer graphics drivers may be available to improve Blender support.",
    "Not assigned to any bone collection.",
    "Numpad .",
    "Pad.",
    "Please file a bug report.",
    "Remove all files in \"{}\".",
    "Remove, keeping local files.",
    "Remove, local files not found.",
    "Temp. Diff.",
    "Temperature Diff.",
    "The pose library moved.",
    "The program will now close.",
    "Your graphics card or driver has limited support. It may work, but with issues.",
    "Your graphics card or driver is not supported.",
    "in the asset shelf.",
];
pub const PARSER_CACHE_HASH: &str = "sha1";
pub const PARSER_TEMPLATE_ID: &str = "__POT__";
pub const PARSER_PY_ID: &str = "__PY__";
pub const PARSER_PY_MARKER_BEGIN: &str = "\n# ##### BEGIN AUTOGENERATED I18N SECTION #####\n";
pub const PARSER_PY_MARKER_END: &str = "\n# ##### END AUTOGENERATED I18N SECTION #####\n";
pub const PARSER_MAX_FILE_SIZE: u64 = 16777216;
pub const PYTHON3_EXEC: &str = "python3";
/// Template value; original makes it absolute (and appends ".bin" if that exists).
pub const BLENDER_EXEC: &str = "foo/bar/blender";
pub const GETTEXT_MSGFMT_EXECUTABLE: &str = "msgfmt";
pub const FRIBIDI_LIB: &str = "libfribidi.so.0";
pub const RTL_PREPROCESS_FILE: &str = "is_rtl";
/// Template values; original makes them absolute.
pub const SOURCE_DIR: &str = "blender";
pub const I18N_DIR: &str = "i18n";
pub const REL_WORK_DIR: &str = "";
pub const REL_BLENDER_I18N_DIR: &str = "locale";
pub const REL_BLENDER_I18N_PO_DIR: &str = "po";
pub const REL_POTFILES_SOURCE_DIR: &str = "source";
pub const REL_PRESETS_DIR: &str = "scripts/presets";
pub const REL_TEMPLATES_DIR: &str = "scripts/startup/bl_app_templates_system";
pub const ASSET_CATALOG_FILE: &str = "blender_assets.cats.txt";
pub const REL_FILE_NAME_POT: &str = "blender.pot";
pub const MO_PATH_ROOT_RELATIVE: &str = "locale";
pub const MO_PATH_TEMPLATE_RELATIVE: &str = "locale/{}/LC_MESSAGES";
pub const MO_FILE_NAME: &str = "blender.mo";
pub const CUSTOM_PY_UI_FILES: &[&str] = &["scripts/startup/bl_ui", "scripts/startup/bl_operators", "scripts/modules/rna_prop_ui.py", "scripts/modules/rna_keymap_ui.py", "scripts/modules/_bpy_types.py", "scripts/presets/keyconfig"];
pub const SRC_POTFILES: &str = "";
pub const SPELL_CACHE: &str = "/tmp/.spell_cache";
pub const SIMILAR_MSGID_THRESHOLD: f64 = 0.75;
pub const INTERN_PY_SYS_PATHS: &str = "";
pub fn language_by_uid(uid: &str) -> Option<&'static (i64, &'static str, &'static str)> {
    LANGUAGES.iter().find(|(_, _, u)| *u == uid)
}
pub fn is_rtl_language(uid: &str) -> bool { IMPORT_LANGUAGES_RTL.contains(&uid) }
/// _do_get: normpath(join(ref, path)).
pub fn do_get(ref_path: &str, path: &str) -> String {
    let joined = if path.starts_with('/') { path.to_string() }
        else if ref_path.is_empty() { path.to_string() }
        else { format!("{}/{}", ref_path.trim_end_matches('/'), path) };
    normpath(&joined)
}
/// _do_set: relative-ize absolute paths against ref when possible.
pub fn do_set(ref_path: &str, path: &str) -> String {
    let path = normpath(path);
    if path.starts_with('/') && ref_path.starts_with('/') {
        let ref_parts: Vec<&str> = ref_path.split('/').filter(|p| !p.is_empty()).collect();
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        let mut common = 0;
        while common < ref_parts.len() && common < parts.len()
            && ref_parts[common] == parts[common] { common += 1; }
        let mut rel: Vec<String> = vec!["..".to_string(); ref_parts.len() - common];
        rel.extend(parts[common..].iter().map(|s| s.to_string()));
        if rel.is_empty() { return ".".to_string(); }
        return rel.join("/");
    }
    path
}
pub fn normpath(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|p| *p != "..") { parts.pop(); }
                else if !absolute { parts.push(".."); }
            }
            p => parts.push(p),
        }
    }
    let joined = parts.join("/");
    if absolute { format!("/{joined}") }
    else if joined.is_empty() { ".".to_string() }
    else { joined }
}
/// _check_valid_data: public names only (types/modules excluded by type here).
pub fn check_valid_data(uid: &str) -> bool { !uid.starts_with('_') }
#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue { Str(String), Num(f64), Bool(bool), StrList(Vec<String>) }
impl SettingValue {
    fn to_json(&self) -> String {
        match self {
            SettingValue::Str(s) => json_escape(s),
            SettingValue::Num(n) => format!("{n}"),
            SettingValue::Bool(b) => b.to_string(),
            SettingValue::StrList(items) =>
                format!("[{}]", items.iter().map(|i| json_escape(i)).collect::<Vec<_>>().join(", ")),
        }
    }
}
pub fn json_escape(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
/// Default settings dict (JSON-able subset of module globals).
pub fn default_settings() -> std::collections::BTreeMap<String, SettingValue> {
    let mut d = std::collections::BTreeMap::new();
    let mut s = |k: &str, v: &str| { d.insert(k.to_string(), SettingValue::Str(v.to_string())); };
    s("DEFAULT_CONTEXT", DEFAULT_CONTEXT);
    s("LANGUAGES_FILE", LANGUAGES_FILE);
    s("DOMAIN", DOMAIN);
    s("PYTHON3_EXEC", PYTHON3_EXEC);
    s("BLENDER_EXEC", BLENDER_EXEC);
    s("GETTEXT_MSGFMT_EXECUTABLE", GETTEXT_MSGFMT_EXECUTABLE);
    s("FRIBIDI_LIB", FRIBIDI_LIB);
    s("SOURCE_DIR", SOURCE_DIR);
    s("I18N_DIR", I18N_DIR);
    s("REL_WORK_DIR", REL_WORK_DIR);
    s("REL_BLENDER_I18N_DIR", REL_BLENDER_I18N_DIR);
    s("REL_BLENDER_I18N_PO_DIR", REL_BLENDER_I18N_PO_DIR);
    s("REL_POTFILES_SOURCE_DIR", REL_POTFILES_SOURCE_DIR);
    s("REL_PRESETS_DIR", REL_PRESETS_DIR);
    s("REL_TEMPLATES_DIR", REL_TEMPLATES_DIR);
    s("REL_FILE_NAME_POT", REL_FILE_NAME_POT);
    s("SRC_POTFILES", SRC_POTFILES);
    s("SPELL_CACHE", SPELL_CACHE);
    s("INTERN_PY_SYS_PATHS", INTERN_PY_SYS_PATHS);
    d.insert("IMPORT_MIN_LEVEL".into(), SettingValue::Num(IMPORT_MIN_LEVEL));
    d.insert("SIMILAR_MSGID_THRESHOLD".into(), SettingValue::Num(SIMILAR_MSGID_THRESHOLD));
    d.insert("WARN_MSGID_NOT_CAPITALIZED".into(), SettingValue::Bool(WARN_MSGID_NOT_CAPITALIZED));
    d.insert("CUSTOM_PY_UI_FILES".into(), SettingValue::StrList(
        CUSTOM_PY_UI_FILES.iter().map(|x| x.to_string()).collect()));
    d
}
/// I18nSettings: singleton in the original; modelled as a value with the
/// same dict/JSON/path-property behaviour.
#[derive(Clone, Debug)]
pub struct I18nSettings {
    pub values: std::collections::BTreeMap<String, SettingValue>,
    pub py_sys_paths_applied: Vec<String>,
}
impl Default for I18nSettings { fn default() -> Self { Self::new() } }
impl I18nSettings {
    pub fn new() -> Self {
        Self { values: default_settings(), py_sys_paths_applied: Vec::new() }
    }
    pub fn get_str(&self, key: &str) -> Option<&str> {
        match self.values.get(key) { Some(SettingValue::Str(s)) => Some(s), _ => None }
    }
    pub fn set_str(&mut self, key: &str, value: &str) {
        self.values.insert(key.to_string(), SettingValue::Str(value.to_string()));
    }
    pub fn from_dict(&mut self, mapping: std::collections::BTreeMap<String, SettingValue>) {
        // Special case: INTERN_PY_SYS_PATHS also feeds PY_SYS_PATHS.
        if let Some(SettingValue::Str(paths)) = mapping.get("INTERN_PY_SYS_PATHS") {
            self.set_py_sys_paths(paths);
        }
        self.values.extend(mapping);
    }
    pub fn to_dict(&self) -> std::collections::BTreeMap<String, SettingValue> {
        let defaults = default_settings();
        self.values.iter()
            .filter(|(k, _)| check_valid_data(k) && defaults.contains_key(*k))
            .map(|(k, v)| (k.clone(), v.clone())).collect()
    }
    /// to_json: only the diff from defaults.
    pub fn to_json(&self) -> String {
        let defaults = default_settings();
        let items: Vec<String> = self.values.iter()
            .filter(|(k, v)| check_valid_data(k) && defaults.get(*k) != Some(*v))
            .map(|(k, v)| format!("{}: {}", json_escape(k), v.to_json()))
            .collect();
        "{".to_string() + &items.join(", ") + "}"
    }
    pub fn from_json(&mut self, string: &str) -> Result<(), String> {
        self.from_dict(parse_json_object(string)?);
        Ok(())
    }
    /// load(fname): None resets; a non-file string is parsed as JSON.
    pub fn load(&mut self, fname: Option<&str>, reset: bool) -> Result<(), String> {
        if reset || fname.is_none() { self.values = default_settings(); }
        let Some(fname) = fname else { return Ok(()) };
        if std::path::Path::new(fname).is_file() {
            let text = std::fs::read_to_string(fname).map_err(|e| e.to_string())?;
            self.from_json(&text)
        } else {
            self.from_json(fname)
        }
    }
    pub fn save(&self, fname: &str) -> Result<(), String> {
        std::fs::write(fname, self.to_json()).map_err(|e| e.to_string())
    }
    fn path_prop(&self, ref_key: &str, rel_key: &str) -> String {
        do_get(self.get_str(ref_key).unwrap_or(""), self.get_str(rel_key).unwrap_or(""))
    }
    fn set_path_prop(&mut self, ref_key: &str, rel_key: &str, value: &str) {
        let ref_path = self.get_str(ref_key).unwrap_or("").to_string();
        let rel = do_set(&ref_path, value);
        self.set_str(rel_key, &rel);
    }
    pub fn work_dir(&self) -> String { self.path_prop("I18N_DIR", "REL_WORK_DIR") }
    pub fn set_work_dir(&mut self, v: &str) { self.set_path_prop("I18N_DIR", "REL_WORK_DIR", v); }
    pub fn blender_i18n_root(&self) -> String { self.path_prop("SOURCE_DIR", "REL_BLENDER_I18N_DIR") }
    pub fn blender_i18n_po_dir(&self) -> String {
        do_get(&self.blender_i18n_root(), self.get_str("REL_BLENDER_I18N_PO_DIR").unwrap_or(""))
    }
    pub fn potfiles_source_dir(&self) -> String { self.path_prop("SOURCE_DIR", "REL_POTFILES_SOURCE_DIR") }
    pub fn presets_dir(&self) -> String { self.path_prop("SOURCE_DIR", "REL_PRESETS_DIR") }
    pub fn templates_dir(&self) -> String { self.path_prop("SOURCE_DIR", "REL_TEMPLATES_DIR") }
    pub fn file_name_pot(&self) -> String { self.path_prop("I18N_DIR", "REL_FILE_NAME_POT") }
    pub fn set_file_name_pot(&mut self, v: &str) { self.set_path_prop("I18N_DIR", "REL_FILE_NAME_POT", v); }
    pub fn py_sys_paths(&self) -> &str { self.get_str("INTERN_PY_SYS_PATHS").unwrap_or("") }
    /// PY_SYS_PATHS setter: diff old/new ';' paths against sys.path stand-in.
    pub fn set_py_sys_paths(&mut self, val: &str) {
        let old: std::collections::HashSet<&str> =
            self.py_sys_paths().split(';').filter(|p| !p.is_empty()).collect();
        let new: std::collections::HashSet<&str> =
            val.split(';').filter(|p| !p.is_empty()).collect();
        self.py_sys_paths_applied.retain(|p| !old.contains(p.as_str()) || new.contains(p.as_str()));
        for p in new.difference(&old) {
            self.py_sys_paths_applied.push(p.to_string());
        }
        self.set_str("INTERN_PY_SYS_PATHS", val);
    }
}
/// Minimal JSON object parser for settings files (str/num/bool/str-list).
pub fn parse_json_object(s: &str) -> Result<std::collections::BTreeMap<String, SettingValue>, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0usize;
    let mut out = std::collections::BTreeMap::new();
    let skip_ws = |i: &mut usize| { while *i < chars.len() && chars[*i].is_whitespace() { *i += 1; } };
    fn parse_string(chars: &[char], i: &mut usize) -> Result<String, String> {
        if *i >= chars.len() || chars[*i] != '"' { return Err("expected string".into()); }
        *i += 1;
        let mut out = String::new();
        while *i < chars.len() {
            match chars[*i] {
                '"' => { *i += 1; return Ok(out); }
                '\\' => {
                    *i += 1;
                    if *i >= chars.len() { break; }
                    match chars[*i] {
                        'n' => out.push('\n'), 't' => out.push('\t'), 'r' => out.push('\r'),
                        'u' => {
                            let hex: String = chars[*i + 1..(*i + 5).min(chars.len())].iter().collect();
                            if let Some(c) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                                out.push(c);
                            }
                            *i += 4;
                        }
                        c => out.push(c),
                    }
                    *i += 1;
                }
                c => { out.push(c); *i += 1; }
            }
        }
        Err("unterminated string".into())
    }
    skip_ws(&mut i);
    if i >= chars.len() || chars[i] != '{' { return Err("expected {".into()); }
    i += 1;
    skip_ws(&mut i);
    if i < chars.len() && chars[i] == '}' { return Ok(out); }
    loop {
        skip_ws(&mut i);
        let key = parse_string(&chars, &mut i)?;
        skip_ws(&mut i);
        if i >= chars.len() || chars[i] != ':' { return Err("expected :".into()); }
        i += 1;
        skip_ws(&mut i);
        let value = if i < chars.len() && chars[i] == '"' {
            SettingValue::Str(parse_string(&chars, &mut i)?)
        } else if i < chars.len() && chars[i] == '[' {
            i += 1;
            let mut items = Vec::new();
            loop {
                skip_ws(&mut i);
                if i < chars.len() && chars[i] == ']' { i += 1; break; }
                items.push(parse_string(&chars, &mut i)?);
                skip_ws(&mut i);
                if i < chars.len() && chars[i] == ',' { i += 1; }
            }
            SettingValue::StrList(items)
        } else {
            let start = i;
            while i < chars.len() && chars[i] != ',' && chars[i] != '}' { i += 1; }
            let raw: String = chars[start..i].iter().collect();
            let raw = raw.trim();
            if raw == "true" { SettingValue::Bool(true) }
            else if raw == "false" { SettingValue::Bool(false) }
            else { SettingValue::Num(raw.parse().map_err(|_| format!("bad value {raw}"))?) }
        };
        out.insert(key, value);
        skip_ws(&mut i);
        if i < chars.len() && chars[i] == ',' { i += 1; continue; }
        if i < chars.len() && chars[i] == '}' { break; }
        return Err("expected , or }".into());
    }
    Ok(out)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn tables_and_json_diff() {
        assert_eq!(LANGUAGES.len(), 52);
        assert_eq!(language_by_uid("fr_FR").unwrap().0, 8);
        assert!(is_rtl_language("ar_EG"));
        assert_eq!(PYGETTEXT_KEYWORDS.len(), 42);
        let mut s = I18nSettings::new();
        assert_eq!(s.to_json(), "{}");
        s.set_str("SOURCE_DIR", "/src/blender");
        assert!(s.to_json().contains("SOURCE_DIR"));
        assert_eq!(s.presets_dir(), "/src/blender/scripts/presets");
        let mut s2 = I18nSettings::new();
        s2.from_json(&s.to_json()).unwrap();
        assert_eq!(s2.get_str("SOURCE_DIR"), Some("/src/blender"));
    } }
