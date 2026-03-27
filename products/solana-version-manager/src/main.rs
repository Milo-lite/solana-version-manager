use clap::{Arg, Command};

fn main() {
    let args = Command::new("sola")
        .version("0.1.0")
        .about("Solana CLI version manager")
        .subcommand(Command::new("list"), "List installed versions"))
        .subcommand(Command::new("use"), "Switch active version"))
        .subcommand(Command::new("version"), "Show current version"));

    match args.clone().get_matches().subcommand() {
        Some(("version", _)) => println!("sola 0.1.0"),
        Some(("list", _)) => println!("(placeholder: future versions list)")
        Some(("use", _)) => println!("(placeholder: future version switch)")
        _ => args.print_help().unwrap(),
    }
}