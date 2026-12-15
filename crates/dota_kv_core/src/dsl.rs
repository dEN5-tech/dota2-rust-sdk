use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

pub const DEFAULT_KV3_HEADER: &str =
    "<!-- kv3 encoding:text:version{e21c7f3c-8a33-41c5-9977-a76d3a32aa0d} format:generic:version{7412167c-06e9-4698-aff2-e63eb59037e7} -->";

fn format_atom(tt: &TokenTree) -> String {
    match tt {
        TokenTree::Literal(lit) => lit.to_string(),
        TokenTree::Ident(id) => id.to_string(),
        TokenTree::Punct(p) => p.as_char().to_string(),
        TokenTree::Group(_) => String::new(),
    }
}

fn quote_if_needed(s: &str) -> String {
    if s.starts_with('"') && s.ends_with('"') {
        s.to_string()
    } else {
        format!("\"{s}\"")
    }
}

fn collect_kv1_value_token(tokens: &[TokenTree], idx: &mut usize) -> Option<String> {
    if *idx >= tokens.len() {
        return None;
    }
    // Handle signed numbers like `-10` or `+3.5`
    if let TokenTree::Punct(p) = &tokens[*idx] {
        if (p.as_char() == '-' || p.as_char() == '+') && *idx + 1 < tokens.len() {
            if let TokenTree::Literal(lit) = &tokens[*idx + 1] {
                *idx += 2;
                return Some(format!("\"{}{}\"", p.as_char(), lit));
            }
        }
    }
    match &tokens[*idx] {
        TokenTree::Literal(lit) => {
            *idx += 1;
            Some(quote_if_needed(&lit.to_string()))
        }
        TokenTree::Ident(id) => {
            *idx += 1;
            Some(quote_if_needed(&id.to_string()))
        }
        _ => None,
    }
}

fn format_cond_group(group: &proc_macro2::Group) -> String {
    let mut inner = String::new();
    for tt in group.stream() {
        match tt {
            TokenTree::Punct(p) => {
                inner.push(p.as_char());
            }
            TokenTree::Ident(id) => {
                if inner.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
                    inner.push(' ');
                }
                inner.push_str(&id.to_string());
            }
            TokenTree::Literal(l) => inner.push_str(&l.to_string()),
            TokenTree::Group(g) if g.delimiter() == Delimiter::Parenthesis => {
                inner.push('(');
                inner.push_str(&format_cond_group(&g));
                inner.push(')');
            }
            _ => {}
        }
    }
    format!("[{inner}]")
}

fn emit_kv1_block(stream: TokenStream, indent: usize, out: &mut String) -> Result<(), String> {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let pad = "\t".repeat(indent);
    let mut i = 0;

    while i < tokens.len() {
        // Optional `#base "..."` or `#include "..."`
        if let TokenTree::Punct(p) = &tokens[i] {
            if p.as_char() == '#' && i + 2 < tokens.len() {
                if let (TokenTree::Ident(dir), TokenTree::Literal(path_lit)) =
                    (&tokens[i + 1], &tokens[i + 2])
                {
                    out.push_str(&format!("{pad}#{dir} {path_lit}\n"));
                    i += 3;
                    continue;
                }
            }
        }

        let key = match &tokens[i] {
            TokenTree::Literal(lit) => {
                i += 1;
                quote_if_needed(&lit.to_string())
            }
            TokenTree::Ident(id) => {
                i += 1;
                quote_if_needed(&id.to_string())
            }
            TokenTree::Punct(p) if p.as_char() == ';' || p.as_char() == ',' => {
                i += 1;
                continue;
            }
            other => {
                return Err(format!("Unexpected token in KV1 key position: `{other}`"));
            }
        };

        if i >= tokens.len() {
            return Err(format!("Expected value or `{{ ... }}` block after key {key}"));
        }

        // Optional `:` between key and value in Rust DSL
        if let TokenTree::Punct(p) = &tokens[i] {
            if p.as_char() == ':' {
                i += 1;
            }
        }

        if i < tokens.len() {
            if let TokenTree::Group(g) = &tokens[i] {
                if g.delimiter() == Delimiter::Brace {
                    i += 1;
                    let mut cond_suffix = String::new();
                    if i < tokens.len() {
                        if let TokenTree::Group(cg) = &tokens[i] {
                            if cg.delimiter() == Delimiter::Bracket {
                                cond_suffix = format!(" {}", format_cond_group(cg));
                                i += 1;
                            }
                        }
                    }
                    out.push_str(&format!("{pad}{key}{cond_suffix}\n{pad}{{\n"));
                    emit_kv1_block(g.stream(), indent + 1, out)?;
                    out.push_str(&format!("{pad}}}\n"));
                    continue;
                }
            }
        }

        let val = collect_kv1_value_token(&tokens, &mut i)
            .ok_or_else(|| format!("Expected KV1 value after key {key}"))?;

        let mut cond_suffix = String::new();
        if i < tokens.len() {
            if let TokenTree::Group(cg) = &tokens[i] {
                if cg.delimiter() == Delimiter::Bracket {
                    cond_suffix = format!(" {}", format_cond_group(cg));
                    i += 1;
                }
            }
        }
        out.push_str(&format!("{pad}{key}\t\t{val}{cond_suffix}\n"));
    }

    Ok(())
}

/// Converts a token-stream KV1 DSL into canonical KV1 text.
pub fn tokens_to_kv1(stream: TokenStream) -> Result<String, String> {
    let mut out = String::new();
    emit_kv1_block(stream, 0, &mut out)?;
    Ok(out)
}

fn render_kv3_stream(stream: TokenStream, indent: usize, out: &mut String) {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let pad = "    ".repeat(indent);
    let mut i = 0;

    while i < tokens.len() {
        match &tokens[i] {
            TokenTree::Group(g) => {
                match g.delimiter() {
                    Delimiter::Brace => {
                        out.push_str("{\n");
                        let inner_pad = "    ".repeat(indent + 1);
                        out.push_str(&inner_pad);
                        render_kv3_stream(g.stream(), indent + 1, out);
                        if !out.ends_with('\n') {
                            out.push('\n');
                        }
                        out.push_str(&format!("{pad}}}"));
                    }
                    Delimiter::Bracket => {
                        out.push_str("[ ");
                        render_kv3_stream(g.stream(), indent + 1, out);
                        out.push_str(" ]");
                    }
                    Delimiter::Parenthesis => {
                        out.push('(');
                        render_kv3_stream(g.stream(), indent + 1, out);
                        out.push(')');
                    }
                    Delimiter::None => {
                        render_kv3_stream(g.stream(), indent, out);
                    }
                }
            }
            TokenTree::Punct(p) => {
                let ch = p.as_char();
                match ch {
                    '=' => out.push_str(" = "),
                    ',' => {
                        out.push_str(",\n");
                        out.push_str(&pad);
                    }
                    ':' => out.push(':'),
                    '#' => {
                        if i + 1 < tokens.len() {
                            if let TokenTree::Group(bg) = &tokens[i + 1] {
                                if bg.delimiter() == Delimiter::Bracket {
                                    out.push_str("#[ ");
                                    let hex_parts: Vec<String> =
                                        bg.stream().into_iter().map(|t| format_atom(&t)).collect();
                                    out.push_str(&hex_parts.join(" "));
                                    out.push_str(" ]");
                                    i += 2;
                                    continue;
                                }
                            }
                        }
                        out.push('#');
                    }
                    _ => {
                        out.push(ch);
                        if p.spacing() == Spacing::Alone && ch != '-' && ch != '+' {
                            out.push(' ');
                        }
                    }
                }
            }
            TokenTree::Ident(id) => {
                if out.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '"') {
                    out.push(' ');
                }
                out.push_str(&id.to_string());
            }
            TokenTree::Literal(lit) => {
                if out.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
                    out.push(' ');
                }
                out.push_str(&lit.to_string());
            }
        }
        i += 1;
    }
}

/// Converts a token-stream KV3 DSL into canonical KV3 text.
pub fn tokens_to_kv3(stream: TokenStream, add_default_header: bool) -> Result<String, String> {
    let mut body = String::new();
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    if tokens.is_empty() {
        return Err("Empty KV3 macro body".to_string());
    }

    // If top-level is already a `{ ... }` group, render it; otherwise wrap key-values in `{ ... }`.
    if tokens.len() == 1 {
        if let TokenTree::Group(g) = &tokens[0] {
            if g.delimiter() == Delimiter::Brace {
                render_kv3_stream(tokens.into_iter().collect(), 0, &mut body);
            } else {
                body.push_str("{\n    ");
                render_kv3_stream(tokens.into_iter().collect(), 1, &mut body);
                body.push_str("\n}");
            }
        } else {
            body.push_str("{\n    ");
            render_kv3_stream(tokens.into_iter().collect(), 1, &mut body);
            body.push_str("\n}");
        }
    } else {
        body.push_str("{\n    ");
        render_kv3_stream(tokens.into_iter().collect(), 1, &mut body);
        body.push_str("\n}");
    }

    if add_default_header {
        Ok(format!("{DEFAULT_KV3_HEADER}\n{body}\n"))
    } else {
        Ok(format!("{body}\n"))
    }
}


#[derive(Debug, Clone)]
pub struct Kv1ExtractedEntry {
    pub name: String,
    pub fields: Vec<(String, String)>,
}

/// Extracts top-level child entries (e.g. units under `"DOTAUnits"` or abilities under `"DOTAAbilities"`)
/// and their scalar `(key, value)` pairs from a validated KV1 document.
pub fn extract_kv1_entries(kv_text: &str) -> Vec<Kv1ExtractedEntry> {
    use crate::{unquote_kv_token, KeyValuesPegParser, Rule};
    use pest::Parser;

    let mut result = Vec::new();
    let Ok(pairs) = KeyValuesPegParser::parse(Rule::kv1_document, kv_text) else {
        return result;
    };

    fn collect_scalars(pair: &pest::iterators::Pair<'_, Rule>, out: &mut Vec<(String, String)>) {
        if pair.as_rule() == Rule::kv1_entry {
            let mut inner = pair.clone().into_inner();
            if let (Some(k), Some(v)) = (inner.next(), inner.next()) {
                if v.as_rule() == Rule::kv1_token {
                    let key = unquote_kv_token(k.as_str()).to_string();
                    let val = unquote_kv_token(v.as_str()).to_string();
                    out.push((key, val));
                }
            }
            return;
        }
        for child in pair.clone().into_inner() {
            collect_scalars(&child, out);
        }
    }

    for top in pairs {
        for root_entry in top.into_inner() {
            if root_entry.as_rule() != Rule::kv1_entry {
                continue;
            }
            let mut r_inner = root_entry.into_inner();
            let _root_name = r_inner.next();
            if let Some(root_block) = r_inner.next() {
                if root_block.as_rule() == Rule::kv1_block {
                    for child_entry in root_block.into_inner() {
                        if child_entry.as_rule() != Rule::kv1_entry {
                            continue;
                        }
                        let mut c_inner = child_entry.into_inner();
                        if let (Some(name_pair), Some(body_pair)) = (c_inner.next(), c_inner.next()) {
                            if body_pair.as_rule() == Rule::kv1_block {
                                let name = unquote_kv_token(name_pair.as_str()).to_string();
                                let mut fields = Vec::new();
                                for sub in body_pair.into_inner() {
                                    collect_scalars(&sub, &mut fields);
                                }
                                result.push(Kv1ExtractedEntry { name, fields });
                            }
                        }
                    }
                }
            }
        }
    }

    result
}
