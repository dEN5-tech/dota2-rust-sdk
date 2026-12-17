#![no_std]

extern crate alloc;

#[cfg(feature = "panic_handler")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[macro_export]
macro_rules! dota_export {
    ($(
        $(#[$meta:meta])*
        $vis:vis fn $name:ident($($arg:ident : $ty:ty),* $(,)?) $(-> $ret:ty)? $body:block
    )*) => {
        $(
            $(#[$meta])*
            #[no_mangle]
            pub extern "C" fn $name($($arg : $ty),*) $(-> $ret)? $body
        )*
    };
}

pub use bon;
pub use paste;
pub mod ability_def;
pub mod dota_ts_utils;
pub mod types;
#[cfg(feature = "server")]
pub mod generated;
#[cfg(feature = "server")]
pub mod http;
#[cfg(feature = "server")]
pub mod dota_net;
#[cfg(feature = "server")]
pub mod dota_socket;
#[cfg(feature = "server")]
pub mod kv_store;
#[cfg(feature = "server")]
pub mod timers;
pub mod runtime;
pub mod tables;
#[cfg(all(feature = "client", not(feature = "server")))]
pub mod generated_client;

mod generated_handles {
    #[allow(unused_imports)]
    use crate::entity::Entity;
    #[allow(unused_imports)]
    use crate::math::Vec3;
    include!(concat!(env!("OUT_DIR"), "/generated_handles.rs"));
}

pub mod generated_ffi_sugar {
    #[allow(unused_imports)]
    use crate::entity::Entity;
    #[allow(unused_imports)]
    use crate::math::Vec3;
    include!(concat!(env!("OUT_DIR"), "/generated_ffi_sugar.rs"));
}
pub use generated_ffi_sugar::{ffi_api, Global};

#[macro_export]
macro_rules! dota_global {
    ($name:literal) => {{
        const _: () = assert!(
            $crate::Global::is_valid_name($name),
            concat!("Unknown Dota 2 global singleton: ", $name)
        );
        $crate::game::global($name)
    }};
}

pub mod core_libs {
    pub use glam;
    pub use hecs;
}

pub mod ffi {
    #[link(wasm_import_module = "dota")]
    extern "C" {
        pub fn msg(ptr: *const u8, len: usize);
        pub fn random_int(min: i32, max: i32) -> i32;
        pub fn random_float(min: f32, max: f32) -> f32;
        pub fn game_time() -> f32;
        pub fn is_paused() -> i32;
        pub fn get_hero(player_idx: i32) -> i32;
        pub fn get_origin(ent_id: i32, out_xyz: *mut f32);
        pub fn create_unit(
            name_ptr: *const u8,
            name_len: usize,
            x: f32,
            y: f32,
            z: f32,
            team: i32,
        ) -> i32;
        pub fn get_entindex(ent_id: i32) -> i32;
        pub fn set_health(ent_id: i32, hp: i32);
        pub fn get_health(ent_id: i32) -> i32;
        pub fn find_by_name(start_id: i32, name_ptr: *const u8, name_len: usize) -> i32;
        pub fn link_lua_modifier(
            name_ptr: *const u8,
            name_len: usize,
            path_ptr: *const u8,
            path_len: usize,
            motion: i32,
        );
        pub fn add_new_modifier(
            target_id: i32,
            caster_id: i32,
            name_ptr: *const u8,
            name_len: usize,
            duration: f32,
        ) -> i32;
        pub fn precache_unit(name_ptr: *const u8, name_len: usize, context_id: i32);
        pub fn move_to_position(ent_id: i32, x: f32, y: f32, z: f32, aggressive: i32);
        pub fn set_context_think(
            ent_id: i32,
            export_ptr: *const u8,
            export_len: usize,
            initial_delay: f32,
        );
        pub fn http_create(
            method_ptr: *const u8,
            method_len: usize,
            url_ptr: *const u8,
            url_len: usize,
        ) -> i32;
        pub fn http_set_header(
            req_id: i32,
            key_ptr: *const u8,
            key_len: usize,
            val_ptr: *const u8,
            val_len: usize,
        );
        pub fn http_set_param(
            req_id: i32,
            key_ptr: *const u8,
            key_len: usize,
            val_ptr: *const u8,
            val_len: usize,
        );
        pub fn http_set_raw_body(
            req_id: i32,
            ct_ptr: *const u8,
            ct_len: usize,
            body_ptr: *const u8,
            body_len: usize,
        );
        pub fn http_set_timeout(req_id: i32, timeout_ms: i32);
        pub fn http_send(
            req_id: i32,
            export_ptr: *const u8,
            export_len: usize,
            out_ptr: *mut u8,
            out_cap: usize,
        ) -> i32;
        pub fn table_new() -> i32;
        pub fn table_free(tbl_id: i32);
        pub fn table_set_int(tbl_id: i32, key_ptr: *const u8, key_len: usize, val: i32);
        pub fn table_set_float(tbl_id: i32, key_ptr: *const u8, key_len: usize, val: f32);
        pub fn table_set_bool(tbl_id: i32, key_ptr: *const u8, key_len: usize, val: i32);
        pub fn table_set_str(
            tbl_id: i32,
            key_ptr: *const u8,
            key_len: usize,
            val_ptr: *const u8,
            val_len: usize,
        );
        pub fn table_set_handle(tbl_id: i32, key_ptr: *const u8, key_len: usize, handle_id: i32);
        pub fn table_set_vec3(
            tbl_id: i32,
            key_ptr: *const u8,
            key_len: usize,
            x: f32,
            y: f32,
            z: f32,
        );
        pub fn get_special_value_for(ab_id: i32, key_ptr: *const u8, key_len: usize) -> f32;
        pub fn get_cursor_position(ab_id: i32, out_xyz: *mut f32);
        pub fn find_units_in_radius(
            team: i32,
            x: f32,
            y: f32,
            z: f32,
            cache_id: i32,
            radius: f32,
            team_filter: i32,
            type_filter: i32,
            flag_filter: i32,
            order: i32,
            can_grow_cache: i32,
            out_ids_ptr: *mut i32,
            max_out: usize,
        ) -> i32;
        pub fn get_global(name_ptr: *const u8, name_len: usize) -> i32;
        pub fn listen_npc_spawned(export_ptr: *const u8, export_len: usize) -> i32;
        pub fn listen_game_rules_state_change(export_ptr: *const u8, export_len: usize) -> i32;
        pub fn listen_level_up(export_ptr: *const u8, export_len: usize) -> i32;
        pub fn listen_entity_killed(export_ptr: *const u8, export_len: usize) -> i32;
        pub fn set_context_think_fn(ent_id: i32, fn_ptr: usize, initial_delay: f32);
        pub fn listen_rpc_bridge_request(
            export_ptr: *const u8,
            export_len: usize,
            out_ptr: *mut u8,
            out_cap: usize,
        ) -> i32;
        pub fn send_rpc_bridge_response(
            player_id: i32,
            rpc_id: i32,
            json_ptr: *const u8,
            json_len: usize,
        ) -> i32;
        pub fn listen_rpc_bridge_client_reply(
            export_ptr: *const u8,
            export_len: usize,
            out_ptr: *mut u8,
            out_cap: usize,
        ) -> i32;
        pub fn send_rpc_bridge_client_call(
            player_id: i32,
            rpc_id: i32,
            method_ptr: *const u8,
            method_len: usize,
            payload_ptr: *const u8,
            payload_len: usize,
        ) -> i32;
        pub fn spawn_prop(
            model_ptr: *const u8,
            model_len: usize,
            x: f32,
            y: f32,
            z: f32,
            scale: f32,
            yaw: f32,
        ) -> i32;
        pub fn remove_entity(ent_id: i32);
        pub fn set_hero_position(ent_id: i32, x: f32, y: f32, z: f32);
        pub fn center_camera(x: f32, y: f32, z: f32);
        pub fn add_fow_viewer(team_id: i32, x: f32, y: f32, z: f32, radius: f32, duration: f32);
    }
}

pub mod enums {
    #[repr(i32)]
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub enum Team {
        Goodguys = 2,
        Badguys = 3,
        Neutrals = 4,
        NoTeam = 5,
        Custom1 = 6,
        Custom2 = 7,
        Custom3 = 8,
        Custom4 = 9,
        Custom5 = 10,
        Custom6 = 11,
        Custom7 = 12,
        Custom8 = 13,
        DraftPool = 14,
    }

    #[repr(i32)]
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub enum LuaModifierMotion {
        None = 0,
        Horizontal = 1,
        Vertical = 2,
        Both = 3,
    }
}

pub mod math {
    #[repr(C)]
    #[derive(Copy, Clone, Debug, Default, PartialEq)]
    pub struct Vec3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }

    impl Vec3 {
        pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };

        pub const fn new(x: f32, y: f32, z: f32) -> Self {
            Self { x, y, z }
        }

        pub fn offset(self, dx: f32, dy: f32, dz: f32) -> Self {
            Self {
                x: self.x + dx,
                y: self.y + dy,
                z: self.z + dz,
            }
        }

        pub fn dist_sq(self, other: Self) -> f32 {
            let dx = self.x - other.x;
            let dy = self.y - other.y;
            let dz = self.z - other.z;
            dx * dx + dy * dy + dz * dz
        }
    }
}

pub mod entity {
    #[repr(transparent)]
    #[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
    pub struct Entity(pub i32);

    #[repr(transparent)]
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub struct SpawnGroup(pub i32);

    #[repr(transparent)]
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub struct ProjectileHandle(pub i32);

    impl Entity {
        pub const NULL: Self = Self(0);

        #[inline]
        pub fn is_valid(self) -> bool {
            self.0 != 0
        }

        #[inline]
        pub fn as_opt(self) -> Option<Self> {
            self.is_valid().then_some(self)
        }
    }
}

pub mod game {
    pub use crate::generated_handles::handle_api::*;
    pub use crate::generated_ffi_sugar::game_api::*;
}

pub mod prelude {
    pub use crate::ability_def::*;
    pub use crate::dota_ts_utils::{
        register_modifier as link_modifier, BaseAbility, BaseItem, BaseModifier,
        BaseModifierMotionBoth, BaseModifierMotionHorizontal, BaseModifierMotionVertical,
    };
    pub use crate::{export_base_modifier, register_ability, register_entity_function, register_modifier};
    pub use crate::core_libs;
    pub use crate::dota_export;
    pub use crate::runtime;
    pub use crate::entity::Entity;
    pub use crate::enums::{LuaModifierMotion, Team};
    pub use crate::{dota_global, game, Global};
    #[cfg(feature = "server")]
    pub use crate::generated::{api, dota_enums};
    #[cfg(feature = "server")]
    pub use crate::http;
    #[cfg(feature = "server")]
    pub use crate::dota_socket::{
        with_socket_io, NamespaceEmitter, RoomEmitter, SocketContext, SocketIoServer, SOCKET_IO,
    };
    #[cfg(feature = "server")]
    pub use crate::dota_net::{
        with_net_server, Channel, DotaNetServer, MatchNetEvent, OutgoingPacket, PlayerId,
        NET_SERVER,
    };
    #[cfg(feature = "server")]
    pub use crate::kv_store::MatchNetTable;
    #[cfg(feature = "server")]
    pub use crate::timers::{
        tick_global as tick_timers, with_timers, TimerClock, TimerManager, TimerOptions, TIMERS,
        TIMERS_THINK_INTERVAL,
    };
    #[cfg(all(feature = "client", not(feature = "server")))]
    pub use crate::generated_client::{api, dota_enums};
    pub use crate::math::Vec3;
    pub use crate::tables::*;
}
