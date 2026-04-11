use cocoon_runtime::daemon;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    daemon::run("/tmp/cocoon.sock").await?;
    Ok(())
}
