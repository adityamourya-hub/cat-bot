use clap::{Parser, Subcommand};
use tracing::info;

#[derive(Parser)]
#[command(name = "omnineko-cli")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Flow,
    Prompt,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let cli = Cli::parse();
    match cli.command {
        Command::Flow => info!("flow stub"),
        Command::Prompt => info!("prompt stub"),
    }
    Ok(())
}
