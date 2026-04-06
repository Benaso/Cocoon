use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "cocoon")]
#[command(about = "Lightweight sandbox runtime for AI agents")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Start the cocoon daemon.
    Daemon {
        #[arg(long, default_value = "10", help = "Pool size")]
        pool_size: Option<usize>,
    },
    /// Execute a script in the sandbox.
    Run {
        #[arg(long, help = "Python interpreter path")]
        python: String,

        #[arg(long, default_value = "small", help = "Preset: tiny, small, medium, custom")]
        preset: String,

        #[arg(long, help = "Memory limit (e.g., 64mb)")]
        memory: Option<String>,

        #[arg(long, help = "CPU limit (ratio)")]
        cpus: Option<f64>,

        #[arg(long, help = "Max processes")]
        pids: Option<u64>,

        #[arg(help = "Script path or stdin")]
        script: Option<String>,
    },
    /// Show daemon status.
    Status,
    /// Shutdown the daemon.
    Shutdown,
}

impl Cli {
    pub fn parse_args() -> Self {
        Self::parse()
    }
}