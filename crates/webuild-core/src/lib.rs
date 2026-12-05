//! Núcleo do webuild — manifesto, scaffold, specs, testes e relatórios.

pub mod error;
pub mod json;
pub mod lang;
pub mod manifest;
pub mod project;
pub mod report;
pub mod scan;
pub mod template;
pub mod util;

pub use error::{Error, Result};

/// Versão do webuild.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
