//! Backwards-compatible formatter module for the language server.
//!
//! The formatter implementation lives in the dedicated `vass-fmt` crate so
//! CLI, editor, and library consumers share one implementation.

pub use vass_fmt::{FormatOptions, format_source, format_source_with_options};
