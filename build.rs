use genco::prelude::*;
use std::env;
use std::fs;
use std::path::PathBuf;

enum FieldKind {
    Entity,
    OptEntity,
    Int,
    OptInt,
    Float,
    OptFloat,
    Bool,
    OptBool,
    Str,
    OptStr,
    Vec3,
    OptVec3,
}

struct FieldSpec {
    rust_name: &'static str,
    lua_key: &'static str,
    kind: FieldKind,
}

struct TableStructSpec {
    name: &'static str,
    fields: &'static [FieldSpec],
}

fn rust_ty(kind: &FieldKind) -> &'static str {
    match kind {
        FieldKind::Entity => "Entity",
        FieldKind::OptEntity => "Option<Entity>",
        FieldKind::Int => "i32",
        FieldKind::OptInt => "Option<i32>",
        FieldKind::Float => "f32",
        FieldKind::OptFloat => "Option<f32>",
        FieldKind::Bool => "bool",
        FieldKind::OptBool => "Option<bool>",
        FieldKind::Str => "&'a str",
        FieldKind::OptStr => "Option<&'a str>",
        FieldKind::Vec3 => "Vec3",
        FieldKind::OptVec3 => "Option<Vec3>",
    }
}

fn default_val(kind: &FieldKind) -> &'static str {
    match kind {
        FieldKind::Entity => "Entity(0)",
        FieldKind::Int => "0",
        FieldKind::Float => "0.0",
        FieldKind::Bool => "false",
        FieldKind::Str => "\"\"",
        FieldKind::Vec3 => "Vec3::ZERO",
        FieldKind::OptEntity
        | FieldKind::OptInt
        | FieldKind::OptFloat
        | FieldKind::OptBool
        | FieldKind::OptStr
        | FieldKind::OptVec3 => "None",
    }
}

fn needs_lifetime(spec: &TableStructSpec) -> bool {
    spec.fields
        .iter()
        .any(|f| matches!(f.kind, FieldKind::Str | FieldKind::OptStr))
}

fn setter_tokens(f: &FieldSpec) -> Tokens<()> {
    let r = f.rust_name;
    let k = f.lua_key;
    match f.kind {
        FieldKind::Entity => quote!(tbl.set_entity($(quoted(k)), self.$r);),
        FieldKind::OptEntity => quote! {
            if let Some(v) = self.$r {
                tbl.set_entity($(quoted(k)), v);
            }
        },
        FieldKind::Int => quote!(tbl.set_int($(quoted(k)), self.$r);),
        FieldKind::OptInt => quote! {
            if let Some(v) = self.$r {
                tbl.set_int($(quoted(k)), v);
            }
        },
        FieldKind::Float => quote!(tbl.set_float($(quoted(k)), self.$r);),
        FieldKind::OptFloat => quote! {
            if let Some(v) = self.$r {
                tbl.set_float($(quoted(k)), v);
            }
        },
        FieldKind::Bool => quote!(tbl.set_bool($(quoted(k)), self.$r);),
        FieldKind::OptBool => quote! {
            if let Some(v) = self.$r {
                tbl.set_bool($(quoted(k)), v);
            }
        },
        FieldKind::Str => quote!(tbl.set_str($(quoted(k)), self.$r);),
        FieldKind::OptStr => quote! {
            if let Some(v) = self.$r {
                tbl.set_str($(quoted(k)), v);
            }
        },
        FieldKind::Vec3 => quote!(tbl.set_vec3($(quoted(k)), self.$r);),
        FieldKind::OptVec3 => quote! {
            if let Some(v) = self.$r {
                tbl.set_vec3($(quoted(k)), v);
            }
        },
    }
}

const SCHEMAS: &[TableStructSpec] = &[
    TableStructSpec {
        name: "ApplyDamageTable",
        fields: &[
            FieldSpec { rust_name: "victim", lua_key: "victim", kind: FieldKind::Entity },
            FieldSpec { rust_name: "attacker", lua_key: "attacker", kind: FieldKind::Entity },
            FieldSpec { rust_name: "damage", lua_key: "damage", kind: FieldKind::Float },
            FieldSpec { rust_name: "damage_type", lua_key: "damage_type", kind: FieldKind::Int },
            FieldSpec { rust_name: "damage_flags", lua_key: "damage_flags", kind: FieldKind::OptInt },
            FieldSpec { rust_name: "ability", lua_key: "ability", kind: FieldKind::OptEntity },
        ],
    },
    TableStructSpec {
        name: "ExecuteOrderTable",
        fields: &[
            FieldSpec { rust_name: "unit_index", lua_key: "UnitIndex", kind: FieldKind::Int },
            FieldSpec { rust_name: "order_type", lua_key: "OrderType", kind: FieldKind::Int },
            FieldSpec { rust_name: "target_index", lua_key: "TargetIndex", kind: FieldKind::OptInt },
            FieldSpec { rust_name: "ability_index", lua_key: "AbilityIndex", kind: FieldKind::OptInt },
            FieldSpec { rust_name: "position", lua_key: "Position", kind: FieldKind::OptVec3 },
            FieldSpec { rust_name: "queue", lua_key: "Queue", kind: FieldKind::OptBool },
        ],
    },
    TableStructSpec {
        name: "LinearProjectileTable",
        fields: &[
            FieldSpec { rust_name: "ability", lua_key: "Ability", kind: FieldKind::OptEntity },
            FieldSpec { rust_name: "effect_name", lua_key: "EffectName", kind: FieldKind::Str },
            FieldSpec { rust_name: "spawn_origin", lua_key: "vSpawnOrigin", kind: FieldKind::Vec3 },
            FieldSpec { rust_name: "distance", lua_key: "fDistance", kind: FieldKind::Float },
            FieldSpec { rust_name: "start_radius", lua_key: "fStartRadius", kind: FieldKind::Float },
            FieldSpec { rust_name: "end_radius", lua_key: "fEndRadius", kind: FieldKind::Float },
            FieldSpec { rust_name: "source", lua_key: "Source", kind: FieldKind::OptEntity },
            FieldSpec { rust_name: "has_frontal_cone", lua_key: "bHasFrontalCone", kind: FieldKind::OptBool },
            FieldSpec { rust_name: "replace_existing", lua_key: "bReplaceExisting", kind: FieldKind::OptBool },
            FieldSpec { rust_name: "unit_target_team", lua_key: "iUnitTargetTeam", kind: FieldKind::Int },
            FieldSpec { rust_name: "unit_target_flags", lua_key: "iUnitTargetFlags", kind: FieldKind::OptInt },
            FieldSpec { rust_name: "unit_target_type", lua_key: "iUnitTargetType", kind: FieldKind::Int },
            FieldSpec { rust_name: "expire_time", lua_key: "fExpireTime", kind: FieldKind::OptFloat },
            FieldSpec { rust_name: "delete_on_hit", lua_key: "bDeleteOnHit", kind: FieldKind::OptBool },
            FieldSpec { rust_name: "velocity", lua_key: "vVelocity", kind: FieldKind::Vec3 },
            FieldSpec { rust_name: "provides_vision", lua_key: "bProvidesVision", kind: FieldKind::OptBool },
            FieldSpec { rust_name: "vision_radius", lua_key: "iVisionRadius", kind: FieldKind::OptInt },
            FieldSpec { rust_name: "vision_team_number", lua_key: "iVisionTeamNumber", kind: FieldKind::OptInt },
        ],
    },
    TableStructSpec {
        name: "TrackingProjectileTable",
        fields: &[
            FieldSpec { rust_name: "target", lua_key: "Target", kind: FieldKind::Entity },
            FieldSpec { rust_name: "source", lua_key: "Source", kind: FieldKind::Entity },
            FieldSpec { rust_name: "ability", lua_key: "Ability", kind: FieldKind::OptEntity },
            FieldSpec { rust_name: "effect_name", lua_key: "EffectName", kind: FieldKind::Str },
            FieldSpec { rust_name: "move_speed", lua_key: "iMoveSpeed", kind: FieldKind::Int },
            FieldSpec { rust_name: "source_loc", lua_key: "vSourceLoc", kind: FieldKind::OptVec3 },
            FieldSpec { rust_name: "dodgeable", lua_key: "bDodgeable", kind: FieldKind::OptBool },
            FieldSpec { rust_name: "is_attack", lua_key: "bIsAttack", kind: FieldKind::OptBool },
            FieldSpec { rust_name: "replace_existing", lua_key: "bReplaceExisting", kind: FieldKind::OptBool },
            FieldSpec { rust_name: "source_attachment", lua_key: "iSourceAttachment", kind: FieldKind::OptInt },
            FieldSpec { rust_name: "provides_vision", lua_key: "bProvidesVision", kind: FieldKind::OptBool },
            FieldSpec { rust_name: "vision_radius", lua_key: "iVisionRadius", kind: FieldKind::OptInt },
            FieldSpec { rust_name: "vision_team_number", lua_key: "iVisionTeamNumber", kind: FieldKind::OptInt },
        ],
    },
    TableStructSpec {
        name: "CreateEffectTable",
        fields: &[
            FieldSpec { rust_name: "effect", lua_key: "effect", kind: FieldKind::Str },
            FieldSpec { rust_name: "entity", lua_key: "entity", kind: FieldKind::OptEntity },
            FieldSpec { rust_name: "attachment", lua_key: "attachment", kind: FieldKind::OptStr },
            FieldSpec { rust_name: "origin", lua_key: "origin", kind: FieldKind::OptVec3 },
        ],
    },
    TableStructSpec {
        name: "ModifierThinkerParams",
        fields: &[
            FieldSpec { rust_name: "duration", lua_key: "duration", kind: FieldKind::OptFloat },
        ],
    },
    TableStructSpec {
        name: "SpawnEntityTable",
        fields: &[
            FieldSpec { rust_name: "classname", lua_key: "classname", kind: FieldKind::OptStr },
            FieldSpec { rust_name: "targetname", lua_key: "targetname", kind: FieldKind::OptStr },
            FieldSpec { rust_name: "origin", lua_key: "origin", kind: FieldKind::OptVec3 },
            FieldSpec { rust_name: "angles", lua_key: "angles", kind: FieldKind::OptVec3 },
        ],
    },
];

fn field_attr(kind: &FieldKind) -> &'static str {
    match kind {
        FieldKind::Entity | FieldKind::OptEntity => "#[builder(into)] ",
        _ => "",
    }
}

fn emit_struct(spec: &TableStructSpec) -> Tokens<()> {
    let lt = if needs_lifetime(spec) { "<'a>" } else { "" };
    let name = spec.name;
    quote! {
        #[derive(::bon::Builder, Copy, Clone, Debug)]
        pub struct $name$lt {
            $(for f in spec.fields join ($['\r']) => $(field_attr(&f.kind))pub $(f.rust_name): $(rust_ty(&f.kind)),)
        }

        impl$lt Default for $name$lt {
            fn default() -> Self {
                Self {
                    $(for f in spec.fields join ($['\r']) => $(f.rust_name): $(default_val(&f.kind)),)
                }
            }
        }

        impl$lt $name$lt {
            pub fn to_lua_table(&self) -> LuaTable {
                let tbl = LuaTable::new();
                $(for f in spec.fields join ($['\r']) => $(setter_tokens(f)))
                tbl
            }
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let tokens: Tokens<()> = quote! {
        // AUTO-GENERATED BY dota2_rust_sdk/build.rs VIA genco — DO NOT EDIT.

        $(for spec in SCHEMAS join ($['\r']) => $(emit_struct(spec)))

        #[cfg(feature = "server")]
        pub fn apply_damage_typed(opts: &ApplyDamageTable) -> f32 {
            let tbl = opts.to_lua_table();
            crate::generated::api::apply_damage(tbl.as_entity())
        }

        #[cfg(feature = "server")]
        pub fn execute_order_typed(opts: &ExecuteOrderTable) {
            let tbl = opts.to_lua_table();
            crate::generated::api::execute_order_from_table(tbl.as_entity());
        }

        #[cfg(feature = "server")]
        pub fn create_linear_projectile_typed(
            projectile_manager: Entity,
            opts: &LinearProjectileTable<'_>,
        ) -> i32 {
            let tbl = opts.to_lua_table();
            projectile_manager.create_linear_projectile(tbl.as_entity())
        }

        #[cfg(feature = "server")]
        pub fn create_tracking_projectile_typed(
            projectile_manager: Entity,
            opts: &TrackingProjectileTable<'_>,
        ) -> i32 {
            let tbl = opts.to_lua_table();
            projectile_manager.create_tracking_projectile(tbl.as_entity())
        }

        #[cfg(feature = "server")]
        pub fn create_effect_typed(opts: &CreateEffectTable<'_>) -> bool {
            let tbl = opts.to_lua_table();
            crate::generated::api::create_effect(tbl.as_entity())
        }

        #[cfg(feature = "server")]
        pub fn create_modifier_thinker_typed(
            caster: Entity,
            ability: Entity,
            modifier_name: &str,
            params: &ModifierThinkerParams,
            origin: Vec3,
            team_number: i32,
            phantom_blocker: bool,
        ) -> Entity {
            let tbl = params.to_lua_table();
            crate::generated::api::create_modifier_thinker(
                caster,
                ability,
                modifier_name,
                tbl.as_entity(),
                origin,
                team_number,
                phantom_blocker,
            )
        }

        #[cfg(feature = "server")]
        pub fn spawn_entity_from_table_sync_typed(
            name: &str,
            opts: &SpawnEntityTable<'_>,
        ) -> Entity {
            let tbl = opts.to_lua_table();
            crate::generated::api::spawn_entity_from_table_synchronous(name, tbl.as_entity())
        }

        #[cfg(feature = "server")]
        pub fn send_server_to_all_clients_table(
            event_manager: Entity,
            event_name: &str,
            event_data: &LuaTable,
        ) {
            event_manager.send_server_to_all_clients(event_name, event_data.as_entity());
        }

        #[cfg(feature = "server")]
        pub fn send_server_to_player_table(
            event_manager: Entity,
            player: Entity,
            event_name: &str,
            event_data: &LuaTable,
        ) {
            event_manager.send_server_to_player(player, event_name, event_data.as_entity());
        }

        #[cfg(feature = "server")]
        pub fn send_server_to_team_table(
            event_manager: Entity,
            team_id: i32,
            event_name: &str,
            event_data: &LuaTable,
        ) {
            event_manager.send_server_to_team(team_id, event_name, event_data.as_entity());
        }

        #[cfg(feature = "server")]
        impl ApplyDamageTable {
            #[inline]
            pub fn apply(&self) -> f32 {
                apply_damage_typed(self)
            }
        }

        #[cfg(feature = "server")]
        impl ExecuteOrderTable {
            #[inline]
            pub fn execute(&self) {
                execute_order_typed(self);
            }
        }

        #[cfg(feature = "server")]
        impl LinearProjectileTable<'_> {
            #[inline]
            pub fn spawn(&self, projectile_manager: impl Into<Entity>) -> i32 {
                create_linear_projectile_typed(projectile_manager.into(), self)
            }
        }

        #[cfg(feature = "server")]
        impl TrackingProjectileTable<'_> {
            #[inline]
            pub fn spawn(&self, projectile_manager: impl Into<Entity>) -> i32 {
                create_tracking_projectile_typed(projectile_manager.into(), self)
            }
        }

        #[cfg(feature = "server")]
        impl CreateEffectTable<'_> {
            #[inline]
            pub fn spawn(&self) -> bool {
                create_effect_typed(self)
            }
        }

        #[cfg(feature = "server")]
        pub fn speak_concept_table(npc: Entity, criteria: &LuaTable) {
            npc.speak_concept(criteria.as_entity());
        }
    };

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dest = out_dir.join("generated_tables.rs");
    fs::write(
        dest,
        tokens.to_file_string().expect("genco format failed"),
    )
    .expect("failed to write generated_tables.rs");

    generate_handle_sugar(&out_dir);
    generate_ffi_sugar(&out_dir);
    generate_class_hierarchy(&out_dir);
}

#[derive(Debug, Clone)]
struct FfiParam {
    name: String,
    ty: String,
}

#[derive(Debug, Clone)]
struct FfiFnSig {
    name: String,
    params: Vec<FfiParam>,
    ret: Option<String>,
}

fn generate_ffi_sugar(out_dir: &PathBuf) {
    println!("cargo:rerun-if-changed=src/lib.rs");
    let lib_src = fs::read_to_string("src/lib.rs").expect("failed to read src/lib.rs");

    let sigs = parse_ffi_sigs(&lib_src);
    let mut manual_entity_methods = parse_manual_fn_names(&lib_src, "impl Entity {");
    let gen_srv = fs::read_to_string("src/generated.rs").unwrap_or_default();
    let gen_cli = fs::read_to_string("src/generated_client.rs").unwrap_or_default();
    manual_entity_methods.extend(parse_manual_fn_names(&gen_srv, "impl crate::entity::Entity {"));
    manual_entity_methods.extend(parse_manual_fn_names(&gen_cli, "impl crate::entity::Entity {"));
    let manual_game_fns = parse_manual_fn_names(&lib_src, "pub mod game {");

    let mut entity_tokens: Tokens<()> = Tokens::new();
    let mut ffi_api_tokens: Tokens<()> = Tokens::new();
    let mut game_api_tokens: Tokens<()> = Tokens::new();

    for sig in &sigs {
        emit_ffi_sugar_fn(
            sig,
            &manual_entity_methods,
            &manual_game_fns,
            &mut entity_tokens,
            &mut ffi_api_tokens,
            &mut game_api_tokens,
        );
    }

    let global_tokens = emit_global_singletons(&gen_srv, &gen_cli, &manual_game_fns, &mut game_api_tokens);

    let out: Tokens<()> = quote! {
        // Auto-generated by build.rs from `pub mod ffi` in src/lib.rs.
        $global_tokens

        #[allow(dead_code)]
        pub mod ffi_api {
            #[allow(unused_imports)]
            use crate::entity::Entity;
            #[allow(unused_imports)]
            use crate::ffi;
            #[allow(unused_imports)]
            use crate::math::Vec3;

            $ffi_api_tokens
        }

        #[allow(dead_code)]
        pub mod game_api {
            #[allow(unused_imports)]
            use super::Global;
            #[allow(unused_imports)]
            use crate::entity::Entity;
            #[allow(unused_imports)]
            use crate::enums::{LuaModifierMotion, Team};
            #[allow(unused_imports)]
            use crate::ffi;
            #[allow(unused_imports)]
            use crate::math::Vec3;

            $game_api_tokens
        }

        impl Entity {
            $entity_tokens
        }
    };

    fs::write(
        out_dir.join("generated_ffi_sugar.rs"),
        out.to_file_string().expect("genco format failed for generated_ffi_sugar.rs"),
    )
    .expect("failed to write generated_ffi_sugar.rs");
}

fn parse_ffi_sigs(src: &str) -> Vec<FfiFnSig> {
    let mut out = Vec::new();
    let Some(mod_start) = src.find("pub mod ffi") else {
        return out;
    };
    let rest = &src[mod_start..];
    let Some(extern_start) = rest.find("extern \"C\"") else {
        return out;
    };
    let rest = &rest[extern_start..];
    let Some(open_brace) = rest.find('{') else {
        return out;
    };
    let mut depth = 0usize;
    let mut body_end = rest.len();
    for (i, ch) in rest[open_brace..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    body_end = open_brace + i;
                    break;
                }
            }
            _ => {}
        }
    }
    let body = &rest[open_brace + 1..body_end];

    let mut pos = 0usize;
    while let Some(fn_rel) = body[pos..].find("pub fn ") {
        let fn_start = pos + fn_rel + "pub fn ".len();
        let Some(semi_rel) = body[fn_start..].find(';') else {
            break;
        };
        let decl = body[fn_start..fn_start + semi_rel].trim();
        pos = fn_start + semi_rel + 1;

        let Some(paren_open) = decl.find('(') else {
            continue;
        };
        let Some(paren_close) = decl.rfind(')') else {
            continue;
        };
        let name = decl[..paren_open].trim().to_string();
        let params_raw = &decl[paren_open + 1..paren_close];
        let tail = decl[paren_close + 1..].trim();
        let ret = tail
            .strip_prefix("->")
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty());

        let mut params = Vec::new();
        for part in params_raw.split(',') {
            let p = part.trim();
            if p.is_empty() {
                continue;
            }
            if let Some((pname, pty)) = p.split_once(':') {
                params.push(FfiParam {
                    name: pname.trim().to_string(),
                    ty: pty.trim().to_string(),
                });
            }
        }
        out.push(FfiFnSig { name, params, ret });
    }
    out
}

fn parse_manual_fn_names(src: &str, block_marker: &str) -> std::collections::HashSet<String> {
    let mut names = std::collections::HashSet::new();
    let Some(start) = src.find(block_marker) else {
        return names;
    };
    let rest = &src[start..];
    let Some(open_brace) = rest.find('{') else {
        return names;
    };
    let mut depth = 0usize;
    let mut body_end = rest.len();
    for (i, ch) in rest[open_brace..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    body_end = open_brace + i;
                    break;
                }
            }
            _ => {}
        }
    }
    let body = &rest[open_brace + 1..body_end];
    let mut pos = 0usize;
    while let Some(fn_rel) = body[pos..].find("pub fn ") {
        let fn_start = pos + fn_rel + "pub fn ".len();
        let rest_fn = &body[fn_start..];
        let end = rest_fn.find('(').unwrap_or(rest_fn.len());
        let name = rest_fn[..end].trim();
        if !name.is_empty() {
            names.insert(name.to_string());
        }
        pos = fn_start + end;
    }
    names
}

fn is_entity_param_name(name: &str) -> bool {
    matches!(
        name,
        "ent_id" | "target_id" | "caster_id" | "ab_id" | "context_id" | "handle_id" | "start_id"
    )
}

fn is_entity_return_fn(name: &str) -> bool {
    matches!(
        name,
        "get_hero"
            | "create_unit"
            | "find_by_name"
            | "add_new_modifier"
            | "get_global"
            | "spawn_prop"
    )
}

fn is_bool_return_fn(name: &str) -> bool {
    name.starts_with("is_")
}

#[derive(Debug, Clone)]
enum SugarArg {
    Str { name: String },
    OutBytes { name: String },
    OutEntities { name: String },
    Vec3 { name: String },
    Entity { name: String },
    ThinkFn { name: String },
    Bool { name: String },
    Enum { name: String, ty: String },
    Raw { name: String, ty: String },
}

fn collapse_ffi_params(fn_name: &str, params: &[FfiParam]) -> (Vec<SugarArg>, Option<String>) {
    let mut args = Vec::new();
    let mut out_vec3_param: Option<String> = None;
    let mut i = 0usize;

    while i < params.len() {
        let cur = &params[i];

        // 1. (*_ptr: *const u8, *_len: usize) -> &str
        if i + 1 < params.len()
            && cur.ty == "*const u8"
            && params[i + 1].ty == "usize"
            && cur.name.ends_with("_ptr")
        {
            let base = cur.name.strip_suffix("_ptr").unwrap_or(&cur.name);
            let clean = if base == "ptr" { "s" } else { base };
            args.push(SugarArg::Str {
                name: clean.to_string(),
            });
            i += 2;
            continue;
        }
        if i + 1 < params.len()
            && cur.name == "ptr"
            && cur.ty == "*const u8"
            && params[i + 1].name == "len"
            && params[i + 1].ty == "usize"
        {
            args.push(SugarArg::Str {
                name: "s".to_string(),
            });
            i += 2;
            continue;
        }

        // 2. (out_ptr: *mut u8, out_cap: usize) -> &mut [u8]
        if i + 1 < params.len()
            && cur.ty == "*mut u8"
            && params[i + 1].ty == "usize"
        {
            args.push(SugarArg::OutBytes {
                name: "out_buf".to_string(),
            });
            i += 2;
            continue;
        }

        // 3. (out_ids_ptr: *mut i32, max_out: usize) -> &mut [Entity]
        if i + 1 < params.len()
            && cur.ty == "*mut i32"
            && params[i + 1].ty == "usize"
        {
            args.push(SugarArg::OutEntities {
                name: "out_buf".to_string(),
            });
            i += 2;
            continue;
        }

        // 4. (x: f32, y: f32, z: f32) -> Vec3
        if i + 2 < params.len()
            && cur.name == "x"
            && cur.ty == "f32"
            && params[i + 1].name == "y"
            && params[i + 1].ty == "f32"
            && params[i + 2].name == "z"
            && params[i + 2].ty == "f32"
        {
            args.push(SugarArg::Vec3 {
                name: "pos".to_string(),
            });
            i += 3;
            continue;
        }

        // 5. out_xyz: *mut f32 -> return Vec3
        if cur.name == "out_xyz" && cur.ty == "*mut f32" {
            out_vec3_param = Some(cur.name.clone());
            i += 1;
            continue;
        }

        // 6. fn_ptr: usize -> typed fn pointer
        if cur.name == "fn_ptr" && cur.ty == "usize" {
            if fn_name == "set_context_think_fn" {
                args.push(SugarArg::ThinkFn {
                    name: "cb".to_string(),
                });
            } else {
                args.push(SugarArg::Raw {
                    name: cur.name.clone(),
                    ty: cur.ty.clone(),
                });
            }
            i += 1;
            continue;
        }

        // 7. Entity / handle IDs -> Entity
        if cur.ty == "i32" && is_entity_param_name(&cur.name) {
            let clean = cur
                .name
                .strip_suffix("_id")
                .unwrap_or(&cur.name);
            let clean = match clean {
                "ent" => "ent",
                "ab" => "ability",
                other => other,
            };
            args.push(SugarArg::Entity {
                name: clean.to_string(),
            });
            i += 1;
            continue;
        }

        // 8. aggressive: i32 -> bool
        if cur.name == "aggressive" && cur.ty == "i32" {
            args.push(SugarArg::Bool {
                name: "aggressive".to_string(),
            });
            i += 1;
            continue;
        }

        // 8b. typed SDK enums
        if fn_name == "create_unit" && cur.name == "team" && cur.ty == "i32" {
            args.push(SugarArg::Enum {
                name: "team".to_string(),
                ty: "crate::enums::Team".to_string(),
            });
            i += 1;
            continue;
        }
        if fn_name == "link_lua_modifier" && cur.name == "motion" && cur.ty == "i32" {
            args.push(SugarArg::Enum {
                name: "motion".to_string(),
                ty: "crate::enums::LuaModifierMotion".to_string(),
            });
            i += 1;
            continue;
        }

        // 9. Fallback raw param
        args.push(SugarArg::Raw {
            name: cur.name.clone(),
            ty: cur.ty.clone(),
        });
        i += 1;
    }

    (args, out_vec3_param)
}

fn format_sugar_sig_and_call(
    sig: &FfiFnSig,
    args: &[SugarArg],
    out_vec3: bool,
    self_ent: bool,
) -> (Tokens<()>, Option<String>, Tokens<()>) {
    let mut param_list: Vec<Tokens<()>> = Vec::new();
    let mut call_args: Vec<Tokens<()>> = Vec::new();

    if self_ent {
        param_list.push(quote!(self));
    }

    for (idx, arg) in args.iter().enumerate() {
        if self_ent && idx == 0 {
            call_args.push(quote!(self.0));
            continue;
        }
        match arg {
            SugarArg::Str { name } => {
                param_list.push(quote!($(name): &str));
                call_args.push(quote!($(name).as_ptr(), $(name).len()));
            }
            SugarArg::OutBytes { name } => {
                param_list.push(quote!($(name): &mut [u8]));
                call_args.push(quote!($(name).as_mut_ptr(), $(name).len()));
            }
            SugarArg::OutEntities { name } => {
                param_list.push(quote!($(name): &mut [Entity]));
                call_args.push(quote!($(name).as_mut_ptr() as *mut i32, $(name).len()));
            }
            SugarArg::Vec3 { name } => {
                param_list.push(quote!($(name): Vec3));
                call_args.push(quote!($(name).x, $(name).y, $(name).z));
            }
            SugarArg::Entity { name } => {
                param_list.push(quote!($(name): Entity));
                call_args.push(quote!($(name).0));
            }
            SugarArg::ThinkFn { name } => {
                param_list.push(quote!($(name): fn(Entity) -> f32));
                call_args.push(quote!($(name) as usize));
            }
            SugarArg::Bool { name } => {
                param_list.push(quote!($(name): bool));
                call_args.push(quote!(if $(name) { 1 } else { 0 }));
            }
            SugarArg::Enum { name, ty } => {
                param_list.push(quote!($(name): $(ty)));
                call_args.push(quote!($(name) as i32));
            }
            SugarArg::Raw { name, ty } => {
                param_list.push(quote!($(name): $(ty)));
                call_args.push(quote!($(name)));
            }
        }
    }

    if out_vec3 {
        call_args.push(quote!(_out_xyz.as_mut_ptr()));
    }

    let ret_ty = if out_vec3 {
        Some("Vec3".to_string())
    } else if sig.ret.as_deref() == Some("i32") && is_entity_return_fn(&sig.name) {
        Some("Entity".to_string())
    } else if sig.ret.as_deref() == Some("i32") && is_bool_return_fn(&sig.name) {
        Some("bool".to_string())
    } else {
        sig.ret.clone()
    };

    let raw_name = &sig.name;
    let raw_call = quote!(crate::ffi::$raw_name($(for a in &call_args join (, ) => $a)));
    let body: Tokens<()> = if out_vec3 {
        quote! {
            let mut _out_xyz = [0.0f32; 3];
            unsafe { $raw_call; }
            Vec3::new(_out_xyz[0], _out_xyz[1], _out_xyz[2])
        }
    } else if sig.ret.as_deref() == Some("i32") && is_entity_return_fn(&sig.name) {
        quote!(Entity(unsafe { $raw_call }))
    } else if sig.ret.as_deref() == Some("i32") && is_bool_return_fn(&sig.name) {
        quote!((unsafe { $raw_call }) != 0)
    } else {
        quote!(unsafe { $raw_call })
    };

    let params_tok = quote!($(for p in &param_list join (, ) => $p));
    (params_tok, ret_ty, body)
}

fn emit_ffi_sugar_fn(
    sig: &FfiFnSig,
    manual_entity_methods: &std::collections::HashSet<String>,
    manual_game_fns: &std::collections::HashSet<String>,
    entity_tokens: &mut Tokens<()>,
    ffi_api_tokens: &mut Tokens<()>,
    game_api_tokens: &mut Tokens<()>,
) {
    let (args, out_vec3_param) = collapse_ffi_params(&sig.name, &sig.params);
    let out_vec3 = out_vec3_param.is_some();

    // 1. Always emit into `ffi_api` (typed wrapper over every raw `ffi::*` function)
    let (params_tok, ret_ty, body) = format_sugar_sig_and_call(sig, &args, out_vec3, false);
    let fn_name = &sig.name;
    let ret_tok: Tokens<()> = match &ret_ty {
        Some(r) => quote!( -> $r),
        None => Tokens::new(),
    };
    quote_in! { *ffi_api_tokens =>
        #[inline]
        pub fn $fn_name($(&params_tok))$(&ret_tok) {
            $(&body)
        }
    }

    // 2. Emit non-colliding `game_api` wrappers (skip http_* and table_* which have dedicated modules)
    let game_name = match sig.name.as_str() {
        "msg" => "print",
        "game_time" => "time",
        "get_hero" => "hero",
        "create_unit" => "spawn_unit",
        "link_lua_modifier" => "link_modifier",
        "get_global" => "global",
        other => other,
    };
    if !sig.name.starts_with("http_")
        && !sig.name.starts_with("table_")
        && !manual_game_fns.contains(game_name)
    {
        if sig.name == "find_units_in_radius" {
            quote_in! { *game_api_tokens =>
                #[inline]
                pub fn find_units_in_radius(
                    team: i32,
                    pos: Vec3,
                    radius: f32,
                    team_filter: i32,
                    type_filter: i32,
                    flag_filter: i32,
                    out_buf: &mut [Entity],
                ) -> usize {
                    if out_buf.is_empty() {
                        return 0;
                    }
                    let n = unsafe {
                        crate::ffi::find_units_in_radius(
                            team,
                            pos.x,
                            pos.y,
                            pos.z,
                            0,
                            radius,
                            team_filter,
                            type_filter,
                            flag_filter,
                            0,
                            0,
                            out_buf.as_mut_ptr() as *mut i32,
                            out_buf.len(),
                        )
                    };
                    if n <= 0 { 0 } else { (n as usize).min(out_buf.len()) }
                }
            }
        } else {
            quote_in! { *game_api_tokens =>
                #[inline]
                pub fn $game_name($params_tok)$ret_tok {
                    $body
                }
            }
        }

        if sig.name == "precache_unit" && !manual_game_fns.contains("precache_unit_in") {
            quote_in! { *game_api_tokens =>
                #[inline]
                pub fn precache_unit_in(name: &str, context: Option<Entity>) {
                    precache_unit(name, context.unwrap_or(Entity::NULL));
                }
            }
        }
    }

    // 3. Emit non-colliding `Entity` methods when the first parameter is an entity/ability/target handle
    let first_is_self_entity = matches!(
        sig.params.first(),
        Some(FfiParam { name, ty }) if ty == "i32" && matches!(name.as_str(), "ent_id" | "target_id" | "ab_id")
    );
    if first_is_self_entity {
        let method_name = match sig.name.as_str() {
            "get_origin" => "origin",
            "get_entindex" => "entindex",
            "get_health" => "health",
            "add_new_modifier" => "add_modifier",
            "move_to_position" => "move_to",
            "set_context_think" => "set_think",
            "set_context_think_fn" => "set_think_fn",
            "get_special_value_for" => "special_value",
            "get_cursor_position" => "cursor_position",
            "remove_entity" => "remove",
            other => other.strip_prefix("get_").unwrap_or(other),
        };
        if !manual_entity_methods.contains(method_name) {
            let (e_params, e_ret_ty, e_body) =
                format_sugar_sig_and_call(sig, &args, out_vec3, true);
            let e_ret_tok: Tokens<()> = match &e_ret_ty {
                Some(r) => quote!( -> $r),
                None => Tokens::new(),
            };
            let invalid_i32 = if method_name == "entindex" { "-1" } else { "0" };
            let checked_body = if e_ret_ty.as_deref() == Some("Entity") {
                quote! {
                    if !self.is_valid() {
                        return Entity::NULL;
                    }
                    $e_body
                }
            } else if e_ret_ty.as_deref() == Some("Vec3") {
                quote! {
                    if !self.is_valid() {
                        return Vec3::ZERO;
                    }
                    $e_body
                }
            } else if e_ret_ty.as_deref() == Some("i32") {
                quote! {
                    if !self.is_valid() {
                        return $invalid_i32;
                    }
                    $e_body
                }
            } else if e_ret_ty.as_deref() == Some("f32") {
                quote! {
                    if !self.is_valid() {
                        return 0.0;
                    }
                    $e_body
                }
            } else {
                quote! {
                    if self.is_valid() {
                        $e_body
                    }
                }
            };
            quote_in! { *entity_tokens =>
                #[inline]
                pub fn $method_name($e_params)$e_ret_tok {
                    $checked_body
                }
            }
        }
    }
}

fn emit_global_singletons(
    gen_srv: &str,
    gen_cli: &str,
    manual_game_fns: &std::collections::HashSet<String>,
    game_api_tokens: &mut Tokens<()>,
) -> Tokens<()> {
    const KNOWN_SINGLETONS: &[(&str, &str, &str, &str)] = &[
        ("CDOTAGameRules", "GameRules", "GameRules", "game_rules"),
        ("CDOTA_PlayerResource", "PlayerResource", "PlayerResource", "player_resource"),
        ("CScriptParticleManager", "ParticleManager", "ParticleManager", "particle_manager"),
        ("CEntities", "Entities", "Entities", "entities"),
        ("CScriptHeroList", "HeroList", "HeroList", "hero_list"),
        ("Convars", "Convars", "Convars", "convars"),
        ("GridNav", "GridNav", "GridNav", "grid_nav"),
        ("ProjectileManager", "ProjectileManager", "ProjectileManager", "projectile_manager"),
        ("CCustomGameEventManager", "CustomGameEventManager", "CustomGameEventManager", "custom_game_event_manager"),
        ("CCustomNetTableManager", "CustomNetTables", "CustomNetTables", "custom_net_tables"),
        ("CDOTATutorial", "Tutorial", "Tutorial", "tutorial"),
        ("SteamInfo", "SteamInfo", "SteamInfo", "steam_info"),
        ("CDebugOverlayScriptHelper", "DebugOverlay", "DebugOverlay", "debug_overlay"),
        ("CDOTAVoteSystem", "VoteSystem", "VoteSystem", "vote_system"),
        ("CDOTAGameManager", "GameManager", "GameManager", "game_manager"),
    ];

    let mut active: Vec<(&str, &str, &str)> = Vec::new();
    for &(class_name, variant, global_str, snake_fn) in KNOWN_SINGLETONS {
        let needle = format!("pub fn dota_m_{}_", class_name);
        if gen_srv.contains(&needle) || gen_cli.contains(&needle) {
            active.push((variant, global_str, snake_fn));
        }
    }

    let mut variants_tok = Tokens::<()>::new();
    let mut all_strs_tok = Tokens::<()>::new();
    let mut as_str_arms = Tokens::<()>::new();

    for &(variant, global_str, snake_fn) in &active {
        quote_in! { variants_tok =>
            $variant,
        }
        quote_in! { all_strs_tok =>
            $(quoted(global_str)),
        }
        quote_in! { as_str_arms =>
            Self::$variant => $(quoted(global_str)),
        }
        if !manual_game_fns.contains(snake_fn) {
            quote_in! { *game_api_tokens =>
                #[inline]
                pub fn $snake_fn() -> Entity {
                    Global::$variant.get()
                }
            }
        }
    }

    if !manual_game_fns.contains("global_of") {
        quote_in! { *game_api_tokens =>
            #[inline]
            pub fn global_of(g: Global) -> Entity {
                g.get()
            }
        }
    }

    quote! {
        #[derive(Copy, Clone, Debug, PartialEq, Eq)]
        pub enum Global {
            $variants_tok
        }

        impl Global {
            pub const ALL: &'static [&'static str] = &[
                $all_strs_tok
            ];

            #[inline]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $as_str_arms
                }
            }

            pub const fn is_valid_name(name: &str) -> bool {
                let target = name.as_bytes();
                let mut i = 0;
                while i < Self::ALL.len() {
                    let cand = Self::ALL[i].as_bytes();
                    if cand.len() == target.len() {
                        let mut j = 0;
                        let mut eq = true;
                        while j < cand.len() {
                            if cand[j] != target[j] {
                                eq = false;
                                break;
                            }
                            j += 1;
                        }
                        if eq {
                            return true;
                        }
                    }
                    i += 1;
                }
                false
            }

            #[inline]
            pub fn get(self) -> crate::entity::Entity {
                let s = self.as_str();
                crate::entity::Entity(unsafe { crate::ffi::get_global(s.as_ptr(), s.len()) })
            }
        }
    }
}

#[derive(Clone)]
struct ParsedSig {
    is_method: bool,
    name: String,
    params: Vec<(String, String)>,
    ret: Option<String>,
}

fn parse_generated_sigs(src: &str) -> (Vec<ParsedSig>, Vec<ParsedSig>) {
    let mut api_sigs = Vec::new();
    let mut entity_sigs = Vec::new();
    let mut in_api = false;
    let mut in_entity = false;

    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("pub mod api") {
            in_api = true;
            in_entity = false;
            continue;
        }
        if trimmed.starts_with("impl ") && trimmed.contains("Entity") {
            in_entity = true;
            in_api = false;
            continue;
        }
        if trimmed == "}" {
            in_api = false;
            in_entity = false;
            continue;
        }
        if !(in_api || in_entity) || !trimmed.starts_with("pub fn ") {
            continue;
        }
        let Some(open) = trimmed.find('(') else { continue };
        let Some(close) = trimmed[open + 1..].find(')') else { continue };
        let name = trimmed["pub fn ".len()..open].trim().to_string();
        let params_raw = &trimmed[open + 1..open + 1 + close];
        let after_paren = &trimmed[open + 1 + close + 1..];
        let body_start = after_paren.find('{').unwrap_or(after_paren.len());
        let ret_raw = after_paren[..body_start].trim();
        let ret = ret_raw
            .strip_prefix("->")
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty());

        let mut is_method = false;
        let mut params = Vec::new();
        for p in params_raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            if p == "self" {
                is_method = true;
                continue;
            }
            if let Some((pname, pty)) = p.split_once(':') {
                params.push((pname.trim().to_string(), pty.trim().to_string()));
            }
        }

        let sig = ParsedSig { is_method, name, params, ret };
        if in_api {
            api_sigs.push(sig);
        } else {
            entity_sigs.push(sig);
        }
    }
    (api_sigs, entity_sigs)
}

fn sugar_name(raw_name: &str, existing: &std::collections::HashSet<String>) -> Option<String> {
    if raw_name == "remove_ability_by_handle" {
        return Some("drop_ability".to_string());
    }
    if raw_name == "get_spawn_group_handle" {
        return Some("spawn_group".to_string());
    }
    if raw_name == "get_active_spawn_group_handle" {
        return Some("active_spawn_group".to_string());
    }
    if raw_name == "unload_spawn_group_by_handle" {
        return Some("unload_spawn_group".to_string());
    }
    if raw_name == "on_projectile_hit_handle" {
        return Some("on_projectile_hit_proj".to_string());
    }
    if raw_name == "on_projectile_think_handle" {
        return Some("on_projectile_think_proj".to_string());
    }
    if raw_name == "get_entity_handle" {
        return Some("as_handle".to_string());
    }
    let candidate = raw_name
        .strip_suffix("_by_handle")
        .or_else(|| raw_name.strip_suffix("_handle"))?
        .to_string();
    if existing.contains(&candidate) {
        Some(format!("{candidate}_ent"))
    } else {
        Some(candidate)
    }
}

fn map_handle_param(raw_name: &str, pname: &str, pty: &str) -> (String, String, String) {
    if pty == "i32" && (raw_name.contains("spawn_group") || pname.to_lowercase().contains("spawngroup")) {
        let arg = if pname.starts_with("arg") { "group" } else { pname };
        return (arg.to_string(), "crate::entity::SpawnGroup".to_string(), format!("{arg}.0"));
    }
    if pty == "i32" && pname == "iProjectileHandle" {
        return ("projectile".to_string(), "crate::entity::ProjectileHandle".to_string(), "projectile.0".to_string());
    }
    let clean_name = pname
        .strip_prefix("h")
        .filter(|s| !s.is_empty() && s.chars().next().is_some_and(|c| c.is_uppercase()))
        .map(|s| {
            let mut c = s.chars();
            let first = c.next().unwrap().to_lowercase().to_string();
            format!("{first}{}", c.as_str())
        })
        .unwrap_or_else(|| pname.to_string());
    (clean_name.clone(), pty.to_string(), clean_name)
}

fn map_handle_ret(raw_name: &str, rty: &Option<String>) -> (Option<String>, bool) {
    match rty.as_deref() {
        Some("i32") if raw_name.contains("spawn_group") => {
            (Some("crate::entity::SpawnGroup".to_string()), true)
        }
        other => (other.map(str::to_string), false),
    }
}

fn emit_sugar_block(
    sigs: &[ParsedSig],
    is_entity: bool,
    api_mod: &str,
    cfg_attr: &str,
    existing: &std::collections::HashSet<String>,
) -> Vec<Tokens<()>> {
    let mut out = Vec::new();
    let mut emitted = std::collections::HashSet::new();

    for sig in sigs {
        if !sig.name.ends_with("_handle") && !sig.name.ends_with("_by_handle") {
            continue;
        }
        let Some(wrapper_name) = sugar_name(&sig.name, existing) else { continue };
        if !emitted.insert(wrapper_name.clone()) {
            continue;
        }

        let mut param_decls = Vec::new();
        let mut call_args = Vec::new();
        if sig.is_method {
            param_decls.push("self".to_string());
        }
        for (pname, pty) in &sig.params {
            let (clean, mapped_ty, call_expr) = map_handle_param(&sig.name, pname, pty);
            param_decls.push(format!("{clean}: {mapped_ty}"));
            call_args.push(call_expr);
        }

        let (mapped_ret, wrap_spawn_group) = map_handle_ret(&sig.name, &sig.ret);
        let ret_sig = mapped_ret
            .as_ref()
            .map(|r| format!(" -> {r}"))
            .unwrap_or_default();
        let raw_call = if is_entity {
            format!("self.{}({})", sig.name, call_args.join(", "))
        } else {
            format!("{api_mod}::{}({})", sig.name, call_args.join(", "))
        };
        let body = if wrap_spawn_group {
            format!("crate::entity::SpawnGroup({raw_call})")
        } else {
            raw_call
        };

        let decl = format!(
            "{cfg_attr} #[inline] pub fn {wrapper_name}({}){ret_sig} {{ {body} }}",
            param_decls.join(", ")
        );
        out.push(quote!($decl));
    }
    out
}

fn generate_handle_sugar(out_dir: &PathBuf) {
    println!("cargo:rerun-if-changed=src/generated.rs");
    println!("cargo:rerun-if-changed=src/generated_client.rs");

    let srv_src = fs::read_to_string("src/generated.rs").unwrap_or_default();
    let cli_src = fs::read_to_string("src/generated_client.rs").unwrap_or_default();

    let (srv_api, srv_ent) = parse_generated_sigs(&srv_src);
    let (cli_api, cli_ent) = parse_generated_sigs(&cli_src);

    let mut srv_api_names: std::collections::HashSet<String> =
        srv_api.iter().map(|s| s.name.clone()).collect();
    srv_api_names.insert("precache_unit".to_string());
    let srv_ent_names: std::collections::HashSet<String> =
        srv_ent.iter().map(|s| s.name.clone()).collect();

    let cli_api_names: std::collections::HashSet<String> =
        cli_api.iter().map(|s| s.name.clone()).collect();
    let cli_ent_names: std::collections::HashSet<String> =
        cli_ent.iter().map(|s| s.name.clone()).collect();

    let srv_ent_methods = emit_sugar_block(
        &srv_ent,
        true,
        "crate::generated::api",
        "#[cfg(feature = \"server\")]",
        &srv_ent_names,
    );
    let cli_ent_methods = emit_sugar_block(
        &cli_ent,
        true,
        "crate::generated_client::api",
        "#[cfg(all(feature = \"client\", not(feature = \"server\")))]",
        &cli_ent_names,
    );
    let srv_api_fns = emit_sugar_block(
        &srv_api,
        false,
        "crate::generated::api",
        "#[cfg(feature = \"server\")]",
        &srv_api_names,
    );
    let cli_api_fns = emit_sugar_block(
        &cli_api,
        false,
        "crate::generated_client::api",
        "#[cfg(all(feature = \"client\", not(feature = \"server\")))]",
        &cli_api_names,
    );

    let tokens: Tokens<()> = quote! {
        impl crate::entity::Entity {
            $(for m in &srv_ent_methods join ($['\r']) => $m)
            $(for m in &cli_ent_methods join ($['\r']) => $m)
        }

        pub mod handle_api {
            #[allow(unused_imports)]
            use crate::entity::{Entity, SpawnGroup, ProjectileHandle};
            #[allow(unused_imports)]
            use crate::math::Vec3;

            $(for f in &srv_api_fns join ($['\r']) => $f)
            $(for f in &cli_api_fns join ($['\r']) => $f)
        }
    };

    let dest = out_dir.join("generated_handles.rs");
    fs::write(dest, tokens.to_file_string().expect("genco format failed"))
        .expect("failed to write generated_handles.rs");
}

struct ClassNode {
    name: String,
    extend: Option<String>,
    client_name: Option<String>,
}

struct ClassMethodSig {
    class_name: String,
    method_name: String,
    params: Vec<(String, String)>,
    ret: Option<String>,
}

fn parse_class_methods(
    src: &str,
    raw_prefix: &str,
    known_classes: &[(String, String)], // (lookup_prefix, canonical_class_name) sorted by prefix len desc
) -> Vec<ClassMethodSig> {
    let mut out = Vec::new();
    let mut in_entity = false;

    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("impl ") && trimmed.contains("Entity") {
            in_entity = true;
            continue;
        }
        if trimmed == "}" {
            in_entity = false;
            continue;
        }
        if !in_entity || !trimmed.starts_with("pub fn ") {
            continue;
        }
        let Some(raw_pos) = trimmed.find(raw_prefix) else {
            continue;
        };
        let after_prefix = &trimmed[raw_pos + raw_prefix.len()..];
        let Some((_, canonical_class)) = known_classes
            .iter()
            .find(|(pfx, _)| after_prefix.starts_with(pfx.as_str()))
        else {
            continue;
        };

        let Some(open) = trimmed.find('(') else { continue };
        let Some(close) = trimmed[open + 1..].find(')') else { continue };
        let method_name = trimmed["pub fn ".len()..open].trim().to_string();
        let params_raw = &trimmed[open + 1..open + 1 + close];
        let after_paren = &trimmed[open + 1 + close + 1..];
        let body_start = after_paren.find('{').unwrap_or(after_paren.len());
        let ret_raw = after_paren[..body_start].trim();
        let ret = ret_raw
            .strip_prefix("->")
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty());

        let mut params = Vec::new();
        for p in params_raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            if p == "self" || p == "&self" {
                continue;
            }
            if let Some((pname, pty)) = p.split_once(':') {
                params.push((pname.trim().to_string(), pty.trim().to_string()));
            }
        }

        out.push(ClassMethodSig {
            class_name: canonical_class.clone(),
            method_name,
            params,
            ret,
        });
    }
    out
}

fn format_class_method(sig: &ClassMethodSig, cfg_attr: &str) -> String {
    let mut param_decls = vec!["&self".to_string()];
    let mut call_args = Vec::new();
    for (pname, pty) in &sig.params {
        if pty == "Entity" {
            param_decls.push(format!("{pname}: impl Into<Entity>"));
            call_args.push(format!("{pname}.into()"));
        } else {
            param_decls.push(format!("{pname}: {pty}"));
            call_args.push(pname.clone());
        }
    }
    let ret_sig = sig
        .ret
        .as_ref()
        .map(|r| format!(" -> {r}"))
        .unwrap_or_default();
    format!(
        "{cfg_attr} #[inline(always)] pub fn {}({}){ret_sig} {{ self.as_entity().{}({}) }}",
        sig.method_name,
        param_decls.join(", "),
        sig.method_name,
        call_args.join(", "),
    )
}

fn generate_class_hierarchy(out_dir: &PathBuf) {
    println!("cargo:rerun-if-changed=data/class_hierarchy.txt");
    let raw = fs::read_to_string("data/class_hierarchy.txt").unwrap_or_default();

    let mut nodes: Vec<ClassNode> = Vec::new();
    for line in raw.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let mut parts = l.split('|');
        let name = parts.next().unwrap_or("").trim().to_string();
        if name.is_empty() {
            continue;
        }
        let extend = parts
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let client_name = parts
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        nodes.push(ClassNode {
            name,
            extend,
            client_name,
        });
    }

    let mut lookup: Vec<(String, String)> = Vec::new();
    for n in &nodes {
        lookup.push((format!("{}_", n.name), n.name.clone()));
        if let Some(ref cli) = n.client_name {
            if cli != &n.name {
                lookup.push((format!("{cli}_"), n.name.clone()));
            }
        }
    }
    lookup.sort_by(|a, b| b.0.len().cmp(&a.0.len()));

    let srv_src = fs::read_to_string("src/generated.rs").unwrap_or_default();
    let cli_src = fs::read_to_string("src/generated_client.rs").unwrap_or_default();
    let srv_methods = parse_class_methods(&srv_src, "raw::dota_m_", &lookup);
    let cli_methods = parse_class_methods(&cli_src, "raw::dota_cm_", &lookup);

    let mut srv_by_class: std::collections::BTreeMap<String, Vec<ClassMethodSig>> =
        std::collections::BTreeMap::new();
    for m in srv_methods {
        srv_by_class.entry(m.class_name.clone()).or_default().push(m);
    }
    let mut cli_by_class: std::collections::BTreeMap<String, Vec<ClassMethodSig>> =
        std::collections::BTreeMap::new();
    for m in cli_methods {
        cli_by_class.entry(m.class_name.clone()).or_default().push(m);
    }

    let mut lines: Vec<String> = Vec::new();
    lines.push("// AUTO-GENERATED BY dota2_rust_sdk/build.rs FROM data/class_hierarchy.txt — DO NOT EDIT.".to_string());
    lines.push("use core::ops::Deref;".to_string());
    lines.push("use crate::entity::Entity;".to_string());
    lines.push("use crate::math::Vec3;".to_string());

    for n in &nodes {
        let name = &n.name;
        if let Some(ref parent) = n.extend {
            lines.push(format!(
                "#[repr(transparent)] #[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)] pub struct {name}(pub {parent});"
            ));
            lines.push(format!(
                "impl Deref for {name} {{ type Target = {parent}; #[inline(always)] fn deref(&self) -> &Self::Target {{ &self.0 }} }}"
            ));
            lines.push(format!(
                "impl From<{name}> for {parent} {{ #[inline(always)] fn from(v: {name}) -> Self {{ v.0 }} }}"
            ));
            lines.push(format!(
                "impl {name} {{ #[inline(always)] pub const fn from_entity(entity: Entity) -> Self {{ Self({parent}::from_entity(entity)) }} #[inline(always)] pub const fn as_entity(&self) -> Entity {{ self.0.as_entity() }} }}"
            ));
        } else {
            lines.push(format!(
                "#[repr(transparent)] #[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)] pub struct {name}(pub Entity);"
            ));
            lines.push(format!(
                "impl {name} {{ #[inline(always)] pub const fn from_entity(entity: Entity) -> Self {{ Self(entity) }} #[inline(always)] pub const fn as_entity(&self) -> Entity {{ self.0 }} }}"
            ));
        }
        lines.push(format!(
            "impl From<{name}> for Entity {{ #[inline(always)] fn from(v: {name}) -> Self {{ v.as_entity() }} }}"
        ));
        lines.push(format!(
            "impl From<Entity> for {name} {{ #[inline(always)] fn from(e: Entity) -> Self {{ Self::from_entity(e) }} }}"
        ));

        let mut method_lines = Vec::new();
        let mut seen_srv = std::collections::HashSet::new();
        seen_srv.insert("from_entity".to_string());
        seen_srv.insert("as_entity".to_string());
        if let Some(ms) = srv_by_class.get(name) {
            for m in ms {
                if seen_srv.insert(m.method_name.clone()) {
                    method_lines.push(format_class_method(m, "#[cfg(feature = \"server\")]"));
                }
            }
        }

        let mut seen_cli = std::collections::HashSet::new();
        seen_cli.insert("from_entity".to_string());
        seen_cli.insert("as_entity".to_string());
        if let Some(ms) = cli_by_class.get(name) {
            for m in ms {
                if seen_cli.insert(m.method_name.clone()) {
                    method_lines.push(format_class_method(
                        m,
                        "#[cfg(all(feature = \"client\", not(feature = \"server\")))]",
                    ));
                }
            }
        }

        if !method_lines.is_empty() {
            lines.push(format!("impl {name} {{"));
            lines.extend(method_lines);
            lines.push("}".to_string());
        }
    }

    let dest = out_dir.join("generated_hierarchy.rs");
    fs::write(dest, lines.join("\n")).expect("failed to write generated_hierarchy.rs");
}
