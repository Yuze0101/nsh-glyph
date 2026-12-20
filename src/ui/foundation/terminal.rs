//! Compatibility layer for the terminal Cell dialect helpers.
//!
//! Components ask [`super::dialect::Dialect`] what the running surface can
//! draw. These names stay available for callers written against the earlier
//! terminal helper module.

#[allow(
    unused_imports,
    reason = "compatibility layer for earlier terminal helpers"
)]
pub use super::dialect::is_terminal;
#[allow(
    unused_imports,
    reason = "compatibility layer for earlier terminal helpers"
)]
pub(crate) use super::dialect::{braille_5x5, cell_height};
