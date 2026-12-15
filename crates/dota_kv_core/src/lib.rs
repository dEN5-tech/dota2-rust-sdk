use std::collections::HashSet;
use std::path::Path;

use pest::Parser;
use pest_derive::Parser;

pub mod dsl;
pub mod spec;
pub use spec::KvSpec;

#[derive(Parser)]
#[grammar = "kv.pest"]
pub struct KeyValuesPegParser;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KvSeverity {
    Error,
    Warning,
}

#[derive(Debug, Clone)]
pub struct KvDiagnostic {
    pub severity: KvSeverity,
    pub code: &'static str,
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KvFormatKind {
    Kv1Text,
    Kv3Text,
    Kv3Binary,
}

pub fn decode_kv_text_bytes(raw: &[u8]) -> Result<String, String> {
    if raw.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Ok(String::from_utf8_lossy(&raw[3..]).into_owned());
    }
    if raw.starts_with(&[0xFF, 0xFE]) {
        let payload = &raw[2..];
        if payload.len() % 2 != 0 {
            return Err("Invalid UTF-16 LE byte length".to_string());
        }
        let units: Vec<u16> = payload
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16(&units).map_err(|e| format!("UTF-16 LE decode error: {e}"));
    }
    Ok(String::from_utf8_lossy(raw).into_owned())
}

pub fn detect_binary_kv3_magic(raw: &[u8]) -> Option<&'static str> {
    if raw.len() < 4 {
        return None;
    }
    match &raw[..4] {
        b"VKV\x03" => Some("VKV\\x03 (0x03564b56)"),
        b"\x013KV" => Some("KV3v1 (0x4b563301)"),
        b"\x023KV" => Some("KV3v2 (0x4b563302)"),
        b"\x033KV" => Some("KV3v3 (0x4b563303)"),
        b"\x043KV" => Some("KV3v4 (0x4b563304)"),
        b"\x053KV" => Some("KV3v5 (0x4b563305)"),
        _ => None,
    }
}

pub fn unquote_kv_token(raw: &str) -> &str {
    let t = raw.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        &t[1..t.len() - 1]
    } else {
        t
    }
}

pub fn check_kv3_duplicates(pair: &pest::iterators::Pair<'_, Rule>, diags: &mut Vec<KvDiagnostic>) {
    if pair.as_rule() == Rule::kv3_object {
        let mut seen = HashSet::new();
        for inner in pair.clone().into_inner() {
            if inner.as_rule() == Rule::kv3_pair {
                if let Some(key_pair) = inner.clone().into_inner().next() {
                    let key_name = unquote_kv_token(key_pair.as_str()).to_string();
                    if !seen.insert(key_name.clone()) {
                        let (line, _) = key_pair.as_span().start_pos().line_col();
                        diags.push(KvDiagnostic {
                            severity: KvSeverity::Error,
                            code: "KV3_DUPLICATE_KEY",
                            line,
                            message: format!("Duplicate member '{key_name}' in KV3 object"),
                        });
                    }
                }
            }
        }
    }
    for child in pair.clone().into_inner() {
        check_kv3_duplicates(&child, diags);
    }
}

pub fn check_pipe_enum(
    key: &str,
    val: &str,
    line: usize,
    allowed: &[String],
    diags: &mut Vec<KvDiagnostic>,
) {
    for part in val.split('|') {
        let tok = part.trim();
        if tok.is_empty() {
            continue;
        }
        if !allowed.iter().any(|a| a == tok) {
            diags.push(KvDiagnostic {
                severity: KvSeverity::Error,
                code: "DOTA_KV_INVALID_ENUM",
                line,
                message: format!("Unknown enum value '{tok}' for `{key}`"),
            });
        }
    }
}

pub fn check_dota_kv_semantics(
    pair: &pest::iterators::Pair<'_, Rule>,
    spec: &KvSpec,
    diags: &mut Vec<KvDiagnostic>,
) {
    if pair.as_rule() == Rule::kv1_entry {
        let mut inner = pair.clone().into_inner();
        if let (Some(k_pair), Some(v_pair)) = (inner.next(), inner.next()) {
            if v_pair.as_rule() == Rule::kv1_token {
                let key = unquote_kv_token(k_pair.as_str());
                let val = unquote_kv_token(v_pair.as_str());
                let (line, _) = v_pair.as_span().start_pos().line_col();
                if let Some(allowed) = spec.kv_key_enums.get(key) {
                    check_pipe_enum(key, val, line, allowed, diags);
                }
            }
        }
    }
    for child in pair.clone().into_inner() {
        check_dota_kv_semantics(&child, spec, diags);
    }
}

pub fn check_kv3_types(
    pair: &pest::iterators::Pair<'_, Rule>,
    spec: &KvSpec,
    diags: &mut Vec<KvDiagnostic>,
) {
    if !spec.kv3_types.is_empty() && pair.as_rule() == Rule::kv3_specific_type {
        let t = pair.as_str().trim();
        if !spec.kv3_types.contains(t) {
            let (line, _) = pair.as_span().start_pos().line_col();
            diags.push(KvDiagnostic {
                severity: KvSeverity::Error,
                code: "KV3_UNKNOWN_TYPE",
                line,
                message: format!("Unknown KV3 type prefix '{t}' (not in spec)"),
            });
        }
    }
    for child in pair.clone().into_inner() {
        check_kv3_types(&child, spec, diags);
    }
}

pub fn is_dota_npc_kv_path(path: &Path) -> bool {
    let fname = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    fname.starts_with("npc_abilities")
        || fname.starts_with("npc_units")
        || fname.starts_with("npc_items")
        || fname.starts_with("npc_heroes")
}

pub fn validate_kv_str(
    text: &str,
    spec: &KvSpec,
    noheader_kv3: bool,
    check_dota_semantics: bool,
) -> Result<(KvFormatKind, usize), Vec<KvDiagnostic>> {
    let rule = if noheader_kv3 {
        Rule::kv3_noheader_document
    } else {
        Rule::kv_document
    };

    let pairs = KeyValuesPegParser::parse(rule, text).map_err(|e| {
        let line = match e.line_col {
            pest::error::LineColLocation::Pos((l, _))
            | pest::error::LineColLocation::Span((l, _), _) => l,
        };
        vec![KvDiagnostic {
            severity: KvSeverity::Error,
            code: "KV_SYNTAX_ERROR",
            line,
            message: format!("{e}"),
        }]
    })?;

    let mut detected = KvFormatKind::Kv1Text;
    let mut node_count = 0usize;
    let mut semantic_diags = Vec::new();

    for top in pairs {
        check_kv3_duplicates(&top, &mut semantic_diags);
        check_kv3_types(&top, spec, &mut semantic_diags);
        if check_dota_semantics {
            check_dota_kv_semantics(&top, spec, &mut semantic_diags);
        }
        for inner in top.into_inner() {
            if inner.as_rule() == Rule::kv3_document || inner.as_rule() == Rule::kv3_value {
                detected = KvFormatKind::Kv3Text;
            }
            node_count += inner.into_inner().count().max(1);
        }
    }

    if !semantic_diags.is_empty() {
        return Err(semantic_diags);
    }

    Ok((detected, node_count))
}
