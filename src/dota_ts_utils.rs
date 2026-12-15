//! Idiomatic Rust mimicry of `dota_ts_utils` (`BaseAbility`, `BaseItem`, `BaseModifier`,
//! motion modifier traits, `register_ability!`, `register_modifier!`, `register_entity_function!`)
//! backed by `dota2_rust_sdk` FFI (`Spider/Targets/LuaJITDota` WASM-to-LuaJIT runtime).

use crate::entity::Entity;
use crate::enums::LuaModifierMotion;
use crate::ffi;
use crate::math::Vec3;

/// Rust equivalent of `dota_ts_utils.BaseAbility` (wrapping `CDOTA_Ability_Lua`).
pub trait BaseAbility: Default {
    const NAME: &'static str;

    fn spawn(&mut self, _ability: Entity) {}
    fn precache(&self, _context: Entity) {}
    fn on_spell_start(&mut self, _ability: Entity) {}
    fn on_upgrade(&mut self, _ability: Entity) {}
    fn get_cast_range(&self, _ability: Entity, _location: Vec3, _target: Entity) -> f32 {
        0.0
    }
    fn get_cooldown(&self, _ability: Entity, _level: i32) -> f32 {
        0.0
    }
    fn get_mana_cost(&self, _ability: Entity, _level: i32) -> i32 {
        0
    }
}

/// Rust equivalent of `dota_ts_utils.BaseItem` (wrapping `CDOTA_Item_Lua`).
pub trait BaseItem: BaseAbility {}

/// Rust equivalent of `dota_ts_utils.BaseModifier` (wrapping `CDOTA_Modifier_Lua`).
pub trait BaseModifier: Default {
    const NAME: &'static str;
    const MOTION: LuaModifierMotion = LuaModifierMotion::None;
    const FILE_PATH: &'static str = "";
    const HIDDEN: bool = false;
    const DEBUFF: bool = false;
    const PURGABLE: bool = true;
    const TEXTURE: Option<&'static str> = None;
    const STATES: &'static [(i32, bool)] = &[];
    const PROPERTIES: &'static [(i32, &'static str, i32)] = &[];

    fn is_hidden(&self) -> bool {
        Self::HIDDEN
    }
    fn is_debuff(&self) -> bool {
        Self::DEBUFF
    }
    fn is_purgable(&self) -> bool {
        Self::PURGABLE
    }
    fn on_created(&mut self, _modifier: Entity, _params: Entity) {}
    fn on_refresh(&mut self, _modifier: Entity, _params: Entity) {}
    fn on_destroy(&mut self, _modifier: Entity) {}
    fn on_interval_think(&mut self, _modifier: Entity) {}

    /// Equivalent to TypeScript `BaseModifier.apply(target, caster, ability, modifierTable)`.
    fn apply(
        target: Entity,
        caster: Entity,
        _ability: Option<Entity>,
        duration: f32,
    ) -> Entity {
        target.add_modifier(caster, Self::NAME, duration)
    }
}

/// Rust equivalent of `BaseModifierMotionHorizontal` (`CDOTA_Modifier_Lua_Horizontal_Motion`).
pub trait BaseModifierMotionHorizontal: BaseModifier {
    fn update_horizontal_motion(&mut self, _modifier: Entity, _me: Entity, _dt: f32) {}
    fn on_horizontal_motion_interrupted(&mut self, _modifier: Entity) {}
}

/// Rust equivalent of `BaseModifierMotionVertical` (`CDOTA_Modifier_Lua_Vertical_Motion`).
pub trait BaseModifierMotionVertical: BaseModifier {
    fn update_vertical_motion(&mut self, _modifier: Entity, _me: Entity, _dt: f32) {}
    fn on_vertical_motion_interrupted(&mut self, _modifier: Entity) {}
}

/// Rust equivalent of `BaseModifierMotionBoth` (`CDOTA_Modifier_Lua_Motion_Both`).
pub trait BaseModifierMotionBoth: BaseModifier {
    fn update_horizontal_motion(&mut self, _modifier: Entity, _me: Entity, _dt: f32) {}
    fn on_horizontal_motion_interrupted(&mut self, _modifier: Entity) {}
    fn update_vertical_motion(&mut self, _modifier: Entity, _me: Entity, _dt: f32) {}
    fn on_vertical_motion_interrupted(&mut self, _modifier: Entity) {}
}

/// Registers a modifier's Lua proxy path and motion type in the Dota 2 engine (`LinkLuaModifier`).
pub fn register_modifier<M: BaseModifier>(file_name: Option<&str>) {
    let path = file_name.unwrap_or(M::FILE_PATH);
    unsafe {
        ffi::link_lua_modifier(
            M::NAME.as_ptr(),
            M::NAME.len(),
            path.as_ptr(),
            path.len(),
            M::MOTION as i32,
        );
    }
}

/// Macro mimicking `@registerAbility()` — exports `Spawn` and `OnSpellStart` hooks
/// for the LuaJIT WASM host (`Spider/Targets/LuaJITDota`).
#[macro_export]
macro_rules! register_ability {
    ($ty:ty, $spawn_export:ident, $spell_start_export:ident) => {
        $crate::dota_export! {
            fn $spawn_export(ability_ent_id: i32) {
                let mut instance = <$ty as ::core::default::Default>::default();
                <$ty as $crate::dota_ts_utils::BaseAbility>::spawn(
                    &mut instance,
                    $crate::entity::Entity(ability_ent_id),
                );
            }

            fn $spell_start_export(ability_ent_id: i32) {
                let mut instance = <$ty as ::core::default::Default>::default();
                <$ty as $crate::dota_ts_utils::BaseAbility>::on_spell_start(
                    &mut instance,
                    $crate::entity::Entity(ability_ent_id),
                );
            }
        }
    };
}

/// Macro mimicking `@registerModifier()` — exports `OnCreated` / `OnDestroy` hooks
/// and provides a `link()` helper calling `LinkLuaModifier`.
#[macro_export]
macro_rules! register_modifier {
    ($ty:ty, $created_export:ident, $destroy_export:ident) => {
        $crate::dota_export! {
            fn $created_export(modifier_ent_id: i32, params_ent_id: i32) {
                let mut instance = <$ty as ::core::default::Default>::default();
                <$ty as $crate::dota_ts_utils::BaseModifier>::on_created(
                    &mut instance,
                    $crate::entity::Entity(modifier_ent_id),
                    $crate::entity::Entity(params_ent_id),
                );
            }

            fn $destroy_export(modifier_ent_id: i32) {
                let mut instance = <$ty as ::core::default::Default>::default();
                <$ty as $crate::dota_ts_utils::BaseModifier>::on_destroy(
                    &mut instance,
                    $crate::entity::Entity(modifier_ent_id),
                );
            }
        }
    };
}

/// Macro mimicking `registerEntityFunction(name, fn)` for Hammer / trigger entity scripts.
#[macro_export]
macro_rules! register_entity_function {
    ($fn_name:ident, |$arg:ident| $body:block) => {
        $crate::dota_export! {
            fn $fn_name($arg: i32) $body
        }
    };
}


/// Helper for `export_base_modifier!` to build a Lua-readable `CheckState` table via SDK FFI.
pub fn build_check_state_table(states: &[(i32, bool)]) -> i32 {
    if states.is_empty() {
        return 0;
    }
    let tid = unsafe { ffi::table_new() };
    for &(st, val) in states {
        let mut buf = [0u8; 16];
        let key = fmt_i32(st, &mut buf);
        unsafe { ffi::table_set_bool(tid, key.as_ptr(), key.len(), if val { 1 } else { 0 }) };
    }
    tid
}

/// Helper for `export_base_modifier!` to build a Lua-readable `DeclareFunctions` table via SDK FFI.
pub fn build_declare_functions_table(props: &[(i32, &'static str, i32)]) -> i32 {
    if props.is_empty() {
        return 0;
    }
    let tid = unsafe { ffi::table_new() };
    for (idx, &(prop, _, _)) in props.iter().enumerate() {
        let mut buf = [0u8; 16];
        let key = fmt_i32((idx + 1) as i32, &mut buf);
        unsafe { ffi::table_set_int(tid, key.as_ptr(), key.len(), prop) };
    }
    tid
}

/// Helper for `export_base_modifier!` to pack `GetTexture` string into a handle table.
pub fn build_texture_table(texture: Option<&str>) -> i32 {
    let Some(tex) = texture else { return 0 };
    let tid = unsafe { ffi::table_new() };
    let key = b"v";
    unsafe { ffi::table_set_str(tid, key.as_ptr(), key.len(), tex.as_ptr(), tex.len()) };
    tid
}

fn fmt_i32(mut n: i32, buf: &mut [u8; 16]) -> &str {
    if n == 0 {
        buf[0] = b'0';
        return unsafe { ::core::str::from_utf8_unchecked(&buf[..1]) };
    }
    let neg = n < 0;
    if neg {
        n = -n;
    }
    let mut i = buf.len();
    while n > 0 {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    if neg {
        i -= 1;
        buf[i] = b'-';
    }
    unsafe { ::core::str::from_utf8_unchecked(&buf[i..]) }
}

/// Exports `BaseModifier` hooks (`IsHidden`, `IsDebuff`, `IsPurgable`, `GetTexture`,
/// `CheckState`, `DeclareFunctions`, plus property getters) to WASM for Spider LuaJIT emission.
#[macro_export]
macro_rules! export_base_modifier {
    ($ty:ty $(, [$($prop_method:ident),* $(,)?])?) => {
        $crate::paste::paste! {
            $crate::dota_export! {
                fn [<$ty __IsHidden>](_mod_id: i32) -> i32 {
                    let instance = <$ty as ::core::default::Default>::default();
                    if <$ty as $crate::dota_ts_utils::BaseModifier>::is_hidden(&instance) { 1 } else { 0 }
                }

                fn [<$ty __IsDebuff>](_mod_id: i32) -> i32 {
                    let instance = <$ty as ::core::default::Default>::default();
                    if <$ty as $crate::dota_ts_utils::BaseModifier>::is_debuff(&instance) { 1 } else { 0 }
                }

                fn [<$ty __IsPurgable>](_mod_id: i32) -> i32 {
                    let instance = <$ty as ::core::default::Default>::default();
                    if <$ty as $crate::dota_ts_utils::BaseModifier>::is_purgable(&instance) { 1 } else { 0 }
                }

                fn [<$ty __GetTexture>](_mod_id: i32) -> i32 {
                    $crate::dota_ts_utils::build_texture_table(
                        <$ty as $crate::dota_ts_utils::BaseModifier>::TEXTURE
                    )
                }

                fn [<$ty __CheckState>](_mod_id: i32) -> i32 {
                    $crate::dota_ts_utils::build_check_state_table(
                        <$ty as $crate::dota_ts_utils::BaseModifier>::STATES
                    )
                }

                fn [<$ty __DeclareFunctions>](_mod_id: i32) -> i32 {
                    $crate::dota_ts_utils::build_declare_functions_table(
                        <$ty as $crate::dota_ts_utils::BaseModifier>::PROPERTIES
                    )
                }

                $($(
                    fn [<$ty __ $prop_method>](_mod_id: i32) -> i32 {
                        let method_name = stringify!($prop_method);
                        for &(_prop, m, val) in <$ty as $crate::dota_ts_utils::BaseModifier>::PROPERTIES {
                            if m == method_name {
                                return val;
                            }
                        }
                        0
                    }
                )*)?
            }
        }
    };
}
