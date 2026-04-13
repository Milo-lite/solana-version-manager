use clap::Command;
use reqwest::blocking::get;
use serde::Deserialize;
use std::fmt;

#[derive(Deserialize)]
struct Version {
    tag_name: String,
    name: String,
    published_at: String,
}

fn fetch_versions() -> Result<Vec<Version>, Box<dyn std::error::Error>> {
    let body = get("https://api.github.com/repos/anza-xyz/agave/releases")?.text()?;
    let versions: Vec<Version> = serde_json::from_str(&body)?;
    Ok(versions)
}

fn list_versions() {
    match fetch_versions() {
        Ok(versions) => {
            for v in versions {
                println!("v{} - {} ({})", v.tag_name, v.name, v.published_at);
            }
        }
        Err(e) => eprintln!("Error fetching version list: {}", e),
    }
}

fn main() {
    let args = Command::new("sola")
        .version("0.1.0")
        .about("Solana CLI version manager")
        .subcommand(Command::new("list").about("List available Solana CLI versions"))
        .get_matches();

    match args.subcommand() {
        Some(("list", _)) => list_versions(),
        _ => args.print_help().unwrap(),
    }
}
