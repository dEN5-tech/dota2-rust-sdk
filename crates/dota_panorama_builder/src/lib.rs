mod renderer;

use proc_macro::{TokenStream, TokenTree};
use proc_macro2::{Delimiter as Delim2, Spacing, TokenStream as TokenStream2, TokenTree as TokenTree2};
use quote::{format_ident, quote};

fn extract_js_source(tokens: TokenStream) -> Result<String, String> {
    let items: Vec<TokenTree> = tokens.into_iter().collect();
    if items.len() == 1 {
        if let TokenTree::Literal(lit) = &items[0] {
            let ts2: TokenStream2 = TokenStream::from(items[0].clone()).into();
            if let Ok(parsed) = syn_unquote_literal(&ts2.to_string()) {
                return Ok(parsed);
            }
            return Ok(lit.to_string());
        }
    }
    let ts: TokenStream = items.into_iter().collect();
    let ts2: TokenStream2 = ts.into();
    let unwrapped = unwrap_outer_brace(ts2);
    Ok(tokens_to_js(unwrapped))
}

fn unwrap_outer_brace(ts: TokenStream2) -> TokenStream2 {
    let mut iter = ts.clone().into_iter();
    if let (Some(TokenTree2::Group(g)), None) = (iter.next(), iter.next()) {
        if g.delimiter() == Delim2::Brace {
            return g.stream();
        }
    }
    ts
}

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

fn needs_space_between(prev: char, next: char) -> bool {
    if is_word_char(prev) && is_word_char(next) {
        return true;
    }
    matches!(prev, ',' | ':' | ';') && next != ')' && next != ']' && next != '}'
}

fn render_js_tokens(ts: TokenStream2, out: &mut String, indent: usize, in_paren: bool) {
    let mut prev_joint = false;
    let mut prev_punct: Option<char> = None;

    for tt in ts {
        match tt {
            TokenTree2::Group(g) => {
                let (open, close) = match g.delimiter() {
                    Delim2::Parenthesis => ('(', ')'),
                    Delim2::Bracket => ('[', ']'),
                    Delim2::Brace => ('{', '}'),
                    Delim2::None => {
                        render_js_tokens(g.stream(), out, indent, in_paren);
                        prev_joint = false;
                        prev_punct = None;
                        continue;
                    }
                };
                if open == '{' {
                    if !out.is_empty() && !out.ends_with('\n') && !out.ends_with(' ') && !out.ends_with('(') && !out.ends_with('[') {
                        out.push(' ');
                    }
                    out.push('{');
                    let inner = g.stream();
                    if inner.is_empty() {
                        out.push('}');
                    } else {
                        out.push('\n');
                        for _ in 0..(indent + 1) {
                            out.push('\t');
                        }
                        render_js_tokens(inner, out, indent + 1, false);
                        while out.ends_with('\t') {
                            out.pop();
                        }
                        if !out.ends_with('\n') {
                            out.push('\n');
                        }
                        for _ in 0..indent {
                            out.push('\t');
                        }
                        out.push('}');
                    }
                } else {
                    if let Some(last) = out.chars().last() {
                        if open == '(' && matches!(last, 'f' | 'r' | 'e' | 'h') && (out.ends_with("if") || out.ends_with("for") || out.ends_with("while") || out.ends_with("catch")) {
                            out.push(' ');
                        }
                    }
                    out.push(open);
                    render_js_tokens(g.stream(), out, indent, open == '(');
                    out.push(close);
                }
                prev_joint = false;
                prev_punct = Some(close);
            }
            TokenTree2::Punct(p) => {
                let ch = p.as_char();
                if prev_joint {
                    out.push(ch);
                } else if (ch == '+' && out.ends_with(" + ")) || (ch == '-' && out.ends_with(" - ")) {
                    // Collapse Rust's split `+ +` / `- -` into JS `++` / `--`
                    let before_len = out.len() - 3;
                    if out[..before_len].chars().last().is_some_and(|c| is_word_char(c) || matches!(c, ')' | ']')) {
                        out.truncate(before_len);
                        out.push(ch);
                        out.push(ch);
                    } else {
                        out.push(ch);
                    }
                } else if ch == '=' && (out.ends_with("== ") || out.ends_with("!= ")) {
                    // Collapse Rust's split `==` + `=` into JS `===` and `!=` + `=` into `!==`
                    out.pop();
                    out.push('=');
                } else {
                    if let Some(last) = out.chars().last() {
                        let binary_or_bang = matches!(ch, '=' | '+' | '-' | '*' | '/' | '%' | '<' | '>' | '&' | '|' | '?' | '!');
                        let after_open = matches!(last, '(' | '[' | '.' | '!' | '\n' | '\t' | ' ');
                        if binary_or_bang
                            && !after_open
                            && (is_word_char(last) || matches!(last, ')' | ']' | '"' | '\''))
                        {
                            out.push(' ');
                        }
                    }
                    out.push(ch);
                }

                if ch == ';' && !in_paren {
                    out.push('\n');
                    for _ in 0..indent {
                        out.push('\t');
                    }
                } else if p.spacing() == Spacing::Alone {
                    let is_unary_minus = ch == '-' && out[..out.len() - 1].trim_end().ends_with(|c: char| {
                        matches!(c, '=' | '(' | '[' | ',' | ':' | '?' | '+' | '-' | '*' | '/' | '%' | '<' | '>' | '&' | '|' | '!')
                    });
                    let is_inc_dec = matches!(ch, '+' | '-') && prev_punct == Some(ch);
                    if !is_unary_minus && !is_inc_dec && matches!(ch, ',' | ':' | '?' | '=' | '+' | '-' | '*' | '/' | '%' | '<' | '>' | '&' | '|') {
                        out.push(' ');
                    }
                }

                prev_joint = p.spacing() == Spacing::Joint;
                prev_punct = Some(ch);
            }
            TokenTree2::Ident(id) => {
                let s = id.to_string();
                if let (Some(prev), Some(first)) = (out.chars().last(), s.chars().next()) {
                    if needs_space_between(prev, first)
                        || (matches!(prev, '=' | '+' | '-' | '*' | '/' | '%' | '<' | '>' | '&' | '|' | '?')
                            && prev_punct != Some('!'))
                    {
                        if !out.ends_with(' ') && !out.ends_with('\n') && !out.ends_with('\t') && !out.ends_with('.') && !out.ends_with('$') {
                            out.push(' ');
                        }
                    }
                }
                out.push_str(&s);
                prev_joint = false;
                prev_punct = None;
            }
            TokenTree2::Literal(lit) => {
                let s = lit.to_string();
                if let (Some(prev), Some(first)) = (out.chars().last(), s.chars().next()) {
                    if needs_space_between(prev, first) {
                        out.push(' ');
                    }
                }
                out.push_str(&s);
                prev_joint = false;
                prev_punct = None;
            }
        }
    }
}

fn tokens_to_js(ts: TokenStream2) -> String {
    let mut out = String::new();
    render_js_tokens(ts, &mut out, 0, false);
    // Clean up spacing around `else`, `===`, `!==`, `>=`, `<=`, `&&`, `||`, `=>`, `++`, `--`
    out.trim().to_string()
}

fn syn_unquote_literal(raw: &str) -> Result<String, ()> {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix('r') {
        let hashes = rest.bytes().take_while(|&b| b == b'#').count();
        let body = &rest[hashes..];
        if body.starts_with('"') && body.len() >= 2 + hashes {
            let end_ok = body.ends_with(&format!("\"{}", "#".repeat(hashes)));
            if end_ok {
                return Ok(body[1..body.len() - 1 - hashes].to_string());
            }
        }
    }
    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
        return Ok(s[1..s.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\n", "\n")
            .replace("\\t", "\t")
            .replace("\\\\", "\\"));
    }
    Err(())
}

/// Inline Panorama JS macro (inspired by `embed_js`): emits `pub const PANORAMA_JS: &str = ...;`.
#[proc_macro]
pub fn panorama_js(input: TokenStream) -> TokenStream {
    match extract_js_source(input) {
        Ok(js) => {
            let const_name = format_ident!("PANORAMA_JS");
            quote! {
                pub const #const_name: &str = #js;
            }
            .into()
        }
        Err(message) => quote! { compile_error!(#message); }.into(),
    }
}

/// Inline Panorama JS macro that emits `PANORAMA_JS` and writes `$DOTA_PANORAMA_CONTENT_DIR/<rel_path>`.
#[proc_macro]
pub fn panorama_js_file(input: TokenStream) -> TokenStream {
    let mut iter = input.into_iter();
    let rel_path = match iter.next() {
        Some(TokenTree::Literal(lit)) => lit.to_string().trim().trim_matches('"').to_string(),
        _ => {
            return quote! { compile_error!("expected relative js path string literal as first argument"); }.into();
        }
    };
    match iter.next() {
        Some(TokenTree::Punct(p)) if p.as_char() == ',' => {}
        _ => {
            return quote! { compile_error!("expected `,` after relative js path"); }.into();
        }
    }
    let rest: TokenStream = iter.collect();
    match extract_js_source(rest) {
        Ok(js) => {
            if let Ok(base_dir) = std::env::var("DOTA_PANORAMA_CONTENT_DIR") {
                let target = std::path::Path::new(&base_dir).join(&rel_path);
                if let Some(parent) = target.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(target, &js);
            }
            let const_name = format_ident!("PANORAMA_JS");
            quote! {
                pub const #const_name: &str = #js;
            }
            .into()
        }
        Err(message) => quote! { compile_error!(#message); }.into(),
    }
}

/// Proc-macro entry point generating a `PANORAMA_LAYOUT_XML` constant from RSX syntax.
#[proc_macro]
pub fn panorama_layout(input: TokenStream) -> TokenStream {
    let tokens2: proc_macro2::TokenStream = input.into();
    match renderer::build_panorama_layout(tokens2) {
        Ok(xml_string) => {
            let const_name = format_ident!("PANORAMA_LAYOUT_XML");
            quote! {
                pub const #const_name: &str = #xml_string;
            }
            .into()
        }
        Err(message) => quote! {
            compile_error!(#message);
        }
        .into(),
    }
}

/// Proc-macro generating `PANORAMA_LAYOUT_XML` and writing it to `$DOTA_PANORAMA_CONTENT_DIR/<rel_path>` when set.
/// Usage: `panorama_layout_file!("layout/custom_game/poe_move.xml", <Panel ... />)`
#[proc_macro]
pub fn panorama_layout_file(input: TokenStream) -> TokenStream {
    let mut iter = input.into_iter();
    let rel_path = match iter.next() {
        Some(TokenTree::Literal(lit)) => {
            let raw = lit.to_string();
            raw.trim().trim_matches('"').to_string()
        }
        _ => {
            return quote! { compile_error!("expected relative xml path string literal as first argument"); }.into();
        }
    };
    match iter.next() {
        Some(TokenTree::Punct(p)) if p.as_char() == ',' => {}
        _ => {
            return quote! { compile_error!("expected `,` after relative xml path"); }.into();
        }
    }
    let rest: TokenStream = iter.collect();
    let tokens2: proc_macro2::TokenStream = rest.into();
    match renderer::build_panorama_layout(tokens2) {
        Ok(xml_string) => {
            if let Ok(base_dir) = std::env::var("DOTA_PANORAMA_CONTENT_DIR") {
                let target = std::path::Path::new(&base_dir).join(&rel_path);
                if let Some(parent) = target.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(target, &xml_string);
            }
            let const_name = format_ident!("PANORAMA_LAYOUT_XML");
            quote! {
                pub const #const_name: &str = #xml_string;
            }
            .into()
        }
        Err(message) => quote! {
            compile_error!(#message);
        }
        .into(),
    }
}

#[cfg(test)]
mod js_tests {
    use super::tokens_to_js;
    use quote::quote;

    #[test]
    fn renders_inline_js_operators_and_calls() {
        let ts = quote! {
            (function () {
                var x = -1;
                if (x !== undefined && x === -1) {
                    var btn = $("#TalentToggleLabel");
                    for (var i = 0; i < 3; i++) {
                        $.Msg("val: " + (i / 10.0));
                    }
                }
            })();
        };
        let js = tokens_to_js(ts);
        assert!(js.contains("x !== undefined"), "got: {js}");
        assert!(js.contains("x === -1"), "got: {js}");
        assert!(js.contains("$(\"#TalentToggleLabel\")"), "got: {js}");
        assert!(js.contains("$.Msg("), "got: {js}");
        assert!(js.contains("i++"), "got: {js}");
        assert!(js.contains("i / 10.0"), "got: {js}");
    }
}
