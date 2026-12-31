//! Shared application code used by the desktop executable and CEF bundler.

pub mod shared;

#[cfg(target_os = "macos")]
mod mac;
