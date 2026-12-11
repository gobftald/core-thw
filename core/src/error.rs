#![doc = include_str!("error.md")]
#![stable(feature = "error_in_core", since = "1.81.0")]

use crate::fmt::{Debug, Display};

//# 7
/// `Error` is a trait representing the basic expectations for error values,
/// i.e., values of type `E` in [`Result<T, E>`].
///
#[stable(feature = "rust1", since = "1.0.0")]
#[rustc_diagnostic_item = "Error"]
//# Allows downstream alloc / std crates to write impl dyn Error { ... } (like
//# .downcast_ref::<T>() and .is::<T>()) on the trait object dyn Error defined in core.
#[rustc_has_incoherent_inherent_impls]
//# Silences rustc's multiple_supertrait_upcastable lint when Error has two supertraits
//# (Debug + Display), allowing &dyn Error to upcast to &dyn Debug or &dyn Display.
#[allow(multiple_supertrait_upcastable)]
pub trait Error: Debug + Display {

}
