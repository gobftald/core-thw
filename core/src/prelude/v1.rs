//! The first version of the core prelude.
//!
//! See the [module-level documentation](super) for more.

//# 5
#![stable(feature = "core_prelude", since = "1.4.0")]

//# 10
// Re-exported core operators
#[stable(feature = "core_prelude", since = "1.4.0")]
#[doc(no_inline)]
//# 13
pub use crate::marker::Sized;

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