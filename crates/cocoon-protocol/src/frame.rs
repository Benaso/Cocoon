use tokio::io::{AsyncReadExt, AsyncWriteExt};
use anyhow::Result;

// Responsible for: Length Prefix Protocol

pub async fn write_frame<W: AsyncWriteExt + Unpin>(
 writer: &mut W,
 data: &[u8],
) -> Result<()> {
    let len = data.len() as u32;
    writer.write_u32(len).await?;
    writer.write_all(data).await?;
    Ok(())
}

pub async fn read_frame<R: AsyncReadExt + Unpin>(
    reader: &mut R,
) -> Result<Vec<u8>> {
    let len = reader.read_u32().await?;
    let mut buf = vec![0; len as usize];
    reader.read_exact(&mut buf).await?;
    Ok(buf)
}
