//! Optional values.
//!
//! Type [`Option`] represents an optional value: every [`Option`]
//! is either [`Some`] and contains a value, or [`None`], and
//! does not. [`Option`] types are very common in Rust code, as
//! they have a number of uses:

//# 582
#![stable(feature = "rust1", since = "1.0.0")]

//# 580
use crate::marker::Destruct;

//# 596
/// The `Option` type. See [the module level documentation](self) for more.
#[stable(feature = "rust1", since = "1.0.0")]
//# 600
pub enum Option<T> {
    /// No value.
    #[lang = "None"]
    #[stable(feature = "rust1", since = "1.0.0")]
    None,
    /// Some value of type `T`.
    #[lang = "Some"]
    #[stable(feature = "rust1", since = "1.0.0")]
    Some(#[stable(feature = "rust1", since = "1.0.0")] T),
}

//# 611
/////////////////////////////////////////////////////////////////////////////
// Type implementation
/////////////////////////////////////////////////////////////////////////////

//# 615
impl<T> Option<T> {
    //# 1020
    /// Returns the contained [`Some`] value or a provided default.
    ///
    /// Arguments passed to `unwrap_or` are eagerly evaluated; if you are passing
    /// the result of a function call, it is recommended to use [`unwrap_or_else`],
    /// which is lazily evaluated.
    ///
    /// [`unwrap_or_else`]: Option::unwrap_or_else
    ///
    /// # Examples
    ///
    /// ```
    /// assert_eq!(Some("car").unwrap_or("bike"), "car");
    /// assert_eq!(None.unwrap_or("bike"), "bike");
    /// ```
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    #[rustc_const_unstable(feature = "const_option_ops", issue = "143956")]
    //#[rustc_allow_const_fn_unstable(const_precise_live_drops)]
    // 1038
    pub const fn unwrap_or(self, default: T) -> T
    //# both self and default complain about '#![feature(const_destruct)]'
    //# default: T case is trivial, see 'T: [const] Destruct,' below
    //# but self (Option<T>) is not so trivial:
    //# - In Option::Some(val) => val: You destructured self and moved its inner field val (T).
    //# The outer self (Option<T>) variable still sits in its stack slot and reaches the end of the
    //# function scope }
    //# - In Option::None => default: self was never moved at all—it still holds the Option::None
    //# value until the closing brace }, where self goes out of scope and is dropped.
    //#
    //# Without #![feature(const_destruct)] rustc does not activate the [const] Destruct effect goal
    //# solver during const-safety checking—so it ignores the where Self: [const] Destruct bound 
    where
        //# This also requires the Freeze auto trait (#[lang = "freeze"]) in core::marker whenever it
        //# evaluates const destructors ([const] Destruct) or interior mutability checks during const
        //# evaluation.
        //#
        //# When rustc checks whether dropping default: T inside a const fn (T: [const] Destruct) is safe
        //# at compile time, it verifies whether T contains any interior mutability (UnsafeCell) that could
        //# be mutated during destruction. To make that determination, the compiler looks up the freeze lang
        //# item (#[lang = "freeze"]).
        //# Since const values are strictly immutable and can be placed directly into read-only memory
        //# segments like .rodata. So any attempt to write to an UnsafeCell inside it at runtime causes an
        //# immediate hardware memory protection fault / crash.
        //#
        //# Because Freeze is an auto trait, rustc automatically implements it for all types that don't
        //# contain UnsafeCell — you do not need to write any impl Freeze blocks manually.
        T: [const] Destruct,
    {
        match self {
            Some(x) => x,
            None => default,
        }
    }
}