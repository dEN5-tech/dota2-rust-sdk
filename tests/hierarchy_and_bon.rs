#![cfg(feature = "server")]

#[no_mangle]
extern "C" fn table_free(_id: i32) {}

use core::mem::size_of;
use dota2_rust_sdk::entity::Entity;
use dota2_rust_sdk::math::Vec3;
use dota2_rust_sdk::tables::{ApplyDamageTable, LinearProjectileTable};
use dota2_rust_sdk::types::{
    CBaseEntity, CDOTABaseAbility, CDOTA_BaseNPC, CDOTA_BaseNPC_Hero,
};

#[test]
fn hierarchy_is_zero_cost_transparent() {
    assert_eq!(size_of::<Entity>(), 4);
    assert_eq!(size_of::<CBaseEntity>(), 4);
    assert_eq!(size_of::<CDOTA_BaseNPC>(), 4);
    assert_eq!(size_of::<CDOTA_BaseNPC_Hero>(), 4);
    assert_eq!(size_of::<CDOTABaseAbility>(), 4);

    let hero = CDOTA_BaseNPC_Hero::from_entity(Entity(42));
    let npc: &CDOTA_BaseNPC = &hero;
    let base: &CBaseEntity = npc;
    assert_eq!(base.as_entity(), Entity(42));
    assert_eq!(Entity::from(hero), Entity(42));
}

#[test]
fn bon_builders_accept_hierarchy_types() {
    let hero = CDOTA_BaseNPC_Hero::from_entity(Entity(10));
    let target = CDOTA_BaseNPC::from_entity(Entity(20));
    let ability = CDOTABaseAbility::from_entity(Entity(30));

    let dmg = ApplyDamageTable::builder()
        .victim(target)
        .attacker(hero)
        .damage(150.0)
        .damage_type(2)
        .ability(ability)
        .build();
    assert_eq!(dmg.victim, Entity(20));
    assert_eq!(dmg.attacker, Entity(10));
    assert_eq!(dmg.ability, Some(Entity(30)));
    assert_eq!(dmg.damage, 150.0);

    let proj = LinearProjectileTable::builder()
        .effect_name("particles/test.vpcf")
        .spawn_origin(Vec3::ZERO)
        .distance(900.0)
        .start_radius(80.0)
        .end_radius(80.0)
        .unit_target_team(2)
        .unit_target_type(19)
        .velocity(Vec3::new(1000.0, 0.0, 0.0))
        .source(hero)
        .ability(ability)
        .build();
    assert_eq!(proj.source, Some(Entity(10)));
    assert_eq!(proj.ability, Some(Entity(30)));
}

#[allow(dead_code)]
fn compile_check_deref_chain_methods(hero: CDOTA_BaseNPC_Hero, target: CDOTA_BaseNPC) {
    // Methods resolved through Deref chain:
    let _hp: i32 = hero.get_health();       // CBaseEntity
    let _lvl: i32 = hero.get_level();       // CDOTA_BaseNPC
    let _str: f32 = hero.get_strength();    // CDOTA_BaseNPC_Hero
    let _ = ApplyDamageTable::builder()
        .victim(target)
        .attacker(hero)
        .damage(100.0 + _str)
        .damage_type(2)
        .build()
        .apply();
}
