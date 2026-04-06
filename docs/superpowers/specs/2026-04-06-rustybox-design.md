# RustyBox 架构设计文档

**版本:** v1.0.0  
**状态:** Draft  
**日期:** 2026-04-06  
**作者:** RustyBox Team  

---

## 1. 系统架构概览

```
┌──────────────────────────────────────────────────────────────┐
│                         CLI / Library                         │
│                    (rustybox-cli / cocoon)                    │
└────────────────────────┬─────────────────────────────────────┘
                         │ Unix Domain Socket
                         ▼
┌──────────────────────────────────────────────────────────────┐
│                    沙箱管理器 (Manager)                        │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐           │
│  │ 沙箱进程 #1  │  │ 沙箱进程 #2  │  │ 沙箱进程 #N  │  ← 预热池  │
│  │  (Idle)    │  │  (Idle)    │  │  (Idle)    │           │
│  └─────────────┘  └─────────────┘  └─────────────┘           │
│         ↑                                                   │
│    fork/exec                                                │
└─────────────────────────────────────────────────────────────┘
```

### 组件说明

| 组件 | 职责 |
|------|------|
| `rustybox-cli` | CLI 入口，解析参数，与 Manager 通信 |
| `cocoon` (core) | 核心库，供 LangGraph 等框架集成 |
| `cocoon-daemon` | Manager 进程，管理沙箱进程池 |

---

## 2. 进程模型

采用 **Parent-Monitor-Child** 三级模型：

```
Parent (CLI/Library)
    │
    │ UDS 命令
    ▼
Manager (Daemon)
    │
    │ fork + clone
    ▼
Worker (沙箱进程)
    │
    │ execve("/path/to/python", script)
    ▼
Script 执行
```

**Worker 进程内部：**
1. 创建 user namespace（Rootless UID 映射）
2. 创建 mount namespace（Shadow FS）
3. 应用 cgroups 限制
4. 加载 seccomp 过滤器
5. `exec` 目标脚本

---

## 3. 文件系统隔离 (Shadow FS)

不使用镜像，采用 **Dynamic Bind Mounts**：

```
宿主机 (只读)           沙箱内 (隔离)
─────────────────      ─────────────────
/usr            ──bind──▶ /usr      (ro)
/lib            ──bind──▶ /lib      (ro)
/lib64          ──bind──▶ /lib64    (ro)
/etc/alternatives ─bind─▶ /etc/alternatives (ro)
/tmp            ──bind──▶ /tmp      (rw, tmpfs in memory)
/var/tmp        ──bind──▶ /var/tmp   (rw, tmpfs in memory)
[用户指定路径]   ──bind──▶ /workdir  (rw)
```

**挂载顺序关键**：
1. 先创建新 mount namespace
2. 挂载 tmpfs 到 `/tmp`, `/var/tmp`
3. 绑定挂载系统目录 (ro)
4. 绑定挂载用户工作目录 (rw)
5. `pivot_root` 到新 root

---

## 4. Rootless 用户映射

```text
沙箱内 UID/GID     宿主机 UID/GID
────────────────   ────────────────
UID 0 (root)   →  UID 65534 (nobody)
UID 1-65534    →  UID 65534 (不可信)
GID 0 (root)   →  GID 65534 (nobody)
GID 1-65534    →  GID 65534 (不可信)
```

这通过 `/proc/self/uid_map` 和 `/proc/self/gid_map` 配置。

---

## 5. 资源限制 (Cgroups v2)

```
/sys/fs/cgroup/
├── rustsandbox/
│   ├── memory.max          # 64MB (default)
│   ├── cpu.max             # 1 CPU (default)
│   ├── pids.max            # 128
│   └── io.max              # 限制 IO 吞吐
```

预设配置：

| Preset | Memory | CPU | Pids |
|--------|--------|-----|------|
| `tiny` | 16MB | 0.25 | 32 |
| `small` | 64MB | 0.5 | 64 |
| `medium` | 256MB | 1 | 128 |
| `custom` | 用户定义 | 用户定义 | 用户定义 |

---

## 6. Seccomp 策略

采用 **宽松模式**（类似 Docker 默认 profile）：

**允许**：`read`, `write`, `exit`, `sigreturn`, `brk`, `mmap`, `mprotect`, `prctl`, `arch_prctl`, `access`, `pipe`, `poll`, `select`, `recvfrom`, `sendto`, `shutdown`, `socket`, `clone`, `fork`, `vfork`, `execve`, `wait4`, `kill`, `fcntl`, `fsync`, `fdatasync`, `truncate`, `ftruncate`, `getdents`, `getcwd`, `chdir`, `rename`, `mkdir`, `rmdir`, `unlink`, `symlink`, `link`, `chmod`, `chown`, `getuid`, `geteuid`, `getgid`, `getegid`, ...

**禁止**：`mount`, `umount2`, `pivot_root`, `keyctl`, `add_key`, `request_key`, `ptrace`, `perf_event_open`, ...

---

## 7. IPC 协议 (Unix Domain Socket)

**Socket 路径**：`/run/cocoon/cocoon.sock`（或 `XDG_RUNTIME_DIR` 下）

**命令格式**（JSON over UDS）：

```json
// CLI → Manager: 执行脚本
{
  "cmd": "exec",
  "id": "uuid-123",
  "script": "/path/to/script.py",
  "args": ["arg1", "arg2"],
  "preset": "small",
  "python_path": "/usr/bin/python3"
}

// Manager → CLI: 执行结果
{
  "cmd": "result",
  "id": "uuid-123",
  "exit_code": 0,
  "stdout": "Hello World\n",
  "stderr": "",
  "execution_time_ms": 12,
  "memory_peak_mb": 45
}
```

**其他命令**：
- `ping` - 健康检查
- `stats` - 获取沙箱池状态
- `shutdown` - 关闭 Manager

---

## 8. CLI / Library API

### CLI 用法

```bash
# 文件执行
rustybox run --python /usr/bin/python3 /path/to/script.py

# stdin 执行
echo 'print(1+1)' | rustybox run --python /usr/bin/python3

# 指定 preset
rustybox run --preset small --python /usr/bin/python3 script.py

# 自定义资源限制
rustybox run --memory 128mb --cpus 2 --pids 256 script.py

# 查看池状态
rustybox status

# 关闭 daemon
rustybox shutdown
```

### Library API

```rust
use cocoon::{Cocoon, Config, Preset};

// 创建沙箱
let cocoon = Cocoon::new("/run/cocoon/cocoon.sock").unwrap();

// 执行脚本
let result = cocoon.run(
    "/path/to/script.py",
    Config::Preset(Preset::Small),
    "/usr/bin/python3"
).await?;

println!("Exit code: {}", result.exit_code);
println!("Output: {}", result.stdout);
```

---

## 9. 目录结构

```
cocoon/
├── Cargo.toml
├── src/
│   ├── main.rs              # CLI 入口
│   ├── lib.rs               # Library 入口
│   ├── daemon/              # Manager 实现
│   │   ├── mod.rs
│   │   ├── pool.rs          # 进程池管理
│   │   ├── sandbox.rs       # 沙箱 worker 实现
│   │   └── ipc.rs           # UDS 通信
│   ├── sandbox/             # 沙箱配置
│   │   ├── mod.rs
│   │   ├── namespace.rs     # Namespace 管理
│   │   ├── mount.rs         # 挂载逻辑
│   │   ├── cgroup.rs        # Cgroups 配置
│   │   ├── seccomp.rs      # Seccomp 过滤器
│   │   └── rootless.rs      # Rootless 映射
│   ├── config/              # 配置解析
│   │   └── mod.rs
│   └── cli/                 # CLI 参数解析
│       └── mod.rs
└── tests/                   # 集成测试
```

---

## 10. 依赖

```toml
[dependencies]
nix = "0.27"          # 系统调用封装
libc = "0.2"          # 底层 C 接口
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1", features = ["net-unix-datagram", "sync"] }
anyhow = "1.0"        # 错误处理
clap = { version = "4", features = ["derive"] }
```

---

## 11. 验收标准

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 冷启动延迟 | < 50ms | `time rustybox run script.py` |
| 热启动延迟 | < 5ms | 第二次执行同一沙箱 |
| 内存占用 | < 5MB (idle) | `ps aux` RSS |
| 内存限制 | 严格限制在 preset 内 | OOM killer 验证 |
| 网络隔离 | 完全无法访问外网 | `curl 8.8.8.8` 失败 |
| Root 逃逸 | 即使内部 root 无法修改宿主机 | 尝试 `rm /etc/passwd` |
| Python 兼容 | 标准库 + 常见第三方库可用 | 运行 pytest 测试 |
