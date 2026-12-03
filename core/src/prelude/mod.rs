//! The core prelude
//!
//! This module is intended for users of core which do not link to std as well.
//! This module is imported by default when `#![no_std]` is used in the same
//! manner as the standard library's prelude.

//# 7
// No formatting: this file is nothing but re-exports, and their order is worth preserving.
#![cfg_attr(rustfmt, rustfmt::skip)]

//# 10
#![stable(feature = "core_prelude", since = "1.4.0")]

//# 12
pub mod v1;

//# 52
/// The 2024 version of the core prelude.
///
/// See the [module-level documentation](self) for more.
#[stable(feature = "prelude_2024", since = "1.85.0")]
//# 56
pub mod rust_2024 {
    //# 57
    #[stable(feature = "rust1", since = "1.0.0")]
    #[doc(no_inline)]
    //# 59
    pub use super::v1::*;

    //# 65
    #[stable(feature = "prelude_2021", since = "1.55.0")]
    #[doc(no_inline)]
    //# 67
    pub use crate::convert::TryFrom;
}

//# v1.rs <- Rust 2015 & Rust 2018
//# mod.rs <- Rust 2021 & Rust 2024
