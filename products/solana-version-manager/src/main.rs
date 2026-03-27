use reqwest::blocking::get;
use serde::Deserialize;
use std::fmt;

#[derive(Deserialize)]
struct Version {
    version: String,
    channel: String,
    released: String,
}

fn fetch_versions() -> Result<Vec<Version>, Box<dyn std::error::Error>> {
    let body = get("https://anza-api.com/releases")?.text()?;
    let versions: Vec<Version> = serde_json::from_str(&body)?;
    Ok(versions)
}

fn list_versions() {
    match fetch_versions() {
        Ok(versions) => {
            for v in versions {
                println!("v{} - {} ({}")
            }
        }
        Err(e) => eprintln!("Error fetching version list: {}")
    }
}

fn main() {
    let args = Command::new("sola")
        .version("0.1.0")
        .about("Solana CLI version manager")
        .subcommand(Command::new("version"), "Show current version"))
        .subcommand(Command::new("list"), "Show available versions"))
        .subcommand(Command::new("use"), "Switch active version"));

    match args.clone().get_matches().subcommand() {
        Some(("version", _)) => println!("sola 0.1.0"),
        Some(("list", _)) => list_versions(),
        Some(("use", _)) => println!("(placeholder)")
        _ => args.print_help().unwrap(),
    }
}