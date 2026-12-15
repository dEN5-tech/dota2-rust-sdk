use crate::entity::Entity;
use crate::ffi;
use crate::math::Vec3;

/// RAII handle to a Lua table stored in `_dota_handles` on the Dota 2 host.
pub struct LuaTable {
    id: i32,
}

impl LuaTable {
    pub fn new() -> Self {
        Self {
            id: unsafe { ffi::table_new() },
        }
    }

    pub const fn as_entity(&self) -> Entity {
        Entity(self.id)
    }

    pub fn set_int(&self, key: &str, val: i32) -> &Self {
        if self.id > 0 {
            unsafe { ffi::table_set_int(self.id, key.as_ptr(), key.len(), val) };
        }
        self
    }

    pub fn set_float(&self, key: &str, val: f32) -> &Self {
        if self.id > 0 {
            unsafe { ffi::table_set_float(self.id, key.as_ptr(), key.len(), val) };
        }
        self
    }

    pub fn set_bool(&self, key: &str, val: bool) -> &Self {
        if self.id > 0 {
            unsafe {
                ffi::table_set_bool(self.id, key.as_ptr(), key.len(), if val { 1 } else { 0 });
            }
        }
        self
    }

    pub fn set_str(&self, key: &str, val: &str) -> &Self {
        if self.id > 0 {
            unsafe {
                ffi::table_set_str(
                    self.id,
                    key.as_ptr(),
                    key.len(),
                    val.as_ptr(),
                    val.len(),
                );
            }
        }
        self
    }

    pub fn set_entity(&self, key: &str, val: Entity) -> &Self {
        if self.id > 0 {
            unsafe { ffi::table_set_handle(self.id, key.as_ptr(), key.len(), val.0) };
        }
        self
    }

    pub fn set_vec3(&self, key: &str, val: Vec3) -> &Self {
        if self.id > 0 {
            unsafe {
                ffi::table_set_vec3(self.id, key.as_ptr(), key.len(), val.x, val.y, val.z);
            }
        }
        self
    }

    /// Transfers ownership of the underlying host handle without freeing it on drop.
    pub fn into_entity(self) -> Entity {
        let id = self.id;
        core::mem::forget(self);
        Entity(id)
    }
}

impl Default for LuaTable {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for LuaTable {
    fn drop(&mut self) {
        if self.id > 0 {
            unsafe { ffi::table_free(self.id) };
            self.id = 0;
        }
    }
}

include!(concat!(env!("OUT_DIR"), "/generated_tables.rs"));
