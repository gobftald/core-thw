//! The `Clone` trait for types that cannot be 'implicitly copied'.
//!
//! In Rust, some simple types are "implicitly copyable" and when you
//! assign them or pass them as arguments, the receiver will get a copy,
//! leaving the original value in place. These types do not require
//! allocation to copy and do not have finalizers (i.e., they do not
//! contain owned boxes or implement [`Drop`]), so the compiler considers
//! them cheap and safe to copy. For other types copies must be made
//! explicitly, by convention implementing the [`Clone`] trait and calling
//! the [`clone`] method.
//!
//! [`clone`]: Clone::clone
//!
//! Basic usage example:
//!
//! ```
//! let s = String::new(); // String type implements Clone
//! let copy = s.clone(); // so we can clone it
//! ```
//!
//! To easily implement the Clone trait, you can also use
//! `#[derive(Clone)]`. Example:
//!
//! ```
//! #[derive(Clone)] // we add the Clone trait to Morpheus struct
//! struct Morpheus {
//!    blue_pill: f32,
//!    red_pill: i64,
//! }
//!
//! fn main() {
//!    let f = Morpheus { blue_pill: 0.0, red_pill: 0 };
//!    let copy = f.clone(); // and now we can clone it!
//! }
//! ```

//# 37
#![stable(feature = "rust1", since = "1.0.0")]

//# 39
use crate::marker::Destruct;

//# 43
/// A common trait that allows explicit creation of a duplicate value.
//# triggered by Copy trait
#[stable(feature = "rust1", since = "1.0.0")]
#[lang = "clone"]
#[rustc_diagnostic_item = "Clone"]
//# Internal compiler attribute that tells rustc's dead-code analyzer (dead_code lint)
//# to ignore field reads inside a marked trait or method so unused struct fields still
//# trigger "field is never read" warnings.
//#
//# Normally, when any method reads self.my_field, rustc marks my_field as "used" and
//# suppresses the dead_code warning. However, automatic #[derive(...)] macros generate
//# boilerplate code that reads every field on a struct even if the user never uses that
//# field anywhere else in their program. This attribute prevents False Suppression of
//# dead_code Warnings
#[rustc_trivial_field_reads]
#[rustc_const_unstable(feature = "const_clone", issue = "142757")]
//# 194
pub const trait Clone: Sized {
    //# 195
    /// Returns a duplicate of the value.
    ///
    /// Note that what "duplicate" means varies by type:
    /// - For most types, this creates a deep, independent copy
    /// - For reference types like `&T`, this creates another reference to the same value
    /// - For smart pointers like [`Arc`] or [`Rc`], this increments the reference count
    ///   but still points to the same underlying data
    ///
    /// [`Arc`]: ../../std/sync/struct.Arc.html
    /// [`Rc`]: ../../std/rc/struct.Rc.html
    ///
    /// # Examples
    ///
    /// ```
    /// # #![allow(noop_method_call)]
    /// let hello = "Hello"; // &str implements Clone
    ///
    /// assert_eq!("Hello", hello.clone());
    /// ```
    ///
    /// Example with a reference-counted type:
    ///
    /// ```
    /// use std::sync::{Arc, Mutex};
    ///
    /// let data = Arc::new(Mutex::new(vec![1, 2, 3]));
    /// let data_clone = data.clone(); // Creates another Arc pointing to the same Mutex
    ///
    /// {
    ///     let mut lock = data.lock().unwrap();
    ///     lock.push(4);
    /// }
    ///
    /// // Changes are visible through the clone because they share the same underlying data
    /// assert_eq!(*data_clone.lock().unwrap(), vec![1, 2, 3, 4]);
    /// ```
    #[stable(feature = "rust1", since = "1.0.0")]
    #[must_use = "cloning is often expensive and is not expected to have side effects"]
    // Clone::clone is special because the compiler generates MIR to implement it for some types.
    // See InstanceKind::CloneShim.
    #[lang = "clone_fn"]
    //# 236
    fn clone(&self) -> Self;

    //# 238
    /// Performs copy-assignment from `source`.
    ///
    /// `a.clone_from(&b)` is equivalent to `a = b.clone()` in functionality,
    /// but can be overridden to reuse the resources of `a` to avoid unnecessary
    /// allocations.
    #[inline]
    #[stable(feature = "rust1", since = "1.0.0")]
    //# 245
    fn clone_from(&mut self, source: &Self)
    where
        //# At this development stage there is only one other '[const] Destruct'
        //# in 'fn unwrap_or' in option module. And that also requires the Freeze
        //# auto trait (#[lang = "freeze"]). See comments there.
        Self: [const] Destruct,
    {
        *self = source.clone() 
        //# self complains about '#![feature(const_destruct)]'
        //# since the previous value stored inside *self (self: &mut Self) gets overwritten
        // when *self = ... executes.
        //# Without #![feature(const_destruct)] rustc does not activate the [const] Destruct effect goal
        //# solver during const-safety checking—so it ignores the where Self: [const] Destruct bound
    }

    //# These two methods triggered first 'requires `legacy_receiver lang_item' error
}
