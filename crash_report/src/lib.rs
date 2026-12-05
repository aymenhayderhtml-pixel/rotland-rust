//! Crash folder: writes one folder of evidence after a panic (pure logic, no game types).
//! The panic hook that calls it lives in the `rotland` crate.

pub mod config;
pub mod folder;
pub mod panic;
pub mod ring;

pub use config::CrashConfig;
pub use folder::{CrashInfo, crash_folder_name, write_crash_folder};
pub use panic::panic_message;
pub use ring::SharedLogRing;
