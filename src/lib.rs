//! Offline experiments on fictional equities.
#![forbid(unsafe_code)]
mod error;
pub use error::{Error, Result};
pub mod generator;
pub mod scenario;
