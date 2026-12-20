//! The first version of the core prelude.
//!
//! See the [module-level documentation](super) for more.

//# 5
#![stable(feature = "core_prelude", since = "1.4.0")]

//# 7
// No formatting: this file is nothing but re-exports, and their order is worth preserving.
#![cfg_attr(rustfmt, rustfmt::skip)]

//# 10
// Re-exported core operators
#[stable(feature = "core_prelude", since = "1.4.0")]
#[doc(no_inline)]
//# 13
pub use crate::marker::{Copy, Send, Sized, Sync, Unpin};
//# 14
#[stable(feature = "core_prelude", since = "1.4.0")]
#[doc(no_inline)]
//# 16
pub use crate::ops::{Drop, Fn, FnMut, FnOnce};

//# 21
// Re-exported functions
//# 25
#[stable(feature = "size_of_prelude", since = "1.80.0")]
#[doc(no_inline)]
pub use crate::mem::size_of;
//# 29
// Re-exported types and traits
//# 30
#[stable(feature = "core_prelude", since = "1.4.0")]
#[doc(no_inline)]
pub use crate::clone::Clone;
//# 33
#[stable(feature = "core_prelude", since = "1.4.0")]
#[doc(no_inline)]
pub use crate::cmp::{Eq, Ord, PartialEq, PartialOrd};
//# 36
#[stable(feature = "core_prelude", since = "1.4.0")]
#[doc(no_inline)]
pub use crate::convert::{From, Into};
//# 39
#[stable(feature = "core_prelude", since = "1.4.0")]
#[doc(no_inline)]
pub use crate::default::Default;
//# 42
#[stable(feature = "core_prelude", since = "1.4.0")]
#[doc(no_inline)]
pub use crate::iter::{DoubleEndedIterator, IntoIterator, Iterator};

//# 45
//# It tells rustdoc to render a pub use re-export as a clickable link in the "Re-exports"
//# section instead of copying the full documentation page into the current module.
//#
//# Without #[doc(no_inline)], rustdoc treats pub use from inside the same crate as an inlined
//# item—duplicating the entire Option documentation page inside core::prelude::v1::Option as 
//# well as core::option::Option.
#[stable(feature = "core_prelude", since = "1.4.0")]
#[doc(no_inline)]
//# 47
pub use crate::option::Option::{self, None, Some};

//# 48
#[stable(feature = "core_prelude", since = "1.4.0")]
#[doc(no_inline)]
pub use crate::result::Result::{self, Err, Ok};

//# 52
// Re-exported built-in macros
//# 53
#[stable(feature = "builtin_macro_prelude", since = "1.38.0")]
#[doc(no_inline)]
pub use crate::fmt::macros::Debug;
//# 56
#[stable(feature = "builtin_macro_prelude", since = "1.38.0")]
#[doc(no_inline)]
//# 58
pub use crate::hash::macros::Hash;

//# 60
#[stable(feature = "builtin_macro_prelude", since = "1.38.0")]
#[doc(no_inline)]
pub use crate::{
    assert, cfg, concat, format_args, format_args_nl, include_str, stringify,
};

//# 76
// Do not `doc(no_inline)` so that they become doc items on their own
// (no public module for them to be re-exported from).
#[stable(feature = "builtin_macro_prelude", since = "1.38.0")]
//# 79
pub use crate::macros::builtin::derive;

//# 83
#[unstable(feature = "derive_const", issue = "118304")]
pub use crate::macros::builtin::derive_const;
