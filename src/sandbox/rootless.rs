use anyhow::{Context, Result};
use std::fs::File;
use std::io::Write;

const INSIDE_UID: u32 = 0;       // 沙箱内 root
const OUTSIDE_UID: u32 = 65534;  // 宿主机 nobody
const MAP_SIZE: u32 = 65536;

pub struct RootlessMappings {
    pub uid_map: String,
    pub gid_map: String,
}

impl RootlessMappings {
    pub fn new() -> Self {
        // UID: 0 (inside) -> 65534 (outside), size 65536
        let uid_map = format!("0 {} {}", OUTSIDE_UID, MAP_SIZE);
        // GID: 0 (inside) -> 65534 (outside), size 65536
        let gid_map = format!("0 {} {}", OUTSIDE_UID, MAP_SIZE);

        Self { uid_map, gid_map }
    }

    pub fn write_uid_map(&self, file: &mut File) -> Result<()> {
        file.write_all(self.uid_map.as_bytes())
            .context("Failed to write uid_map")?;
        Ok(())
    }

    pub fn write_gid_map(&self, file: &mut File) -> Result<()> {
        file.write_all(self.gid_map.as_bytes())
            .context("Failed to write gid_map")?;
        Ok(())
    }
}
