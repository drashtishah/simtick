//! Offline experiments on fictional equities.
#![forbid(unsafe_code)]
mod error;
mod numeric;
pub use error::{Error, Result};
pub mod analysis;
pub mod backtest;
pub mod execution;
pub mod experiment;
pub mod exposure;
pub mod generator;
pub mod macro_paths;
pub mod scenario;
pub mod stress;
pub mod units;
