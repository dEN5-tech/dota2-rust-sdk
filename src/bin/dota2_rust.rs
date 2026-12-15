mod bundler;

use std::env;
use std::path::PathBuf;

fn detect_dota2_dir() -> PathBuf {
    if let Ok(from_env) = env::var("DOTA2_DIR") {
        let p = PathBuf::from(from_env);
        if p.exists() {
            return p;
        }
    }
    for c in [
        r"C:\Program Files (x86)\Steam\steamapps\common\dota 2 beta",
        r"C:\Program Files\Steam\steamapps\common\dota 2 beta",
        r"D:\SteamLibrary\steamapps\common\dota 2 beta",
        r"E:\SteamLibrary\steamapps\common\dota 2 beta",
    ] {
        let p = PathBuf::from(c);
        if p.join("game").join("dota").exists() {
            return p;
        }
    }
    PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\common\dota 2 beta")
}

fn print_help() {
    println!(
        r#"dota2-rust — Dota 2 Rust SDK CLI (Project Wizard & Universal Bundler)

USAGE:
  dota2-rust new   [options]   Create & link a new Dota 2 Rust custom game (delegates to dota2-rust-new)
  dota2-rust build [options]   Build WASM -> Spider LuaJIT -> split runtime + addon_game_mode.lua + stubs

BUILD OPTIONS:
  --opt <0|1|2|3>              Spider optimization level (default: 2)
  --side <both|server|client>  Target side to compile (default: both)
  --compile-panorama           Also run Dota 2 resourcecompiler.exe on linked content/panorama/
  --dota-dir <path>            Override path to 'dota 2 beta'
"#
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(subcmd) = args.first().map(|s| s.as_str()) else {
        print_help();
        return;
    };

    match subcmd {
        "-h" | "--help" | "help" => print_help(),
        "new" => {
            let status = std::process::Command::new("dota2-rust-new")
                .args(&args[1..])
                .status();
            match status {
                Ok(s) if s.success() => {}
                Ok(s) => std::process::exit(s.code().unwrap_or(1)),
                Err(e) => {
                    eprintln!("Error launching dota2-rust-new: {e}");
                    std::process::exit(1);
                }
            }
        }
        "build" => {
            let mut opt_level = "2".to_string();
            let mut side = "both".to_string();
            let mut compile_panorama = false;
            let mut dota_dir = detect_dota2_dir();

            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "-h" | "--help" => {
                        print_help();
                        return;
                    }
                    "--compile-panorama" => compile_panorama = true,
                    "--opt" => {
                        i += 1;
                        if let Some(v) = args.get(i) {
                            opt_level = v.clone();
                        }
                    }
                    "--side" => {
                        i += 1;
                        if let Some(v) = args.get(i) {
                            side = v.clone();
                        }
                    }
                    "--dota-dir" => {
                        i += 1;
                        if let Some(v) = args.get(i) {
                            dota_dir = PathBuf::from(v);
                        }
                    }
                    other => {
                        eprintln!("Unknown build option: {other}");
                        std::process::exit(1);
                    }
                }
                i += 1;
            }

            let opts = bundler::BuildOptions {
                project_dir: env::current_dir().expect("cannot determine current directory"),
                opt_level,
                side,
                compile_panorama,
                dota_dir,
            };

            if let Err(e) = bundler::run_build(&opts) {
                eprintln!("[dota2-rust build] ERROR: {e}");
                std::process::exit(1);
            }
        }
        other => {
            eprintln!("Unknown subcommand: {other}\n");
            print_help();
            std::process::exit(1);
        }
    }
}
