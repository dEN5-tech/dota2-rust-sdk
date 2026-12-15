# dota2-rust-sdk

`#![no_std]` Rust SDK, project wizard, and universal LuaJIT bundler for Dota 2 custom games compiled via [Spider (`lua-jit-dota` target)](https://github.com/dEN5-tech/Spider).

## Features

- **100% game-agnostic Dota 2 VScript API** — typed Rust wrappers for server (`generated.rs`, 1,614 documented methods) and client (`generated_client.rs`, 409 documented methods) with Valve/ModDota Rustdoc comments.
- **Compile-time validated globals & RAII Lua tables** — `dota_global!("PlayerResource")`, `LuaTable`, `Entity`, `Vec3`, `Team`, `dota_enums`.
- **Built-in `#![no_std]` runtime utilities** — `FastWasmHeap`, `hecs` ECS helper, `timers`, `http`, `kv_store`, `dota_net`, `dota_socket`, `dota_ts_utils`, `ability_def`.
- **CLI Wizard & Bundler (`dota2-rust`)** — scaffolds new Dota 2 Rust addons, links `game/dota_addons/<name>` and `content/dota_addons/<name>`, auto-downloads `spider-cli` from GitHub Releases, splits LuaJIT runtime chunks, generates `addon_game_mode.lua` / `addon_init.lua` / modifier & ability stubs, and compiles Panorama assets.

## Install CLI

```powershell
cargo install --git https://github.com/dEN5-tech/dota2-rust-sdk --features cli
```

## Quick Start

```powershell
# 1. Create and link a new Dota 2 custom game in the current directory
dota2-rust new

# 2. Build server + client WASM -> Spider LuaJIT + entrypoints + Panorama
cd my_dota_addon
dota2-rust build --compile-panorama
```

Then launch in the Dota 2 console:

```text
dota_launch_custom_game my_dota_addon main
```
