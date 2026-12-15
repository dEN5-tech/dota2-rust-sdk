use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{json, Value};

const DEFAULT_SPEC_JSON: &str = include_str!("../spec/dota_kv_spec.json");

#[derive(Debug, Clone)]
pub struct KvSpec {
    pub kv_key_enums: BTreeMap<String, Vec<String>>,
    pub kv3_types: BTreeSet<String>,
}

impl KvSpec {
    pub fn empty() -> Self {
        Self {
            kv_key_enums: BTreeMap::new(),
            kv3_types: BTreeSet::new(),
        }
    }

    pub fn builtin() -> Result<Self, String> {
        let mut spec = Self::empty();
        spec.merge_json_str(DEFAULT_SPEC_JSON)?;
        Ok(spec)
    }

    pub fn load_from_path(path: &Path) -> Result<Self, String> {
        let mut spec = Self::empty();
        if path.is_dir() {
            let mut entries: Vec<_> = fs::read_dir(path)
                .map_err(|e| format!("Failed to read spec dir {}: {e}", path.display()))?
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.extension()
                        .and_then(|s| s.to_str())
                        .map(|s| s.eq_ignore_ascii_case("json"))
                        .unwrap_or(false)
                })
                .collect();
            entries.sort();
            if entries.is_empty() {
                return Err(format!("No .json spec/schema files found in {}", path.display()));
            }
            for file in entries {
                let raw = fs::read_to_string(&file)
                    .map_err(|e| format!("Failed to read {}: {e}", file.display()))?;
                spec.merge_json_str(&raw)
                    .map_err(|e| format!("In {}: {e}", file.display()))?;
            }
        } else {
            let raw = fs::read_to_string(path)
                .map_err(|e| format!("Failed to read spec {}: {e}", path.display()))?;
            spec.merge_json_str(&raw)?;
        }
        Ok(spec)
    }

    pub fn merge_json_str(&mut self, raw: &str) -> Result<(), String> {
        let val: Value = serde_json::from_str(raw).map_err(|e| format!("Invalid JSON: {e}"))?;
        let obj = val
            .as_object()
            .ok_or_else(|| "Spec JSON root must be an object".to_string())?;

        if let Some(enums_obj) = obj.get("kv_key_enums").and_then(|v| v.as_object()) {
            for (k, arr) in enums_obj {
                if let Some(items) = arr.as_array() {
                    let vals: Vec<String> = items
                        .iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect();
                    self.kv_key_enums.insert(k.clone(), vals);
                }
            }
        }

        if let Some(types_arr) = obj.get("kv3_types").and_then(|v| v.as_array()) {
            for item in types_arr {
                if let Some(s) = item.as_str() {
                    self.kv3_types.insert(s.to_string());
                }
            }
        }

        if let Some(defs) = obj.get("$defs").and_then(|v| v.as_object()) {
            let def_to_kv_key = [
                ("AbilityBehaviorFlag", "AbilityBehavior"),
                ("UnitTargetTeam", "AbilityUnitTargetTeam"),
                ("UnitTargetType", "AbilityUnitTargetType"),
                ("DamageType", "AbilityUnitDamageType"),
                ("SpellImmunityType", "SpellImmunityType"),
                ("FieldType", "var_type"),
                ("AttackCapability", "AttackCapabilities"),
                ("MovementCapability", "MovementCapabilities"),
                ("HullSize", "BoundsHullName"),
                ("UnitRelationshipClass", "UnitRelationshipClass"),
                ("AttributePrimary", "AttributePrimary"),
                ("ItemShareability", "ItemShareability"),
                ("ItemDeclaration", "ItemDeclarations"),
                ("ItemQuality", "ItemQuality"),
            ];
            for (def_name, kv_key) in def_to_kv_key {
                if let Some(enum_arr) = defs
                    .get(def_name)
                    .and_then(|d| d.get("enum"))
                    .and_then(|e| e.as_array())
                {
                    let vals: Vec<String> = enum_arr
                        .iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect();
                    self.kv_key_enums.insert(kv_key.to_string(), vals);
                }
            }
            if let Some(kv3_arr) = defs
                .get("KV3SpecificType")
                .and_then(|d| d.get("enum"))
                .and_then(|e| e.as_array())
            {
                for item in kv3_arr {
                    if let Some(s) = item.as_str() {
                        self.kv3_types.insert(s.to_string());
                    }
                }
            }
        }

        Ok(())
    }

    pub fn to_pretty_json(&self) -> Result<String, String> {
        let kv3_list: Vec<&String> = self.kv3_types.iter().collect();
        let out = json!({
            "version": 1,
            "kv_key_enums": self.kv_key_enums,
            "kv3_types": kv3_list,
        });
        serde_json::to_string_pretty(&out).map_err(|e| format!("Serialize error: {e}"))
    }
}
