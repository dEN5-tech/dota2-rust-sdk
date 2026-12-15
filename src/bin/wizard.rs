use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const SDK_DIR: &str = env!("CARGO_MANIFEST_DIR");
const SDK_GIT_URL: &str = "https://github.com/dEN5-tech/dota2-rust-sdk";
const SPIDER_RELEASE_URL: &str =
    "https://github.com/dEN5-tech/Spider/releases/download/v0.1.0-dota/spider-cli-windows-x86_64.exe";

fn spider_cache_path() -> PathBuf {
    if let Ok(local_app) = env::var("LOCALAPPDATA") {
        return PathBuf::from(local_app)
            .join("dota2-rust-sdk")
            .join("spider-cli.exe");
    }
    env::temp_dir().join("dota2-rust-sdk").join("spider-cli.exe")
}

fn download_spider_cli(dest: &Path) -> io::Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    println!("  Downloading spider-cli from GitHub Release ({SPIDER_RELEASE_URL})...");
    let ps_cmd = format!(
        "Remove-Item Env:\\HTTP_PROXY, Env:\\HTTPS_PROXY, Env:\\ALL_PROXY -ErrorAction SilentlyContinue; \
         $ProgressPreference = 'SilentlyContinue'; \
         Invoke-WebRequest -Uri '{}' -OutFile '{}'",
        SPIDER_RELEASE_URL,
        dest.to_string_lossy().replace('\'', "''")
    );
    let status = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_cmd])
        .env_remove("HTTP_PROXY")
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .status()?;
    if !status.success() || !dest.exists() {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            "Failed to download spider-cli from GitHub Release",
        ));
    }
    Ok(())
}

fn ensure_spider_cli(local_fallback: &Path) -> PathBuf {
    let cached = spider_cache_path();
    if cached.exists() && fs::metadata(&cached).map(|m| m.len() > 100_000).unwrap_or(false) {
        return cached;
    }
    match download_spider_cli(&cached) {
        Ok(()) => {
            println!("  [OK] Cached spider-cli at {}", cached.display());
            cached
        }
        Err(e) => {
            eprintln!("  [WARN] Could not download spider-cli ({e}), falling back to local path");
            local_fallback.to_path_buf()
        }
    }
}

struct WizardConfig {
    name: String,
    title: String,
    map_name: String,
    with_panorama: bool,
    link_to_dota: bool,
    local_sdk: bool,
    dota_dir: PathBuf,
}

fn detect_dota2_dir() -> PathBuf {
    if let Ok(from_env) = env::var("DOTA2_DIR") {
        let p = PathBuf::from(from_env);
        if p.exists() {
            return p;
        }
    }
    let candidates = [
        r"C:\Program Files (x86)\Steam\steamapps\common\dota 2 beta",
        r"C:\Program Files\Steam\steamapps\common\dota 2 beta",
        r"D:\SteamLibrary\steamapps\common\dota 2 beta",
        r"E:\SteamLibrary\steamapps\common\dota 2 beta",
    ];
    for c in candidates {
        let p = PathBuf::from(c);
        if p.join("game").join("dota").exists() {
            return p;
        }
    }
    PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\common\dota 2 beta")
}

fn prompt_line(label: &str, default: &str) -> String {
    print!("{label} [{default}]: ");
    let _ = io::stdout().flush();
    let mut buf = String::new();
    if io::stdin().read_line(&mut buf).is_ok() {
        let trimmed = buf.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    default.to_string()
}

fn prompt_bool(label: &str, default: bool) -> bool {
    let hint = if default { "Y/n" } else { "y/N" };
    print!("{label} [{hint}]: ");
    let _ = io::stdout().flush();
    let mut buf = String::new();
    if io::stdin().read_line(&mut buf).is_ok() {
        let t = buf.trim().to_ascii_lowercase();
        if t == "y" || t == "yes" || t == "1" || t == "д" || t == "да" {
            return true;
        }
        if t == "n" || t == "no" || t == "0" || t == "н" || t == "нет" {
            return false;
        }
    }
    default
}

fn sanitize_addon_name(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if ch == '_' || ch == '-' || ch == ' ' {
            if !out.ends_with('_') && !out.is_empty() {
                out.push('_');
            }
        }
    }
    let out = out.trim_matches('_').to_string();
    if out.is_empty() || out.chars().next().unwrap().is_ascii_digit() {
        format!("dota_addon_{out}")
    } else {
        out
    }
}

fn write_file(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)
}

fn create_dir_junction(link_path: &Path, target_path: &Path) -> io::Result<()> {
    if let Some(parent) = link_path.parent() {
        fs::create_dir_all(parent)?;
    }
    if link_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("Target link path already exists: {}", link_path.display()),
        ));
    }
    #[cfg(windows)]
    {
        let status = Command::new("cmd")
            .args([
                "/C",
                "mklink",
                "/J",
                &link_path.to_string_lossy(),
                &target_path.to_string_lossy(),
            ])
            .status()?;
        if !status.success() {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                format!("mklink /J failed for {}", link_path.display()),
            ));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        std::os::unix::fs::symlink(target_path, link_path)
    }
}

fn print_help() {
    println!(
        r#"dota2-rust-new — Dota 2 Rust SDK Project Wizard

USAGE:
  dota2-rust-new [OPTIONS]

OPTIONS:
  --name <addon_name>     Addon/project directory name (snake_case)
  --title <display_name>  Display title for addoninfo & localization
  --map <map_name>        Default map name (default: main)
  --dota-dir <path>       Path to 'dota 2 beta' installation
  --no-panorama           Skip Panorama UI scaffolding
  --no-link               Do not create game/content junctions in Dota 2
  --local-sdk             Use local path dependency instead of GitHub SDK
  --yes, -y               Non-interactive mode (accept defaults)
  --help, -h              Show this help
"#
    );
}

fn parse_args() -> Result<Option<WizardConfig>, String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut name: Option<String> = None;
    let mut title: Option<String> = None;
    let mut map_name: Option<String> = None;
    let mut dota_dir: Option<PathBuf> = None;
    let mut with_panorama: Option<bool> = None;
    let mut link_to_dota: Option<bool> = None;
    let mut local_sdk = false;
    let mut non_interactive = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(None);
            }
            "-y" | "--yes" => non_interactive = true,
            "--no-panorama" => with_panorama = Some(false),
            "--no-link" => link_to_dota = Some(false),
            "--local-sdk" => local_sdk = true,
            "--name" => {
                i += 1;
                name = Some(args.get(i).ok_or("--name requires a value")?.clone());
            }
            "--title" => {
                i += 1;
                title = Some(args.get(i).ok_or("--title requires a value")?.clone());
            }
            "--map" => {
                i += 1;
                map_name = Some(args.get(i).ok_or("--map requires a value")?.clone());
            }
            "--dota-dir" => {
                i += 1;
                dota_dir = Some(PathBuf::from(
                    args.get(i).ok_or("--dota-dir requires a value")?,
                ));
            }
            other => return Err(format!("Unknown argument: {other}")),
        }
        i += 1;
    }

    let detected_dota = dota_dir.unwrap_or_else(detect_dota2_dir);

    let cfg = if non_interactive {
        let raw_name = name.unwrap_or_else(|| "my_dota_addon".to_string());
        let clean_name = sanitize_addon_name(&raw_name);
        WizardConfig {
            title: title.unwrap_or_else(|| clean_name.replace('_', " ")),
            name: clean_name,
            map_name: map_name.unwrap_or_else(|| "main".to_string()),
            with_panorama: with_panorama.unwrap_or(true),
            link_to_dota: link_to_dota.unwrap_or(true),
            local_sdk,
            dota_dir: detected_dota,
        }
    } else {
        println!("\n=== Dota 2 Rust SDK Project Wizard ===");
        println!("  SDK repo: {SDK_GIT_URL}\n");
        let raw_name = match name {
            Some(n) => n,
            None => prompt_line("Addon / project name", "my_dota_addon"),
        };
        let clean_name = sanitize_addon_name(&raw_name);
        let default_title = clean_name
            .split('_')
            .filter(|s| !s.is_empty())
            .map(|w| {
                let mut c = w.chars();
                match c.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        let title = match title {
            Some(t) => t,
            None => prompt_line("Display title", &default_title),
        };
        let map_name = match map_name {
            Some(m) => m,
            None => prompt_line("Default map name", "main"),
        };
        let with_panorama = match with_panorama {
            Some(v) => v,
            None => prompt_bool("Include Panorama UI scaffold?", true),
        };
        let link_to_dota = match link_to_dota {
            Some(v) => v,
            None => prompt_bool("Link project directly to Dota 2 game/ & content/ addons?", true),
        };
        let dota_dir = if link_to_dota {
            let s = prompt_line("Dota 2 directory", &detected_dota.to_string_lossy());
            PathBuf::from(s)
        } else {
            detected_dota
        };

        WizardConfig {
            name: clean_name,
            title,
            map_name,
            with_panorama,
            link_to_dota,
            local_sdk,
            dota_dir,
        }
    };

    Ok(Some(cfg))
}

fn main() {
    let cfg = match parse_args() {
        Ok(Some(c)) => c,
        Ok(None) => return,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };

    let cwd = env::current_dir().expect("cannot determine current working directory");
    let project_dir = cwd.join(&cfg.name);
    if project_dir.exists() {
        eprintln!(
            "Error: target directory already exists: {}",
            project_dir.display()
        );
        std::process::exit(1);
    }

    let sdk_path = PathBuf::from(SDK_DIR);
    let workspace_root = sdk_path.parent().unwrap_or(&sdk_path);

    let to_toml_path = |p: &Path| p.to_string_lossy().replace('\\', "/");

    let local_spider_fallback = workspace_root
        .join("Spider")
        .join("target")
        .join("release")
        .join("spider-cli.exe");
    let _spider_exe_path = ensure_spider_cli(&local_spider_fallback);

    let sdk_deps = if cfg.local_sdk {
        let mut s = format!(
            "dota2_rust_sdk = {{ path = \"{}\", default-features = false }}\n\
             dota_modifier_macro = {{ path = \"{}\" }}\n",
            to_toml_path(&sdk_path),
            to_toml_path(&sdk_path.join("crates").join("dota_modifier_macro")),
        );
        if cfg.with_panorama {
            s.push_str(&format!(
                "dota_panorama_builder = {{ path = \"{}\" }}\n",
                to_toml_path(&sdk_path.join("crates").join("dota_panorama_builder")),
            ));
        }
        s
    } else {
        let mut s = format!(
            "dota2_rust_sdk = {{ git = \"{SDK_GIT_URL}\", branch = \"main\", default-features = false }}\n\
             dota_modifier_macro = {{ git = \"{SDK_GIT_URL}\", branch = \"main\" }}\n"
        );
        if cfg.with_panorama {
            s.push_str(&format!(
                "dota_panorama_builder = {{ git = \"{SDK_GIT_URL}\", branch = \"main\" }}\n"
            ));
        }
        s
    };

    let cargo_toml = format!(
        r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[features]
default = ["server"]
server = ["dota2_rust_sdk/server"]
client = ["dota2_rust_sdk/client"]

[dependencies]
{sdk_deps}
[profile.release]
opt-level = "z"
lto = true
panic = "abort"
strip = true
"#,
        name = cfg.name,
        sdk_deps = sdk_deps,
    );

    let cargo_config = r#"[build]
target = "wasm32-unknown-unknown"
"#;

    let panorama_mod_decl = if cfg.with_panorama {
        "#[cfg(feature = \"server\")]\npub mod panorama;\n"
    } else {
        ""
    };

    let lib_rs = format!(
        r#"#![no_std]

extern crate alloc;

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {{
    loop {{}}
}}

use dota2_rust_sdk::prelude::*;

pub mod abilities;
{panorama_mod_decl}
#[cfg(feature = "server")]
dota_export! {{
    fn dota_precache(_context_id: i32) {{
        game::print("[{title}] Precache complete.\n");
    }}

    fn dota_activate() {{
        dota2_rust_sdk::runtime::ensure_heap();
        let gr = game::game_rules();
        if gr.is_valid() {{
            gr.set_custom_game_setup_auto_launch_delay(3.0);
            gr.set_hero_selection_time(15.0);
            gr.set_pre_game_time(5.0);
        }}
        game::print("[{title}] Hello World from Rust-First Dota 2 SDK!\n");
    }}
}}

#[cfg(all(feature = "client", not(feature = "server")))]
dota_export! {{
    fn dota_client_activate() {{
        dota2_rust_sdk::runtime::ensure_heap();
    }}
}}
"#,
        panorama_mod_decl = panorama_mod_decl,
        title = cfg.title,
    );

    let abilities_rs = r#"//! Rust-first Dota 2 custom abilities & tooltips.
//! `dota2-rust build` automatically compiles every `AbilityDef` here into:
//!   - `dist/scripts/npc/npc_abilities_custom.txt` (with `AbilityValues`)
//!   - `dist/resource/addon_english.txt` & `addon_russian.txt`
//!   - `dist/panorama/localization/addon_english.txt` & `addon_russian.txt`

use dota2_rust_sdk::prelude::*;

pub const HELLO_FROST_BOLT: AbilityDef = AbilityDef {
    name: "hello_frost_bolt",
    texture: "drow_ranger_frost_arrows",
    behavior: AbilityBehavior::PASSIVE,
    target_team: TargetTeam::Enemy,
    target_type: TargetType::HeroBasic,
    damage_type: DamageType::Magical,
    spell_immunity: SpellImmunity::EnemiesNo,
    cast_range: "700",
    cooldown: "6 5 4 3",
    mana_cost: "50",
    cast_point: "0.2",
    specials: &[
        AbilitySpecial {
            key: "bonus_damage",
            field_type: FieldType::Integer,
            values: "60 110 160 220",
            en_label: "BONUS DAMAGE:",
            ru_label: "ДОП. УРОН:",
        },
        AbilitySpecial {
            key: "slow_pct",
            field_type: FieldType::Integer,
            values: "20 30 40 50",
            en_label: "%MOVEMENT SLOW:",
            ru_label: "%ЗАМЕДЛЕНИЕ:",
        },
    ],
    locale: AbilityLocale {
        en_name: "Frost Bolt",
        en_desc: "Empowers attacks with frost, dealing %bonus_damage% bonus magical damage and slowing movement by %slow_pct%%%.",
        en_summary: "Deals %bonus_damage% bonus magical damage and slows.",
        ru_name: "Ледяной болт",
        ru_desc: "Усиливает атаки холодом, нанося %bonus_damage% доп. магического урона и замедляя цель на %slow_pct%%%.",
        ru_summary: "Наносит %bonus_damage% доп. магического урона и замедляет.",
    },
};

#[cfg(feature = "server")]
dota_export! {
    fn ability_hello_frost_bolt__OnSpellStart(ab_id: i32) {
        let ab = Entity(ab_id);
        if ab.is_valid() {
            let dmg = ab.special_value_for("bonus_damage");
            let msg = alloc::format!("[hello_frost_bolt] OnSpellStart bonus_damage={}\n", dmg as i32);
            game::print(&msg);
        }
    }
}
"#;

    let addoninfo_txt = format!(
        r#""AddonInfo"
{{
    "TeamCount" "2"
    "maps" "{map}"
    "IsPlayable" "1"
    "{map}"
    {{
        "MaxPlayers" "10"
    }}
}}
"#,
        map = cfg.map_name
    );

    let addon_english = format!(
        r#""lang"
{{
    "Language" "English"
    "Tokens"
    {{
        "addon_game_name" "{title}"
    }}
}}
"#,
        title = cfg.title
    );

    let addon_russian = format!(
        r#""lang"
{{
    "Language" "Russian"
    "Tokens"
    {{
        "addon_game_name" "{title}"
    }}
}}
"#,
        title = cfg.title
    );

    let build_ps1 = format!(
        r#"param(
    [string]$OptLevel = "2",
    [ValidateSet("both", "server", "client")]
    [string]$Side = "both",
    [switch]$CompilePanorama
)

$argsList = @("build", "--opt", $OptLevel, "--side", $Side)
if ($CompilePanorama) {{
    $argsList += "--compile-panorama"
}}
& dota2-rust @argsList
exit $LASTEXITCODE
"#
    );

    let addon_game_mode_lua = r#"local _A = require("addon_wasm")
"#;

    // Write core project files
    write_file(&project_dir.join("Cargo.toml"), &cargo_toml).expect("write Cargo.toml");
    write_file(&project_dir.join(".cargo").join("config.toml"), cargo_config)
        .expect("write .cargo/config.toml");
    write_file(&project_dir.join("src").join("lib.rs"), &lib_rs).expect("write src/lib.rs");
    write_file(&project_dir.join("src").join("abilities.rs"), abilities_rs)
        .expect("write src/abilities.rs");
    write_file(&project_dir.join("addoninfo.txt"), &addoninfo_txt).expect("write addoninfo.txt");
    write_file(
        &project_dir.join("resource").join("addon_english.txt"),
        &addon_english,
    )
    .expect("write addon_english.txt");
    write_file(
        &project_dir.join("resource").join("addon_russian.txt"),
        &addon_russian,
    )
    .expect("write addon_russian.txt");
    write_file(&project_dir.join("build.ps1"), &build_ps1).expect("write build.ps1");

    // Pre-populate dist/ and content/ directories so junctions work immediately
    write_file(
        &project_dir.join("dist").join("addoninfo.txt"),
        &addoninfo_txt,
    )
    .expect("write dist/addoninfo.txt");
    write_file(
        &project_dir
            .join("dist")
            .join("scripts")
            .join("vscripts")
            .join("addon_game_mode.lua"),
        addon_game_mode_lua,
    )
    .expect("write dist/scripts/vscripts/addon_game_mode.lua");
    write_file(
        &project_dir
            .join("dist")
            .join("resource")
            .join("addon_english.txt"),
        &addon_english,
    )
    .expect("write dist/resource/addon_english.txt");
    write_file(
        &project_dir
            .join("dist")
            .join("resource")
            .join("addon_russian.txt"),
        &addon_russian,
    )
    .expect("write dist/resource/addon_russian.txt");

    if cfg.with_panorama {
        let hud_css = r#".HudRoot {
    width: 100%;
    height: 100%;
}

#AddonTitle {
    horizontal-align: center;
    vertical-align: top;
    margin-top: 18px;
    font-family: Radiance, sans-serif;
    font-size: 16px;
    letter-spacing: 3px;
    color: #d9e6f2;
    text-transform: uppercase;
}
"#;
        let pano_mod_rs = format!(
            r#"//! Rust-first Panorama UI powered by `dota_panorama_builder`.
//! During `dota2-rust build`, these macros automatically emit XML & JS into `content/panorama/`.

use dota_panorama_builder::{{panorama_js_file, panorama_layout_file}};

pub mod custom_ui_manifest {{
    super::panorama_layout_file!(
        "layout/custom_game/custom_ui_manifest.xml",
        <Panel>
            <CustomUIElement type="Hud" layoutfile="file://{{resources}}/layout/custom_game/hud.xml" />
        </Panel>
    );
}}

pub mod hud {{
    super::panorama_layout_file!(
        "layout/custom_game/hud.xml",
        <styles>
            <include src="file://{{resources}}/styles/custom_game/hud.css" />
        </styles>
        <scripts>
            <include src="file://{{resources}}/scripts/custom_game/hud.js" />
        </scripts>
        <Panel class="HudRoot" hittest="false">
            <Label id="AddonTitle" text="{title}" hittest="false" />
        </Panel>
    );

    pub mod script {{
        super::super::panorama_js_file!(
            "scripts/custom_game/hud.js",
            {{
                (function () {{
                    $.Msg("[{title}] Rust-first Panorama HUD loaded");
                }})();
            }}
        );
    }}
}}
"#,
            title = cfg.title
        );

        write_file(
            &project_dir.join("src").join("panorama").join("mod.rs"),
            &pano_mod_rs,
        )
        .expect("write src/panorama/mod.rs");
        write_file(
            &project_dir
                .join("src")
                .join("panorama")
                .join("styles")
                .join("custom_game")
                .join("hud.css"),
            hud_css,
        )
        .expect("write src/panorama/styles/custom_game/hud.css");
    }

    println!("\nCreated Dota 2 Rust project at: {}", project_dir.display());

    if cfg.link_to_dota {
        let game_link = cfg
            .dota_dir
            .join("game")
            .join("dota_addons")
            .join(&cfg.name);
        let content_link = cfg
            .dota_dir
            .join("content")
            .join("dota_addons")
            .join(&cfg.name);

        match create_dir_junction(&game_link, &project_dir.join("dist")) {
            Ok(()) => println!(
                "  [LINKED] game:    {} -> {}",
                game_link.display(),
                project_dir.join("dist").display()
            ),
            Err(e) => eprintln!("  [WARN] game link skipped: {e}"),
        }

        let content_target = project_dir.join("content");
        let _ = fs::create_dir_all(&content_target);
        match create_dir_junction(&content_link, &content_target) {
            Ok(()) => println!(
                "  [LINKED] content: {} -> {}",
                content_link.display(),
                content_target.display()
            ),
            Err(e) => eprintln!("  [WARN] content link skipped: {e}"),
        }
    }

    println!("\nNext steps:");
    println!("  cd {}", cfg.name);
    println!("  .\\build.ps1");
    println!("  # In Dota 2 console: dota_launch_custom_game {} {}", cfg.name, cfg.map_name);
}
