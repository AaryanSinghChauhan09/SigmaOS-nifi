#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigma-nifi", about = "SigmaOS Apache NiFi")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("sigma-nifi: no entries configured."),
        Commands::Status => println!("sigma-nifi: ready."),
    }
}
