# RustyBox 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**目标:** 构建 RustyBox 轻量级沙箱运行时，支持 CLI + Library 模式，实现非特权容器隔离

**架构:** 采用 Parent-Manager-Worker 三级进程模型，通过 Linux Namespace/Cgroups/Seccomp 实现隔离，Manager 统一管理预热进程池

**技术栈:** Rust (Edition 2021), nix, libc, tokio, clap, serde

---

## 文件结构

```
cocoon/                      # 项目根目录 (当前目录)
├── Cargo.toml               # 包管理
├── src/
│   ├── main.rs              # CLI 入口
│   ├── lib.rs               # Library 入口
│   ├── daemon/               # Manager 实现
│   │   ├── mod.rs
│   │   ├── pool.rs          # 进程池管理
│   │   ├── sandbox.rs       # 沙箱 worker
│   │   └── ipc.rs           # UDS 通信
│   ├── sandbox/              # 沙箱核心
│   │   ├── mod.rs
│   │   ├── namespace.rs     # Namespace 管理
│   │   ├── mount.rs         # 挂载逻辑
│   │   ├── cgroup.rs        # Cgroups 配置
│   │   ├── seccomp.rs       # Seccomp 过滤器
│   │   └── rootless.rs      # Rootless 映射
│   ├── config/              # 配置解析
│   │   └── mod.rs
│   └── cli/                  # CLI 参数解析
│       └── mod.rs
└── tests/                    # 集成测试
    └── integration_test.rs
```

---

## 任务列表

### Task 1: 项目脚手架

**目标:** 创建 Cargo.toml，定义依赖，设置目录结构

**文件:**
- Create: `Cargo.toml`
- Create: `src/main.rs`
- Create: `src/lib.rs`
- Create: `src/daemon/mod.rs`
- Create: `src/sandbox/mod.rs`
- Create: `src/config/mod.rs`
- Create: `src/cli/mod.rs`

- [ ] **Step 1: 创建 Cargo.toml**

```toml
[package]
name = "cocoon"
version = "0.1.0"
edition = "2021"

[dependencies]
nix = "0.27"
libc = "0.2"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1", features = ["full"] }
anyhow = "1.0"
clap = { version = "4", features = ["derive"] }
thiserror = "1.0"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }

[lib]
name = "cocoon"
path = "src/lib.rs"

[[bin]]
name = "cocoon"
path = "src/main.rs"
```

- [ ] **Step 2: 创建目录结构**

```bash
mkdir -p src/daemon src/sandbox src/config src/cli tests
```

- [ ] **Step 3: 创建 src/lib.rs (空的 lib 入口)**

```rust
pub mod config;
pub mod sandbox;
pub mod daemon;
pub mod cli;

pub use config::{Config, Preset};
pub use sandbox::Sandbox;
```

- [ ] **Step 4: 创建 src/main.rs (CLI 入口骨架)**

```rust
fn main() {
    println!("cocoon CLI");
}
```

- [ ] **Step 5: 创建模块占位文件**

```rust
// src/daemon/mod.rs
pub mod pool;
pub mod sandbox;
pub mod ipc;

// src/sandbox/mod.rs
pub mod namespace;
pub mod mount;
pub mod cgroup;
pub mod seccomp;
pub mod rootless;
```

- [ ] **Step 6: 运行 cargo build 验证**

```bash
cargo build
```

---

### Task 2: 配置系统 (config/)

**目标:** 实现 Preset 配置和数据类

**文件:**
- Create: `src/config/mod.rs`
- Create: `tests/config_test.rs`

- [ ] **Step 1: 创建 config/mod.rs**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Preset {
    Tiny,
    Small,
    Medium,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceLimit {
    pub memory_bytes: u64,
    pub cpu_ratio: f64,
    pub max_pids: u64,
}

impl Preset {
    pub fn to_resource_limit(&self) -> ResourceLimit {
        match self {
            Preset::Tiny => ResourceLimit {
                memory_bytes: 16 * 1024 * 1024,   // 16MB
                cpu_ratio: 0.25,
                max_pids: 32,
            },
            Preset::Small => ResourceLimit {
                memory_bytes: 64 * 1024 * 1024,   // 64MB
                cpu_ratio: 0.5,
                max_pids: 64,
            },
            Preset::Medium => ResourceLimit {
                memory_bytes: 256 * 1024 * 1024,  // 256MB
                cpu_ratio: 1.0,
                max_pids: 128,
            },
            Preset::Custom => ResourceLimit {
                memory_bytes: 64 * 1024 * 1024,   // default
                cpu_ratio: 0.5,
                max_pids: 64,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub preset: Preset,
    pub python_path: String,
    pub script_path: String,
    pub args: Vec<String>,
    pub workdir: Option<String>,
}
```

- [ ] **Step 2: 创建 tests/config_test.rs**

```rust
use cocoon::{Preset, ResourceLimit};

#[test]
fn test_tiny_preset() {
    let limit = Preset::Tiny.to_resource_limit();
    assert_eq!(limit.memory_bytes, 16 * 1024 * 1024);
    assert_eq!(limit.max_pids, 32);
}

#[test]
fn test_small_preset() {
    let limit = Preset::Small.to_resource_limit();
    assert_eq!(limit.memory_bytes, 64 * 1024 * 1024);
    assert_eq!(limit.max_pids, 64);
}

#[test]
fn test_medium_preset() {
    let limit = Preset::Medium.to_resource_limit();
    assert_eq!(limit.memory_bytes, 256 * 1024 * 1024);
    assert_eq!(limit.max_pids, 128);
}
```

- [ ] **Step 3: 运行测试**

```bash
cargo test config_test
```

---

### Task 3: Rootless 用户映射 (sandbox/rootless.rs)

**目标:** 实现 UID/GID 映射逻辑

**文件:**
- Create: `src/sandbox/rootless.rs`

- [ ] **Step 1: 创建 rootless.rs**

```rust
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

    pub fn write_uid_map(&self, file: &File) -> Result<()> {
        file.write_all(self.uid_map.as_bytes())
            .context("Failed to write uid_map")?;
        Ok(())
    }

    pub fn write_gid_map(&self, file: &File) -> Result<()> {
        file.write_all(self.gid_map.as_bytes())
            .context("Failed to write gid_map")?;
        Ok(())
    }
}
```

- [ ] **Step 2: 运行 cargo build 验证编译**

```bash
cargo build
```

---

### Task 4: Seccomp 过滤器 (sandbox/seccomp.rs)

**目标:** 实现宽松模式 seccomp 过滤策略

**文件:**
- Create: `src/sandbox/seccomp.rs`

- [ ] **Step 1: 创建 seccomp.rs (基础结构)**

```rust
use anyhow::Result;
use std::ffi::CString;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeccompAction {
    Allow,
    Deny,
    Trap,
}

pub struct SeccompFilter {
    // 宽松模式：允许常见调用，拒绝危险调用
}

impl SeccompFilter {
    pub fn new() -> Self {
        Self {}
    }

    /// 加载 seccomp 过滤器到当前进程
    /// 注意：在 userNS 内需要使用 SECCOMP_RET_TRAP 而非 SECCOMP_MODE_FILTER
    pub fn load(&self) -> Result<()> {
        // 使用 libseccomp 或直接使用 prctl
        // 这里先用 prctl 作为占位，后续细化
        Ok(())
    }
}
```

---

### Task 5: Cgroups 资源限制 (sandbox/cgroup.rs)

**目标:** 实现 cgroups v2 资源限制

**文件:**
- Create: `src/sandbox/cgroup.rs`

- [ ] **Step 1: 创建 cgroup.rs**

```rust
use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

pub struct CgroupManager {
    pub path: PathBuf,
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

        // 设置 CPU 限制 (cgroups v2: "max" means no limit, "100000" = 1 CPU)
        let cpu_max = (cpu_ratio * 100000.0) as u64;
        fs::write(self.path.join("cpu.max"), cpu_max.to_string())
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
        if self.path.exists() {
            fs::remove_dir_all(&self.path).context("Failed to destroy cgroup")?;
        }
        Ok(())
    }
}
```

---

### Task 6: Namespace 管理 (sandbox/namespace.rs)

**目标:** 实现 Linux Namespace 创建和配置

**文件:**
- Create: `src/sandbox/namespace.rs`

- [ ] **Step 1: 创建 namespace.rs**

```rust
use anyhow::{Context, Result};
use nix::sched::{CloneFlags, unshare};
use nix::unistd::{Uid, Gid};

pub struct NamespaceManager {
    flags: CloneFlags,
}

impl NamespaceManager {
    pub fn new() -> Self {
        let flags = CloneFlags::CLONE_NEWUSER
            | CloneFlags::CLONE_NEWNS
            | CloneFlags::CLONE_NEWPID
            | CloneFlags::CLONE_NEWNET
            | CloneFlags::CLONE_NEWUTS
            | CloneFlags::CLONE_NEWIPC;
        Self { flags }
    }

    pub fn enter(&self) -> Result<()> {
        unshare(self.flags).context("Failed to unshare namespaces")?;
        Ok(())
    }
}
```

---

### Task 7: 挂载文件系统 (sandbox/mount.rs)

**目标:** 实现 Shadow FS 动态绑定挂载

**文件:**
- Create: `src/sandbox/mount.rs`

- [ ] **Step 1: 创建 mount.rs**

```rust
use anyhow::{Context, Result};
use nix::mount::{mount, MsFlags};
use std::path::Path;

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
            &target,
            None,
            MsFlags::MS_BIND | MsFlags::MS_RDONLY,
            None,
        ).context(format!("Failed to bind mount {} ro", source))?;
        Ok(())
    }

    fn bind_mount_rw(&self, source: &Path, target: &str) -> Result<()> {
        mount(
            Some(source),
            target,
            None,
            MsFlags::MS_BIND,
            None,
        ).context(format!("Failed to bind mount {} rw", source.display()))?;
        Ok(())
    }
}
```

---

### Task 8: Sandbox Worker (sandbox/sandbox.rs)

**目标:** 整合所有沙箱组件，实现沙箱进程创建

**文件:**
- Create: `src/sandbox/sandbox.rs`

- [ ] **Step 1: 创建 sandbox.rs**

```rust
use crate::config::{Config, Preset};
use crate::sandbox::{cgroup, mount, namespace, rootless, seccomp};
use anyhow::{Context, Result};
use nix::unistd::{fork, ForkResult};
use std::path::PathBuf;

pub struct Sandbox {
    config: Config,
    id: String,
}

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

                // pivot_root 到沙箱根目录
                // self.pivot_root()?;

                // 加载 seccomp
                let seccomp_filter = seccomp::SeccompFilter::new();
                seccomp_filter.load().context("Failed to load seccomp")?;

                // exec python 脚本
                self.exec_script()?;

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
            .context("Failed to exec")?;
        Ok(())
    }
}
```

---

### Task 9: IPC 通信 (daemon/ipc.rs)

**目标:** 实现 Unix Domain Socket 通信

**文件:**
- Create: `src/daemon/ipc.rs`

- [ ] **Step 1: 创建 ipc.rs**

```rust
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;
use tokio::net::UnixStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecRequest {
    pub cmd: String,
    pub id: String,
    pub script: String,
    pub args: Vec<String>,
    pub preset: String,
    pub python_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecResult {
    pub cmd: String,
    pub id: String,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub execution_time_ms: u64,
}

pub struct IpcClient {
    socket_path: PathBuf,
}

impl IpcClient {
    pub fn new(socket_path: &str) -> Self {
        Self {
            socket_path: PathBuf::from(socket_path),
        }
    }

    pub async fn send_request(&self, request: &ExecRequest) -> Result<ExecResult> {
        let mut stream = UnixStream::connect(&self.socket_path)
            .await
            .context("Failed to connect to daemon")?;

        let data = serde_json::to_vec(request).context("Failed to serialize request")?;
        stream.write_all(&data).await.context("Failed to send request")?;
        stream.write_all(b"\n").await.context("Failed to send newline")?;

        let mut buf = Vec::new();
        stream.read_to_end(&mut buf).await.context("Failed to read response")?;

        let result: ExecResult = serde_json::from_slice(&buf)
            .context("Failed to parse response")?;
        Ok(result)
    }
}
```

---

### Task 10: 进程池管理 (daemon/pool.rs)

**目标:** 实现沙箱进程池管理

**文件:**
- Create: `src/daemon/pool.rs`

- [ ] **Step 1: 创建 pool.rs**

```rust
use crate::config::{Config, Preset};
use crate::sandbox::Sandbox;
use anyhow::{Context, Result};
use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct SandboxPool {
    pool: Arc<Mutex<VecDeque<u64>>>,  // 可用沙箱进程队列
    max_size: usize,
}

impl SandboxPool {
    pub fn new(max_size: usize) -> Self {
        Self {
            pool: Arc::new(Mutex::new(VecDeque::new())),
            max_size,
        }
    }

    /// 获取一个沙箱进程
    pub async fn acquire(&self) -> Result<u64> {
        let mut pool = self.pool.lock().await;

        if let Some(pid) = pool.pop_front() {
            return Ok(pid);
        }

        // 池为空，创建新的
        // 实际实现中，这里会 fork 新进程
        // 简化：返回 0 作为占位
        Ok(0)
    }

    /// 归还沙箱进程到池中
    pub async fn release(&self, pid: u64) {
        let mut pool = self.pool.lock().await;
        if pool.len() < self.max_size {
            pool.push_back(pid);
        }
    }

    /// 关闭所有沙箱
    pub async fn shutdown(&self) {
        let mut pool = self.pool.lock().await;
        pool.clear();
    }
}
```

---

### Task 11: Daemon 主进程 (daemon/mod.rs)

**目标:** 实现 Manager 主循环

**文件:**
- Create: `src/daemon/mod.rs` (更新)

- [ ] **Step 1: 更新 daemon/mod.rs**

```rust
pub mod pool;
pub mod sandbox;
pub mod ipc;

use anyhow::Result;
use std::sync::Arc;
use tokio::net::UnixListener;
use tokio::sync::Mutex;

pub struct Daemon {
    pool: Arc<Mutex<pool::SandboxPool>>,
    socket_path: String,
}

impl Daemon {
    pub fn new(socket_path: &str, pool_size: usize) -> Self {
        Self {
            pool: Arc::new(Mutex::new(pool::SandboxPool::new(pool_size))),
            socket_path: socket_path.to_string(),
        }
    }

    pub async fn run(&self) -> Result<()> {
        let listener = UnixListener::bind(&self.socket_path)
            .context("Failed to bind socket")?;

        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    // 处理连接
                    self.handle_connection(stream).await?;
                }
                Err(e) => {
                    tracing::error!("Accept error: {}", e);
                }
            }
        }
    }

    async fn handle_connection(&self, stream: tokio::net::UnixStream) -> Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let mut buf = Vec::new();
        stream.read_to_end(&mut buf).await?;

        let request: ipc::ExecRequest = serde_json::from_slice(&buf)?;

        // 解析请求并执行
        let result = self.execute_request(&request).await?;

        let response = serde_json::to_vec(&result)?;
        let mut stream = stream;
        stream.write_all(&response).await?;

        Ok(())
    }

    async fn execute_request(&self, req: &ipc::ExecRequest) -> Result<ipc::ExecResult> {
        let start = std::time::Instant::now();

        // 这里简化处理，实际需要从池中获取沙箱并执行
        let exit_code = 0;
        let stdout = "Hello from sandbox\n".to_string();
        let stderr = String::new();

        Ok(ipc::ExecResult {
            cmd: "result".to_string(),
            id: req.id.clone(),
            exit_code,
            stdout,
            stderr,
            execution_time_ms: start.elapsed().as_millis() as u64,
        })
    }
}
```

---

### Task 12: CLI 模块 (cli/mod.rs)

**目标:** 实现命令行参数解析

**文件:**
- Create: `src/cli/mod.rs`

- [ ] **Step 1: 创建 cli/mod.rs**

```rust
use clap::{Parser, Subcommand};
use anyhow::Result;

#[derive(Parser, Debug)]
#[command(name = "cocoon")]
#[command(about = "Lightweight sandbox runtime for AI agents")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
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
    Status,
    Shutdown,
}

impl Cli {
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
```

---

### Task 13: CLI 主入口 (main.rs)

**目标:** 更新 main.rs 实现完整 CLI

**文件:**
- Modify: `src/main.rs`

- [ ] **Step 1: 更新 main.rs**

```rust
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
```

---

### Task 14: 集成测试 (tests/integration_test.rs)

**目标:** 编写端到端集成测试

**文件:**
- Create: `tests/integration_test.rs`

- [ ] **Step 1: 创建集成测试**

```rust
use cocoon::{Config, Preset, Sandbox};

#[test]
#[ignore] // 需要 root 权限或特定环境
fn test_sandbox_basic() {
    let config = Config {
        preset: Preset::Small,
        python_path: "/usr/bin/python3".to_string(),
        script_path: "/tmp/test.py".to_string(),
        args: vec![],
        workdir: None,
    };

    let sandbox = Sandbox::new(config);
    // 实际测试需要更多环境准备
}
```

---

## 任务依赖关系

```
Task 1 (脚手架)
    │
    ├── Task 2 (配置系统) ← Task 1
    │
    ├── Task 3 (rootless) ← Task 1
    │
    ├── Task 4 (seccomp) ← Task 1
    │
    ├── Task 5 (cgroups) ← Task 1
    │
    ├── Task 6 (namespace) ← Task 1
    │
    ├── Task 7 (mount) ← Task 1, 6
    │
    ├── Task 8 (sandbox) ← Task 2, 3, 5, 6, 7
    │
    ├── Task 9 (IPC) ← Task 1
    │
    ├── Task 10 (pool) ← Task 1, 8
    │
    ├── Task 11 (daemon) ← Task 9, 10
    │
    ├── Task 12 (CLI) ← Task 1, 2
    │
    ├── Task 13 (main) ← Task 11, 12
    │
    └── Task 14 (测试) ← Task 13
```

---

## 验证清单

- [ ] 所有模块 cargo build 通过
- [ ] cargo test 通过
- [ ] clippy 无警告
- [ ] 文档完整
