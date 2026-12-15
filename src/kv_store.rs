use crate::game;
use crate::tables::LuaTable;

/// Replicated match-scoped KV store backed by Dota 2 `CustomNetTables` (Server -> Clients).
/// The table name must be declared in `dist/scripts/custom_net_tables.txt`.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct MatchNetTable {
    name: &'static str,
}

impl MatchNetTable {
    pub const fn new(name: &'static str) -> Self {
        Self { name }
    }

    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Writes an existing `LuaTable` under `key` and replicates it to all clients.
    pub fn set_table(&self, key: &str, value: &LuaTable) -> bool {
        let mgr = game::global("CustomNetTables");
        if !mgr.is_valid() {
            return false;
        }
        mgr.set_table_value(self.name, key, value.as_entity())
    }

    /// Allocates a temporary `LuaTable`, populates it via `build`, and replicates it to clients.
    pub fn set_with<F: FnOnce(&LuaTable)>(&self, key: &str, build: F) -> bool {
        let tbl = LuaTable::new();
        build(&tbl);
        self.set_table(key, &tbl)
    }

    /// Convenience helper for publishing `{ value = val }`.
    pub fn set_int(&self, key: &str, val: i32) -> bool {
        self.set_with(key, |t| {
            t.set_int("value", val);
        })
    }

    /// Convenience helper for publishing `{ value = val }`.
    pub fn set_str(&self, key: &str, val: &str) -> bool {
        self.set_with(key, |t| {
            t.set_str("value", val);
        })
    }
}
