//! The three sizes every sized component takes.

use nsh_core::prelude::*;

/// A component's size; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum Size {
    /// The size of the reference images.
    #[default]
    Default,
    /// One step smaller.
    Small,
    /// One step larger.
    Large,
}
