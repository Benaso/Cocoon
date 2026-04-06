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