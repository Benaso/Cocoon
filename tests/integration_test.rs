#![cfg(target_os = "linux")]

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
    let _ = sandbox;
    // 实际测试需要更多环境准备
}
