extern crate alloc;

use dota_kv_macro::{kv1, kv1_npc, kv3, kv3_noheader};

#[test]
fn kv1_token_stream_dsl_works() {
    let kv: &'static str = kv1! {
        "TestRoot" {
            "key" "val" [$WIN32]
            BaseClass "npc_dota_creature"
            Scale 1.25
        }
    };
    assert!(kv.contains("\"TestRoot\""));
    assert!(kv.contains("\"key\"\t\t\"val\" [$WIN32]"));
    assert!(kv.contains("\"Scale\"\t\t\"1.25\""));
}

#[test]
fn kv1_npc_token_stream_validates_dota_enums() {
    let ability_kv: &'static str = kv1_npc! {
        "DOTAAbilities" {
            "rust_fireball" {
                "BaseClass" "ability_lua"
                "AbilityBehavior" "DOTA_ABILITY_BEHAVIOR_UNIT_TARGET | DOTA_ABILITY_BEHAVIOR_AOE"
                "AbilityUnitDamageType" "DAMAGE_TYPE_MAGICAL"
            }
        }
    };
    assert!(ability_kv.contains("\"rust_fireball\""));
}

#[test]
fn kv3_token_stream_dsl_works() {
    let doc: &'static str = kv3! {
        model = resource:"models/heroes/axe/axe.vmdl",
        pos = vector:[ 1.0, 2.0, 3.0 ],
        blob = #[ 00 FF ],
        sub = subclass:{ a = 1, b = true },
    };
    assert!(doc.contains("<!-- kv3 encoding:text:version"));
    assert!(doc.contains("resource:\"models/heroes/axe/axe.vmdl\""));
    assert!(doc.contains("#[ 00 FF ]"));

    let nh: &'static str = kv3_noheader! {
        enabled = true,
        count = 42,
    };
    assert!(!nh.contains("<!-- kv3"));
    assert!(nh.contains("count = 42"));
}

#[test]
fn kv1_string_interpolation_still_works() {
    let dmg = 250;
    let dyn_kv = kv1!(
        dmg: dmg,
        r#"
"TestRoot"
{
    "damage" "{dmg}"
}
"#
    );
    assert!(dyn_kv.contains("\"250\""));
}

pub struct AbilitiesKv;

kv1_npc! {
    <AbilitiesKv>
    "DOTAAbilities" {
        "rust_fireball" {
            "BaseClass" "ability_lua"
            "AbilityBehavior" "DOTA_ABILITY_BEHAVIOR_UNIT_TARGET | DOTA_ABILITY_BEHAVIOR_AOE"
            "AbilityUnitDamageType" "DAMAGE_TYPE_MAGICAL"
            "AbilityCooldown" "8.0"
        }
    }
}

#[test]
fn kv1_npc_generic_type_binding_works() {
    assert_eq!(AbilitiesKv::RUST_FIREBALL.id, "rust_fireball");
    assert_eq!(AbilitiesKv::RUST_FIREBALL.base_class, "ability_lua");
    assert_eq!(AbilitiesKv::RUST_FIREBALL.ability_cooldown, "8.0");
    assert_eq!(AbilitiesKv::get_field("rust_fireball", "AbilityUnitDamageType"), Some("DAMAGE_TYPE_MAGICAL"));
    assert!(AbilitiesKv::RAW.contains("rust_fireball"));
    assert_eq!(AbilitiesKv::IDS, &["rust_fireball"]);
}
