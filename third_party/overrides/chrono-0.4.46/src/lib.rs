//! Maintained, API-compatible chrono replacement.
//!
//! The upstream `chrono` crate is unmaintained (RUSTSEC-2026-0543). This path
//! override redirects all consumers to the maintained `sad-chrono` fork with
//! the same 0.4.x API and security fixes.
pub use sad_chrono::*;
