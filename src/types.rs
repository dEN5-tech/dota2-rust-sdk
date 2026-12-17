//! Zero-cost `#[repr(transparent)]` Dota 2 VScript class hierarchy with `Deref` inheritance.
//! Auto-generated from `data/class_hierarchy.txt` (68 `extend` links, 97 classes).
#![allow(non_camel_case_types, non_snake_case, dead_code, unused_imports)]

include!(concat!(env!("OUT_DIR"), "/generated_hierarchy.rs"));
