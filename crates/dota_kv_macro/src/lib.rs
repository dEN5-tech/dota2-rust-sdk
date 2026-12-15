use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use dota_kv_core::dsl::{extract_kv1_entries, tokens_to_kv1, tokens_to_kv3};
use dota_kv_core::{
    decode_kv_text_bytes, is_dota_npc_kv_path, validate_kv_str, KvDiagnostic, KvFormatKind, KvSpec,
};
use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, LitStr, Token};

struct KvBinding {
    name: Ident,
    expr: Expr,
}

enum KvBody {
    Lit(LitStr),
    Tokens(proc_macro2::TokenStream),
}

struct KvMacroInput {
    target_type: Option<Ident>,
    spec_path: Option<LitStr>,
    bindings: Vec<KvBinding>,
    body: KvBody,
}

impl Parse for KvMacroInput {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut target_type = None;
        let mut spec_path = None;
        let mut bindings = Vec::new();

        if input.peek(Token![<]) {
            let _lt: Token![<] = input.parse()?;
            let ty_ident: Ident = input.parse()?;
            let _gt: Token![>] = input.parse()?;
            if input.peek(Token![,]) {
                let _comma: Token![,] = input.parse()?;
            }
            target_type = Some(ty_ident);
        }

        loop {
            if input.peek(LitStr)
                && !input.peek2(syn::token::Brace)
                && !input.peek2(LitStr)
                && !input.peek2(Ident)
            {
                let template: LitStr = input.parse()?;
                if input.is_empty() {
                    return Ok(Self {
                        target_type,
                        spec_path,
                        bindings,
                        body: KvBody::Lit(template),
                    });
                }
                return Err(input.error("unexpected tokens after KV template literal"));
            }

            if input.peek(Ident) && input.peek2(Token![:]) {
                let fork = input.fork();
                let name: Ident = fork.parse()?;
                let _colon: Token![:] = fork.parse()?;
                if name == "spec" && fork.peek(LitStr) && spec_path.is_none() {
                    let lit: LitStr = fork.parse()?;
                    if fork.peek(Token![,]) {
                        let _comma: Token![,] = fork.parse()?;
                        spec_path = Some(lit);
                        syn::parse::discouraged::Speculative::advance_to(input, &fork);
                        continue;
                    }
                }
                if let Ok(expr) = fork.parse::<Expr>() {
                    if fork.peek(Token![,]) {
                        let _comma: Token![,] = fork.parse()?;
                        bindings.push(KvBinding { name, expr });
                        syn::parse::discouraged::Speculative::advance_to(input, &fork);
                        continue;
                    }
                }
            }

            let rest: proc_macro2::TokenStream = input.parse()?;
            if rest.is_empty() {
                return Err(syn::Error::new(
                    Span::call_site(),
                    "expected KV string literal or token-stream DSL body",
                ));
            }
            return Ok(Self {
                target_type,
                spec_path,
                bindings,
                body: KvBody::Tokens(rest),
            });
        }
    }
}

struct KvFileInput {
    spec_path: Option<LitStr>,
    file_path: LitStr,
}

impl Parse for KvFileInput {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut spec_path = None;
        if input.peek(Ident) && input.peek2(Token![:]) {
            let name: Ident = input.parse()?;
            if name != "spec" {
                return Err(syn::Error::new_spanned(name, "expected `spec:`"));
            }
            let _colon: Token![:] = input.parse()?;
            spec_path = Some(input.parse()?);
            let _comma: Token![,] = input.parse()?;
        }
        let file_path: LitStr = input.parse()?;
        if !input.is_empty() {
            return Err(input.error("unexpected tokens after file path"));
        }
        Ok(Self {
            spec_path,
            file_path,
        })
    }
}

fn resolve_manifest_path(rel_or_abs: &str) -> PathBuf {
    let p = Path::new(rel_or_abs);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
        Path::new(&manifest_dir).join(p)
    }
}

fn load_spec(spec_path: &Option<LitStr>) -> Result<KvSpec, syn::Error> {
    match spec_path {
        Some(lit) => {
            let resolved = resolve_manifest_path(&lit.value());
            KvSpec::load_from_path(&resolved).map_err(|e| {
                syn::Error::new(
                    lit.span(),
                    format!("Failed to load KV spec `{}`: {e}", resolved.display()),
                )
            })
        }
        None => KvSpec::builtin()
            .map_err(|e| syn::Error::new(Span::call_site(), format!("Builtin KV spec error: {e}"))),
    }
}

fn format_diags_error(span: Span, label: &str, diags: &[KvDiagnostic]) -> syn::Error {
    let mut msg = format!("{label} validation failed:\n");
    for d in diags {
        msg.push_str(&format!("  line {} [{}]: {}\n", d.line, d.code, d.message));
    }
    syn::Error::new(span, msg)
}

fn to_snake_ident(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_underscore = false;
    for (idx, ch) in raw.chars().enumerate() {
        if ch.is_ascii_alphanumeric() {
            if ch.is_ascii_uppercase() && idx > 0 && !prev_underscore {
                let prev = raw.chars().nth(idx - 1).unwrap_or('_');
                if prev.is_ascii_lowercase() || prev.is_ascii_digit() {
                    out.push('_');
                }
            }
            out.push(ch.to_ascii_lowercase());
            prev_underscore = false;
        } else if !prev_underscore && !out.is_empty() {
            out.push('_');
            prev_underscore = true;
        }
    }
    if out.is_empty() || out.chars().next().unwrap().is_ascii_digit() {
        out = format!("k_{out}");
    }
    out
}

fn sanitize_ident(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() || out.chars().next().unwrap().is_ascii_digit() {
        out = format!("e_{out}");
    }
    out
}

fn generate_typed_kv1_impl(target_ty: &Ident, raw_kv: &str) -> proc_macro2::TokenStream {
    let entries = extract_kv1_entries(raw_kv);
    let raw_lit = LitStr::new(raw_kv, target_ty.span());

    let mut struct_defs = Vec::new();
    let mut assoc_consts = Vec::new();
    let mut entry_ids = Vec::new();
    let mut match_arms = Vec::new();

    for entry in &entries {
        let entry_name = &entry.name;
        entry_ids.push(LitStr::new(entry_name, target_ty.span()));

        let struct_ident = format_ident!("{}__entry_{}", target_ty, sanitize_ident(entry_name));
        let const_ident = format_ident!("{}", sanitize_ident(&entry_name.to_ascii_uppercase()));

        let mut field_defs = Vec::new();
        let mut field_inits = Vec::new();
        let mut key_arms = Vec::new();
        let mut seen_fields = HashSet::new();

        for (k, v) in &entry.fields {
            let snake = to_snake_ident(k);
            if !seen_fields.insert(snake.clone()) {
                continue;
            }
            let f_ident = format_ident!("{snake}");
            let v_lit = LitStr::new(v, target_ty.span());
            let k_lit = LitStr::new(k, target_ty.span());

            field_defs.push(quote!(pub #f_ident: &'static str));
            field_inits.push(quote!(#f_ident: #v_lit));
            key_arms.push(quote!(#k_lit => ::core::option::Option::Some(#v_lit)));
        }

        let id_lit = LitStr::new(entry_name, target_ty.span());
        struct_defs.push(quote! {
            #[allow(dead_code, non_camel_case_types, non_snake_case)]
            #[derive(Copy, Clone, Debug)]
            pub struct #struct_ident {
                pub id: &'static str,
                #(#field_defs,)*
            }
        });

        assoc_consts.push(quote! {
            #[allow(dead_code, non_upper_case_globals)]
            pub const #const_ident: #struct_ident = #struct_ident {
                id: #id_lit,
                #(#field_inits,)*
            };
        });

        match_arms.push(quote! {
            #id_lit => match key {
                #(#key_arms,)*
                _ => ::core::option::Option::None,
            }
        });
    }

    quote! {
        #(#struct_defs)*

        impl #target_ty {
            #[allow(dead_code)]
            pub const RAW: &'static str = #raw_lit;

            #[allow(dead_code)]
            pub const IDS: &'static [&'static str] = &[#(#entry_ids),*];

            #(#assoc_consts)*

            #[allow(dead_code)]
            pub fn get_field(entry: &str, key: &str) -> ::core::option::Option<&'static str> {
                match entry {
                    #(#match_arms,)*
                    _ => ::core::option::Option::None,
                }
            }
        }
    }
}

fn prepare_template_for_validation(raw: &str, has_bindings: bool) -> (String, String) {
    if !has_bindings {
        return (raw.to_string(), raw.to_string());
    }
    let mut for_pest = String::with_capacity(raw.len());
    let mut for_fmt = String::with_capacity(raw.len());
    let chars: Vec<char> = raw.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '{' {
            if i + 1 < chars.len() && chars[i + 1] == '{' {
                for_pest.push('{');
                for_fmt.push_str("{{");
                i += 2;
                continue;
            }
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == '}') {
                let inner: String = chars[i + 1..i + 1 + end].iter().collect();
                let ident_trimmed = inner.trim();
                if !ident_trimmed.is_empty()
                    && ident_trimmed
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    for_pest.push('0');
                    for_fmt.push('{');
                    for_fmt.push_str(ident_trimmed);
                    for_fmt.push('}');
                    i += end + 2;
                    continue;
                }
            }
            for_pest.push('{');
            for_fmt.push_str("{{");
            i += 1;
        } else if chars[i] == '}' {
            if i + 1 < chars.len() && chars[i + 1] == '}' {
                for_pest.push('}');
                for_fmt.push_str("}}");
                i += 2;
                continue;
            }
            for_pest.push('}');
            for_fmt.push_str("}}");
            i += 1;
        } else {
            for_pest.push(chars[i]);
            for_fmt.push(chars[i]);
            i += 1;
        }
    }
    (for_pest, for_fmt)
}

fn expand_kv_macro(
    input: TokenStream,
    want_kv3: bool,
    noheader_kv3: bool,
    check_dota_semantics: bool,
) -> TokenStream {
    let parsed = syn::parse_macro_input!(input as KvMacroInput);
    let spec = match load_spec(&parsed.spec_path) {
        Ok(s) => s,
        Err(e) => return e.to_compile_error().into(),
    };

    let (raw, err_span) = match parsed.body {
        KvBody::Lit(lit) => (lit.value(), lit.span()),
        KvBody::Tokens(ts) => {
            if !parsed.bindings.is_empty() {
                return syn::Error::new(
                    Span::call_site(),
                    "`name: expr,` bindings are only used with string template literals",
                )
                .to_compile_error()
                .into();
            }
            let rendered = if want_kv3 {
                tokens_to_kv3(ts, !noheader_kv3)
            } else {
                tokens_to_kv1(ts)
            };
            match rendered {
                Ok(s) => (s, Span::call_site()),
                Err(e) => {
                    return syn::Error::new(Span::call_site(), format!("KV DSL syntax error: {e}"))
                        .to_compile_error()
                        .into();
                }
            }
        }
    };

    let has_bindings = !parsed.bindings.is_empty();
    let (for_pest, for_fmt) = prepare_template_for_validation(&raw, has_bindings);

    match validate_kv_str(&for_pest, &spec, noheader_kv3, check_dota_semantics) {
        Ok((kind, _)) => {
            let is_kv3 = matches!(kind, KvFormatKind::Kv3Text | KvFormatKind::Kv3Binary);
            if want_kv3 != is_kv3 {
                let msg = if want_kv3 {
                    "Expected KV3 document, but parsed as KV1"
                } else {
                    "Expected KV1 document, but parsed as KV3"
                };
                return syn::Error::new(err_span, msg).to_compile_error().into();
            }
        }
        Err(diags) => {
            return format_diags_error(err_span, "KV", &diags)
                .to_compile_error()
                .into();
        }
    }

    if let Some(target_ty) = &parsed.target_type {
        if want_kv3 || has_bindings {
            return syn::Error::new(
                target_ty.span(),
                "`<Type>` typed codegen is currently supported for static KV1 (`kv1!` / `kv1_npc!`)",
            )
            .to_compile_error()
            .into();
        }
        return generate_typed_kv1_impl(target_ty, &raw).into();
    }

    if !has_bindings {
        let lit = LitStr::new(&raw, err_span);
        return quote!(#lit).into();
    }

    let fmt_lit = LitStr::new(&for_fmt, err_span);
    let binding_defs = parsed.bindings.iter().map(|b| {
        let name = &b.name;
        let expr = &b.expr;
        quote!(let #name = #expr;)
    });
    quote!({
        #(#binding_defs)*
        ::alloc::format!(#fmt_lit)
    })
    .into()
}

/// Compile-time validated KV1 DSL (or `<Type>` typed bindings generator).
#[proc_macro]
pub fn kv1(input: TokenStream) -> TokenStream {
    expand_kv_macro(input, false, false, false)
}

/// Compile-time validated Dota 2 NPC/Ability/Unit/Item KV1 DSL with semantic enum checking
/// against `KvSpec` (builtin or via `spec: "path",`), plus optional `<Type>` typed codegen.
#[proc_macro]
pub fn kv1_npc(input: TokenStream) -> TokenStream {
    expand_kv_macro(input, false, false, true)
}

/// Compile-time validated KV3 DSL (auto-prepends standard KV3 header when omitted).
#[proc_macro]
pub fn kv3(input: TokenStream) -> TokenStream {
    expand_kv_macro(input, true, false, false)
}

/// Compile-time validated headerless KV3 DSL.
#[proc_macro]
pub fn kv3_noheader(input: TokenStream) -> TokenStream {
    expand_kv_macro(input, true, true, false)
}

/// Reads and validates a KV1/KV3 file at compile time (relative to `CARGO_MANIFEST_DIR`)
/// and embeds it as `&'static str`. Automatically runs Dota enum checks on `npc_*.txt`.
#[proc_macro]
pub fn kv_file(input: TokenStream) -> TokenStream {
    let parsed = syn::parse_macro_input!(input as KvFileInput);
    let spec = match load_spec(&parsed.spec_path) {
        Ok(s) => s,
        Err(e) => return e.to_compile_error().into(),
    };

    let resolved = resolve_manifest_path(&parsed.file_path.value());
    let raw = match fs::read(&resolved) {
        Ok(bytes) => bytes,
        Err(e) => {
            return syn::Error::new(
                parsed.file_path.span(),
                format!("Failed to read KV file `{}`: {e}", resolved.display()),
            )
            .to_compile_error()
            .into();
        }
    };
    let text = match decode_kv_text_bytes(&raw) {
        Ok(t) => t,
        Err(e) => {
            return syn::Error::new(
                parsed.file_path.span(),
                format!("Failed to decode KV file `{}`: {e}", resolved.display()),
            )
            .to_compile_error()
            .into();
        }
    };

    let check_dota = is_dota_npc_kv_path(&resolved);
    if let Err(diags) = validate_kv_str(&text, &spec, false, check_dota) {
        return format_diags_error(parsed.file_path.span(), &resolved.display().to_string(), &diags)
            .to_compile_error()
            .into();
    }

    let lit = LitStr::new(&text, parsed.file_path.span());
    quote!(#lit).into()
}
