# RustyBox 测试用例文档

**版本:** v1.0.0  
**日期:** 2026-04-06  
**目标:** RustyBox 轻量级沙箱运行时

---

## 测试环境要求

### 系统要求
- Linux (内核 5.0+)，推荐 Ubuntu 20.04+ / Debian 11+
- 已安装 Rust 工具链 (`rustc`, `cargo`)
- 已安装 Python 3.x

### 权限要求
- 测试需要 **root 权限**（用于创建 namespaces, cgroups, mount 等操作）

---

## 前置准备

### 1. 安装 Rust 工具链

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
rustc --version  # 预期: rustc 1.70+
cargo --version  # 预期: cargo 1.70+
```

### 2. 安装 Linux Target

```bash
rustup target add x86_64-unknown-linux-gnu
```

### 3. 创建测试用户（非必需，用于非 root 测试）

```bash
# 创建普通用户用于测试非 root 场景
sudo useradd -m testuser
sudo passwd testuser
```

---

## 构建测试

### 构建项目

```bash
cd /path/to/Cocoon
cargo build --release --target x86_64-unknown-linux-gnu
```

**预期结果:**
```
   Compiling cocoon v0.1.0
    Finished release [optimized] target(s) in XX.XX s
```

### 验证二进制文件

```bash
ls -la target/x86_64-unknown-linux-gnu/release/cocoon
file target/x86_64-unknown-linux-gnu/release/cocoon
```

**预期结果:**
```
-rwxr-xr-x cocoon (ELF 64-bit LSB executable, x86-64)
```

---

## 单元测试

### 运行所有单元测试

```bash
cargo test --target x86_64-unknown-linux-gnu
```

**预期结果:**
```
running 5 tests
test test_medium_preset ... ok
test test_small_preset ... ok
test test_tiny_preset ... ok
test test_seccomp_filter_allows_read ... ok
test test_seccomp_filter_denies_mount ... ok
test result: ok. 5 passed; 0 failed
```

### 运行配置模块测试

```bash
cargo test config --target x86_64-unknown-linux-gnu
```

**预期结果:**
```
running 3 tests
test test_tiny_preset ... ok
test test_small_preset ... ok
test test_medium_preset ... ok
test result: ok. 3 passed; 0 failed
```

### 运行 Seccomp 模块测试

```bash
cargo test seccomp --target x86_64-unknown-linux-gnu
```

**预期结果:**
```
running 2 tests
test test_seccomp_filter_allows_read ... ok
test test_seccomp_filter_denies_mount ... ok
test result: ok. 2 passed; 0 failed
```

---

## 集成测试

### 运行集成测试（需要 root）

```bash
sudo cargo test --test integration_test --target x86_64-unknown-linux-gnu -- --ignored
```

**预期结果:**
```
running 1 tests
test test_sandbox_basic ... ok (ignored but compiled)
test result: ok. 0 passed; 0 failed; 1 ignored
```

### 手动验证沙箱创建

```bash
# 创建测试脚本
cat > /tmp/test_sandbox.py << 'EOF'
#!/usr/bin/env python3
print("Hello from sandbox!")
import os
print(f"UID: {os.getuid()}, GID: {os.getgid()}")
EOF

# 以 root 运行沙箱测试（需要 root 权限创建 namespace）
sudo target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    /tmp/test_sandbox.py
```

**预期结果:**
```
Running script with python: /usr/bin/python3, preset: small
Hello from sandbox!
UID: 0, GID: 0
```

---

## CLI 功能测试

### 帮助命令

```bash
./target/x86_64-unknown-linux-gnu/release/cocoon --help
```

**预期输出:**
```
cocoon 0.1.0
Lightweight sandbox runtime for AI agents

Usage: cocoon <COMMAND>

Commands:
  run       Execute a script in sandbox
  status    Show daemon status
  shutdown  Shutdown daemon

Run 'cocoon <COMMAND> --help' for more information on a command.
```

### Run 命令帮助

```bash
./target/x86_64-unknown-linux-gnu/release/cocoon run --help
```

**预期输出:**
```
Execute a script in sandbox

Usage: cocoon run [OPTIONS] [SCRIPT]

Arguments:
  [SCRIPT]  Script path or stdin

Options:
  --python <PYTHON>  Python interpreter path [default: /usr/bin/python3]
  --preset <PRESET>  Preset: tiny, small, medium, custom [default: small]
  --memory <MEMORY>  Memory limit (e.g., 64mb)
  --cpus <CPUS>      CPU limit (ratio)
  --pids <PIDS>      Max processes
  -h, --help         Print help
```

---

## Preset 配置测试

### Tiny Preset（16MB 内存）

```bash
sudo ./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    --preset tiny \
    -e 'print("tiny preset test")'
```

**预期结果:**
```
tiny preset test
```

### Small Preset（64MB 内存）

```bash
sudo ./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    --preset small \
    -e 'print("small preset test")'
```

**预期结果:**
```
small preset test
```

### Medium Preset（256MB 内存）

```bash
sudo ./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    --preset medium \
    -e 'print("medium preset test")'
```

**预期结果:**
```
medium preset test
```

---

## 内存限制测试

### 内存限制生效验证

```bash
# 创建会占用大量内存的脚本
cat > /tmp/memory_test.py << 'EOF'
#!/usr/bin/env python3
# 尝试分配 100MB 内存
import sys

data = bytearray(100 * 1024 * 1024)  # 100MB
print(f"Allocated {len(data)} bytes")
EOF

# 使用 64MB preset 运行，应该被 OOM Kill 或 MemoryError
sudo ./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    --preset small \
    /tmp/memory_test.py
```

**预期结果（内存限制生效）:**
```
# 方案 A: Python MemoryError
MemoryError

# 或方案 B: 进程被 OOM Killer 杀死（dmesg 可看到）
Killed
```

**验证内存限制:**
```bash
# 检查 cgroup 限制
cat /sys/fs/cgroup/cocoon/*/memory.max
# 预期: 67108864 (64MB = 64 * 1024 * 1024)
```

---

## 网络隔离测试

### 验证网络隔离

```bash
# 创建尝试访问网络的脚本
cat > /tmp/network_test.py << 'EOF'
#!/usr/bin/env python3
import socket
try:
    socket.create_connection(("8.8.8.8", 53), timeout=2)
    print("ERROR: Network access allowed!")
except Exception as e:
    print(f"Network blocked as expected: {type(e).__name__}")
EOF

sudo ./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    --preset small \
    /tmp/network_test.py
```

**预期结果:**
```
Network blocked as expected: OSError
```

---

## Root 逃逸测试

### 验证沙箱内 root 无法修改宿主机

```bash
# 创建尝试修改宿主机 /etc/passwd 的脚本
cat > /tmp/escape_test.py << 'EOF'
#!/usr/bin/env python3
import os

# 尝试删除宿主机的 /etc/passwd
try:
    os.remove("/etc/passwd")
    print("ERROR: Escaped! /etc/passwd deleted!")
except PermissionError:
    print("SAFE: Permission denied (as expected)")
except Exception as e:
    print(f"Safe: {type(e).__name__}: {e}")
EOF

sudo ./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    --preset small \
    /tmp/escape_test.py
```

**预期结果:**
```
SAFE: Permission denied (as expected)
```

**验证宿主机文件未被修改:**
```bash
ls -la /etc/passwd  # 确认文件存在且未被修改
```

---

## 性能测试

### 冷启动延迟测试

```bash
# 测量首次启动延迟
START=$(date +%s%N)
sudo ./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    --preset small \
    -e 'print("cold start")'
END=$(date +%s%N)
ELAPSED=$(( (END - START) / 1000000 ))
echo "Cold start: ${ELAPSED}ms"
```

**预期结果:**
```
cold start
Cold start: <50ms
```

### 热启动延迟测试（Daemon 模式）

```bash
# 预热后测量启动延迟
sudo ./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    --preset small \
    -e 'print("warm start 1")'

START=$(date +%s%N)
sudo ./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    --preset small \
    -e 'print("warm start 2")'
END=$(date +%s%N)
ELAPSED=$(( (END - START) / 1000000 ))
echo "Warm start: ${ELAPSED}ms"
```

**预期结果:**
```
warm start 1
warm start 2
Warm start: <5ms
```

### 内存占用测试

```bash
# 检查空闲进程内存占用
sudo ./target/x86_64-unknown-linux-gnu/release/cocoon daemon &
sleep 1
ps aux | grep cocoon | grep -v grep
```

**预期结果:**
```
RSS < 5MB
```

---

## Daemon 模式测试

### 启动 Daemon

```bash
sudo ./target/x86_64-unknown-linux-gnu/release/cocoon daemon &
echo "Daemon PID: $!"
```

**预期结果:**
```
Daemon PID: XXXXX
```

### 检查 Daemon 状态

```bash
./target/x86_64-unknown-linux-gnu/release/cocoon status
```

**预期结果:**
```
Cocoon daemon status
Pool size: 0/10
Active sandboxes: 0
```

### 通过 Daemon 执行脚本

```bash
./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    --preset small \
    -e 'print("via daemon")'
```

**预期结果:**
```
via daemon
```

### 关闭 Daemon

```bash
./target/x86_64-unknown-linux-gnu/release/cocoon shutdown
```

**预期结果:**
```
Shutting down cocoon daemon
```

---

## 错误处理测试

### 无效 Python 路径

```bash
sudo ./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /nonexistent/python \
    --preset small \
    -e 'print("test")'
```

**预期结果:**
```
Error: Invalid python path
```

### 无效 Preset

```bash
sudo ./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    --preset invalid_preset \
    -e 'print("test")'
```

**预期结果:**
```
Error: Invalid preset 'invalid_preset'. Valid: tiny, small, medium, custom
```

### 脚本不存在

```bash
sudo ./target/x86_64-unknown-linux-gnu/release/cocoon run \
    --python /usr/bin/python3 \
    /nonexistent/script.py
```

**预期结果:**
```
Error: No such file or directory (os error 2)
```

---

## 清理测试环境

```bash
# 停止所有 cocoon 进程
sudo pkill -9 cocoon

# 清理 cgroups
sudo rm -rf /sys/fs/cgroup/cocoon

# 清理 socket 文件
sudo rm -f /run/cocoon/cocoon.sock

# 清理测试文件
rm -f /tmp/test_sandbox.py /tmp/memory_test.py /tmp/network_test.py /tmp/escape_test.py
```

---

## 测试用例汇总表

| ID | 测试类别 | 测试项 | 预期结果 | 状态 |
|----|---------|--------|---------|------|
| TC-01 | 构建 | release 构建 | 编译成功 | ⬜ |
| TC-02 | 单元测试 | config 模块测试 | 3 passed | ⬜ |
| TC-03 | 单元测试 | seccomp 模块测试 | 2 passed | ⬜ |
| TC-04 | CLI | 帮助命令 | 正确显示帮助 | ⬜ |
| TC-05 | CLI | run 命令帮助 | 正确显示参数 | ⬜ |
| TC-06 | 功能 | Tiny preset | 正常运行 | ⬜ |
| TC-07 | 功能 | Small preset | 正常运行 | ⬜ |
| TC-08 | 功能 | Medium preset | 正常运行 | ⬜ |
| TC-09 | 资源限制 | 内存限制 64MB | 内存超限被拒绝 | ⬜ |
| TC-10 | 安全 | 网络隔离 | 无法访问外网 | ⬜ |
| TC-11 | 安全 | Root 逃逸防护 | 无法修改宿主机 | ⬜ |
| TC-12 | 性能 | 冷启动延迟 | <50ms | ⬜ |
| TC-13 | 性能 | 热启动延迟 | <5ms | ⬜ |
| TC-14 | 性能 | 空闲内存占用 | <5MB | ⬜ |
| TC-15 | Daemon | 启动 Daemon | 成功启动 | ⬜ |
| TC-16 | Daemon | 查看状态 | 显示池状态 | ⬜ |
| TC-17 | Daemon | 关闭 Daemon | 成功关闭 | ⬜ |
| TC-18 | 错误处理 | 无效 Python 路径 | 错误提示 | ⬜ |
| TC-19 | 错误处理 | 无效 Preset | 错误提示 | ⬜ |
| TC-20 | 错误处理 | 脚本不存在 | 错误提示 | ⬜ |

---

## 测试结果记录

完成测试后，在此处记录结果：

| 测试日期 | 测试人员 | 通过率 | 备注 |
|---------|---------|-------|------|
| | | /20 | |
| | | /20 | |
| | | /20 | |
