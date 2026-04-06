#[cfg(target_os = "linux")]
use crate::config::{Config, Preset};
#[cfg(target_os = "linux")]
use crate::sandbox::{cgroup, mount, namespace, rootless, seccomp};
#[cfg(target_os = "linux")]
use anyhow::{Context, Result};
#[cfg(target_os = "linux")]
use nix::unistd::{fork, ForkResult};

#[cfg(target_os = "linux")]
pub struct Sandbox {
    config: Config,
    id: String,
}

#[cfg(target_os = "linux")]
impl Sandbox {
    pub fn new(config: Config) -> Self {
        let id = uuid::Uuid::new_v4().to_string();
        Self { config, id }
    }

    /// 创建沙箱进程
    pub fn spawn(&self) -> Result<u64> {
        let preset = self.config.preset.to_resource_limit();

        match fork().context("Failed to fork")? {
            ForkResult::Parent { child } => Ok(child.as_raw()),
            ForkResult::Child => {
                // Child: 设置 namespace
                let ns_mgr = namespace::NamespaceManager::new();
                ns_mgr.enter().context("Failed to enter namespaces")?;

                // 设置 rootless 映射
                let mappings = rootless::RootlessMappings::new();
                self.write_id_map(&mappings).context("Failed to write id map")?;

                // 设置 cgroups
                let cgroup_mgr = cgroup::CgroupManager::new(&self.id);
                cgroup_mgr.create(
                    preset.memory_bytes,
                    preset.cpu_ratio,
                    preset.max_pids,
                ).context("Failed to setup cgroups")?;
                cgroup_mgr.add_process(nix::unistd::getpid().as_raw() as u64)
                    .context("Failed to add to cgroup")?;

                // 设置挂载
                let mount_mgr = mount::MountManager::new(self.config.workdir.clone());
                mount_mgr.setup().context("Failed to setup mounts")?;

                // 加载 seccomp
                let seccomp_filter = seccomp::SeccompFilter::new();
                seccomp_filter.load().context("Failed to load seccomp")?;

                // exec python 脚本
                if let Err(e) = self.exec_script() {
                    tracing::error!("Failed to exec: {}", e);
                    std::process::exit(1);
                }

                Ok(0)
            }
        }
    }

    fn write_id_map(&self, mappings: &rootless::RootlessMappings) -> Result<()> {
        // 写入 /proc/self/uid_map
        let uid_file = std::fs::File::create("/proc/self/uid_map")
            .context("Failed to open uid_map")?;
        mappings.write_uid_map(&uid_file)?;

        // 写入 /proc/self/gid_map
        let gid_file = std::fs::File::create("/proc/self/gid_map")
            .context("Failed to open gid_map")?;
        mappings.write_gid_map(&gid_file)?;

        Ok(())
    }

    fn exec_script(&self) -> Result<()> {
        let python = std::ffi::CString::new(self.config.python_path.as_str())
            .context("Invalid python path")?;
        let script = std::ffi::CString::new(self.config.script_path.as_str())
            .context("Invalid script path")?;

        nix::unistd::execve(&python, &[&python, &script], &[])
            .context("Failed to exec")
    }
}
