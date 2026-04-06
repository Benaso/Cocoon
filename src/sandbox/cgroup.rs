use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

pub struct CgroupManager {
    path: PathBuf,
}

impl CgroupManager {
    pub fn new(sandbox_id: &str) -> Result<Self> {
        let path = PathBuf::from("/sys/fs/cgroup").join("cocoon").join(sandbox_id);
        Ok(Self { path })
    }

    pub fn create(&self, memory_bytes: u64, cpu_ratio: f64, max_pids: u64) -> Result<()> {
        // 创建 cgroup 目录
        fs::create_dir_all(&self.path).context("Failed to create cgroup directory")?;

        // 设置内存限制
        fs::write(self.path.join("memory.max"), memory_bytes.to_string())
            .context("Failed to set memory.max")?;

        // 设置 CPU 限制 (cgroups v2: format is "<quota> <period>", "100000" = 1 CPU)
        let cpu_quota = (cpu_ratio * 100000.0) as u64;
        fs::write(self.path.join("cpu.max"), format!("{cpu_quota} 100000"))
            .context("Failed to set cpu.max")?;

        // 设置进程数限制
        fs::write(self.path.join("pids.max"), max_pids.to_string())
            .context("Failed to set pids.max")?;

        Ok(())
    }

    pub fn add_process(&self, pid: u64) -> Result<()> {
        fs::write(self.path.join("cgroup.procs"), pid.to_string())
            .context("Failed to add process to cgroup")?;
        Ok(())
    }

    pub fn destroy(&self) -> Result<()> {
        match fs::remove_dir_all(&self.path) {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e).context("Failed to destroy cgroup"),
        }
    }
}
