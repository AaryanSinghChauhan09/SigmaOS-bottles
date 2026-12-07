//! sigmaos-bottles — SigmaOS Wine bottle manager CLI
#![forbid(unsafe_code)]
//! Backed by `bottles::{BottleConfig, BottleEnvironment, BottleManager}`.
//! State persists as JSON under `$XDG_STATE_HOME/sigmaos/bottles.json`.

use bottles::{BottleConfig, BottleEnvironment, BottleManager};
use clap::{Parser, Subcommand, ValueEnum};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

#[derive(Clone, Copy, ValueEnum)]
enum EnvKind {
    Gaming,
    Application,
    Custom,
}

impl From<EnvKind> for BottleEnvironment {
    fn from(v: EnvKind) -> Self {
        match v {
            EnvKind::Gaming => BottleEnvironment::Gaming,
            EnvKind::Application => BottleEnvironment::Application,
            EnvKind::Custom => BottleEnvironment::Custom,
        }
    }
}

#[derive(Parser)]
#[command(name = "sigmaos-bottles", about = "SigmaOS Wine bottle manager")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new bottle
    Create {
        name: String,
        #[arg(value_enum)]
        environment: EnvKind,
        prefix: String,
    },
    /// List bottles
    List,
    /// Show bottle details
    Get { name: String },
    /// Print effective environment for a bottle
    Env { name: String },
    /// Remove a bottle
    Remove { name: String },
    /// Export all bottles as JSON
    Export,
    /// State file path
    Path,
}

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/bottles.json")
}

fn load() -> BottleManager {
    let path = state_path();
    if path.exists() {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(m) = BottleManager::from_json(&text) {
                return m;
            }
        }
    }
    BottleManager::new()
}

fn save(m: &BottleManager) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = m.to_json().map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn main() {
    let cli = Cli::parse();
    let result: Result<(), String> = (|| {
        match cli.command {
            Commands::Create {
                name,
                environment,
                prefix,
            } => {
                let mut m = load();
                let b = BottleConfig::new(&name, environment.into(), &prefix)
                    .map_err(|e| e.to_string())?;
                m.create_bottle(b).map_err(|e| e.to_string())?;
                save(&m)?;
                println!("bottle '{}' created", name);
            }
            Commands::List => {
                let m = load();
                for name in m.list_names() {
                    println!("{name}");
                }
                if m.list_names().is_empty() {
                    println!("(no bottles)");
                }
            }
            Commands::Get { name } => {
                let m = load();
                let b = m.get_bottle(&name).map_err(|e| e.to_string())?;
                println!("name: {}", b.name);
                println!("environment: {:?}", b.environment);
                println!("arch: {:?}", b.arch);
                println!("runner: {}", b.runner);
                println!("prefix_path: {}", b.prefix_path);
                println!("dxvk: {}", b.dxvk_enabled);
                println!("esync: {}", b.esync_enabled);
            }
            Commands::Env { name } => {
                let m = load();
                let b = m.get_bottle(&name).map_err(|e| e.to_string())?;
                for (k, v) in b.effective_env() {
                    println!("export {k}={v}");
                }
            }
            Commands::Remove { name } => {
                let mut m = load();
                m.remove_bottle(&name).map_err(|e| e.to_string())?;
                save(&m)?;
                println!("bottle '{}' removed", name);
            }
            Commands::Export => {
                let m = load();
                println!("{}", m.to_json().map_err(|e| e.to_string())?);
            }
            Commands::Path => println!("{}", state_path().display()),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-bottles: {e}");
            exit(1);
        }
    }
}
