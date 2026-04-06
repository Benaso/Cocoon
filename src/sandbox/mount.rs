use anyhow::{Context, Result};
use nix::mount::{mount, MsFlags};
use std::ffi::CStr;
use std::path::{Path, PathBuf};

const ROOTLESS_UID: u32 = 65534;
const ROOTLESS_GID: u32 = 65534;

pub struct MountManager {
    workdir: Option<PathBuf>,
}

impl MountManager {
    pub fn new(workdir: Option<String>) -> Self {
        Self {
            workdir: workdir.map(PathBuf::from),
        }
    }

    /// 设置 Shadow FS
    /// 1. 创建 tmpfs 挂载点 /tmp, /var/tmp
    /// 2. 绑定挂载系统目录 (ro)
    /// 3. 绑定挂载用户工作目录 (rw)
    pub fn setup(&self) -> Result<()> {
        // 挂载 tmpfs 到 /tmp
        self.mount_tmpfs("/tmp")?;

        // 挂载 tmpfs 到 /var/tmp
        self.mount_tmpfs("/var/tmp")?;

        // 绑定挂载系统目录 (只读)
        self.bind_mount_ro("/usr")?;
        self.bind_mount_ro("/lib")?;
        self.bind_mount_ro("/lib64")?;
        self.bind_mount_ro("/etc/alternatives")?;

        // 绑定挂载用户工作目录 (读写)
        if let Some(ref dir) = self.workdir {
            self.bind_mount_rw(dir, "/workdir")?;
        }

        Ok(())
    }

    fn mount_tmpfs(&self, target: &str) -> Result<()> {
        mount(
            Some("none"),
            target,
            Some("tmpfs"),
            MsFlags::MS_NOSUID | MsFlags::MS_NODEV,
            Some("size=64M"),
        ).context(format!("Failed to mount tmpfs at {}", target))?;
        Ok(())
    }

    fn bind_mount_ro(&self, source: &str) -> Result<()> {
        let target = format!("/host{}", source);
        mount(
            Some(source),
            target.as_str(),
            None::<&str>,
            MsFlags::MS_BIND | MsFlags::MS_RDONLY,
            None::<&CStr>,
        ).context(format!("Failed to bind mount {} ro", source))?;
        Ok(())
    }

    fn bind_mount_rw(&self, source: &Path, target: &str) -> Result<()> {
        mount(
            Some(source),
            target,
            None::<&str>,
            MsFlags::MS_BIND,
            None::<&CStr>,
        ).context(format!("Failed to bind mount {} rw", source.display()))?;
        Ok(())
    }
}
