use proc_macro::{Delimiter, Group, TokenStream, TokenTree};

struct ModifierSpec {
    is_pub: bool,
    name: String,
    hidden: bool,
    debuff: bool,
    purgable: bool,
    texture: Option<String>,
    motion: String,
    states: Vec<(String, String)>,
    properties: Vec<(String, String, String)>,
}

fn unquote(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2 {
        trimmed[1..trimmed.len() - 1].to_string()
    } else {
        trimmed.to_string()
    }
}

fn parse_bool(tok: Option<&TokenTree>, field: &str) -> bool {
    match tok {
        Some(TokenTree::Ident(id)) if id.to_string() == "true" => true,
        Some(TokenTree::Ident(id)) if id.to_string() == "false" => false,
        other => panic!("expected bool for `{field}`, got `{other:?}`"),
    }
}

fn collect_until_comma(tokens: &[TokenTree], pos: &mut usize) -> String {
    let mut parts = Vec::new();
    while *pos < tokens.len() {
        if let TokenTree::Punct(p) = &tokens[*pos] {
            if p.as_char() == ',' {
                *pos += 1;
                break;
            }
        }
        parts.push(tokens[*pos].to_string());
        *pos += 1;
    }
    parts.join("")
}

fn parse_states(group: &Group) -> Vec<(String, String)> {
    let tokens: Vec<TokenTree> = group.stream().into_iter().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let key = match &tokens[i] {
            TokenTree::Ident(id) => id.to_string(),
            TokenTree::Punct(p) if p.as_char() == ',' => {
                i += 1;
                continue;
            }
            other => panic!("expected state ident, got `{other:?}`"),
        };
        i += 1;
        match tokens.get(i) {
            Some(TokenTree::Punct(p)) if p.as_char() == ':' => i += 1,
            other => panic!("expected `:` after state `{key}`, got `{other:?}`"),
        }
        let val = collect_until_comma(&tokens, &mut i);
        out.push((key, val));
    }
    out
}

fn parse_properties(group: &Group) -> Vec<(String, String, String)> {
    let tokens: Vec<TokenTree> = group.stream().into_iter().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let prop = match &tokens[i] {
            TokenTree::Ident(id) => id.to_string(),
            TokenTree::Punct(p) if p.as_char() == ',' => {
                i += 1;
                continue;
            }
            other => panic!("expected property ident, got `{other:?}`"),
        };
        i += 1;
        // expect `=>`
        match (tokens.get(i), tokens.get(i + 1)) {
            (Some(TokenTree::Punct(a)), Some(TokenTree::Punct(b)))
                if a.as_char() == '=' && b.as_char() == '>' =>
            {
                i += 2;
            }
            _ => panic!("expected `=>` after property `{prop}`"),
        }
        let method = match tokens.get(i) {
            Some(TokenTree::Ident(id)) => id.to_string(),
            other => panic!("expected Lua method name after `=>`, got `{other:?}`"),
        };
        i += 1;
        match tokens.get(i) {
            Some(TokenTree::Punct(p)) if p.as_char() == '=' => i += 1,
            other => panic!("expected `=` after method `{method}`, got `{other:?}`"),
        }
        let val = collect_until_comma(&tokens, &mut i);
        out.push((prop, method, val));
    }
    out
}

fn parse_spec(input: TokenStream) -> ModifierSpec {
    let tokens: Vec<TokenTree> = input.into_iter().collect();
    let mut i = 0;

    let mut is_pub = false;
    if let Some(TokenTree::Ident(id)) = tokens.get(i) {
        if id.to_string() == "pub" {
            is_pub = true;
            i += 1;
        }
    }

    match tokens.get(i) {
        Some(TokenTree::Ident(id)) if id.to_string() == "mod" => i += 1,
        other => panic!("expected `mod <modifier_name> {{ ... }}`, got `{other:?}`"),
    }

    let name = match tokens.get(i) {
        Some(TokenTree::Ident(id)) => id.to_string(),
        other => panic!("expected modifier identifier, got `{other:?}`"),
    };
    i += 1;

    let body = match tokens.get(i) {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => g,
        other => panic!("expected `{{ ... }}` body for modifier `{name}`, got `{other:?}`"),
    };

    let mut spec = ModifierSpec {
        is_pub,
        name,
        hidden: false,
        debuff: false,
        purgable: false,
        texture: None,
        motion: "None".to_string(),
        states: Vec::new(),
        properties: Vec::new(),
    };

    let body_tokens: Vec<TokenTree> = body.stream().into_iter().collect();
    let mut b = 0;
    while b < body_tokens.len() {
        let key = match &body_tokens[b] {
            TokenTree::Ident(id) => id.to_string(),
            TokenTree::Punct(p) if p.as_char() == ',' => {
                b += 1;
                continue;
            }
            other => panic!("unexpected token in modifier body: `{other:?}`"),
        };
        b += 1;
        match body_tokens.get(b) {
            Some(TokenTree::Punct(p)) if p.as_char() == ':' => b += 1,
            other => panic!("expected `:` after `{key}`, got `{other:?}`"),
        }
        match key.as_str() {
            "hidden" => {
                spec.hidden = parse_bool(body_tokens.get(b), "hidden");
                b += 1;
            }
            "debuff" => {
                spec.debuff = parse_bool(body_tokens.get(b), "debuff");
                b += 1;
            }
            "purgable" => {
                spec.purgable = parse_bool(body_tokens.get(b), "purgable");
                b += 1;
            }
            "texture" => {
                match body_tokens.get(b) {
                    Some(TokenTree::Literal(lit)) => spec.texture = Some(unquote(&lit.to_string())),
                    other => panic!("expected string literal for `texture`, got `{other:?}`"),
                }
                b += 1;
            }
            "states" => {
                match body_tokens.get(b) {
                    Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => {
                        spec.states = parse_states(g);
                    }
                    other => panic!("expected `{{ ... }}` for `states`, got `{other:?}`"),
                }
                b += 1;
            }
            "properties" => {
                match body_tokens.get(b) {
                    Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => {
                        spec.properties = parse_properties(g);
                    }
                    other => panic!("expected `{{ ... }}` for `properties`, got `{other:?}`"),
                }
                b += 1;
            }
            "motion" => {
                let m = match tokens.get(i) {
                    Some(TokenTree::Ident(id)) => id.to_string(),
                    other => panic!("expected motion ident (None|Horizontal|Vertical|Both), got `{other:?}`"),
                };
                i += 1;
                match m.as_str() {
                    "None" | "Horizontal" | "Vertical" | "Both" => spec.motion = m,
                    _ => panic!("invalid motion `{m}`, expected None|Horizontal|Vertical|Both"),
                }
            }
            other => panic!("unknown dota_modifier field `{other}`"),
        }
    }

    spec
}

fn generate_lua(spec: &ModifierSpec) -> String {
    let n = &spec.name;
    let mut lua = String::new();
    lua.push_str(&format!("{n} = class({{}})\n\n"));
    lua.push_str(&format!("function {n}:IsHidden()\n    return {}\nend\n\n", spec.hidden));
    lua.push_str(&format!("function {n}:IsDebuff()\n    return {}\nend\n\n", spec.debuff));
    lua.push_str(&format!("function {n}:IsPurgable()\n    return {}\nend\n\n", spec.purgable));

    if let Some(tex) = &spec.texture {
        lua.push_str(&format!("function {n}:GetTexture()\n    return \"{tex}\"\nend\n\n"));
    }

    if !spec.states.is_empty() {
        lua.push_str(&format!("function {n}:CheckState()\n    return {{\n"));
        for (k, v) in &spec.states {
            lua.push_str(&format!("        [{k}] = {v},\n"));
        }
        lua.push_str("    }\nend\n\n");
    }

    if !spec.properties.is_empty() {
        lua.push_str(&format!("function {n}:DeclareFunctions()\n    return {{\n"));
        for (prop, _, _) in &spec.properties {
            lua.push_str(&format!("        {prop},\n"));
        }
        lua.push_str("    }\nend\n\n");

        for (_, method, val) in &spec.properties {
            lua.push_str(&format!("function {n}:{method}()\n    return {val}\nend\n\n"));
        }
    }

    lua
}

/// Генерирует Rust-модуль для Dota 2 Lua-модификатора (`<name> = class({})`),
/// константу `LUA_SOURCE`, `NAME`, `SCRIPT_PATH`, а также хелперы `link()` и `apply()`.
#[proc_macro]
pub fn dota_modifier(input: TokenStream) -> TokenStream {
    let spec = parse_spec(input);
    let lua = generate_lua(&spec);
    let vis = if spec.is_pub { "pub " } else { "" };
    let n = &spec.name;
    let script_path = format!("modifiers/{n}");
    let lua_lit = format!("{lua:?}");

    if let Ok(dota_out) = std::env::var("DOTA_OUT") {
        let mod_dir = std::path::Path::new(&dota_out).join("modifiers");
        let _ = std::fs::create_dir_all(&mod_dir);
        let _ = std::fs::write(mod_dir.join(format!("{n}.lua")), &lua);
    }

    let mut enum_checks = String::new();
    for (st, _) in &spec.states {
        enum_checks.push_str(&format!("    const _CHECK_{st}: i32 = dota_enums::{st};
"));
    }
    for (prop, _, _) in &spec.properties {
        enum_checks.push_str(&format!("    const _CHECK_{prop}: i32 = dota_enums::{prop};
"));
    }

    let motion = &spec.motion;
    let motion_trait_impl = match motion.as_str() {
        "Horizontal" => "    impl BaseModifierMotionHorizontal for Modifier {}
",
        "Vertical" => "    impl BaseModifierMotionVertical for Modifier {}
",
        "Both" => "    impl BaseModifierMotionBoth for Modifier {}
",
        _ => "",
    };

    let out = format!(
        r#"{vis}mod {n} {{
    use dota2_rust_sdk::prelude::*;

{enum_checks}    pub const NAME: &str = "{n}";
    pub const SCRIPT_PATH: &str = "{script_path}";
    pub const LUA_SOURCE: &str = {lua_lit};

    pub fn link() {{
        game::link_modifier(NAME, SCRIPT_PATH, LuaModifierMotion::{motion});
    }}

    #[derive(Default)]
    pub struct Modifier;

    impl BaseModifier for Modifier {{
        const NAME: &'static str = NAME;
        const MOTION: LuaModifierMotion = LuaModifierMotion::{motion};
        const FILE_PATH: &'static str = SCRIPT_PATH;

        fn is_hidden(&self) -> bool {{ {hidden} }}
        fn is_debuff(&self) -> bool {{ {debuff} }}
        fn is_purgable(&self) -> bool {{ {purgable} }}
    }}

{motion_trait_impl}    pub fn apply(target: Entity, caster: Entity, duration: f32) -> Entity {{
        Modifier::apply(target, caster, ::core::option::Option::None, duration)
    }}
}}"#,
        hidden = spec.hidden,
        debuff = spec.debuff,
        purgable = spec.purgable,
    );

    out.parse().expect("valid generated rust code")
}


struct AbilityOrItemSpec {
    is_pub: bool,
    name: String,
    base_class: String,
    behavior: String,
    texture: String,
    max_level: String,
    cooldown: String,
    mana_cost: String,
    cast_range: String,
}

fn parse_ability_or_item(input: TokenStream, default_base: &str) -> AbilityOrItemSpec {
    let tokens: Vec<TokenTree> = input.into_iter().collect();
    let mut i = 0;

    let mut is_pub = false;
    if let Some(TokenTree::Ident(id)) = tokens.get(i) {
        if id.to_string() == "pub" {
            is_pub = true;
            i += 1;
        }
    }

    match tokens.get(i) {
        Some(TokenTree::Ident(id)) if id.to_string() == "mod" => i += 1,
        other => panic!("expected `mod`, got `{other:?}`"),
    }

    let name = match tokens.get(i) {
        Some(TokenTree::Ident(id)) => id.to_string(),
        other => panic!("expected identifier, got `{other:?}`"),
    };
    i += 1;

    let body = match tokens.get(i) {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => g.clone(),
        other => panic!("expected `{{ ... }}`, got `{other:?}`"),
    };

    let mut spec = AbilityOrItemSpec {
        is_pub,
        name: name.clone(),
        base_class: default_base.to_string(),
        behavior: "DOTA_ABILITY_BEHAVIOR_NO_TARGET".to_string(),
        texture: format!("custom/{name}"),
        max_level: "1".to_string(),
        cooldown: "0".to_string(),
        mana_cost: "0".to_string(),
        cast_range: "0".to_string(),
    };

    let b_tokens: Vec<TokenTree> = body.stream().into_iter().collect();
    let mut j = 0;
    while j < b_tokens.len() {
        let field = match &b_tokens[j] {
            TokenTree::Ident(id) => id.to_string(),
            TokenTree::Punct(p) if p.as_char() == ',' => {
                j += 1;
                continue;
            }
            other => panic!("expected field name, got `{other:?}`"),
        };
        j += 1;
        match b_tokens.get(j) {
            Some(TokenTree::Punct(p)) if p.as_char() == ':' => j += 1,
            other => panic!("expected `:` after `{field}`, got `{other:?}`"),
        }
        let val = unquote(&collect_until_comma(&b_tokens, &mut j));
        match field.as_str() {
            "base_class" => spec.base_class = val,
            "behavior" => spec.behavior = val,
            "texture" => spec.texture = val,
            "max_level" => spec.max_level = val,
            "cooldown" => spec.cooldown = val,
            "mana_cost" => spec.mana_cost = val,
            "cast_range" => spec.cast_range = val,
            other => panic!("unknown field `{other}`"),
        }
    }
    spec
}

fn emit_ability_or_item(spec: AbilityOrItemSpec, is_item: bool) -> TokenStream {
    let vis = if spec.is_pub { "pub " } else { "" };
    let n = &spec.name;
    let folder = if is_item { "items" } else { "abilities" };
    let script_path = format!("{folder}/{n}.lua");
    let struct_name = if is_item { "Item" } else { "Ability" };
    let extra_trait = if is_item {
        "    impl BaseItem for Item {}\n"
    } else {
        ""
    };

    let kv = format!(
        "\"{n}\"\n{{\n    \"BaseClass\" \"{}\"\n    \"ScriptFile\" \"{script_path}\"\n    \"AbilityTextureName\" \"{}\"\n    \"AbilityBehavior\" \"{}\"\n    \"MaxLevel\" \"{}\"\n    \"AbilityCooldown\" \"{}\"\n    \"AbilityManaCost\" \"{}\"\n    \"AbilityCastRange\" \"{}\"\n}}",
        spec.base_class, spec.texture, spec.behavior, spec.max_level, spec.cooldown, spec.mana_cost, spec.cast_range
    );
    let kv_lit = format!("{kv:?}");

    let mut behavior_checks = String::new();
    for flag in spec.behavior.split('|') {
        let f = flag.trim();
        if !f.is_empty() {
            behavior_checks.push_str(&format!("    const _CHECK_{f}: u64 = dota_enums::{f} as u64;\n"));
        }
    }

    let out = format!(
        r#"{vis}mod {n} {{
    use dota2_rust_sdk::prelude::*;

{behavior_checks}    pub const NAME: &str = "{n}";
    pub const SCRIPT_PATH: &str = "{script_path}";
    pub const KV_SOURCE: &str = {kv_lit};

    #[derive(Default)]
    pub struct {struct_name};

    impl BaseAbility for {struct_name} {{
        const NAME: &'static str = NAME;
    }}

{extra_trait}}}"#
    );
    out.parse().expect("valid generated rust code")
}

/// Declarative macro for Dota 2 abilities with compile-time `dota_enums` checks and `BaseAbility` impl.
#[proc_macro]
pub fn dota_ability(input: TokenStream) -> TokenStream {
    let spec = parse_ability_or_item(input, "ability_lua");
    emit_ability_or_item(spec, false)
}

/// Declarative macro for Dota 2 items with compile-time `dota_enums` checks and `BaseItem` impl.
#[proc_macro]
pub fn dota_item(input: TokenStream) -> TokenStream {
    let spec = parse_ability_or_item(input, "item_lua");
    emit_ability_or_item(spec, true)
}


/// Attribute macro for `impl BaseModifier for <Type>` that preserves full IDE autocomplete
/// and automatically generates all Spider WASM exports (`IsHidden`, `CheckState`,
/// `DeclareFunctions`, and every `GetModifier*` listed in `const PROPERTIES`).
#[proc_macro_attribute]
pub fn export_modifier(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let item_clone = item.clone();
    let imp = syn::parse_macro_input!(item_clone as syn::ItemImpl);
    let self_ty = &imp.self_ty;

    let mut method_idents: Vec<syn::Ident> = Vec::new();
    for impl_item in &imp.items {
        if let syn::ImplItem::Const(c) = impl_item {
            if c.ident == "PROPERTIES" {
                fn collect_lits(expr: &syn::Expr, out: &mut Vec<syn::Ident>) {
                    match expr {
                        syn::Expr::Reference(r) => collect_lits(&r.expr, out),
                        syn::Expr::Array(arr) => {
                            for e in &arr.elems {
                                collect_lits(e, out);
                            }
                        }
                        syn::Expr::Tuple(tup) => {
                            if tup.elems.len() >= 2 {
                                if let syn::Expr::Lit(el) = &tup.elems[1] {
                                    if let syn::Lit::Str(s) = &el.lit {
                                        out.push(syn::Ident::new(&s.value(), s.span()));
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
                collect_lits(&c.expr, &mut method_idents);
            }
        }
    }

    let expanded = quote::quote! {
        #imp

        ::dota2_rust_sdk::export_base_modifier!(#self_ty, [#(#method_idents),*]);
    };
    expanded.into()
}
