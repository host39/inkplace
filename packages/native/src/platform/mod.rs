//! How each web view reports a certificate it refuses and learns about the trusted ones. Both
//! verify every connection, and accept a trusted certificate only for its own host.

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "android")]
pub use android::{forget, init, trust, watch};
#[cfg(target_os = "linux")]
pub use linux::{forget, trust, watch};
