use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use full_moon::ast::{Ast, Call, Expression, FunctionArgs, FunctionCall, Prefix, Stmt, Suffix};
use full_moon::tokenizer::{Token, TokenType};
use full_moon::visitors::{Visit, Visitor};
use full_moon::LuaVersion;
use genco::prelude::*;

pub const SPIDER_RELEASE_URL: &str =
    "https://github.com/dEN5-tech/Spider/releases/download/v0.1.0-dota/spider-cli-windows-x86_64.exe";

#[derive(Copy, Clone, PartialEq, Eq)]
enum Section {
    Top,
    Host1,
    Host2,
    Bottom,
    Module,
    Footer,
}

struct IdentCollector {
    idents: BTreeSet<String>,
    exports: Vec<String>,
}

impl Visitor for IdentCollector {
    fn visit_token(&mut self, token: &Token) {
        if let TokenType::Identifier { identifier } = token.token_type() {
            self.idents.insert(identifier.to_string());
        }
    }

    fn visit_function_call(&mut self, call: &FunctionCall) {
        let is_rt_export = matches!(
            call.prefix(),
            Prefix::Name(tok) if tok.token().to_string() == "rt_export"
        );
        if !is_rt_export {
            return;
        }
        if let Some(Suffix::Call(Call::AnonymousCall(FunctionArgs::Parentheses {
            arguments,
            ..
        }))) = call.suffixes().next()
        {
            if let Some(Expression::String(tok)) = arguments.iter().next() {
                let raw = tok.token().to_string();
                let trimmed = raw.trim_matches('"').trim_matches('\'').to_string();
                if !trimmed.is_empty() {
                    self.exports.push(trimmed);
                }
            }
        }
    }
}

fn first_local_assign_name(stmt: &Stmt) -> Option<String> {
    if let Stmt::LocalAssignment(la) = stmt {
        return la.names().iter().next().map(|t| t.token().to_string());
    }
    None
}

fn local_func_name(stmt: &Stmt) -> Option<String> {
    if let Stmt::LocalFunction(lf) = stmt {
        return Some(lf.name().token().to_string());
    }
    None
}

fn collect_local_names(stmt: &Stmt, out: &mut Vec<String>, seen: &mut BTreeSet<String>) {
    match stmt {
        Stmt::LocalAssignment(la) => {
            for name in la.names() {
                let s = name.token().to_string();
                if seen.insert(s.clone()) {
                    out.push(s);
                }
            }
        }
        Stmt::LocalFunction(lf) => {
            let s = lf.name().token().to_string();
            if seen.insert(s.clone()) {
                out.push(s);
            }
        }
        _ => {}
    }
}

fn write_chunk(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)?;
    println!("  wrote {} ({} bytes)", path.display(), content.len());
    Ok(())
}

fn copy_tree(src: &Path, dst: &Path) -> io::Result<()> {
    if !src.exists() {
        return Ok(());
    }
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let p = entry.path();
        let target = dst.join(entry.file_name());
        if p.is_dir() {
            copy_tree(&p, &target)?;
        } else {
            fs::copy(&p, &target)?;
        }
    }
    Ok(())
}

pub fn spider_cache_path() -> PathBuf {
    if let Ok(local_app) = env::var("LOCALAPPDATA") {
        return PathBuf::from(local_app)
            .join("dota2-rust-sdk")
            .join("spider-cli.exe");
    }
    env::temp_dir().join("dota2-rust-sdk").join("spider-cli.exe")
}

pub fn ensure_spider_cli(local_fallback: Option<&Path>) -> io::Result<PathBuf> {
    if let Ok(env_exe) = env::var("SPIDER_EXE") {
        let p = PathBuf::from(env_exe);
        if p.exists() {
            return Ok(p);
        }
    }
    let cached = spider_cache_path();
    if cached.exists() && fs::metadata(&cached).map(|m| m.len() > 100_000).unwrap_or(false) {
        return Ok(cached);
    }
    if let Some(parent) = cached.parent() {
        fs::create_dir_all(parent)?;
    }
    println!("  Downloading spider-cli from GitHub Release ({SPIDER_RELEASE_URL})...");
    let ps_cmd = format!(
        "Remove-Item Env:\\HTTP_PROXY, Env:\\HTTPS_PROXY, Env:\\ALL_PROXY -ErrorAction SilentlyContinue; \
         $ProgressPreference = 'SilentlyContinue'; \
         Invoke-WebRequest -Uri '{}' -OutFile '{}'",
        SPIDER_RELEASE_URL,
        cached.to_string_lossy().replace('\'', "''")
    );
    let status = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_cmd])
        .env_remove("HTTP_PROXY")
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .status();
    if let Ok(st) = status {
        if st.success() && cached.exists() {
            return Ok(cached);
        }
    }
    if let Some(fb) = local_fallback {
        if fb.exists() {
            return Ok(fb.to_path_buf());
        }
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "Could not locate or download spider-cli.exe",
    ))
}

fn split_with_ast(raw_lua: &str, out_dir: &Path, side: &str) -> Result<Vec<String>, String> {
    let parsed = full_moon::parse_fallible(raw_lua, LuaVersion::luajit());
    if !parsed.errors().is_empty() {
        return Err(format!(
            "full_moon LuaJIT AST parse errors for {side}: {:?}",
            parsed.errors()
        ));
    }
    let ast: &Ast = parsed.ast();

    let mut rt_top: Vec<String> = Vec::new();
    let mut specs_expr: Option<String> = None;
    let mut host_part_1: Vec<String> = Vec::new();
    let mut host_part_2: Vec<String> = Vec::new();
    let mut rt_bottom: Vec<String> = Vec::new();
    let mut module_stmts: Vec<&Stmt> = Vec::new();

    let mut core_exports: Vec<String> = Vec::new();
    let mut seen_core: BTreeSet<String> = BTreeSet::new();
    let mut section = Section::Top;

    for stmt in ast.nodes().stmts() {
        let assign_name = first_local_assign_name(stmt);
        let func_name = local_func_name(stmt);

        match assign_name.as_deref() {
            Some("rt_export_map") => section = Section::Host1,
            Some("_dota_api_specs") => {
                if let Stmt::LocalAssignment(la) = stmt {
                    if let Some(expr) = la.expressions().iter().next() {
                        specs_expr = Some(expr.to_string());
                    }
                }
                continue;
            }
            Some("rt_import_map") => section = Section::Host2,
            Some("module") => section = Section::Module,
            Some("_dota_mod_ctx") => {
                section = Section::Footer;
                continue;
            }
            _ => {}
        }

        let is_host_sym = assign_name
            .as_deref()
            .or(func_name.as_deref())
            .map(|n| {
                n.starts_with("_dota_")
                    || n == "rt_export_map"
                    || n == "rt_export"
                    || n == "rt_import_map"
                    || n == "rt_import"
            })
            .unwrap_or_else(|| matches!(stmt, Stmt::Assignment(_) | Stmt::FunctionCall(_)));

        match section {
            Section::Top => {
                collect_local_names(stmt, &mut core_exports, &mut seen_core);
                rt_top.push(stmt.to_string());
            }
            Section::Host1 => {
                if is_host_sym {
                    host_part_1.push(stmt.to_string());
                } else {
                    collect_local_names(stmt, &mut core_exports, &mut seen_core);
                    rt_top.push(stmt.to_string());
                }
            }
            Section::Host2 => {
                if is_host_sym {
                    host_part_2.push(stmt.to_string());
                    if func_name.as_deref() == Some("rt_import") {
                        section = Section::Bottom;
                    }
                } else {
                    collect_local_names(stmt, &mut core_exports, &mut seen_core);
                    rt_top.push(stmt.to_string());
                }
            }
            Section::Bottom => {
                collect_local_names(stmt, &mut core_exports, &mut seen_core);
                rt_bottom.push(stmt.to_string());
            }
            Section::Module => module_stmts.push(stmt),
            Section::Footer => {}
        }
    }

    let specs_body = specs_expr.unwrap_or_else(|| "{}".to_string());
    if module_stmts.is_empty() {
        return Err("AST missing `local module = ...`".to_string());
    }

    let (pkg_prefix, entry_name, guard_line) = if side == "server" {
        (
            "rust_runtime",
            "rust_addon_entry.lua",
            "if IsServer and not IsServer() then return nil end",
        )
    } else {
        (
            "rust_client_runtime",
            "rust_client_entry.lua",
            "if IsClient and not IsClient() then return nil end",
        )
    };
    let rt_dir = out_dir.join(pkg_prefix);
    fs::create_dir_all(&rt_dir).map_err(|e| e.to_string())?;

    // 1. dota_api_specs.lua
    let specs_tokens: Tokens<()> = quote! {
        return $specs_body
    };
    write_chunk(
        &rt_dir.join("dota_api_specs.lua"),
        &specs_tokens.to_file_string().map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    // 2. dota_host.lua
    let specs_req = format!("{pkg_prefix}.dota_api_specs");
    let host_tokens: Tokens<()> = quote! {
        local _dota_api_specs = require($(quoted(specs_req)))
        $(for s in &host_part_1 => $s)
        $(for s in &host_part_2 => $s)

        return {
            rt_import = rt_import,
            rt_export = rt_export,
            rt_export_map = rt_export_map,
            reg_handle = _dota_reg_handle,
            get_handle = _dota_get_handle,
        }
    };
    write_chunk(
        &rt_dir.join("dota_host.lua"),
        &host_tokens.to_file_string().map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    // 3. wasm_core.lua
    let core_tokens: Tokens<()> = quote! {
        $(for s in &rt_top => $s)
        $(for s in &rt_bottom => $s)

        return {
            $(for name in &core_exports join ($['\r']) => $name = $name,)
        }
    };
    write_chunk(
        &rt_dir.join("wasm_core.lua"),
        &core_tokens.to_file_string().map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    // 4. addon_wasm.lua
    let mut collector = IdentCollector {
        idents: BTreeSet::new(),
        exports: Vec::new(),
    };
    let mut module_parts: Vec<String> = Vec::with_capacity(module_stmts.len());
    for stmt in &module_stmts {
        (*stmt).visit(&mut collector);
        module_parts.push(stmt.to_string());
    }
    let used_core: Vec<&String> = core_exports
        .iter()
        .filter(|name| collector.idents.contains(*name))
        .collect();
    let host_req = format!("{pkg_prefix}.dota_host");
    let core_req = format!("{pkg_prefix}.wasm_core");

    let addon_tokens: Tokens<()> = quote! {
        local _H = require($(quoted(host_req)))
        local _W = require($(quoted(core_req)))
        local rt_import = _H.rt_import
        local rt_export = _H.rt_export
        $(for name in used_core join ($['\r']) => local $name = _W.$name)

        $(for s in &module_parts => $s)

        return {
            module = module,
            host = _H,
        }
    };
    write_chunk(
        &rt_dir.join("addon_wasm.lua"),
        &addon_tokens.to_file_string().map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    // 5. rust_addon_entry.lua / rust_client_entry.lua
    let addon_req = format!("{pkg_prefix}.addon_wasm");
    let entry_tokens: Tokens<()> = quote! {
        $guard_line
        local _A = require($(quoted(addon_req)))
        local _H = _A.host
        local _dota_mod_ctx = _A.module({})

        if _H.rt_export_map.dota_precache then
            function Precache(context)
                local cid = _H.reg_handle(context)
                _H.rt_export_map.dota_precache[1](_H.rt_export_map.dota_precache, cid, nil)
            end
        end

        if _H.rt_export_map.dota_activate then
            function Activate()
                _H.rt_export_map.dota_activate[1](_H.rt_export_map.dota_activate, nil)
            end
        end

        if _H.rt_export_map.dota_client_activate then
            _H.rt_export_map.dota_client_activate[1](_H.rt_export_map.dota_client_activate, nil)
        end

        return _A
    };
    write_chunk(
        &out_dir.join(entry_name),
        &entry_tokens.to_file_string().map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    Ok(collector.exports)
}

#[derive(Default)]
struct HookList {
    server: Vec<(String, String)>,
    client: Vec<(String, String)>,
}

fn hook_returns_value(hook: &str) -> bool {
    hook.starts_with("Get")
        || hook.starts_with("Is")
        || hook.starts_with("CastFilter")
        || hook == "ProcsMagicStick"
        || hook == "OnProjectileHit"
        || hook == "OnProjectileHit_ExtraData"
}

fn emit_hook_fn<'a>(class_name: &'a str, hook: &'a str, export_name: &'a str) -> Tokens<()> {
    let (sig_args, pass_args): (&str, Tokens<()>) = match hook {
        "OnProjectileHit" | "OnProjectileHit_ExtraData" => (
            "target, location",
            quote!(_H.reg_handle(self), _H.reg_handle(target), nil),
        ),
        "CastFilterResultTarget" => (
            "target",
            quote!(_H.reg_handle(self), _H.reg_handle(target), nil),
        ),
        "GetCooldown" | "GetManaCost" | "GetChannelTime" | "GetCastPoint" => (
            "level",
            quote!(_H.reg_handle(self), level or 0, nil),
        ),
        _ => ("", quote!(_H.reg_handle(self), nil)),
    };
    let call: Tokens<()> = match hook {
        "IsHidden" | "IsDebuff" | "IsPurgable" => quote!(return fn[1](fn, $pass_args) ~= 0),
        "GetTexture" => quote! {
            local tid = fn[1](fn, $pass_args)
            local raw = _H.get_handle(tid)
            return (raw and raw.v) or ""
        },
        "CheckState" => quote! {
            local tid = fn[1](fn, $pass_args)
            local raw = _H.get_handle(tid)
            local out = {}
            if raw then
                for k, v in pairs(raw) do
                    out[tonumber(k) or k] = v
                end
            end
            return out
        },
        "DeclareFunctions" => quote! {
            local tid = fn[1](fn, $pass_args)
            local raw = _H.get_handle(tid)
            local out = {}
            if raw then
                for _, v in pairs(raw) do
                    out[#out + 1] = v
                end
            end
            return out
        },
        _ if hook_returns_value(hook) => quote!(return fn[1](fn, $pass_args)),
        _ => quote!(fn[1](fn, $pass_args)),
    };
    quote! {
        function $class_name:$hook($sig_args)
            local fn = _H.rt_export_map.$export_name
            if fn then
                $call
            end
        end
    }
}

fn emit_stub_lua(class_name: &str, hooks: &HookList) -> Result<String, String> {
    let t: Tokens<()> = quote! {
        $class_name = $class_name or class({})
        if IsServer and IsServer() then
            local _A = require("rust_addon_entry")
            local _H = _A.host
            $(for (hook, exp) in &hooks.server join ($['\r']) => $(emit_hook_fn(class_name, hook, exp)))
        elseif IsClient and IsClient() then
            local _A = require("rust_client_entry")
            local _H = _A.host
            $(for (hook, exp) in &hooks.client join ($['\r']) => $(emit_hook_fn(class_name, hook, exp)))
        end
    };
    t.to_file_string().map_err(|e| e.to_string())
}

fn read_crate_name(project_dir: &Path) -> Result<(String, bool), String> {
    let toml_path = project_dir.join("Cargo.toml");
    let text = fs::read_to_string(&toml_path)
        .map_err(|e| format!("Failed to read {}: {e}", toml_path.display()))?;
    let mut in_pkg = false;
    let mut name = None;
    let mut has_client_feature = false;
    let mut in_features = false;

    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            in_pkg = line == "[package]";
            in_features = line == "[features]";
            continue;
        }
        if in_pkg && line.starts_with("name") {
            if let Some((_, val)) = line.split_once('=') {
                name = Some(val.trim().trim_matches('"').trim_matches('\'').to_string());
            }
        }
        if in_features && line.starts_with("client") {
            has_client_feature = true;
        }
    }

    let crate_name = name.ok_or("Cargo.toml missing [package] name")?;
    Ok((crate_name.replace('-', "_"), has_client_feature))
}

pub struct BuildOptions {
    pub project_dir: PathBuf,
    pub opt_level: String,
    pub side: String,
    pub compile_panorama: bool,
    pub dota_dir: PathBuf,
}

pub fn run_build(opts: &BuildOptions) -> Result<(), String> {
    let (crate_name, has_client) = read_crate_name(&opts.project_dir)?;
    let dist_dir = opts.project_dir.join("dist");
    let vscripts_dir = dist_dir.join("scripts").join("vscripts");
    fs::create_dir_all(&vscripts_dir).map_err(|e| e.to_string())?;

    let sdk_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let local_spider = sdk_dir
        .parent()
        .unwrap_or(&sdk_dir)
        .join("Spider")
        .join("target")
        .join("release")
        .join("spider-cli.exe");
    let spider_exe = ensure_spider_cli(Some(&local_spider)).map_err(|e| e.to_string())?;

    let sides: Vec<&str> = match opts.side.as_str() {
        "server" => vec!["server"],
        "client" => vec!["client"],
        _ => {
            if has_client {
                vec!["server", "client"]
            } else {
                vec!["server"]
            }
        }
    };

    let mut abilities: BTreeMap<String, HookList> = BTreeMap::new();
    let mut modifiers: BTreeMap<String, HookList> = BTreeMap::new();

    for side in &sides {
        println!("[dota2-rust build] Compiling {crate_name} ({side}, wasm32-unknown-unknown)...");
        let status = Command::new("cargo")
            .current_dir(&opts.project_dir)
            .args([
                "build",
                "--release",
                "--target",
                "wasm32-unknown-unknown",
                "--no-default-features",
                "--features",
                side,
            ])
            .env_remove("HTTP_PROXY")
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .status()
            .map_err(|e| format!("failed to run cargo build: {e}"))?;
        if !status.success() {
            return Err(format!("cargo build failed for side={side}"));
        }

        let wasm_path = opts
            .project_dir
            .join("target")
            .join("wasm32-unknown-unknown")
            .join("release")
            .join(format!("{crate_name}.wasm"));

        println!("[dota2-rust build] Transpiling {side} WASM -> Spider LuaJIT (-O{})...", opts.opt_level);
        let spider_out = Command::new(&spider_exe)
            .args([
                "compile",
                "-t",
                "lua-jit-dota",
                &format!("-O{}", opts.opt_level),
            ])
            .arg(&wasm_path)
            .env_remove("HTTP_PROXY")
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .output()
            .map_err(|e| format!("failed to run spider-cli: {e}"))?;
        if !spider_out.status.success() {
            return Err(format!(
                "spider-cli failed for {side}: {}",
                String::from_utf8_lossy(&spider_out.stderr)
            ));
        }

        let raw_lua = String::from_utf8(spider_out.stdout)
            .map_err(|e| format!("spider output not UTF-8: {e}"))?;
        let exports = split_with_ast(&raw_lua, &vscripts_dir, side)?;

        for exp in exports {
            if let Some(rest) = exp.strip_prefix("ability_") {
                if let Some((ab_name, hook_name)) = rest.split_once("__") {
                    let entry = abilities.entry(ab_name.to_string()).or_default();
                    if *side == "server" {
                        entry.server.push((hook_name.to_string(), exp));
                    } else {
                        entry.client.push((hook_name.to_string(), exp));
                    }
                }
            } else if exp.starts_with("modifier_") {
                if let Some((mod_name, hook_name)) = exp.split_once("__") {
                    let entry = modifiers.entry(mod_name.to_string()).or_default();
                    if *side == "server" {
                        entry.server.push((hook_name.to_string(), exp));
                    } else {
                        entry.client.push((hook_name.to_string(), exp));
                    }
                }
            }
        }
    }

    // Generate modifier & ability Lua stubs automatically
    for (ab_name, hooks) in &abilities {
        let lua = emit_stub_lua(ab_name, hooks)?;
        write_chunk(&vscripts_dir.join("abilities").join(format!("{ab_name}.lua")), &lua)
            .map_err(|e| e.to_string())?;
    }
    let mod_names: Vec<&String> = modifiers.keys().collect();
    for (mod_name, hooks) in &modifiers {
        let lua = emit_stub_lua(mod_name, hooks)?;
        write_chunk(&vscripts_dir.join("modifiers").join(format!("{mod_name}.lua")), &lua)
            .map_err(|e| e.to_string())?;
    }

    // Generate addon_game_mode.lua with explicit Precache(context) and Activate() in file scope
    // (Dota 2 loads addon_game_mode.lua in its own fenv and looks up Precache/Activate there, NOT in _G).
    let mod_link_block: Tokens<()> = if mod_names.is_empty() {
        quote!()
    } else {
        quote! {
            if LinkLuaModifier then
                $(for m in &mod_names join ($['\r']) =>
                    require($(quoted(format!("modifiers.{m}"))))
                    LinkLuaModifier($(quoted(*m)), $(quoted(format!("modifiers/{m}"))), LUA_MODIFIER_MOTION_NONE or 0)
                )
            end
        }
    };

    let addon_game_mode: Tokens<()> = quote! {
        -- Auto-generated by dota2-rust build
        $mod_link_block

        local _rust_entry = nil
        if IsServer and IsServer() then
            _rust_entry = require("rust_addon_entry")
        end

        function Precache(context)
            if _rust_entry and _rust_entry.host and _rust_entry.host.rt_export_map and _rust_entry.host.rt_export_map.dota_precache then
                local fn = _rust_entry.host.rt_export_map.dota_precache
                local cid = _rust_entry.host.reg_handle(context)
                fn[1](fn, cid, nil)
            elseif _G.Precache and _G.Precache ~= Precache then
                _G.Precache(context)
            end
        end

        function Activate()
            if _rust_entry and _rust_entry.host and _rust_entry.host.rt_export_map and _rust_entry.host.rt_export_map.dota_activate then
                local fn = _rust_entry.host.rt_export_map.dota_activate
                fn[1](fn, nil)
            elseif _G.Activate and _G.Activate ~= Activate then
                _G.Activate()
            end
        end
    };
    write_chunk(
        &vscripts_dir.join("addon_game_mode.lua"),
        &addon_game_mode.to_file_string().map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    // Generate addon_init.lua (client entrypoint)
    let addon_init: Tokens<()> = quote! {
        -- Auto-generated by dota2-rust build
        if IsClient and IsClient() then
            pcall(require, "rust_client_entry")
        end
    };
    write_chunk(
        &vscripts_dir.join("addon_init.lua"),
        &addon_init.to_file_string().map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    // Mirror static addon files (addoninfo.txt, resource/, scripts/npc/, custom_net_tables.txt)
    if opts.project_dir.join("addoninfo.txt").exists() {
        fs::copy(
            opts.project_dir.join("addoninfo.txt"),
            dist_dir.join("addoninfo.txt"),
        )
        .map_err(|e| e.to_string())?;
    }
    copy_tree(&opts.project_dir.join("resource"), &dist_dir.join("resource"))
        .map_err(|e| e.to_string())?;
    copy_tree(
        &opts.project_dir.join("scripts").join("npc"),
        &dist_dir.join("scripts").join("npc"),
    )
    .map_err(|e| e.to_string())?;

    let net_tables_dst = dist_dir.join("scripts").join("custom_net_tables.txt");
    let net_tables_src = opts.project_dir.join("scripts").join("custom_net_tables.txt");
    if net_tables_src.exists() {
        fs::copy(&net_tables_src, &net_tables_dst).map_err(|e| e.to_string())?;
    } else if !net_tables_dst.exists() {
        let default_nt = r#"<!-- kv3 encoding:text:version{e21c7f3c-8a33-41c5-9977-a76d3a32aa0d} format:generic:version{7412167c-06e9-4698-aff2-e63eb59037e7} -->
{
	custom_net_tables =
	[
		"game_state",
	]
}
"#;
        write_chunk(&net_tables_dst, default_nt).map_err(|e| e.to_string())?;
    }

    // Optionally compile Panorama resources via resourcecompiler.exe
    if opts.compile_panorama {
        let rc = opts
            .dota_dir
            .join("game")
            .join("bin")
            .join("win64")
            .join("resourcecompiler.exe");
        let content_pano = opts
            .dota_dir
            .join("content")
            .join("dota_addons")
            .join(&crate_name)
            .join("panorama");
        if rc.exists() && content_pano.exists() {
            println!("[dota2-rust build] Compiling Panorama via resourcecompiler.exe...");
            let status = Command::new(&rc)
                .args([
                    "-game",
                    &opts.dota_dir.join("game").join("dota").to_string_lossy(),
                    "-r",
                    "-f",
                    "-i",
                    &format!("{}\\*.*", content_pano.to_string_lossy()),
                ])
                .status()
                .map_err(|e| format!("failed to run resourcecompiler: {e}"))?;
            if !status.success() {
                return Err("resourcecompiler.exe failed".to_string());
            }
        } else {
            println!(
                "  [WARN] Skipped Panorama compile (rc or {} not found)",
                content_pano.display()
            );
        }
    }

    println!("[dota2-rust build] Done! Output in {}", dist_dir.display());
    Ok(())
}
