use cocoon_runtime::daemon;

// Program entry point, start daemon
async fn main() -> anyhow::Result<()> {
    daemon::run("/tmp/cocoon.sock").await?;
    Ok(())
}
