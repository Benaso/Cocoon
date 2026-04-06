use anyhow::Result;
use cocoon::cli::Cli;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse_args();

    match cli.command {
        cocoon::cli::Commands::Run { python, preset, script, .. } => {
            println!("Running script with python: {}, preset: {}", python, preset);
            // TODO: 实现运行逻辑
            Ok(())
        }
        cocoon::cli::Commands::Status => {
            println!("Cocoon daemon status");
            // TODO: 实现状态查询
            Ok(())
        }
        cocoon::cli::Commands::Shutdown => {
            println!("Shutting down cocoon daemon");
            // TODO: 实现关闭
            Ok(())
        }
    }
}
