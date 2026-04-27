use clap::Parser;
use tracing::info;

#[derive(Parser)]
struct Args {
    #[arg(short, long, default_value = "localhost:8765")]
    listen: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let _args = Args::parse();
    info!("omnineko-claw-node stub");
    Ok(())
}
