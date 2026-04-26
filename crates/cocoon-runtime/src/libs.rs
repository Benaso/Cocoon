#[cfg(not(unix))]
compile_error!(
    "cocoon-runtime is Unix-only because it requires Unix domain sockets and Linux sandbox primitives."
);

#[cfg(unix)]
pub mod daemon;
#[cfg(unix)]
pub mod daemon_api;
#[cfg(unix)]
pub mod pool;
#[cfg(unix)]
pub mod sandbox;
#[cfg(unix)]
pub mod task;
#[cfg(unix)]
pub mod worker;
