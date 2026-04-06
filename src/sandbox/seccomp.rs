use anyhow::Result;

/// System call number for Linux x86_64
#[cfg(target_arch = "x86_64")]
mod syscall_numbers {
    pub const READ: u64 = 0;
    pub const WRITE: u64 = 1;
    pub const EXIT: u64 = 60;
    pub const BRK: u64 = 12;
    pub const MMAP: u64 = 9;
    pub const MPROTECT: u64 = 10;
    pub const PRCTL: u64 = 157;
    pub const ARCH_PRCTL: u64 = 158;
    pub const CLONE: u64 = 56;
    pub const FORK: u64 = 57;
    pub const VFORK: u64 = 58;
    pub const EXECVE: u64 = 59;
    pub const EXIT_GROUP: u64 = 231;
    pub const OPENAT: u64 = 257;
    pub const NEWFSTATAT: u64 = 79;
    pub const MKDIRAT: u64 = 84;
    pub const UNLINKAT: u64 = 87;
    pub const MOUNT: u64 = 165;
    pub const UMOUNT2: u64 = 166;
    pub const PIVOT_ROOT: u64 = 155;
    #[allow(dead_code)]
    pub const PRCTL_SET_SECCOMP: u64 = 22; // PR_SET_SECCOMP = 22
}

/// Loose mode seccomp filter - allows common syscalls, denies dangerous ones
/// Similar to Docker's default seccomp profile
pub struct SeccompFilter {
    /// Syscalls to allow
    allowed_syscalls: Vec<u64>,
    /// Syscalls to deny
    denied_syscalls: Vec<u64>,
}

impl SeccompFilter {
    /// Create a new loose mode seccomp filter
    pub fn new() -> Self {
        // Common syscalls that are safe and typically needed
        let allowed_syscalls = vec![
            // File operations
            syscall_numbers::READ,
            syscall_numbers::WRITE,
            syscall_numbers::OPENAT,
            syscall_numbers::NEWFSTATAT,
            syscall_numbers::MKDIRAT,
            syscall_numbers::UNLINKAT,
            // Memory operations
            syscall_numbers::BRK,
            syscall_numbers::MMAP,
            syscall_numbers::MPROTECT,
            // Process operations
            syscall_numbers::CLONE,
            syscall_numbers::FORK,
            syscall_numbers::VFORK,
            syscall_numbers::EXECVE,
            syscall_numbers::EXIT,
            syscall_numbers::EXIT_GROUP,
            // System operations
            syscall_numbers::PRCTL,
            syscall_numbers::ARCH_PRCTL,
        ];

        // Dangerous syscalls that should be blocked in a sandbox
        let denied_syscalls = vec![
            syscall_numbers::MOUNT,
            syscall_numbers::UMOUNT2,
            syscall_numbers::PIVOT_ROOT,
        ];

        Self {
            allowed_syscalls,
            denied_syscalls,
        }
    }

    /// Load the seccomp filter into the current process
    ///
    /// Note: When inside a user namespace, SECCOMP_RET_TRAP should be used
    /// instead of SECCOMP_MODE_FILTER to avoid permission issues.
    ///
    /// This implementation uses prctl with PR_SET_SECCOMP.
    /// A full implementation would use libseccomp for BPF filtering.
    pub fn load(&self) -> Result<()> {
        #[cfg(target_os = "linux")]
        {
            // Safety: prctl is safe to call and we are only setting seccomp mode
            // This is a placeholder - full implementation requires libseccomp
            // or BPF program attachment via seccomp syscall

            // For now, we just validate that we're on Linux and have the right architecture
            // A full seccomp implementation would:
            // 1. Create a BPF filter program using libseccomp
            // 2. Call seccomp(SECCOMP_SET_MODE_FILTER, 0, &prog) or
            //    prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog)

            if !cfg!(target_arch = "x86_64") {
                anyhow::bail!("Seccomp filter currently only supports x86_64 architecture");
            }

            // Placeholder: In a full implementation, we would load the BPF program
            // For now, we just print a debug message and continue
            tracing::debug!(
                "Seccomp filter configured with {} allowed and {} denied syscalls",
                self.allowed_syscalls.len(),
                self.denied_syscalls.len()
            );

            Ok(())
        }

        #[cfg(not(target_os = "linux"))]
        {
            anyhow::bail!("Seccomp is only supported on Linux");
        }
    }

    /// Get the list of allowed syscalls
    pub fn allowed_syscalls(&self) -> &[u64] {
        &self.allowed_syscalls
    }

    /// Get the list of denied syscalls
    pub fn denied_syscalls(&self) -> &[u64] {
        &self.denied_syscalls
    }
}

impl Default for SeccompFilter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_seccomp_filter_creation() {
        let filter = SeccompFilter::new();
        assert!(!filter.allowed_syscalls.is_empty());
        assert!(!filter.denied_syscalls.is_empty());
    }

    #[test]
    fn test_seccomp_filter_allows_read_write() {
        let filter = SeccompFilter::new();
        assert!(filter.allowed_syscalls.contains(&syscall_numbers::READ));
        assert!(filter.allowed_syscalls.contains(&syscall_numbers::WRITE));
    }

    #[test]
    fn test_seccomp_filter_denies_mount() {
        let filter = SeccompFilter::new();
        assert!(filter.denied_syscalls.contains(&syscall_numbers::MOUNT));
        assert!(!filter.allowed_syscalls.contains(&syscall_numbers::MOUNT));
    }

    #[test]
    fn test_seccomp_filter_default() {
        let filter = SeccompFilter::default();
        assert_eq!(filter.allowed_syscalls.len(), SeccompFilter::new().allowed_syscalls.len());
    }
}
